param([string]$Binary='target/release/tabbi-cli.exe',[string]$Portable)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot
$dir=Join-Path $root ('build\catalog-'+[guid]::NewGuid().ToString('N'))
New-Item "$dir\data" -ItemType Directory -Force | Out-Null
New-Item "$dir\portable.flag" -ItemType File | Out-Null
$exe=Join-Path $dir 'tabbi-cli.exe'
Copy-Item -LiteralPath $Binary -Destination $exe
$key=[Security.Cryptography.RSA]::Create(2048)
try{
 $req=[Security.Cryptography.X509Certificates.CertificateRequest]::new('CN=Tabbi test only',$key,[Security.Cryptography.HashAlgorithmName]::SHA256,[Security.Cryptography.RSASignaturePadding]::Pkcs1)
 $cert=$req.CreateSelfSigned([DateTimeOffset]::UtcNow.AddMinutes(-1),[DateTimeOffset]::UtcNow.AddHours(1))
 $pin="$dir\data\publisher.cer"
 [IO.File]::WriteAllBytes($pin,$cert.RawData)
 $m=Get-Content "$root\devices\Wacom\CTL-472.json" -Raw | ConvertFrom-Json
 foreach($id in $m.DigitizerIdentifiers){$id.PSObject.Properties.Remove('FeatureInitReport')}
 foreach($revision in 1,2){
   $m.Name="Tabbi test $revision"
   @{format='Tabbi.catalog.1';revision=$revision;models=@($m)} | ConvertTo-Json -Depth 15 | Set-Content "$dir\input.json" -Encoding utf8NoBOM
   & "$PSScriptRoot\sign-catalog.ps1" -Json "$dir\input.json" -Destination "$dir\$revision.p7m" -Certificate $cert
   $result=& $exe catalog-install "$dir\$revision.p7m"
   if($LASTEXITCODE -or $result -ne "$revision"){throw 'Catalog installation failed'}
 }
 if('Tabbi test 2' -notin (& $exe models | ConvertFrom-Json)){throw 'Missing updated catalog'}
 & $exe catalog-install "$dir\1.p7m" 2>$null | Out-Null
 if(!$LASTEXITCODE){throw 'Downgrade accepted'}
 $bytes=[IO.File]::ReadAllBytes("$dir\2.p7m")
 $bytes[-1]=$bytes[-1] -bxor 1
 [IO.File]::WriteAllBytes("$dir\data\catalog.p7m",$bytes)
 if('Tabbi test 1' -notin (& $exe models | ConvertFrom-Json)){throw 'No fallback after corruption'}
 if((& $exe catalog-rollback) -ne '1'){throw 'Rollback failed'}
 [IO.File]::WriteAllBytes($pin,[byte[]]@(1,2,3))
 & $exe catalog-install "$dir\2.p7m" 2>$null | Out-Null
 if(!$LASTEXITCODE){throw 'Wrong publisher accepted'}
 if(('Tabbi test 1' -in (& $exe models | ConvertFrom-Json))){throw 'Invalid publisher loaded'}
 if($Portable){
    $local="$dir\portable"
    $zip="$dir\test.zip"
    Copy-Item -LiteralPath $Portable -Destination $zip
    Expand-Archive -LiteralPath $zip -DestinationPath $local
    [IO.File]::WriteAllBytes($pin,$cert.RawData)
    & "$PSScriptRoot\sign-catalog.ps1" -Json $zip -Destination "$zip.p7s" -Certificate $cert -Detached
    New-Item "$local\data" -ItemType Directory | Out-Null
    Set-Content "$local\data\keep.txt" 'untouched'
    Set-Content "$local\NOTICE.md" 'previous'
    & "$PSScriptRoot\update-portable.ps1" -Folder $local -Package $zip -Publisher $pin
    if((Get-Content "$local\NOTICE.md" -First 1) -eq 'previous'){throw 'Install failed'}
    & "$PSScriptRoot\update-portable.ps1" -Folder $local -Rollback
    if((Get-Content "$local\NOTICE.md" -First 1) -ne 'previous' -or (Get-Content "$local\data\keep.txt") -ne 'untouched'){throw 'Portable rollback failed'}
    Add-Content -LiteralPath $zip -Value 'test'
    $rejected=$false
    try{& "$PSScriptRoot\update-portable.ps1" -Folder $local -Package $zip -Publisher $pin}catch{$rejected=$true}
    if(!$rejected){throw 'Modified portable accepted'}
 }
 'Catalog install, pin, corruption, downgrade, fallback and rollback passed' 
}finally{
 if($cert){$cert.Dispose()}
 $key.Dispose()
}
