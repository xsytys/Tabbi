# Troubleshooting Tabbi

[Guide](../GUIDE.md) · [Examples](HOWTO.md) · [Русский](TROUBLESHOOTING.ru.md)

[Connection](#device) · [Pointer](#cursor) · [Mapping](#screen) · [Shake and lag](#motion) · [Pen and buttons](#pressure) · [Settings and startup](#settings) · [Plugins](#plugins) · [Updates](#updates) · [Conflicts](#conflict)

Keep a mouse handy. If the pointer gets in the way, pause input from the Tabbi icon near the clock. Duplicate the profile before experimenting. Change one value at a time and click Apply.

<a id="device"></a>
## Tabbi can't find my tablet

1. Check that the cable carries data. Try another USB port directly, without a hub.
2. Quit other tablet apps from the tray. Click Scan again in Overview.
3. Look for the tablet in Windows Device Manager. If Windows sees it but Tabbi doesn't, look up the exact model and revision in the [compatibility list](../../COMPATIBILITY.md). Similar names can refer to different devices.

For a missing model, include the model name, vendor ID and product ID in a [report](HOWTO.md#report). Leave out the serial number.

<a id="cursor"></a>
## The tablet appears but the pointer doesn't move

- Driver running describes the background process. Check Enable pen input in Overview and apply.
- Touch the surface while watching Pen & buttons. If readings stay still, check the selected device, cable and [other drivers](#conflict).
- If readings change, try Desktop, Absolute and one visible screen. Pause automatic profile switching. Turn off DLLs in a test copy and apply. If the cursor moves again, restore settings one at a time.

<a id="screen"></a>
## Wrong monitor or stretched area

| Symptom | What to check |
| --- | --- |
| The pointer crosses onto another screen | In Mapping choose the specific screen instead of All. Check the Windows display arrangement and apply. Select again after reconnecting a monitor. |
| The pointer stops short of an edge | Check the screen rectangle's size and center. Reset it and check rotation. Coordinates to the left of the primary display can be negative. |
| A circle looks oval | Choose Absolute or Ink and turn on Crop tablet to screen ratio. Lock aspect ratio preserves the existing shape. Draw the circle again. |

[Coordinates and Windows scaling](../GUIDE.md#map)

<a id="motion"></a>
## The pointer shakes or trails behind

**Shake.** Compare a stationary hover with contact. Try a larger mapped area. If the raw point is steady, check the active chain. If there's noise with the chain off, [try a small Anti-Chatter radius](HOWTO.md#jitter).

**Lag.** Compare the desktop and your editor. Bypass filters, then separately disable DLLs and brush stabilization. Restore one stage at a time. If you feel lag even with filters off, check report intervals in [Diagnostics](../GUIDE.md#diagnose). Fast processing per report still leaves time for the brush and display to respond.

<a id="pressure"></a>
## Constant line width or unresponsive buttons

**Pressure.** Watch the pen test. If pressure changes, choose Windows Ink and check that pressure is enabled. Choose the same input method in the editor and a pressure-sensitive brush. Reset the curve to a straight line. If the readings never vary, check [device limitations](../../COMPATIBILITY.md).

**Buttons.** Look for the press in the pen test. Check the button number and action in the active profile. Make sure the binding isn't empty. For the tip, check whether pressure reaches the threshold. Try a blank document with DLL bindings off. An elevated app may reject ordinary input. Try an editor running with regular permissions.

<a id="settings"></a>
## Settings disappear or the window won't open

**Settings.** Press `Ctrl+S`. Check highlighted fields and any error message. If the tray or another window changed the profile, note your intended values and compare them with the current settings. Check which copy you launched. Setup stores data in `%LOCALAPPDATA%\Tabbi`. Portable uses `data` beside `portable.flag`. Extract the entire archive to a writable folder and check free space.

**Window.** First try opening Tabbi from the tray. If there's no icon, run `Tabbi.exe` from the complete application folder. Check [WebView2](https://developer.microsoft.com/microsoft-edge/webview2/) and, for Portable Net10, [.NET Runtime 10 x64](https://dotnet.microsoft.com/download/dotnet/10.0). The background process alone has no settings window.

If this started after adding a plugin, exit Tabbi and back up the data folder. If the window opens, use [Recovery](HOWTO.md#recover). If only the [CLI](../CLI.md) works, stop the driver before running `tabbi-cli.exe daemon --safe-mode` for a temporary safe configuration. The separate `safe-mode` command saves changes. Keep the original folder.

<a id="plugins"></a>
## Problems with a plugin

- **Won't install.** Check the OTD · .NET 10 section, connection and supported range for API 0.6.8.1. Use the author's ZIP for local imports with dependencies. If the checksum differs, stop and check the source.
- **Loads but has no effect.** Check DLL approval, class selection, the entry switch in the intended profile, order and global filter bypass. Apply edits. If the worker stopped, check the log and [tests for that version](../../PLUGIN_COMPATIBILITY.md). An asynchronous filter may behave differently even when it loads.

[Review permissions and reinstall](PLUGINS.md)

<a id="updates"></a>
## Updates fail or don't appear

In [1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1), checking **Stable** can show `404 (Not Found)`. The channel doesn't have a published release yet. You can wait for one. To receive previews, open Settings → Updates, choose **Beta**, click **Apply**, then **Check**. A successful check may still find no newer version. Switch back the same way.

If Beta still returns 404, verify the saved channel and repository `XSYTYS/Tabbi`. For a network error or request limit, try later. Save edits and pause input before installation. Leave room for extraction and backup. If signature verification fails, keep the certificate and Windows protection intact. Save the error and follow the [recovery instructions](../UPDATING.md).

<a id="conflict"></a>
## Two drivers seem to control the pen

Use Check other drivers. A matching process name gives you a lead. Quit the other app normally from the tray, reconnect the tablet and try Tabbi on its own. Then exit Tabbi and try your previous app alone. Note which combination brings the problem back.

[Report a problem privately or publicly](HOWTO.md#report) · [Home](../../README.md)
