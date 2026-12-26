# Compare the running files with a ZIP whose SHA-256 came from a trusted source.
param(
 [Parameter(Mandatory)][string]$Folder,
 [Parameter(Mandatory)][string]$Portable,
 [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$Sha256
)
$ErrorActionPreference='Stop'
$file=[IO.File]::Open((Resolve-Path -LiteralPath $Portable).Path,'Open','Read','Read')
try{
 if((Get-FileHash -InputStream $file -Algorithm SHA256).Hash -ne $Sha256){throw 'Portable SHA-256 mismatch'}
 $file.Position=0
 $zip=[IO.Compression.ZipArchive]::new($file,[IO.Compression.ZipArchiveMode]::Read,$true)
 try{
  $files=@('Tabbi.exe','tabbi-cli.exe','WebView2Loader.dll')
  if($zip.GetEntry('Tabbi.Service.exe')){$files+='Tabbi.Service.exe'}
  foreach($name in $files){
   $items=@($zip.Entries | Where-Object FullName -EQ $name)
   if($items.Count -ne 1 -or $items[0].Length -gt 160MB){throw "Invalid entry $name"}
   $inputStream=$items[0].Open()
   try{$expected=(Get-FileHash -InputStream $inputStream -Algorithm SHA256).Hash}
   finally{$inputStream.Dispose()}
   if((Get-FileHash -LiteralPath (Join-Path $Folder $name) -Algorithm SHA256).Hash -ne $expected){throw "Mismatch $name"}
   [pscustomobject]@{File=$name;SHA256=$expected}
  }
 }finally{$zip.Dispose()}
}finally{$file.Dispose()}
