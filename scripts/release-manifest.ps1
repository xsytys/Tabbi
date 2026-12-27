# Sign externally on the publisher machine. This script never exports a private key.
[CmdletBinding()]
param(
 [string]$Thumbprint,
 [Security.Cryptography.X509Certificates.X509Certificate2]$Certificate,
 [Parameter(Mandatory)][string]$Version,
 [Parameter(Mandatory)][ValidateSet('stable','beta')][string]$Channel,
 [Parameter(Mandatory)][hashtable]$Assets,
 [Parameter(Mandatory)][long]$Revision,
 [Parameter(Mandatory)][string]$Notes,
 [switch]$Split,
 [string]$Output='dist/release.p7m'
)
$ErrorActionPreference='Stop'
if((!$Certificate -and $Thumbprint -notmatch '^[A-F0-9]{40}$') -or $Revision -lt 1 -or $Version -notmatch '^\d+\.\d+\.\d+(-beta\.[1-9]\d*)?$' -or !$Assets.Count -or $Notes.Length -gt 16384){throw 'Manifest fields'}
$cert=if($Certificate){$Certificate}else{Get-Item -LiteralPath "Cert:\CurrentUser\My\$Thumbprint"}
if(!$cert.HasPrivateKey -or $cert.NotAfter -lt (Get-Date)){throw 'Signing identity'}
$files=@{}
foreach($key in $Assets.Keys){
 if($key -cnotin 'app','catalog','plugins','filters','locales','host','core'){throw 'Invalid component'}
 $f=Get-Item -LiteralPath $Assets[$key]
 if($f.Name -cnotmatch '^[a-zA-Z0-9][a-zA-Z0-9._-]{1,120}$'){throw 'Asset name'}
 $files[$key]=@{name=$f.Name;sha256=(Get-FileHash -LiteralPath $f.FullName).Hash;revision=$Revision;size=$f.Length}
}
$flavor=if([IO.Path]::GetFileName($Output) -ceq 'release-net10.p7m'){'-net10'}else{''}
$body=@{flavor=$flavor;format='Tabbi.release.1';protocol=1;target='win-x64';channel=$Channel.ToLowerInvariant();version=$Version;files=$files;notes=$Notes}
if($Split){
 if(!$files.app){throw 'The compatibility feed requires the full app'}
 $body.layout=2
 $body.components=$files.Clone()
 $body.components.Remove('app')
 $body.files=@{app=$files.app}
}
$json=[IO.Path]::ChangeExtension($Output,'json')
if((Test-Path -LiteralPath $json) -or (Test-Path -LiteralPath $Output)){throw 'Output exists'}
$body | ConvertTo-Json -Depth 5 | Set-Content -LiteralPath $json -Encoding utf8NoBOM
& "$PSScriptRoot/sign-catalog.ps1" -Json $json -Destination $Output -Certificate $cert
