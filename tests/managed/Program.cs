using System.Security.Cryptography;
using System.Security.Cryptography.Pkcs;
using System.Security.Cryptography.X509Certificates;
using System.Text.Json;
using System.Text.Json.Nodes;
using System.IO.Compression;
using System.Numerics;
using OpenTabletDriver.Plugin;
using OpenTabletDriver.Plugin.Output;
using OpenTabletDriver.Plugin.Tablet;
using OpenTabletDriver.Plugin.Attributes;
using OpenTabletDriver.Plugin.DependencyInjection;
using Tabbi;
using static Tabbi.Util;

if (args.Contains("--matrix") || args.Contains("--catalog")) { await Matrix.Check(args); return; }
void Deny(Action task)
{
    try { task(); }
    catch (Exception e) when (e is CryptographicException or InvalidDataException or IOException or JsonException) { return; }
    throw new Exception("Invalid input accepted");
}
Root = Path.GetFullPath("build/next/tests/" + Guid.NewGuid().ToString("N"));
Data = Path.Combine(Root, "data");
Directory.CreateDirectory(Data);
foreach (string path in new[] { @"\\server\share\file", @"\\?\C:\file", @"C:\file:stream", @"C:\bad.\file", @"C:\AUX.dll", "relative" })
    Deny(() => Local(path));
using var key = RSA.Create(2048);
var req = new CertificateRequest("CN=Tabbi test", key, HashAlgorithmName.SHA256, RSASignaturePadding.Pkcs1);
using var cert = req.CreateSelfSigned(DateTimeOffset.Now.AddMinutes(-5), DateTimeOffset.Now.AddHours(1));
byte[] Sign(object content)
{
    var cms = new SignedCms(new ContentInfo(JsonSerializer.SerializeToUtf8Bytes(content)), false);
    cms.ComputeSignature(new CmsSigner(cert) { IncludeOption = X509IncludeOption.EndCertOnly });
    return cms.Encode();
}
var manifest = new Release("Tabbi.release.1", "stable", "win-x64", "0.5.0", "ok", new() { { "app", new Asset("Tabbi.zip", new string('A', 64), 1, 200) } }, 1);
byte[] Detached(byte[] bytes)
{
    var cms = new SignedCms(new ContentInfo(bytes), true);
    cms.ComputeSignature(new CmsSigner(cert) { IncludeOption = X509IncludeOption.EndCertOnly });
    return cms.Encode();
}
await ReportTests.Check();
var signed = Sign(manifest);
Require(Updates.Verify(signed, cert.RawData, "stable").version == "0.5.0", "CMS");
Deny(() => Updates.Verify(signed, cert.RawData, "beta"));
Deny(() => Updates.Verify(signed, [0, 1], "stable"));
Deny(() => Updates.Verify(Sign(manifest with { flavor = "-net10" }), cert.RawData, "stable"));
Deny(() => Updates.RequireSpace(1, 200));
Updates.RequireSpace(10 << 20, 1 << 20);
Deny(() => Updates.Order("1.0.01"));
Deny(() => Updates.Order("1.0.1-beta.08"));
Require(Updates.Order("2.0.0-beta.1") > Updates.Order("1.99.99"), "Major order");
Deny(() => Updates.Verify(Sign(manifest with { target = "win-arm64" }), cert.RawData, "stable"));
signed[^1] ^= 1; Deny(() => Updates.Verify(signed, cert.RawData, "stable"));
Console.WriteLine("CMS pin, signature, channel, platform checks passed");
var payload = Path.Combine(Root, "payload");
var names = new[] { "LICENSE", "NOTICE.md", "README.md", "README.ru.md", "Tabbi-source.zip", "WebView2Loader.dll", "tabbi-cli.exe", "Tabbi.Service.exe", "Tabbi.exe", "licenses/sample.txt" };
foreach (var name in names) { Save(Path.Combine(payload, name), [2]); Save(Path.Combine(Root, name), [1]); }
Save(PathIn("settings.json"), [42]);
Require(Updates.StagedPath(payload, "licenses/sample.txt") == Path.Combine(payload, "licenses", "sample.txt"), "Staged license");
foreach (var entry in new[] { "../other.txt", "licenses/../Tabbi.exe", "C:/other.txt", "licenses/invalid:name.txt" })
    Deny(() => Updates.StagedPath(payload, entry));
