using System.Numerics;
using System.Reflection;
using System.Text.Json;
using System.Text.Json.Nodes;
using OpenTabletDriver.Desktop.Reflection;
using OpenTabletDriver.Plugin;
using OpenTabletDriver.Plugin.Output;
using OpenTabletDriver.Plugin.Platform.Keyboard;
using OpenTabletDriver.Plugin.Tablet;
using Tabbi;
using static Tabbi.Util;
using Pipe = OpenTabletDriver.Plugin.Output.IPositionedPipelineElement<OpenTabletDriver.Plugin.Tablet.IDeviceReport>;

internal static class Comparisons
{
    // Reviewed for an in-memory trace only. Never auto-execute future catalog releases.
    static readonly JsonObject Allow = JsonFile(Path.GetFullPath("tests/managed/filters.json"));
    internal static bool Allowed(string id) => Allow.ContainsKey(id);
    sealed class KeySink : IServiceProvider, IVirtualKeyboard
    {
        public readonly List<string> Calls = [];
        public IEnumerable<string> SupportedKeys => ["A", "B", "C", "D"];
        public void Press(string key) => Calls.Add("down " + key);
        public void Release(string key) => Calls.Add("up " + key);
        public void Press(IEnumerable<string> keys) { foreach (var key in keys) Press(key); }
        public void Release(IEnumerable<string> keys) { foreach (var key in keys) Release(key); }
        public object? GetService(Type t) => t == typeof(IVirtualKeyboard) ? this : null;
    }
    internal static void Run(string id, Dictionary<string, byte[]> files, List<object> results)
    {
        var path = Path.Combine(Root, "reference", id);
        Directory.CreateDirectory(path);
        foreach (var (name, bytes) in files)
        {
            Require(Path.GetFileName(name) == name && !name.Contains(':'), "Assembly path");
            Save(Path.Combine(path, name + ".dll"), bytes);
        }
        var original = new DesktopPluginContext(new DirectoryInfo(path));
        var exports = JsonSerializer.SerializeToNode(Host.Inspect(id))!.AsArray();
        foreach (var item in exports)
        {
            var name = item.String("type");
            var count = 0; var emitted = 0; var matches = 0; var changed = 0; var timed = false;
            string? error = null;
            try
            {
                var t = original.Assemblies.Select(a => a.GetType(name)).First(x => x != null)!;
                if (!typeof(Pipe).IsAssignableFrom(t) && !typeof(IStateBinding).IsAssignableFrom(t)) continue;
                Console.WriteLine(name);
                var model = new TabletConfiguration
                {
                    Name = "Wacom CTL-472",
                    DigitizerIdentifiers = [],
                    Specifications = new()
                    {
                        Pen = new() { MaxPressure = 2047, ButtonCount = 2 },
                        Digitizer = new() { Width = 152, Height = 95, MaxX = 15200, MaxY = 9500 }
                    }
                };
                var tablet = new TabletReference(model, []);
                using var services = new DesktopServices(model);
                using var area = new NativeArea
                {
                    Tablet = tablet,
                    Input = new Area(152, 95, new(76, 47.5f), 0),
                    Output = new Area(1920, 1080, new(960, 540), 0),
                    AreaClipping = true
                };
                services.SetMode(area);
                services.Register(t);
                var store = new PluginSettingStore(t);
                Require(store.Settings.Count == item!["properties"]!.AsArray().Count, "Property count");
                if (typeof(IStateBinding).IsAssignableFrom(t) && !typeof(Pipe).IsAssignableFrom(t))
                {
                    if (!store.Settings.Any(s => s.Property == "Keys"))
                    {
                        // Exercise the state transitions in both libraries. Do not equate
                        // a lack of exceptions with a physical binding/result.
                        if (name.StartsWith("Saturn.")) continue;
                        var originalBinding = store.Construct<IStateBinding>(tablet)!;
                        var bound=JsonSerializer.SerializeToNode(new { tablet=model, extensions=new[]{new{id,type=name}} })!.AsObject();
                        using var other=new Host(bound,overrides:new KeySink());
                        for(int i=0;i<4;i++)
                        {
                            var down=new Sample { Pressure=12 };var up=new Sample();
                            originalBinding.Press(tablet,down);originalBinding.Release(tablet,up);
                            other.Process(1,down);other.Process(1,up);
                            count++;
                        }
                        results.Add(new {name,count,emitted,matches,changed,timed,error}); continue;
                    }
                    var expectedKeys = new KeySink(); var captured = new KeySink();
                    var manager = new ServiceManager(); manager.AddService<IVirtualKeyboard>(() => expectedKeys);
                    string keys = name.Contains("DualAction") ? "A:B" : "A+B";
                    store["Keys"].SetValue(keys);
                    var binding = (IStateBinding)Activator.CreateInstance(t)!;
                    PluginManager.Inject(manager, binding);
                    store.ApplySettings(binding);
                    var settings = JsonSerializer.SerializeToNode(new { tablet = model, extensions = new[] { new { id, type = name, settings = new { Keys = keys } } } })!.AsObject();
                    using var subject = new Host(settings, overrides: captured);
                    for (int i = 0; i < 8; i++)
                    {
                        var down = new Sample { Pressure = 12 };
                        var up = new Sample();
                        binding.Press(tablet, down); binding.Release(tablet, up);
                        subject.Process(1, down); subject.Process(1, up);
                        count++;
                        if (captured.Calls.SequenceEqual(expectedKeys.Calls)) matches++;
                    }
                    emitted = captured.Calls.Count;
                    results.Add(new { name, count, emitted, matches, changed, timed, error });
                    continue;
                }
                var configured = new Dictionary<string, object>();
                if (name=="RelativeModeArea.RelativeModeArea")
                {
                    configured["Width"]=152;configured["Height"]=95;configured["X"]=76;configured["Y"]=47.5f;
                }
                if (name == "tilt_calibrate.TiltCalibration")
                {
                    var pathToResult = Path.Combine(path, "result.json");
                    Write(pathToResult, new { Coefficients = new { XSquared = 0, YSquared = 0, XLinear = 1, YLinear = 1, Cross = 0 }, RootMeanSquaredError = 0, UniqueTilts = 10, Samples = 200, TrainedAt = DateTimeOffset.UnixEpoch });
                    configured["ResultFilePath"] = pathToResult;
                    configured["StrokeRelative"] = false;
                }
                if (name == "BetterCalibrator.BetterCalibrator")
                    configured["ConfigString"] = JsonSerializer.Serialize(new { rows = 1, cols = 1, offsets = new[] { new[] { 1f, 2f } } });
                foreach (var prop in t.GetProperties())
                {
                    if (prop.GetCustomAttribute<OpenTabletDriver.Plugin.Attributes.DefaultPropertyValueAttribute>() is { } v &&
                        !prop.PropertyType.IsInstanceOfType(v.Value)) configured[prop.Name] = v.Value;
                }
                foreach (var kv in configured) store[kv.Key].SetValue(kv.Value);
                var reference = store.Construct<Pipe>(tablet)!;
                area.Elements.Add(reference);
                using var sink = new ReferenceOutput { Tablet = tablet, Elements = [reference] };
                timed = reference is AsyncPositionedPipelineElement<IDeviceReport>;
                var spec = JsonSerializer.SerializeToNode(new
                {
                    tablet = model,
                    extensions = new[] { new { id, type = name, settings = configured } },
                    input = new { x = 0, y = 0, w = 152, h = 95 },
                    display = new { x = 0, y = 0, w = 1920, h = 1080 },
                    clip = true,
                    limit = false,
                    rotation = 0
                })!.AsObject();
                using var host = new Host(spec, overrides: new KeySink());
                int op = reference.Position == PipelinePosition.PostTransform ? 2 : 1;
                Require((host.Flags & op) != 0, "Pipeline position");
                for (int i = 0; i < (timed ? 32 : 256); i++)
                {
                    var point = new Vector2(700 + MathF.Sin(i * 0.1f) * 50 + i % 5, 500 + i % 14);
                    Sample Make() => new() { Position = point, Pressure = (uint)(i % 100), PenButtons = [false, false], Tilt = new(3, 5), Raw = [2, 192, 0, 0, 0, 0, 0, 0, 0, 0] };
                    var before = Volatile.Read(ref sink.Reports);
                    if (reference is IStateBinding linked)
                    {
                        if (i == 1) linked.Press(tablet, Make());
                        if (i == 100 || i == 200) linked.Release(tablet, Make());
                        if (i == 101 || i == 201) linked.Press(tablet, Make());
                    }
                    sink.Read(Make());
                    var r = host.Process(op, Make());
                    if (timed && Volatile.Read(ref sink.Reports) == before) SpinWait.SpinUntil(() => Volatile.Read(ref sink.Reports) != before, 16);
                    var sent = Volatile.Read(ref sink.Reports) != before;
                    count++;
                    if (r == null) { if (!sent) matches++; continue; }
                    Require(float.IsFinite(r.Position.X) && float.IsFinite(r.Position.Y), float.IsFinite(sink.Last.X) && float.IsFinite(sink.Last.Y) ? "Nonfinite host position" : "Nonfinite in both pipelines");
                    emitted++;
                    if (sent && sink.Last == r.Position && sink.Pressure == r.Pressure) matches++;
                    if (r.Position != point || r.Pressure != i % 100) changed++;
                }
                area.Elements.Clear();
            }
            catch (Exception e) { error = e.GetBaseException().Message; Console.WriteLine(e.GetBaseException().ToString().Split('\n')[0]); }
            results.Add(new { name, count, emitted, matches, changed, timed, error });
        }
    }
}
