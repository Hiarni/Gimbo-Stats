// Gimbo Stats sensor helper: reads sensors with LibreHardwareMonitorLib (MPL-2.0, unmodified) and
// prints tab-separated lines, one batch per interval:
//
//   H <version> <elevated 0|1> <pawnio 0|1>          once, first line
//   B                                                  start of a batch
//   S <hw type> <hw name> <sensor type> <name> <value> <identifier>
//                                                      (MemoryController / UMC / MemTiming:
//                                                      see MemTimings)
//   E                                                  end of a batch
//
// Needs (stdin "N <letters>", start value --needs): c CPU, g GPU, h GPU about every 10 seconds (the
// driver query is the most expensive one), b mainboard, m memory modules, s drives every
// interval, t drives about once a minute (drive-temperature alert), f mainboard about every 10
// seconds (fan alert), d SMART data of the drives, e the same every six hours (drive alert):
//
//   D <drive> <status> <life %> <power-on hours> <power cycles> <read GB> <written GB>
//     <temperature> <warning temperature> <critical temperature> <nvme 0|1> <firmware>
//   A <drive> <id> <type> <name> <current> <worst> <threshold> <raw>
//   (empty field: not reported; status Unknown / Good / Caution / Bad as CrystalDiskInfo rates it,
//   NoResponse for a drive that does not answer)
//
// Hardware not asked for is neither read nor sent. Output goes to stdout only. The helper runs with
// the privileges of Gimbo Stats, never asks for elevation and never installs anything. PawnIO
// sensors (CPU temperature, power and clocks, Super I/O fans and voltages, DIMM temperatures) are
// reported only with PawnIO installed AND elevation; otherwise the library returns null or 0,
// fake values.

