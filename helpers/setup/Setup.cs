// Gimbo Stats Setup: the portable package it carries is unpacked to a temporary folder and its
// GimboStats.exe installs itself from there ("--install": the program for this account under
// %LOCALAPPDATA%\Programs\Gimbo Stats, the Start menu entry, the entry under Settings > Apps, the
// question about starting with Windows). The installation itself is the program's own, the same
// as Install.cmd in the portable package; this file only brings it as one download.
//
//   GimboStats-Setup-<version>-x64.exe            asks about starting with Windows, starts it
//   GimboStats-Setup-<version>-x64.exe --quiet    no questions (winget, scripts); /S, /silent,
//                                                 /quiet and /verysilent are understood too
//
// The exit code is the one of the installation (0: installed).

using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;

static class Setup
{
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    static extern int MessageBoxW(IntPtr owner, string text, string caption, uint type);

    const uint MB_ICONWARNING = 0x30;

    static readonly string[] QuietSwitches = { "--quiet", "/quiet", "/q", "/s", "/silent", "/verysilent", "-s" };

    static int Main(string[] args)
    {
        bool quiet = args.Any(a => QuietSwitches.Contains(a.Trim().ToLowerInvariant()));
        string tmp = Path.Combine(Path.GetTempPath(), "GimboStats-Setup-" + Guid.NewGuid().ToString("N").Substring(0, 12));
        try
        {
            Unpack(tmp);
            string exe = Path.Combine(tmp, "GimboStats.exe");
            if (!File.Exists(exe)) throw new FileNotFoundException("GimboStats.exe is missing in the setup", exe);
            var psi = new ProcessStartInfo(exe, quiet ? "--install --quiet" : "--install") { UseShellExecute = false, WorkingDirectory = tmp };
            using (var p = Process.Start(psi))
            {
                p.WaitForExit();
                return p.ExitCode;
            }
        }
        catch (Exception e)
        {
            if (!quiet)
            {
                bool de = CultureInfo.CurrentUICulture.TwoLetterISOLanguageName == "de";
                string text = (de ? "Gimbo Stats konnte nicht installiert werden:" : "Gimbo Stats could not be installed:") + "\n\n" + e.Message;
                MessageBoxW(IntPtr.Zero, text, "Gimbo Stats Setup", MB_ICONWARNING);
            }
            return 1;
        }
        finally
        {
            // the installed copy runs from its own folder: the unpacked one goes (a virus scanner
            // may hold a file of it for a moment)
            for (int i = 0; i < 10 && Directory.Exists(tmp); i++)
            {
                try { Directory.Delete(tmp, true); }
                catch { Thread.Sleep(300); }
            }
        }
    }

    /// The package inside this file, unpacked into `dir` (nothing outside it, whatever the names
    /// in the archive say).
    static void Unpack(string dir)
    {
        using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream("payload.zip"))
        {
            if (s == null) throw new InvalidDataException("the setup carries no package");
            using (var zip = new ZipArchive(s, ZipArchiveMode.Read))
            {
                string root = Path.GetFullPath(dir) + Path.DirectorySeparatorChar;
                foreach (ZipArchiveEntry e in zip.Entries)
                {
                    string dest = Path.GetFullPath(Path.Combine(dir, e.FullName));
                    if (!dest.StartsWith(root, StringComparison.OrdinalIgnoreCase)) continue;
                    if (e.FullName.EndsWith("/") || e.FullName.EndsWith("\\"))
                    {
                        Directory.CreateDirectory(dest);
                        continue;
                    }
                    Directory.CreateDirectory(Path.GetDirectoryName(dest));
                    e.ExtractToFile(dest, true);
                }
            }
        }
    }
}
