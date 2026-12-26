param([Parameter(Mandatory)][string]$Folder,[Parameter(Mandatory)][string]$Output)
$ErrorActionPreference='Stop'
$manifest=Get-Content "$Folder/update-manifest.json" -Raw|ConvertFrom-Json
$v=$manifest.version
if($v -cnotmatch '^\d+\.\d+\.\d+(-beta\.[1-9]\d*)?$'){throw 'Version'}
$base="https://github.com/xsytys/Tabbi/releases/download/v$v"
$name="Tabbi-$v"
$notes=@(
 "## Tabbi $v · Windows 10 and 11 x64"
 ""
 "A pen tablet driver for drawing, osu! and multiple displays. This is a $($manifest.channel) build."
 ""
 "**[Windows installer]($base/$name-Setup-x64.exe)** · [Portable ZIP]($base/$name-Portable-x64.zip) · [Portable for .NET 10]($base/$name-Portable-Net10-x64.zip)"
 ""
 "Setup installs for your account. For Portable, extract the entire ZIP into a writable folder. Only Net10 requires a separate .NET 10 x64 runtime. All editions need Microsoft Edge WebView2. Start with output paused and check the mapping before enabling the pen."
 ""
 "## Changes"
 ""
 ($manifest.notes -replace '\A[^\r\n]+[\r\n]+','')
 ""
 "## Upgrading and compatibility"
 ""
 "Back up your profiles first. In a release with a trusted publisher, select the $($manifest.channel) channel in Settings, save, check, download the application and confirm installation with output paused. For an older unsigned preview, exit Tabbi and use Setup or extract Portable into a fresh folder and bring over your data folder. Never install Setup over Portable."
 ""
 "**Breaking change for publishers.** Every update asset now needs its detached CMS signature. Net10 has its own manifest. Existing profile settings are retained."
 ""
 "**Known limitations.** Hardware qualification and Windows 11 testing remain open. Catalog coverage varies by extension. See [the compatibility matrix](https://github.com/xsytys/Tabbi/blob/v$v/PLUGIN_COMPATIBILITY.md). No osu! endorsement is implied."
 ""
 "## Verification and source"
 ""
 "[SHA256SUMS]($base/SHA256SUMS) · [Signature]($base/SHA256SUMS.p7s) · [CycloneDX inventory]($base/Tabbi.cdx.json) · [Corresponding source including OTD]($base/$name-Source.zip)"
 ""
 "The EXEs have no Windows Authenticode signature. The updater checks CMS signatures with its embedded certificate. Tabbi uses LGPL-3.0-only for the app. OTD code and definitions retain LGPL-3.0-or-later. See LICENSE, NOTICE.md and THIRD_PARTY_NOTICES.md in the source archive."
 ""
 "### SHA-256"
 ""
)
foreach($file in Get-ChildItem "$Folder/$name-*-x64.*" -File|Where-Object Extension -in '.exe','.zip'){
 $notes+='    '+(Get-FileHash $file.FullName).Hash+'  '+$file.Name
}
$notes|Set-Content -LiteralPath $Output -Encoding utf8NoBOM
