# Tabbi 1.0.0 · technical note for osu! review

Tabbi is an independent Windows x64 user-mode tablet driver. This is a developer assessment. No endorsement, account guarantee or anti-cheat compatibility result is implied. No game session, game data or anti-cheat testing was used.

## Policy and scope

The [osu! rules](https://osu.ppy.sh/wiki/en/Rules) require fair physical input. The [foul play guidance](https://osu.ppy.sh/wiki/en/Reporting_bad_behaviour/Handling_foul_play) distinguishes legitimate peripherals from tools that take over player actions. The [staff notice about OTD extensions](https://osu.ppy.sh/community/forums/topics/2254092) distinguishes ordinary smoothing and noise suppression from assisted play. Its statement about OpenTabletDriver does not certify Tabbi or any adapter listed here.

## Data flow

1. The daemon enumerates HID collections with Configuration Manager, reads HID capabilities and issues overlapped ReadFile requests. See crates/driver/src/hid.rs. Initialization writes for recognized devices require enabled output. A physical report drives each pen update.
2. Parsers decode coordinates, pressure, switches and optional channels. The pipeline converts digitizer lines into physical units, applies the user-selected area, rotation and scaling, then maps movement to the virtual desktop. Optional synchronous filters use only report data, earlier stage outputs, static parameters and elapsed time. There is no independent output timer. No beatmaps, targets, timing cues or simulated replay enter this path.
3. See output.rs and platform.rs. Absolute output uses documented SendInput with MOUSEEVENTF_MOVE, MOUSEEVENTF_ABSOLUTE and MOUSEEVENTF_VIRTUALDESK. Other profiles also support relative mouse movement, physical switch transitions, tip threshold, scroll and Windows Ink via CreateSyntheticPointerDevice and InjectSyntheticPointerInput. System-generated input remains identified as such. Tabbi never relabels it as hardware. Physical release or orderly reader shutdown releases held controls. Abrupt process termination is a separate unqualified case.
4. The Win32 tray can register shortcuts to change profiles or pause. Optional foreground matching and settings lock query the executable name via GetForegroundWindow, GetWindowThreadProcessId and a PROCESS_QUERY_LIMITED_INFORMATION handle with QueryFullProcessImageNameW. Conflict diagnostics enumerate process names. No game memory access, client hooks, game-file changes, process injection, anti-cheat interaction or activity concealment was found in the reviewed paths.
5. The position exercise displays fixed test points within Tabbi with output paused. Capture is bounded. Offline replay decodes data to text. Neither operation plays movements to Windows. Logs are local control events. Manually exported traces may include paths of physical pen movement.

## Extension boundary

Competitive Mode reduces UI preview traffic while output is active. It preserves bindings and the complete filter chain. Extra smoothing, buffering, scheduling and a managed process can increase latency. Version constraints check the API and transport requirements. Explicit per-package trust controls code execution. Neither a catalog entry nor a technical compatibility test certifies compliance with any game.

The named warnings for ScriptRunner, Cycle Keybind and DualActionBinds describe the option to invoke a script, rotate keys or assign multiple actions. Review the selected class, settings and actual behavior. A DLL has the user's permissions and may perform actions outside Tabbi. Process separation limits crashes but grants no security isolation.
