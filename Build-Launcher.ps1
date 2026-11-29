# SPDX-License-Identifier: Unlicense

[CmdletBinding()]
param(
    [string]$OutputDirectory = (Join-Path $PSScriptRoot 'victory-nvidia/target/wtf-launcher')
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$manifest = Join-Path $PSScriptRoot 'victory-nvidia/Cargo.toml'
$target = 'x86_64-pc-windows-msvc'
$output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
$build = Join-Path $output 'build'

# A static MSVC CRT keeps the EXE independent of an additional VC++ runtime installation.
$savedFlags = $env:CARGO_ENCODED_RUSTFLAGS
$separator = [char]31
$flags = @()
if (!$savedFlags -and $env:RUSTFLAGS) { $flags = @($env:RUSTFLAGS -split ' +' -ne '') }
if ($savedFlags) { $flags = $savedFlags -split $separator }
$env:CARGO_ENCODED_RUSTFLAGS = ($flags + @('-C', 'target-feature=+crt-static')) -join $separator
try {
    & cargo +1.98.1 build --locked --release --manifest-path $manifest --target-dir $build --target $target --bin victory --features wtf-launcher
    if ($LASTEXITCODE -ne 0) { throw "WelcomeToFlorida launcher build failed ($LASTEXITCODE)." }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $savedFlags
}

$exe = Join-Path $output 'WelcomeToFlorida.exe'
Copy-Item -LiteralPath (Join-Path $build "$target/release/victory.exe") -Destination $exe -Force
$exe
