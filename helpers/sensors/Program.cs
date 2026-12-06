// Windows Stats sensor helper.
//
// Reads hardware sensors with LibreHardwareMonitorLib (MPL-2.0, unmodified) and prints them as
// tab-separated lines, one batch per interval:
//
//   H <version> <elevated 0|1> <pawnio 0|1>          once, first line
//   B                                                  start of a batch
//   S <hw type> <hw name> <sensor type> <name> <value> <identifier>
//                                                      (MemoryController / UMC / MemTiming: the
//                                                      timings the memory runs at, see MemTimings)
//   E                                                  end of a batch
//
// What it reads follows what Windows Stats shows (stdin lines "N <letters>", start value
// --needs): c CPU, g GPU, h GPU every 5th interval (its running figures while no window shows
// it; the driver query is the most expensive one), b mainboard, m memory modules, a battery,
// s drives every interval, t drives about once a minute (a drive-temperature alert), d the SMART
// data of the drives (the disk window):
//
//   D <drive> <status> <life %> <power-on hours> <power cycles> <read GB> <written GB>
//     <temperature> <warning temperature> <critical temperature> <nvme 0|1> <firmware>
//   A <drive> <id> <type> <name> <current> <worst> <threshold> <raw>
//
// (empty field: not reported; status Unknown / Good / Caution / Bad as CrystalDiskInfo rates it) Hardware that is not asked for is
// neither read nor sent, so a closed window costs nothing.
//
// Output goes to stdout only: Windows Stats starts the helper as its own child. It runs with the
// privileges of Windows Stats itself and never asks for elevation.
//
// The helper never installs anything. Sensors that need the PawnIO kernel driver (CPU
// temperature, power and clocks, Super I/O fans and voltages, DIMM temperatures) are only
// reported when PawnIO is installed AND the helper runs elevated; otherwise the library returns
// null or 0 for them, which would be fake values, so they are left out.

using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Security.Principal;
using System.Text;
using System.Threading;
using LibreHardwareMonitor.Hardware;

static class Program
{
    /// The release version (scripts\build.ps1 passes it as -p:Version from Cargo.toml).
    static string Version =>
        typeof(Program).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion ?? "?";

    /// Sensor types Windows Stats shows; the others (loads, data, throughput...) it measures
    /// itself or does not use, so they are not sent at all.
    static readonly SensorType[] Wanted =
    {
        SensorType.Temperature, SensorType.Fan, SensorType.Control, SensorType.Clock,
        SensorType.Power, SensorType.Voltage, SensorType.SmallData,
    };

    static int Main(string[] args)
    {
        // a failure must end the helper quietly (Windows Stats starts it again), never with a
        // crash dialog or an error report
        AppDomain.CurrentDomain.UnhandledException += (s, e) => Environment.Exit(3);

        // the library update must not load the library it replaces: dispatched before any code
        // that uses it is compiled
        if (args.Length > 0 && args[0] == "--lhm-check") return LhmUpdate.Check();
        if (args.Length > 0 && args[0] == "--lhm-update") return LhmUpdate.Install(args.Length > 1 ? args[1] : null);
        if (args.Length > 0 && args[0] == "--mem-timings") return MemTimings.Print();
        if (args.Length > 0 && args[0] == "--app-check") return AppUpdate.Check();
        if (args.Length > 3 && args[0] == "--app-download") return AppUpdate.Download(args[1], args[2], args[3]);
        return RunSensors(args);
    }

