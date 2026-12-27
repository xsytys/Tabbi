# Only the tag workflow can write a draft or promote the exact reviewed artifact.
param([Parameter(Mandatory)][ValidateSet('Validate','Draft','Publish')][string]$Mode,
      [string]$Folder='build/distribution')
$ErrorActionPreference='Stop'
$root=(Resolve-Path -LiteralPath $Folder).Path
$hash=(Get-FileHash "$root/inventory.txt").Hash
$rows=@(Get-Content "$root/inventory.txt")
$seen=@{}
foreach($row in $rows){
 if($row -cnotmatch '^([A-F0-9]{64})  (notes\.md|(?:user|technical|pointer)/[A-Za-z0-9][A-Za-z0-9._-]*)$'){throw 'Invalid inventory'}
 $file=$Matches[2]
 $seen.Add($file,$Matches[1])
 if((Get-FileHash -LiteralPath "$root/$file").Hash -ne $seen[$file]){throw "Modified file $file"}
}
if(@(Get-ChildItem $root -Recurse -File).Count -ne $seen.Count+1){throw 'Unexpected file'}
$m=Get-Content "$root/pointer/release.json" -Raw |ConvertFrom-Json
$preview=$m.channel -ceq 'beta'
$tag="v$($m.version)"
$channel="tabbi-$($m.channel)"
if($tag -cnotmatch '^v(0|[1-9]\d{0,4})(\.(0|[1-9]\d{0,4})){2}(-beta\.[1-9]\d{0,5})?$' -or
  $m.channel -cnotin 'stable','beta' -or $preview -ne $tag.Contains('-beta.')){throw 'Wrong channel'}
