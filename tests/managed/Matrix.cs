using System.Reflection;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;
using System.Text.Json;
using System.Text.Json.Nodes;
using Tabbi;
using static Tabbi.Util;

internal static class Matrix
{
    sealed class Resolver(Dictionary<string, byte[]> files) : MetadataAssemblyResolver
    {
        readonly PathAssemblyResolver framework = new(Directory.GetFiles(AppContext.BaseDirectory, "*.dll"));
        public override Assembly? Resolve(MetadataLoadContext context, AssemblyName name) =>
            files.TryGetValue(name.Name!, out var dll) ? context.LoadFromByteArray(dll) : framework.Resolve(context, name);
    }
    internal static async Task Check(string[] args)
    {
        Root = Path.GetFullPath("build/parity");
        Data = Path.Combine(Root, "lab");
        var rows = new List<object>();
        var catalog = JsonSerializer.Deserialize<Package[]>(Read(Path.GetFullPath("ui/official.json")))!;
        var cache = Path.GetFullPath("build/next/audit");
        Directory.CreateDirectory(cache);
        foreach (var m in catalog)
        {
            var upstream = new OpenTabletDriver.Desktop.Reflection.Metadata.PluginMetadata
            {
                Name = m.Name,
                SupportedDriverVersion = Version.Parse(m.SupportedDriverVersion),
                MaxSupportedDriverVersion = string.IsNullOrEmpty(m.MaxSupportedDriverVersion) ? null : Version.Parse(m.MaxSupportedDriverVersion)
            };
            Require(m.Eligible == upstream.IsSupportedBy(Api), "Reference range " + m.Name);
            var id = m.SHA256.ToUpperInvariant();
            var deps = new SortedSet<string>();
            var calls = new SortedSet<string>();
            var types = new SortedSet<string>();
            var errors = new List<string>();
            var installed = false;
            var loaded = 0;
            var native = new Dictionary<string, byte[]>();
            var results = new List<object>();
            var exports = new List<object>();
            var unresolved = new List<string>();
            if (m.Eligible) try
                {
                    var artifact = Path.Combine(cache, id + ".bin");
                    if (!File.Exists(artifact)) Save(artifact, await Download(m.DownloadUrl, 64 << 20, id));
                    var bytes = Read(artifact, 64 << 20);
                    Require(Hash(bytes) == id, "Digest");
                    Packages.Store(bytes, false, m.Name, m.PluginVersion, true);
                    var files = Packages.Open(id, false, native);
                    installed = true;
                    foreach (var file in files.Values)
                    {
                        using var pe = new PEReader(new MemoryStream(file)); var meta = pe.GetMetadataReader();
                        foreach (var h in meta.AssemblyReferences)
                        {
                            var r = meta.GetAssemblyReference(h);
                            var n = meta.GetString(r.Name);
                            if (!files.ContainsKey(n)) deps.Add(n);
                        }
                        foreach (var h in meta.TypeReferences)
                        {
                            var r = meta.GetTypeReference(h);
                            calls.Add(meta.GetString(r.Namespace) + "." + meta.GetString(r.Name));
                        }
                        foreach (var h in meta.MethodDefinitions)
                        {
                            var method = meta.GetMethodDefinition(h);
                            if ((method.Attributes & MethodAttributes.PinvokeImpl) != 0) calls.Add("DllImport." + meta.GetString(method.Name));
                        }
                        foreach (var h in meta.TypeDefinitions)
                        {
                            var t = meta.GetTypeDefinition(h);
                            if ((t.Attributes & (TypeAttributes.Public | TypeAttributes.Abstract)) == TypeAttributes.Public)
                                types.Add(meta.GetString(t.Namespace) + "." + meta.GetString(t.Name));
                        }
                    }
                    using var ctx = new MetadataLoadContext(new Resolver(files));
                    var assemblies = files.Values.Select(ctx.LoadFromByteArray).ToArray();
                    foreach (var asm in assemblies)
                    {
                        foreach (var dep in asm.GetReferencedAssemblies())
                            try { ctx.LoadFromAssemblyName(dep); } catch { unresolved.Add(dep.Name!); }
                        foreach (var t in asm.GetExportedTypes().Where(t => !t.IsAbstract && !t.ContainsGenericParameters))
                        {
                            var api = t.GetInterfaces().Where(i => i.Namespace?.StartsWith("OpenTabletDriver.Plugin") == true).Select(i => i.Name).ToArray();
                            if (!api.Any(i => i.StartsWith("IPositionedPipelineElement") || i is "ITool" or "IBinding" or "IOutputMode" || i.StartsWith("IReportParser") || i == "IDeviceHub")) continue;
                            if (t.CustomAttributes.Any(a => a.AttributeType.Name == "PluginIgnoreAttribute")) continue;
                            var platform = t.CustomAttributes.FirstOrDefault(a => a.AttributeType.Name == "SupportedPlatformAttribute");
                            if (platform != null && (Convert.ToInt32(platform.ConstructorArguments[0].Value) & 1) == 0) continue;
                            var props = t.GetProperties().Where(p => p.CustomAttributes.Any(a => a.AttributeType.Name is "PropertyAttribute" or "BooleanPropertyAttribute" or "SliderPropertyAttribute")).Select(p => p.Name).ToArray();
                            var di = t.GetProperties().Where(p => p.CustomAttributes.Any(a => a.AttributeType.Name == "ResolvedAttribute")).Select(p => p.PropertyType.Name).ToArray();
                            exports.Add(new { type = t.FullName, api, props, di });
                        }
                    }
                    var runtime = new Library(files);
                    foreach (var name in files.Keys)
                    {
                        var library = runtime.LoadFromAssemblyName(new AssemblyName { Name = name });
                        foreach (var dependency in library.GetReferencedAssemblies()) runtime.LoadFromAssemblyName(dependency);
                        _ = library.GetExportedTypes();
                        loaded++;
                    }
                    var discovered=runtime.Types().ToDictionary(t=>t.FullName!);
                    Require(discovered.Count==exports.Count,"Export count mismatch "+discovered.Count+" vs "+exports.Count);
                    foreach(var meta in JsonSerializer.SerializeToNode(exports)!.AsArray())
                    {
                        var t=discovered[meta.String("type")];
                        var available=t.GetProperties().Where(p=>p.CanWrite&&p.IsDefined(typeof(OpenTabletDriver.Plugin.Attributes.PropertyAttribute))).Select(p=>p.Name).ToHashSet();
                        Require(available.SetEquals(meta!["props"]!.Deserialize<string[]>()!),"Missing property "+t.FullName);
                    }
                    runtime.Unload();
                    if (args.Contains("--compare") && Comparisons.Allowed(id))
                    {
                        await Packages.Handle(new JsonObject { ["op"] = "trust", ["confirm"] = true, ["id"] = id });
                        try { Comparisons.Run(id, files, results); }
                        finally { await Packages.Handle(new JsonObject { ["op"] = "revoke", ["confirm"] = true, ["id"] = id }); }
                    }
                }
                catch (Exception ex) { errors.Add(ex.GetBaseException().Message); }
            rows.Add(new { m.Name, m.PluginVersion, id, m.Eligible, installed, deps, calls, types, errors, exports, unresolved, loaded, native = native.Keys, results });
        }
        Write(Path.Combine(Root, "matrix.json"), rows);
        Console.WriteLine(rows.Count + " versions");
        if(args.Contains("--compare"))
        {
            var tested=JsonSerializer.SerializeToNode(rows)!.AsArray().SelectMany(r=>r!["results"]!.AsArray()).ToArray();
            foreach(var name in new[]{"OpenTabletDriver.Plugin.NoiseReduction","Kuuube_s_Chatter_Exterminator.Kuuube_s_CHATTER_EXTERMINATOR_RAW","Kuuube_s_Chatter_Exterminator.Kuuube_s_CHATTER_EXTERMINATOR_SMOOTH"})
            {
                var t=tested.Single(r=>r.String("name")==name)!;
                Require(t["matches"]!.GetValue<int>()==256 && t["changed"]!.GetValue<int>()>0 && t["error"]==null,name);
            }
            Require(tested.Length>=158,"Functional test coverage regressed");
        }
        var saved = JsonSerializer.SerializeToNode(rows)!.AsArray();
        Require(saved.All(e => e!["errors"]!.AsArray().Count == 0 && e["unresolved"]!.AsArray().Count == 0), "Catalog load failures");
    }
}
