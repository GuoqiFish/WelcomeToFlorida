# SPDX-License-Identifier: Unlicense

[CmdletBinding()]
param(
    [string]$OutputDirectory = (Join-Path $PSScriptRoot 'victory-nvidia/target/wtf-launcher'),
    [string]$LarpRuntimePackageDirectory = (Join-Path $env:LOCALAPPDATA 'WelcomeToFlorida/larp-runtime-source/v1.1.6/bin')
)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$manifest = Join-Path $PSScriptRoot 'victory-nvidia/Cargo.toml'
$larpManifest = Join-Path $PSScriptRoot 'victory-nvidia/larp/Cargo.toml'
$target = 'x86_64-pc-windows-msvc'
$output = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory)
$build = Join-Path $output 'build'
$larpBuild = Join-Path $output 'larp-build'
$larpRuntime = Join-Path $env:LOCALAPPDATA 'WelcomeToFlorida/larp-runtime'
$larpShaderReplace = Join-Path $larpRuntime 'shader-replace-c048b3a54c'
$larpFsrRuntime = Join-Path $larpRuntime 'fsr-v1.1.6'
$larpPackageDirectory = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($LarpRuntimePackageDirectory)
$larpShaderReplaceSource = Join-Path $larpPackageDirectory 'shader-replace'
$larpFsrSource = Join-Path $larpPackageDirectory 'fsr'
$nugetPackages = if ($env:NUGET_PACKAGES) { $env:NUGET_PACKAGES } else { Join-Path $env:USERPROFILE '.nuget/packages' }
$larpAgilityPackage = Join-Path $nugetPackages 'microsoft.direct3d.d3d12/1.620.2'
$larpAgilitySource = Join-Path $larpAgilityPackage 'build/native/bin/x64'

