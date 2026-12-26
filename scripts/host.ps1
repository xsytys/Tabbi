param([string]$SigningThumbprint,[uri]$TimestampServer)
$ErrorActionPreference='Stop'
. "$PSScriptRoot/../dev.ps1"
$base=Split-Path $PSScriptRoot
$project=Join-Path $base service
$out=Join-Path $base build/service
& "$PSScriptRoot/otd-runtime.ps1"
dotnet restore $project --locked-mode
if($LASTEXITCODE){throw 'Restore managed host'}
dotnet publish $project --no-restore -c Release -o $out
if($LASTEXITCODE){throw 'Publish managed host'}
$slim=Join-Path $base build/net10
dotnet publish $project --no-restore -c Release -o $slim -p:SelfContained=false
if($LASTEXITCODE){throw 'Publish framework-dependent host'}
foreach($folder in $out,$slim){
$exe=Join-Path $folder Tabbi.Service.exe
if($SigningThumbprint){
 if($SigningThumbprint -notmatch '^[0-9a-f]{40}$' -or $TimestampServer.Scheme -ne 'https'){throw 'Signing identity'}
 & signtool.exe sign /sha1 $SigningThumbprint /fd SHA256 /tr $TimestampServer.AbsoluteUri /td SHA256 $exe
 if($LASTEXITCODE){throw 'Signing managed host'}
 & signtool.exe verify /pa /v $exe
 if($LASTEXITCODE){throw 'Signature verification'}
}
$pin=(Get-FileHash $exe).Hash
if(!(Test-Path "$folder/SHA256") -or (Get-Content "$folder/SHA256") -ne $pin){Set-Content "$folder/SHA256" $pin -Encoding ascii}
}
