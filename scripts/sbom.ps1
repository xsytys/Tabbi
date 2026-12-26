# CycloneDX inventory of the Windows build inputs, including build-only dependencies.
param([Parameter(Mandatory)][string]$Version,[Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference='Stop'
$metadata=cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-gnu | ConvertFrom-Json
if($LASTEXITCODE){throw 'Cargo inventory'}
$items=[ordered]@{}
function Add-TabbiComponent($source,$name,$ver,$license,$algorithm,$hash){
 $id="pkg:$source/$name@$ver"
 if($items.Contains($id)){return}
 $part=[ordered]@{type='library';'bom-ref'=$id;name=$name;version=$ver;purl=$id}
 if($license){$part.licenses=@(@{expression=$license})}
 if($hash){$part.hashes=@(@{alg=$algorithm;content=$hash.ToLowerInvariant()})}
 $items[$id]=$part
}
$lock=Get-Content Cargo.lock -Raw
foreach($pkg in $metadata.packages){
 $sha=$null
 if($pkg.source){
  $pattern='(?m)^name = "'+[regex]::Escape($pkg.name)+'"\r?\nversion = "'+[regex]::Escape($pkg.version)+'"\r?\nsource = "[^"]+"\r?\nchecksum = "([a-f0-9]{64})"'
  if($lock -notmatch $pattern){throw "Missing checksum for $($pkg.name)"}
  $sha=$Matches[1]
 }
 $type=if($pkg.source){'cargo'}else{'generic'}
 Add-TabbiComponent $type $pkg.name $pkg.version $pkg.license 'SHA-256' $sha
}
$graph=(Get-Content service/packages.lock.json -Raw|ConvertFrom-Json -AsHashtable).dependencies
foreach($deps in $graph.Values){
 foreach($name in $deps.Keys){
  $p=$deps[$name]
  $license=switch($name){'OpenTabletDriver.Plugin'{'LGPL-3.0-or-later'} 'HidSharpCore'{'Apache-2.0'} default{'MIT'}}
  $hash=[Convert]::ToHexString([Convert]::FromBase64String($p.contentHash))
  Add-TabbiComponent 'nuget' $name $p.resolved $license 'SHA-512' $hash
 }
}
$runtime=(Get-Content service/obj/project.assets.json -Raw|ConvertFrom-Json -AsHashtable).project.frameworks.Values | ForEach-Object {$_.downloadDependencies}|Where-Object {$_.name -eq 'Microsoft.NETCore.App.Runtime.win-x64'}|Select-Object -First 1
Add-TabbiComponent 'nuget' $runtime.name ($runtime.version.TrimStart('[').Split(',')[0]) 'MIT' $null $null
Add-TabbiComponent 'generic' 'OpenTabletDriver-win-x64' '0.6.8.1' 'LGPL-3.0-or-later' 'SHA-256' (Get-FileHash build/parity/otd.zip).Hash
Add-TabbiComponent 'generic' 'WebView2Loader.dll' '1.0.3800.47' $null 'SHA-256' '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'
Add-TabbiComponent 'generic' 'OTD-Plugin-Repository' 'b3cb6adb6e3451a42cea86f1e3497a3bd5520065' 'MIT' $null $null
Add-TabbiComponent 'generic' 'Tabbi.Service' $Version 'LGPL-3.0-only' $null $null
$doc=[ordered]@{bomFormat='CycloneDX';specVersion='1.5';version=1;metadata=@{component=@{type='application';name='Tabbi';version=$Version}};components=@($items.Values|Sort-Object purl)}
$doc|ConvertTo-Json -Depth 12|Set-Content -LiteralPath $Destination -Encoding utf8NoBOM