$public=@(Get-ChildItem "$root/user" -File)
$technical=@(Get-ChildItem "$root/technical" -File)
$pointers=@(Get-ChildItem "$root/pointer" -File)
if($public.Count -ne 5 -or $pointers.Count -ne 3 -or $technical.Count -lt 12){throw 'Incomplete release'}
if($Mode -eq 'Validate'){return $hash}
if($env:GITHUB_ACTIONS -cne 'true' -or $env:GITHUB_REPOSITORY -ine 'XSYTYS/Tabbi' -or $env:GITHUB_REF -cne "refs/tags/$tag" -or $env:GITHUB_EVENT_NAME -cne 'push'){throw 'Only a trusted release tag push is allowed'}
function Invoke-TabbiGitHub {
 $response=& gh @args
 if($LASTEXITCODE){throw "GitHub request failed ($LASTEXITCODE)"}
 $response
}
function Get-TabbiRelease([string]$Name){
 $records=Invoke-TabbiGitHub api --paginate "repos/{owner}/{repo}/releases?per_page=100" --jq ".[] | select(.tag_name == `"$Name`") | .id"
 if($records){
  $info=Invoke-TabbiGitHub api "repos/{owner}/{repo}/releases/$records" | ConvertFrom-Json
  $info.assets=@(Invoke-TabbiGitHub api --paginate "repos/{owner}/{repo}/releases/$records/assets?per_page=100" --jq '.[] | @json' | ForEach-Object {$_ |ConvertFrom-Json})
  return $info
 }
}
function Assert-TabbiFiles($Release,$Files,[switch]$Exact){
 if(!$Release -or ($Exact -and $Release.assets.Count -ne $Files.Count)){throw 'Unexpected remote asset count'}
 foreach($f in $Files){
  $a=@($Release.assets | Where-Object name -ceq $f.Name)
  if($a.Count -ne 1 -or $a[0].state -ne 'uploaded' -or $a[0].size -ne $f.Length -or
     $a[0].digest -ne ('sha256:'+(Get-FileHash -LiteralPath $f.FullName).Hash)){throw "Missing or modified $($f.Name)"}
  if(!$Release.draft -and $a[0].browser_download_url -ine "https://github.com/xsytys/Tabbi/releases/download/$($Release.tag_name)/$($f.Name)"){throw 'Unexpected download URL'}
 }
}
function Get-TabbiOrder([string]$Name){
 $parts=$Name -split '-beta[.]'
 if($parts.Count -eq 1){return [version]($Name+'.1000000')}
 [version]($parts[0]+'.'+$parts[1])
}
$commit=Invoke-TabbiGitHub api "repos/{owner}/{repo}/commits/$tag" --jq '.sha'
if($commit -cne $env:GITHUB_SHA){throw 'Tag moved'}
$release=Get-TabbiRelease $tag
if($Mode -eq 'Draft'){
 $files=$public.FullName
 if($release){
  # Only a pristine reservation for this exact revision can be populated.
  & "$PSScriptRoot/draft-notes.ps1" -Tag $tag -Commit $commit -Reservation $release
  Invoke-TabbiGitHub release edit $tag --draft=true --notes-file "$root/notes.md"
  Invoke-TabbiGitHub release upload $tag @files
 }else{
  Invoke-TabbiGitHub release create $tag --verify-tag --target $commit --draft --prerelease=$preview --title "Tabbi $tag · $($m.channel)" --notes-file "$root/notes.md" @files
 }
 $release=Get-TabbiRelease $tag
 if(!$release.draft){throw 'Expected a draft'}
 Assert-TabbiFiles $release $public -Exact
 "Draft ready. Review the artifact and approve $tag with inventory SHA-256 $hash"
 return
}
if($env:APPROVED_TAG -cne $tag -or $env:APPROVED_HASH -cne $hash){throw 'Exact tag and inventory approval required'}
Assert-TabbiFiles $release $public -Exact
if($release.prerelease -ne $preview -or $release.body.Replace("`r","").Trim() -cne (Get-Content "$root/notes.md" -Raw).Replace("`r","").Trim()){throw 'Draft metadata changed'}
$feed=Get-TabbiRelease $channel
if(!$feed){
 Invoke-TabbiGitHub release create $channel --draft --target $commit --prerelease --latest=false --title "Tabbi $channel" --notes 'Signed update files. For installation, use the Windows downloads in the versioned release.'
 $feed=Get-TabbiRelease $channel
}
if(!$feed -or !$feed.prerelease){throw 'Unexpected update channel'}
if(!$feed.draft){
 $last=Invoke-TabbiGitHub release download $channel -p release.json -O - | ConvertFrom-Json
 if($last.channel -ne $m.channel -or (Get-TabbiOrder $last.version) -gt (Get-TabbiOrder $m.version)){throw 'Refusing channel downgrade'}
 if($last.version -eq $m.version){
  Assert-TabbiFiles $feed ($technical+$pointers)
  if($release.draft){throw 'Unexpected unpublished version'}
  return
 }
}
$missing=@()
foreach($f in $technical){
 if($feed.assets.name -ccontains $f.Name){Assert-TabbiFiles $feed @($f)}
 else{$missing+=$f.FullName}
}
if($feed.assets.Count+$missing.Count+3 -gt 1000){throw 'Channel needs migration before this release'}
if($missing.Count){Invoke-TabbiGitHub release upload $channel @missing}
Assert-TabbiFiles (Get-TabbiRelease $channel) $technical
if($release.draft){Invoke-TabbiGitHub release edit $tag --draft=false --latest=$(!$preview)}
$live=Get-TabbiRelease $tag
if($live.draft){throw 'Version not published'}
Assert-TabbiFiles $live $public -Exact
# Publish the two signed pointers only after the application and components are complete.
foreach($file in 'release-net10.p7m','release.p7m','release.json'){
 Invoke-TabbiGitHub release upload $channel "$root/pointer/$file" --clobber
}
if($feed.draft){Invoke-TabbiGitHub release edit $channel --draft=false --latest=false}
Assert-TabbiFiles (Get-TabbiRelease $channel) ($technical+$pointers)
