// Update of Gimbo Stats itself from its GitHub releases. Gimbo Stats starts it (by a click in
// the settings, or once a day when automatic updates are on); swapping the files and restarting
// is done by Gimbo Stats, which has to stop this helper for it.
//
//   --app-check                       prints  L <version> <zip url> <sha256> <release page>
//   --app-download <url> <sha256> <dir>  downloads the zip, checks its SHA-256 and unpacks it into
//                                     <dir> (emptied first); drops files that would downgrade a
//                                     newer LibreHardwareMonitor installed by its own update
//
// Output lines (tab-separated): L ..., P <step>, OK, ERR <code> <detail>
// Codes: net (GitHub not reachable or no release), hash (the download does not match the SHA-256
// GitHub publishes for it), access (no write access), other.

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Web.Script.Serialization;

static class AppUpdate
{
    const string Latest = "https://api.github.com/repos/Hiarni/Gimbo-Stats/releases/latest";
    const int MaxZip = 64 * 1024 * 1024;

    sealed class Fail : Exception
    {
        public readonly string Code;
        public Fail(string code, string detail) : base(detail) { Code = code; }
    }

    static readonly TextWriter Out = new StreamWriter(Console.OpenStandardOutput(), new UTF8Encoding(false)) { AutoFlush = true, NewLine = "\n" };

    static void Line(params string[] parts) => Out.WriteLine(string.Join("\t", parts.Select(p => (p ?? "").Replace('\t', ' ').Replace('\n', ' ').Replace('\r', ' '))));

    static string Dir => AppDomain.CurrentDomain.BaseDirectory;

    public static int Check()
    {
        try
        {
            ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
            var rel = Json(Get(Latest, 1024 * 1024));
            string tag = (rel.ContainsKey("tag_name") ? rel["tag_name"] as string : null) ?? throw new Fail("net", "no tag");
            string page = rel.ContainsKey("html_url") ? rel["html_url"] as string ?? "" : "";
            foreach (var o in List(rel, "assets"))
            {
                var a = o as Dictionary<string, object>;
                if (a == null) continue;
                string name = a["name"] as string ?? "";
                if (!name.StartsWith("GimboStats-", StringComparison.OrdinalIgnoreCase) || !name.EndsWith("-x64.zip", StringComparison.OrdinalIgnoreCase)) continue;
                // an asset still uploading has no checksum yet: offered once it is complete
                if (a.ContainsKey("state") && (a["state"] as string ?? "uploaded") != "uploaded") continue;
                string url = a.ContainsKey("browser_download_url") ? a["browser_download_url"] as string ?? "" : "";
                string digest = a.ContainsKey("digest") ? a["digest"] as string ?? "" : "";
                string sha = digest.StartsWith("sha256:", StringComparison.OrdinalIgnoreCase) ? digest.Substring(7) : "";
                Line("L", tag.TrimStart('v', 'V'), url, sha, page);
                return 0;
            }
            throw new Fail("net", "no zip in the release");
        }
        catch (Fail f) { Line("ERR", f.Code, f.Message); }
        catch (Exception e) { Line("ERR", Code(e), e.Message); }
        return 1;
    }

    public static int Download(string url, string sha256, string target)
    {
        try
        {
            ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
            if (string.IsNullOrEmpty(sha256)) throw new Fail("hash", "no SHA-256 published");
            Line("P", "download");
            byte[] zip = Get(url, MaxZip);
            Line("P", "verify");
            using (var sha = SHA256.Create())
            {
                string got = BitConverter.ToString(sha.ComputeHash(zip)).Replace("-", "");
                if (!got.Equals(sha256, StringComparison.OrdinalIgnoreCase)) throw new Fail("hash", "SHA-256 mismatch");
            }
            Line("P", "unpack");
            string full = Path.GetFullPath(target);
            try
            {
                if (Directory.Exists(full)) Directory.Delete(full, true);
                Directory.CreateDirectory(full);
            }
            catch (Exception e) when (e is UnauthorizedAccessException || e is IOException)
            {
                throw new Fail("access", full);
            }
            using (var archive = new ZipArchive(new MemoryStream(zip), ZipArchiveMode.Read))
            {
                foreach (var entry in archive.Entries)
                {
                    string rel = entry.FullName.Replace('/', '\\');
                    if (rel.EndsWith("\\") || entry.Length == 0 && string.IsNullOrEmpty(entry.Name)) continue;
                    string dest = Path.GetFullPath(Path.Combine(full, rel));
                    // nothing outside the target folder
                    if (!dest.StartsWith(full.TrimEnd('\\') + "\\", StringComparison.OrdinalIgnoreCase)) throw new Fail("other", "bad path " + rel);
                    Directory.CreateDirectory(Path.GetDirectoryName(dest));
                    entry.ExtractToFile(dest, true);
                }
            }
            if (!File.Exists(Path.Combine(full, "GimboStats.exe"))) throw new Fail("other", "no GimboStats.exe in the zip");
            KeepNewerLibraries(full);
            Line("OK");
            return 0;
        }
        catch (Fail f) { Line("ERR", f.Code, f.Message); }
        catch (Exception e) { Line("ERR", Code(e), e.Message); }
        return 1;
    }

