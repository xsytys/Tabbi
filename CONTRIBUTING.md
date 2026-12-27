# Building Tabbi

Use Windows x86-64, PowerShell 7, Git, stable Rust x86_64-pc-windows-gnu with rustfmt and clippy, MinGW-w64 with GCC, binutils and windres, NSIS 3.13, Node.js, Edge and WebView2 Runtime. Use .NET SDK 10.0.405 x64 for the optional service and release packages. Run scripts/host.ps1 before Cargo to bind both host SHA-256 digests. A core-only build without a pin disables the service.

This workspace has an isolated toolchain in .tools. Dot-source dev.ps1 in each new shell. On a clean host install the prerequisites, put mingw64\bin and the NSIS Bin directory on PATH, run `rustup toolchain install 1.101.0-x86_64-pc-windows-gnu --component clippy,rustfmt` and `rustup override set 1.101.0-x86_64-pc-windows-gnu`. See .github/workflows/windows.yml in the checkout for pinned tool archives.

```powershell
. ./dev.ps1
# Omit this clone when rebuilding from Tabbi-source.zip with the included upstream archive.
git clone --depth 1 --branch v0.6.8.1 https://github.com/OpenTabletDriver/OpenTabletDriver.git .tools/otd
./scripts/host.ps1
dotnet restore Tabbi.sln --locked-mode
dotnet run --no-restore -c Release --project receiver -- --self-test
dotnet run --no-restore -c Release --project tests/managed
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
node ui/test.cjs
cargo build --release --workspace --locked
./scripts/package.ps1 -SkipBuild
```

The GUI binary needs the matching Microsoft WebView2Loader.dll beside it. Packaging selects the x64 loader by digest and produces the runnable ZIP and per-user Setup in dist. Use a fresh extraction folder. The package check stages Setup without registry or shortcut writes and runs the extracted GUI and tray. Use scripts/icon.ps1 only to regenerate the checked-in icon from its vector geometry.

For differential tests clone the pinned upstream tree as described in docs/AUDIT.md. Then run `cargo test -p tabbi-protocols --test differential -- --ignored --nocapture`. In an interactive Windows session, `cargo test -p tabbi --lib ink_open -- --ignored` creates and releases a synthetic pen without injecting input. Install Edge and run `npm ci --ignore-scripts --prefix tests/browser`. Set `$env:NODE_PATH="$PWD/tests/browser/node_modules"` before `node ui/test.cjs --browser`.

Submit model changes with anonymized fixtures, parser tests, relevant measurements, license notices and updated parity status. Do not include user settings, serials or raw handwriting.

Run `cargo audit` and `cargo deny check` before a release. Use `./scripts/test-maintenance.ps1` with the local unpinned test build only. This exercises the real GUI and recovery in a separate Portable folder with pen output disabled. To exercise the legacy restart path, pass `-LegacyPortable dist/Tabbi-1.0.0-Portable-x64.zip` to that script when the original local preview archive is available. The test verifies its pinned hash before extraction. See the [community guidelines](CODE_OF_CONDUCT.md) and [support guide](SUPPORT.md).
