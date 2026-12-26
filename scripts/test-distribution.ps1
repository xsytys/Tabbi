# Local layout fixtures only. No signing key, executable downloads or GitHub writes.
$ErrorActionPreference='Stop'
$root=Join-Path $PWD ('build/distribution-test-'+[guid]::NewGuid().ToString('N'))
foreach($channel in 'stable','beta'){
 $v=if($channel -eq 'beta'){'1.2.3-beta.1'}else{'1.2.3'}
 $prefix="Tabbi-$v"
 $src=[IO.Directory]::CreateDirectory("$root/$channel/source").FullName
 $dest="$root/$channel/result"
 foreach($file in 'publisher.cer','SHA256SUMS','SHA256SUMS.p7s','CHANGELOG.md','Tabbi.cdx.json',"$prefix-Source.zip","$prefix-Setup-x64.exe"){
  Set-Content "$src/$file" 'layout fixture'
 }
 foreach($suffix in '','-net10'){
  $app=if($suffix){"$prefix-Portable-Net10-x64.zip"}else{"$prefix-Portable-x64.zip"}
  $parts=@{}
  foreach($name in 'host','core','locales','catalog','plugins'){
   $ext=switch($name){'host'{"$suffix.zip"} 'catalog'{'.p7m'} 'core'{'.zip'} default{'.json'}}
   $parts[$name]=@{name="$prefix-$name$ext"}
  }
  foreach($file in @($app)+@($parts.Values|ForEach-Object {$_.name})){
   Set-Content "$src/$file" 'layout fixture'
   Set-Content "$src/$file.p7s" 'layout fixture'
  }
  @{layout=2;version=$v;channel=$channel;files=@{app=@{name=$app}};components=$parts;notes="$v changes"} |
   ConvertTo-Json -Depth 6 | Set-Content "$src/release$suffix.json"
  Copy-Item "$src/release$suffix.json" "$src/update-manifest$suffix.json"
  Set-Content "$src/release$suffix.p7m" 'layout fixture'
 }
 & "$PSScriptRoot/stage-release.ps1" -Source $src -Destination $dest |Out-Null
 $digest=& "$PSScriptRoot/publish.ps1" -Mode Validate -Folder $dest
 if($digest -cnotmatch '^[A-F0-9]{64}$' -or @(Get-ChildItem "$dest/technical" -File).Count -ne 14){throw 'Layout mismatch'}
 Add-Content "$dest/user/$prefix-Setup-x64.exe" 'changed'
 $rejected=$false
 try{& "$PSScriptRoot/publish.ps1" -Mode Validate -Folder $dest}
 catch{if($_.Exception.Message -like 'Modified file *'){$rejected=$true}else{throw}}
 if(!$rejected){throw 'Modified installer accepted'}
}
'Stable and Beta edition links, technical assets and modified inventory checks passed'
