# Verify the generated channel assets locally, without network, drivers or user settings.
param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Security.Cryptography.Pkcs
$out=(Resolve-Path -LiteralPath $Destination).Path
$work=[IO.Directory]::CreateDirectory((Join-Path $PSScriptRoot ("../build/verify-"+[guid]::NewGuid().ToString('N')))).FullName
$pin=(Get-FileHash "$out/publisher.cer").Hash
foreach($flavor in '','-net10'){
 $file="$out/release$flavor.p7m"
 $cms=[Security.Cryptography.Pkcs.SignedCms]::new()
 $cms.Decode([IO.File]::ReadAllBytes($file))
 $cms.CheckSignature($true)
 if($cms.SignerInfos.Count -ne 1 -or $cms.SignerInfos[0].Certificate.GetCertHashString([Security.Cryptography.HashAlgorithmName]::SHA256) -ne $pin){throw 'Signer'}
 $manifest=[Text.Encoding]::UTF8.GetString($cms.ContentInfo.Content)|ConvertFrom-Json -AsHashtable
 if($manifest.protocol -ne 1 -or $manifest.target -cne 'win-x64' -or $manifest.channel -notin 'stable','beta'){throw 'Manifest'}
 foreach($a in $manifest.files.Values){
  if($a.name -cnotmatch '^[A-Za-z0-9][A-Za-z0-9_.-]{1,120}$'){throw 'Name'}
  $asset=Get-Item -LiteralPath "$out/$($a.name)"
  if($asset.Length -ne $a.size -or (Get-FileHash $asset.FullName).Hash -ne $a.sha256){throw 'Digest'}
 }
 $root="$work/app$flavor"
 $cache="$root/data/updates"
 [IO.Compression.ZipFile]::ExtractToDirectory("$out/$($manifest.files.app.name)",$root)
 if(!(Test-Path "$root/portable.flag")){throw 'Wrong layout'}
 [void][IO.Directory]::CreateDirectory($cache)
 # An invalid user-provided certificate must not override the built-in pin.
 [IO.File]::WriteAllBytes("$root/data/publisher.cer",[byte[]]@(1,2))
 Copy-Item $file "$cache/$($manifest.channel)$flavor.p7m"
 $major=$manifest.version.Split('.')[0]
 if($manifest.version -eq "$major.0.0-beta.1"){continue}
 foreach($part in 'locales','plugins','catalog'){
  $asset=$manifest.files[$part]
  Copy-Item "$out/$($asset.name)" "$cache/$($asset.sha256).package"
  $q=@{op='apply';component=$part;installed="$major.0.0-beta.1";channel=$manifest.channel;confirm=$true}|ConvertTo-Json -Compress
  $result=$q|& "$root/Tabbi.Service.exe" $root "$root/data"|ConvertFrom-Json
  if($LASTEXITCODE -or $result.result.installed -ne $part){throw "Signed component $part$flavor"}
 }
 "Embedded publisher and signed payloads verified for $($manifest.files.app.name)"
}
