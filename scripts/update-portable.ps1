# Run from outside the target folder in PowerShell 7 on Windows.
[CmdletBinding(DefaultParameterSetName='Install')]
param(
 [Parameter(Mandatory)][string]$Folder,
 [Parameter(Mandatory,ParameterSetName='Install')][string]$Package,
 [Parameter(Mandatory,ParameterSetName='Install')][string]$Publisher,
 [Parameter(Mandatory,ParameterSetName='Restore')][switch]$Rollback
)
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath $Folder).Path
if(!(Test-Path -LiteralPath "$root\portable.flag" -PathType Leaf)){throw 'Portable folder required'}
$files=@('Tabbi.exe','tabbi-cli.exe','Tabbi.Service.exe','WebView2Loader.dll','Tabbi-source.zip','LICENSE','NOTICE.md','README.md','README.ru.md')
$previous=Join-Path $root 'rollback'
foreach($name in $files){
 $path=Join-Path $root $name
 if((Get-Item -LiteralPath $path -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw $name}
 $handle=[IO.File]::Open($path,'Open','ReadWrite','None')
 $handle.Dispose()
}
if(Test-Path -LiteralPath $previous){
 if((Get-Item -LiteralPath $previous -Force).Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Unexpected link'}
}
$stage=Join-Path $root ('stage-'+[guid]::NewGuid().ToString('N'))
if($Rollback){
 $digests=Get-Content -LiteralPath "$previous\local.json" -Raw | ConvertFrom-Json
 foreach($name in $files){
  if((Get-FileHash -LiteralPath "$previous\$name").Hash -ne $digests.$name){throw "Backup integrity $name"}
 }
 $stage=$previous
}else{
 Add-Type -AssemblyName System.Security.Cryptography.Pkcs
 $source=(Resolve-Path -LiteralPath $Package).Path
 if((Get-Item -LiteralPath $source).Length -gt 160MB -or (Get-Item -LiteralPath "$source.p7s").Length -gt 128KB){throw 'Size limit'}
 $content=[IO.File]::ReadAllBytes($source)
 $signature=[Security.Cryptography.Pkcs.SignedCms]::new([Security.Cryptography.Pkcs.ContentInfo]::new($content),$true)
 $signature.Decode([IO.File]::ReadAllBytes("$source.p7s"))
 $signature.CheckSignature($true)
 $pin=[IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Publisher).Path)
 if($signature.SignerInfos.Count -ne 1 -or $signature.SignerInfos[0].DigestAlgorithm.Value -ne '2.16.840.1.101.3.4.2.1' -or
    ![Linq.Enumerable]::SequenceEqual[byte]($pin,$signature.SignerInfos[0].Certificate.RawData)){throw 'Publisher mismatch'}
 New-Item -ItemType Directory -Path $stage | Out-Null
 $archive=[IO.Compression.ZipArchive]::new([IO.MemoryStream]::new($content))
 try{
  if(!$archive.GetEntry('portable.flag')){throw 'Wrong package'}
  foreach($name in $files){
    $item=$archive.GetEntry($name)
    if(!$item -or $item.Length -gt 160MB){throw $name}
    [IO.Compression.ZipFileExtensions]::ExtractToFile($item,"$stage\$name")
  }
  # Keep the license set in sync with this release line. A new set requires full extraction.
  foreach($entry in $archive.Entries){
   if($entry.FullName.Replace('\','/') -match '^licenses/([^/]+)$'){
    $local=Join-Path "$root\licenses" $Matches[1]
    $inStream=$entry.Open()
    try{if((Get-FileHash -InputStream $inStream).Hash -ne (Get-FileHash -LiteralPath $local).Hash){throw 'New license set requires full package extraction'}}
    finally{$inStream.Dispose()}
   }
  }
 }finally{$archive.Dispose()}
}
$backup=Join-Path $root ('backup-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $backup | Out-Null
$hashes=@{}
foreach($name in $files){
 Copy-Item -LiteralPath "$root\$name" -Destination $backup
 $hashes[$name]=(Get-FileHash -LiteralPath "$backup\$name").Hash
}
$hashes | ConvertTo-Json | Set-Content -LiteralPath "$backup\local.json"
try{
 foreach($name in $files){
  Copy-Item -LiteralPath "$stage\$name" -Destination "$root\$name" -Force
  if((Get-FileHash -LiteralPath "$root\$name").Hash -ne (Get-FileHash -LiteralPath "$stage\$name").Hash){throw $name}
 }
}catch{
 foreach($name in $files){Copy-Item -LiteralPath "$backup\$name" -Destination "$root\$name" -Force}
 throw
}
if(Test-Path -LiteralPath $previous){Move-Item -LiteralPath $previous -Destination "$previous-$([guid]::NewGuid().ToString('N'))"}
Move-Item -LiteralPath $backup -Destination $previous
if(!$Rollback){
 foreach($name in $files){Remove-Item -LiteralPath (Join-Path $stage $name)}
 Remove-Item -LiteralPath $stage
}
Write-Output 'Portable files verified. Local settings retained.'
