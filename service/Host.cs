using System.Numerics;
using OpenTabletDriver.Desktop.Reflection;
using System.Buffers.Binary;
using System.Reflection;
using System.Runtime.Loader;
using OpenTabletDriver.Plugin;
using OpenTabletDriver.Plugin.Tablet;
using OpenTabletDriver.Plugin.Attributes;
using OpenTabletDriver.Plugin.DependencyInjection;
using OpenTabletDriver.Plugin.Output;
using TimerApi = OpenTabletDriver.Plugin.Timers.ITimer;
using Newtonsoft.Json.Linq;
using Pipe = OpenTabletDriver.Plugin.Output.IPositionedPipelineElement<OpenTabletDriver.Plugin.Tablet.IDeviceReport>;

namespace Tabbi;

// Each package gets a private dependency namespace, sharing the real Plugin API.
sealed class Library(Dictionary<string, byte[]> files, Dictionary<string, byte[]>? native = null) : AssemblyLoadContext(isCollectible: true)
{
    protected override IntPtr LoadUnmanagedDll(string name)
    {
        var file = name.EndsWith(".dll", StringComparison.OrdinalIgnoreCase) ? name : name + ".dll";
        if (native == null || !native.TryGetValue(file, out var bytes)) return IntPtr.Zero;
        // Only a primary win-x64 PE from the approved, rehashed archive can reach here.
        var cache = Path.Combine(PathIn("otd"), "native-cache", Hash(bytes));
        var target = Path.Combine(cache, file);
        Save(target, bytes);
        using var locked = new FileStream(target, FileMode.Open, FileAccess.Read, FileShare.Read);
        Require(Convert.ToHexString(SHA256.HashData(locked)) == Hash(bytes), "Native module digest");
        return LoadUnmanagedDllFromPath(target);
    }
    protected override Assembly? Load(AssemblyName name)
    {
        if (name.Name == "OpenTabletDriver.Plugin") return typeof(ITool).Assembly;
        if (name.Name == "Newtonsoft.Json") return typeof(JToken).Assembly;
        return files.TryGetValue(name.Name!, out var b) ? LoadFromStream(new MemoryStream(b)) : null;
    }
    public IEnumerable<Type> Types()
    {
        foreach (var name in files.Keys)
        {
            var assembly = LoadFromAssemblyName(new AssemblyName { Name = name });
            foreach (var t in assembly.GetExportedTypes())
                if (!t.IsAbstract && !t.ContainsGenericParameters && !t.IsDefined(typeof(PluginIgnoreAttribute), false)
                    && !t.CustomAttributes.Any(a => a.AttributeType == typeof(SupportedPlatformAttribute)
                        && (Convert.ToInt32(a.ConstructorArguments[0].Value) & (int)PluginPlatform.Windows) == 0)
                    && (typeof(Pipe).IsAssignableFrom(t) || typeof(IOutputMode).IsAssignableFrom(t)
                    || typeof(ITool).IsAssignableFrom(t) || typeof(IStateBinding).IsAssignableFrom(t) || typeof(IReportParser<IDeviceReport>).IsAssignableFrom(t))) yield return t;
        }
    }
}
// A system thread-pool timer rounded a 2 ms filter period to ~15 ms on Win10.
// Schedule one-shot deadlines on a dedicated waitable timer only for async plugins.
sealed class Clock : TimerApi
{
    [System.Runtime.InteropServices.DllImport("kernel32.dll", SetLastError = true)]
    static extern Microsoft.Win32.SafeHandles.SafeWaitHandle CreateWaitableTimerExW(IntPtr a, IntPtr name, uint flags, uint access);
    [System.Runtime.InteropServices.DllImport("kernel32.dll", SetLastError = true)]
    static extern bool SetWaitableTimer(Microsoft.Win32.SafeHandles.SafeWaitHandle h, ref long time, int ms, IntPtr callback, IntPtr arg, bool resume);
    readonly ManualResetEvent stop = new(false);
    readonly EventWaitHandle tick = new(false, EventResetMode.AutoReset);
    Thread? worker;
    bool disposed;
    public Clock()
    {
        var h = CreateWaitableTimerExW(0, 0, 2, 0x100002);
        if (h.IsInvalid) { h.Dispose(); h = CreateWaitableTimerExW(0, 0, 0, 0x100002); }
        Require(!h.IsInvalid, "OTD timer"); tick.SafeWaitHandle.Dispose(); tick.SafeWaitHandle = h;
    }
    public bool Enabled => worker != null;
    public float Interval { get; set; } = 1;
    public event Action? Elapsed;
    public void Start()
    {
        if (Enabled || disposed) return;
        stop.Reset();
        worker = new Thread(() =>
        {
            WaitHandle[] handles = [stop, tick];
            var sw = System.Diagnostics.Stopwatch.StartNew();
            long next = 0;
            while (!stop.WaitOne(0))
            {
                long period = (long)(Math.Clamp(Interval, 1, 1000) * 10000);
                long now = sw.Elapsed.Ticks;
                next = next + period <= now ? now + period : next + period;
                long due = now - next;
                if (!SetWaitableTimer(tick.SafeWaitHandle, ref due, 0, 0, 0, false)) throw new System.ComponentModel.Win32Exception();
                if (WaitHandle.WaitAny(handles) == 0) break;
                Elapsed?.Invoke();
            }
        })
        { IsBackground = true, Name = "OTD timer" };
        worker.Start();
    }
    public void Stop() { stop.Set(); worker?.Join(); worker = null; }
    public void Dispose() { if (disposed) return; disposed = true; Stop(); stop.Dispose(); tick.Dispose(); }
}
sealed class Sample : ITabletReport, ITiltReport, IEraserReport
{
    public Vector2 Position { get; set; }
    public uint Pressure { get; set; }
    public bool[] PenButtons { get; set; } = [];
    public byte[] Raw { get; set; } = [];
    public Vector2 Tilt { get; set; }
    public bool Eraser { get; set; }
}
sealed class Stage : IDisposable
{
    readonly Pipe pipe;
    readonly AutoResetEvent? ready;
    IDeviceReport? emitted;
    public Stage(Pipe p)
    {
        pipe = p; if (p is AsyncPositionedPipelineElement<IDeviceReport>) ready = new(false);
        pipe.Emit += Emit;
    }
    bool disposed;
    void Emit(IDeviceReport? r)
    {
        if (ready == null) { emitted = r; return; }
        lock (ready)
        {
            if (disposed) return;
            emitted = r;
            ready.Set();
        }
    }
    public IDeviceReport? Apply(IDeviceReport report)
    {
        if (ready != null) lock (ready) { ready.Reset(); emitted = null; }
        else emitted = null;
        pipe.Consume(report);
        if (ready != null && !ready.WaitOne(16)) return null;
        return emitted;
    }
    public void Dispose()
    {
        pipe.Emit -= Emit;
        if (ready != null) lock (ready) { disposed = true; ready.Dispose(); }
    }
}
internal sealed class Host : IDisposable
{
    readonly List<IDisposable> lifetime = [];
    readonly Dictionary<string, Library> packages = [];
    readonly List<Stage> pre = [], post = [];
    readonly List<(IStateBinding binding, int button)> bindings = [];
    readonly HashSet<IStateBinding> down = [];
    readonly TabletReference tablet;
    readonly IOutputMode? output;
    readonly IReportParser<IDeviceReport>? parser;
    readonly DesktopServices desktop;
    readonly Func<TimerApi> timerFactory;
    readonly IServiceProvider? overrides;
    static string Kind(Type t) => typeof(Pipe).IsAssignableFrom(t) ? "filter" : typeof(IOutputMode).IsAssignableFrom(t) ? "output" : typeof(ITool).IsAssignableFrom(t) ? "tool" : typeof(IStateBinding).IsAssignableFrom(t) ? "binding" : "parser";
    public static object Inspect(string id)
    {
        var lib = Packages.Load(id);
        try
        {
            return lib.Types().Select(t => new
            {
                type = t.FullName,
                name = t.GetCustomAttribute<PluginNameAttribute>()?.Name ?? t.Name,
                kind = Kind(t),
                binding = typeof(IStateBinding).IsAssignableFrom(t),
                properties = t.GetProperties().Where(p => p.CanWrite && p.IsDefined(typeof(PropertyAttribute)))
              .Select(p => new
              {
                  name = p.Name,
                  label = p.GetCustomAttribute<PropertyAttribute>()!.DisplayName,
                  value = p.GetCustomAttribute<DefaultPropertyValueAttribute>()?.Value,
                  type = p.PropertyType.Name,
                  unit = p.GetCustomAttribute<UnitAttribute>()?.Unit,
                  hint = p.GetCustomAttribute<ToolTipAttribute>()?.ToolTip,
                  min = p.GetCustomAttribute<SliderPropertyAttribute>()?.Min,
                  max = p.GetCustomAttribute<SliderPropertyAttribute>()?.Max,
                  choices = p.PropertyType.IsEnum ? Enum.GetNames(p.PropertyType) :
                    p.GetCustomAttribute<PropertyValidatedAttribute>()?.GetValue<IEnumerable<string>>(p)?.Take(4096).ToArray()
              }).ToArray()
            }).ToArray();
        }
        finally { lib.Unload(); }
    }
    object Dependency(Type type)
    {
        if (overrides?.GetService(type) is { } service) return service;
        if (type == typeof(TabletReference)) return tablet;
        if (type == typeof(TimerApi)) { var clock = timerFactory(); lifetime.Add(clock); return clock; }
        return desktop.GetService(type) ?? throw new NotSupportedException("OTD service missing: " + type.FullName);
    }
    object Create(Type t, JsonNode? settings)
    {
        desktop.Register(t);
        var ctor = t.GetConstructors().OrderBy(x => x.GetParameters().Length).First();
        var obj = ctor.Invoke(ctor.GetParameters().Select(x => Dependency(x.ParameterType)).ToArray());
        if (obj is IDisposable disposable) lifetime.Add(disposable);
        var values = new Dictionary<string, JToken>(StringComparer.OrdinalIgnoreCase);
        if (settings is JsonArray pairs) foreach (var p in pairs)
        {
            if (p?["Value"] != null) values[p.String("Property")] = JToken.Parse(p["Value"]!.ToJsonString());
        }
        else if (settings is JsonObject map) foreach (var p in map)
            if (p.Value != null) values[p.Key] = JToken.Parse(p.Value.ToJsonString());
        var store = new PluginSettingStore(t);
        foreach (var field in t.GetFields(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic))
            if (field.IsDefined(typeof(ResolvedAttribute))) field.SetValue(obj, Dependency(field.FieldType));
        foreach (var p in t.GetProperties(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic))
        {
            if (!p.CanWrite) continue;
            if (p.IsDefined(typeof(ResolvedAttribute)) || p.IsDefined(typeof(TabletReferenceAttribute))) p.SetValue(obj, Dependency(p.PropertyType));
            if (!p.IsDefined(typeof(PropertyAttribute))) continue;
            if (values.Remove(p.Name, out var v)) store[p.Name].Value = v;
            else if (p.GetCustomAttribute<DefaultPropertyValueAttribute>() is { } def && !p.PropertyType.IsInstanceOfType(def.Value))
                store[p.Name].SetValue(def.Value);
        }
        store.ApplySettings(obj);
        Require(values.Count == 0, "Unknown property " + string.Join(",", values.Keys));
        foreach (var m in t.GetMethods(BindingFlags.Instance | BindingFlags.Public | BindingFlags.NonPublic))
            if (m.IsDefined(typeof(OnDependencyLoadAttribute))) m.Invoke(obj, m.GetParameters().Select(x => Dependency(x.ParameterType)).ToArray());
        return obj;
    }
    static Area AreaFor(JsonNode r, float rotation = 0)
    {
        float x = r["x"]!.GetValue<float>(), y = r["y"]!.GetValue<float>(), w = r["w"]!.GetValue<float>(), h = r["h"]!.GetValue<float>();
        return new Area(w, h, new(x + w / 2, y + h / 2), rotation) { Width = w, Height = h };
    }
    internal Host(JsonObject q, Func<TimerApi>? clock = null, IServiceProvider? overrides = null)
    {
        var props = Newtonsoft.Json.JsonConvert.DeserializeObject<TabletConfiguration>(q["tablet"]!.ToJsonString())!;
        tablet = new TabletReference(props, props.DigitizerIdentifiers);
        this.overrides = overrides;
        timerFactory = clock ?? (() => new Clock());
        desktop = new DesktopServices(props);
        lifetime.Add(desktop);
        IOutputMode? area = null;
        if (q.String("mode") == "relative" && q["sensitivity"] is JsonArray scale)
        {
            area = new NativeRelative
            {
                Tablet = tablet,
                Sensitivity = new(scale[0]!.GetValue<float>(), scale[1]!.GetValue<float>()),
                Rotation = q["rotation"]!.GetValue<float>(),
                ResetTime = TimeSpan.FromMilliseconds(q["reset_ms"]!.GetValue<double>())
            };
            desktop.SetMode(area); lifetime.Add(area);
        }
        else if (q["input"] != null)
        {
            area = new NativeArea
            {
                Tablet = tablet,
                Input = AreaFor(q["input"]!, q["rotation"]!.GetValue<float>()),
                Output = AreaFor(q["display"]!),
                AreaClipping = q["clip"]!.GetValue<bool>(),
                AreaLimiting = q["limit"]!.GetValue<bool>()
            };
            desktop.SetMode(area); lifetime.Add(area);
        }
        var stages = new List<Pipe>();
        var entries = q["extensions"]!.AsArray().Where(e => e?["enabled"]?.GetValue<bool>() != false).Select(spec =>
        {
            var id = spec.String("id");
            if (!packages.TryGetValue(id, out var lib)) packages[id] = lib = Packages.Load(id);
            return (spec: spec!, t: lib.Types().Single(x => x.FullName == spec.String("type")));
        }).OrderBy(entry => Kind(entry.t) switch { "output" => 0, "tool" => 2, _ => 1 });
        foreach (var (spec, t) in entries)
        {
            if (q["bypass"]?.GetValue<bool>() == true && typeof(Pipe).IsAssignableFrom(t)) continue;
            var obj = Create(t, spec!["settings"]);
            switch (obj)
            {
                case Pipe f:
                    if (f is IStateBinding dual) bindings.Add((dual, spec["button"]?.GetValue<int>() ?? 0));
                    stages.Add(f); break;
                case IOutputMode mode:
                    Require(output == null, "Only one output mode"); output = mode; mode.Tablet = tablet;
                    if (mode is AbsoluteOutputMode a)
                    {
                        a.Input = AreaFor(q["input"]!, q["rotation"]!.GetValue<float>()); a.Output = AreaFor(q["display"]!);
                        a.AreaClipping = q["clip"]!.GetValue<bool>(); a.AreaLimiting = q["limit"]!.GetValue<bool>();
                    }
                    if (mode is RelativeOutputMode r && q["sensitivity"] is JsonArray xy)
                    {
                        r.Sensitivity = new(xy[0]!.GetValue<float>(), xy[1]!.GetValue<float>());
                        r.Rotation = q["rotation"]!.GetValue<float>(); r.ResetTime = TimeSpan.FromMilliseconds(q["reset_ms"]!.GetValue<double>());
                    }
                    mode.DisableTilt = q["disable_tilt"]?.GetValue<bool>() ?? false;
                    mode.DisablePressure = q["disable_pressure"]?.GetValue<bool>() ?? false;
                    desktop.SetMode(mode);
                    break;
                case IReportParser<IDeviceReport> custom:
                    Require(parser == null, "Only one report parser"); parser = custom; break;
                case IStateBinding b: bindings.Add((b, spec["button"]?.GetValue<int>() ?? 0)); break;
                case ITool tool: Require(tool.Initialize(), "Tool refused initialization"); break;
            }
        }
        // The original output pipeline owns its native event links and can emit
        // asynchronously. The Rust output path accepts one reply per physical report.
        if (output != null)
        {
            output.Elements = stages;
            foreach (var stage in stages.OfType<IDisposable>()) lifetime.Remove(stage);
        }
        else foreach (var f in stages.OrderBy(f => f.Position == PipelinePosition.Internal ? 0 : 1))
        {
            // Some OTD filters discover their active area by finding themselves in
            // IDriver.InputDevices. Rust still owns the transform and output here.
            if (area != null)
            {
                area.Elements.Add(f);
                if (f is IDisposable owned) lifetime.Remove(owned);
            }
            var stage = new Stage(f); lifetime.Add(stage);
            (f.Position == PipelinePosition.PostTransform ? post : pre).Add(stage);
        }
    }
    internal int Flags => (parser != null || pre.Count > 0 || bindings.Count > 0 || output != null ? 1 : 0) | (post.Count > 0 ? 2 : 0) | (output != null ? 4 : 0);
    internal ITabletReport? Process(int op, IDeviceReport report)
    {
        if (parser != null && op == 1)
        {
            var parsed = parser.Parse(report.Raw);
            if (parsed == null) return null;
            report = parsed;
        }
        if (op != 2)
        {
            foreach (var (binding, button) in bindings)
            {
                bool held = report is ITabletReport p && (button == 0 ? p.Pressure > 0 : button <= p.PenButtons.Length && p.PenButtons[button - 1]);
                if (held && down.Add(binding)) binding.Press(tablet, report);
                if (!held && down.Remove(binding)) binding.Release(tablet, report);
            }
        }
        if (op == 3)
        {
            foreach (var stage in pre.Concat(post)) stage.Apply(report);
            output?.Read(report); return null;
        }
        foreach (var stage in op == 1 ? pre : post)
        {
            var next = stage.Apply(report); if (next == null) return null; report = next;
        }
        if (op == 1) output?.Read(report);
        return report as ITabletReport;
    }
    public static void Run(JsonObject q)
    {
        using var input = Console.OpenStandardInput();
        using var output = Console.OpenStandardOutput();
        Console.SetOut(TextWriter.Null);
        using var host = new Host(q);
        Span<byte> header = stackalloc byte[28];
        Span<byte> reply = stackalloc byte[32];
        BinaryPrimitives.WriteInt32LittleEndian(reply, 0x54420100 | host.Flags);
        output.Write(reply[..4]);
        var keys = Math.Clamp((int)host.tablet.Properties.Specifications.Pen.ButtonCount, 1, 32);
        while (true)
        {
            int read = input.Read(header);
            if (read == 0 || header[0] == 0) break;
            input.ReadExactly(header[read..]);
            int op = header[0];
            int len = BinaryPrimitives.ReadUInt16LittleEndian(header[26..]);
            Require(op <= 3 && len <= 1024, "OTD frame");
            var raw = new byte[len];
            input.ReadExactly(raw);
            ITabletReport? result;
            if (op == 3) result = host.Process(op, new OutOfRangeReport(raw));
            else
            {
                var p = new Sample
                {
                    Position = new(BitConverter.ToSingle(header[1..]), BitConverter.ToSingle(header[5..])),
                    Pressure = BitConverter.ToUInt32(header[9..]),
                    PenButtons = new bool[keys],
                    Tilt = new(BitConverter.ToInt32(header[17..]), BitConverter.ToInt32(header[21..])),
                    Eraser = header[25] != 0,
                    Raw = raw
                };
                var buttons = BitConverter.ToUInt32(header[13..]);
                for (int i = 0; i < keys; i++) p.PenButtons[i] = (buttons & (1u << i)) != 0;
                result = host.Process(op, p);
            }
            if (host.output != null) result = null;
            BitConverter.TryWriteBytes(reply, result == null ? 0 : 1);
            BitConverter.TryWriteBytes(reply[4..], result?.Position.X ?? 0);
            BitConverter.TryWriteBytes(reply[8..], result?.Position.Y ?? 0);
            BitConverter.TryWriteBytes(reply[12..], result?.Pressure ?? 0);
            uint bits = 0;
            if (result != null)
            {
                var buttons = result.PenButtons;
                for (int i = 0; i < Math.Min(32, buttons.Length); i++) if (buttons[i]) bits |= 1u << i;
            }
            BitConverter.TryWriteBytes(reply[16..], bits);
            var tilt = (result as ITiltReport)?.Tilt ?? Vector2.Zero;
            BitConverter.TryWriteBytes(reply[20..], tilt.X);
            BitConverter.TryWriteBytes(reply[24..], tilt.Y);
            BitConverter.TryWriteBytes(reply[28..], (result is IEraserReport { Eraser: true } ? 1 : 0) | (result is ITiltReport ? 2 : 0));
            output.Write(reply);
        }
    }
    public void Dispose()
    {
        foreach (var b in down) b.Release(tablet, new OutOfRangeReport([]));
        foreach (var item in lifetime.AsEnumerable().Reverse()) item.Dispose();
        foreach (var lib in packages.Values) lib.Unload();
    }
}
