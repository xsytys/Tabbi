using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
namespace Tabbi;

internal record Package(string Name, string PluginVersion, string SupportedDriverVersion, string? MaxSupportedDriverVersion,
    string DownloadUrl, string SHA256, string? LicenseIdentifier, string Owner, string RepositoryUrl, string CompressionFormat)
{
    public bool Eligible => Version.TryParse(SupportedDriverVersion, out var min) && min.Build <= Api.Build && min.Major == Api.Major && min.Minor == Api.Minor &&
        (string.IsNullOrEmpty(MaxSupportedDriverVersion) || Version.TryParse(MaxSupportedDriverVersion, out var max) && max >= Api);
}
internal static class Packages
{
    static string Folder => PathIn("otd");
    static string Catalog => Path.Combine(Folder, "catalog.json");
    internal static string Location(string id)
    {
        Require(Regex.IsMatch(id, @"\A[A-F0-9]{64}\z"), "Package ID"); return Local(Path.Combine(Folder, id));
    }
    static bool Valid(Package? row) =>
        row is { CompressionFormat: "zip", Name.Length: > 0 and <= 160, SHA256.Length: 64, DownloadUrl.Length: > 0 }
        && row.SHA256.All(char.IsAsciiHexDigit) && row.DownloadUrl.StartsWith("https://github.com/", StringComparison.Ordinal)
        && Version.TryParse(row.PluginVersion, out _);
    internal static Package[] Index(byte[] bytes)
    {
        using var z = new ZipArchive(new MemoryStream(bytes));
        Require(z.Entries.Count < 6000, "Catalog size");
        var rows = new List<Package>();
        foreach (var e in z.Entries.Where(x => x.FullName.Contains("/Repository/") && x.Name.EndsWith(".json")))
        {
            var m = JsonSerializer.Deserialize<Package>(Entry(e, 65536))!;
            if (Valid(m)) rows.Add(m);
        }
        Require(rows.Count is > 0 and <= 512, "Empty or oversized plugin catalog");
        return rows.OrderBy(x => x.Name).ThenByDescending(x => Version.Parse(x.PluginVersion)).ToArray();
    }
    static Package[] ParseRegistry(byte[] bytes)
    {
        var rows = JsonSerializer.Deserialize<Package[]>(bytes);
        Require(rows is { Length: > 0 and <= 512 } && rows.All(Valid), "Invalid registry");
        return rows!;
    }
    static Package[]? Cached(string path, out byte[]? validBytes)
    {
        validBytes = null;
        if (!File.Exists(path)) return null;
        try
        {
            var bytes = Read(path);
            var rows = ParseRegistry(bytes);
            validBytes = bytes;
            return rows;
        }
        catch (Exception e) when (e is JsonException or InvalidDataException or IOException or UnauthorizedAccessException)
        {
            return null;
        }
    }
    internal static void ReplaceIndex(byte[] bytes)
    {
        Require(bytes.Length <= 1 << 20, "Catalog size");
        ParseRegistry(bytes);
        Cached(Catalog, out var previous);
        if (previous != null) Save(Catalog + ".bak", previous);
        Save(Catalog, bytes);
    }
    static Package[] Registry(out bool fallback)
    {
        var current = Cached(Catalog, out _);
        fallback = false;
        if (current != null) return current;
        var backup = Catalog + ".bak";
        fallback = File.Exists(Catalog) || File.Exists(backup);
        if (Cached(backup, out _) is { } saved) return saved;
        using var snapshot = typeof(Packages).Assembly.GetManifestResourceStream("official.json")!;
        return JsonSerializer.Deserialize<Package[]>(snapshot)!;
    }
    // Inspection uses PE metadata. Never execute a module initializer while browsing.
    internal static Dictionary<string, byte[]> Libraries(byte[] bytes, bool raw, Dictionary<string, byte[]>? native = null)
    {
        var files = new Dictionary<string, byte[]>(StringComparer.OrdinalIgnoreCase);
        int sum = 0;
        void Add(byte[] b, string? file = null)
        {
            Require((sum += b.Length) <= 128 << 20, "Expanded package too large");
            using var pe = new PEReader(new MemoryStream(b));
            if (!pe.HasMetadata)
            {
                if (native != null && file != null && pe.PEHeaders.CoffHeader.Machine == Machine.Amd64 &&
                    Regex.IsMatch(file, @"\A(?:runtimes/win-x64/native/)?[a-zA-Z0-9._+-]+\.dll\z", RegexOptions.IgnoreCase))
                    Require(native.TryAdd(Path.GetFileName(file), b), "Ambiguous native dependency");
                return;
            }
            var md = pe.GetMetadataReader(); if (!md.IsAssembly) return;
            var name = md.GetString(md.GetAssemblyDefinition().Name);
            if (name is "OpenTabletDriver.Plugin" or "Newtonsoft.Json" or "JetBrains.Annotations") return;
            Require(files.TryAdd(name, b), "Ambiguous dependency " + name);
        }
        if (raw) Add(bytes);
        else
        {
            using var z = new ZipArchive(new MemoryStream(bytes));
            Require(z.Entries.Count <= 512, "Package size");
            foreach (var e in z.Entries.Where(x => x.Name.EndsWith(".dll", StringComparison.OrdinalIgnoreCase))) Add(Entry(e, 64 << 20), e.FullName);
        }
        Require(files.Count > 0, "No managed assemblies"); return files;
    }
    internal static string[] References(Dictionary<string, byte[]> files)
    {
        HashSet<string> versions = [];
        foreach (var file in files.Values)
        {
            using var pe = new PEReader(new MemoryStream(file)); var m = pe.GetMetadataReader();
            foreach (var h in m.AssemblyReferences)
            {
                var r = m.GetAssemblyReference(h);
                if (m.GetString(r.Name) == "OpenTabletDriver.Plugin") versions.Add(r.Version.ToString());
            }
        }
        return versions.ToArray();
    }
    internal static bool Supports(string[] refs) => refs.Length > 0 && refs.All(s => Version.TryParse(s, out var v) && v.Major == 0 && v.Minor == 6 && v <= Api);
    internal static object Store(byte[] bytes, bool raw, string name, string version, bool upstream)
    {
        var libs = Libraries(bytes, raw); var refs = References(libs);
        var id = Hash(bytes); var folder = Location(id);
        var info = new { id, name, version, raw, upstream, refs, eligible = Supports(refs), dll = libs.Keys };
        Save(Path.Combine(folder, "plugin.bin"), bytes); Write(Path.Combine(folder, "info.json"), info);
        return info;
    }
    static bool Approved(string id)
    {
        try
        {
            var marker = Read(Path.Combine(Location(id), "approved"), 16384);
            return ProtectedData.Unprotect(marker, null, DataProtectionScope.CurrentUser).SequenceEqual(Convert.FromHexString(id));
        }
        catch (Exception e) when (e is IOException or CryptographicException or UnauthorizedAccessException) { return false; }
    }
    internal static Dictionary<string, byte[]> Open(string id, bool trusted = true, Dictionary<string, byte[]>? native = null)
    {
        var path = Location(id); var info = JsonFile(Path.Combine(path, "info.json"));
        var b = Read(Path.Combine(path, "plugin.bin"), 64 << 20);
        Require(Hash(b) == id && (!trusted || Approved(id)), "Unapproved or modified DLL");
        var libs = Libraries(b, info["raw"]!.GetValue<bool>(), native);
        Require(Supports(References(libs)), "Unsupported Plugin API");
        return libs;
    }
    internal static Library Load(string id)
    {
        var native = new Dictionary<string, byte[]>(StringComparer.OrdinalIgnoreCase);
        var assemblies = Open(id, true, native);
        return new Library(assemblies, native);
    }
    static IEnumerable<JsonNode> PluginStores(JsonNode? n)
    {
        if (n is JsonObject obj)
        {
            if (obj["Path"] is JsonValue && obj["Settings"] is JsonArray) { yield return obj; yield break; }
            foreach (var child in obj) foreach (var item in PluginStores(child.Value)) yield return item;
        }
        else if (n is JsonArray list)
            foreach (var child in list) foreach (var item in PluginStores(child)) yield return item;
    }
    static object List()
    {
        var installed = new List<object>();
        foreach (var folder in Directory.EnumerateDirectories(Folder).Where(p => Path.GetFileName(p).Length == 64).Take(512))
        {
            var id = Path.GetFileName(folder);
            try
            {
                var info = JsonFile(Path.Combine(Location(id), "info.json"));
                info["id"] = id;
                info["approved"] = Approved(id);
                info["intact"] = HashFile(Path.Combine(folder, "plugin.bin")) == id;
                installed.Add(info);
            }
            catch (Exception e) { installed.Add(new { id, error = e.Message }); }
        }
        var catalog = Registry(out bool fallback);
        return new { installed, api = Api.ToString(), catalog, fallback };
    }
    static string OtdRoot => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "OpenTabletDriver");
    static byte[] Pack(string folder)
    {
        using var b = new MemoryStream();
        using (var z = new ZipArchive(b, ZipArchiveMode.Create, true))
        {
            long total = 0;
            foreach (var f in Directory.EnumerateFiles(folder, "*.dll").Order().Take(128))
            {
                Require((total += new FileInfo(f).Length) <= 128 << 20, "Folder size");
                var entry = z.CreateEntry(Path.GetFileName(f)); entry.LastWriteTime = new DateTimeOffset(2000, 1, 1, 0, 0, 0, TimeSpan.Zero); using var w = entry.Open(); w.Write(Read(f, 64 << 20)); Require(b.Length < 64 << 20, "Package size");
            }
        }
        Require(b.Length <= 64 << 20, "Package size"); return b.ToArray();
    }
    internal static async Task<object> Handle(JsonObject q)
    {
        Directory.CreateDirectory(Local(Folder));
        var id = q.String("id"); var file = q.String("file").Trim('"'); var op = q.String("op");
        if (op is "install" or "trust" or "import" or "revoke" or "uninstall")
            Require(q["confirm"]?.GetValue<bool>() == true, "Confirmation required");
        if (op == "packages") return List();
        if (op == "sync")
        {
            var entries = Index(await Download("https://codeload.github.com/OpenTabletDriver/Plugin-Repository/zip/HEAD", 4 << 20));
            ReplaceIndex(JsonSerializer.SerializeToUtf8Bytes(entries)); return List();
        }
        if (op == "otd-settings")
        {
            Require(file == "" || Path.GetExtension(file).Equals(".json", StringComparison.OrdinalIgnoreCase), "OTD settings JSON");
            var settings = JsonFile(file == "" ? Path.Combine(OtdRoot, "settings.json") : file);
            return settings["Profiles"]?.AsArray().Select(p => new { device = p.String("Tablet"), stores = PluginStores(p).Concat(PluginStores(settings["Tools"])).ToArray() }).ToArray() ?? [];
        }
        if (op == "scan")
        {
            var root = file == "" ? Path.Combine(OtdRoot, "Plugins") : file;
            return Directory.EnumerateDirectories(Local(root)).Take(128).ToArray();
        }
        if (op == "install")
        {
            var m = Registry(out _).FirstOrDefault(x => x.SHA256.Equals(id, StringComparison.OrdinalIgnoreCase))
                ?? throw new InvalidDataException("Catalog changed");
            Require(m.Eligible, "OTD version range");
            var b = await Download(m.DownloadUrl, 64 << 20, m.SHA256);
            Store(b, false, m.Name, m.PluginVersion, true);
        }
        else if (op == "import")
        {
            Require(Path.IsPathFullyQualified(file) && !file.StartsWith(@"\\"), "Local DLL, ZIP or plugin directory required");
            file = Local(file);
            var folder = Directory.Exists(file); var raw = !folder && Path.GetExtension(file).Equals(".dll", StringComparison.OrdinalIgnoreCase);
            Require(folder || raw || Path.GetExtension(file).Equals(".zip", StringComparison.OrdinalIgnoreCase), "DLL or ZIP");
            var b = folder ? Pack(file) : Read(file, 64 << 20);
            Store(b, raw, Path.GetFileName(file), "local", false);
        }
        else if (op == "uninstall")
        {
            var dir = Location(id);
            Require((File.GetAttributes(dir) & FileAttributes.ReparsePoint) == 0, "Invalid package directory");
            foreach (var name in new[] { "approved", "plugin.bin", "info.json" }) File.Delete(Path.Combine(dir, name));
            Directory.Delete(dir, false);
        }
        else if (op == "revoke") File.Delete(Path.Combine(Location(id), "approved"));
        else if (op == "trust") { Open(id, false); Save(Path.Combine(Location(id), "approved"), ProtectedData.Protect(Convert.FromHexString(id), null, DataProtectionScope.CurrentUser)); }
        else if (op == "inspect") return Host.Inspect(id);
        else throw new InvalidOperationException();
        return List();
    }
}
