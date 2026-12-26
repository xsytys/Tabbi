# Tabbi · Windows 10 & 11 x64

**English** · [Русский](README.ru.md) · [Deutsch](docs/i18n/README.de.md) · [Español](docs/i18n/README.es.md) · [Français](docs/i18n/README.fr.md) · [Português (Brasil)](docs/i18n/README.pt-BR.md) · [简体中文](docs/i18n/README.zh-CN.md) · [日本語](docs/i18n/README.ja.md) · [한국어](docs/i18n/README.ko.md) · [Tiếng Việt](docs/i18n/README.vi.md)

Tabbi is an independent, open-source driver for pen tablets, written in Rust. You can use the same tablet for drawing, playing osu! and working across multiple monitors. Save a profile for each task and switch from the Windows tray.

**[Download Tabbi for Windows](https://github.com/xsytys/Tabbi/releases/latest)** · [Tablet support](COMPATIBILITY.md) · [Tested OTD plugins](PLUGIN_COMPATIBILITY.md) · [Build from source](CONTRIBUTING.md)

## One tablet, different ways to use it

- **Playing osu!** Start with a small area mapped to your game display. The Competitive preset starts with no filters. Turning Competitive mode on in your own profile keeps your area, bindings and filters. It refreshes the preview less often while processing every pen report.
- **Drawing** Choose Draw for Windows Ink. If a light stroke comes out too heavy, adjust the pressure curve and try again in a blank document. Ink requires Windows 10 version 1809 or later and a compatible drawing app.
- **Using two displays** Assign just the drawing screen to your pen. Matching the aspect ratio keeps circles from turning into ovals. You can also use relative movement like a mouse.

## Which file should I download?

| File | Choose it if… |
|---|---|
| **Setup** | You want a shortcut and a normal Windows uninstall option. Installs for your user account. |
| **Portable** | You want to keep Tabbi and its settings together. Extract the entire ZIP into a writable folder. |
| **Portable Net10** | You already have the system-wide [.NET 10 x64 runtime](https://dotnet.microsoft.com/download/dotnet/10.0). This smaller download uses it for plugins and updates. |

Setup and Portable include .NET. All editions need [Microsoft Edge WebView2](https://developer.microsoft.com/microsoft-edge/webview2/). The EXE files have no Authenticode signature. Check the SHA-256 sums in the release before running them.

## First run

1. Close any other driver controlling the same tablet. Connect the tablet and launch **Tabbi.exe** as a normal user. Output starts paused on a clean installation.
2. Select your tablet, monitor and profile. Check the active area, pen tip and buttons. Enable output, apply the changes and test the corners of the screen.
3. Close the window to keep Tabbi in the tray. Use the tray icon to pause output, switch profiles or exit. Starting with Windows is optional.

Installed settings live in `%LOCALAPPDATA%\Tabbi`. Portable keeps them in `data` beside `portable.flag`. Back up that folder before moving or replacing files. In Settings → Updates you can choose Stable or Beta, review the download and confirm installation.

## Moving from OpenTabletDriver

Import a copy of your OTD settings and check the mapping before enabling output. Open **Filters → OTD · .NET 10 → Plugins** to find original DLLs. Only trust packages whose author and behavior you know. They run in a separate process with your Windows permissions. Smoothing may reduce visible jitter at the cost of extra delay. An OTD catalog entry does not imply approval by osu!.

**What we tested.** Tabbi includes 361 tablet definitions. We loaded 62 plugin versions against OTD 0.6.8.1. On 45 versions, specific functions were exercised in memory. The other 17 have only installation and loading tests. Windows 11 and physical tablet operation still need verification. See [known limits](FEATURE_PARITY.md) and [input behavior](docs/INPUT.md).

Tabbi is independent of the OpenTabletDriver team. The driver, interface and service use [LGPL-3.0-only](LICENSE). [Credits](NOTICE.md) · [Third-party licenses](THIRD_PARTY_NOTICES.md) · [Security](SECURITY.md) · [Report a bug](https://github.com/xsytys/Tabbi/issues)

The full source, guides and upstream code are included in `Tabbi-source.zip`.
