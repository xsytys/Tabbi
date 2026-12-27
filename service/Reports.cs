using System.Net;
using System.Security.Cryptography;
using System.Text.Json;
using System.Text.Json.Nodes;

namespace Tabbi;

// Only a reviewed build can contain a destination. Neither WebView nor local
// settings can select a server, encryption key or arbitrary report content.
internal static class Reports
{
    internal record Target(string Endpoint, string PublicKey);
    static readonly string[] Fields = ["tablet", "reader", "rejected", "multiDisplay", "logOverflow", "safeMode"];

    internal static async Task<object> Handle(JsonObject q)
    {
        using var resource = typeof(Reports).Assembly.GetManifestResourceStream("report-target.json");
        var target = resource == null ? null : JsonSerializer.Deserialize<Target>(resource);
        if (q.String("op") == "report-info")
            return new { host = target == null ? "" : Address(target).IdnHost, version = VersionName };
        if (target == null) throw new InvalidDataException("Reporting disabled");
        using var client = new HttpClient(new HttpClientHandler { AllowAutoRedirect = false, UseCookies = false })
            { Timeout = TimeSpan.FromSeconds(10) };
        await Submit(q, target, client);
        return new { sent = true };
    }

    static Uri Address(Target target)
    {
        var address = new Uri(target.Endpoint, UriKind.Absolute);
        Require(address.Scheme == "https" && address.IsDefaultPort && address.UserInfo == "" &&
            address.PathAndQuery == "/v1/report/" && address.Fragment == "" && address.HostNameType == UriHostNameType.Dns,
            "Report destination");
        return address;
    }

    internal static async Task Submit(JsonObject q, Target target, HttpClient client)
    {
        var address = Address(target);
        Require(q.String("op") == "send-report" && q["confirm"]?.GetValue<bool>() == true &&
            q["auto"] == null && q.String("host") == address.IdnHost, "Report consent");
        if (q["report"] is not JsonObject report || report.Count != Fields.Length)
            throw new InvalidDataException("Report fields");
        var data = new JsonObject { ["schema"] = 1, ["version"] = VersionName };
        foreach (var name in Fields)
        {
            if (report[name] is not JsonValue field || !field.TryGetValue<bool>(out var value))
                throw new InvalidDataException("Report field");
            data[name] = value;
        }
        using var rsa = RSA.Create();
        var key = Convert.FromBase64String(target.PublicKey);
        rsa.ImportSubjectPublicKeyInfo(key, out var used);
        Require(used == key.Length && rsa.KeySize == 4096, "Report key");
        // The entire fixed, small schema fits in a single standard OAEP message.
        var bytes = JsonSerializer.SerializeToUtf8Bytes(data);
        Require(bytes.Length <= 446, "Report size");
        using var body = new ByteArrayContent(rsa.Encrypt(bytes, RSAEncryptionPadding.OaepSHA256));
        body.Headers.ContentType = new("application/octet-stream");
        using var request = new HttpRequestMessage(HttpMethod.Post, address) { Content = body };
        using var response = await client.SendAsync(request, HttpCompletionOption.ResponseHeadersRead);
        Require(response.StatusCode == HttpStatusCode.NoContent, "Report delivery failed");
    }
}
