using System.Diagnostics;
using System.Security.Cryptography.Pkcs;
using System.Security.Cryptography.X509Certificates;

namespace Tabbi;

internal record Release(string format, string channel, string target, string version, string notes, Dictionary<string, Asset> files, int protocol = 0);
internal record Asset(string name, string sha256, long revision, long size = 0);
internal static class Updates
{
    static string Cache => PathIn("updates");
    static string Transaction => Path.Combine(Root, ".tabbi-update");
    static string Journal => Path.Combine(Transaction, "pending");
    static readonly string[] Components = ["app", "catalog", "plugins", "filters", "locales", "core", "host"];
    static readonly string[] Files = ["LICENSE", "NOTICE.md", "README.md", "README.ru.md", "Tabbi-source.zip", "WebView2Loader.dll", "tabbi-cli.exe", "Tabbi.Service.exe", "Tabbi.exe"];
#if TABBI_NET10
    const string Flavor = "-net10";
#else
    const string Flavor = "";
#endif
    static string Manifest(string channel) => Path.Combine(Cache, channel + Flavor + ".p7m");
    internal static Release Verify(byte[] b, byte[] pin, string channel)
    {
        Require(channel is "stable" or "beta", "Channel");
        var msg = new SignedCms(); msg.Decode(b);
        Require(msg.SignerInfos.Count == 1, "Manifest signer");
        var signer = msg.SignerInfos[0];
        Require(signer.DigestAlgorithm.Value is "2.16.840.1.101.3.4.2.1" or "2.16.840.1.101.3.4.2.2" or "2.16.840.1.101.3.4.2.3", "Digest");
        var cert = signer.Certificate ?? throw new InvalidDataException("Manifest certificate");
        Require(cert.RawData.SequenceEqual(pin) && cert.NotBefore <= DateTime.Now && DateTime.Now <= cert.NotAfter, "Publisher pin or validity");
        msg.CheckSignature(true);
        var r = JsonSerializer.Deserialize<Release>(msg.ContentInfo.Content)!;
        Require(r.format == "Tabbi.release.1" && r.channel == channel && r.target == "win-x64" &&
            r.protocol == 1 && ValidVersion(r.version) && Environment.Is64BitOperatingSystem && OperatingSystem.IsWindowsVersionAtLeast(10)
            && r.notes.Length <= 16384 && r.files.Count is > 0 and <= 7, "Incompatible release");
        foreach (var (key, a) in r.files)
        {
            Require(Components.Contains(key) && Regex.IsMatch(a.name, @"\A[A-Za-z0-9][A-Za-z0-9_.-]{1,120}\z") && a.revision > 0 && a.size >= 1 && a.size <= Limit(key) &&
                Regex.IsMatch(a.sha256, @"\A[\da-fA-F]{64}\z"), "Asset");
        }
        return r;
    }
    static string Source(string repo, string tag, string name)
    {
        Require(Regex.IsMatch(repo, @"\A[\w-]+/[A-Za-z0-9_-][A-Za-z0-9._-]{0,99}\z"), "GitHub owner/repository");
        return $"https://github.com/{repo}/releases/download/{tag}/{name}";
    }
    static long Revision(string key)
    {
        var path = Path.Combine(Cache, key + ".revision");
        return File.Exists(path) ? long.Parse(File.ReadAllText(path)) : 0;
    }
    static int Limit(string key) => (key switch { "app" or "host" => 160, "core" => 24, "catalog" => 4, _ => 1 }) << 20;
    static bool ValidVersion(string v) => Regex.IsMatch(v, @"\A(0|[1-9][0-9]{0,4})(\.(0|[1-9][0-9]{0,4})){2}(-beta\.[1-9][0-9]{0,5})?\z");
    internal static Version Order(string v)
    {
        Require(ValidVersion(v), "Release version");
        var parts = v.Split("-beta.");
        return Version.Parse(parts[0] + "." + (parts.Length > 1 ? parts[1] : "1000000"));
    }
    static string Binary(string key) => key == "host" ? "Tabbi.Service.exe" : "tabbi-cli.exe";
    static string Proof(string key) => $"licenses/Tabbi-{key}.txt";
    static string BinaryVersion(byte[] proof, string key, string digest, byte[] pin)
    {
        var msg = new SignedCms();
        msg.Decode(Convert.FromBase64String(System.Text.Encoding.ASCII.GetString(proof)));
        Require(msg.SignerInfos.Count == 1 && msg.SignerInfos[0].Certificate!.RawData.SequenceEqual(pin), "Binary signer");
        msg.CheckSignature(true);
        var p = JsonNode.Parse(msg.ContentInfo.Content)!;
        Require(p.String("component") == key && p.String("target") == "win-x64" && p.String("format") == "Tabbi.binary.1"
            && p["protocol"]!.GetValue<int>() == 1 && p.String("sha256") == digest && ValidVersion(p.String("version")), "Binary proof");
        return p.String("version");
    }
    static byte[] Publisher()
    {
        using var s = typeof(Updates).Assembly.GetManifestResourceStream("publisher.cer");
        if (s == null) return Read(PathIn("publisher.cer"), 65536);
        var b = new byte[s.Length]; s.ReadExactly(b); return b;
    }
    static bool Newer(Release r, string key, string installed, byte[] pin)
    {
        var target = Order(r.version);
        var current = Order(installed);
        if (key == "app") return target > current;
        if (target.Major != current.Major || target < current) return false;
        if (key is "core" or "host")
        {
            if (target == current) return false;
            var proof = Path.Combine(Root, Proof(key));
            return !File.Exists(proof) || target > Order(BinaryVersion(Read(proof, 65536), key, HashFile(Path.Combine(Root, Binary(key))), pin));
        }
        return r.files[key].revision > Revision(key) && (target > current || !r.files.ContainsKey("app"));
    }
    internal static async Task<object> Handle(JsonObject q, Func<string, int, string?, Task<byte[]>>? download = null)
    {
        download ??= Download;
        var op = q.String("op"); var channel = q.String("channel"); var repo = q.String("repo"); var key = q.String("component");
        Require(op is "check" or "fetch" or "recover" || q["confirm"]?.GetValue<bool>() == true, "Confirmation required");
        if (op == "recover") { Require(File.Exists(Journal), "No recovery pending"); Launch(true); return new { restarting = true }; }
        if (op == "rollback") { Prepare(null); Launch(false); return new { restarting = true }; }
        Require(channel is "stable" or "beta", "Channel");
        var installed = q.String("installed") is { Length: > 0 } v ? v : VersionName;
        byte[] pin = Publisher();
        var file = Manifest(channel);
        var raw = op == "check" ? await download(Source(repo, "tabbi-" + channel, "release" + Flavor + ".p7m"), 1 << 20, null) : Read(file);
        var release = Verify(raw, pin, channel);
        Require(channel == "beta" || !release.version.Contains('-'), "Stable channel");
        if (op == "check" && File.Exists(file))
        {
            Release? prior = null;
            try { prior = Verify(Read(file), pin, channel); }
            catch (Exception e) when (e is InvalidDataException or CryptographicException or JsonException or IOException) { }
            if (prior != null) Require(Order(release.version) >= Order(prior.version), "Stale manifest");
        }
        if (op == "check")
        {
            Save(file, raw);
            var notice = new { release.version, release.notes, release.channel, available = release.files.Keys.Where(k => Newer(release, k, installed, pin)).ToArray(),
                sizes = release.files.ToDictionary(kv => kv.Key, kv => kv.Value.size), @checked = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds(), repo };
            Write(Path.Combine(Cache, "notice.json"), notice);
            return notice;
        }
        Require(Components.Contains(key) && release.files.ContainsKey(key) && Newer(release, key, installed, pin), "No newer version");
        var a = release.files[key]; var package = Path.Combine(Cache, a.sha256 + ".package");
        if (op == "fetch")
        {
            var bytes = await download(Source(repo, "v" + release.version, a.name), Limit(key), a.sha256);
            Require(bytes.LongLength == a.size && Hash(bytes) == a.sha256.ToUpperInvariant(), "Downloaded asset");
            Save(package, bytes);
            return new { downloaded = key };
        }
        Require(op == "apply" && new FileInfo(package).Length == a.size && HashFile(package) == a.sha256.ToUpperInvariant(), "Package modified");
        File.Delete(Path.Combine(Cache, "notice.json"));
        if (key is "app" or "host" or "core")
        {
            Prepare(package, a.sha256, key, release.version);
            File.Delete(package);
            Launch(false); return new { restarting = true };
        }
        if (key == "plugins") Packages.ReplaceIndex(Read(package));
        else if (key == "catalog")
        {
            var start = new ProcessStartInfo(Path.Combine(Root, "tabbi-cli.exe")) { UseShellExecute = false, CreateNoWindow = true };
            start.ArgumentList.Add("catalog-install"); start.ArgumentList.Add(package);
            start.RedirectStandardOutput = true;
            using var proc = Process.Start(start)!; Require(proc.WaitForExit(15000) && proc.ExitCode == 0, "Catalog rejected");
        }
        else
        {
            // The GUI verifies this signed envelope and asset independently before use.
            var bytes = Read(package, 1 << 20); var node = JsonNode.Parse(bytes);
            Require((key == "filters" && node is JsonArray) || (key == "locales" && node is JsonObject), "Data format");
            if (key == "locales") Require(node!.AsObject().All(p => p.Value is JsonObject dict && dict.All(k =>
                k.Value is JsonValue leaf && leaf.TryGetValue<string>(out var text) && text.Length <= 2048 && text.IndexOfAny(['<','>','"','&']) < 0)), "Unsafe locale");
            string dest = PathIn(key + ".bundle");
            if (File.Exists(dest)) Save(dest + ".bak", Read(dest, 3 << 20));
            Write(dest, new { manifest = Convert.ToBase64String(raw), payload = Convert.ToBase64String(bytes) });
        }
        Write(Path.Combine(Cache, key + ".revision"), a.revision);
        File.Delete(package);
        return new { installed = key };
    }
    static void CheckName(string s)
    {
        Require(Files.Contains(s) || Regex.IsMatch(s, @"\Alicenses/[a-zA-Z0-9_.+-]+\.txt\z"), "Invalid update path " + s);
    }
    static void CheckRoot()
    {
        foreach (var path in new[] { Root, Transaction, Path.Combine(Root, "licenses") })
            if (Directory.Exists(path)) Require(!File.GetAttributes(path).HasFlag(FileAttributes.ReparsePoint), "Linked folder");
    }
    static byte[] Seal(Dictionary<string, string> hashes) => ProtectedData.Protect(JsonSerializer.SerializeToUtf8Bytes(hashes),
        System.Text.Encoding.UTF8.GetBytes(Root), DataProtectionScope.CurrentUser);
    static Dictionary<string, string> VerifyFolder(string dir)
    {
        var d = JsonSerializer.Deserialize<Dictionary<string, string>>(ProtectedData.Unprotect(Read(Path.Combine(dir, "hashes")),
            System.Text.Encoding.UTF8.GetBytes(Root), DataProtectionScope.CurrentUser))!;
        foreach (var name in Files) Require(d.ContainsKey(name), "Incomplete update");
        foreach (var (name, hash) in d) { CheckName(name); Require(HashFile(Path.Combine(dir, name)) == hash, "Damaged file " + name); }
        return d;
    }
    internal static void Prepare(string? zip, string? expected = null, string key = "app", string? version = null)
    {
        CheckRoot(); Require(!File.Exists(Journal), "Recovery required");
        string id = Guid.NewGuid().ToString("N"); var dir = Path.Combine(Transaction, id);
        var before = Path.Combine(dir, "old"); var after = Path.Combine(dir, "new");
        Directory.CreateDirectory(before); Directory.CreateDirectory(after);
        var next = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        if (zip != null)
        {
            using var f = File.OpenRead(zip); Require(Convert.ToHexString(SHA256.HashData(f)) == expected!.ToUpperInvariant(), "Digest"); f.Position = 0;
            using var z = new ZipArchive(f, ZipArchiveMode.Read);
            Require(z.Entries.Count < 512, "Archive size");
            long sum = 0;
            foreach (var e in z.Entries)
            {
                string name = e.FullName.Replace('\\', '/');
                if (key != "app") Require(name == Binary(key) || name == Proof(key), "Wrong component");
                if (name is "portable.flag" or "licenses/") continue;
                CheckName(name); Require((sum += e.Length) <= 256 << 20, "Uncompressed size");
                byte[] b = Entry(e, 160 << 20);
                next.Add(name, Hash(b)); Save(Path.Combine(after, name), b);
            }
            if (key == "app") Require(Files.All(next.ContainsKey), "Missing application files");
            else
            {
                Require(next.Count == 2 && next.ContainsKey(Binary(key)) && next.ContainsKey(Proof(key)), "Missing component");
                var proof = Read(Path.Combine(after, Proof(key)), 65536);
                Require(BinaryVersion(proof, key, next[Binary(key)], Publisher()) == version, "Component version");
            }
        }
        else
        {
            var previous = File.ReadAllText(Path.Combine(Transaction, "previous"));
            Require(Guid.TryParseExact(previous, "N", out _), "Rollback index");
            var src = Path.Combine(Transaction, previous, "old");
            foreach (var (name, hash) in VerifyFolder(src))
            {
                Save(Path.Combine(after, name), Read(Path.Combine(src, name), 160 << 20)); next.Add(name, hash);
            }
        }
        var old = new Dictionary<string, string>();
        foreach (var name in Files.Concat(Directory.GetFiles(Path.Combine(Root, "licenses"), "*.txt").Select(f => "licenses/" + Path.GetFileName(f))))
        {
            CheckName(name); var src = Path.Combine(Root, name);
            Require(!File.GetAttributes(src).HasFlag(FileAttributes.ReparsePoint), "Linked file");
            var dest = Path.Combine(before, name);
            Directory.CreateDirectory(Path.GetDirectoryName(dest)!);
            File.Copy(src, dest);
            old.Add(name, HashFile(dest));
            if (key != "app" && next.TryAdd(name, old[name]))
            {
                var stage = Path.Combine(after, name);
                Directory.CreateDirectory(Path.GetDirectoryName(stage)!);
                File.Copy(dest, stage);
            }
        }
        WriteHashes(after, next);
        WriteHashes(before, old);
        foreach (var name in new[] { "settings.json", "settings.bak" }) if (File.Exists(PathIn(name))) Save(Path.Combine(dir, name), Read(PathIn(name)));
        Save(Journal, System.Text.Encoding.ASCII.GetBytes(id));
    }
    static void WriteHashes(string dir, Dictionary<string, string> d)
    {
        Save(Path.Combine(dir, "hashes"), Seal(d)); VerifyFolder(dir);
    }
    static string Pending()
    {
        var id = File.ReadAllText(Journal); Require(Guid.TryParseExact(id, "N", out _), "Transaction ID"); return id;
    }
    static void Launch(bool recover)
    {
        string id = Pending();
        var dir = Path.Combine(Transaction, id);
        // The backup already contains the running single-file host. Retain a read
        // lock until CreateProcess has opened it, avoiding a second executable copy.
        var helper = Path.Combine(dir, "old", "Tabbi.Service.exe");
        var running = HashFile(Environment.ProcessPath!);
        if (recover && HashFile(helper) != running)
        {
            // A crash may have occurred after the new service was swapped in.
            // Use an identical recovery copy, keeping the rollback file untouched.
            helper = Path.Combine(dir, "recover-" + Guid.NewGuid().ToString("N") + ".exe");
            File.Copy(Environment.ProcessPath!, helper);
        }
        using var locked = File.OpenRead(helper);
        Require(Convert.ToHexString(SHA256.HashData(locked)) == running, "Update helper");
        var psi = new ProcessStartInfo(helper) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardInput = true, RedirectStandardOutput = true, RedirectStandardError = true };
        foreach (string arg in new[] { Root, Data, "--commit", id, Environment.ProcessId.ToString(), recover ? "recover" : "apply" }) psi.ArgumentList.Add(arg);
        Process.Start(psi)!.Dispose();
    }
    internal static void ReplaceFiles(string folder)
    {
        CheckRoot();
        var d = VerifyFolder(folder);
        foreach (string key in new[] { "host", "core" })
            if (!d.ContainsKey(Proof(key))) File.Delete(Path.Combine(Root, Proof(key)));
        foreach (var (name, hash) in d.OrderBy(p => p.Key == "Tabbi.exe" ? 2 : p.Key == "Tabbi.Service.exe" ? 1 : 0))
        {
            string file = Path.Combine(Root, name);
            if (File.Exists(file) && HashFile(file) == hash) continue;
            var contents = Read(Path.Combine(folder, name), 160 << 20);
            Require(Hash(contents) == hash, "File changed " + name);
            Save(file, contents);
            Require(HashFile(file) == hash, "Write error " + name);
        }
    }
    internal static void Commit()
    {
        var args = Environment.GetCommandLineArgs(); var id = Pending();
        Require(args.Length == 7 && args[4] == id, "Transaction changed");
        var dir = Path.Combine(Transaction, id); var rollback = Path.Combine(dir, "old");
        // Parent has returned the restart request. Wait for the GUI and daemon to close.
        for (int i = 0; i < 200; i++)
        {
            try
            {
                using var gui = File.Open(Path.Combine(Root, "Tabbi.exe"), FileMode.Open, FileAccess.ReadWrite, FileShare.None);
                using var cli = File.Open(Path.Combine(Root, "tabbi-cli.exe"), FileMode.Open, FileAccess.ReadWrite, FileShare.None);
                using var svc = File.Open(Path.Combine(Root, "Tabbi.Service.exe"), FileMode.Open, FileAccess.ReadWrite, FileShare.None);
                break;
            }
            catch (IOException) when (i < 199) { Thread.Sleep(100); }
        }
        using var guard = new FileStream(Path.Combine(Transaction, "commit.lock"), FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
        Require(Pending() == id, "Transaction changed");
        if (args[6] == "recover") ReplaceFiles(rollback);
        else try
            {
                ReplaceFiles(Path.Combine(dir, "new"));
                Save(Path.Combine(Transaction, "previous"), System.Text.Encoding.ASCII.GetBytes(id));
                if (!File.Exists(Path.Combine(Root, "portable.flag")))
                {
                    using var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Uninstall\Tabbi", true);
                    if (k?.GetValue("InstallLocation") as string == Root)
                        k.SetValue("DisplayVersion", FileVersionInfo.GetVersionInfo(Path.Combine(Root, "Tabbi.Service.exe")).ProductVersion?.Split('+')[0] ?? "");
                }
            }
            catch (Exception e) { ReplaceFiles(rollback); Write(PathIn("update-error.json"), e.Message); }
        File.Delete(Journal);
        try
        {
            // Keep the rollback set and settings. Delete only verified staging files.
            var stage = Path.Combine(dir, "new");
            foreach (var name in VerifyFolder(stage).Keys) File.Delete(Path.Combine(stage, name));
            File.Delete(Path.Combine(stage, "hashes"));
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or CryptographicException or JsonException or InvalidDataException)
        { Write(PathIn("update-cleanup.json"), e.Message); }
        Process.Start(new ProcessStartInfo(Path.Combine(Root, "Tabbi.exe")) { WorkingDirectory = Root, UseShellExecute = false })!.Dispose();
    }
}