using System;
using System.Collections.Generic;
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

    /// Sensor types Gimbo Stats shows; the others (loads, data, throughput...) it measures
    /// itself or does not use, so they are not sent at all.
    static readonly SensorType[] Wanted =
    {
        SensorType.Temperature, SensorType.Fan, SensorType.Control, SensorType.Clock,
        SensorType.Power, SensorType.Voltage, SensorType.SmallData,
    };

    const uint FailCriticalErrors = 1, NoFaultErrorBox = 2;

    [System.Runtime.InteropServices.DllImport("kernel32.dll")]
    static extern uint SetErrorMode(uint mode);

    /// Its reason in sensors.log first, then the end; an access violation reaches it only with
    /// these attributes (.NET 4).
    [System.Runtime.ExceptionServices.HandleProcessCorruptedStateExceptions, System.Security.SecurityCritical]
    static void Crashed(object sender, UnhandledExceptionEventArgs e)
    {
        Log.Write($"helper {Version} crashed: {e.ExceptionObject}");
        Environment.Exit(3);
    }

    static int Main(string[] args)
    {
        // a failure must end the helper quietly (Gimbo Stats starts it again), never with a
        // crash dialog or an error report: an access violation in a driver too
        SetErrorMode(FailCriticalErrors | NoFaultErrorBox);
        AppDomain.CurrentDomain.UnhandledException += Crashed;

        // the library update must not load the library it replaces: dispatched before any code
        // that uses it is compiled
        if (args.Length > 0 && args[0] == "--lhm-check") return LhmUpdate.Check();
        if (args.Length > 0 && args[0] == "--lhm-update") return LhmUpdate.Install(args.Length > 1 ? args[1] : null);
        if (args.Length > 0 && args[0] == "--mem-timings") return MemTimings.Print();
        if (args.Length > 0 && args[0] == "--app-check") return AppUpdate.Check();
        if (args.Length > 0 && args[0] == "--app-selftest") return AppUpdate.SelfTest();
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
            else if (args[i] == "--after-crash")
            {
                // with the time of the crash (Unix seconds): the next helper may start minutes later
                long s;
                AfterCrash = i + 1 < args.Length && long.TryParse(args[i + 1], NumberStyles.None, CultureInfo.InvariantCulture, out s)
                    ? DateTimeOffset.FromUnixTimeSeconds(s).UtcDateTime : DateTime.UtcNow;
                if (i + 1 < args.Length && !args[i + 1].StartsWith("--")) i++;
            }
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
                Log.Write($"helper {Version}: Gimbo Stats (process {parent}) was already gone at the start");
                return 0;
            }
            catch
            {
                parentProc = null;
            }
            // keep the handle open from now on (fails only without access: then the
            // job object of Gimbo Stats still ends the helper)
            try { if (parentProc != null) { var _ = parentProc.Handle; } } catch { parentProc = null; }
        }

        // a driver or library that closes a handle twice can hit one of ours once its number is
        // reused: stdout would then fail ("the handle is invalid") and the helper end without a
        // trace. Protected, such a close fails instead.
        Native.Protect(Native.GetStdHandle(Native.StdOutput));
        Native.Protect(Native.GetStdHandle(Native.StdInput));
        try { if (parentProc != null) Native.Protect(parentProc.Handle); } catch { }

        Stream stream = Console.OpenStandardOutput();
        var output = new StreamWriter(stream, new UTF8Encoding(false)) { AutoFlush = false, NewLine = "\n" };

        bool elevated = Log.Elevated;
        bool pawnio = PawnIoInstalled();
        bool ring0 = elevated && pawnio;

        var computer = new Computer
        {
            IsCpuEnabled = true,
            IsGpuEnabled = true,
            IsMemoryEnabled = true,
            IsMotherboardEnabled = true,
            IsStorageEnabled = false,        // opened below, beside the samples (needs admin rights)
            IsBatteryEnabled = false,        // the app reads the battery from Windows
            IsNetworkEnabled = false,        // Gimbo Stats measures the network itself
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
            var smartSlow = new SlowSmart();
            DriveWorker.CheckMarkers(AfterCrash);
            // a drive that does not answer while it is opened must not hold up the CPU, GPU and
            // board: they are sent at once, the drives join once they are open
            List<DriveWorker> drives = null;
            int opening = Environment.TickCount;
            if (elevated && DriveWorker.MayOpen(AfterCrash))
                new Thread(() =>
                {
                    DriveWorker.Opening(true);
                    try { computer.IsStorageEnabled = true; } catch (Exception e) { Log.Once("open drives", $"opening the drives failed: {e.GetType().Name}: {e.Message}"); }
                    DriveWorker.Opening(false);
                    storageOpen = true;
                    Wake.Set();
                }) { IsBackground = true, Name = "open drives" }.Start();
            else drives = new List<DriveWorker>();
            StartNeedsReader();
            // wake on the parent ending or on new needs (a window opened: read it at once)
            WaitHandle parentWait = null;
            try { if (parentProc != null) parentWait = new ManualResetEvent(false) { SafeWaitHandle = new Microsoft.Win32.SafeHandles.SafeWaitHandle(parentProc.Handle, false) }; } catch { parentWait = null; }
            var waits = parentWait != null ? new WaitHandle[] { parentWait, Wake } : new WaitHandle[] { Wake };
            int lastRound = Environment.TickCount;
            IHardware[] lastHardware = null;
            while (true)
            {
                // a gap far longer than the interval (sleep, hibernation): the drives' last values
                // are from before it and must not pass for current ones
                int roundAt = Environment.TickCount;
                if (drives != null && Ticks.Since(lastRound, roundAt) > 3 * interval + 10000) foreach (var w in drives) w.Forget();
                lastRound = roundAt;
                // the library rescans the drives on its own thread when one comes or goes: the
                // list taken once per round, a change meanwhile costs only this round's list
                // (the copy is not locked against that: a drive gone meanwhile leaves a gap, one
                // come meanwhile fails it; then the list of the round before)
                IHardware[] hardware = lastHardware;
                try { hardware = lastHardware = computer.Hardware.Where(h => h != null).ToArray(); } catch (Exception) { }
                if (storageOpen && hardware != null)
                {
                    // the library adds and removes a drive plugged in or out by itself (a new
                    // object each time): every drive it has gets its worker, a gone one's ends
                    try
                    {
                        var now = hardware.Where(h => h.HardwareType == HardwareType.Storage).ToList();
                        drives = drives ?? new List<DriveWorker>();
                        foreach (var gone in drives.Where(w => !now.Contains(w.Hardware)).ToList()) { gone.Stop(); drives.Remove(gone); }
                        foreach (var h in now) if (!drives.Any(w => w.Hardware == h)) drives.Add(new DriveWorker(h));
                    }
                    catch (Exception) { } // the library changed the list meanwhile: next round
                }
                else if (drives == null && Environment.TickCount - opening > 30000)
                    Log.Once("open drives slow", "opening the drives takes over 30 s (a drive that does not answer); the other sensors go on without them");
                string needs = Needs;
                updater.Needs = needs;
                updater.BeginRound();
                // a failure while reading costs this round, never the helper
                try { computer.Accept(updater); } catch (Exception e) { Log.Once("update", $"reading the sensors failed: {e}"); }
                // the drives read themselves; a busy one keeps its last values
                bool smartNow = needs.IndexOf('d') >= 0;
                // the drive alert: a round of SMART reads now and then, asked again each minute
                // of it for a drive that was busy or gave nothing; sent only during the round
                bool smartRound = smartSlow.Round(!smartNow && needs.IndexOf('e') >= 0 && drives != null, out bool ask);
                // (one kick a round: a second one finds the drive busy and its SMART wish is lost)
                bool due = drives != null && updater.Due(HardwareType.Storage);
                if (due || ask) foreach (var w in drives)
                {
                    bool withSmart = smartNow || (ask && !w.HasSmart);
                    if (due || withSmart) w.Kick(withSmart);
                }
                output.WriteLine("B");
                foreach (var hw in hardware ?? new IHardware[0])
                {
                    if (!Sent(needs, hw.HardwareType)) continue;
                    // a drive: the readings of its last finished read (its thread may be reading
                    // it again right now; skipping it then left its temperature out)
                    if (hw.HardwareType == HardwareType.Storage)
                    {
                        // never read here: a drive opened a moment ago has its worker next round
                        var worker = drives?.FirstOrDefault(w => w.Hardware == hw);
                        if (worker != null) output.Write(worker.SensorLines);
                        continue;
                    }
                    // one device failing (a driver error) does not end the others
                    // read into a buffer: an error of the device (even an IOException, such as a
                    // locked BitLocker volume) must not look like Gimbo Stats closing stdout
                    var buf = new StringWriter(CultureInfo.InvariantCulture) { NewLine = "\n" };
                    try { Emit(buf, hw, ring0); } catch (Exception e) { Log.Once("emit " + hw.Name, $"{hw.Name}: {e.GetType().Name}: {e.Message}"); }
                    output.Write(buf.ToString());
                }
                if (needs.IndexOf('m') >= 0) foreach (var t in timings) EmitTimings(output, t);
                if ((smartNow || smartRound) && drives != null)
                {
                    foreach (var w in drives)
                        foreach (var l in w.SmartLines()) output.WriteLine(l);
                }
                output.WriteLine("E");
                output.Flush();
                int woke = WaitHandle.WaitAny(waits, interval);
                if (parentWait != null && woke == 0 && !Native.Running(parentProc))
                {
                    // Gimbo Stats ended (logged: a helper ending with code 0 while Gimbo Stats
                    // still runs shows here)
                    Log.Write($"helper {Version}: Gimbo Stats (process {parent}) ended ({Native.ExitCode(parentProc)}); ending too");
                    break;
                }
                if (parentWait != null && woke == 0)
                {
                    // woke for Gimbo Stats ending, yet it runs: its handle was closed under us
                    // and the number reused. Checked every round from now on instead.
                    Log.Write("the wait on Gimbo Stats woke although it still runs; checking it every round instead");
                    waits = new WaitHandle[] { Wake };
                    parentWait = null;
                }
                if (parentWait == null && parentProc != null && !Native.Running(parentProc))
                {
                    Log.Write($"helper {Version}: Gimbo Stats (process {parent}) ended ({Native.ExitCode(parentProc)}, checked); ending too");
                    break;
                }
            }
        }
        catch (IOException e)
        {
            // a pipe Gimbo Stats closed is ignored by the console stream; anything else here
            // is unexpected and must leave a trace
            Log.Write($"helper {Version}: writing to Gimbo Stats failed: {e}");
            return 4;
        }
        catch (Exception e)
        {
            Log.Write($"helper {Version} stopped: {e}");
            return 2;
        }
        finally
        {
            // not while a drive thread is still inside the library (closing under it can crash
            // the helper, which would then count as a crash on that drive)
            try { if (DriveWorker.Quiet(2000)) computer.Close(); } catch { }
        }
        return 0;
    }

    /// What Gimbo Stats shows right now (see the header); changed through stdin.
    static volatile string Needs = "cg";
    /// when the helper before this one crashed (Gimbo Stats passes --after-crash), else null
    static DateTime? AfterCrash;
    internal static readonly AutoResetEvent Wake = new AutoResetEvent(false);
    /// the drives were added to the library (on their own thread)
    static volatile bool storageOpen;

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
            case HardwareType.Storage: return 's';
            default: return '-';
        }
    }

    /// The slow letter of a type (read now and then, last values sent in between).
    internal static char Slow(char l) => l == 's' ? 't' : l == 'g' ? 'h' : l == 'b' ? 'f' : '-';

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

    internal static void Emit(TextWriter o, IHardware hw, bool ring0)
    {
        foreach (var s in hw.Sensors)
        {
            s.ValuesTimeWindow = TimeSpan.Zero; // no in-memory history in a long-running helper
            if (Array.IndexOf(Wanted, s.SensorType) < 0 && !SpdTiming(hw, s)) continue;
            if (!ring0 && NeedsRing0(hw, s)) continue;
            if (!s.Value.HasValue) continue;
            float v = s.Value.Value;
            if (float.IsNaN(v) || float.IsInfinity(v)) continue;
            o.WriteLine(string.Join("\t", "S", hw.HardwareType.ToString(), Clean(hw.Name), s.SensorType.ToString(), Clean(s.Name), v.ToString("R", CultureInfo.InvariantCulture), Clean(s.Identifier.ToString())));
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
    internal static void EmitSmart(TextWriter o, IHardware hw)
    {
        var st = (hw as LibreHardwareMonitor.Hardware.Storage.StorageDevice)?.Storage;
        var sm = st?.Smart;
        if (sm == null) return;
        string n(object v) => v == null ? "" : Convert.ToString(v, CultureInfo.InvariantCulture);
        string life = sm.Life.HasValue && sm.Life.Value >= 0 ? n((int)sm.Life.Value) : "";
        ulong hours = sm.MeasuredPowerOnHours > 0 ? sm.MeasuredPowerOnHours : sm.DetectedPowerOnHours;
        int d = st.DriveNumber;
        o.WriteLine(string.Join("\t", "D", n(d), sm.DiskStatus.ToString(), life, n(hours), n(sm.PowerOnCount), n(sm.HostReads), n(sm.HostWrites),
            n(sm.Temperature), n(sm.TemperatureWarning), n(sm.TemperatureCritical), st.IsNVMe ? "1" : "0", Clean(st.FirmwareRev ?? st.Firmware),
            // the name the app matches against Windows' model: a drive plugged in under the
            // number of one just pulled must not get its SMART values
            Clean(hw.Name)));
        if (sm.SmartAttributes == null) return;
        foreach (var a in sm.SmartAttributes)
        {
            var at = a.Attribute;
            o.WriteLine(string.Join("\t", "A", n(d), n(at.ID), a.Info?.Type.ToString() ?? "", Clean(a.Info?.Name), n(at.CurrentValue), n(at.WorstValue), n(at.Threshold), n(at.RawValueULong)));
        }
    }

    internal static string Clean(string s) => (s ?? "").Replace('\t', ' ').Replace('\n', ' ').Replace('\r', ' ').Trim();
}

sealed class UpdateVisitor : IVisitor
{
    public string Needs = "cg";
    // the slow reads by the clock, not by rounds: at a 10 s interval "every 30th round" would
    // read the drives for an alert every 5 minutes instead of about once a minute
    readonly Dictionary<char, int> slowAt = new Dictionary<char, int>();
    readonly Dictionary<char, bool> decided = new Dictionary<char, bool>();
    int now;

    /// A new round: each slow read is decided once for all of it.
    public void BeginRound()
    {
        now = Environment.TickCount;
        decided.Clear();
    }

    public void VisitComputer(IComputer computer) => computer.Traverse(this);

    /// Read now: asked for; slowly asked for only now and then: drives for an alert about once a
    /// minute (every read opens each drive and can keep it awake), GPU and board every 10 seconds.
    public bool Due(HardwareType t)
    {
        char l = Program.Letter(t);
        if (Needs.IndexOf(l) >= 0) return true;
        if (Needs.IndexOf(Program.Slow(l)) < 0) return false;
        if (decided.TryGetValue(l, out bool due)) return due;
        int every = l == 's' ? 60000 : 10000;
        due = !slowAt.TryGetValue(l, out int at) || Ticks.Since(at, now) >= every;
        if (due) slowAt[l] = now;
        decided[l] = due;
        return due;
    }

    public void VisitHardware(IHardware hardware)
    {
        // drives: read by their DriveWorker
        if (hardware.HardwareType == HardwareType.Storage || !Due(hardware.HardwareType)) return;
        // a device whose update throws (a driver or firmware error) is skipped this round
        try { hardware.Update(); } catch { }
        foreach (var sub in hardware.SubHardware) sub.Accept(this);
    }
    public void VisitSensor(ISensor sensor) { }
    public void VisitParameter(IParameter parameter) { }
}

static class Ticks
{
    /// Milliseconds from `at` to `now` (Environment.TickCount, which goes on counting while the PC
    /// hibernates): right up to 49 days, where an int turns negative after 25. Only for times
    /// taken on one thread: an `at` a moment ahead of `now` would be 49 days.
    public static uint Since(int at, int now) => unchecked((uint)(now - at));
}

/// When the SMART data are read for the drive alert alone: in rounds of five minutes, six hours
/// apart (a read can wake a sleeping hard disk), the first right away.
sealed class SlowSmart
{
    const int EveryMs = 6 * 3600 * 1000, RoundMs = 5 * 60 * 1000, AskMs = 60 * 1000;
    int roundAt, askAt;
    bool started;

    /// In a round now; `ask`: time to ask the drives that have no SMART data yet.
    public bool Round(bool wanted, out bool ask)
    {
        ask = false;
        if (!wanted) { started = false; return false; }
        int now = Environment.TickCount;
        if (!started || Ticks.Since(roundAt, now) >= EveryMs)
        {
            started = true;
            roundAt = now;
            ask = true;
        }
        else if (Ticks.Since(roundAt, now) >= RoundMs) return false;
        else ask = Ticks.Since(askAt, now) >= AskMs;
        if (ask) askAt = now;
        return true;
    }
}

/// Reads one drive on its own thread, so a drive that does not answer (asleep, a hanging
/// controller) holds up only the drives. The library reads one drive at a time (Gate): several at
/// once ended the helper on some machines. Without SMART data from the library, Windows' is used
/// (WmiSmart); a drive the library crashed on (a marker file names the drive while it is read) is
/// read only through Windows for a week.
sealed class DriveWorker
{
    /// a read running this long counts as no answer
    const int HungMs = 10000;
    /// how long the library is not used again for a drive the helper crashed on
    static readonly TimeSpan AvoidFor = TimeSpan.FromDays(7);
    /// the marker of a drive the library crashed on (older ".crash" markers are dropped)
    const string CrashKind = "libcrash";
    /// the helper crashed once while the library read this drive
    const string SuspectKind = "suspect";
    /// how long SMART values from Windows are kept before asking again (the query goes to every
    /// disk; the values change slowly)
    const int WindowsEveryMs = 60000;

    /// One drive read through the library at a time.
    static readonly SemaphoreSlim Gate = new SemaphoreSlim(1, 1);

    public readonly IHardware Hardware;
    readonly AutoResetEvent go = new AutoResetEvent(false);
    readonly int drive = -1;
    /// the library crashed the helper on this drive: Windows only
    readonly bool avoid;
    /// the library gave no SMART data last time (logged once)
    bool told;
    /// Windows has none for this drive either (NVMe, USB): not asked again
    bool windowsEmpty;
    /// the last SMART lines from Windows, and when they came
    string[] windowsLines;
    int windowsAt;
    bool windowsAsked;
    bool windowsFailed;
    /// SMART reads asked for since one got its turn, and when that was
    int smartWaits;
    volatile int smartAt = Environment.TickCount;
    volatile bool busy;
    volatile bool smart;
    volatile bool answered;
    /// reading through the library right now, since this tick
    volatile bool reading;
    int started;
    volatile string[] lines = new string[0];

    public DriveWorker(IHardware hw)
    {
        Hardware = hw;
        string serial = null;
        try
        {
            var st = (hw as LibreHardwareMonitor.Hardware.Storage.StorageDevice)?.Storage;
            drive = st?.DriveNumber ?? -1;
            serial = st?.SerialNumber?.Trim();
        }
        catch { }
        // the model alone is shared by two drives of the same kind
        key = string.IsNullOrEmpty(serial) ? hw.Name : hw.Name + " " + serial;
        try
        {
            // shortcut: markers from 3.0.15 and older name the model only, found too until they are a week old
            var crash = FindMarker(drive, CrashKind, key) ?? (key != hw.Name ? FindMarker(drive, CrashKind, hw.Name) : null);
            avoid = Fresh(crash);
            if (avoid) Log.Write($"drive {drive} ({hw.Name}): the library crashed on it before; read through Windows until {File.GetLastWriteTime(crash) + AvoidFor:yyyy-MM-dd}");
        }
        catch { }
        new Thread(Run) { IsBackground = true, Name = "drive " + drive }.Start();
    }

    /// The drive in the markers: model and serial number.
    readonly string key;

    string Marker(string kind) => MarkerOf(drive, kind);

    /// A marker's text: "<time>\t<model serial>" (older ones: the model only, or only the time).
    static string MarkerText(string name) => DateTime.Now.ToString("s") + "\t" + name;

    /// The marker was left for this drive; one without a name counts for the drive number.
    static bool SameDrive(string marker, string name)
    {
        int t = marker.IndexOf('\t');
        return t < 0 || marker.Substring(t + 1).Trim() == name;
    }

    static string MarkerOf(int drive, string kind) => Path.Combine(Log.Dir(), $"GimboStats.Sensors.drive{drive}.{kind}");

    /// The marker of `kind` left for the drive `name`: under this number, else under any other
    /// (numbers shift when a USB drive comes or goes); one without a name only under this number.
    static string FindMarker(int drive, string kind, string name)
    {
        var own = MarkerOf(drive, kind);
        if (File.Exists(own) && SameDrive(File.ReadAllText(own), name)) return own;
        // elevated, the markers left before in the user's folder are only read: one planted
        // there at most makes a drive be read through Windows
        var dirs = new List<string> { Log.Dir() };
        if (Log.Elevated) dirs.Add(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "GimboStats"));
        foreach (var f in dirs.Where(Directory.Exists).SelectMany(d => Directory.GetFiles(d, $"GimboStats.Sensors.drive*.{kind}")))
        {
            string text;
            try { text = File.ReadAllText(f); } catch { continue; }
            int t = text.IndexOf('\t');
            if (t >= 0 && text.Substring(t + 1).Trim() == name) return f;
        }
        return null;
    }

    /// A marker in the helper's own folder; an old one from the user's folder is only read.
    static bool Own(string marker) =>
        string.Equals(Path.GetDirectoryName(Path.GetFullPath(marker)), Path.GetFullPath(Log.Dir()).TrimEnd('\\'), StringComparison.OrdinalIgnoreCase);

    static bool Fresh(string marker) => marker != null && DateTime.UtcNow - File.GetLastWriteTimeUtc(marker) < AvoidFor;

    /// While the library opens the drives (it asks every one of them then).
    static string OpeningMarker(string kind) => Path.Combine(Log.Dir(), "GimboStats.Sensors.opening" + kind);

    public static void Opening(bool on)
    {
        try { if (on) File.WriteAllText(OpeningMarker(""), DateTime.Now.ToString("s")); else File.Delete(OpeningMarker("")); } catch { }
    }

    /// At start: whether to open the drives. After a second crash within the week while they were
    /// opened (the CPU and GPU, read at the same time, may have caused the first) they stay closed
    /// for a week, or every start would crash again and take the CPU and GPU readings with it.
    public static bool MayOpen(DateTime? crashAt)
    {
        try
        {
            string opening = OpeningMarker(""), suspect = OpeningMarker(".suspect"), crash = OpeningMarker(".libcrash");
            // a crash long after the drives began opening (the open hung, the helper ran on) is not theirs
            if (crashAt.HasValue && File.Exists(opening) && crashAt.Value - File.GetLastWriteTimeUtc(opening) < TimeSpan.FromMinutes(2))
            {
                if (Fresh(File.Exists(suspect) ? suspect : null))
                {
                    File.WriteAllText(crash, DateTime.Now.ToString("s"));
                    File.Delete(suspect);
                }
                else
                {
                    File.WriteAllText(suspect, DateTime.Now.ToString("s"));
                    Log.Write("the helper crashed while the drives were opened (or the CPU or GPU at the same time); a second time, and they are left out for a week");
                }
            }
            if (File.Exists(opening)) File.Delete(opening);
            if (Fresh(File.Exists(crash) ? crash : null))
            {
                Log.Write($"the helper crashed twice while the drives were opened: they are left out until {File.GetLastWriteTime(crash) + AvoidFor:yyyy-MM-dd}");
                return false;
            }
        }
        catch { }
        return true;
    }

    /// At start: the "reading" marker the last helper left. Only after a real crash (--after-crash)
    /// can that drive be the culprit (drives are read one at a time). The CPU, GPU and board may
    /// have crashed it instead, so a drive is avoided only after a second crash while reading it
    /// within the week (the first makes it a suspect).
    public static void CheckMarkers(DateTime? crashAt)
    {
        try
        {
            var dir = Log.Dir();
            foreach (var old in Directory.GetFiles(dir, "GimboStats.Sensors.drive*.crashed")) File.Delete(old);
            foreach (var old in Directory.GetFiles(dir, "GimboStats.Sensors.drive*.crash")) File.Delete(old);
            var left = Directory.GetFiles(dir, "GimboStats.Sensors.drive*.reading");
            // only a read that was under way when it crashed: one hanging for hours is not to blame
            if (crashAt.HasValue && left.Length == 1 && crashAt.Value - File.GetLastWriteTimeUtc(left[0]) < TimeSpan.FromMinutes(2))
            {
                var name = Path.GetFileName(left[0]);
                var num = name.Substring("GimboStats.Sensors.drive".Length).Split('.')[0];
                int drive = int.Parse(num, CultureInfo.InvariantCulture);
                var who = File.ReadAllText(left[0]);
                int tab = who.IndexOf('\t');
                string hwName = tab < 0 ? "" : who.Substring(tab + 1).Trim();
                var suspect = FindMarker(drive, SuspectKind, hwName);
                if (Fresh(suspect))
                {
                    File.WriteAllText(MarkerOf(drive, CrashKind), MarkerText(hwName));
                    if (Own(suspect)) File.Delete(suspect);
                    Log.Write($"drive {num}: the helper crashed again while the library read it; its SMART values come from Windows for {AvoidFor.TotalDays} days");
                }
                else
                {
                    if (suspect != null && Own(suspect)) File.Delete(suspect);
                    File.WriteAllText(MarkerOf(drive, SuspectKind), MarkerText(hwName));
                    Log.Write($"drive {num}: the helper crashed while the library read it (or another device at the same time); a second time, and it is read through Windows for {AvoidFor.TotalDays} days");
                }
            }
            foreach (var f in left) File.Delete(f);
        }
        catch { }
    }

    /// No drive thread is inside the library (waits up to `ms`); the gate stays taken, for the end.
    public static bool Quiet(int ms) => Gate.Wait(ms);

    /// The "S" lines of the last finished library read; empty for a drive read only through
    /// Windows, and after three unfinished reads in a row with the last finished one over a minute
    /// old: old temperatures must not pass for current ones. Drives waiting a few seconds for their
    /// turn keep theirs.
    public string SensorLines =>
        Volatile.Read(ref unanswered) >= 3 && Environment.TickCount - sensorAt > 60000 ? "" : sensorLines;
    volatile string sensorLines = "";
    /// reads asked for since the last one that finished, and when that one finished
    int unanswered;
    volatile int sensorAt = Environment.TickCount;

    /// not asked for this long (no window, no alert shows it): the values kept are old ones, and
    /// the batch going out right after this kick must not carry them (above the 60 s of the slow pace)
    const int StaleMs = 90000;
    int kickAt = Environment.TickCount, smartKickAt;
    bool smartKicked;
    /// SMART was asked for during a read without it: the next one brings it
    bool smartMissed;

    /// Read again if the last read is done; `withSmart`: also collect the SMART lines.
    public void Kick(bool withSmart)
    {
        int now = Environment.TickCount;
        if (Ticks.Since(kickAt, now) > StaleMs) sensorLines = "";
        if (withSmart && (!smartKicked || Ticks.Since(smartKickAt, now) > StaleMs)) lines = new string[0];
        kickAt = now;
        if (withSmart) { smartKickAt = now; smartKicked = true; }
        Interlocked.Increment(ref unanswered);
        // a read without SMART (the window closed) ends the wait for it: it starts anew next time
        if (!withSmart) Interlocked.Exchange(ref smartWaits, 0);
        // the wait for SMART starts now (a drive spinning up after hours unasked is not "no answer")
        if (withSmart && Interlocked.Increment(ref smartWaits) == 1) smartAt = Environment.TickCount;
        if (busy) { smartMissed |= withSmart; return; }
        if (avoid && !withSmart) return;
        smart = withSmart || smartMissed;
        smartMissed = false;
        busy = true;
        go.Set();
    }

    /// The SMART lines of the last read, or a "no answer" line while a read through the library
    /// hangs (waiting for another drive's read does not count).
    public string[] SmartLines()
    {
        // hanging in the library, or kept waiting by another drive's hang for over a minute:
        // its last values must not pass for current ones
        bool waiting = Volatile.Read(ref smartWaits) >= 3 && Environment.TickCount - smartAt > 60000;
        if (drive >= 0 && (waiting || (reading && Environment.TickCount - started > HungMs)))
            return new[] { string.Join("\t", "D", drive.ToString(CultureInfo.InvariantCulture), "NoResponse", "", "", "", "", "", "", "", "", "0", "", Program.Clean(Hardware.Name)) };
        return lines;
    }

    /// Drops the last values (after sleep): the next finished read brings new ones.
    public void Forget()
    {
        sensorLines = "";
        lines = new string[0];
    }

    /// The drive is gone (unplugged): its thread ends at its next turn.
    public void Stop()
    {
        stopped = true;
        go.Set();
    }

    /// SMART data of a read that is not long ago.
    public bool HasSmart => lines.Length > 0 && smartKicked && Ticks.Since(smartKickAt, Environment.TickCount) < StaleMs + 5 * 60 * 1000;

    volatile bool stopped;

    void Run()
    {
        while (true)
        {
            go.WaitOne();
            if (stopped) return;
            string[] got = null;
            // another drive hanging in the library: this read is skipped (last values stay)
            bool gate = !avoid && Gate.Wait(HungMs);
            // kept waiting by another drive (not this one's own doing)
            bool kept = !avoid && !gate;
            if (gate)
            {
                try
                {
                    try { File.WriteAllText(Marker("reading"), MarkerText(key)); } catch { }
                    started = Environment.TickCount;
                    reading = true;
                    got = ReadLibrary();
                    reading = false;
                    try { File.Delete(Marker("reading")); } catch { }
                }
                finally { Gate.Release(); }
            }
            if (smart && (got == null || got.Length == 0) && !windowsEmpty)
            {
                // the library had nothing this time (or failed): Windows' own SMART data
                if (!told && !avoid) Log.Write($"drive {drive} ({Hardware.Name}): no SMART data from the library, reading it through Windows");
                told = true;
                string[] win = windowsLines;
                if (!windowsAsked || Ticks.Since(windowsAt, Environment.TickCount) > WindowsEveryMs)
                {
                    // asks every disk: never while the library reads one (the gate)
                    win = null;
                    if (Gate.Wait(HungMs))
                    {
                        // a failed query is asked again a minute later, not every round: it can
                        // take seconds and holds the gate (the other drives) meanwhile
                        windowsAsked = true;
                        windowsAt = Environment.TickCount;
                        try { win = WmiSmart.Read(drive, Hardware.Name); }
                        finally { Gate.Release(); }
                    }
                    else kept = true;
                    if (win != null)
                    {
                        windowsLines = win;
                        windowsFailed = false;
                        // an empty answer is final
                        windowsEmpty = win.Length == 0;
                    }
                    else if (!kept)
                    {
                        // failed twice in a row: the old values are no answer any more (then
                        // "no response"), once may be a passing timeout; none at all after a pause
                        // or sleep, when they were dropped as old already (Kick, Forget)
                        if (windowsFailed || lines.Length == 0) windowsLines = null;
                        windowsFailed = true;
                    }
                }
                if (win != null && (win.Length > 0 || got == null)) got = win;
            }
            // (fresh only when values came: a drive that had them and has none now goes to
            // "no response" instead of its old ones, its temperature among them, kept for weeks)
            if (smart && !kept && (got?.Length > 0 || lines.Length == 0))
            {
                smartAt = Environment.TickCount;
                Interlocked.Exchange(ref smartWaits, 0);
            }
            if (smart && got != null && (got.Length > 0 || lines.Length == 0))
            {
                lines = got;
                // the first SMART read: show it at once instead of after the next interval
                if (!answered && got.Length > 0) { answered = true; Program.Wake.Set(); }
            }
            busy = false;
        }
    }

    /// One read through the library; an access violation in a driver call is caught too (it
    /// would end the helper). Null: it failed.
    [System.Runtime.ExceptionServices.HandleProcessCorruptedStateExceptions, System.Security.SecurityCritical]
    string[] ReadLibrary()
    {
        try
        {
            Hardware.Update();
            var s = new StringWriter(CultureInfo.InvariantCulture) { NewLine = "\n" };
            Program.Emit(s, Hardware, false);
            sensorLines = s.ToString();
            sensorAt = Environment.TickCount;
            Interlocked.Exchange(ref unanswered, 0);
            if (!smart) return new string[0];
            var w = new StringWriter(CultureInfo.InvariantCulture) { NewLine = "\n" };
            Program.EmitSmart(w, Hardware);
            return w.ToString().Split(new[] { '\n' }, StringSplitOptions.RemoveEmptyEntries);
        }
        catch (Exception e)
        {
            Log.Once("drive " + drive, $"drive {drive} ({Hardware.Name}): {e.GetType().Name}: {e.Message}");
            return null;
        }
    }
}

