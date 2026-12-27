global using System.Text.Json;
global using System.Text.Json.Nodes;
global using System.Security.Cryptography;
global using System.IO.Compression;
global using System.Text.RegularExpressions;
global using static Tabbi.Util;
namespace Tabbi;

internal static class Util
{
    internal const string VersionName = "1.0.1-beta.2";
    internal static readonly Version Api = new("0.6.8.1");
    internal static string Data = "";
    internal static string Root = "";
    internal static string PathIn(string path) => Path.Combine(Data, path);
    internal static string String(this JsonNode? j, string k) => j?[k]?.GetValue<string>() ?? "";
    internal static string Hash(byte[] bytes) => Convert.ToHexString(SHA256.HashData(bytes));
    internal static string Local(string file)
    {
        Require(Path.IsPathFullyQualified(file) && Path.GetPathRoot(file)?.Length == 3 && !file.AsSpan(2).Contains(':'), "Local path required");
        Require(!file.Split('\\', '/').Any(part => part.EndsWith('.') || part.EndsWith(' ')), "Ambiguous path");
        var full = Path.GetFullPath(file);
        Require(Path.GetPathRoot(full)?.Length == 3 && char.IsAsciiLetter(full[0]), "Invalid drive");
        Require(new DriveInfo(full[..3]).DriveType is DriveType.Fixed or DriveType.Removable or DriveType.Ram, "Local disk required");
        var p = full[..3];
        foreach (var part in full[3..].Split('\\', StringSplitOptions.RemoveEmptyEntries))
        {
            Require(!Regex.IsMatch(part, @"\A(?:CON|PRN|AUX|NUL|COM[1-9¹²³]|LPT[1-9¹²³])(?:\.|\z)", RegexOptions.IgnoreCase | RegexOptions.CultureInvariant), "Reserved device");
            p = Path.Combine(p, part);
            try { Require(!File.GetAttributes(p).HasFlag(FileAttributes.ReparsePoint), "Linked path"); }
            catch (Exception e) when (e is FileNotFoundException or DirectoryNotFoundException) { }
        }
        return full;
    }
    internal static FileStream Exclusive(string file)
    {
        Directory.CreateDirectory(Local(Path.GetDirectoryName(file)!));
        return new FileStream(Local(file), FileMode.OpenOrCreate, FileAccess.ReadWrite, FileShare.None);
    }
    internal static string HashFile(string file) { using var stream = File.OpenRead(Local(file)); return Convert.ToHexString(SHA256.HashData(stream)); }
    internal static byte[] Read(string file, int max = 1 << 20)
    {
        using var s = File.OpenRead(Local(file));
        if (s.Length is < 1 || s.Length > max) throw new InvalidDataException("Size limit");
        var data = new byte[s.Length]; s.ReadExactly(data); return data;
    }
    internal static string ReadText(string path, int max) => System.Text.Encoding.UTF8.GetString(Read(path, max));
    internal static JsonObject JsonFile(string path, int max = 1 << 20) => JsonNode.Parse(Read(path, max))!.AsObject();
    internal static void Save(string file, byte[] bytes)
    {
        file = Local(file);
        Directory.CreateDirectory(Path.GetDirectoryName(file)!);
        string tmp = file + "." + Guid.NewGuid().ToString("N");
        try
        {
            using (var f = new FileStream(tmp, FileMode.CreateNew, FileAccess.Write, FileShare.None)) { f.Write(bytes); f.Flush(true); }
            File.Move(tmp, file, true);
        }
        finally { File.Delete(tmp); }
    }
    internal static void Write(string file, object obj) => Save(file, JsonSerializer.SerializeToUtf8Bytes(obj));
    internal static void Require(bool ok, string msg) { if (!ok) throw new InvalidDataException(msg); }
    internal static void Reply(object obj) { Console.WriteLine(JsonSerializer.Serialize(obj)); Console.Out.Flush(); }
    internal static async Task<byte[]> Download(string url, int max, string? expected = null)
    {
        var retry = PathIn("github-retry");
        if (File.Exists(retry))
        {
            long until = 0;
            try { long.TryParse(ReadText(retry, 32), out until); }
            catch (InvalidDataException) { } // Advisory state only.
            var now = DateTimeOffset.UtcNow.ToUnixTimeSeconds();
            if (until > now && until <= now + 86400)
                throw new IOException("GitHub rate limit. Retry after " + DateTimeOffset.FromUnixTimeSeconds(until));
        }
        using var client = new HttpClient(new HttpClientHandler { AllowAutoRedirect = false, UseCookies = false });
        client.DefaultRequestHeaders.UserAgent.ParseAdd("Tabbi/1.0");
        using var cts = new CancellationTokenSource(TimeSpan.FromMinutes(3));
        var uri = new Uri(url);
        for (int i = 0; i < 5; i++)
        {
            Require(uri.Scheme == "https" && uri.IsDefaultPort && uri.UserInfo == "" &&
                uri.IdnHost is "github.com" or "api.github.com" or "codeload.github.com" or "release-assets.githubusercontent.com" or "objects.githubusercontent.com" or "github-releases.githubusercontent.com", "HTTPS GitHub URL required");
            using var res = await client.GetAsync(uri, HttpCompletionOption.ResponseHeadersRead, cts.Token);
            if ((int)res.StatusCode is >= 300 and < 400 && res.Headers.Location is { } next) { uri = new Uri(uri, next); continue; }
            if ((int)res.StatusCode is 429 or 403)
            {
                var now = DateTimeOffset.UtcNow;
                var after = res.Headers.RetryAfter;
                long retryAt = (after?.Date ?? now.Add(after?.Delta ?? TimeSpan.FromMinutes(1))).ToUnixTimeSeconds();
                if (res.Headers.TryGetValues("X-RateLimit-Reset", out var resets) && long.TryParse(resets.FirstOrDefault(), out long reset))
                    retryAt = Math.Max(retryAt, reset);
                Write(retry, Math.Clamp(retryAt, now.ToUnixTimeSeconds() + 1, now.ToUnixTimeSeconds() + 86400));
                throw new IOException($"GitHub HTTP {(int)res.StatusCode} · Retry-After {after?.ToString() ?? "—"}");
            }
            res.EnsureSuccessStatusCode();
            var size = res.Content.Headers.ContentLength ?? 0;
            Require(size <= max, "Download limit");
            using var stream = await res.Content.ReadAsStreamAsync(cts.Token);
            using var buffer = new MemoryStream((int)size);
            var block = new byte[65536]; int n; long nextReport = 0;
            while ((n = await stream.ReadAsync(block, cts.Token)) != 0)
            {
                Require(buffer.Length + n <= max, "Download limit");
                buffer.Write(block, 0, n);
                if (buffer.Length >= nextReport) { Reply(new { progress = buffer.Length, total = size }); nextReport = buffer.Length + 1048576; }
            }
            var b = buffer.ToArray();
            Require(b.Length > 0 && (size == 0 || size == b.Length) && (expected == null || Hash(b) == expected.ToUpperInvariant()), "SHA-256 or length mismatch");
            Reply(new { progress = b.Length, total = b.Length }); return b;
        }
        throw new InvalidDataException("Too many redirects");
    }
    internal static byte[] Entry(ZipArchiveEntry e, int max)
    {
        Require(e.Length >= 0 && e.Length <= max, "ZIP size");
        using var f = e.Open(); var b = new byte[e.Length]; f.ReadExactly(b); Require(f.ReadByte() < 0, "ZIP size"); return b;
    }
}
internal static class Program
{
    static async Task<int> Main(string[] args)
    {
        try
        {

            Root = Local(Path.GetFullPath(args[0])); Data = Local(Path.GetFullPath(args[1]));
            if (args.Length == 6 && args[2] == "--commit") { Updates.Commit(); return 0; }
            var q = JsonNode.Parse(Console.ReadLine()!)!.AsObject();
            var op = q.String("op");
            if (op == "run") { Host.Run(q); return 0; }
            object result = op switch
            {
                "sync" or "packages" or "install" or "import" or "scan" or "inspect" or "trust" or "revoke" or "uninstall" or "otd-settings" => await Packages.Handle(q),
                "skip-version" or "check" or "fetch" or "apply" or "rollback" or "recover" => await Updates.Handle(q),
                "report-info" or "send-report" => await Reports.Handle(q),
                _ => throw new InvalidOperationException("Unknown operation")
            };
            Reply(new { result }); return 0;
        }
        catch (Exception e)
        {
            var error = e.GetBaseException().Message;
            Console.Error.WriteLine(error); return 1;
        }
    }
}