var zip = Path.Combine(Root, "test.zip");
ZipFile.CreateFromDirectory(payload, zip);
Deny(() => Updates.Prepare(zip, new string('0', 64)));
using (Exclusive(Path.Combine(Root, ".tabbi-update/commit.lock")))
    Deny(() => Updates.Prepare(zip, HashFile(zip)));
Updates.Prepare(zip, HashFile(zip));
Deny(() => Updates.Prepare(zip, HashFile(zip)));
var work = Path.Combine(Root, ".tabbi-update"); var marker = Path.Combine(work, "pending");
var folder = Path.Combine(work, File.ReadAllText(marker)); var before = Path.Combine(folder, "old"); var after = Path.Combine(folder, "new");
File.WriteAllBytes(Path.Combine(Root, "tabbi-cli.exe"), [2]);
Updates.ReplaceFiles(before);
Require(names.All(n => Read(Path.Combine(Root, n))[0] == 1), "Partial transaction recovery");
Updates.ReplaceFiles(after); Require(names.All(n => Read(Path.Combine(Root, n))[0] == 2), "Installation");
File.Copy(marker, Path.Combine(work, "previous")); File.Delete(marker);
Updates.Prepare(null);
Updates.ReplaceFiles(Path.Combine(work, File.ReadAllText(marker), "new"));
Require(names.All(n => Read(Path.Combine(Root, n))[0] == 1) && Read(PathIn("settings.json"))[0] == 42, "Rollback and settings");
Save(Path.Combine(after, "Tabbi.exe"), [9]); Deny(() => Updates.ReplaceFiles(after));
File.Delete(marker);
using (var z = ZipFile.Open(zip, ZipArchiveMode.Update)) { z.CreateEntry("../escaped"); }
Deny(() => Updates.Prepare(zip, HashFile(zip)));
Require(!File.Exists(Path.Combine(Root, "escaped")), "Archive traversal");
Require(Directory.GetDirectories(work).Length == 2, "Uncommitted staging directory leaked");
Console.WriteLine("Update, interruption, rollback, mutation and invalid ZIP paths passed");
Require(Updates.Order("1.0.1-beta.12") > Updates.Order("1.0.1-beta.2") && Updates.Order("1.0.1") > Updates.Order("1.0.1-beta.12"), "Beta order");
Deny(() => Updates.Verify(Sign(manifest with { protocol = 2 }), cert.RawData, "stable"));
Save(PathIn("publisher.cer"), cert.RawData);
var language = JsonSerializer.SerializeToUtf8Bytes(new { en = new { home = "Fixture" } });
var preview = manifest with { version = "1.0.1", files = new() { ["locales"] = new("locale.json", Hash(language), 9, language.Length) } };
var request = new JsonObject { ["op"] = "check", ["repo"] = "local/project", ["channel"] = "stable", ["installed"] = "1.0.0", ["component"] = "locales" };
Task<byte[]> Fetch(string url, int max, string? expected)
{
    if (url == "https://github.com/local/project/releases/download/v1.0.1/locale.json.p7s" && max == 65536)
        return Task.FromResult(Detached(language));
    Require(max == (expected == null ? 1 << 20 : language.Length) && url == "https://github.com/local/project/releases/download/" +
        (expected == null ? "tabbi-stable/release.p7m" : "v1.0.1/locale.json"), "Release route");
    return Task.FromResult(expected == null ? Sign(preview) : language);
}
foreach (var failure in new Exception[] { new HttpRequestException("offline"), new HttpRequestException("unavailable", null, System.Net.HttpStatusCode.ServiceUnavailable), new TaskCanceledException("timeout") })
{
    try { await Updates.Handle(request, (_, _, _) => Task.FromException<byte[]>(failure)); throw new Exception("Network failure ignored"); }
    catch (Exception e) when (e == failure) { }
    Require(!File.Exists(PathIn("updates/notice.json")), "Failed check changed cache");
}
try
{
    await Updates.Handle(request, (_, _, _) => Task.FromException<byte[]>(new HttpRequestException("missing", null, System.Net.HttpStatusCode.NotFound)));
    throw new Exception("Missing release accepted");
}
catch (InvalidDataException e) when (e.Message == "Channel manifest not found") { }
Require(!File.Exists(PathIn("updates/notice.json")), "Missing channel poisoned cache");
Save(PathIn("updates/stable.skip"), new byte[1024]);
Save(PathIn("updates/locales.revision"), new byte[1024]);
Deny(() => Updates.Handle(request, Fetch).GetAwaiter().GetResult());
File.Delete(PathIn("updates/locales.revision"));
Write(PathIn("github-retry"), DateTimeOffset.UtcNow.ToUnixTimeSeconds() + 60);
Deny(() => Download("https://example.invalid", 16).GetAwaiter().GetResult());
File.Delete(PathIn("github-retry"));
Deny(() => Download("http://github.com", 16).GetAwaiter().GetResult());
foreach (var url in new[] { "https://example.invalid/", "https://user@github.com/", "https://github.com:444/" })
    Deny(() => Download(url, 16).GetAwaiter().GetResult());
