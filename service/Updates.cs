using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Security.Cryptography.Pkcs;
using System.Security.Cryptography.X509Certificates;

namespace Tabbi;

internal record Release(string format, string channel, string target, string version, string notes, Dictionary<string, Asset> files, int protocol = 0, string flavor = "", int layout = 1, Dictionary<string, Asset>? components = null);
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
    static void CheckSignature(SignedCms msg, byte[] pin)
    {
        Require(msg.SignerInfos.Count == 1, "Manifest signer");
        var signer = msg.SignerInfos[0];
        Require(signer.DigestAlgorithm.Value is "2.16.840.1.101.3.4.2.1" or "2.16.840.1.101.3.4.2.2" or "2.16.840.1.101.3.4.2.3", "Digest");
        var cert = signer.Certificate ?? throw new InvalidDataException("Manifest certificate");
        Require(cert.RawData.SequenceEqual(pin) && cert.NotBefore <= DateTime.Now && DateTime.Now <= cert.NotAfter, "Publisher pin or validity");
        msg.CheckSignature(true);
    }
    static void VerifyAsset(byte[] bytes, Asset asset, byte[] signature, byte[] pin)
    {
        Require(bytes.LongLength == asset.size && Hash(bytes) == asset.sha256.ToUpperInvariant(), "Downloaded asset");
        var msg = new SignedCms(new ContentInfo(bytes), true);
        msg.Decode(signature);
        CheckSignature(msg, pin);
    }
    internal static Release Verify(byte[] b, byte[] pin, string channel)
    {
        Require(channel is "stable" or "beta", "Channel");
        var msg = new SignedCms(); msg.Decode(b);
        CheckSignature(msg, pin);
        var r = JsonSerializer.Deserialize<Release>(msg.ContentInfo.Content)!;
        Require(r.format == "Tabbi.release.1" && r.channel == channel && r.target == "win-x64" &&
            r.protocol == 1 && r.flavor == Flavor && ValidVersion(r.version) && RuntimeInformation.OSArchitecture == Architecture.X64 && OperatingSystem.IsWindowsVersionAtLeast(10)
            && r.notes.Length <= 16384 && r.files.Count is > 0 and <= 7, "Incompatible release");
        Require(channel == "beta" || !r.version.Contains('-'), "Stable channel");
        if (r.layout == 2)
        {
            // Older clients ignore this additional signed dictionary and update the app from v{version}.
            Require(r.files.Count == 1 && r.files.ContainsKey("app") && r.components is { Count: <= 6 }, "Release layout");
            foreach (var (key, asset) in r.components!)
                Require(r.files.TryAdd(key, asset), "Duplicate component");
        }
        else Require(r.layout == 1 && r.components == null, "Unknown layout");
        foreach (var (key, a) in r.files)
        {
            Require((r.layout == 1 || a.name.StartsWith($"Tabbi-{r.version}-", StringComparison.Ordinal)) && Components.Contains(key) && Regex.IsMatch(a.name, @"\A[A-Za-z0-9][A-Za-z0-9_.-]{1,120}\z") && a.revision > 0 && a.size >= 1 && a.size <= Limit(key) &&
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
        if (!File.Exists(path)) return 0;
        Require(long.TryParse(ReadText(path, 32), out var revision) && revision >= 0, "Invalid revision for " + key);
        return revision;
    }
    static int Limit(string key) => (key switch { "app" or "host" => 160, "core" => 24, "catalog" => 4, _ => 1 }) << 20;
    internal static void RequireSpace(long available, long needed)
    {
        Require(available >= checked(needed + (8L << 20)), "Not enough disk space for update and recovery");
    }
    static void CheckSpace(string path, long needed) =>
        RequireSpace(new DriveInfo(Path.GetPathRoot(path)!).AvailableFreeSpace, needed);
    static void Phase(string phase) => Reply(new { progress = 0, total = 0, phase });
    static bool ValidVersion(string v) => Regex.IsMatch(v, @"\A(0|[1-9][0-9]{0,4})(\.(0|[1-9][0-9]{0,4})){2}(-beta\.[1-9][0-9]{0,5})?\z");
    // Published tags are a strict SemVer subset. A stable release sorts above every allowed beta.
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
        if (key == "app")
        {
            if (target <= current) return false;
            foreach (var part in new[] { "host", "core" })
            {
                var proof = Path.Combine(Root, Proof(part));
                if (File.Exists(proof) && target < Order(BinaryVersion(Read(proof, 65536), part, HashFile(Path.Combine(Root, Binary(part))), pin))) return false;
            }
            return true;
        }
        if (target.Major != current.Major || target < current) return false;
        if (key is "core" or "host")
        {
            if (target == current) return false;
            var proof = Path.Combine(Root, Proof(key));
            return !File.Exists(proof) || target > Order(BinaryVersion(Read(proof, 65536), key, HashFile(Path.Combine(Root, Binary(key))), pin));
        }
        return r.files[key].revision > Revision(key) && (target > current ||
            !r.files.TryGetValue("app", out var app) || (r.layout == 2 && r.files[key].revision > app.revision));
    }
    internal static async Task<object> Handle(JsonObject q, Func<string, int, string?, Task<byte[]>>? download = null)
    {
        download ??= Download;
        var op = q.String("op"); var channel = q.String("channel"); var repo = q.String("repo"); var key = q.String("component");
        Require(op is "check" or "fetch" or "recover" || q["confirm"]?.GetValue<bool>() == true, "Confirmation required");
        using var session = Exclusive(Path.Combine(Cache, "session.lock"));
        if (op == "recover") { Require(File.Exists(Journal), "No recovery pending"); Launch(true); return new { restarting = true }; }
        if (op == "rollback") { Prepare(null); Launch(false, rollback: true); return new { restarting = true }; }
        Require(channel is "stable" or "beta", "Channel");
        var installed = q.String("installed") is { Length: > 0 } v ? v : VersionName;
        byte[] pin = Publisher();
        var file = Manifest(channel);
        byte[] raw;
        try { raw = op == "check" ? await download(Source(repo, "tabbi-" + channel, "release" + Flavor + ".p7m"), 1 << 20, null) : Read(file); }
        catch (HttpRequestException e) when (op == "check" && e.StatusCode == System.Net.HttpStatusCode.NotFound)
        {
            throw new InvalidDataException("Channel manifest not found");
        }
        Phase("verifying");
        var release = Verify(raw, pin, channel);
        var skipped = Path.Combine(Cache, channel + Flavor + ".skip");
        var noticeFile = Path.Combine(Cache, "notice.json");
        if (op == "skip-version")
        {
            Require(release.version == q.String("version"), "Release changed");
            var cached = JsonFile(noticeFile);
            Require(cached.String("repo") == repo && cached.String("installed") == installed &&
                cached.String("channel") == channel && cached.String("version") == release.version, "Notice changed");
            Write(skipped, release.version);
            cached["skipped"] = true;
            Write(noticeFile, cached);
            return new { skipped = true };
        }
        if (op == "check" && File.Exists(file))
        {
            Release? prior = null;
            try { prior = Verify(Read(file), pin, channel); }
            catch (Exception e) when (e is InvalidDataException or CryptographicException or JsonException or IOException) { }
            if (prior != null)
            {
                Require(Order(release.version) >= Order(prior.version), "Stale manifest");
                if (prior.version == release.version)
                    foreach (var (part, previous) in prior.files)
                        Require(release.files.TryGetValue(part, out var item) &&
                            (item == previous || (part != "app" && item.revision > previous.revision)), "Conflicting or stale component");
            }
        }
        if (op == "check")
        {
            Save(file, raw);
            var historyFile = Path.Combine(Cache, "history.json");
            var history = new JsonArray();
            if (File.Exists(historyFile))
                try { history = JsonNode.Parse(Read(historyFile)) as JsonArray ?? new(); }
                catch (Exception e) when (e is IOException or JsonException or InvalidDataException) { }
            var records = new JsonArray(JsonSerializer.SerializeToNode(new { release.version, release.notes, release.channel, repo }));
            foreach (var item in history)
            {
                if (records.Count >= 8) break;
                if (item is JsonObject entry && entry["version"] is JsonValue ver && ver.TryGetValue<string>(out var tag)
                    && ValidVersion(tag) && tag != release.version && entry["notes"] is JsonValue notes
                    && notes.TryGetValue<string>(out var body) && body.Length <= 16384 && entry["repo"]?.ToString() == repo)
                    records.Add(new JsonObject { ["version"] = tag, ["notes"] = body, ["repo"] = repo });
            }
            Write(historyFile, records);
            bool skip = false;
            if (File.Exists(skipped))
                try { skip = ReadText(skipped, 256) == JsonSerializer.Serialize(release.version); }
                catch (InvalidDataException) { }
            var notice = new { release.version, release.notes, release.channel, installed, history = records, skipped = skip, available = release.files.Keys.Where(k => Newer(release, k, installed, pin)).ToArray(),
                sizes = release.files.ToDictionary(kv => kv.Key, kv => kv.Value.size), @checked = DateTimeOffset.UtcNow.ToUnixTimeMilliseconds(), repo };
            Write(noticeFile, notice);
            return notice;
        }
        if (q.String("version") is { Length: > 0 } selected) Require(selected == release.version, "Release changed. Check again.");
        Require(Components.Contains(key) && release.files.ContainsKey(key) && Newer(release, key, installed, pin), "No newer version");
        var a = release.files[key]; var package = Path.Combine(Cache, a.sha256 + ".package");
        if (op == "fetch")
        {
            CheckSpace(Cache, a.size);
            var tag = release.layout == 2 && key != "app" ? "tabbi-" + channel : "v" + release.version;
            var url = Source(repo, tag, a.name);
            var signature = await download(url + ".p7s", 65536, null);
            Phase("download");
            var bytes = await download(url, (int)a.size, a.sha256);
            Phase("verifying");
            VerifyAsset(bytes, a, signature, pin);
            Save(package + ".p7s", signature);
            Save(package, bytes);
            return new { downloaded = key };
        }
        Require(op == "apply" && new FileInfo(package).Length == a.size, "Package modified");
        using var locked = File.OpenRead(package);
        VerifyAsset(Read(package, Limit(key)), a, Read(package + ".p7s", 65536), pin);
        File.Delete(Path.Combine(Cache, "notice.json"));
        if (key is "app" or "host" or "core")
        {
            Phase("backup");
            Prepare(package, a.sha256, key, release.version);
            locked.Dispose();
            File.Delete(package + ".p7s");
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
        locked.Dispose();
        File.Delete(package + ".p7s");
        File.Delete(package);
        return new { installed = key };
    }
    static void CheckName(string s)
    {
        Require(Files.Contains(s) || Regex.IsMatch(s, @"\Alicenses/[a-zA-Z0-9_.+-]+\.txt\z"), "Invalid update path " + s);
    }
    internal static string StagedPath(string root, string name)
    {
        CheckName(name);
        string folder = Path.GetFullPath(root) + Path.DirectorySeparatorChar;
        string path = Path.GetFullPath(Path.Combine(folder, name));
        if (!path.StartsWith(folder, StringComparison.OrdinalIgnoreCase))
            throw new InvalidDataException("Invalid update target");
        return path;
    }
    static void CheckRoot()
    {
        foreach (var path in new[] { Root, Transaction, Path.Combine(Root, "licenses") })
            Local(path);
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
        CheckRoot();
        using var guard = Exclusive(Path.Combine(Transaction, "commit.lock"));
        Require(!File.Exists(Journal), "Recovery required");
        var installedBytes = Files.Select(n => Path.Combine(Root, n)).Concat(Directory.EnumerateFiles(Path.Combine(Root, "licenses"), "*.txt"))
            .Sum(n => new FileInfo(Local(n)).Length);
        CheckSpace(Root, 2 * installedBytes + (zip == null ? installedBytes : new FileInfo(zip).Length));
        string id = Guid.NewGuid().ToString("N"); var dir = Path.Combine(Transaction, id);
        try { Stage(dir, id, installedBytes, zip, expected, key, version); }
        catch
        {
            // No published journal owns this fresh GUID. Only remove known
            // staging files, without traversing links or unrelated folders.
            try { if (!File.Exists(Journal)) DiscardStage(dir); }
            catch (Exception e) when (e is IOException or UnauthorizedAccessException or InvalidDataException) { }
            throw;
        }
    }
    static void DiscardStage(string dir)
    {
        foreach (var sub in new[] { "old", "new" })
        {
            var root = Local(Path.Combine(dir, sub));
            var licenses = Local(Path.Combine(root, "licenses"));
            if (Directory.Exists(licenses))
            {
                foreach (var file in Directory.EnumerateFiles(licenses, "*.txt")) File.Delete(Local(file));
                Directory.Delete(licenses);
            }
            if (!Directory.Exists(root)) continue;
            foreach (var name in Files.Append("hashes")) File.Delete(Local(Path.Combine(root, name)));
            Directory.Delete(root);
        }
        if (!Directory.Exists(dir)) return;
        foreach (var name in new[] { "settings.json", "settings.bak" }) File.Delete(Local(Path.Combine(dir, name)));
        Directory.Delete(dir);
    }
    static void Stage(string dir, string id, long installedBytes, string? zip, string? expected, string key, string? version)
    {
        var before = Path.Combine(dir, "old"); var after = Path.Combine(dir, "new");
        Directory.CreateDirectory(before); Directory.CreateDirectory(after);
        var next = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        if (zip != null)
        {
            using var f = File.OpenRead(Local(zip)); Require(Convert.ToHexString(SHA256.HashData(f)) == expected!.ToUpperInvariant(), "Digest"); f.Position = 0;
            using var z = new ZipArchive(f, ZipArchiveMode.Read);
            Require(z.Entries.Count is > 0 and < 512, "Archive size");
            long expanded = z.Entries.Sum(e => e.Length);
            Require(expanded <= 256 << 20, "Uncompressed size");
            CheckSpace(Root, installedBytes + expanded + (key == "app" ? z.Entries.Max(e => e.Length) : installedBytes));
            long sum = 0;
            foreach (var e in z.Entries)
            {
                Require((e.ExternalAttributes & (int)FileAttributes.ReparsePoint) == 0 &&
                    ((e.ExternalAttributes >> 16) & 0xF000) != 0xA000, "Linked entry");
                string name = e.FullName.Replace('\\', '/');
                if (key != "app") Require(name == Binary(key) || name == Proof(key), "Wrong component");
                if (name is "portable.flag" or "licenses/") continue;
                var target = StagedPath(after, name);
                Require((sum += e.Length) <= 256 << 20, "Uncompressed size");
                byte[] b = Entry(e, 160 << 20);
                if (!next.TryAdd(name, Hash(b))) throw new InvalidDataException("Duplicate archive entry");
                Save(target, b);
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
            var previous = ReadText(Path.Combine(Transaction, "previous"), 32);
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
            Directory.CreateDirectory(Local(Path.GetDirectoryName(dest)!));
            File.Copy(src, dest);
            old.Add(name, HashFile(dest));
            if (key != "app" && next.TryAdd(name, old[name]))
            {
                var stage = Path.Combine(after, name);
                Directory.CreateDirectory(Local(Path.GetDirectoryName(stage)!));
                File.Copy(dest, stage);
            }
        }
        WriteHashes(after, next);
        WriteHashes(before, old);
        foreach (var name in new[] { "settings.json", "settings.bak" })
            if (File.Exists(PathIn(name))) Save(Path.Combine(dir, name), ProtectedData.Protect(Read(PathIn(name), 8 << 20),
                System.Text.Encoding.UTF8.GetBytes(id), DataProtectionScope.CurrentUser));
        Save(Journal, System.Text.Encoding.ASCII.GetBytes(id));
    }
    static void WriteHashes(string dir, Dictionary<string, string> d)
    {
        Save(Path.Combine(dir, "hashes"), Seal(d)); VerifyFolder(dir);
    }
    static string Pending()
    {
        var id = ReadText(Journal, 32); Require(Guid.TryParseExact(id, "N", out _), "Transaction ID"); return id;
    }
    [DllImport("kernel32.dll")]
    static extern nint GetStdHandle(int id);
    [DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetHandleInformation(nint handle, uint mask, uint flags);

    static void Launch(bool recover, bool rollback = false)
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
        foreach (string arg in new[] { Root, Data, "--commit", id, Environment.ProcessId.ToString(), recover ? "recover" : rollback ? "rollback" : "apply" }) psi.ArgumentList.Add(arg);
        // The helper outlives the RPC parent. An inherited pipe would hold the reader
        // open until the *new* GUI exits and prevent the old one from closing.
        foreach (var idStd in new[] { -10, -11, -12 })
        {
            var handle = GetStdHandle(idStd);
            if (handle != 0 && handle != -1) SetHandleInformation(handle, 1, 0);
        }
        Process.Start(psi)!.Dispose();
    }
    internal static void ReplaceFiles(string folder, Action<int,int>? report = null)
    {
        CheckRoot();
        var d = VerifyFolder(folder);
        foreach (string key in new[] { "host", "core" })
            if (!d.ContainsKey(Proof(key))) File.Delete(Path.Combine(Root, Proof(key)));
        int done = 0;
        foreach (var (name, hash) in d.OrderBy(p => p.Key == "Tabbi.exe" ? 2 : p.Key == "Tabbi.Service.exe" ? 1 : 0))
        {
            string file = Path.Combine(Root, name);
            report?.Invoke(done++, d.Count);
            if (File.Exists(file) && HashFile(file) == hash) continue;
            var contents = Read(Path.Combine(folder, name), 160 << 20);
            Require(Hash(contents) == hash, "File changed " + name);
            Save(file, contents);
            Require(HashFile(file) == hash, "Write error " + name);
        }
    }
    static void RemoveVerified(string folder)
    {
        foreach (var path in new[] { folder, Path.Combine(folder,"licenses") })
            if (Directory.Exists(path)) Require(!File.GetAttributes(path).HasFlag(FileAttributes.ReparsePoint), "Linked staging directory");
        foreach (var name in VerifyFolder(folder).Keys) File.Delete(Path.Combine(folder, name));
        File.Delete(Path.Combine(folder, "hashes"));
        var licenses = Path.Combine(folder, "licenses");
        if (Directory.Exists(licenses) && !Directory.EnumerateFileSystemEntries(licenses).Any()) Directory.Delete(licenses);
        if (!Directory.EnumerateFileSystemEntries(folder).Any()) Directory.Delete(folder);
    }
    static void WaitForShutdown()
    {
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
    }
    static Process StartGui(params string[] args)
    {
        var info = new ProcessStartInfo(Path.Combine(Root, "Tabbi.exe")) { WorkingDirectory = Root, UseShellExecute = false };
        foreach (var arg in args) info.ArgumentList.Add(arg);
        return Process.Start(info)!;
    }
    static bool LegacyReady(Process child)
    {
        child.Refresh();
        if (child.MainWindowHandle == 0 || !child.Responding) return false;
        // The 1.0.0 status command queries the existing, per-directory IPC endpoint.
        var info = new ProcessStartInfo(Path.Combine(Root, "tabbi-cli.exe"), "status")
        {
            WorkingDirectory = Root, UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true
        };
        using var probe = Process.Start(info)!;
        var output = probe.StandardOutput.ReadToEndAsync();
        if (!probe.WaitForExit(2000))
        {
            if (!probe.HasExited) probe.Kill();
            return false;
        }
        if (probe.ExitCode != 0 || !output.Wait(500)) return false;
        using var status = JsonDocument.Parse(output.Result);
        return status.RootElement.TryGetProperty("running", out var running) && running.ValueKind == JsonValueKind.True
            && status.RootElement.TryGetProperty("config", out var config) && config.ValueKind == JsonValueKind.Object;
    }
    static void HealthyRestart(string dir, string id, bool legacy)
    {
        var ready = Path.Combine(dir, "ready");
        File.Delete(ready);
        using var child = legacy ? StartGui() : StartGui("--updated", id);
        var timer = Stopwatch.StartNew();
        while (timer.Elapsed < TimeSpan.FromSeconds(30) && !child.WaitForExit(legacy ? 300 : 100))
        {
            try
            {
                bool started = legacy ? LegacyReady(child) :
                    File.Exists(ready) && ReadText(ready, 16) == child.Id.ToString();
                if (started && !child.WaitForExit(750)) return;
            }
            catch (Exception e) when (e is IOException or InvalidDataException or JsonException or InvalidOperationException or System.ComponentModel.Win32Exception) { }
        }
        // Only stop the instance we just started. Its IPC namespace is per data directory.
        if (!child.HasExited)
        {
            using var close = StartGui("--exit");
            if (!child.WaitForExit(5000) && !child.HasExited) { child.Kill(true); child.WaitForExit(5000); }
        }
        throw new IOException("Updated interface or daemon did not become ready");
    }
    static void Restore(string dir, string id, UpdateProgress progress)
    {
        progress.Restoring();
        WaitForShutdown();
        ReplaceFiles(Path.Combine(dir, "old"), progress.Files);
        foreach (var name in new[] { "settings.json", "settings.bak" })
        {
            var backup = Path.Combine(dir, name);
            if (File.Exists(backup)) Save(PathIn(name), ProtectedData.Unprotect(Read(backup, 9 << 20),
                System.Text.Encoding.UTF8.GetBytes(id), DataProtectionScope.CurrentUser));
        }
    }
    internal static void Commit()
    {
        var args = Environment.GetCommandLineArgs(); var id = Pending();
        Require(args.Length == 7 && args[4] == id, "Transaction changed");
        var dir = Path.Combine(Transaction, id);
        using var guard = Exclusive(Path.Combine(Transaction, "commit.lock"));
        Require(Pending() == id, "Transaction changed");
        using var progress = new UpdateProgress();
        WaitForShutdown();
        bool restored = args[6] == "recover";
        if (restored) Restore(dir, id, progress);
        else
        {
            try
            {
                ReplaceFiles(Path.Combine(dir, "new"), progress.Files);
                progress.Starting();
                // Only a confirmed rollback to the verified pre-handshake backup can
                // use this path. 1.0.0 treats any pending journal as a crash at startup.
                bool legacy = args[6] == "rollback" &&
                    FileVersionInfo.GetVersionInfo(Path.Combine(Root, "Tabbi.Service.exe")).ProductVersion?.Split('+')[0] == "1.0.0";
                var launching = Path.Combine(dir, "launching");
                if (legacy) File.Move(Journal, launching);
                try { HealthyRestart(dir, id, legacy); }
                finally { if (legacy) File.Move(launching, Journal); }
            }
            catch (Exception e)
            {
                Restore(dir, id, progress);
                restored = true;
                Write(PathIn("update-error.json"), e.Message);
            }
        }
        var index = Path.Combine(Transaction, "previous");
        string? retired = File.Exists(index) ? ReadText(index, 32) : null;
        if (!restored) Save(index, System.Text.Encoding.ASCII.GetBytes(id));
        File.Delete(Journal);
        if (restored) StartGui().Dispose();
        try
        {
            if (!File.Exists(Path.Combine(Root, "portable.flag")))
            {
                using var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\Uninstall\Tabbi", true);
                if (k?.GetValue("InstallLocation") as string == Root)
                    k.SetValue("DisplayVersion", FileVersionInfo.GetVersionInfo(Path.Combine(Root, "Tabbi.Service.exe")).ProductVersion?.Split('+')[0] ?? "");
            }
            // Keep the rollback set and settings. Delete only verified staging files.
            var stage = Path.Combine(dir, "new");
            if (File.Exists(Path.Combine(stage, "hashes"))) RemoveVerified(stage);
            if (!restored && retired != id && Guid.TryParseExact(retired, "N", out _))
            {
                var oldDir = Path.Combine(Transaction, retired);
                if (File.GetAttributes(oldDir).HasFlag(FileAttributes.ReparsePoint)) return;
                RemoveVerified(Path.Combine(oldDir, "old"));
                foreach (var name in new[] { "settings.json", "settings.bak", "ready" }) File.Delete(Path.Combine(oldDir, name));
                if (!Directory.EnumerateFileSystemEntries(oldDir).Any()) Directory.Delete(oldDir);
            }
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or CryptographicException or JsonException or InvalidDataException)
        { Write(PathIn("update-cleanup.json"), e.Message); }
    }
}
