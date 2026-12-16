// Update of Gimbo Stats itself from its GitHub releases. Gimbo Stats starts it (by a click in
// the settings, or once a day when automatic updates are on); swapping the files and restarting
// is done by Gimbo Stats, which has to stop this helper for it.
//
//   --app-check                       prints  L <version> <zip url> <sha256> <release page>,
//                                     then N <line> for each line of the release notes
//   --app-download <url> <sha256> <dir>  downloads the zip, checks its SHA-256 and unpacks it into
//                                     <dir> (emptied first); drops files that would downgrade a
//                                     newer LibreHardwareMonitor installed by its own update
//
// Output lines (tab-separated): L ..., P <step>, OK, ERR <code> <detail>
// Codes: net (GitHub not reachable or no release), hash (the download does not match the SHA-256
// GitHub publishes for it), sign (the release has no valid Gimbo signature over that SHA-256),
// access (no write access), other.
//
//   --app-selftest                    checks the signature test (OK or ERR other <case>)

using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using static LhmUpdate;

static class AppUpdate
{
    const string Latest = "https://api.github.com/repos/Hiarni/Gimbo-Stats/releases/latest";
    const int MaxZip = 64 * 1024 * 1024;
    /// The public half of the Gimbo release key (ECDSA P-256, the same for all Gimbo apps): an
    /// update is taken only with its signature, a taken-over GitHub account alone cannot ship one.
    const string ReleaseKey = "MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEY17IkfehibhVpfmGC4h0kt1b6QXaCzVynZzdr0Ibz7iSvvnkT+8VSGMuR5zUBccxXTsyIMCxtP+lw90BXVDVWg==";