using (Exclusive(PathIn("updates/session.lock")))
    Deny(() => Updates.Handle(request, Fetch).GetAwaiter().GetResult());
var notice = JsonSerializer.SerializeToNode(await Updates.Handle(request, Fetch))!;
Require(notice["history"]!.AsArray().Count == 1, "Release history");
Require(notice["available"]![0]!.GetValue<string>() == "locales" && notice["sizes"]!["locales"]!.GetValue<long>() == language.Length, "Notice");
request["op"] = "skip-version";
request["version"] = "1.0.1";
request["confirm"] = true;
request["repo"] = "other/project";
Deny(() => Updates.Handle(request).GetAwaiter().GetResult());
request["repo"] = "local/project";
await Updates.Handle(request);
request["op"] = "check";
Require(JsonSerializer.SerializeToNode(await Updates.Handle(request, Fetch))!["skipped"]!.GetValue<bool>(), "Skipped version");
request["op"] = "fetch";
request["confirm"] = false;
Deny(() => Updates.Handle(request, (_, _, _) => Task.FromResult(new byte[] { 1 })).GetAwaiter().GetResult());
Deny(() => Updates.Handle(request, (url, max, hash) => hash == null ? Fetch(url, max, hash) : throw new IOException("connection reset")).GetAwaiter().GetResult());
Deny(() => Updates.Handle(request, (_, _, hash) => Task.FromResult(hash == null ? Detached([0]) : language)).GetAwaiter().GetResult());
Require(!File.Exists(PathIn("updates/" + Hash(language) + ".package")), "Interrupted package cached");
await Updates.Handle(request, Fetch);
request["op"] = "apply";
Deny(() => Updates.Handle(request).GetAwaiter().GetResult());
request["confirm"] = true;
var cachedSig = PathIn("updates/" + Hash(language) + ".package.p7s");
Save(cachedSig, Detached([42]));
Deny(() => Updates.Handle(request).GetAwaiter().GetResult());
Save(cachedSig, Detached(language));
await Updates.Handle(request);
Require(File.Exists(PathIn("locales.bundle")), "Signed overlay");
Deny(() => Updates.Handle(request).GetAwaiter().GetResult());
request["op"] = "check";
Deny(() => Updates.Handle(request, (_, _, _) => Task.FromResult(Sign(manifest))).GetAwaiter().GetResult());
foreach (var asset in new[] { preview.files["locales"] with { revision = 8 }, preview.files["locales"] with { size = 1 } })
    Deny(() => Updates.Handle(request, (_, _, _) => Task.FromResult(Sign(preview with { files = new() { ["locales"] = asset } }))).GetAwaiter().GetResult());
var split = manifest with { version = "1.0.2", layout = 2,
    files = new() { ["app"] = manifest.files["app"] with { name = "Tabbi-1.0.2-Portable-x64.zip" } },
    components = new() { ["locales"] = preview.files["locales"] with { name = "Tabbi-1.0.2-locales.json", revision = 10 } } };
