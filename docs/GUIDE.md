# Using Tabbi

[Downloads](../README.md#choose-a-download) · [Setup examples](guide/HOWTO.md) · [Troubleshooting](guide/TROUBLESHOOTING.md) · [Русский](GUIDE.ru.md)

If you've just extracted the ZIP, follow [First run](../README.md#first-run). This guide uses the published 1.0.1-beta.1 interface. Changes in the unreleased beta.2 build are marked separately.

| In the window | What you can do |
| --- | --- |
| [Overview](#overview) | Check device status, choose a profile and apply edits |
| [Mapping](#map) | Set the working area, choose a display and convert units |
| [Pen & buttons](#pen) | Adjust pressure and assign buttons |
| [Filters](guide/FILTERS.md) | Compare stages, check units and try A/B settings |
| [OTD plugins](guide/PLUGINS.md) | Install DLLs, review permissions and edit properties |
| [Profiles](#profiles) | Switch by app and move settings between PCs |
| [Diagnostics](#diagnose) | Read the graphs, test a tablet and collect logs |
| [Settings](#preferences) | Choose interface options, manage updates and recover a setup |

<a id="overview"></a>

## Overview

The status at the bottom of the window tells you whether the driver is running. The card at the top tells you whether it opened a tablet. If you see **No tablet detected**, check the USB cable and click **Scan again**. When several devices appear, choose the one you want to observe. To tie a profile to a model, use Profiles.

To choose a profile manually, open Profile in Overview and apply your selection. Look for the active profile name on the tablet's card. It can differ from the profile you're editing if an app rule is active. Choose the output mode here. With pen input off, check whether the pen readings change. If they do, you can watch movement without moving the Windows pointer.

Change a field and look for the edit bar. Apply saves the settings and sends them to the driver. Discard restores the last saved state. Check any highlighted fields if a save fails. If another window, the tray or a command changed the active profile, check it again before applying edits. In beta.2 you may need to re-enter changes made against an older copy of the settings.

| In the Tabbi window | Action |
| --- | --- |
| `Ctrl+S` | Apply edits |
| `Ctrl+Z`, `Ctrl+Y` or `Ctrl+Shift+Z` | Undo or redo outside an input field |
| `Ctrl+K` | Search settings. Use a star to put a section first |
| `Ctrl+1` through `Ctrl+9` | Select a saved profile by position. Apply or discard pending edits first |
| `Esc` | Dismiss a dialog or cancel key capture |

<a id="map"></a>

## Mapping

In Absolute and Windows Ink modes, the left rectangle is the part of the tablet your hand uses. The right one is the part of the desktop the cursor can reach. Desktop starts with the entire tablet and all screens.

![Mapping without a connected tablet. A simulated desktop spans 3200 by 1080 pixels with its center at X 320, Y 540](images/area-en.png)

*The empty tablet panel explains the zeros on the left. The desktop on the right extends to the left of the primary screen, so the center is at X 320 even though the width is 3200.*

### Size and position

The tablet uses millimeters. The screen uses physical pixels. With a 100 mm wide area, your hand travels 10 cm to cross the screen. At 70 mm it takes 7 cm. On the same screen each millimeter of pen travel now moves the cursor about 1.43 times as far.

**X and Y locate the center.** Increase X to move right or Y to move down. An area starting 10 mm from the left with a width of 70 mm has its center at X 45. Tabbi stores the top-left corner in its settings file and converts it for the editor.

Drag inside a rectangle to move it. Use a side handle to change one dimension or a corner to resize both. Drag the round handle above the box to rotate it. Each rotation starts at 0° and accepts -360° to 360°. If you use your tablet at an angle, change the tablet rotation first and test a horizontal line. Return to 0° to undo it.

The `+` and `−` controls zoom the diagram from 0.5× to 8× without changing sensitivity. Center moves the rectangle without resizing it. Reset restores automatic size and position for that rectangle. Check the rotation and switches separately.

<details>
<summary>Numeric limits</summary>

A nonzero tablet dimension can be 0.001 to 5000 mm. Screen dimensions accept 0.001 to 100000 px. Entering zero for a dimension resets the rectangle. Center fields accept 0 to 5000 on the tablet and -100000 to 100000 on screen. Tabbi also checks the stored top-left coordinates. For example, a tablet center less than half the width would put the left edge below zero. Keep both edges inside the physical tablet.

</details>

### Keeping circles round

A circle looks like an oval when a millimeter moves the cursor farther on one axis. **Lock aspect ratio** preserves the current shape of an individual rectangle as you resize it. Locking a square won't make it match a widescreen display.

**Crop tablet to screen ratio** uses the largest centered rectangle that matches the selected screen area. With a 16∶9 display and a 100 × 100 mm square, the usable part is 100 × 56.25 mm. Turn cropping off if you want different scaling on each axis. Desktop starts with both locks and cropping off. Play starts with cropping on.

### Edges and monitors

**Clip to screen area** is on by default. When you move past the tablet boundary, the pointer stays at the corresponding screen edge. Turn clipping off to allow travel beyond the chosen frame within the desktop. **Ignore input outside area** starts off. Turn it on to drop outside points and reset motion history. That check runs before clipping.

Select a screen before fine adjustments. Changing the selection clears the custom screen rectangle. All includes gaps between monitors. A monitor left of the primary can have negative X coordinates. A monitor above it can have negative Y coordinates.

Use the pixel dimensions shown in Tabbi even if Windows scaling is 150%. Applying that factor again would change the mapping. Tabbi scales a saved screen rectangle relative to its original display bounds. If the selected display is missing, check the primary screen. After reconnecting a monitor, test the corners again. Mixed-DPI layouts still need hardware verification.

### Calibration and device units

Pause pen input and apply. With a connected tablet, choose Calibrate. Press the tip near opposite corners of the patch you want to use, pausing briefly at each one. The tool measures points with pressure. Finish becomes available when both dimensions reach 1 mm. Check the size, apply it and enable input again. Enter the numbers manually if your device stops reporting while output is paused.

Open Device units or the Wacom conversion button. Enter left and right limits as X1 and X2, then top and bottom as Y1 and Y2. Each first value must be smaller than the second. Device mode uses the maxima in the tablet definition. For Huion or XP-Pen percentages, use 0 to 100. For another scale, enter positive Max X and Max Y up to 1,000,000,000. The width is the fraction `(X2 − X1) / Max X` of the full tablet width. Check the millimeter preview before accepting. A vendor utility may use a different scale.

### Area calculator and saved areas

Under Saved areas, open Area calculator. Enter the original tablet size and area, the destination tablet size and the old screen dimensions. Enter the game resolution in the osu! fields. The initial choices use the full screen and keep millimeters.

| Choice | What stays the same |
| --- | --- |
| Keep millimeters | The distance your hand travels |
| Keep tablet fraction | The share of the new tablet's width and height |
| Keep px/mm | Cursor travel per millimeter on each axis. A higher resolution can require more tablet space |

Exclude black bars fits the game resolution to the middle of the display. Centered 4∶3 then fits a 4∶3 rectangle inside that frame. These calculations use the entered dimensions. Tabbi doesn't inspect a game window to locate its playfield. If the result won't fit, reduce the size or choose another scaling rule. Finish copies both rectangles to the profile and turns off extra aspect cropping.

Give an area a unique name of up to 80 characters. Click Add and apply. The library stores up to 64 areas. Star one to bring it to the top, use Mapping to load it or the trash icon to delete it. The saved area includes the monitor, rotations and ratio options. Your pen bindings stay with the profile.

> [!TIP]
> Use the plus beside A to remember a mapping. Edit it and store the second version in B. Click A or B itself to recall a version. With no pending edits, recall applies immediately. The slots last until you close the window. Save areas you want to keep in the library.

<a id="pen"></a>

## Pen & buttons

Choose Output mode in Overview. Your choice determines what appears in Mapping.

| Mode | What to expect |
| --- | --- |
| Absolute | The same spot on the tablet points to the same part of the screen. You can reach a corner in one movement. |
| Relative | The cursor moves from its current position. Lift the pen and reposition your hand as you would with a mouse. |
| Windows Ink | A compatible app receives pen events with pressure. Choose Ink in your editor and use a brush that responds to pressure. |

In Relative mode, open Mapping. X and Y sensitivity start at 10 px/mm each. Both accept 0.01 to 1000. Raise a value to cover more screen space. Start with equal values. Windows pointer settings can also affect relative motion. Reset delay defaults to 100 ms and accepts 1 to 10000 ms. After a longer gap the next point establishes a fresh starting position. A very short delay may interrupt slow movement. You can rotate the tablet separately.

### Pressure

Watch Pen test while pressing lightly and releasing. Activation threshold starts at 1% and accepts 0 to 100% in steps of 0.1. Contact requires a positive reading at or above the threshold. Zero pressure still counts as hovering at a threshold of zero. Lower the threshold if starting a stroke takes too much force. Raise it if you get accidental clicks.

The pressure curve controls what the drawing app receives. At 25%, 50% and 75% of input pressure you set an output value between 0 and 100%. Tabbi joins the points with straight lines. The default follows your input. Lower the first slider for a lighter start to the stroke or raise it if faint marks barely show up. Aim for a gradual increase. Reset restores a straight line. The editor is hidden on devices with only one pressure level. Changing this curve leaves the contact threshold alone.

### Bindings

On Desktop the tip clicks the left mouse button. The first two pen buttons default to right and middle click. Draw leaves the second button unassigned. Ink sends contact and the default first right-click binding as pen actions without adding duplicate mouse clicks. None removes an extra binding. Touching the surface can still draw in Ink.

Choose a mouse action, Back, Forward or Press a key. Press one keyboard key, or `Esc` to cancel. Check both press and release in a regular app. The tablet definition determines how many controls appear. The settings format allows up to 32 pen buttons and 64 tablet buttons.

If the parser reports wheel steps, Tabbi sends vertical scrolling by default. The `wheel` setting lives in JSON. The regular binding menu doesn't let you remap each wheel action. Tilt and eraser support in Ink depend on the device and app. Diagnostics can show hover distance in device units if reported. Custom eraser bindings, touch gestures and pen rotation remain limited.

## Filters

[Compare the original and processed paths](guide/FILTERS.md) and check the units for every built-in stage. To run a DLL, follow the [OTD plugin guide](guide/PLUGINS.md).

<a id="profiles"></a>

## Profiles

A clean setup includes Desktop, Draw, Play and `osu! / Competitive Mode`. The last starts in Absolute mode with an empty filter chain. With input enabled, Competitive mode samples ordinary preview positions every eighth report. Button changes and transitions between zero and nonzero pressure can refresh the preview sooner. The driver continues processing input on every report.

To make a profile, select a similar one and click Duplicate. Give the copy a unique name up to 80 characters long. App rules and extensions come along too. Remove any you don't want. Copy settings from keeps the destination name, device, app and Competitive flag while replacing the other settings. You can have 1 to 64 profiles. Deleting the selected one selects the first remaining entry.

Choose a model under Device or leave All selected. Two tablets of the same model share the rule. In Advanced controls, enter the executable name in Application, for example `osu!.exe` without a path. Turn on Switch profiles automatically. It starts off.

For the current device the first matching foreground app rule wins. Next comes the manually selected profile if it fits the device. Tabbi then tries a model-specific profile with no app, followed by one with neither restriction. Keep Desktop selected to return to it after leaving the game. [Set up two independent profiles](guide/HOWTO.md#switch).

### Moving or restoring settings

| Method | What you get |
| --- | --- |
| Profile code | Adds one profile. A `TB1.` code leaves out the app, model binding and DLL entries. Check the name and keys. Applying pauses output. |
| Export in Profiles | Writes Tabbi JSON without DLL entries. It can still contain personal names, application rules and SDK programs. |
| Import | Replaces the configuration after preview. Input and global shortcuts turn off. Your update settings stay in place. [OTD settings](guide/HOWTO.md#otd) need extra checks. |
| Saved revisions | Keeps up to 12 recent snapshots. Restoring one pauses output. |

Export your settings to JSON. Then exit from the tray and copy the data folder. On another PC check your monitors and install the plugins again. Windows protects sensitive settings and trust records under your account. Copying a Portable folder alone won't transfer that trust to a new account.

<a id="diagnose"></a>

## Diagnostics

On the compact page, click Input analyzer. To keep the tools visible, choose Diagnostics as the interface level. Select the tablet before starting. Click Measure, hover, then draw a line with pressure. Stop before exporting. Leaving the page stops observation.

| Reading | How to interpret it |
| --- | --- |
| HID and Pen, Hz | HID includes other messages from the tablet. Pen counts pen reports. Active intervals exclude pauses of 100 ms or more. Neither number measures the USB polling rate. |
| Session and Recent reports | Session covers the measurement. The recent window contains up to 512 reports. Compare the two after a long pause. |
| Pen interval and Software time | Milliseconds between positions and nanoseconds spent processing a report are separate measurements. p50 is the median. p95 and p99 help spot occasional delays. |
| Long pen intervals and Spikes | The thresholds are 1.8 times the median interval and 3 times the median processing time. One spike doesn't prove packet loss. |
| Latency breakdown | Includes HID parsing, mapping with filters, DLL work when present and output with bookkeeping. Don't add filter time to mapping again. Display time isn't included. |
| Input integrity | Repeated states are common with a stationary pen. An analyzer sample can be missed while input still reaches the cursor. |
| Rejected | Check the reason. A lift or an auxiliary message differs from an unknown format or pressure beyond its expected range. |
| Tablet tester | Check the observed X, Y and pressure limits. Press buttons individually. Tilt and eraser indicators tell you whether the session saw those data. |
| Paths and RMS | Compare the original with the processed line. Keep still to estimate spread in micrometers. Hand motion and interference both affect the result. |

For Position test, pause input and apply. While measuring with mapped positions available, aim the dot at the ring and press Space or Mark point. Repeat for five targets. Your aim contributes to the RMS error in pixels. Reset clears the marks.

**Stress test** requires input paused and the analyzer stopped. It runs synthetic reports through the software. Export the result, run again under comparable conditions and use Compare. A different checksum invalidates percentage comparisons. This test can't measure when a stroke appears on the display.

**Event log** defaults to Information. You can select errors only, enable debugging or switch logging off. Search and severity filters affect the lines you see and export. Lost entries refer to the log. Return to Information when you're done.

### When to collect HID data

Check other drivers looks for known process names. A match alone doesn't establish a conflict. Record 2 s captures reports from the selected tablet. Use a blank test document. With input off, the HID editor accepts pasted or imported JSON. Use a unique name for a read-only definition and leave out initialization commands. [Format and limits](DEVICES.md).

> [!WARNING]
> The general diagnostic export differs from an analyzer export or a raw HID recording. Both of the latter can reveal pen movements. Logs can contain paths and names. Inspect files before sharing. Beta.2 also has a separate, minimal report preview. Sending is disabled. [Privacy](../PRIVACY.md)

<a id="preferences"></a>

## Settings

Language defaults to Automatic. Appearance follows Windows. You can choose one of ten languages and a light or dark theme. Basic shows everyday controls. Advanced controls adds filter order, the assistant and app rules. Diagnostics also expands measurement tools.

Run at sign-in is a separate switch that takes effect immediately. In Advanced controls, enable Global shortcuts to select profiles with `Ctrl+Alt+1` through `Ctrl+Alt+9` or toggle input with `Ctrl+Alt+P`. These start off. Use the tray menu if another app owns a shortcut.

Lock settings while osu! is in focus defaults to off. When enabled it prevents accidental edits and profile changes while `osu!.exe` is active. You can still pause input. Switch to another window before making changes.

### Updates and recovery

Stable is selected by default. Automatic checks and notifications start on. Beta.1 puts OTD catalog sync in Advanced controls. In beta.2 the final setup step also offers the network switches and automatic requests wait for setup to finish. Turning off notifications alone doesn't stop requests. Turn off both automatic checks and catalog sync for manual use.

Apply the channel before clicking Check. Release notes shows the history of checked releases. The GitHub Releases section contains the repository `XSYTYS/Tabbi`. Leave it in place if you see [404 on Stable](guide/TROUBLESHOOTING.md#updates). See [components and rollback](UPDATING.md).

Setup normally installs in `%LOCALAPPDATA%\Programs\Tabbi` and uses `%LOCALAPPDATA%\Tabbi` for data. Portable uses `data` beside `portable.flag`. Exit through the tray before copying files.

In Recovery, Restore backup reads `settings.bak` with input off. Safe mode saves settings with DLL entries removed, app switching and global shortcuts off, filters bypassed and input paused. Restore a suitable backup before saving further changes if you need your old bindings.

[Setup examples](guide/HOWTO.md) · [Troubleshooting](guide/TROUBLESHOOTING.md) · [Home](../README.md)
