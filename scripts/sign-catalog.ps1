param(
 [Parameter(Mandatory)][string]$Json,
 [switch]$Detached,
 [Parameter(Mandatory)][string]$Destination,
 [Parameter(Mandatory)][Security.Cryptography.X509Certificates.X509Certificate2]$Certificate
)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Security.Cryptography.Pkcs
if(!$Certificate.HasPrivateKey){throw 'Missing signing key'}
if(Test-Path -LiteralPath $Destination){throw 'Destination exists'}
$payload=[IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Json).Path)
$cms=[Security.Cryptography.Pkcs.SignedCms]::new([Security.Cryptography.Pkcs.ContentInfo]::new($payload),$Detached.IsPresent)
$signer=[Security.Cryptography.Pkcs.CmsSigner]::new($Certificate)
$signer.IncludeOption='EndCertOnly'
$signer.DigestAlgorithm=[Security.Cryptography.Oid]::new('2.16.840.1.101.3.4.2.1')
$cms.ComputeSignature($signer)
$cms.CheckSignature($true)
[IO.File]::WriteAllBytes($Destination,$cms.Encode())
