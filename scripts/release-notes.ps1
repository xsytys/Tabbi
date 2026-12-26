param([Parameter(Mandatory)][string]$Folder,[Parameter(Mandatory)][string]$Output)
$ErrorActionPreference='Stop'
$manifest=Get-Content "$Folder/update-manifest.json" -Raw |ConvertFrom-Json
$v=$manifest.version
if($v -cnotmatch '^\d+\.\d+\.\d+(-beta\.[1-9]\d*)?$' -or $manifest.channel -notin 'beta','stable'){throw 'Version'}
$base="https://github.com/xsytys/Tabbi/releases/download/v$v"
$name="Tabbi-$v"
$kind=if($manifest.channel -eq 'beta'){'Beta'}else{'Stable'}
$tech="https://github.com/xsytys/Tabbi/releases/download/tabbi-$($manifest.channel)"
$notes=@(
 "## Tabbi $v · $kind · Windows 10 and 11 x64"
 ""
 "**[Download Tabbi for Windows]($base/$name-Setup-x64.exe)**"
 ""
 "Choose one download. Setup installs for your account. All editions need Microsoft Edge WebView2."
 ""
 "| Download | When to use it | Size |"
 "| --- | --- | ---: |"
)
foreach($entry in @(
 @('Windows Installer','Setup-x64.exe','Recommended. Run the installer and open Tabbi.'),
 @('Portable','Portable-x64.zip','Extract the entire ZIP into a writable folder and run Tabbi.exe.'),
 @('Portable .NET 10','Portable-Net10-x64.zip','Smallest ZIP. Requires the .NET 10 x64 runtime already installed.')
)){
 $file=Get-Item "$Folder/$name-$($entry[1])"
 $notes+="| [$($entry[0])]($base/$($file.Name)) | $($entry[2]) | $([math]::Round($file.Length/1MB,1)) MiB |"
}
$notes+=@(
 ""
 "Keep pen output paused until you have checked your monitor, area and bindings. You can ignore the .p7s files. Tabbi downloads them automatically during an update."
 ""
 "## Changes and fixes"
 ""
 ($manifest.notes -replace '\A[^\r\n]+[\r\n]+','')
 ""
 "[Full changelog](https://github.com/xsytys/Tabbi/blob/v$v/CHANGELOG.md)"
 ""
 "## Updating"
 ""
 "Back up your profiles. In Settings, save the $kind channel, check for updates, choose Application and confirm with output paused. If your preview has no trusted publisher, exit Tabbi first and use Setup or a fresh Portable folder. Never install Setup over Portable."
 ""
 "## Known limitations"
 ""
 "Physical tablet and Windows 11 qualification are pending. Plugin coverage varies. Check the [compatibility matrix](https://github.com/xsytys/Tabbi/blob/v$v/PLUGIN_COMPATIBILITY.md). No osu! endorsement is implied."
 ""
 "## Verification and source"
 ""
 "[Verification ZIP]($tech/$name-Verification.zip) includes the signed checksums, CMS manifests, installer signature and CycloneDX inventory. [Corresponding source including OTD]($tech/$name-Source.zip) includes the license notices. Tabbi uses LGPL-3.0-only. OTD retains LGPL-3.0-or-later."
 ""
 "The EXEs lack Windows Authenticode signatures. The updater verifies CMS signatures with its embedded certificate. For a manual download compare the SHA-256 below and verify GitHub artifact provenance."
 ""
 "### SHA-256"
 ""
)
foreach($file in Get-ChildItem "$Folder/$name-*-x64.*" -File|Where-Object Extension -in '.exe','.zip'){
 $notes+='    '+(Get-FileHash $file.FullName).Hash+'  '+$file.Name
}
$notes|Set-Content -LiteralPath $Output -Encoding utf8NoBOM
