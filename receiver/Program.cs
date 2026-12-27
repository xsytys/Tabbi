using System.Net;
using System.Security.AccessControl;
using System.Security.Principal;

// Separate Windows receiver. No read API, decryption key or request logging.
static DirectoryInfo Vault(string path)
{
    var dir = new DirectoryInfo(Path.GetFullPath(path));
    var drive = new DriveInfo(dir.Root.FullName);
    if (drive.DriveType != DriveType.Fixed || drive.DriveFormat != "NTFS" || dir.Parent == null)
        throw new IOException("Private local directory required");
    for (var p = dir; p != null; p = p.Parent)
        if (p.Exists && p.Attributes.HasFlag(FileAttributes.ReparsePoint)) throw new IOException("Linked directory");
    using var user = WindowsIdentity.GetCurrent();
    var sid = user.User!;
    if (!dir.Exists)
    {
        var acl = new DirectorySecurity();
        // A service or CI token can default to a group owner.
        acl.SetOwner(sid);
        acl.SetAccessRuleProtection(true, false);
        acl.AddAccessRule(new FileSystemAccessRule(sid, FileSystemRights.FullControl,
            InheritanceFlags.ContainerInherit | InheritanceFlags.ObjectInherit, PropagationFlags.None, AccessControlType.Allow));
        dir.Create(acl);
    }
    var permissions = dir.GetAccessControl();
    if (!sid.Equals(permissions.GetOwner(typeof(SecurityIdentifier))))
        throw new IOException("Report directory owner must be the receiver identity");
    var rules = permissions.GetAccessRules(true, true, typeof(SecurityIdentifier));
    if (!permissions.AreAccessRulesProtected || rules.Count == 0 ||
        rules.Cast<FileSystemAccessRule>().Any(rule => !sid.Equals(rule.IdentityReference)))
        throw new IOException("Use a new private report directory");
    return dir;
}

static async Task<int> Receive(DirectoryInfo dir, Stream input, long length, bool tls, string method)
{
    if (!tls || method != "POST") return 403;
    if (length != 512) return 400;
    var bytes = new byte[512];
    using var limit = new CancellationTokenSource(TimeSpan.FromSeconds(5));
    await input.ReadExactlyAsync(bytes, limit.Token);
    if (dir.EnumerateFiles("*.bin").Take(4096).Count() >= 4096) return 503;
    var path = Path.Combine(dir.FullName, Guid.NewGuid().ToString("N") + ".bin");
    await using var file = new FileStream(path, FileMode.CreateNew, FileAccess.Write, FileShare.None);
    await file.WriteAsync(bytes, limit.Token);
    return 204;
}

if (args is ["--self-test"])
{
    var dir = Vault(Path.Combine(Path.GetTempPath(), "Tabbi-test-" + Guid.NewGuid().ToString("N")));
    using var stream = new MemoryStream(new byte[512]);
    if (await Receive(dir, stream, 512, false, "POST") != 403 || await Receive(dir, stream, 512, true, "GET") != 403 ||
        await Receive(dir, stream, 513, true, "POST") != 400 || await Receive(dir, stream, 512, true, "POST") != 204)
        throw new Exception("Receiver test failed");
    var file = Vault(dir.FullName).EnumerateFiles().Single();
    if (file.Length != 512) throw new Exception("Storage length");
    file.Delete();
    var inherited = dir.CreateSubdirectory("inherited");
    try
    {
        Vault(inherited.FullName);
        throw new Exception("Inherited directory accepted");
    }
    catch (IOException) { }
    inherited.Delete();
    dir.Delete();
    Console.WriteLine("Private receiver write and access controls passed without network");
    return;
}

if (args.Length != 2 || !Uri.TryCreate(args[0], UriKind.Absolute, out var uri) || uri.Scheme != "https" ||
    !uri.IsDefaultPort || uri.HostNameType != UriHostNameType.Dns || uri.PathAndQuery != "/v1/report/" ||
    uri.UserInfo != "" || uri.Fragment != "")
    throw new ArgumentException("Expected HTTPS endpoint ending in /v1/report/ and a private directory");
var vault = Vault(args[1]);
using var server = new HttpListener();
server.Prefixes.Add(uri.AbsoluteUri);
server.Start();
while (true)
{
    var context = await server.GetContextAsync();
    var req = context.Request;
    try
    {
        var response = context.Response;
        response.StatusCode = req.RawUrl == "/v1/report/" && req.ContentType == "application/octet-stream"
            ? await Receive(vault, req.InputStream, req.ContentLength64, req.IsSecureConnection, req.HttpMethod) : 400;
        response.ContentLength64 = 0;
        response.Close();
    }
    catch (Exception e) when (e is IOException or HttpListenerException or OperationCanceledException or UnauthorizedAccessException)
    {
        context.Response.Abort();
    }
}
