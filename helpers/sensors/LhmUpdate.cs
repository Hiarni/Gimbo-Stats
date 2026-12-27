// Update of LibreHardwareMonitorLib (and the packages it needs) from nuget.org, started only by a
// click in the settings of Gimbo Stats, which stops the sensor helper first.
//
//   --lhm-check            prints  I <installed>  and  L <latest stable listed version>
//   --lhm-update [version] downloads, verifies, swaps the DLLs next to this executable, tests the
//                          helper with them and restores the old files when anything fails
//
// Output lines (tab-separated):  I / L <version>, P <step>, OK <version>, ERR <code> <detail>
// Codes: net (nuget.org not reachable), hash (a download does not match its published SHA-512),
// access (no write access to the folder), test (the helper does not work with the new files),
// other.
//
// Nothing of LibreHardwareMonitorLib is loaded here: the files can be replaced while this runs.

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Reflection;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Threading;
using System.Web.Script.Serialization;
using System.Xml.Linq;

static class LhmUpdate
{
    internal const string Root = "LibreHardwareMonitorLib";
    const string Flat = "https://api.nuget.org/v3-flatcontainer/";
    const string Registration = "https://api.nuget.org/v3/registration5-gz-semver2/";
    const int MaxPackage = 32 * 1024 * 1024;
    const int MaxPackages = 60;

    // shared with AppUpdate (same assembly, one updater per process)
    internal sealed class Fail : Exception
    {
        public readonly string Code;
        public Fail(string code, string detail) : base(detail) { Code = code; }
    }

    internal static readonly TextWriter Out = new StreamWriter(Console.OpenStandardOutput(), new UTF8Encoding(false)) { AutoFlush = true, NewLine = "\n" };

    internal static void Line(params string[] parts) => Out.WriteLine(string.Join("\t", parts.Select(p => (p ?? "").Replace('\t', ' ').Replace('\n', ' ').Replace('\r', ' '))));

    internal static string Dir => AppDomain.CurrentDomain.BaseDirectory;

    public static int Check()
    {
        try
        {
            Line("I", Installed());
            Line("L", LatestStable());
            return 0;
        }
        catch (Fail f) { Line("ERR", f.Code, f.Message); }
        catch (Exception e) { Line("ERR", Code(e), e.Message); }
        return 1;
    }

