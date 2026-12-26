# Tabbi

An independent Windows 10/11 x64 tablet driver in Rust. [Русский](README.ru.md) · [Downloads](https://github.com/XSYTYS/Tabbi/releases) · [Build from source](CONTRIBUTING.md) · [Guide](docs/UI.md)

Map a tablet to one or more displays, calibrate pressure, use relative mouse or Windows Ink, switch profiles in the tray and inspect report timing. Compatible original OpenTabletDriver DLLs run in a separate process with your Windows permissions. Open **Filters → OTD · .NET 10 → Plugins** to inspect and explicitly trust packages. Competitive mode reduces preview updates and keeps the configured chain. Filters can add latency. Listing in OTD implies no approval by osu!.

[Device support](COMPATIBILITY.md) · [Tested plugins](PLUGIN_COMPATIBILITY.md) · [Limits](FEATURE_PARITY.md) · [Package measurements](docs/SIZE_AUDIT.md) · [Security](SECURITY.md). Tested on Windows 10 22H2 with simulated reports. Physical hardware and Windows 11 require verification.

## Run

Install the per-user setup package or extract the entire portable ZIP into a writable directory. Launch Tabbi.exe without elevation. The UI requires [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/). Windows Ink needs Windows 10 1809 or newer. The standard ZIP and Setup bundle .NET. The smaller Portable Net10 variant needs a system-wide .NET 10 x64 runtime for plugins and maintenance. Authenticode is optional. Compare the SHA-256 digest with a trusted copy before use. Keep Windows security checks enabled.

Use Settings → Updates in builds with a publisher certificate. For a manual upgrade, exit from the tray first. Extract the new Portable ZIP over the old folder, preserving data. Use Setup for an installed copy.

1. Stop other active tablet drivers normally. Connect your device and refresh detection. Output starts disabled. Some models require initialization when output is enabled.
2. Choose Desktop for absolute mouse, Play for aspect matching or Draw for pen injection. The osu! / Competitive Mode preset uses absolute mapping with no filters. For an existing area and bindings, enable Competitive mode in Profiles and check the active filters. Select the destination monitor. Review the input area and bindings. Enable output explicitly, apply and try a blank document.
3. Close the window to keep the tray icon. Use the tray to pause, change profiles or exit. Startup is opt-in. The installed app stores settings under %LOCALAPPDATA%\Tabbi. Portable uses the data directory beside portable.flag.
4. For a headless session use tabbi-cli.exe start, status, profile Draw, enable, pause and stop. Each command is separate. Run tabbi-cli.exe help for the command summary. The daemon needs an interactive Windows session.

See [the update guide](docs/UPDATES.md) for signed app and data updates. Opt-in metrics and position testing are in Diagnostics. The mapping page includes the area library, A/B and aspect calculator. Profiles includes share codes and rollback.

Import keeps the OTD file intact and disables output. Check mappings after conversion. No third-party drivers are installed. Never run two output processes for the same tablet.

## Licensing

Tabbi is unaffiliated with OpenTabletDriver. The driver, GUI and service use [LGPL-3.0-only](LICENSE). See [NOTICE](NOTICE.md) and [third-party notices](THIRD_PARTY_NOTICES.md) for individual licenses. Binary releases include Tabbi-source.zip with the upstream sources, build instructions and detailed guides.
