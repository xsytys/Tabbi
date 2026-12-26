# Read only the managed OTD assemblies from the pinned upstream Windows x64 single-file bundle.
$ErrorActionPreference='Stop'
$cache=Join-Path $PSScriptRoot '../build/parity'
[IO.Directory]::CreateDirectory($cache)|Out-Null
$zip=Join-Path $cache otd.zip
if(!(Test-Path -LiteralPath $zip)){
 Invoke-WebRequest 'https://github.com/OpenTabletDriver/OpenTabletDriver/releases/download/v0.6.8.1/OpenTabletDriver-0.6.8.1_win-x64.zip' -OutFile $zip
}
if((Get-FileHash $zip).Hash -ne 'A41D719621CC05F5987C251A5D35099A5D751F1BA2F454652B1AA2B87376F8BD'){throw 'OTD Windows digest'}
$archive=[IO.Compression.ZipFile]::OpenRead($zip)
$buf=[IO.MemoryStream]::new()
try {
 $stream=$archive.GetEntry('OpenTabletDriver-0.6.8.1_win-x64/OpenTabletDriver.Daemon.exe').Open()
 try {$stream.CopyTo($buf)} finally {$stream.Dispose()}
} finally {$archive.Dispose()}
$r=[IO.BinaryReader]::new($buf)
try {
 # The offset is specific to the SHA-256 above. Validate layout before copying.
 $buf.Position=151352
 $buf.Position=$r.ReadInt64()
 if($r.ReadUInt32() -ne 6 -or $r.ReadUInt32() -ne 0){throw 'Bundle format'}
 $count=$r.ReadInt32()
 $null=$r.ReadString()
 $buf.Position+=40
 $found=0
 for($i=0;$i -lt $count;$i++){
  $pos=$r.ReadInt64();$len=$r.ReadInt64();$compressed=$r.ReadInt64();$type=$r.ReadByte();$name=$r.ReadString()
  if($name -cnotin 'OpenTabletDriver.Desktop.dll','OpenTabletDriver.Configurations.dll','OpenTabletDriver.Native.dll','OpenTabletDriver.dll'){continue}
  if($compressed -ne 0 -or $type -ne 1){throw 'Assembly entry'}
  $resume=$buf.Position
  $buf.Position=$pos
  $bytes=$r.ReadBytes($len)
  $target=Join-Path $cache $name
  if(!(Test-Path $target) -or (Get-FileHash $target).Hash -ne [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))){[IO.File]::WriteAllBytes($target,$bytes)}
  $buf.Position=$resume
  $found++
 }
 if($found -ne 4){throw 'Incomplete OTD assemblies'}
} finally {$r.Dispose()}
