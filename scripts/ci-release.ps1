# Protected runner only. Keep the signing identity out of child processes.
param([Parameter(Mandatory)][string]$Tag,[Parameter(Mandatory)][long]$Revision)
$ErrorActionPreference='Stop'
$v=(Select-String '^version = "([^"]+)"' crates/driver/Cargo.toml).Matches.Groups[1].Value
if($Tag -cne "v$v" -or $Tag -cnotmatch '^v\d+\.\d+\.\d+(-beta\.[1-9]\d*)?$'){throw 'Tag mismatch'}
if(!$env:TABBI_UPDATE_PFX_BASE64 -or !$env:TABBI_UPDATE_PASSWORD){throw 'Missing update signing secrets'}
$cert=[Security.Cryptography.X509Certificates.X509Certificate2]::new(
 [Convert]::FromBase64String($env:TABBI_UPDATE_PFX_BASE64),$env:TABBI_UPDATE_PASSWORD,
 [Security.Cryptography.X509Certificates.X509KeyStorageFlags]::EphemeralKeySet)
$env:TABBI_UPDATE_PASSWORD=$null
$env:TABBI_UPDATE_PFX_BASE64=$null
try{
 . "$PSScriptRoot/../dev.ps1"
 if(!$cert.HasPrivateKey -or $cert.NotBefore -gt (Get-Date) -or $cert.NotAfter -le (Get-Date)){throw 'Signing identity'}
 [void][IO.Directory]::CreateDirectory("$PWD/build")
 [IO.File]::WriteAllBytes("$PWD/build/publisher.cer",$cert.RawData)
 & "$PSScriptRoot/host.ps1"
 & "$PSScriptRoot/package.ps1" -UpdateCertificate $cert
 if(Test-Path "$PWD/build/publish"){throw 'Use a fresh release output directory'}
 $out=[IO.Directory]::CreateDirectory("$PWD/build/publish").FullName
 Copy-Item "dist/Tabbi-$v-Portable-x64.zip","dist/Tabbi-$v-Portable-Net10-x64.zip","dist/Tabbi-$v-Setup-x64.exe" $out
 & "$PSScriptRoot/release-assets.ps1" -Certificate $cert -Version $v -Revision $Revision -Portable "$out/Tabbi-$v-Portable-x64.zip" -Destination $out
}finally{$cert.Dispose()}
& "$PSScriptRoot/test-release.ps1" -Destination $out
