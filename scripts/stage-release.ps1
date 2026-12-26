# Run after test-release.ps1. This step only copies already signed bytes.
param([string]$Source='build/publish',[string]$Destination='build/distribution')
$ErrorActionPreference='Stop'
$sourcePath=(Resolve-Path -LiteralPath $Source).Path
$m=Get-Content "$sourcePath/release.json" -Raw | ConvertFrom-Json
$v=$m.version
if($v -cnotmatch '^\d+\.\d+\.\d+(-beta\.[1-9]\d*)?$' -or $m.layout -ne 2 -or $m.channel -notin 'beta','stable'){throw 'Invalid release'}
if(Test-Path $Destination){throw 'Use an empty staging directory'}
$root=[IO.Directory]::CreateDirectory($Destination).FullName
foreach($dir in 'user','technical','pointer'){[void][IO.Directory]::CreateDirectory("$root/$dir")}
$prefix="Tabbi-$v"
$downloads=@("$prefix-Setup-x64.exe","$prefix-Portable-x64.zip","$prefix-Portable-Net10-x64.zip")
$public=$downloads+@(($downloads[1]+'.p7s'),($downloads[2]+'.p7s'))
$channel=@('release.json','release.p7m','release-net10.p7m')
$technical=@("$prefix-Source.zip")
foreach($flavor in '','-net10'){
 $feed=Get-Content "$sourcePath/release$flavor.json" -Raw |ConvertFrom-Json -AsHashtable
 if((Get-FileHash "$sourcePath/release$flavor.json").Hash -ne (Get-FileHash "$sourcePath/update-manifest$flavor.json").Hash){throw 'Manifest alias mismatch'}
 $expected=if($flavor){$downloads[2]}else{$downloads[1]}
 if($feed.files.Count -ne 1 -or $feed.files.app.name -cne $expected -or
    $feed.channel -cne $m.channel -or $feed.version -cne $v -or $feed.layout -ne 2){throw 'Incompatible legacy application route'}
 foreach($key in 'host','core','locales','plugins','catalog'){
  $asset=$feed.components[$key].name
  if(!$asset -or !$asset.StartsWith("$prefix-") -or $asset -cnotmatch '^[A-Za-z0-9._-]+$'){throw "Invalid $key"}
  $technical+=@($asset,"$asset.p7s")
 }
}
$technical=@($technical | Sort-Object -Unique)
foreach($file in $public){Copy-Item -LiteralPath "$sourcePath/$file" "$root/user"}
foreach($file in $technical){Copy-Item -LiteralPath "$sourcePath/$file" "$root/technical"}
foreach($file in $channel){Copy-Item -LiteralPath "$sourcePath/$file" "$root/pointer"}
# A single archive retains the exact signed inventory including legacy aliases.
$checks=[IO.Compression.ZipFile]::Open("$root/technical/$prefix-Verification.zip",'Create')
try{
 foreach($file in Get-ChildItem $sourcePath -File | Sort-Object Name){
  if($file.Name -cin $public -or $file.Name -cin $technical){continue}
  [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($checks,$file.FullName,$file.Name)
 }
}finally{$checks.Dispose()}
& "$PSScriptRoot/release-notes.ps1" -Folder $sourcePath -Output "$root/notes.md"
$notes=Get-Content "$root/notes.md" -Raw
foreach($file in $downloads+@("$prefix-Verification.zip","$prefix-Source.zip")){
 $tag=if($file -cin $downloads){"v$v"}else{"tabbi-$($m.channel)"}
 if(!$notes.Contains("(https://github.com/xsytys/Tabbi/releases/download/$tag/$file)")){throw "Broken download link $file"}
}
Get-ChildItem $root -File -Recurse | Sort-Object FullName | ForEach-Object {
 (Get-FileHash -LiteralPath $_.FullName).Hash+'  '+[IO.Path]::GetRelativePath($root,$_.FullName).Replace('\','/')
} | Set-Content "$root/inventory.txt" -Encoding ascii
"Draft $v, $($public.Count) public files, $($technical.Count+1) technical files, approval SHA-256 $((Get-FileHash "$root/inventory.txt").Hash)"