    [MethodImpl(MethodImplOptions.NoInlining)]
    static int RunSensors(string[] args)
    {
        int interval = 2000;
        int parent = 0;
        for (int i = 0; i < args.Length; i++)
        {
            if (args[i] == "--interval" && i + 1 < args.Length) int.TryParse(args[++i], out interval);
            else if (args[i] == "--parent" && i + 1 < args.Length) int.TryParse(args[++i], out parent);
            else if (args[i] == "--needs" && i + 1 < args.Length) Needs = args[++i];
        }
        interval = Math.Max(500, Math.Min(60000, interval));

        // the parent is opened once and its handle kept: a reused process id cannot fool the
        // check, and the helper ends as soon as the parent does (not only after the interval)
        Process parentProc = null;
        if (parent != 0)
        {
            try
            {
                parentProc = Process.GetProcessById(parent);
            }
            catch (ArgumentException)
            {
                return 0; // the parent is already gone
            }
            catch
            {
                parentProc = null;
            }
            // keep the handle open from now on (fails only without access: then the
            // job object of Windows Stats still ends the helper)
            try { if (parentProc != null) { var _ = parentProc.Handle; } } catch { parentProc = null; }
        }

        Stream stream = Console.OpenStandardOutput();
        var output = new StreamWriter(stream, new UTF8Encoding(false)) { AutoFlush = false, NewLine = "\n" };

        bool elevated = new WindowsPrincipal(WindowsIdentity.GetCurrent()).IsInRole(WindowsBuiltInRole.Administrator);
        bool pawnio = PawnIoInstalled();
        bool ring0 = elevated && pawnio;

        var computer = new Computer
        {
            IsCpuEnabled = true,
            IsGpuEnabled = true,
            IsMemoryEnabled = true,
            IsMotherboardEnabled = true,
            IsStorageEnabled = elevated,     // SMART needs the drive opened for read/write
            IsBatteryEnabled = true,
            IsNetworkEnabled = false,        // Windows Stats measures the network itself
            IsControllerEnabled = false,     // probes COM / USB devices: never by default
            IsPsuEnabled = false,
            IsPowerMonitorEnabled = false,
        };
        try
        {
            computer.Open();
            output.WriteLine($"H\t{Version}\t{(elevated ? 1 : 0)}\t{(pawnio ? 1 : 0)}");
            output.Flush();
            // the timings the memory controller runs: set at boot, read once
            var timings = ring0 ? MemTimings.Read() : new System.Collections.Generic.List<string>();
            var updater = new UpdateVisitor();
            StartNeedsReader();
            // wake on the parent ending or on new needs (a window opened: read it at once)
            WaitHandle parentWait = null;
            try { if (parentProc != null) parentWait = new ManualResetEvent(false) { SafeWaitHandle = new Microsoft.Win32.SafeHandles.SafeWaitHandle(parentProc.Handle, false) }; } catch { parentWait = null; }
            var waits = parentWait != null ? new WaitHandle[] { parentWait, Wake } : new WaitHandle[] { Wake };
            int tick = 0;
            while (true)
            {
                string needs = Needs;
                updater.Needs = needs;
                updater.Tick = tick++;
                computer.Accept(updater);
                output.WriteLine("B");
                foreach (var hw in computer.Hardware)
                {
                    if (!Sent(needs, hw.HardwareType)) continue;
                    // one device failing (a driver error) does not end the others
                    try { Emit(output, hw, ring0); } catch (IOException) { throw; } catch { }
                }
                if (needs.IndexOf('m') >= 0) foreach (var t in timings) EmitTimings(output, t);
                if (needs.IndexOf('d') >= 0)
                {
                    foreach (var hw in computer.Hardware)
                    {
                        if (hw.HardwareType != HardwareType.Storage) continue;
                        try { EmitSmart(output, hw); } catch (IOException) { throw; } catch { }
                    }
                }
                output.WriteLine("E");
                output.Flush();
                int woke = WaitHandle.WaitAny(waits, interval);
                if (parentWait != null && woke == 0) break;
            }
        }
        catch (IOException)
        {
            // Windows Stats closed our stdout: done
        }
        catch (Exception)
        {
            return 2;
        }
        finally
        {
            try { computer.Close(); } catch { }
        }
        return 0;
    }

