using System.Net;
using System.Security.Cryptography;
using System.Text.Json.Nodes;
using Tabbi;
using static Tabbi.Util;

internal sealed class ReportTests : HttpMessageHandler
{
    readonly List<byte[]> messages = [];
    protected override async Task<HttpResponseMessage> SendAsync(HttpRequestMessage request, CancellationToken token)
    {
        Require(request.RequestUri!.AbsoluteUri == "https://reports.invalid/v1/report/" &&
            request.Method == HttpMethod.Post && !request.Headers.Any(), "Unexpected metadata");
        messages.Add(await request.Content!.ReadAsByteArrayAsync(token));
        return new HttpResponseMessage(messages.Count == 3 ? HttpStatusCode.Redirect : HttpStatusCode.NoContent);
    }

    internal static async Task Check()
    {
        using var key = RSA.Create(4096);
        var target = new Reports.Target("https://reports.invalid/v1/report/", Convert.ToBase64String(key.ExportSubjectPublicKeyInfo()));
        using var mock = new ReportTests();
        using var client = new HttpClient(mock);
        var report = new JsonObject { ["tablet"] = true, ["reader"] = true, ["rejected"] = false,
            ["multiDisplay"] = true, ["logOverflow"] = false, ["safeMode"] = false };
        var q = new JsonObject { ["op"] = "send-report", ["report"] = report, ["host"] = "reports.invalid" };
        async Task Denied(Reports.Target t)
        {
            try { await Reports.Submit(q, t, client); }
            catch (InvalidDataException) { return; }
            throw new Exception("Report consent, transport or data check missing");
        }
        await Denied(target);
        q["confirm"] = true;
        q["auto"] = true; await Denied(target); q.Remove("auto");
        report["name"] = "private"; await Denied(target); report.Remove("name");
        report["tablet"] = "true"; await Denied(target); report["tablet"] = true;
        await Denied(target with { Endpoint = "http://reports.invalid/v1/report/" });
        await Denied(target with { Endpoint = "https://other.invalid/v1/report/" });
        Require(mock.messages.Count == 0, "Sent without consent");
        await Reports.Submit(q, target, client);
        await Reports.Submit(q, target, client);
        await Denied(target);
        Require(mock.messages[0].Length == 512 && !mock.messages[0].SequenceEqual(mock.messages[1]), "Encrypted envelope");
        var json = JsonNode.Parse(key.Decrypt(mock.messages[0], RSAEncryptionPadding.OaepSHA256))!.AsObject();
        Require(json.Count == 8 && json.String("version") == VersionName && json["reader"]!.GetValue<bool>(), "Report contents");
        Console.WriteLine("Report consent, field limits, HTTPS destination, encryption and simulated delivery passed");
    }
}
