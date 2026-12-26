$env:DOTNET_CLI_TELEMETRY_OPTOUT='1'
$env:DOTNET_NOLOGO='1'
if (Test-Path "$PSScriptRoot/.tools/net10/dotnet.exe") {
  $env:DOTNET_ROOT="$PSScriptRoot/.tools/net10"
  $env:PATH="$env:DOTNET_ROOT;$env:PATH"
}
if (Test-Path "$PSScriptRoot\.tools\cargo\bin\cargo.exe") {
  $env:RUSTUP_HOME="$PSScriptRoot\.tools\rustup"
  $env:CARGO_HOME="$PSScriptRoot\.tools\cargo"
  $env:Path="$env:CARGO_HOME\bin;$env:Path"
}
$env:PATH+=";$(rustc --print sysroot)\lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained"
if (Test-Path "$PSScriptRoot\.tools\mingw64\bin\as.exe") { $env:PATH="$PSScriptRoot\.tools\mingw64\bin;$env:PATH" }
