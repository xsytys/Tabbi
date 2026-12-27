# Third-party notices for Tabbi 1.0.1-beta.2

Tabbi is an independent project. OpenTabletDriver and its plugins remain the work of their respective authors. No endorsement is implied. Copyright and license terms for bundled components remain in effect. See [NOTICE.md](NOTICE.md), [LGPL v3](LICENSE) and [GPL v3](licenses/GPL-3.0.txt).

## OpenTabletDriver

* The device definitions under devices, the report layouts adapted to Rust and the original OpenTabletDriver, Configurations, Desktop and Native assemblies are based on [OpenTabletDriver v0.6.8.1](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6) by the OpenTabletDriver contributors. [Upstream license declaration](https://github.com/OpenTabletDriver/OpenTabletDriver/blob/v0.6.8.1/Directory.Build.props) is LGPL-3.0-or-later. The distribution includes that source at OpenTabletDriver-0.6.8.1-source.zip inside Tabbi-source.zip. The parser port changes bounds checks, report representation and integration with the Tabbi pipeline.
* [OpenTabletDriver.Plugin 0.6.8.1](https://www.nuget.org/packages/OpenTabletDriver.Plugin/0.6.8.1) identifies a separate [source revision](https://github.com/OpenTabletDriver/OpenTabletDriver/tree/e5f2eeff9813ef7d9fcf2580c3d7bc6f24317b3b). See third-party/otd-plugin including the upstream license. Tabbi redirects ten relative README links to that revision because those upstream documents are outside this source subset. Attribution to InfinityGhost, X9VoiD and contributors.
* Metadata, download URLs and hashes come from the [OTD Plugin Repository](https://github.com/OpenTabletDriver/Plugin-Repository/tree/b3cb6adb6e3451a42cea86f1e3497a3bd5520065) under [MIT](licenses/OTD-Plugin-Repository-MIT.txt). The catalog includes version and test annotations by Tabbi. Original plugin packages are downloaded separately. Each retains its own terms. Inclusion in the catalog grants no blanket redistribution rights.
* Rebuilding with modified libraries is permitted. Extract the upstream source, rebuild the corresponding Windows assemblies and replace the four files under build/parity after running scripts/otd-runtime.ps1. For a modified Plugin API use a local reference in service/Tabbi.Service.csproj, refresh the NuGet lock and publish both variants as shown in scripts/host.ps1, skipping the initial upstream extraction for modified assemblies. Regenerate the SHA256 files and rebuild the Rust workspace. No publisher key is required. Modification for personal use and reverse engineering to debug library modifications are permitted under the applicable license.

## Windows and .NET

WebView2Loader.dll 1.0.3800.47 is a Microsoft WebView2 SDK redistributable. See [SDK terms](licenses/WebView2-SDK.txt) and [notices](licenses/WebView2-NOTICE.txt). The Evergreen Runtime is installed separately. The Rust wrapper license is in [webview2-rs.txt](licenses/webview2-rs.txt). The standard package contains Microsoft.NETCore.App.Runtime.win-x64 10.0.16, MIT, © Microsoft Corporation, plus its bundled third-party notices. The Net10 variant relies on the system runtime. See the licenses directory in each package. HIDSharpCore includes [Apache 2.0](licenses/HIDSharpCore-LICENSE.txt) and [NOTICE](licenses/HIDSharpCore-NOTICE.txt).

| NuGet package or build dependency | License | Upstream notice or authors |
|---|---|---|
| HidSharpCore 1.3.0 | Apache-2.0 | Copyright 2010-2019 James Bellinger |
| JetBrains.Annotations 2026.2.0 | MIT | Copyright (c) 2016-2025 JetBrains s.r.o. |
| MessagePack 2.5.307 | MIT | © Yoshifumi Kawai and contributors. All rights reserved. |
| MessagePack.Annotations 2.5.307 | MIT | © Yoshifumi Kawai and contributors. All rights reserved. |
| Microsoft.Extensions.DependencyInjection 10.0.1 | MIT | © Microsoft Corporation. All rights reserved. |
| Microsoft.Extensions.DependencyInjection.Abstractions 10.0.1 | MIT | © Microsoft Corporation. All rights reserved. |
| Microsoft.NET.ILLink.Tasks 10.0.16 | MIT | © Microsoft Corporation. All rights reserved. |
| Microsoft.NET.StringTools 17.6.3 | MIT | © Microsoft Corporation. All rights reserved. |
| Microsoft.VisualStudio.Threading.Only 18.7.23 | MIT | © Microsoft Corporation. All rights reserved. |
| Microsoft.VisualStudio.Validation 17.13.22 | MIT | © Microsoft Corporation. All rights reserved. |
| Nerdbank.MessagePack 1.3.88 | MIT | © Andrew Arnott. All rights reserved. |
| Nerdbank.Streams 2.13.16 | MIT | © Andrew Arnott. All rights reserved. |
| Newtonsoft.Json 13.0.4 | MIT | Copyright © James Newton-King 2008 |
| Octokit 14.0.0 | MIT | Copyright GitHub 2017 |
| OpenTabletDriver.Plugin 0.6.8.1 | LGPL-3.0-or-later | InfinityGhost,X9VoiD |
| PolyType 1.4.1 | MIT | Eirik Tsarpalis, 2024 |
| SharpZipLib 1.4.2 | MIT | Copyright © 2000-2022 SharpZipLib Contributors |
| StreamJsonRpc 2.26.150 | MIT | © Microsoft Corporation. All rights reserved. |
| System.ComponentModel.Annotations 5.0.0 | MIT | © Microsoft Corporation. All rights reserved. |
| System.Security.Cryptography.Pkcs 10.0.16 | MIT | © Microsoft Corporation. All rights reserved. |
| System.Security.Cryptography.ProtectedData 10.0.16 | MIT | © Microsoft Corporation. All rights reserved. |

The following MIT terms accompany the MIT components named above, with copyright notices as listed. The package-specific texts and third-party notices supplied by the packages are included with the binaries.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.

## Rust dependencies

Versions include proc macros and build-time tools. Each license text from the locked packages is copied into licenses by scripts/package.ps1. The WebView2 wrapper crates share the wrapper license. Where dual licensing is offered, the MIT option is used alongside any additional required notice.

| Package | Version | Upstream license expression |
|---|---|---|
| aho-corasick | 1.1.5 | Unlicense OR MIT |
| base64 | 0.22.1 | MIT OR Apache-2.0 |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| memchr | 2.8.4 | Unlicense OR MIT |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| regex | 1.13.2 | MIT OR Apache-2.0 |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| syn | 2.0.119 | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| thiserror | 2.0.24 | MIT OR Apache-2.0 |
| thiserror-impl | 2.0.24 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| webview2-com | 0.39.1 | MIT |
| webview2-com-macros | 0.8.1 | MIT |
| webview2-com-sys | 0.39.1 | MIT |
| windows | 0.62.2 | MIT OR Apache-2.0 |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 |
| windows-core | 0.62.2 | MIT OR Apache-2.0 |
| windows-future | 0.3.2 | MIT OR Apache-2.0 |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 |
| windows-link | 0.2.1 | MIT OR Apache-2.0 |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 |
| windows-result | 0.4.1 | MIT OR Apache-2.0 |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 |
| zmij | 1.0.23 | MIT |