function Test-LarpRuntimeDirectoryMatches {
    param(
        [string]$SourceDirectory,
        [string]$InstalledDirectory
    )

    if (!(Test-Path -LiteralPath $SourceDirectory -PathType Container) -or !(Test-Path -LiteralPath $InstalledDirectory -PathType Container)) {
        return $false
    }

    $sourceRoot = [System.IO.Path]::GetFullPath($SourceDirectory).TrimEnd([char[]]@('\', '/'))
    $sourceFiles = @(Get-ChildItem -LiteralPath $sourceRoot -File -Recurse -Force)
    $installedFiles = @(Get-ChildItem -LiteralPath $InstalledDirectory -File -Recurse -Force)
    if ($sourceFiles.Count -eq 0 -or $sourceFiles.Count -ne $installedFiles.Count) {
        return $false
    }

    foreach ($sourceFile in $sourceFiles) {
        $relativePath = $sourceFile.FullName.Substring($sourceRoot.Length).TrimStart([char[]]@('\', '/'))
        $installedFile = Join-Path $InstalledDirectory $relativePath
        if (!(Test-Path -LiteralPath $installedFile -PathType Leaf)) {
            return $false
        }
        if ((Get-FileHash -LiteralPath $sourceFile.FullName -Algorithm SHA256).Hash -ne (Get-FileHash -LiteralPath $installedFile -Algorithm SHA256).Hash) {
            return $false
        }
    }

    return $true
}

function Install-LarpRuntimeDirectory {
    param(
        [string]$SourceDirectory,
        [string]$DestinationDirectory,
        [string]$Description
    )

    $sourceFiles = @()
    if (Test-Path -LiteralPath $SourceDirectory -PathType Container) {
        $sourceFiles = @(Get-ChildItem -LiteralPath $SourceDirectory -File -Recurse -Force)
    }
    if ($sourceFiles.Count -eq 0) {
        throw "Larp $Description files are missing. Supply a v1.1.6 package bin directory with -LarpRuntimePackageDirectory or install them at $SourceDirectory"
    }
    if (Test-LarpRuntimeDirectoryMatches -SourceDirectory $SourceDirectory -InstalledDirectory $DestinationDirectory) {
        return
    }

    $parent = Split-Path -Parent $DestinationDirectory
    New-Item -ItemType Directory -Path $parent -Force | Out-Null
    $staging = Join-Path $parent ((Split-Path -Leaf $DestinationDirectory) + '-' + [Guid]::NewGuid().ToString('N'))
    $backup = Join-Path $parent ((Split-Path -Leaf $DestinationDirectory) + '-previous-' + [Guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Path $staging | Out-Null
    try {
        foreach ($item in Get-ChildItem -LiteralPath $SourceDirectory -Force) {
            Copy-Item -LiteralPath $item.FullName -Destination $staging -Recurse -Force
        }
        if (!(Test-LarpRuntimeDirectoryMatches -SourceDirectory $SourceDirectory -InstalledDirectory $staging)) {
            throw "The staged Larp $Description directory does not match its v1.1.6 package source."
        }

        $hadInstalledDirectory = Test-Path -LiteralPath $DestinationDirectory
        if ($hadInstalledDirectory) {
            Move-Item -LiteralPath $DestinationDirectory -Destination $backup
        }
        try {
            Move-Item -LiteralPath $staging -Destination $DestinationDirectory
        } catch {
            if ($hadInstalledDirectory -and (Test-Path -LiteralPath $backup)) {
                Move-Item -LiteralPath $backup -Destination $DestinationDirectory
            }
            throw
        }
        if ($hadInstalledDirectory -and (Test-Path -LiteralPath $backup)) {
            Remove-Item -LiteralPath $backup -Recurse -Force -ErrorAction SilentlyContinue
        }
    } finally {
        if (Test-Path -LiteralPath $staging) {
            Remove-Item -LiteralPath $staging -Recurse -Force
        }
    }
}

Install-LarpRuntimeDirectory -SourceDirectory $larpShaderReplaceSource -DestinationDirectory $larpShaderReplace -Description 'shader replacements'
Install-LarpRuntimeDirectory -SourceDirectory $larpFsrSource -DestinationDirectory $larpFsrRuntime -Description 'FSR runtime'

$agilityFiles = @('D3D12Core.dll', 'd3d12SDKLayers.dll')
$missingAgilityFiles = @($agilityFiles | Where-Object { !(Test-Path -LiteralPath (Join-Path $larpAgilitySource $_) -PathType Leaf) })
if ($missingAgilityFiles.Count -gt 0) {
    $dotnet = Get-Command dotnet -ErrorAction SilentlyContinue
    if (!$dotnet) {
        throw 'The Microsoft Direct3D 12 Agility SDK 1.620.2 runtime is missing, and dotnet is unavailable to restore it.'
    }
    $restoreDirectory = Join-Path $env:TEMP 'WelcomeToFlorida-larp-agility-1.620.2'
    New-Item -ItemType Directory -Path $restoreDirectory -Force | Out-Null
    $restoreProject = Join-Path $restoreDirectory 'AgilityRuntime.csproj'
    if (!(Test-Path -LiteralPath $restoreProject -PathType Leaf)) {
        @'
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFramework>net8.0</TargetFramework>
  </PropertyGroup>
  <ItemGroup>
    <PackageReference Include="Microsoft.Direct3D.D3D12" Version="1.620.2" />
  </ItemGroup>
</Project>
'@ | Set-Content -LiteralPath $restoreProject -Encoding utf8
    }
    & dotnet restore $restoreProject --verbosity minimal
    if ($LASTEXITCODE -ne 0) { throw "Agility SDK restore failed ($LASTEXITCODE)." }
    $missingAgilityFiles = @($agilityFiles | Where-Object { !(Test-Path -LiteralPath (Join-Path $larpAgilitySource $_) -PathType Leaf) })
    if ($missingAgilityFiles.Count -gt 0) {
        throw "The restored Microsoft Direct3D 12 package is incomplete: $($missingAgilityFiles -join ', ')"
    }
}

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

    & cargo +1.98.1 build --locked --release --manifest-path $larpManifest --target-dir $larpBuild --target $target --bin larp
    if ($LASTEXITCODE -ne 0) { throw "Larp runtime build failed ($LASTEXITCODE)." }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $savedFlags
}

$exe = Join-Path $output 'WelcomeToFlorida.exe'
Copy-Item -LiteralPath (Join-Path $build "$target/release/victory.exe") -Destination $exe -Force
$larpExe = Join-Path $output 'larp.exe'
Copy-Item -LiteralPath (Join-Path $larpBuild "$target/release/larp.exe") -Destination $larpExe -Force
Copy-Item -LiteralPath (Join-Path $PSScriptRoot 'victory-nvidia/larp/LICENSE') -Destination (Join-Path $output 'LARP-LICENSE.txt') -Force
$d3d12Runtime = Join-Path $output 'D3D12'
New-Item -ItemType Directory -Path $d3d12Runtime -Force | Out-Null
foreach ($file in $agilityFiles) {
    Copy-Item -LiteralPath (Join-Path $larpAgilitySource $file) -Destination (Join-Path $d3d12Runtime $file) -Force
}
Copy-Item -LiteralPath (Join-Path $larpAgilityPackage 'LICENSE.txt') -Destination (Join-Path $output 'Microsoft-Direct3D-12-LICENSE.txt') -Force
Copy-Item -LiteralPath (Join-Path $larpAgilityPackage 'LICENSE-CODE.txt') -Destination (Join-Path $output 'Microsoft-Direct3D-12-LICENSE-CODE.txt') -Force

$exe