    /// What Windows Stats shows right now (see the header); changed through stdin.
    static volatile string Needs = "cg";
    static readonly AutoResetEvent Wake = new AutoResetEvent(false);

    static void StartNeedsReader()
    {
        var t = new Thread(() =>
        {
            try
            {
                string line;
                while ((line = Console.In.ReadLine()) != null)
                {
                    if (!line.StartsWith("N")) continue;
                    Needs = line.Substring(1).Trim();
                    Wake.Set();
                }
            }
            catch { }
        }) { IsBackground = true, Name = "needs" };
        t.Start();
    }

    /// The letter of a hardware type in the needs.
    internal static char Letter(HardwareType t)
    {
        switch (t)
        {
            case HardwareType.Cpu: return 'c';
            case HardwareType.GpuNvidia:
            case HardwareType.GpuAmd:
            case HardwareType.GpuIntel: return 'g';
            case HardwareType.Motherboard:
            case HardwareType.SuperIO:
            case HardwareType.EmbeddedController: return 'b';
            case HardwareType.Memory: return 'm';
            case HardwareType.Battery: return 'a';
            case HardwareType.Storage: return 's';
            default: return '-';
        }
    }

    /// The slow letter of a type (read now and then, last values sent in between).
    internal static char Slow(char l) => l == 's' ? 't' : l == 'g' ? 'h' : '-';

    /// Sent this round: asked for, or asked for slowly (then with the last values read).
    static bool Sent(string needs, HardwareType t)
    {
        char l = Letter(t);
        return needs.IndexOf(l) >= 0 || needs.IndexOf(Slow(l)) >= 0;
    }