Deny(() => Updates.Verify(Sign(split with { components = split.files }), cert.RawData, "stable"));
Deny(() => Updates.Verify(Sign(split with { version = "1.0.1" }), cert.RawData, "stable"));
await Updates.Handle(request, (_, _, _) => Task.FromResult(Sign(split)));
foreach (var part in new[] { "app", "locales" })
{
    request["op"] = "fetch"; request["component"] = part; request["version"] = "1.0.2";
    var route = part == "app" ? "v1.0.2/Tabbi-1.0.2-Portable-x64.zip" : "tabbi-stable/Tabbi-1.0.2-locales.json";
    int calls = 0;
    Task<byte[]> Route(string url, int max, string? expected)
    {
        if (url != "https://github.com/local/project/releases/download/" + route + (calls++ == 0 ? ".p7s" : "")) throw new Exception("Wrong package route");
        return Task.FromResult(expected == null ? Detached(language) : language);
    }
    if (part == "app") Deny(() => Updates.Handle(request, Route).GetAwaiter().GetResult());
    else await Updates.Handle(request, Route);
    Require(calls == 2, "Route not exercised");
}
request["op"] = "check";
request["installed"] = split.version;
var incremental = JsonSerializer.SerializeToNode(await Updates.Handle(request, (_, _, _) => Task.FromResult(Sign(split))))!;
Require(incremental["available"]!.AsArray().Count == 1 && incremental["available"]![0]!.GetValue<string>() == "locales", "Same version data update");
Console.WriteLine("Signed check, simulated GitHub transport, fetch, bad digest, consent, overlay and replay tests passed");
var fixture = Read(typeof(ProbeFilter).Assembly.Location, 1 << 20);
var info = JsonSerializer.SerializeToNode(Packages.Store(fixture, true, "fixture", "1", false));
var id = info.String("id");
Deny(() => Packages.Open(id));
foreach (string op in new[] { "install", "trust", "revoke", "uninstall", "import" })
    Deny(() => Packages.Handle(new JsonObject { ["op"] = op, ["id"] = id }).GetAwaiter().GetResult());
await Packages.Handle(new JsonObject { ["op"] = "trust", ["confirm"] = true, ["id"] = id });
var types = JsonSerializer.SerializeToNode(Host.Inspect(id))!.AsArray(); Require(types.Count == 4, "Host discovery");
var model = new TabletConfiguration { Name = "test", DigitizerIdentifiers = [], Specifications = new() { Pen = new() { MaxPressure = 2047 }, Digitizer = new() { Width = 152, Height = 95, MaxX = 15200, MaxY = 9500 } } };
JsonObject Config(params string[] classes)
{
    return JsonSerializer.SerializeToNode(new { tablet = model, extensions = classes.Select(type => new { id, type, settings = type == "ProbeFilter" ? (object)new[] { new { Property = "Factor", Value = 3 } } : null }) })!.AsObject();
}
if (args.Contains("--original"))
{
    const string digest = "6FD61F84A0857FE9D835CF21C328193C06A392C934DB9F9758FC86697DCE3190";
    var bytes = Read(Path.GetFullPath(File.Exists("build/next/HawkuFilters.zip") ? "build/next/HawkuFilters.zip" : "build/next/audit/"+digest+".bin"));
    Require(Hash(bytes) == digest, "Fixture digest");
    Packages.Store(bytes, false, "HawkuFilters", "0.3.1.0", true);
    await Packages.Handle(new JsonObject { ["op"] = "trust", ["confirm"] = true, ["id"] = digest });
    var lib = new Library(Packages.Open(digest));
    var type = lib.Types().Single(t => t.Name == "NoiseReduction");
    var filter = (IPositionedPipelineElement<IDeviceReport>)Activator.CreateInstance(type)!;
    type.GetProperty("TabletReference")!.SetValue(filter, new TabletReference(model, []));
    type.GetProperty("Samples")!.SetValue(filter, 4);
    type.GetProperty("DistanceThreshold")!.SetValue(filter, 0.5f);
    using var reference = new ReferenceOutput { Elements = [filter] };
    var spec = JsonSerializer.SerializeToNode(new { tablet = model, extensions = new[] { new { id = digest, type = type.FullName, settings = new { Samples = 4 } } } })!.AsObject();
    using var managed = new Host(spec);
    int changed = 0;
    for (int i = 0; i < 2048; i++)
    {
        var xy = new Vector2(1020 + i % 21 + MathF.Sin(i * 0.1f) * 10, 800 + i % 14);
        var actual = managed.Process(1, new Sample { Position = xy, Pressure = 12 })!;
        reference.Read(new Sample { Position = xy, Pressure = 12 });
        Require(actual.Position == reference.Last, "OTD filter disagreement");
        if (Vector2.Distance(actual.Position, xy) > 0.01f) changed++;
    }
    Require(changed > 1000, "No filter response");
    Console.WriteLine("Original Hawku Noise Reduction matched the OTD output pipeline on 2048 points, changed " + changed);
}
using (var host = new Host(Config("ProbeFilter", "ProbeTool", "ProbeBinding", "ProbeOutput")))
{
    var r = host.Process(1, new Sample { Position = new(14, 32), Pressure = 10 });
    Require(r!.Position.X == 42 && r.Position.Y == 33, "Pipeline event");
    host.Process(3, new OutOfRangeReport([]));
}
Require((string?)AppContext.GetData("test-otd") == "tool press output release dispose ", "Plugin lifecycle");
await Packages.Handle(new JsonObject { ["op"] = "revoke", ["confirm"] = true, ["id"] = id }); Deny(() => Packages.Open(id));
Save(Path.Combine(Packages.Location(id), "plugin.bin"), [1]); Deny(() => Packages.Open(id, false));
await Packages.Handle(new JsonObject { ["op"] = "uninstall", ["confirm"] = true, ["id"] = id });
Require(!Directory.Exists(Packages.Location(id)), "Uninstall");
var catalog = JsonSerializer.SerializeToNode(await Packages.Handle(new JsonObject { ["op"] = "packages" }))!;
Require(catalog["catalog"]!.AsArray().Count == 105, "Offline OTD snapshot");
var cacheFile = PathIn("otd/catalog.json");
var single = JsonSerializer.SerializeToUtf8Bytes(new[] { catalog["catalog"]![0] });
Packages.ReplaceIndex(single);
Packages.ReplaceIndex(JsonSerializer.SerializeToUtf8Bytes(catalog["catalog"]));
Deny(() => Packages.ReplaceIndex("[null]"u8.ToArray()));
foreach (var bad in new[] { "["u8.ToArray(), "[null]"u8.ToArray(), "[{}]"u8.ToArray(), new byte[(1 << 20) + 1] })
{
    Save(cacheFile, bad);
    var result = JsonSerializer.SerializeToNode(await Packages.Handle(new JsonObject { ["op"] = "packages" }))!;
    Require(result["fallback"]!.GetValue<bool>() && result["catalog"]!.AsArray().Count == 1, "Last valid catalog");
}
Save(cacheFile + ".bak", "null"u8.ToArray());
var embedded = JsonSerializer.SerializeToNode(await Packages.Handle(new JsonObject { ["op"] = "packages" }))!;
Require(embedded["fallback"]!.GetValue<bool>() && embedded["catalog"]!.AsArray().Count == 105, "Fallback to embedded catalog");
Packages.ReplaceIndex(single);
var repaired = JsonSerializer.SerializeToNode(await Packages.Handle(new JsonObject { ["op"] = "packages" }))!;
Require(!repaired["fallback"]!.GetValue<bool>() && repaired["catalog"]!.AsArray().Count == 1, "Catalog repair");
Console.WriteLine("Catalog validation, backup, offline fallback and repair passed");
Console.WriteLine("Trust, binding, tool, property, output, lifecycle, revocation and mutation passed");

