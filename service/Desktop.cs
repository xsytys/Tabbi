using System.Reflection;
using Microsoft.Extensions.DependencyInjection;
using OpenTabletDriver;
using OpenTabletDriver.Desktop;
using OpenTabletDriver.Desktop.Reflection;
using OpenTabletDriver.Plugin;
using OpenTabletDriver.Plugin.Components;
using OpenTabletDriver.Plugin.Output;
using OpenTabletDriver.Plugin.Platform.Pointer;
using OpenTabletDriver.Plugin.Tablet;

namespace Tabbi;

// The HID reader is owned by Rust. Expose that reader's active configuration
// through the upstream driver without a second Detect/open/initialization pass.
sealed class NativeRelative : RelativeOutputMode
{
    public override IRelativePointer? Pointer { get; set; }
}
sealed class NativeArea : AbsoluteOutputMode
{
    public override IAbsolutePointer? Pointer { get; set; }
}
sealed class ActiveDevice(TabletConfiguration config) : IDeviceConfigurationProvider
{
    public IEnumerable<TabletConfiguration> TabletConfigurations => [config];
}
sealed class ActiveDriver(ICompositeDeviceHub hub, IReportParserProvider parsers, IDeviceConfigurationProvider model)
    : Driver(hub, parsers, model)
{
    internal IOutputMode? Mode;
    protected override InputDeviceTree Match(TabletConfiguration config) => new(config, []) { OutputMode = Mode };
}

sealed class DesktopServices : DesktopPluginManager, IDisposable
{
    readonly Lazy<ActiveDriver> driver;
    IOutputMode? mode;
    public DesktopServices(TabletConfiguration model)
    {
        AppInfo.Current = new AppInfo { AppDataDirectory = PathIn("otd") };
        AppInfo.PluginManager = this;
        driver = new(() =>
        {
            var active = new DriverBuilder().ConfigureServices(s => s.AddSingleton<IDeviceConfigurationProvider>(new ActiveDevice(model)))
                .Build<ActiveDriver>(out _);
            active.Mode = mode;
            active.Detect();
            return active;
        });
        ResetServices();
        AddService<IDriver>(() => driver.Value);
        AddService(() => driver.Value.CompositeDeviceHub);
    }
    public void SetMode(IOutputMode output)
    {
        mode = output;
        if (driver.IsValueCreated)
        {
            driver.Value.Mode = output;
            foreach (var tree in driver.Value.InputDevices) tree.OutputMode = output;
        }
        var pointer = output switch
        {
            AbsoluteOutputMode a => (object?)a.Pointer,
            RelativeOutputMode r => r.Pointer,
            _ => null
        };
        if (pointer is IMouseButtonHandler mouse) AddService(() => mouse);
        if (pointer is IMouseScrollHandler scroll) AddService(() => scroll);
        if (pointer is IPenActionHandler pen) AddService(() => pen);
    }
    public void Register(Type type) => pluginTypes.Add(type.GetTypeInfo());
    public void Dispose()
    {
        if (driver.IsValueCreated) driver.Value.Dispose();
    }
}

