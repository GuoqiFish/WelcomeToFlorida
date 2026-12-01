# SPDX-License-Identifier: Unlicense

[CmdletBinding()]
param(
    [string]$GameDirectory = (Join-Path $PSScriptRoot '../GTA6.Xbox.v1.0.2.1-CYBERLEEK'),
    [string]$StreamlineDirectory = $env:VICTORY_STREAMLINE_DIR,
    [string]$DataDirectory = (Join-Path $env:LOCALAPPDATA 'WelcomeToFlorida/nvidia/data'),
    [string]$CacheDirectory = (Join-Path $env:LOCALAPPDATA 'WelcomeToFlorida/nvidia/cache'),
    [switch]$WarmCache,
    [switch]$OrderedStaticSamplers,
    [switch]$TextureFastQueue,
    [switch]$SdrToneCurve,
    [switch]$NativeSwapChain,
    [switch]$ImmediatePresent
)

$ErrorActionPreference = 'Stop'
$runtime = Join-Path $PSScriptRoot 'victory-nvidia/target/wtf-series-s'
$cli = Join-Path $runtime 'kelvaroq.exe'
$engine = Join-Path $runtime 'native/kelvaroq-engine.exe'
if (!(Test-Path -LiteralPath $cli -PathType Leaf) -or !(Test-Path -LiteralPath $engine -PathType Leaf)) {
    throw 'Run Build-SeriesS-DLSS.ps1 to build the NVIDIA backend and Kelvaroq CLI.'
}

$separator = [IO.Path]::DirectorySeparatorChar
$repo = [IO.Path]::GetFullPath($PSScriptRoot).TrimEnd($separator) + $separator
$data = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($DataDirectory)
$cache = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($CacheDirectory)
foreach ($path in $data, $cache) {
    if (([IO.Path]::GetFullPath($path).TrimEnd($separator) + $separator).StartsWith($repo, [StringComparison]::OrdinalIgnoreCase)) {
        throw "Use a data or cache directory outside WelcomeToFlorida ($path)."
    }
}

if (!$StreamlineDirectory) {
    $StreamlineDirectory = Join-Path $env:LOCALAPPDATA 'WelcomeToFlorida/nvidia/sdk/Streamline/bin/x64'
}
if (!$WarmCache) {
    $game = Join-Path (Resolve-Path -LiteralPath $GameDirectory).ProviderPath 'game_scarlett_master.exe'
    if (!(Test-Path -LiteralPath $game -PathType Leaf)) { throw "Game executable missing at $game." }
    foreach ($dll in 'sl.interposer.dll', 'sl.common.dll', 'sl.dlss.dll', 'nvngx_dlss.dll') {
        if (!(Test-Path -LiteralPath (Join-Path $StreamlineDirectory $dll) -PathType Leaf)) {
            throw "Streamline file $dll is missing. See the Streamline setup in README.md."
        }
    }
    $StreamlineDirectory = (Resolve-Path -LiteralPath $StreamlineDirectory).ProviderPath
}

$profilePath = Join-Path $PSScriptRoot 'victory-nvidia/scripts/wtf-series-s-dlss.txt'
$profile = Get-Content -LiteralPath $profilePath -Raw | ConvertFrom-StringData
$profile['VICTORY_DATA_DIR'] = $data
$profile['VICTORY_CACHE_DIR'] = $cache
$profile['VICTORY_STREAMLINE_DIR'] = $StreamlineDirectory
$profile['VICTORY_STREAMLINE_PRESENT'] = $(if ($NativeSwapChain) { '0' } else { '1' })
$profile['VICTORY_TEARING'] = $(if ($ImmediatePresent) { '1' } else { '0' })
if ($SdrToneCurve) {
    $profile['VICTORY_SDR_TONE_CURVE'] = '1'
}
if ($OrderedStaticSamplers) {
    $profile['VICTORY_SAMPLER_ORDER'] = '1'
}
if ($TextureFastQueue) {
    $profile['VICTORY_TEXTURE_FAST_QUEUE'] = '1'
}

$launch = [Diagnostics.ProcessStartInfo]::new()
$launch.UseShellExecute = $false
$launch.WorkingDirectory = Join-Path $runtime 'native'
if ($WarmCache) {
    $launch.FileName = $engine
    $launch.Arguments = 'warm --used --jobs 2'
} else {
    $launch.FileName = $cli
    $launch.Arguments = 'play --console series-s "{0}"' -f $game
}

# Prevent legacy renderer settings from changing this profile. Retain diagnostic inputs.
foreach ($key in @($launch.EnvironmentVariables.Keys)) {
    if ($key -match '^(VICTORY_|KELVAROQ_|RUST_LOG$)' -and $key -notin 'VICTORY_KEYS_FILE', 'VICTORY_FRAME_TRACE') {
        $launch.EnvironmentVariables.Remove($key)
    }
}
foreach ($setting in $profile.GetEnumerator()) {
    $launch.EnvironmentVariables[$setting.Key] = $setting.Value
}

$process = [Diagnostics.Process]::Start($launch)
try {
    $process.WaitForExit()
    $code = $process.ExitCode
} finally {
    $process.Dispose()
}
exit $code