/// SMART through Windows (WMI root\wmi, what Windows itself checks for failing disks): the
/// attribute table of ATA/SATA drives with thresholds and the drive's own failure prediction.
/// Needs administrator rights; NVMe drives are not listed there.
static class WmiSmart
{
    /// Attribute IDs as DiskInfoToolkit names them (Gimbo Stats explains these).
    static readonly System.Collections.Generic.Dictionary<int, string> Kinds = new System.Collections.Generic.Dictionary<int, string>
    {
        { 1, "ReadErrorRate" }, { 3, "SpinUpTime" }, { 4, "StartStopCount" }, { 5, "ReallocatedSectorsCount" },
        { 7, "SeekErrorRate" }, { 9, "PowerOnHours" }, { 12, "PowerCycleCount" }, { 188, "CommandTimeout" },
        { 190, "AirflowTemperature" }, { 193, "LoadUnloadCycleCount" }, { 194, "Temperature" },
        { 196, "ReallocationEventCount" }, { 197, "PendingSectorCount" }, { 198, "UncorrectableSectorCount" },
        { 199, "CRCErrorCount" },
    };

    /// Names of common attributes without an explanation in Gimbo Stats.
    static readonly System.Collections.Generic.Dictionary<int, string> Names = new System.Collections.Generic.Dictionary<int, string>
    {
        { 2, "Throughput Performance" }, { 8, "Seek Time Performance" }, { 10, "Spin Retry Count" },
        { 11, "Calibration Retry Count" }, { 191, "G-Sense Error Rate" }, { 192, "Power-off Retract Count" },
        { 200, "Write Error Rate" }, { 240, "Head Flying Hours" }, { 241, "Total LBAs Written" }, { 242, "Total LBAs Read" },
    };

