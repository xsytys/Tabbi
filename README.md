![Tabbi](docs/images/banner.svg)

# Tabbi for Windows 10 and 11 x64

**English** · [Русский](README.ru.md) · [Deutsch](docs/i18n/README.de.md) · [Español](docs/i18n/README.es.md) · [Français](docs/i18n/README.fr.md) · [Português (Brasil)](docs/i18n/README.pt-BR.md) · [简体中文](docs/i18n/README.zh-CN.md) · [日本語](docs/i18n/README.ja.md) · [한국어](docs/i18n/README.ko.md) · [Tiếng Việt](docs/i18n/README.vi.md)

Tabbi is an open-source driver for pen tablets. Use a small area for osu! and the whole surface for pressure-sensitive drawing. Save each setup as a profile and [link it to an app](docs/guide/HOWTO.md#switch) to switch automatically.

**[Download the Windows x64 installer · 1.0.1-beta.1](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe)**

[First run](#first-run) · [User guide](docs/GUIDE.md) · [Setup examples](docs/guide/HOWTO.md) · [Troubleshooting](docs/guide/TROUBLESHOOTING.md) · [Tablet support](COMPATIBILITY.md)

## Choose a download

| File | When to use it |
| --- | --- |
| [Setup](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Setup-x64.exe) | Start here for a regular installation. Setup installs for your account and creates a shortcut. |
| [Portable](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-x64.zip) | Keep your settings beside the app. Extract the entire ZIP into a folder you can write to. |
| [Portable Net10](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/Tabbi-1.0.1-beta.1-Portable-Net10-x64.zip) | The smallest download. Choose it if you already have the [.NET 10 x64 runtime](https://dotnet.microsoft.com/download/dotnet/10.0) installed. |

Setup and regular Portable include .NET. All editions need the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) for the settings window. Windows Ink needs Windows 10 version 1809 or later and a drawing app that supports it.

The executables have no Authenticode signature. Before you run one, compare the SHA-256 of your download with the [checksums](https://github.com/xsytys/Tabbi/releases/download/v1.0.1-beta.1/SHA256SUMS.txt) for [beta.1](https://github.com/xsytys/Tabbi/releases/tag/v1.0.1-beta.1).

> [!NOTE]
> Only Beta has published builds. Stable is the default update channel. If beta.1 shows a 404 when you check for updates, open **Settings**, select **Beta** under **Updates**, click **Apply**, then **Check**. You can also stay on Stable and wait for its first release. The [beta.2 changes](CHANGELOG.md) on `main` haven't shipped yet.

## First run

1. Quit any other driver controlling this tablet, including its tray app. Connect the tablet over USB and run `Tabbi.exe` as your regular Windows user.
2. Wait for the setup wizard to show the model. Try **Scan again** if needed. If you have more than one tablet, check the device selected in Overview.
3. Pick a profile and screen. Desktop is a good starting point. Leave input off for now and click **Finish**.
4. Open **Mapping**. Start with the entire tablet. Check what the tip does under **Pen & buttons**.
5. In **Overview**, turn on **Enable pen input**. Click **Apply** or press `Ctrl+S`. Hover over the tablet and check that you can reach each corner of the intended screen.
6. In **Profiles**, click **Duplicate**. Name the copy and apply the change. You can now experiment and still go back to your first setup.

Close the window to keep the driver running. Right-click its icon near the Windows clock to pause input, change profiles or exit Tabbi completely.

![Overview with no tablet connected. The driver is running and the pen input switch beside Output mode is off](docs/images/home-en.png)

*Driver running tells you that the background process is up. Check the tablet name and the input switch separately.*

## Where to start

### Playing osu!

The `osu! / Competitive Mode` profile starts in Absolute mode with no filters. Pick the monitor the game uses. If you keep overshooting, try making the tablet area a little wider. [Compare two sizes without losing your settings](docs/guide/HOWTO.md#osu).

With output on, Competitive mode refreshes the preview less often. The driver still processes every pen movement. Turning it on in your own profile keeps the filters you chose. Its effect on pen-to-screen latency hasn't been measured on hardware.

### Drawing

Choose Draw and select Windows Ink in your editor. If a light stroke looks too heavy, lower the first point you can move on the [pressure curve](docs/GUIDE.md#pen). If marks appear before you intended to draw, check the activation threshold. You can assign a frequently used key to a pen button.

### Working across screens

Map the pen to one screen to keep the cursor on your canvas. Pick **All** to cover the desktop. Relative mode works more like a mouse. You can lift the pen, move your hand back and continue from the current cursor position.

<details>
<summary>See how two displays fit into one mapping</summary>

![The purple screen rectangle spans two displays with different heights in the Mapping editor](docs/images/area-en.png)

The rectangle includes a gap below the smaller display. Select a single screen if you want to use all your tablet space on that monitor. Both screenshots show Tabbi with a two-display test layout and no connected tablet.

</details>

### Fine-tuning input

Use the [filter reference](docs/guide/FILTERS.md) to choose between smoothing and a small movement threshold. Compare the original and filtered paths in the [input analyzer](docs/GUIDE.md#diagnose). Report frequency tells you how often data arrives. Processing time describes the work Tabbi does per report. Neither measures CPU load or how long a stroke takes to appear. See [measurements and test conditions](docs/PERFORMANCE.md).

The [HID editor](docs/DEVICES.md) lets you try a read-only tablet definition. The [command line](docs/CLI.md) can check a settings file before you import it or show the driver's status. In Settings you can choose a theme and one of ten interface languages.

## Moving from OpenTabletDriver

Tabbi is an independent project. Its Rust driver reads pen reports and maps them to your screen. It uses tablet definitions from [OpenTabletDriver](https://github.com/OpenTabletDriver/OpenTabletDriver) and can run original OTD plugin DLLs in a separate .NET process.

Make a copy of OTD's `settings.json`. In **Profiles**, export your current Tabbi settings and import the copy. Read the preview before confirming. Import replaces your profile list and pauses input. Check your mapping and bindings before turning it back on. [What carries over](docs/guide/HOWTO.md#otd).

Install original extensions separately in **Filters**, under **OTD · .NET 10**. See [installing and configuring DLLs](docs/guide/PLUGINS.md).

> [!WARNING]
> A DLL runs with the permissions of your Windows account. Approve only code you trust. Listing in the OTD catalog doesn't mean osu! has approved an extension for play.

Tabbi includes 361 tablet definitions, including models from Wacom, Huion and XP-Pen. Revisions sold under one name can send different reports. For beta.2, software tests compared 682 parser cases with OTD 0.6.8.1. Of 62 plugin versions loaded, 45 had individual functions exercised. The other 17 have installation and load checks only. [Plugin results](PLUGIN_COMPATIBILITY.md) · [Known limitations](FEATURE_PARITY.md).

Testing used Windows 10 without a physical tablet. Windows 11 and physical device checks are still pending. [Help test your model](docs/guide/HOWTO.md#report).

## FAQ

**Tabbi recognizes the tablet. Why won't the cursor move?** Check the input switch in Overview and apply your changes. Look at pressure under Pen & buttons. If it responds, check the active profile and display. [More checks](docs/guide/TROUBLESHOOTING.md#cursor).

**Where are my settings?** Setup uses `%LOCALAPPDATA%\Tabbi`. Portable uses `data` beside `portable.flag`. Exit Tabbi before backing up the folder. To move profiles to another PC, export JSON.

**How do I undo an experiment?** Use Discard for unsaved edits. After saving, open Saved revisions. To go back to a previous app version, see [update recovery](docs/UPDATING.md).

**How do I remove Tabbi?** Turn off Run at sign-in if you enabled it, then exit from the tray. Uninstall Setup through Apps in Windows Settings. For Portable, back up your data elsewhere before removing the extracted folder.

## Contributing

When [reporting a bug](https://github.com/xsytys/Tabbi/issues), include your model, the Tabbi version and the steps that reproduce it. Check [what exported files contain](PRIVACY.md) before sharing them. Report [security issues privately](SECURITY.md).

[Build instructions](CONTRIBUTING.md) · [Architecture](ARCHITECTURE.md) · [Input behavior](docs/INPUT.md) · [Roadmap](ROADMAP.md) · [Support](SUPPORT.md) · [Community guidelines](CODE_OF_CONDUCT.md)

Thanks to the OTD contributors for the tablet definitions and plugin library. The source and guides ship in `Tabbi-source.zip`. [LGPL-3.0-only](LICENSE) · [Credits](CREDITS.md) · [Provenance](NOTICE.md) · [Third-party licenses](THIRD_PARTY_NOTICES.md)

[Interface map](docs/UI.md) · [Earlier package sizes](docs/SIZE_AUDIT.md)

[![Windows build status](https://github.com/xsytys/Tabbi/actions/workflows/windows.yml/badge.svg)](https://github.com/xsytys/Tabbi/actions/workflows/windows.yml)
