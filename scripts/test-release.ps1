# Verify the generated channel assets locally, without network, drivers or user settings.
param([Parameter(Mandatory)][string]$Destination)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Security.Cryptography.Pkcs
$out=(Resolve-Path -LiteralPath $Destination).Path
$work=[IO.Directory]::CreateDirectory((Join-Path $PSScriptRoot ("../build/verify-"+[guid]::NewGuid().ToString('N')))).FullName
$pin=(Get-FileHash "$out/publisher.cer").Hash
foreach($entry in Get-ChildItem $out -File | Where-Object Extension -notin '.cer','.p7s'){
 $info=[Security.Cryptography.Pkcs.ContentInfo]::new([IO.File]::ReadAllBytes($entry.FullName))
 $sig=[Security.Cryptography.Pkcs.SignedCms]::new($info,$true)
 $sig.Decode([IO.File]::ReadAllBytes("$($entry.FullName).p7s"))
 $sig.CheckSignature($true)
 if($sig.SignerInfos.Count -ne 1 -or $sig.SignerInfos[0].Certificate.GetCertHashString([Security.Cryptography.HashAlgorithmName]::SHA256) -ne $pin){throw "Signing certificate $entry"}
}
foreach($line in Get-Content "$out/SHA256SUMS"){
 if($line -cnotmatch '^([A-F0-9]{64})  ([A-Za-z0-9_.-]+)$' -or (Get-FileHash "$out/$($Matches[2])").Hash -ne $Matches[1]){throw 'SHA256SUMS mismatch'}
}
foreach($flavor in '','-net10'){
 $file="$out/release$flavor.p7m"
 $cms=[Security.Cryptography.Pkcs.SignedCms]::new()
 $cms.Decode([IO.File]::ReadAllBytes($file))
 $cms.CheckSignature($true)
 if($cms.SignerInfos.Count -ne 1 -or $cms.SignerInfos[0].Certificate.GetCertHashString([Security.Cryptography.HashAlgorithmName]::SHA256) -ne $pin){throw 'Signer'}
 if([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($cms.ContentInfo.Content)) -ne (Get-FileHash "$out/update-manifest$flavor.json").Hash){throw 'Manifest content'}
 $manifest=[Text.Encoding]::UTF8.GetString($cms.ContentInfo.Content)|ConvertFrom-Json -AsHashtable
 if($manifest.protocol -ne 1 -or $manifest.target -cne 'win-x64' -or $manifest.channel -notin 'stable','beta'){throw 'Manifest'}
 if($manifest.layout -eq 2){
  if(!$manifest.files.app -or $manifest.files.Count -ne 1){throw 'Legacy client compatibility'}
  foreach($k in $manifest.components.Keys){$manifest.files.Add($k,$manifest.components[$k])}
 }
 foreach($a in $manifest.files.Values){
  if($a.name -cnotmatch '^[A-Za-z0-9][A-Za-z0-9_.-]{1,120}$'){throw 'Name'}
  $asset=Get-Item -LiteralPath "$out/$($a.name)"
  if($asset.Length -ne $a.size -or (Get-FileHash $asset.FullName).Hash -ne $a.sha256){throw 'Digest'}
 }
 $root="$work/app$flavor"
 $cache="$root/data/updates"
 [IO.Compression.ZipFile]::ExtractToDirectory("$out/$($manifest.files.app.name)",$root)
 foreach($exe in 'Tabbi.exe','tabbi-cli.exe','Tabbi.Service.exe'){
  $bytes=[IO.File]::ReadAllBytes("$root/$exe")
  foreach($encoding in [Text.Encoding]::ASCII,[Text.Encoding]::Unicode){
   $text=$encoding.GetString($bytes)
   foreach($path in $HOME,$PWD.Path,$env:CARGO_HOME){
    if($path -and ($text.Contains($path) -or $text.Contains($path.Replace('\','/')))){throw "Local build path in $exe"}
   }
  }
 }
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
  Copy-Item "$out/$($asset.name).p7s" "$cache/$($asset.sha256).package.p7s"
  $q=@{op='apply';component=$part;installed="$major.0.0-beta.1";channel=$manifest.channel;confirm=$true}|ConvertTo-Json -Compress
  $result=$q|& "$root/Tabbi.Service.exe" $root "$root/data"|ConvertFrom-Json|Where-Object result
  if($LASTEXITCODE -or $result.result.installed -ne $part){throw "Signed component $part$flavor"}
 }
 "Embedded publisher and signed payloads verified for $($manifest.files.app.name)"
}