    /// The drive's D and A lines; empty: Windows has no SMART data for it; null: the query
    /// failed (asked again later).
    public static string[] Read(int drive, string model)
    {
        if (drive < 0) return new string[0];
        try
        {
            string pnp = null;
            using (var s = new System.Management.ManagementObjectSearcher(@"root\cimv2",$"SELECT PNPDeviceID FROM Win32_DiskDrive WHERE Index = {drive}", Options()))
            using (var all = s.Get())
                foreach (System.Management.ManagementObject o in all)
                    using (o) pnp = o["PNPDeviceID"] as string;
            if (string.IsNullOrEmpty(pnp)) return new string[0];
            byte[] data = Find("MSStorageDriver_FailurePredictData", pnp, "VendorSpecific") as byte[];
            if (data == null || data.Length < 362) return new string[0];
            byte[] thr = Find("MSStorageDriver_FailurePredictThresholds", pnp, "VendorSpecific") as byte[];
            bool failing = Find("MSStorageDriver_FailurePredictStatus", pnp, "PredictFailure") as bool? ?? false;

            var attrs = new System.Collections.Generic.List<string>();
            ulong hours = 0, cycles = 0;
            int temp = 0;
            string d = drive.ToString(CultureInfo.InvariantCulture);
            for (int i = 0; i < 30; i++)
            {
                int at = 2 + i * 12;
                int id = data[at];
                if (id == 0) continue;
                int cur = data[at + 3], worst = data[at + 4];
                ulong raw = 0;
                for (int b = 5; b >= 0; b--) raw = (raw << 8) | data[at + 5 + b];
                int limit = 0;
                if (thr != null)
                    for (int j = 0; j < 30 && 2 + j * 12 + 1 < thr.Length; j++)
                        if (thr[2 + j * 12] == id) { limit = thr[2 + j * 12 + 1]; break; }
                if (id == 9) hours = raw & 0xFFFFFFFF;
                if (id == 12) cycles = raw & 0xFFFFFFFF;
                if (id == 194 || (id == 190 && temp == 0)) temp = (int)(raw & 0xFF);
                Kinds.TryGetValue(id, out var kind);
                Names.TryGetValue(id, out var name);
                attrs.Add(string.Join("\t", "A", d, id.ToString(CultureInfo.InvariantCulture), kind ?? "", name ?? "",
                    cur.ToString(CultureInfo.InvariantCulture), worst.ToString(CultureInfo.InvariantCulture),
                    limit.ToString(CultureInfo.InvariantCulture), raw.ToString(CultureInfo.InvariantCulture)));
            }
            string n(ulong v) => v.ToString(CultureInfo.InvariantCulture);
            var lines = new System.Collections.Generic.List<string>
            {
                string.Join("\t", "D", d, failing ? "Bad" : "Unknown", "", n(hours), n(cycles), "", "",
                    temp > 0 && temp < 100 ? temp.ToString(CultureInfo.InvariantCulture) : "", "", "", "0", "",
                    // (the name the app matches, as on the library's line)
                    Program.Clean(model)),
            };
            lines.AddRange(attrs);
            return lines.ToArray();
        }
        catch (Exception e)
        {
            Log.Once("wmi " + drive, $"drive {drive}: SMART through Windows failed: {e.GetType().Name}: {e.Message}");
            return null;
        }
    }

