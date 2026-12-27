# Run from outside the target folder in PowerShell 7 on Windows.
[CmdletBinding(DefaultParameterSetName='Install')]
param(
 [Parameter(Mandatory)][string]$Folder,
 [Parameter(Mandatory,ParameterSetName='Install')][string]$Package,
 [Parameter(Mandatory,ParameterSetName='Install')][string]$Publisher,
 [Parameter(Mandatory,ParameterSetName='Restore')][switch]$Rollback
)
$ErrorActionPreference='Stop'
function Get-TabbiVersion([string]$Path){
 $v=[Diagnostics.FileVersionInfo]::GetVersionInfo($Path).ProductVersion.Split('+')[0]
 if($v -cnotmatch '^(\d+\.\d+\.\d+)(?:-beta\.([1-9]\d{0,5}))?$'){throw 'Unknown service version'}
 $revision=if($Matches[2]){$Matches[2]}else{'1000000'}
 [version]($Matches[1]+'.'+$revision)
}
function Assert-TabbiLocal([string]$File){
 if($File -notmatch '^[A-Za-z]:[\\/]' -or $File.Substring(2).Contains(':') -or [IO.DriveInfo]::new($File.Substring(0,3)).DriveType -notin 'Fixed','Removable','Ram'){throw 'Local folder required'}
 $item=Get-Item -LiteralPath $File -Force
 while($item){
  if($item.Attributes -band [IO.FileAttributes]::ReparsePoint){throw 'Unexpected link'}
  $item=if($item.PSIsContainer){$item.Parent}else{$item.Directory}
 }
}
function Copy-TabbiFile([string]$File,[string]$Destination){
 Assert-TabbiLocal $File
 Assert-TabbiLocal $Destination
 $temp=$Destination+'.'+[guid]::NewGuid().ToString('N')
 try{[IO.File]::Copy($File,$temp);[IO.File]::Move($temp,$Destination,$true)}
 finally{[IO.File]::Delete($temp)}
}
$root=(Resolve-Path -LiteralPath $Folder).Path
Assert-TabbiLocal $root
Assert-TabbiLocal "$root\licenses"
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
 Assert-TabbiLocal "$previous\local.json"
 $digests=Get-Content -LiteralPath "$previous\local.json" -Raw | ConvertFrom-Json
 foreach($name in $files){
  Assert-TabbiLocal "$previous\$name"
  if((Get-FileHash -LiteralPath "$previous\$name").Hash -ne $digests.$name){throw "Backup integrity $name"}
 }
 $stage=$previous
}else{
 Add-Type -AssemblyName System.Security.Cryptography.Pkcs
 $source=(Resolve-Path -LiteralPath $Package).Path
 if((Get-Item -LiteralPath $source).Length -gt 160MB -or (Get-Item -LiteralPath "$source.p7s").Length -gt 128KB){throw 'Size limit'}
 Assert-TabbiLocal $source
 Assert-TabbiLocal "$source.p7s"
 Assert-TabbiLocal (Resolve-Path -LiteralPath $Publisher).Path
 $content=[IO.File]::ReadAllBytes($source)
 $signature=[Security.Cryptography.Pkcs.SignedCms]::new([Security.Cryptography.Pkcs.ContentInfo]::new($content),$true)
 $signature.Decode([IO.File]::ReadAllBytes("$source.p7s"))
 $signature.CheckSignature($true)
 $pin=[IO.File]::ReadAllBytes((Resolve-Path -LiteralPath $Publisher).Path)
 if($signature.SignerInfos.Count -ne 1 -or $signature.SignerInfos[0].Certificate.NotAfter -lt (Get-Date) -or $signature.SignerInfos[0].Certificate.NotBefore -gt (Get-Date) -or $signature.SignerInfos[0].DigestAlgorithm.Value -ne '2.16.840.1.101.3.4.2.1' -or
    ![Linq.Enumerable]::SequenceEqual[byte]($pin,$signature.SignerInfos[0].Certificate.RawData)){throw 'Publisher mismatch'}
 New-Item -ItemType Directory -Path $stage | Out-Null
 $archive=[IO.Compression.ZipArchive]::new([IO.MemoryStream]::new($content))
 try{
  if($archive.Entries.Count -ge 512 -or ($archive.Entries|Measure-Object -Property Length -Sum).Sum -gt 256MB){throw 'Archive size'}
  if(!$archive.GetEntry('portable.flag')){throw 'Wrong package'}
  foreach($name in $files){
    $item=$archive.GetEntry($name)
    if(!$item -or $item.Length -gt 160MB){throw $name}
    [IO.Compression.ZipFileExtensions]::ExtractToFile($item,"$stage\$name")
  }
  if((Get-TabbiVersion "$stage\Tabbi.Service.exe") -lt (Get-TabbiVersion "$root\Tabbi.Service.exe")){throw 'Use explicit rollback to restore a previous version'}
  # Keep the license set in sync with this release line. A new set requires full extraction.
  foreach($entry in $archive.Entries){
   if($entry.FullName.Replace('\','/') -match '^licenses/([^/]+)$'){
    $leaf=$Matches[1]
    if($leaf -cnotmatch '^[a-zA-Z0-9_.+-]+\.txt$'){throw 'License path'}
    $local=Join-Path "$root\licenses" $leaf
    Assert-TabbiLocal $local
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
  Copy-TabbiFile "$stage\$name" "$root\$name"
  if((Get-FileHash -LiteralPath "$root\$name").Hash -ne (Get-FileHash -LiteralPath "$stage\$name").Hash){throw $name}
 }
}catch{
 foreach($name in $files){Copy-TabbiFile "$backup\$name" "$root\$name"}
 throw
}
if(Test-Path -LiteralPath $previous){Move-Item -LiteralPath $previous -Destination "$previous-$([guid]::NewGuid().ToString('N'))"}
Move-Item -LiteralPath $backup -Destination $previous
if(!$Rollback){
 foreach($name in $files){Remove-Item -LiteralPath (Join-Path $stage $name)}
 Remove-Item -LiteralPath $stage
}
Write-Output 'Portable files verified. Local settings retained.'
