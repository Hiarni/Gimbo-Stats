// Gimbo Stats Setup: unpacks the portable package it carries to a temporary folder and runs its
// GimboStats.exe --install (per user under %LOCALAPPDATA%\Programs\Gimbo Stats, Start menu entry,
// entry under Settings > Apps, question about starting with Windows), as Install.cmd does.
//
//   GimboStats-Setup-<version>-x64.exe            asks about starting with Windows, starts it
//   GimboStats-Setup-<version>-x64.exe --quiet    no questions (scripts); /S, /silent,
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
using System.Security.AccessControl;
using System.Security.Principal;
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
        bool elevated = Elevated();
        // elevated: under the Windows temp folder, in a folder only administrators can change (the
        // user's %TEMP% is open to every program of the user, and the package then runs elevated)
        string root = elevated ? Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Windows), "Temp") : Path.GetTempPath();
        string tmp = Path.Combine(root, "GimboStats-Setup-" + Guid.NewGuid().ToString("N").Substring(0, 12));
        try
        {
            if (elevated) Directory.CreateDirectory(tmp, AdminsOnly());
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

    static bool Elevated()
    {
        using (var id = WindowsIdentity.GetCurrent()) return new WindowsPrincipal(id).IsInRole(WindowsBuiltInRole.Administrator);
    }

    static DirectorySecurity AdminsOnly()
    {
        var sec = new DirectorySecurity();
        sec.SetAccessRuleProtection(true, false);
        foreach (var sid in new[] { WellKnownSidType.BuiltinAdministratorsSid, WellKnownSidType.LocalSystemSid })
            sec.AddAccessRule(new FileSystemAccessRule(new SecurityIdentifier(sid, null), FileSystemRights.FullControl,
                InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit, PropagationFlags.None, AccessControlType.Allow));
        return sec;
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
