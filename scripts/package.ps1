param([switch]$SkipBuild,[switch]$SkipSmoke,[string]$SigningThumbprint,[uri]$TimestampServer,[Security.Cryptography.X509Certificates.X509Certificate2]$UpdateCertificate)
function New-TabbiZip([string]$Source,[string]$OutputPath) {
 $tmp=$OutputPath+'.'+[guid]::NewGuid().ToString('N')
 try {
  [IO.Compression.ZipFile]::CreateFromDirectory($Source,$tmp,[IO.Compression.CompressionLevel]::SmallestSize,$false)
  [IO.File]::Move($tmp,$OutputPath,$true)
 } finally { [IO.File]::Delete($tmp) }
}
function Set-TabbiSignature([string]$Path) {
 if(!$SigningThumbprint){return}
 & signtool.exe sign /sha1 $SigningThumbprint /fd SHA256 /tr $TimestampServer.AbsoluteUri /td SHA256 $Path
 if($LASTEXITCODE){throw "Signing failed $Path"}
 & signtool.exe verify /pa /v $Path
 if($LASTEXITCODE){throw "Signature verification failed $Path"}
}
$ErrorActionPreference='Stop'
Set-Location (Split-Path $PSScriptRoot)
. ./dev.ps1
if($SigningThumbprint){
 if($SigningThumbprint -notmatch '^[0-9a-f]{40}$' -or $TimestampServer.Scheme -ne 'https'){throw 'Use a certificate thumbprint and an HTTPS timestamp URL'}
 $cert=Get-Item -LiteralPath "Cert:\CurrentUser\My\$SigningThumbprint"
 if(!$cert.HasPrivateKey){throw 'Missing signing key'}
}
if(-not $SkipBuild){
 $savedFlags=$env:CARGO_ENCODED_RUSTFLAGS
 $cargoHome=if($env:CARGO_HOME){$env:CARGO_HOME}else{Join-Path $HOME '.cargo'}
 $flags=if($savedFlags){$savedFlags -split [char]31}elseif($env:RUSTFLAGS){$env:RUSTFLAGS -split '\s+'}
 try{
  # Keep panic locations useful without embedding a developer's home or checkout.
  $env:CARGO_ENCODED_RUSTFLAGS=(@($flags | Where-Object {$_})+@("--remap-path-prefix=$PWD=tabbi","--remap-path-prefix=$cargoHome=cargo")) -join [char]31
  cargo build --release --workspace --locked
  if($LASTEXITCODE){throw 'cargo build failed'}
 }finally{$env:CARGO_ENCODED_RUSTFLAGS=$savedFlags}
}
$nsis=if(Test-Path .tools/nsis-3.13/Bin/makensis.exe){(Resolve-Path .tools/nsis-3.13/Bin/makensis.exe).Path}else{(Get-Command makensis.exe).Source}
$dir=Join-Path $PWD ("build\"+[Guid]::NewGuid().ToString("N"))
$payload=Join-Path $dir payload
New-Item -ItemType Directory -Force "$payload\licenses",dist | Out-Null
$hostPath='build/service/Tabbi.Service.exe'
$pin=(Get-FileHash $hostPath).Hash
if($pin -ne (Get-Content build/service/SHA256) -or ![Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes("$PWD/target/release/tabbi-cli.exe")).Contains($pin) -or ![Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes("$PWD/target/release/Tabbi.exe")).Contains($pin)){throw 'Build host before building Rust'}
if($SigningThumbprint -and (Get-AuthenticodeSignature $hostPath).SignerCertificate.Thumbprint -ne $SigningThumbprint){throw 'Host signer'}
Copy-Item target/release/Tabbi.exe,target/release/tabbi-cli.exe,$hostPath,LICENSE,NOTICE.md,README.md,README.ru.md -Destination $payload
Set-TabbiSignature "$payload\Tabbi.exe"
Set-TabbiSignature "$payload\tabbi-cli.exe"
if($UpdateCertificate){
 $v=(Select-String '^version = "([^"]+)"' crates/driver/Cargo.toml).Matches.Groups[1].Value
 if((Get-FileHash build/publisher.cer).Hash -ne $UpdateCertificate.GetCertHashString([Security.Cryptography.HashAlgorithmName]::SHA256)){throw 'Publisher pin mismatch'}
 foreach($key in 'host','core'){
  $binary=if($key -eq 'host'){'Tabbi.Service.exe'}else{'tabbi-cli.exe'}
  & "$PSScriptRoot/binary-proof.ps1" -Certificate $UpdateCertificate -Version $v -Component $key -Binary "$payload/$binary" -Destination "$payload/licenses/Tabbi-$key.txt"
 }
}
Copy-Item THIRD_PARTY_NOTICES.md "$payload/licenses/THIRD_PARTY_NOTICES.txt"
Copy-Item licenses/* -Destination "$payload\licenses"
$loader=Get-ChildItem target/release/build -Recurse -Filter WebView2Loader.dll | Where-Object {$_.Directory.Name -eq 'x64' -and (Get-FileHash $_.FullName).Hash -eq '86545B66CDB0603BC26B626FB9AD610CB6E71F28D468F5EA66DF23B03DDA96D5'} | Select-Object -First 1
if(!$loader){throw 'Unexpected WebView2 loader'}
Copy-Item $loader.FullName -Destination $payload
$metadata=cargo metadata --format-version 1 --offline --locked | ConvertFrom-Json
if($LASTEXITCODE){throw 'cargo metadata'}
$builtVersion=($metadata.packages | Where-Object name -eq tabbi).version
if($builtVersion -cnotmatch '^\d+\.\d+\.\d+(-beta\.\d+)?$'){throw 'Invalid package version'}
if(($metadata.packages | Where-Object name -eq tabbi-gui).version -cne $builtVersion){throw 'GUI version mismatch'}
if(([xml](Get-Content service/Tabbi.Service.csproj -Raw)).SelectSingleNode('/Project/PropertyGroup/Version').InnerText -cne $builtVersion -or
   !(Select-String -Quiet -SimpleMatch ('const string VersionName = "'+$builtVersion+'";') service/Program.cs)){throw 'Service version mismatch'}
foreach($p in $metadata.packages){
 if(!$p.source){continue}
 if($p.license -notin 'MIT','MIT OR Apache-2.0','Unlicense OR MIT','(MIT OR Apache-2.0) AND Unicode-3.0'){throw $p.name}
 $files=Get-ChildItem (Split-Path $p.manifest_path) -File -Filter 'LICENSE*'
 if(!$files -and $p.name -notlike 'webview2-com*'){throw "No license file for $($p.name)"}
 foreach($file in $files){
   Copy-Item $file.FullName -Destination "$payload\licenses\$($p.name)-$($p.version)-$($file.Name).txt"
 }
}
$source=Join-Path $payload 'Tabbi-source.zip'
& "$PSScriptRoot/release-files.ps1" -Payload $payload -Source $source
$cleanup=Join-Path $dir cleanup.nsh
Get-ChildItem "$payload\licenses" -File | ForEach-Object {'Delete "$INSTDIR\licenses\'+$_.Name+'"'} | Set-Content $cleanup -Encoding ascii
$checks=Join-Path $dir checks.nsh
Get-ChildItem $payload -Recurse -File | ForEach-Object {
 $relative=[IO.Path]::GetRelativePath($payload,$_.FullName)
 if($relative -cnotmatch '^(licenses\\)?[a-zA-Z0-9._+-]+$'){throw 'Invalid installer file'}
 '!insertmacro RequirePlain "$INSTDIR\'+$relative+'"'
} | Set-Content $checks -Encoding ascii
& $nsis /INPUTCHARSET UTF8 /V2 "/DTABBI_VERSION=$builtVersion" "/DPAYLOAD=$payload" "/DCLEANUP=$cleanup" "/DCHECKS=$checks" scripts/Tabbi.nsi
if($LASTEXITCODE){throw 'makensis'}
New-Item "$payload\portable.flag" -ItemType File | Out-Null
$zip=Join-Path $PWD dist/Tabbi-$builtVersion-Portable-x64.zip
New-TabbiZip $payload $zip
$setup=Join-Path $PWD dist/Tabbi-$builtVersion-Setup-x64.exe
Set-TabbiSignature $setup
if($SigningThumbprint){
 & "$PSScriptRoot/sign-catalog.ps1" -Json $zip -Destination "$zip.p7s" -Certificate $cert -Detached
}
$slim=Join-Path $dir net10
$netZip=Join-Path $PWD dist/Tabbi-$builtVersion-Portable-Net10-x64.zip
$netExe='build/net10/Tabbi.Service.exe'
$netPin=(Get-FileHash $netExe).Hash
foreach($name in 'tabbi-cli.exe','Tabbi.exe'){
 if(![Text.Encoding]::ASCII.GetString([IO.File]::ReadAllBytes("$payload/$name")).Contains($netPin)){throw 'Build Net10 host before Rust'}
}
New-Item $slim -ItemType Directory | Out-Null
Get-ChildItem $payload | Where-Object Name -ne 'Tabbi.Service.exe'|Copy-Item -Recurse -Destination $slim
Copy-Item $netExe $slim
if($UpdateCertificate){
 & "$PSScriptRoot/binary-proof.ps1" -Certificate $UpdateCertificate -Version $v -Component host -Binary $netExe -Destination "$slim/licenses/Tabbi-host.txt"
}
New-TabbiZip $slim $netZip
$testData=Join-Path $dir net-test
$info='{"op":"packages"}'| & "$slim/Tabbi.Service.exe" $slim $testData |ConvertFrom-Json
if($LASTEXITCODE -or $info.result.catalog.Count -lt 105){throw 'Net10 host catalog'}
if(!$SkipSmoke){
 $linked=Join-Path $dir redirect
 $target=New-Item -ItemType Directory -Path "$dir\untouched"
 [void](New-Item -ItemType Junction -Path $linked -Target $target.FullName)
 try {
   $refused=Start-Process -WindowStyle Hidden -FilePath $setup -ArgumentList "/S /TESTONLY /D=$linked" -PassThru -Wait
   if(!$refused.ExitCode -or (Get-ChildItem $target.FullName -Force)){throw 'Installer followed junction'}
   $check=@{op='packages'}|ConvertTo-Json -Compress
   $check|& "$payload\Tabbi.Service.exe" $payload $linked |Out-Null
   if(!$LASTEXITCODE -or (Get-ChildItem $target.FullName -Force)){throw 'Host followed junction'}
 } finally { [IO.Directory]::Delete($linked) }
 $test=Join-Path $dir staging
 $process=Start-Process -WindowStyle Hidden -FilePath $setup -ArgumentList "/S /TESTONLY /D=$test" -PassThru -Wait
 if($process.ExitCode){throw "Installer $($process.ExitCode)"}
 foreach($file in 'Tabbi.exe','tabbi-cli.exe','Tabbi.Service.exe','WebView2Loader.dll','Tabbi-source.zip'){
   if((Get-FileHash "$test\$file").Hash -ne (Get-FileHash "$payload\$file").Hash){throw $file}
 }
 if(!(Test-Path "$test\Uninstall.exe") -or (Test-Path "$test\portable.flag")){throw 'Wrong installation layout'}
 & "$PSScriptRoot/verify-install.ps1" -Folder $test -Portable $zip -Sha256 (Get-FileHash -LiteralPath $zip).Hash | Out-Null
 # A blocked upgrade must leave all three binaries intact.
 $locked=[IO.File]::Open("$test\tabbi-cli.exe",'Open','Read','None')
 try {
   $blocked=Start-Process -WindowStyle Hidden -FilePath $setup -ArgumentList "/S /TESTONLY /D=$test" -PassThru -Wait
   if(!$blocked.ExitCode){throw 'Locked upgrade accepted'}
 } finally {$locked.Dispose()}
 $upgrade=Start-Process -WindowStyle Hidden -FilePath $setup -ArgumentList "/S /TESTONLY /D=$test" -PassThru -Wait
 if($upgrade.ExitCode){throw 'Upgrade failed'}
 $uninstall=Start-Process -WindowStyle Hidden -FilePath "$test\Uninstall.exe" -ArgumentList "/S /TESTONLY _?=$test" -PassThru -Wait
 if($uninstall.ExitCode -or (Test-Path "$test\Tabbi.exe") -or (Test-Path "$test\tabbi-cli.exe") -or (Test-Path "$test\Tabbi.Service.exe")){throw 'Staged removal failed'}
 $unpacked=Join-Path $dir portable
 Expand-Archive $zip -DestinationPath $unpacked
 if((Test-Path "$unpacked\data") -or !(Test-Path "$unpacked\portable.flag")){throw 'Wrong portable layout'}
 $blocked=Start-Process -WindowStyle Hidden -FilePath $setup -ArgumentList "/S /TESTONLY /D=$unpacked" -PassThru -Wait
 if(!$blocked.ExitCode -or (Test-Path "$unpacked\Uninstall.exe")){throw 'Installer overwrote portable layout'}
 $heading=(& "$unpacked\tabbi-cli.exe" help | Select-Object -First 1)
 if($heading -ne "Tabbi $builtVersion · Windows x64"){throw "CLI version mismatch $heading"}
 $process=Start-Process -WindowStyle Hidden -FilePath "$unpacked\Tabbi.exe" -ArgumentList '--self-test' -Wait -PassThru -RedirectStandardError "$dir\smoke.err"
 if($process.ExitCode){throw "WebView2 smoke error $($process.ExitCode) $(Get-Content $dir\smoke.err -Raw)"}
 $tray=Start-Process -WindowStyle Hidden -FilePath "$unpacked\Tabbi.exe" -ArgumentList '--tray' -PassThru
 try {
   Start-Sleep -Milliseconds 900
   if($tray.HasExited){throw "Tray start failed"}
   $state=& "$unpacked\tabbi-cli.exe" status | ConvertFrom-Json
   if(!$state.running -or $state.config.enabled){throw 'Tray daemon state'}
 } finally {
   Start-Process -WindowStyle Hidden -FilePath "$unpacked\Tabbi.exe" -ArgumentList '--exit' -Wait
   if(!$tray.WaitForExit(6000)){throw "Tray exit timeout"}
 }
 Write-Output 'Installer staging, tray and portable WebView2 smoke passed' 
}
@($zip,$netZip,$setup) | ForEach-Object {(Get-FileHash $_).Hash+'  '+(Split-Path $_ -Leaf)} | Set-Content dist/SHA256SUMS.txt -Encoding ascii
Get-Item $zip,$netZip,$setup | Select-Object Name,Length