    /// A query that cannot hang the drive's thread for long.
    static System.Management.EnumerationOptions Options() =>
        new System.Management.EnumerationOptions { Timeout = TimeSpan.FromSeconds(10), ReturnImmediately = true, Rewindable = false };

    /// A property of the root\wmi instance of class `cls` that belongs to the device `pnp`
    /// (its InstanceName is the device ID with "_0" behind it).
    static object Find(string cls, string pnp, string prop)
    {
        // "<device ID>_0": the device ID alone could also begin another drive's
        string want = pnp + "_";
        using (var s = new System.Management.ManagementObjectSearcher(@"root\wmi", $"SELECT InstanceName, {prop} FROM {cls}", Options()))
        using (var all = s.Get())
            foreach (System.Management.ManagementObject o in all)
                using (o)
                {
                    var inst = o["InstanceName"] as string ?? "";
                    if (inst.StartsWith(want, StringComparison.OrdinalIgnoreCase)) return o[prop];
                }
        return null;
    }
}

/// sensors.log next to the log of Gimbo Stats: why a drive could not be read. Kept small.
static class Log
{
    static readonly object Gate = new object();

    internal static readonly bool Elevated = IsElevated();

    static bool IsElevated()
    {
        using (var me = WindowsIdentity.GetCurrent()) return new WindowsPrincipal(me).IsInRole(WindowsBuiltInRole.Administrator);
    }

