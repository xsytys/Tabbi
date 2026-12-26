# Credits and provenance

Tabbi is a Windows implementation derived in part from OpenTabletDriver. The Git history here begins with an imported project snapshot. It cannot establish who personally wrote each line or transferred the rights to earlier work. No sole author is inferred from the repository owner, a commit label or the file timestamps.

| Material | Origin and treatment |
|---|---|
| Rust driver, UI and maintenance host | Tabbi project code. LGPL-3.0-only. The implementation uses OTD concepts and formats. |
| Protocol parsers and extension SDK | Rust modules under LGPL-3.0-or-later. Parser layouts adapt OTD reports. See [the comparison method](docs/PROTOCOLS.md). |
| Tablet database | Definitions from the [OpenTabletDriver contributors](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6), retained under LGPL-3.0-or-later. |
| Managed extensions | Four unmodified upstream Windows libraries and [OpenTabletDriver.Plugin 0.6.8.1](https://www.nuget.org/packages/OpenTabletDriver.Plugin/0.6.8.1), credited to InfinityGhost and X9VoiD. The source archive includes both source revisions. |
| Plugin listing | Metadata from the [OTD repository](https://github.com/OpenTabletDriver/Plugin-Repository/tree/b3cb6adb6e3451a42cea86f1e3497a3bd5520065), MIT. Each plugin has its own license. Third-party plugins are downloaded separately. |
| Artwork | The banner and preview reuse Tabbi’s existing [pen mark](ui/tabbi.svg) and [tablet illustration](ui/index.html). No OTD logo is used for Tabbi. |
| Dependencies | Rust and NuGet licenses, Windows runtime, WebView2 redistribution terms, source locations and filter references are detailed in [third-party notices](THIRD_PARTY_NOTICES.md). |

Use of project names identifies compatibility and provenance. Tabbi is maintained separately from OpenTabletDriver and osu!. Neither team is represented as a sponsor.

## Distribution review

Keep the relevant copyright, attribution, modification and license notices, [LGPL v3](LICENSE) and [GPL v3](licenses/GPL-3.0.txt). Retain access to the matching complete source, dependency versions, build instructions and the ability to replace and debug modified LGPL libraries. Distribute the matching source archive alongside individual binary components. See [rebuilding with a modified library](NOTICE.md) and [LGPL section 4](https://www.gnu.org/licenses/lgpl-3.0.en.html#section4).

The project uses the version 3 option of upstream LGPL-3.0-or-later where combined with LGPL-3.0-only code. Permissive dependencies keep their notices. WebView2Loader is distributed separately under Microsoft’s SDK terms. The WebView2 runtime is a system prerequisite. The signed CycloneDX inventory includes build dependencies and the optional runtime, so editions contain different subsets. This review cannot establish ownership of an imported snapshot, trademark clearance or the rights to every third-party extension.