    public static int Check()
    {
        try
        {
            var rel = Json(Get(Latest, 1024 * 1024, GitHub));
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
                string notes = rel.ContainsKey("body") ? rel["body"] as string ?? "" : "";
                if (!Trusted(notes, name, tag, sha, ReleaseKey)) throw new Fail("sign", name);
                Line("L", tag.TrimStart('v', 'V'), url, sha, page);
                foreach (string l in notes.Split('\n')) Line("N", l.TrimEnd('\r'));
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
            if (string.IsNullOrEmpty(sha256)) throw new Fail("hash", "no SHA-256 published");
            // the folder first: where it cannot be written, nothing is downloaded (every day again)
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
            Line("P", "download");
            byte[] zip = Get(url, MaxZip, GitHub);
            Line("P", "verify");
            using (var sha = SHA256.Create())
            {
                string got = BitConverter.ToString(sha.ComputeHash(zip)).Replace("-", "");
                if (!got.Equals(sha256, StringComparison.OrdinalIgnoreCase)) throw new Fail("hash", "SHA-256 mismatch");
            }
            Line("P", "unpack");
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
                    // written through to the disk: the swap that follows renames these files and the
                    // next start deletes the old ones; after a power cut neither may be lost
                    using (var input = entry.Open())
                    using (var output = new FileStream(dest, FileMode.Create, FileAccess.Write, FileShare.None))
                    {
                        input.CopyTo(output);
                        output.Flush(true);
                    }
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
        // a library update whose test never passed (the PC went off) is undone first: kept as
        // "newer", its backup would later put old libraries over the new version's
        string backup = Path.Combine(Dir, "lhm-backup");
        if (Directory.Exists(backup) && !File.Exists(Path.Combine(backup, LhmUpdate.Done)))
        {
            LhmUpdate.Restore(backup);
            // not undone (a file in use): the new version would find the backup at its start and
            // put these old libraries over its own
            if (File.Exists(Path.Combine(backup, LhmUpdate.Root + ".dll"))) throw new Fail("access", "an earlier library update could not be undone");
        }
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
        // libraries only a library update brought stay in the folder: they need their redirects too
        var inZip = new HashSet<string>(Directory.GetFiles(staged, "*.dll").Select(Path.GetFileName), StringComparer.OrdinalIgnoreCase);
        kept.AddRange(Directory.GetFiles(Dir, "*.dll").Where(f => !inZip.Contains(Path.GetFileName(f)) && !kept.Contains(f)));
        string config = Path.Combine(staged, "GimboStats.Sensors.exe.config");
        if (kept.Count > 0 && File.Exists(config))
            LhmUpdate.WriteConfig(Directory.GetFiles(staged, "*.dll").Concat(kept), config);
    }

    /// The checksum counts only for a package of this very release and with the Gimbo signature over it.
    internal static bool Trusted(string notes, string name, string tag, string sha256, string publicKey)
    {
        return sha256.Length == 64 && name.IndexOf("-" + tag.TrimStart('v', 'V') + "-", StringComparison.OrdinalIgnoreCase) >= 0
            && IsSigned(notes, name, sha256, publicKey);
    }

    /// The line "<name> <base64>" of the hidden block at the end of the release notes, signed over
    /// "<name>\n<sha256 in lower case>" (tool: GitHub-Tools\release-signing).
    internal static bool IsSigned(string notes, string name, string sha256, string publicKey)
    {
        if (string.IsNullOrEmpty(notes)) return false;
        var m = Regex.Match(notes, "^" + Regex.Escape(name) + @" ([A-Za-z0-9+/]+={0,2})\s*$", RegexOptions.Multiline);
        if (!m.Success) return false;
        try
        {
            // .NET Framework reads no SubjectPublicKeyInfo: for P-256 it is 27 fixed bytes, then X and Y
            byte[] spki = Convert.FromBase64String(publicKey);
            if (spki.Length != 91 || spki[26] != 4) return false;
            byte[] blob = new byte[72];
            BitConverter.GetBytes(0x31534345).CopyTo(blob, 0); // "ECS1": ECDSA P-256 public key
            BitConverter.GetBytes(32).CopyTo(blob, 4);
            Array.Copy(spki, 27, blob, 8, 64);
            using (var key = CngKey.Import(blob, CngKeyBlobFormat.EccPublicBlob))
            using (var ecdsa = new ECDsaCng(key))
                return ecdsa.VerifyData(Encoding.UTF8.GetBytes(name + "\n" + sha256.ToLowerInvariant()),
                    Convert.FromBase64String(m.Groups[1].Value), HashAlgorithmName.SHA256);
        }
        catch (Exception e) when (e is FormatException || e is CryptographicException) { return false; }
    }

    /// A signature made with the real key (gimbo-sign) and the cases an update must be refused in.
    public static int SelfTest()
    {
        const string name = "GimboStats-0.0.1-x64.zip";
        const string sha = "82f1531e7c48de4644ac3b0a58e5a1e096407de8e8f5c4fec28fcd43694eec9b";
        const string notes = "Notes\n\n<!-- gimbo-signature\nGimboStats-0.0.1-x64.zip YxFCVC8s7bha90LYQvkS3Ptr2PuiFm7ejd5bqtjDMEAlgbf8g1I8JdxdnQ29BQ4CA2DlUAeHmx5d0kzg4LqDjQ==\n-->\n";
        string foreign;
        using (var other = new ECDsaCng(256))
        {
            byte[] pub = other.Key.Export(CngKeyBlobFormat.EccPublicBlob);
            byte[] spki = Convert.FromBase64String(ReleaseKey);
            Array.Copy(pub, 8, spki, 27, 64);
            foreign = Convert.ToBase64String(spki);
        }
        var cases = new (string Case, bool Got, bool Want)[]
        {
            ("signed", Trusted(notes, name, "v0.0.1", sha, ReleaseKey), true),
            ("signed, digest in capitals", Trusted(notes, name, "v0.0.1", sha.ToUpperInvariant(), ReleaseKey), true),
            ("no signature", Trusted("Notes", name, "v0.0.1", sha, ReleaseKey), false),
            ("other checksum", Trusted(notes, name, "v0.0.1", "0" + sha.Substring(1), ReleaseKey), false),
            ("foreign key", Trusted(notes, name, "v0.0.1", sha, foreign), false),
            ("old package in a new release", Trusted(notes, name, "v0.0.2", sha, ReleaseKey), false),
            ("no checksum", Trusted(notes, name, "v0.0.1", "", ReleaseKey), false),
        };
        foreach (var c in cases)
        {
            if (c.Got != c.Want)
            {
                Line("ERR", "other", c.Case);
                return 1;
            }
        }
        Line("OK");
        return 0;
    }

    /// The release API and its downloads (GitHub sends those on to its object storage).
    static readonly string[] GitHub = { "https://api.github.com/", "https://github.com/" };
}