    /// The folder of Gimbo Stats' own files (also the crash markers: a cleaned-up temp folder
    /// would lose them, and a drive that crashes the helper would be tried again). Elevated: the
    /// helper's own folder, as files are deleted and replaced here and the user's folders can be
    /// redirected (a junction) onto any file.
    public static string Dir()
    {
        if (Elevated) return AppDomain.CurrentDomain.BaseDirectory;
        string dir = Environment.GetEnvironmentVariable("GIMBO_STATS_HOME");
        if (string.IsNullOrEmpty(dir)) dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "GimboStats");
        Directory.CreateDirectory(dir);
        return dir;
    }

    public static void Write(string text)
    {
        try
        {
            string path = Path.Combine(Dir(), "sensors.log");
            lock (Gate)
            {
                if (File.Exists(path) && new FileInfo(path).Length > 256 * 1024) File.Delete(path);
                File.AppendAllText(path, "[" + DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss", CultureInfo.InvariantCulture) + "] " + text + "\r\n");
            }
        }
        catch { }
    }

    static readonly System.Collections.Generic.HashSet<string> Seen = new System.Collections.Generic.HashSet<string>();

    /// Written once per key and helper run: a failure that repeats every round fills no log.
    public static void Once(string key, string text)
    {
        lock (Seen) if (!Seen.Add(key)) return;
        Write(text);
    }
}

