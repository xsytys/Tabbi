# Privacy in Tabbi

Tabbi processes pen input on this PC. Official builds have no report destination. There is no background telemetry or automatic crash upload. No account is required. Third-party plugins and the Microsoft WebView2 runtime can have their own network behavior.

## Network choices

In the beta.2 source build, the last setup step lets you turn off automatic release checks and OTD catalog sync independently. Both options start enabled. Tabbi waits for setup to be saved before either automatic request. If you dismiss the wizard, reopen setup in Settings to finish. You can change both switches later in **Settings → Updates**. On the published beta.1, catalog sync is under advanced settings and automatic requests can start during setup.

A check requests a signed channel file from the configured GitHub repository. Catalog sync reads the OpenTabletDriver plugin repository. Manual checks, plugin downloads and updates still work with automatic checks off. GitHub and its download hosts receive ordinary HTTPS request data such as your IP address, the requested URL and Tabbi's user agent. A plugin download identifies the selected asset. Opening a plugin source link uses your default browser. A check alone never grants DLL trust or installs an update.

## Voluntary diagnostic report

**Diagnostics → Diagnostic report** previews a separate, small message. Opening or closing it sends nothing. The message has a schema number, the app version and six yes/no values. These indicate whether a tablet was detected, a reader is active, reports were rejected, several monitors are present, log entries were dropped and safe mode is on. There are no coordinates, timings, device identifiers, names, profiles, paths or log entries.

Sending is unavailable in this build. A future deployment requires an infrastructure review and explicit project approval. In a configured build the dialog shows the receiving host. Each report requires a fresh, unchecked consent box and a click on **Send report**. There is no queue or automatic retry. The service encrypts that snapshot before HTTPS transport. The server still sees your network address and request time. This is data minimization, not a guarantee of anonymity. See the [receiver and deployment requirements](docs/DIAGNOSTICS.md).

## What stays on disk

Setup stores data in %LOCALAPPDATA%\Tabbi. Portable uses the data directory beside portable.flag. Keep this folder private. It can contain the following.

- Settings, a previous copy and up to 12 history snapshots with profile names, mappings, bindings and application rules. Windows DPAPI protects extension settings and plugin approvals for the Windows user. It does not encrypt the whole directory. Moving the folder to a different account may require reconfiguration.
- Recent controller events in memory and rotating logs at the selected level. Events can include device names, errors and paths. Normal logging does not record a pen trajectory.
- WebView2 profile data, the plugin catalog and packages, release history, downloaded updates and recovery data. Update transactions also use the application directory.

The driver can check the foreground executable for profile selection, game locks and background work. Tabbi does not read game memory. Third-party DLLs run with your Windows account permissions in a separate process. They can see input and access files or the network. Only approve code you trust.

## Before sharing or removing data

Diagnostics omit settings, recent messages, device and display names and raw pen coordinates. They still describe hardware capabilities and screen geometry. Log exports, profile exports, raw captures and measurement exports are separate files. They can reveal applications, bindings, hardware and handwriting. Profile export excludes original DLL settings. Inspect each file before attaching it to a public issue.

Exit Tabbi from the tray before copying or removing its data. Back up profiles first. Uninstalling the app leaves the user data directory available for recovery. For Portable, disable autostart before removing the folder. Separately exported files stay where you saved them. See [security and reporting](SECURITY.md).