    /// A library in the sensors folder that its own update made newer than the one in the zip
    /// stays: the staged copy is dropped. The zip's helper config knows only the zip's versions:
    /// it is written anew for the libraries that will be there, or a library asking for the
    /// older version would no longer load and the helper would fail at every start.
    static void KeepNewerLibraries(string staging)
    {
        string staged = Path.Combine(staging, "sensors");
        if (!Directory.Exists(staged)) return;
        var kept = new List<string>();
        foreach (string file in Directory.GetFiles(staged, "*.dll"))
        {
            string current = Path.Combine(Dir, Path.GetFileName(file));
            if (!File.Exists(current)) continue;
            if (FileVersion(current) > FileVersion(file))
            {
                File.Delete(file);
                kept.Add(current);
            }
        }
        string config = Path.Combine(staged, "GimboStats.Sensors.exe.config");
        if (kept.Count > 0 && File.Exists(config))
            LhmUpdate.WriteConfig(Directory.GetFiles(staged, "*.dll").Concat(kept), config);
    }

    static Version FileVersion(string path)
    {
        var v = FileVersionInfo.GetVersionInfo(path);
        return new Version(v.FileMajorPart, v.FileMinorPart, v.FileBuildPart, v.FilePrivatePart);
    }

    static string Code(Exception e)
    {
        if (e is WebException) return "net";
        if (e is UnauthorizedAccessException) return "access";
        return "other";
    }

    static byte[] Get(string url, int max)
    {
        // the release API and its downloads (GitHub sends those on to its object storage)
        if (!url.StartsWith("https://api.github.com/", StringComparison.OrdinalIgnoreCase) && !url.StartsWith("https://github.com/", StringComparison.OrdinalIgnoreCase))
            throw new Fail("other", "unexpected address " + url);
        var req = (HttpWebRequest)WebRequest.Create(url);
        req.UserAgent = "GimboStats-Updater";
        req.Accept = url.StartsWith("https://api.github.com/") ? "application/vnd.github+json" : "application/octet-stream";
        req.AutomaticDecompression = DecompressionMethods.GZip | DecompressionMethods.Deflate;
        req.Timeout = 30000;
        req.ReadWriteTimeout = 60000;
        try
        {
            using (var resp = (HttpWebResponse)req.GetResponse())
            using (var s = resp.GetResponseStream())
            using (var ms = new MemoryStream())
            {
                var buf = new byte[81920];
                int n;
                while ((n = s.Read(buf, 0, buf.Length)) > 0)
                {
                    ms.Write(buf, 0, n);
                    if (ms.Length > max) throw new Fail("other", "download too large");
                }
                return ms.ToArray();
            }
        }
        catch (WebException e) when (e.Response is HttpWebResponse r && r.StatusCode == HttpStatusCode.NotFound)
        {
            throw new Fail("net", "no release found (404)");
        }
    }

    static Dictionary<string, object> Json(byte[] data)
    {
        var js = new JavaScriptSerializer { MaxJsonLength = int.MaxValue, RecursionLimit = 64 };
        return js.DeserializeObject(Encoding.UTF8.GetString(data)) as Dictionary<string, object> ?? throw new Fail("net", "unexpected answer");
    }

    static IEnumerable<object> List(Dictionary<string, object> d, string key)
    {
        if (!d.ContainsKey(key)) return Enumerable.Empty<object>();
        return d[key] as object[] ?? (d[key] as System.Collections.ArrayList)?.Cast<object>() ?? Enumerable.Empty<object>();
    }
}