    public static int Install(string wanted)
    {
        string staging = null;
        string backup = Path.Combine(Dir, "lhm-backup");
        bool swapped = false;
        try
        {
            // a backup without the "done" mark is the rest of an update that failed and could not
            // be undone then (a virus scanner held a file): undone now, before it is replaced
            if (Directory.Exists(backup) && !File.Exists(Path.Combine(backup, Done)))
            {
                Restore(backup);
                if (Directory.Exists(backup)) throw new Fail("other", "an earlier update could not be undone yet (a file is in use)");
            }
            string installed = Installed();
            string target = string.IsNullOrEmpty(wanted) ? LatestStable() : Normalize(wanted);
            if (Compare(target, installed) <= 0)
            {
                // nothing newer; the binding redirects are written anew all the same, so asking
                // again repairs a config that an app update replaced
                try { WriteConfig(); } catch { }
                Line("OK", installed);
                return 0;
            }
            Writable();

            // every package of the new version and what it needs, lowest applicable versions
            Line("P", "download");
            var want = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase) { [Root] = target };
            var packages = new Dictionary<string, byte[]>(StringComparer.OrdinalIgnoreCase);
            var todo = new Queue<string>();
            todo.Enqueue(Root);
            int fetched = 0;
            while (todo.Count > 0)
            {
                string id = todo.Dequeue();
                string version = want[id];
                string key = id + "/" + version;
                if (packages.ContainsKey(key)) continue;
                if (++fetched > MaxPackages) throw new Fail("other", "too many packages");
                byte[] nupkg = Download(id, version);
                packages[key] = nupkg;
                foreach (var dep in Dependencies(nupkg))
                {
                    if (!want.TryGetValue(dep.Key, out var have) || Compare(dep.Value, have) > 0)
                    {
                        want[dep.Key] = dep.Value;
                        todo.Enqueue(dep.Key);
                    }
                }
            }

            // the DLLs for .NET Framework 4.8 x64 of the final versions
            Line("P", "verify");
            // next to the libraries, not in %TEMP%: a folder any program of the user can write
            // to would let one swap a DLL between the check and the copy into a folder that
            // runs with administrator rights
            staging = Path.Combine(Dir, "lhm-staging");
            if (Directory.Exists(staging)) Directory.Delete(staging, true);
            Directory.CreateDirectory(staging);
            foreach (var w in want)
            {
                Extract(packages[w.Key + "/" + w.Value], staging);
            }
            if (!File.Exists(Path.Combine(staging, Root + ".dll"))) throw new Fail("other", "no .NET Framework build in the package");

            // keep the current files, then put the new ones in place
            Line("P", "install");
            if (Directory.Exists(backup)) Directory.Delete(backup, true);
            // copied to a folder of its own first: a backup cut short (the PC went off) would
            // count as whole, and putting it back would delete the libraries it lacks
            string partial = backup + ".tmp";
            if (Directory.Exists(partial)) Directory.Delete(partial, true);
            Directory.CreateDirectory(partial);
            foreach (var f in Directory.GetFiles(Dir, "*.dll").Concat(Directory.GetFiles(Dir, "*.exe.config")))
                CopyRetry(f, Path.Combine(partial, Path.GetFileName(f)));
            Directory.Move(partial, backup);
            swapped = true;
            foreach (var f in Directory.GetFiles(staging, "*.dll"))
            {
                string dest = Path.Combine(Dir, Path.GetFileName(f));
                // never older than what is there (another library may need the newer one)
                if (File.Exists(dest) && FileVersion(dest) > FileVersion(f) && !Path.GetFileName(f).Equals(Root + ".dll", StringComparison.OrdinalIgnoreCase))
                    continue;
                CopyRetry(f, dest);
            }
            WriteConfig();

            Line("P", "test");
            if (!SelfTest()) throw new Fail("test", "the sensor helper does not work with " + target);

            // done: a backup folder a virus scanner holds for a moment must not undo the update
            // (marked done first, so the next update does not take it for one to undo)
            swapped = false;
            try
            {
                File.WriteAllText(Path.Combine(backup, Done), "");
                // the mark goes last: a file a virus scanner holds must not leave a backup without it
                foreach (var f in Directory.GetFiles(backup)) if (Path.GetFileName(f) != Done) File.Delete(f);
                Directory.Delete(backup, true);
            }
            catch { }
            Line("OK", target);
            return 0;
        }
        catch (Exception e)
        {
            var f = e as Fail;
            if (swapped) Restore(backup);
            Line("ERR", f?.Code ?? Code(e), e.Message);
            return 1;
        }
        finally
        {
            try { if (staging != null && Directory.Exists(staging)) Directory.Delete(staging, true); } catch { }
        }
    }

    /// In the backup folder: the update it was kept for succeeded.
    internal const string Done = "done";

    internal static string Code(Exception e)
    {
        if (e is WebException) return "net";
        if (e is UnauthorizedAccessException) return "access";
        return "other";
    }

    /// The version of the library next to this executable ("0.9.6").
    static string Installed()
    {
        string path = Path.Combine(Dir, Root + ".dll");
        if (!File.Exists(path)) return "0";
        var v = FileVersionInfo.GetVersionInfo(path);
        string s = (v.ProductVersion ?? "").Split('+')[0].Trim();
        return string.IsNullOrEmpty(s) ? Normalize(v.FileVersion ?? "0") : Normalize(s);
    }

    internal static Version FileVersion(string path)
    {
        var v = FileVersionInfo.GetVersionInfo(path);
        return new Version(v.FileMajorPart, v.FileMinorPart, v.FileBuildPart, v.FilePrivatePart);
    }

    /// The newest listed release (no pre-release) on nuget.org.
    static string LatestStable()
    {
        var index = Json(Get(Registration + Root.ToLowerInvariant() + "/index.json", 4 * 1024 * 1024));
        string best = null;
        foreach (Dictionary<string, object> page in List(index, "items"))
        {
            // small registrations carry their versions inline, larger ones on separate pages
            var items = page.ContainsKey("items") ? List(page, "items").ToArray() : List(Json(Get((string)page["@id"], 4 * 1024 * 1024)), "items").ToArray();
            foreach (Dictionary<string, object> leaf in items)
            {
                if (!(leaf["catalogEntry"] is Dictionary<string, object> entry)) continue;
                string v = entry["version"] as string;
                bool listed = !entry.ContainsKey("listed") || !(entry["listed"] is bool b) || b;
                if (v == null || !listed || v.Contains("-")) continue;
                if (best == null || Compare(v, best) > 0) best = Normalize(v);
            }
        }
        if (best == null) throw new Fail("net", "no release found");
        return best;
    }

    /// The package, checked against the SHA-512 nuget.org publishes for it.
    static byte[] Download(string id, string version)
    {
        string lid = id.ToLowerInvariant();
        string v = Normalize(version).ToLowerInvariant();
        var leaf = Json(Get(Registration + lid + "/" + v + ".json", 1024 * 1024));
        var catalog = Json(Get((string)leaf["catalogEntry"], 4 * 1024 * 1024));
        string algorithm = catalog.ContainsKey("packageHashAlgorithm") ? (string)catalog["packageHashAlgorithm"] : "";
        string hash = catalog.ContainsKey("packageHash") ? (string)catalog["packageHash"] : "";
        if (!algorithm.Equals("SHA512", StringComparison.OrdinalIgnoreCase) || hash.Length == 0)
            throw new Fail("hash", "no SHA-512 published for " + id + " " + v);
        byte[] data = Get(Flat + lid + "/" + v + "/" + lid + "." + v + ".nupkg", MaxPackage);
        using (var sha = SHA512.Create())
        {
            if (Convert.ToBase64String(sha.ComputeHash(data)) != hash)
                throw new Fail("hash", id + " " + v);
        }
        return data;
    }

    /// Dependencies for .NET Framework 4.8 from the package's nuspec: id -> lowest version.
    static Dictionary<string, string> Dependencies(byte[] nupkg)
    {
        var result = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        using (var zip = new ZipArchive(new MemoryStream(nupkg), ZipArchiveMode.Read))
        {
            var spec = zip.Entries.FirstOrDefault(e => !e.FullName.Contains("/") && e.FullName.EndsWith(".nuspec", StringComparison.OrdinalIgnoreCase));
            if (spec == null) return result;
            XDocument doc;
            using (var s = spec.Open()) doc = XDocument.Load(s);
            var deps = doc.Descendants().FirstOrDefault(e => e.Name.LocalName == "dependencies");
            if (deps == null) return result;
            var groups = deps.Elements().Where(e => e.Name.LocalName == "group").ToList();
            IEnumerable<XElement> chosen;
            if (groups.Count == 0)
            {
                chosen = deps.Elements().Where(e => e.Name.LocalName == "dependency");
            }
            else
            {
                var best = groups.Select(g => new { g, rank = Rank((string)g.Attribute("targetFramework") ?? "") })
                                 .Where(x => x.rank >= 0).OrderByDescending(x => x.rank).FirstOrDefault();
                if (best == null) return result;
                chosen = best.g.Elements().Where(e => e.Name.LocalName == "dependency");
            }
            foreach (var d in chosen)
            {
                string id = (string)d.Attribute("id");
                string range = (string)d.Attribute("version") ?? "0";
                if (string.IsNullOrEmpty(id)) continue;
                // "1.2.3", "[1.2.3, )", "[1.2.3]": the lowest version that fits
                string min = range.Trim('[', ']', '(', ')', ' ').Split(',')[0].Trim();
                result[id] = Normalize(string.IsNullOrEmpty(min) ? "0" : min);
            }
        }
        return result;
    }

    /// The DLLs of the best folder for .NET Framework 4.8 x64 (runtime-specific first).
    static void Extract(byte[] nupkg, string staging)
    {
        using (var zip = new ZipArchive(new MemoryStream(nupkg), ZipArchiveMode.Read))
        {
            var files = zip.Entries.Where(e => !e.FullName.EndsWith("/")).ToList();
            foreach (var prefix in new[] { "runtimes/win-x64/lib/", "runtimes/win/lib/", "lib/" })
            {
                var folders = files.Where(e => e.FullName.StartsWith(prefix, StringComparison.OrdinalIgnoreCase))
                                   .Select(e => Folder(e.FullName.Substring(prefix.Length)))
                                   .Distinct(StringComparer.OrdinalIgnoreCase)
                                   .Select(f => new { f, rank = Rank(f) })
                                   .Where(x => x.rank >= 0).OrderByDescending(x => x.rank).ToList();
                if (folders.Count == 0) continue;
                string dir = prefix + (folders[0].f.Length > 0 ? folders[0].f + "/" : "");
                foreach (var e in files.Where(e => e.FullName.StartsWith(dir, StringComparison.OrdinalIgnoreCase)))
                {
                    string rest = e.FullName.Substring(dir.Length);
                    // only the assemblies themselves: no resources in sub folders, no "_._" markers
                    if (rest.Contains("/") || !rest.EndsWith(".dll", StringComparison.OrdinalIgnoreCase)) continue;
                    using (var s = e.Open())
                    using (var f = File.Create(Path.Combine(staging, Path.GetFileName(rest))))
                        s.CopyTo(f);
                }
                return;
            }
        }
    }

    /// "net472/X.dll" -> "net472"; "X.dll" (no framework folder) -> "".
    static string Folder(string rest)
    {
        int i = rest.IndexOf('/');
        return i < 0 ? "" : rest.Substring(0, i);
    }

    /// How well a target framework fits .NET Framework 4.8: higher is better, -1 not at all.
    static int Rank(string tfm)
    {
        string t = tfm.Trim().ToLowerInvariant().Replace(" ", "");
        if (t.Length == 0 || t == "any") return 1;
        string digits = null;
        if (t.StartsWith(".netframework")) digits = t.Substring(".netframework".Length).Replace(".", "");
        else if (t.StartsWith("net") && t.Length > 3 && char.IsDigit(t[3]) && !t.Contains(".")) digits = t.Substring(3);
        if (digits != null)
        {
            digits = new string(digits.TakeWhile(char.IsDigit).ToArray());
            if (digits.Length == 0) return -1;
            int v = int.Parse(digits.PadRight(3, '0').Substring(0, 3));
            return v <= 480 ? 1000 + v : -1;
        }
        string std = null;
        if (t.StartsWith(".netstandard")) std = t.Substring(".netstandard".Length);
        else if (t.StartsWith("netstandard")) std = t.Substring("netstandard".Length);
        if (std != null && Version.TryParse(std.Contains(".") ? std : std + ".0", out var sv))
            return sv <= new Version(2, 0) ? 500 + sv.Major * 10 + sv.Minor : -1;
        return -1;
    }

    static void Writable()
    {
        string probe = Path.Combine(Dir, "lhm-write-test.tmp");
        try
        {
            File.WriteAllText(probe, "");
            File.Delete(probe);
        }
        catch (Exception e) when (e is UnauthorizedAccessException || e is IOException)
        {
            throw new Fail("access", Dir);
        }
    }

    static void CopyRetry(string from, string to)
    {
        for (int i = 0; ; i++)
        {
            try
            {
                if (File.Exists(to)) File.SetAttributes(to, FileAttributes.Normal);
                File.Copy(from, to, true);
                File.SetAttributes(to, FileAttributes.Normal);
                // on the disk before the backup goes: a power cut could leave a file of zeros
                using (var s = new FileStream(to, FileMode.Open, FileAccess.Write, FileShare.Read)) s.Flush(true);
                return;
            }
            catch (IOException) when (i < 10)
            {
                Thread.Sleep(500); // a helper that is just ending, a virus scanner
            }
        }
    }

    /// The configuration with a binding redirect for every strong-named assembly in the folder,
    /// so libraries built against older versions of them load the ones that are here.
    static void WriteConfig()
    {
        string path = Assembly.GetEntryAssembly().Location + ".config";
        XNamespace asm = "urn:schemas-microsoft-com:asm.v1";
        var binding = new XElement(asm + "assemblyBinding");
        foreach (var f in Directory.GetFiles(Dir, "*.dll").OrderBy(x => Path.GetFileName(x), StringComparer.OrdinalIgnoreCase))
        {
            AssemblyName n;
            try { n = AssemblyName.GetAssemblyName(f); } catch { continue; }
            byte[] token = n.GetPublicKeyToken();
            if (token == null || token.Length == 0 || n.Version == null) continue;
            binding.Add(new XElement(asm + "dependentAssembly",
                new XElement(asm + "assemblyIdentity", new XAttribute("name", n.Name), new XAttribute("publicKeyToken", string.Concat(token.Select(b => b.ToString("x2")))), new XAttribute("culture", "neutral")),
                new XElement(asm + "bindingRedirect", new XAttribute("oldVersion", "0.0.0.0-" + n.Version), new XAttribute("newVersion", n.Version.ToString()))));
        }
        var doc = new XDocument(new XDeclaration("1.0", "utf-8", null),
            new XElement("configuration",
                new XElement("startup", new XElement("supportedRuntime", new XAttribute("version", "v4.0"), new XAttribute("sku", ".NETFramework,Version=v4.8"))),
                new XElement("runtime", binding)));
        // the runtime reads this file before Main: half a file after a power cut would keep the
        // helper from starting at all, the repair modes too
        string tmp = path + ".tmp";
        using (var fs = new FileStream(tmp, FileMode.Create, FileAccess.Write))
        {
            doc.Save(fs);
            fs.Flush(true);
        }
        if (File.Exists(path)) File.Replace(tmp, path, null);
        else File.Move(tmp, path);
    }

    /// The helper with the new files: it must start and deliver a complete batch.
    static bool SelfTest()
    {
        // GIMBO_STATS_LHM_FAIL_TEST=1: a failing test, for checking the restore
        if (Environment.GetEnvironmentVariable("GIMBO_STATS_LHM_FAIL_TEST") == "1") return false;
        var psi = new ProcessStartInfo(Assembly.GetEntryAssembly().Location, "--interval 1000 --parent " + Process.GetCurrentProcess().Id)
        {
            UseShellExecute = false,
            RedirectStandardOutput = true,
            CreateNoWindow = true,
            WorkingDirectory = Dir,
        };
        using (var p = Process.Start(psi))
        {
            bool header = false, batch = false;
            var done = new ManualResetEvent(false);
            var reader = new Thread(() =>
            {
                try
                {
                    string l;
                    while ((l = p.StandardOutput.ReadLine()) != null)
                    {
                        if (l.StartsWith("H\t")) header = true;
                        // read on to the end: a full pipe would stop the test helper before it reads the drives
                        else if (l == "E" && header && !batch) { batch = true; done.Set(); }
                    }
                }
                catch { }
                done.Set();
            }) { IsBackground = true };
            reader.Start();
            done.WaitOne(TimeSpan.FromSeconds(120));
            // the drives are opened after the first batch: a library that crashes on them must fail too
            bool ok = batch && !p.WaitForExit(15000);
            try { if (!p.HasExited) p.Kill(); } catch { }
            try { p.WaitForExit(5000); } catch { }
            return ok;
        }
    }

    /// Put the saved files back and remove the ones the update added.
    internal static void Restore(string backup)
    {
        try
        {
            if (!Directory.Exists(backup)) return;
            // without the library it is only a rest that could not be deleted, not a copy to put back
            if (!File.Exists(Path.Combine(backup, Root + ".dll")))
            {
                Directory.Delete(backup, true);
                return;
            }
            var saved = new HashSet<string>(Directory.GetFiles(backup).Select(Path.GetFileName), StringComparer.OrdinalIgnoreCase);
            foreach (var f in Directory.GetFiles(Dir, "*.dll"))
                if (!saved.Contains(Path.GetFileName(f))) { try { File.Delete(f); } catch { } }
            foreach (var f in Directory.GetFiles(backup))
                CopyRetry(f, Path.Combine(Dir, Path.GetFileName(f)));
            // all back: without its library the folder is only a rest, even when it cannot be
            // deleted now (opened in Explorer)
            File.Delete(Path.Combine(backup, Root + ".dll"));
            Directory.Delete(backup, true);
        }
        catch { }
    }

    /// "1.2" -> "1.2.0", "1.2.3.0" -> "1.2.3", build metadata dropped (nuget.org's normal form).
    static string Normalize(string v)
    {
        string core = v.Split('+')[0].Trim();
        string pre = "";
        int dash = core.IndexOf('-');
        if (dash >= 0) { pre = core.Substring(dash); core = core.Substring(0, dash); }
        var parts = core.Split('.').Select(p => int.TryParse(p, out var n) ? n : 0).ToList();
        while (parts.Count < 3) parts.Add(0);
        if (parts.Count > 3 && parts[3] == 0) parts.RemoveAt(3);
        return string.Join(".", parts) + pre;
    }

    /// Numeric comparison of the release parts; a pre-release sorts before its release.
    static int Compare(string a, string b)
    {
        Func<string, (int[] n, bool pre)> parse = s =>
        {
            string core = s.Split('+')[0];
            bool pre = core.Contains("-");
            core = core.Split('-')[0];
            var n = core.Split('.').Select(p => int.TryParse(p, out var x) ? x : 0).ToList();
            while (n.Count < 4) n.Add(0);
            return (n.ToArray(), pre);
        };
        var (x1, p1) = parse(a);
        var (x2, p2) = parse(b);
        for (int i = 0; i < 4; i++)
            if (x1[i] != x2[i]) return x1[i].CompareTo(x2[i]);
        return p1 == p2 ? 0 : (p1 ? -1 : 1);
    }

    static byte[] Get(string url, int max) => Get(url, max, "https://api.nuget.org/");

    /// A download of at most `max` bytes from one of the `allowed` addresses (shared with the
    /// app update).
    internal static byte[] Get(string url, int max, params string[] allowed)
    {
        if (!allowed.Any(a => url.StartsWith(a, StringComparison.OrdinalIgnoreCase)))
            throw new Fail("other", "unexpected address " + url);
        // .NET Framework 4.8 uses the system's TLS settings; older setups may still need 1.2 asked for
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        var req = (HttpWebRequest)WebRequest.Create(url);
        req.UserAgent = "GimboStats";
        if (url.StartsWith("https://api.github.com/", StringComparison.OrdinalIgnoreCase)) req.Accept = "application/vnd.github+json";
        else if (url.StartsWith("https://github.com/", StringComparison.OrdinalIgnoreCase)) req.Accept = "application/octet-stream";
        req.AutomaticDecompression = DecompressionMethods.GZip | DecompressionMethods.Deflate;
        if (Log.Elevated && url.StartsWith("https://api.nuget.org/", StringComparison.OrdinalIgnoreCase))
        {
            // the library runs elevated, checked only against the hash this same connection
            // brings: no proxy and no root certificate the user's account set (HKCU), as any
            // program of the user could have put one there (the app update has its own signature)
            req.Proxy = null;
            req.ServerCertificateValidationCallback = (sender, cert, chain, errors) =>
                errors == System.Net.Security.SslPolicyErrors.None && chain.ChainElements.Count > 0
                && MachineRoot(chain.ChainElements[chain.ChainElements.Count - 1].Certificate);
        }
        req.Timeout = 30000;
        req.ReadWriteTimeout = 60000;
        try
        {
            using (var resp = (HttpWebResponse)req.GetResponse())
            using (var s = resp.GetResponseStream())
            using (var ms = new MemoryStream())
            {
                // the address check covers the first address only: a redirect must stay encrypted
                if (resp.ResponseUri.Scheme != Uri.UriSchemeHttps) throw new Fail("net", "redirect to " + resp.ResponseUri.Scheme);
                var buf = new byte[81920];
                int n;
                // the timeouts above are per read: a server that sends a few bytes a minute would
                // keep the update busy for hours
                var since = Stopwatch.StartNew();
                while ((n = s.Read(buf, 0, buf.Length)) > 0)
                {
                    if (since.Elapsed.TotalMinutes > 15) throw new Fail("net", "download too slow: " + url);
                    ms.Write(buf, 0, n);
                    if (ms.Length > max) throw new Fail("other", "download too large: " + url);
                }
                return ms.ToArray();
            }
        }
        catch (WebException e) when (e.Response is HttpWebResponse r && r.StatusCode == HttpStatusCode.NotFound)
        {
            throw new Fail("net", "not found (404): " + url);
        }
    }

    /// A root the machine trusts (its own store or Windows' automatic root list), not one only
    /// the user's store has.
    static bool MachineRoot(X509Certificate2 root)
    {
        foreach (var name in new[] { "Root", "AuthRoot" })
        {
            using (var store = new X509Store(name, StoreLocation.LocalMachine))
            {
                store.Open(OpenFlags.ReadOnly | OpenFlags.OpenExistingOnly);
                if (store.Certificates.Find(X509FindType.FindByThumbprint, root.Thumbprint, false).Count > 0) return true;
            }
        }
        return false;
    }

    internal static Dictionary<string, object> Json(byte[] data)
    {
        var js = new JavaScriptSerializer { MaxJsonLength = int.MaxValue, RecursionLimit = 64 };
        return js.DeserializeObject(Encoding.UTF8.GetString(data)) as Dictionary<string, object> ?? throw new Fail("net", "unexpected answer");
    }

    internal static IEnumerable<object> List(Dictionary<string, object> d, string key)
    {
        if (!d.ContainsKey(key)) return Enumerable.Empty<object>();
        return d[key] as object[] ?? (d[key] as System.Collections.ArrayList)?.Cast<object>() ?? Enumerable.Empty<object>();
    }
}
