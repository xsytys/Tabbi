# Only change a clean CI checkout. A release tag is the single version input.
param([Parameter(Mandatory)][ValidatePattern('^v(0|[1-9][0-9]{0,4})(\.(0|[1-9][0-9]{0,4})){2}(-beta\.[1-9][0-9]{0,5})?$')][string]$Tag)
$ErrorActionPreference='Stop'
if($env:GITHUB_ACTIONS -ne 'true'){throw 'Use only in an isolated CI checkout'}
$v=$Tag.Substring(1)
$old=(Select-String '^version = "([^"]+)"' crates/driver/Cargo.toml).Matches.Groups[1].Value
if(!$old){throw 'Version'}
foreach($file in 'crates/gui/Cargo.toml','crates/driver/Cargo.toml','service/Tabbi.Service.csproj','service/Program.cs','scripts/Tabbi.nsi','scripts/package.ps1'){
 $s=Get-Content $file -Raw
 if(!$s.Contains($old)){throw "No previous version in $file"}
 [IO.File]::WriteAllText((Resolve-Path $file).Path,$s.Replace($old,$v))
}
$lock=Get-Content Cargo.lock -Raw
$lock=$lock -replace '(?m)(^name = "tabbi(?:-gui)?"\r?\nversion = ")[^"]+"',('${1}'+$v+'"')
[IO.File]::WriteAllText((Resolve-Path Cargo.lock).Path,$lock)
