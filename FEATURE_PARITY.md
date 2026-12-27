# Tabbi 1.0.1-beta.2 · Windows x64 compatibility

Reference [OpenTabletDriver v0.6.8.1](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6). See [audit](docs/AUDIT.md). Every row targets Windows x86-64. The current build is a preview. No tablet model has passed physical qualification. Tests on Windows 10 build 19045 only.

| Feature | Implementation | Evidence | Gaps |
|---|---|---|---|
| Device database | Embedded, 361 JSON, 573 identifiers | Every model deserializes and validates | No certification of devices |
| Matching | VID/PID, nullable lengths, indexed strings, WinUsage | Native enumeration and H420 fixture | No WinUSB path or HID_REPORTS descriptor comparison. Equal scores use catalog order |
| Initialization | Indexed strings, delayed feature reports, output writes | Built and reviewed | Writes require enabled output. Failure stops reader. Windows lengths and vendor sequences need hardware |
| Discovery, reconnect | 2 s scans, device and resume notifications, one settling scan, selective reuse and bounded retry | Enumerated 17 local collections | Physical replug untested. Manual refresh and display changes restart readers |
| Concurrency | One reader per endpoint, per-model selection | CLI and profiles tested | Same-model profiles remain shared. Windows container pairing for auxiliary endpoints is tested with fixtures only |
| Protocols | 54 referenced classes and three additional decoders | 682 comparisons with C# and deterministic fuzz inputs | [Detailed limits](docs/PROTOCOLS.md), especially short Bamboo and Cintiq reports |
| Absolute mapping | Areas, rotation, aspect, clip, reject, physical pixels | Geometry ranges, negative origin, multi-display fixtures | Missing real mixed DPI test |
| Relative motion | X/Y sensitivity, rotation, fractional carry, timeout, lift | Reset tests | OS acceleration and pen-lift jitter on hardware unverified |
| Mouse output | SendInput, virtual desktop, five buttons, wheel | Build and mapping tests | No real injection test. Elevated targets subject to UIPI |
| Windows Ink | Dynamic PT_PEN, pressure, tilt, eraser, contact, barrel | Create/destroy on Windows 10 and state flags | Drawing, hover transitions, eraser, app compatibility unverified. No WinTab or virtual kernel HID device |
| Keys and auxiliary controls | VK, mouse bindings, pressure threshold, first wheel scroll | Parser fixtures and UI | No chords, drag actions, separate eraser thresholds, per-wheel modes or full adaptive bindings |
| Touch, rotation, rings, tool, distance, mouse, second wheel | Optional ExtendedParser | C# fixtures | Outside the system output path |
| Persistence | Version 1, validation, atomic replacement, previous good copy | Corruption, invalid binding, real daemon restart | Tested 0.1.0 settings. Migration has limited OTD field coverage |
| OTD import | Profiles, areas, reset time, simple bindings, preview and filter adapters | Handcrafted migration fixture | See [migration](MIGRATION.md). No round-trip into OTD |
| Presets | JSON import/export, osu! preset and per-profile preview sampling | CLI round-trip and Edge | No direct support for OTD preset directories |
| Filters | Ordered smoothing including timed mode, radial deadzone, Anti-Chatter, scope and bypass | Timed and scoped tests, trajectory snapshots | The native path is synchronous. Original DLL timers have separate limits |
| Extensions | Native SDK v1 and three partial Rust adapters, manual DLL / ZIP and OTD folder import, remote catalog, version selection | 105 entries, 62 installs and assembly loads across 50 names | [Per-version evidence](PLUGIN_COMPATIBILITY.md). Unverified behavior stays unknown |
| .NET bridge | Opt-in x64 process, 0.6.8.1 Plugin API, binary transport, assembly dependencies, timers, original filters, tool, output and state binding interfaces | 103 assemblies, 200 classes, 596 properties, 158 classes exercised with separate instances | Incomplete desktop services, native runtime and hardware tests, auxiliary channels, independent async delivery to Rust, complete binding and output parity. No sandbox |
| Competitive mode | Reduced preview traffic, unchanged filters, preserved mappings | Rust migration and Edge toggle tests | Filters may add latency |
| Logs | Controller events, bounded disk queue, rotation, export and search | Rotation, overflow and Edge | No continuous HID logging |
| Daemon, GUI and IPC | Per-user local pipe, revision checks, independent CLI | Portable round-trip, real WebView2 smoke | No StreamJsonRpc emulation or system service |
| CLI configuration | status, detect, info, profiles, map, sensitivity, modes, basic bindings and filters | Daemon integration test | See [commands](docs/CLI.md). Different arguments and output format |
| CLI tools | Offline replay, validation, capture and diagnostics | Synthetic replay | No STDIO service, GetString command, external tools manager or standalone CLI update command |
| UX | Wizard, seven pages, search, favorites, undo/redo, three levels, themes | Playwright Edge, 3 widths | Screen reader and visual regression on Win11 outstanding |
| Area and pen editors | Eight handles, rotation, zoom, center entry, Wacom, percentage and custom unit conversion, area calculator, 4∶3, session A/B, area library, curve, live data | Mock devices in Edge | Wacom conversion uses per-axis resolution. Physical limits and calibration unverified |
| Profiles | Per-model, foreground exe, tray, focused Ctrl+1…9 | Manual CLI selection and Edge | Optional Ctrl+Alt+1…9/P while tray runs. No per-serial matching |
| Diagnostics | Opt-in HID intervals, stage breakdown, state continuity, coverage, 512-detail window, offline stress and JSON comparison | Synthetic Intuos tests, bounded queue, Edge and worker benchmarks | No physical timing or USB loss measurement |
| Event journal | Bounded asynchronous queue, rotating files, viewer and separate lost event count | Rotation tests and synthetic logging benchmark | No per-packet disk logging |
| HID editor and tracing | Advanced diagnostics, validated custom definitions, read-only capture and offline decode | Parser replay and custom validation | No init commands for custom files. Trace is bounded. Replay is untimed |
| Localization | 10 dictionaries, locale selection, Intl formatting and plurals | 271 keys per language, 10 × 7 × 3 Edge layouts | System errors, CLI and some diagnostics are technical strings. No professional translation review |
| Integration | Tray, startup in HKCU, display refresh | Startup remains off. Tray smoke in packaging | Explorer restart, logon and tray interactions need manual checks |
| Packaging | Per-user NSIS Setup, Portable ZIP, bundled source, notices and digests | Staged install, upgrade, locked files, Portable guard and extracted ZIP | No Authenticode certificate, clean VM install/removal or hosted CI run |
| Updates and recovery | Stable/Beta CMS feed, separate core, host, localization, HID and plugin updates, SHA-256, staged commit, rollback, safe mode, tray watchdog, separate data packs | Verified both variants, network faults, signature rejection, disk preflight, interrupted replacement, real UI handshake and automatic rollback | Public beta.1 channel available. Live two-release upgrade, Authenticode and clean-VM crash recovery pending |
| Performance | Parser comparison, mapping, worker, local pipe, CPU load and daemon polling | [Measurements](docs/PERFORMANCE.md) | No physical HID-to-app, drop-rate comparison or long-duration hardware run |
| Bluetooth | HID enumeration can see system-exposed interfaces | No hardware | No BLE transport-specific implementation or claim |
