# Use a reviewed checkout of OpenTabletDriver/Plugin-Repository.
param([string]$Repository='.tools/plugin-repository')
$ErrorActionPreference='Stop'
$revision=git -C $Repository rev-parse HEAD
if($LASTEXITCODE -or (git -C $Repository status --porcelain)){throw 'Expected a clean checkout'}
$all=foreach($file in Get-ChildItem "$Repository/Repository" -Recurse -Filter *.json){
    $p=Get-Content $file.FullName -Raw -Encoding utf8 | ConvertFrom-Json
    if($p.RepositoryUrl -cnotmatch '^https://github\.com/[a-zA-Z0-9._-]+/[a-zA-Z0-9._-]+(/tree/main|/)?$'){throw $p.RepositoryUrl}
    [pscustomobject][ordered]@{
        name=$p.Name
        author=if($p.Creator){$p.Creator}else{$p.Owner}
        owner=$p.Owner
        url=$p.RepositoryUrl
        version=$p.PluginVersion
        min=$p.SupportedDriverVersion
        max=$p.MaxSupportedDriverVersion
        license=$p.LicenseIdentifier
    }
}
$items=foreach($group in $all | Group-Object name | Sort-Object Name){
    $group.Group | Sort-Object @{Expression={[version]$_.min};Descending=$true},@{Expression={[version]$_.version};Descending=$true} | Select-Object -First 1
}
[ordered]@{revision=$revision;items=@($items)} | ConvertTo-Json -Depth 4 -EscapeHandling EscapeHtml | Set-Content ui/catalog.json -Encoding utf8NoBOM
Copy-Item "$Repository/LICENSE" licenses/OTD-Plugin-Repository-MIT.txt