/// Handles of the helper itself (see RunSensors).
static class Native
{
    public const int StdInput = -10, StdOutput = -11;
    const uint ProtectFromClose = 2, StillActive = 259;

    [System.Runtime.InteropServices.DllImport("kernel32.dll")]
    public static extern IntPtr GetStdHandle(int which);

    [System.Runtime.InteropServices.DllImport("kernel32.dll")]
    static extern bool SetHandleInformation(IntPtr handle, uint mask, uint flags);

    [System.Runtime.InteropServices.DllImport("kernel32.dll")]
    static extern bool GetExitCodeProcess(IntPtr process, out uint code);

    /// CloseHandle on it fails from now on (the process ending still releases it).
    public static void Protect(IntPtr handle)
    {
        if (handle != IntPtr.Zero && handle != new IntPtr(-1)) SetHandleInformation(handle, ProtectFromClose, ProtectFromClose);
    }

    /// The process still runs; when that cannot be told, it is taken as running (the job object
    /// of Gimbo Stats ends the helper with it anyway).
    public static bool Running(Process p)
    {
        try { return !GetExitCodeProcess(p.Handle, out uint code) || code == StillActive; }
        catch { return true; }
    }

    /// The exit code of an ended process, for the log.
    public static string ExitCode(Process p)
    {
        try { return GetExitCodeProcess(p.Handle, out uint code) ? $"exit code {code} (0x{code:X8})" : "exit code unknown"; }
        catch (Exception e) { return "exit code unknown: " + e.GetType().Name; }
    }
}
