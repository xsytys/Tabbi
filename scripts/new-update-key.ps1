# Run once, outside CI. No private material is printed or placed in the repository.
param([string]$Path=(Join-Path $HOME 'Tabbi-Release/update.pfx'))
$ErrorActionPreference='Stop'
$full=[IO.Path]::GetFullPath($Path)
$root=[IO.Path]::GetFullPath((Split-Path $PSScriptRoot)).TrimEnd('\')+'\'
if($full.StartsWith($root,[StringComparison]::OrdinalIgnoreCase) -or (Test-Path -LiteralPath $full)){throw 'Choose an unused path outside the repository'}
[void][IO.Directory]::CreateDirectory((Split-Path $full))
$pass=Read-Host 'New password from your password manager (at least 20 characters)' -AsSecureString
if($pass.Length -lt 20){throw 'Use a long, unique password'}
$key=[Security.Cryptography.RSA]::Create(3072)
try{
 $request=[Security.Cryptography.X509Certificates.CertificateRequest]::new('CN=Tabbi Update Publisher',$key,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
 $cert=$request.CreateSelfSigned([DateTimeOffset]::UtcNow.AddMinutes(-5),[DateTimeOffset]::UtcNow.AddYears(8))
 $stream=[IO.File]::Open($full,'CreateNew','Write','None')
 try{$bytes=$cert.Export([Security.Cryptography.X509Certificates.X509ContentType]::Pfx,$pass);$stream.Write($bytes,0,$bytes.Length)}
 finally{$stream.Dispose()}
 $cert.GetCertHashString([Security.Cryptography.HashAlgorithmName]::SHA256)
 $full
}finally{if($cert){$cert.Dispose()};$key.Dispose();$pass.Dispose()}
