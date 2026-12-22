// The memory timings the memory controller of an AMD Ryzen (family 17h and later) really runs,
// read once from its unified memory controllers (UMC) through the AMDFamily17 PawnIO module of
// LibreHardwareMonitorLib. Read only, needs administrator rights and PawnIO; on any other CPU
// (or when a value looks wrong) nothing is reported, never a guess.
//
// Register layout (UMC n at SMN 0x50000 + n * 0x100000), as documented by AMD's PPR and used by
// tools such as ZenTimings:
//   0x200  bit 10 Cmd2T (command rate 2T), bit 11 GearDownEn (DDR4 only: with DDR5 these bits
//          hold part of the clock, and the app leaves both out)
//   0x204  [5:0] tCL, [14:8] tRAS, [21:16] tRCDRD, [29:24] tRCDWR
//   0x208  [7:0] tRC, [21:16] tRP
//
// Output, one line per populated channel:   M <channel> <tCL> <tRCDRD> <tRCDWR> <tRP> <tRAS> <tRC> <cmd 1|2> <gdm 0|1>

using System;
using System.Collections.Generic;
using System.IO;
using System.Threading;

static class MemTimings
{
    const uint UmcBase = 0x50000;
    const uint UmcStep = 0x100000;

    public static List<string> Read()
    {
        var lines = new List<string>();
        object module = null;
        Mutex pci = null;
        try
        {
            var asm = typeof(LibreHardwareMonitor.Hardware.Computer).Assembly;
            var type = asm.GetType("LibreHardwareMonitor.PawnIo.AmdFamily17");
            var read = type?.GetMethod("ReadSmn", new[] { typeof(uint) });
            if (read == null) return lines;
            module = Activator.CreateInstance(type);
            Func<uint, uint> smn = a => (uint)read.Invoke(module, new object[] { a });
            // the library serialises PCI / SMN access between programs with this mutex
            try { pci = new Mutex(false, @"Global\Access_PCI"); } catch { pci = null; }
            bool held = pci == null;
            try { held = held || pci.WaitOne(500); } catch (AbandonedMutexException) { held = true; }
            if (!held) return lines;
            try
            {
                for (uint ch = 0; ch < 12; ch++)
                {
                    uint b = UmcBase + ch * UmcStep;
                    // switched off, or no module on either chip select: an empty channel can hold
                    // default timings that look real (as ZenTimings checks)
                    if (((smn(b + 0xDF0) >> 19) & 1) != 0 || ((smn(b) | smn(b + 8)) & 1) == 0) continue;
                    uint t1 = smn(b + 0x204);
                    if (t1 == 0 || t1 == 0xFFFFFFFF) continue;
                    uint t2 = smn(b + 0x208);
                    uint cfg = smn(b + 0x200);
                    uint cl = t1 & 0x3F, ras = (t1 >> 8) & 0x7F, rcdrd = (t1 >> 16) & 0x3F, rcdwr = (t1 >> 24) & 0x3F;
                    uint rc = t2 & 0xFF, rp = (t2 >> 16) & 0x3F;
                    // a channel without memory (or another layout) reads as zeros or nonsense
                    if (cl < 4 || cl > 80 || rcdrd < 4 || rcdrd > 100 || rp < 4 || rp > 100 || ras < 8) continue;
                    uint cmd = ((cfg >> 10) & 1) == 1 ? 2u : 1u;
                    uint gdm = (cfg >> 11) & 1;
                    lines.Add(string.Join("\t", "M", ch, cl, rcdrd, rcdwr, rp, ras, rc, cmd, gdm));
                }
            }
            finally
            {
                if (pci != null) try { pci.ReleaseMutex(); } catch { }
            }
        }
        catch
        {
            // not an AMD CPU, no PawnIO, no rights: no timings
        }
        finally
        {
            try { module?.GetType().GetMethod("Close")?.Invoke(module, null); } catch { }
            pci?.Dispose();
        }
        return lines;
    }

    /// `--mem-timings`: print the lines and end (for checking a machine by hand).
    public static int Print()
    {
        var o = new StreamWriter(Console.OpenStandardOutput()) { NewLine = "\n" };
        foreach (var l in Read()) o.WriteLine(l);
        // and what the library reads from the modules' SPD chips
        var c = new LibreHardwareMonitor.Hardware.Computer { IsMemoryEnabled = true };
        try
        {
            c.Open();
            foreach (var hw in c.Hardware)
            {
                hw.Update();
                foreach (var s in hw.Sensors)
                    o.WriteLine(string.Join("\t", "D", hw.HardwareType, hw.Name, s.SensorType, s.Name, s.Value?.ToString(System.Globalization.CultureInfo.InvariantCulture) ?? "-"));
            }
        }
        catch (Exception e) { o.WriteLine("ERR\t" + e.Message); }
        finally { try { c.Close(); } catch { } }
        o.Flush();
        return 0;
    }
}