    /// PawnIO registers an uninstall entry; the library exposes the same check, read here
    /// without depending on its namespace across versions.
    static bool PawnIoInstalled()
    {
        try
        {
            var t = typeof(Computer).Assembly.GetTypes().FirstOrDefault(x => x.Name == "PawnIo");
            var p = t?.GetProperty("IsInstalled");
            if (p != null) return (bool)p.GetValue(null);
        }
        catch { }
        try
        {
            using (var k = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO"))
                return k != null;
        }
        catch
        {
            return false;
        }
    }

    /// Sensors whose values come through the kernel driver.
    static bool NeedsRing0(IHardware hw, ISensor s)
    {
        switch (hw.HardwareType)
        {
            case HardwareType.Cpu:
                // load comes from Windows; temperatures, power, clocks, voltages from MSRs
                return s.SensorType != SensorType.Load;
            case HardwareType.Motherboard:
            case HardwareType.SuperIO:
            case HardwareType.EmbeddedController:
                return true;
            case HardwareType.Memory:
                // DIMM temperatures and SPD timings come over the SMBus
                return s.SensorType == SensorType.Temperature || s.SensorType == SensorType.Timing;
            case HardwareType.GpuIntel:
                return s.SensorType == SensorType.Power;
            default:
                return false;
        }
    }

    static void Emit(StreamWriter o, IHardware hw, bool ring0)
    {
        foreach (var s in hw.Sensors)
        {
            s.ValuesTimeWindow = TimeSpan.Zero; // no in-memory history in a long-running helper
            if (Array.IndexOf(Wanted, s.SensorType) < 0 && !SpdTiming(hw, s)) continue;
            if (!ring0 && NeedsRing0(hw, s)) continue;
            if (!s.Value.HasValue) continue;
            float v = s.Value.Value;
            if (float.IsNaN(v) || float.IsInfinity(v)) continue;
            o.WriteLine(string.Join("\t", "S", hw.HardwareType.ToString(), Clean(hw.Name), s.SensorType.ToString(), Clean(s.Name), v.ToString("R", CultureInfo.InvariantCulture), s.Identifier.ToString()));
        }
        foreach (var sub in hw.SubHardware) Emit(o, sub, ring0);
    }

    /// The SPD timings the panel shows (module standard, in ns); the others are left out.
    static readonly string[] SpdNames = { "tCKAVGmin", "tAA", "tRCD", "tRP", "tRAS" };

    static bool SpdTiming(IHardware hw, ISensor s) =>
        hw.HardwareType == HardwareType.Memory && s.SensorType == SensorType.Timing && SpdNames.Any(n => (s.Name ?? "").StartsWith(n + " "));

    /// "M ch tCL tRCDRD tRCDWR tRP tRAS tRC cmd gdm" as readings "UMC0 tCL" ... of the memory controller.
    static void EmitTimings(StreamWriter o, string line)
    {
        var f = line.Split('\t');
        if (f.Length < 10) return;
        string[] names = { "tCL", "tRCD", "tRCDWR", "tRP", "tRAS", "tRC", "CR", "GDM" };
        for (int i = 0; i < names.Length; i++)
            o.WriteLine(string.Join("\t", "S", "MemoryController", "UMC", "MemTiming", $"UMC{f[1]} {names[i]}", f[i + 2], $"/umc/{f[1]}/{names[i]}"));
    }

    /// The SMART data of one drive (DiskInfoToolkit, read by the library with the drive's
    /// update). Kept apart: a library update with another shape only loses this part.
    [MethodImpl(MethodImplOptions.NoInlining)]
    static void EmitSmart(StreamWriter o, IHardware hw)
    {
        var st = (hw as LibreHardwareMonitor.Hardware.Storage.StorageDevice)?.Storage;
        var sm = st?.Smart;
        if (sm == null) return;
        string n(object v) => v == null ? "" : Convert.ToString(v, CultureInfo.InvariantCulture);
        string life = sm.Life.HasValue && sm.Life.Value >= 0 ? n((int)sm.Life.Value) : "";
        ulong hours = sm.MeasuredPowerOnHours > 0 ? sm.MeasuredPowerOnHours : sm.DetectedPowerOnHours;
        int d = st.DriveNumber;
        o.WriteLine(string.Join("\t", "D", n(d), sm.DiskStatus.ToString(), life, n(hours), n(sm.PowerOnCount), n(sm.HostReads), n(sm.HostWrites),
            n(sm.Temperature), n(sm.TemperatureWarning), n(sm.TemperatureCritical), st.IsNVMe ? "1" : "0", Clean(st.FirmwareRev ?? st.Firmware)));
        if (sm.SmartAttributes == null) return;
        foreach (var a in sm.SmartAttributes)
        {
            var at = a.Attribute;
            o.WriteLine(string.Join("\t", "A", n(d), n(at.ID), a.Info?.Type.ToString() ?? "", Clean(a.Info?.Name), n(at.CurrentValue), n(at.WorstValue), n(at.Threshold), n(at.RawValueULong)));
        }
    }

    static string Clean(string s) => (s ?? "").Replace('\t', ' ').Replace('\n', ' ').Replace('\r', ' ').Trim();
}

sealed class UpdateVisitor : IVisitor
{
    public string Needs = "cg";
    public int Tick;

    public void VisitComputer(IComputer computer) => computer.Traverse(this);

    /// Read now: asked for; slowly asked for only every so many rounds: drives for an alert about
    /// once a minute (every read opens each drive and can keep it awake), the GPU every 5th.
    bool Due(HardwareType t)
    {
        char l = Program.Letter(t);
        if (Needs.IndexOf(l) >= 0) return true;
        if (Needs.IndexOf(Program.Slow(l)) < 0) return false;
        return Tick % (l == 's' ? 30 : 5) == 0;
    }

    public void VisitHardware(IHardware hardware)
    {
        if (!Due(hardware.HardwareType)) return;
        // a device whose update throws (a driver or firmware error) is skipped this round
        try { hardware.Update(); } catch { }
        foreach (var sub in hardware.SubHardware) sub.Accept(this);
    }
    public void VisitSensor(ISensor sensor) { }
    public void VisitParameter(IParameter parameter) { }
}
