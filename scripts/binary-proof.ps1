param(
 [Parameter(Mandatory)][Security.Cryptography.X509Certificates.X509Certificate2]$Certificate,
 [Parameter(Mandatory)][ValidateSet('core','host')][string]$Component,
 [Parameter(Mandatory)][string]$Version,
 [Parameter(Mandatory)][string]$Binary,
 [Parameter(Mandatory)][string]$Destination
)
$ErrorActionPreference='Stop'
$base=Join-Path (Split-Path $Destination) ([guid]::NewGuid().ToString("N"))
try {
 @{format='Tabbi.binary.1';protocol=1;component=$Component;version=$Version;target='win-x64';sha256=(Get-FileHash -LiteralPath $Binary).Hash} |
    ConvertTo-Json -Compress |Set-Content "$base.json" -Encoding utf8NoBOM
 & "$PSScriptRoot/sign-catalog.ps1" -Json "$base.json" -Destination "$base.p7m" -Certificate $Certificate
 [IO.File]::WriteAllText($Destination,[Convert]::ToBase64String([IO.File]::ReadAllBytes("$base.p7m")))
} finally {
 foreach($file in "$base.json","$base.p7m"){if(Test-Path -LiteralPath $file){Remove-Item -LiteralPath $file}}
}
