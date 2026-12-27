# Source allowlist. Include everything needed to rebuild the shipped binaries.
param([Parameter(Mandatory)][string]$Payload,[Parameter(Mandatory)][string]$Source)
$ErrorActionPreference='Stop'
$root=(Get-Location).Path
$base=Join-Path (Split-Path $Payload) 'public'
$allowed=@('.rs','.cs','.csproj','.sln','.props','.toml','.json','.js','.html','.css','.ico','.svg','.md','.lock','.txt','.ps1','.nsi','.cjs','.png','.yml','')
$files=@(Get-ChildItem crates,ui,devices,docs,licenses,examples,third-party -Recurse -File)
$files+=@(Get-Item .github/workflows/windows.yml,.github/actions/windows/action.yml,global.json,Tabbi.sln,receiver/*.cs,receiver/*.csproj,receiver/packages.lock.json,CREDITS.md,CODE_OF_CONDUCT.md,SUPPORT.md,deny.toml,rustfmt.toml,scripts/*.cjs,THIRD_PARTY_NOTICES.md,service/*.cs,service/*.csproj,service/packages.lock.json,scripts/*.ps1,tests/managed/*.cs,tests/managed/*.csproj,tests/managed/*.json,tests/browser/package*.json,PLUGIN_COMPATIBILITY.md,scripts/Tabbi.nsi,Cargo.toml,Cargo.lock,dev.ps1,LICENSE,NOTICE.md,README.md,README.ru.md,FEATURE_PARITY.md,ARCHITECTURE.md,SECURITY.md,PRIVACY.md,COMPATIBILITY.md,MIGRATION.md,CONTRIBUTING.md,ROADMAP.md,CHANGELOG.md)
foreach($file in $files){
 $name=[IO.Path]::GetRelativePath($root,$file.FullName)
 if($name -match '(^|[\\/])(\.\.|\.env.*|bin[\\/]Release|obj|target|private|internal|settings\.json|credentials.*|secrets.*|auth\.json|\.git)([\\/]|$)' -or
    $file.Extension -notin $allowed -or (!$file.Extension -and $file.Name -ne 'LICENSE') -or
    $file.Attributes -band [IO.FileAttributes]::ReparsePoint -or $file.Length -gt 5MB){throw "Unexpected source entry $name"}
 if($file.Extension -notin '.ico','.png' -and [IO.File]::ReadAllText($file.FullName) -cmatch '-----BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY-----[ \r\n]+[A-Za-z0-9+/]{20}|gh[pousr]_[a-zA-Z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,}|AKIA[A-Z0-9]{16}'){throw "Potential secret in $name"}
 $to=Join-Path $base $name
 [IO.Directory]::CreateDirectory((Split-Path $to))|Out-Null
 Copy-Item -LiteralPath $file.FullName -Destination $to
}
$sourceRev='f3927ac11146cb7dd5c3b43277d5d1e33e36f6d6'
$upstream=Join-Path $base OpenTabletDriver-0.6.8.1-source.zip
if(Test-Path .tools/otd/.git){
 git -C .tools/otd archive --format=zip --prefix=OpenTabletDriver-0.6.8.1/ -o $upstream $sourceRev
 if($LASTEXITCODE){throw 'OTD source archive'}
}elseif(Test-Path OpenTabletDriver-0.6.8.1-source.zip){
 Copy-Item OpenTabletDriver-0.6.8.1-source.zip $upstream
}else{throw 'Check out upstream source from CONTRIBUTING.md'}
[IO.Compression.ZipFile]::CreateFromDirectory($base,$Source)
$nuget=if($env:NUGET_PACKAGES){$env:NUGET_PACKAGES}else{Join-Path $HOME .nuget/packages}
$runtime=(Get-Content service/obj/project.assets.json -Raw|ConvertFrom-Json -AsHashtable).project.frameworks.Values |ForEach-Object {$_.downloadDependencies}|Where-Object {$_.name -eq 'Microsoft.NETCore.App.Runtime.win-x64'}|Select-Object -First 1
if(!$runtime){throw 'Runtime manifest'}
$version=$runtime.version.TrimStart('[').Split(',')[0]
$components=@("microsoft.netcore.app.runtime.win-x64/$version")
$lock=(Get-Content service/packages.lock.json -Raw|ConvertFrom-Json -AsHashtable).dependencies.Values
foreach($graph in $lock){
 foreach($pkg in $graph.Keys){
  if($pkg -notin 'HidSharpCore','JetBrains.Annotations','MessagePack','MessagePack.Annotations','Microsoft.Extensions.DependencyInjection','Microsoft.Extensions.DependencyInjection.Abstractions','Microsoft.NET.ILLink.Tasks','Microsoft.NET.StringTools','Microsoft.VisualStudio.Threading.Only','Microsoft.VisualStudio.Validation','Nerdbank.MessagePack','Nerdbank.Streams','Newtonsoft.Json','Octokit','OpenTabletDriver.Plugin','PolyType','SharpZipLib','StreamJsonRpc','System.ComponentModel.Annotations','System.Security.Cryptography.Pkcs','System.Security.Cryptography.ProtectedData'){throw "Unreviewed dependency $pkg"}
  $components+="$($pkg.ToLowerInvariant())/$($graph[$pkg].resolved)"
 }
}
foreach($item in $components|Sort-Object -Unique){
 $pkg=Join-Path $nuget $item
 $meta=[xml](Get-Content "$pkg/*.nuspec" -Raw)
 if($item -ne 'hidsharpcore/1.3.0' -and $meta.package.metadata.license.InnerText -notin 'MIT','LGPL-3.0-or-later'){throw "License $item"}
 foreach($f in Get-ChildItem "$pkg/*" -Include 'LICENSE.*','THIRD-PARTY-NOTICES.TXT' -File){
  Copy-Item -LiteralPath $f.FullName -Destination "$Payload/licenses/$($item.Replace('/','-'))-$($f.BaseName).txt"
 }
}
foreach($entry in Get-ChildItem $Payload -File -Recurse){
 $name=[IO.Path]::GetRelativePath($Payload,$entry.FullName)
 if($name -notmatch '^(Tabbi(\.Service)?\.exe|tabbi-cli\.exe|Tabbi-source\.zip|WebView2Loader\.dll|LICENSE|NOTICE\.md|README(\.ru)?\.md|licenses[\\/][a-z0-9._+-]+\.txt)$'){throw "Unexpected payload $name"}
}