public static class Track
{
    public static void Log(string value) => AppContext.SetData("test-otd", (string?)AppContext.GetData("test-otd") + value + " ");
}
public class ProbeTool : ITool
{
    public bool Initialize() { Track.Log("tool"); return true; }
    public void Dispose() => Track.Log("dispose");
}
public class ProbeBinding : IStateBinding
{
    public void Press(TabletReference t, IDeviceReport r) => Track.Log("press");
    public void Release(TabletReference t, IDeviceReport r) => Track.Log("release");
}
public class ProbeOutput : OutputMode
{
    protected override Matrix3x2 CreateTransformationMatrix() => Matrix3x2.Identity;
    protected override IAbsolutePositionReport Transform(IAbsolutePositionReport p) { p.Position += Vector2.UnitY; return p; }
    protected override void OnOutput(IDeviceReport p) { if (p is ITabletReport) Track.Log("output"); }
}
public class ProbeFilter : IPositionedPipelineElement<IDeviceReport>
{
    [TabletReference] public TabletReference? Tablet { get; set; }
    [Property("Amount")] public int Factor { get; set; }
    [OnDependencyLoad] public void Init() { if (Tablet == null || Factor != 3) throw new Exception("DI"); }
    public PipelinePosition Position => PipelinePosition.PreTransform;
    public void Consume(IDeviceReport? r) { if (r is ITabletReport p) p.Position *= new Vector2(Factor, 1); Emit?.Invoke(r); }
    public event Action<IDeviceReport?>? Emit;
}

[PluginIgnore]
public class ReferenceOutput : OutputMode
{
    public Vector2 Last;
    public uint Pressure;
    public int Reports;
    protected override Matrix3x2 CreateTransformationMatrix() => Matrix3x2.Identity;
    protected override IAbsolutePositionReport Transform(IAbsolutePositionReport p) => p;
    protected override void OnOutput(IDeviceReport p)
    {
        if (p is ITabletReport r) { Last = r.Position; Pressure = r.Pressure; Interlocked.Increment(ref Reports); }
    }
}
