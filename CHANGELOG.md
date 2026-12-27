# 1.0.1-beta.2

- Choose automatic GitHub checks and catalog sync during setup. Neither automatic request runs before setup is saved. The catalog falls back to its last valid or bundled copy when a cache is damaged.
- Failed checks no longer delay the next launch by a day. Update notices follow the saved repository and channel. Filter and language packs refresh without restarting the app.
- A stale import preview cannot overwrite newer settings. File reads have explicit limits, and backups use the same bytes that passed validation.
- Reduced IPC work per poll and removed duplicate auxiliary device serialization. Pen mapping and the on-wire framing stay unchanged.
- Match auxiliary controls to the correct pen by Windows device container when identical tablets are present. Skip ambiguous matches. Retry a failed final button release once.
- Preview a minimal diagnostic report in ten languages. Sending is disabled in this build.
- Updated the base64 codec, Windows bindings and compatible .NET 10 dependencies. Strengthened checks on imported content and package extraction.
- Choose Setup or a Portable ZIP directly from the download table. Earlier clients can still fetch a signed full update.
- Fixed recovery when explicitly rolling back to the original 1.0.0 preview. Serialized update preparation and added checks for conflicting releases, damaged files and redirected folders.
- Strengthened plugin consent, local IPC and WebView2 isolation. Diagnostics omit identifying device and profile fields.
- Preserved pen mapping, filter settings and the Windows x64 plugin API. Physical tablet and Windows 11 qualification are pending.

# 1.0.1-beta.1

* Review release notes in Settings, postpone a notification or skip a specific version. Manual checks still show available packages.
* Verify each download twice using its SHA-256 and detached CMS signature. Reject the wrong runtime, low disk space and stale manifests.
* Check the new window and driver connection after restart. Recover the previous build and protected settings if startup fails.
* Fix an inherited pipe that could block a restart. Add signed checksums, source archives and a CycloneDX inventory to release builds.

# 1.0.0 (source tag)

* Competitive mode preserves filters, original DLLs, bindings and settings. Existing customized motion profiles migrate without losing their mappings.
* Added signed Stable and Beta update channels, separate Rust and OTD host packages, installation confirmation, revision checks and recovery.
* Removed the unused Windows Desktop runtime dependency. Added a smaller Portable Net10 edition for machines with .NET 10 x64.
* Added upstream library source and a dependency inventory. See PLUGIN_COMPATIBILITY.md for remaining limitations.

# 0.5.0 preview

- Keep filter settings on mode changes. Reject incompatible changes before modifying the profile.
- Add offline catalog, search, typed controls, explicit enable and ordering, side-by-side upgrades and uninstall.
- Batch managed pipe reads and writes. Preserve fractional positions and additional pen fields across the bridge. See [per-version results](PLUGIN_COMPATIBILITY.md).

# 0.4.0 preview

* Added optional original OTD Plugin API hosting, per-package trust and version selection outside competitive profiles. Compatibility remains partial.
* Added signed Stable and Beta update handling, independent data packs, rollback, protected extension settings and safe daemon recovery.
* Added three UI levels, vendor range conversion, timing breakdown, tablet coverage, input continuity, offline stress testing and version comparison.

# 0.3.1 preview

* Separated pen and HID rates, hover, contact, lift, other reports, rejection reasons and pauses. Missing data stays unknown.
* Preserved session totals and filter timings beyond the last 512 samples. Manual stop drains pending samples. JSON schema 2 adds parser, device limits, report headers and native position.
* Moved analytics snapshots off the producer lock. Bounded raw capture now uses the requested time range and checks the selected model on retrieval.

# 0.3.0 preview

* Added the cached OTD registry and per-profile native filter adapters, localized controls, an opt-in assistant and A/B comparisons.
* Added center-based editing with handles, zoom, display rotation and Wacom conversion. Imported OTD profiles keep their original scale.
* Added bounded asynchronous control logs, a searchable viewer and installed file verification. See [review notes](docs/INPUT.md).

# 0.2.0 preview

* Added optional live HID and processing distributions, plots, per-filter timings, noise and target tests, raw hover distance and JSON export.
* Added the area converter, centered 4∶3, temporary A/B slots, saved areas, display rebasing, history, profile copying and TB1 sharing.
* Added timed smoothing, radial Anti-Chatter, hover/contact scoping, bypass and settings adapters for Hawku and Devocub.
* Released WebView2 on close. Added optional global shortcuts, foreground lock, driver warnings, suspend handling, signed offline catalog and Portable update tools. No publisher signature is present in this preview.

# 0.1.1 preview

* Added osu! / Competitive Mode and an opt-in switch for existing profiles in ten languages. Existing areas, selections and manual filters carry over.
* Reduced per-report overhead, made stop event-driven, preserved unaffected readers during discovery and limited status replies to changed settings. See [measurements](docs/PERFORMANCE.md).
* Fixed small-area edge rejection and concurrent shared button ordering. Setup checks locked executables and refuses to overwrite a Portable directory.

# 0.1.0 preview

First Windows x64 build. Rust HID reader, 361 embedded OTD configurations, protocol decoders, coordinate mapping, mouse and synthetic pen backends, independent daemon, CLI, localized GUI, tray, JSON migration, versioned data-only filter SDK, bounded tracing and offline replay. Includes portable and per-user setup packaging. See FEATURE_PARITY.md before treating a feature or tablet as supported.
