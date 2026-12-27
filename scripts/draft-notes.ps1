# Prepare private review notes without creating a tag or publishing any files.
param([Parameter(Mandatory)][string]$Tag,[Parameter(Mandatory)][string]$Commit,[object]$Reservation)
$ErrorActionPreference='Stop'
if($Commit -cnotmatch '^[a-f0-9]{40}$' -or $Tag -cnotmatch '^v\d+\.\d+\.\d+(-beta\.\d+)?$'){throw 'Invalid revision'}
$notes=((Get-Content "$PSScriptRoot/../CHANGELOG.md" -Raw).Replace("`r","").Trim() -split "\n# ",2)[0].Trim()
if(($notes -split "\n",2)[0] -cne "# $($Tag.Substring(1))"){throw 'Check changelog version'}
$body=@"
$notes

## Private review

Windows x64 candidate at $Commit. No downloads have been approved. Hardware acceptance and production signing are pending.

- Windows Installer for per-user setup
- Portable for a writable folder with the runtime included
- Portable .NET 10 for computers with the x64 runtime already installed

Keep this draft unpublished. A protected tag build must verify and stage the release files first.
"@
if($PSBoundParameters.ContainsKey('Reservation')){
 if(!$Reservation.draft -or $Reservation.assets.Count -or $Reservation.target_commitish -cne $Commit -or
    $Reservation.prerelease -ne $Tag.Contains('-beta.') -or $Reservation.tag_name -cne $Tag -or
    $Reservation.body.Replace("`r","").Trim() -cne $body.Replace("`r","").Trim()){
  throw 'Existing draft or release requires manual review'
 }
 return
}
$body
