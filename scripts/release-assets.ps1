param(
 [Parameter(Mandatory)][Security.Cryptography.X509Certificates.X509Certificate2]$Certificate,
 [Parameter(Mandatory)][string]$Version,
 [Parameter(Mandatory)][long]$Revision,
 [Parameter(Mandatory)][string]$Portable,
 [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference='Stop'
$out=[IO.Directory]::CreateDirectory($Destination).FullName
$work=[IO.Directory]::CreateDirectory((Join-Path $PSScriptRoot ("../build/assets-"+[guid]::NewGuid().ToString('N')))).FullName
$channel=if($Version.Contains('-beta.')){'beta'}else{'stable'}
$files=@{app=(Resolve-Path -LiteralPath $Portable).Path}
$prefix="$out/Tabbi-$Version"
[IO.Compression.ZipFile]::ExtractToDirectory($files.app,"$work/app")
foreach($k in 'core','host'){
 $bin=if($k -eq 'host'){'Tabbi.Service.exe'}else{'tabbi-cli.exe'}
 New-Item "$work/$k/licenses" -ItemType Directory -Force | Out-Null
 Copy-Item "$work/app/$bin" "$work/$k"
 Copy-Item "$work/app/licenses/Tabbi-$k.txt" "$work/$k/licenses"
 $files[$k]="$prefix-$k.zip"
 [IO.Compression.ZipFile]::CreateFromDirectory("$work/$k",$files[$k])
}
$files.plugins="$prefix-plugins.json"
Copy-Item ui/official.json $files.plugins
$langs=@{}
foreach($lang in Get-ChildItem ui/locales/*.json){
 $dict=Get-Content $lang.FullName -Raw|ConvertFrom-Json -AsHashtable
 foreach($k in @($dict.Keys)){if($dict[$k] -match '[<>"&]'){$dict.Remove($k)}}
 $langs[$lang.BaseName]=$dict
}
$files.locales="$prefix-locales.json"
$langs|ConvertTo-Json -Depth 4 -Compress|Set-Content $files.locales -Encoding utf8NoBOM
# Preserve device-specific initialization exclusively in the built-in catalog.
$models=foreach($item in Get-ChildItem devices -Recurse -Filter *.json -File | Sort-Object FullName){
 $m=Get-Content $item.FullName -Raw|ConvertFrom-Json -AsHashtable
 $ids=@($m.DigitizerIdentifiers)+@($m.AuxiliaryDeviceIdentifiers)
 if(!($ids|Where-Object {$_ -and (!$_.InputReportLength -or $_.FeatureInitReport -or $_.OutputInitReport -or $_.InitializationStrings)})){$m}
}
if(!$models.Count){throw 'No read-only models'}
@{format='Tabbi.catalog.1';revision=$Revision;models=@($models)}|ConvertTo-Json -Depth 35 -Compress|Set-Content "$work/catalog.json" -Encoding utf8NoBOM
$files.catalog="$prefix-catalog.p7m"
& "$PSScriptRoot/sign-catalog.ps1" -Certificate $Certificate -Json "$work/catalog.json" -Destination $files.catalog
if(!(Test-Path "$work/app/portable.flag")){throw 'Expected portable payload'}
New-Item "$work/app/data" -ItemType Directory -Force|Out-Null
[IO.File]::WriteAllBytes("$work/app/data/publisher.cer",$Certificate.RawData)
$result=& "$work/app/tabbi-cli.exe" catalog-install $files.catalog
if($LASTEXITCODE -or $result -ne "$Revision"){throw 'Catalog validation'}
$notes=((Get-Content CHANGELOG.md -Raw) -split '(?m)^# ',3)[1].Trim() -replace '\A[^\r\n]+', $Version
& "$PSScriptRoot/release-manifest.ps1" -Certificate $Certificate -Version $Version -Revision $Revision -Notes $notes -Channel $channel -Assets $files -Split -Output "$out/release.p7m"
$netZip="$prefix-Portable-Net10-x64.zip"
if(Test-Path $netZip){
 $files.app=$netZip
 $files.host="$prefix-host-net10.zip"
 [IO.Compression.ZipFile]::ExtractToDirectory($netZip,"$work/net")
 Copy-Item "$work/net/Tabbi.Service.exe" "$work/host" -Force
 Copy-Item "$work/net/licenses/Tabbi-host.txt" "$work/host/licenses" -Force
 [IO.Compression.ZipFile]::CreateFromDirectory("$work/host",$files.host)
 & "$PSScriptRoot/release-manifest.ps1" -Certificate $Certificate -Version $Version -Revision $Revision -Notes $notes -Channel $channel -Assets $files -Split -Output "$out/release-net10.p7m"
}
[IO.File]::WriteAllBytes("$out/publisher.cer",$Certificate.RawData)
Copy-Item "$out/release.json" "$out/update-manifest.json"
Copy-Item "$out/release.p7m" "$out/update-manifest.p7m"
Copy-Item "$out/release-net10.json" "$out/update-manifest-net10.json"
Copy-Item "$work/app/Tabbi-source.zip" "$prefix-Source.zip"
Copy-Item CHANGELOG.md $out
& "$PSScriptRoot/sbom.ps1" -Version $Version -Destination "$out/Tabbi.cdx.json"
function Add-TabbiSignature([string]$path){
 & "$PSScriptRoot/sign-catalog.ps1" -Certificate $Certificate -Json $path -Destination "$path.p7s" -Detached
}
foreach($entry in @(Get-ChildItem $out -File | Where-Object Extension -notin '.cer','.p7s')){
 Add-TabbiSignature $entry.FullName
}
Get-ChildItem $out -File | Sort-Object Name | ForEach-Object {
 (Get-FileHash -LiteralPath $_.FullName).Hash+'  '+$_.Name
} | Set-Content "$out/SHA256SUMS" -Encoding ascii
Copy-Item "$out/SHA256SUMS" "$out/SHA256SUMS.txt"
Add-TabbiSignature "$out/SHA256SUMS"
Add-TabbiSignature "$out/SHA256SUMS.txt"
Write-Output "Validated $($models.Count) read-only models and signed $channel $Version"
