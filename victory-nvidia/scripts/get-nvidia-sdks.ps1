# Fetches the NVIDIA files DLSS and DLSS frame generation need (about 70 MB) from NVIDIA's own GitHub into
# nvidia-sdk\Streamline\bin\x64 here (git-ignored), where scripts\play-foxhound.ps1 looks for them. They are
# NVIDIA's, under NVIDIA's licences (saved beside them: read them); this repository does not and may not carry
# them, so each person gets them from NVIDIA directly. Get-NVIDIA-DLSS.cmd in the repository's folder runs this.
# Nothing of NVIDIA's is needed to build the layer: the files are loaded when the game runs.
param(
    [string]$StreamlineTag = 'v2.14.16',
    # Another folder for them than nvidia-sdk here (`victory get-dlss` names one under %LOCALAPPDATA%\victory).
    [string]$To = '',
    [switch]$DlssOnly,
    [switch]$ReportProgress
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false  # curl failures are handled below
if ([Console]::IsOutputRedirected) { [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false) }
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12
$sdk = if ($To) { $To } else { Join-Path (Resolve-Path (Join-Path $PSScriptRoot '..')).Path 'nvidia-sdk' }
$sl = Join-Path $sdk 'Streamline'
$bin = Join-Path $sl 'bin\x64'
# What is loaded when the game runs: Streamline's interposer and plugins, DLSS and the frame generation model.
$dlls = 'sl.interposer.dll', 'sl.common.dll', 'sl.dlss.dll', 'nvngx_dlss.dll'
if (!$DlssOnly) { $dlls += 'sl.dlss_g.dll', 'sl.reflex.dll', 'sl.pcl.dll', 'nvngx_dlssg.dll' }

function Write-Failure([string]$Stage, [Exception]$Failure) {
    Write-Host "  $Stage failed."
    for ($cause = $Failure; $null -ne $cause; $cause = $cause.InnerException) {
        $code = if ($cause -is [Net.WebException]) { $cause.Status } else { '0x{0:X8}' -f $cause.HResult }
        Write-Host "    [$code] $($cause.Message)"
    }
}

function Write-DownloadProgress([string]$Phase, [long]$Received = 0, [long]$Total = 0) {
    if (!$ReportProgress) { return }
    $line = ('WTF_DOWNLOAD', $Phase, $Received, $Total) -join [char]9
    [Console]::Out.WriteLine($line)
    [Console]::Out.Flush()
}

function Copy-DownloadStream([IO.Stream]$From, [IO.Stream]$Into, [string]$Phase, [long]$Received, [long]$Total) {
    if (!$ReportProgress -or !$Phase) {
        $From.CopyTo($Into)
        return
    }
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $buffer = [byte[]]::new(128KB)
    while (($read = $From.Read($buffer, 0, $buffer.Length)) -gt 0) {
        $Into.Write($buffer, 0, $read)
        $Received += $read
        if ($timer.ElapsedMilliseconds -ge 250) {
            Write-DownloadProgress $Phase $Received $Total
            $timer.Restart()
        }
    }
    Write-DownloadProgress $Phase $Received $Total
}

function Get-ArchiveLength([string]$Path) {
    $headers = Get-Content -LiteralPath $Path -Raw -ErrorAction SilentlyContinue
    if ($headers) {
        # curl writes redirect and proxy responses too. Use the final response.
        $response = ($headers.TrimEnd() -split '\r?\n\r?\n')[-1]
        if ($response -match '^HTTP/\S+\s+200(?:\s|$)' -and $response -match '(?im)^content-length:[ \t]*([0-9]+)[ \t]*\r?$') {
            return [long]$Matches[1]
        }
    }
    return 0L
}

function Invoke-CurlDownload([string]$Curl, [string]$Url, [string]$Part) {
    $options = @('--location', '--fail', '--silent', '--show-error', '--connect-timeout', '30', '--max-time', '600')
    if (!$ReportProgress) {
        & $Curl @options --output $Part -- $Url
        return $LASTEXITCODE
    }

    $headers = "$Part.headers"
    Remove-Item -LiteralPath $headers -ErrorAction SilentlyContinue
    $start = [Diagnostics.ProcessStartInfo]::new()
    $start.FileName = $Curl
    $start.Arguments = ($options -join ' ') + (' --dump-header "{0}" --output "{1}" -- "{2}"' -f $headers, $Part, ([uri]$Url).AbsoluteUri)
    $start.UseShellExecute = $false
    $start.CreateNoWindow = $true
    $start.RedirectStandardError = $true
    $process = [Diagnostics.Process]::Start($start)
    try {
        $stderr = $process.StandardError.ReadToEndAsync()
        $received = 0L
        $total = 0L
        do {
            $exited = $process.WaitForExit(250)
            $file = Get-Item -LiteralPath $Part -ErrorAction SilentlyContinue
            $bytes = if ($file) { $file.Length } else { 0L }
            $length = if ($total) { $total } else { Get-ArchiveLength $headers }
            if ($bytes -ne $received -or $length -ne $total) {
                $received = $bytes
                $total = $length
                Write-DownloadProgress 'curl' $received $total
            }
        } until ($exited)
        [Console]::Error.Write($stderr.GetAwaiter().GetResult())
        return $process.ExitCode
    } finally {
        # A monitoring error should not leave curl writing during a retry.
        if (!$process.HasExited) {
            try { $process.Kill(); $process.WaitForExit() }
            catch [InvalidOperationException] { if (!$process.HasExited) { throw } }
        }
        $process.Dispose()
        Remove-Item -LiteralPath $headers -ErrorAction SilentlyContinue
    }
}

# Use the Windows PowerShell HTTP stack as a fallback for curl's proxy and TLS settings.
function Get-File([string]$Url, [string]$To) {
    New-Item -ItemType Directory -Force (Split-Path $To) -ErrorAction Stop | Out-Null
    $part = "$To.part"
    $curl = Join-Path ([Environment]::SystemDirectory) 'curl.exe'
    try {
        Remove-Item -LiteralPath $part -ErrorAction SilentlyContinue
        $downloaded = $false
        if (Test-Path -LiteralPath $curl -PathType Leaf) {
            Write-Host '  Downloading the archive with curl.exe ...'
            Write-DownloadProgress 'curl'
            try {
                $code = Invoke-CurlDownload $curl $Url $part
                $downloaded = $code -eq 0
                if (!$downloaded) { Write-Host "  curl.exe exited with code $code." }
            } catch { Write-Failure 'Running curl.exe' $_.Exception }
        }
        if (!$downloaded) {
            Remove-Item -LiteralPath $part -ErrorAction SilentlyContinue
            Write-Host '  Downloading the archive with Windows PowerShell ...'
            Write-DownloadProgress 'powershell'
            $request = [Net.HttpWebRequest]::Create($Url)
            $request.UserAgent = 'get-nvidia-sdks'
            $request.Timeout = 600000
            $request.ReadWriteTimeout = 600000
            $response = $request.GetResponse()
            try {
                $total = [Math]::Max(0L, $response.ContentLength)
                Write-DownloadProgress 'powershell' 0 $total
                $file = [IO.File]::Create($part)
                try { Copy-DownloadStream ($response.GetResponseStream()) $file 'powershell' 0 $total }
                finally { $file.Dispose() }
            } finally { $response.Close() }
        }
        Move-Item -LiteralPath $part -Destination $To -Force -ErrorAction Stop
    } finally {
        Remove-Item -LiteralPath $part -ErrorAction SilentlyContinue
    }
}

# Bytes first..last of a URL.
function Get-Range([string]$Url, [long]$First, [long]$Last, [long]$Received = 0, [long]$Total = 0) {
    $q = [Net.HttpWebRequest]::Create($Url)
    $q.UserAgent = 'get-nvidia-sdks'
    $q.Timeout = 30000
    $q.ReadWriteTimeout = 30000
    $q.AddRange($First, $Last)
    $r = $q.GetResponse()
    try {
        if ([int]$r.StatusCode -ne 206) { throw 'the server does not give parts of the file' }
        $m = [IO.MemoryStream]::new()
        try {
            $phase = if ($Total -gt 0) { 'range' } else { '' }
            Copy-DownloadStream ($r.GetResponseStream()) $m $phase $Received $Total
            , $m.ToArray()
        } finally { $m.Dispose() }
    } finally { $r.Close() }
}

# Takes the named files out of a zip on a server without downloading the whole zip: its directory is at
# its end, and each file in it can be asked for by its place. $Want: a regex on the paths in the zip.
# Each goes into $Into under the part of its path after the SDK's top folder.
function Get-FromZip([string]$Url, [string]$Want, [string]$Into) {
    # Where the file really is (the download address redirects), and how long it is.
    $h = [Net.HttpWebRequest]::Create($Url); $h.Method = 'HEAD'; $h.UserAgent = 'get-nvidia-sdks'; $h.Timeout = 30000
    $r = $h.GetResponse(); $real = $r.ResponseUri.AbsoluteUri; $length = $r.ContentLength; $r.Close()
    $tailLen = [Math]::Min($length, 2MB)
    $tail = Get-Range $real ($length - $tailLen) ($length - 1)
    $end = -1
    for ($i = $tail.Length - 22; $i -ge 0; $i--) {
        if ($tail[$i] -eq 0x50 -and $tail[$i + 1] -eq 0x4b -and $tail[$i + 2] -eq 5 -and $tail[$i + 3] -eq 6) { $end = $i; break }
    }
    if ($end -lt 0) { throw 'no zip directory found' }
    $dirSize = [BitConverter]::ToUInt32($tail, $end + 12)
    $dirAt = [BitConverter]::ToUInt32($tail, $end + 16)
    if ($dirAt -eq [uint32]::MaxValue) { throw 'a zip64 archive' }
    $dir = if ($dirAt -ge $length - $tailLen) {
        $from = [int]($dirAt - ($length - $tailLen)); , $tail[$from..($from + $dirSize - 1)]
    } else { Get-Range $real $dirAt ($dirAt + $dirSize - 1) }
    $entries = [Collections.Generic.List[object]]::new()
    $total = 0L
    $at = 0
    while ($at + 46 -le $dir.Length -and [BitConverter]::ToUInt32($dir, $at) -eq 0x02014b50) {
        $method = [BitConverter]::ToUInt16($dir, $at + 10)
        $packed = [BitConverter]::ToUInt32($dir, $at + 20)
        $size = [BitConverter]::ToUInt32($dir, $at + 24)
        $nameLen = [BitConverter]::ToUInt16($dir, $at + 28)
        $extraLen = [BitConverter]::ToUInt16($dir, $at + 30)
        $noteLen = [BitConverter]::ToUInt16($dir, $at + 32)
        $headerAt = [BitConverter]::ToUInt32($dir, $at + 42)
        $name = [Text.Encoding]::UTF8.GetString($dir, $at + 46, $nameLen)
        $at += 46 + $nameLen + $extraLen + $noteLen
        if ($name -notmatch $Want) { continue }
        $last = [Math]::Min($length - 1, [long]$headerAt + 30 + $nameLen + 2048 + $packed - 1)
        $entries.Add([pscustomobject]@{
            Name = $name; Method = $method; Packed = $packed; Size = $size; First = $headerAt; Last = $last
        })
        $total += $last - $headerAt + 1
    }

    $received = 0L
    if ($entries.Count) { Write-DownloadProgress 'range' 0 $total }
    foreach ($entry in $entries) {
        # The file's own header (its extra field may be longer than the directory's), then its bytes.
        $piece = Get-Range $real $entry.First $entry.Last $received $total
        $received += $piece.Length
        $name = $entry.Name
        $packed = $entry.Packed
        $method = $entry.Method
        $size = $entry.Size
        if ([BitConverter]::ToUInt32($piece, 0) -ne 0x04034b50) { throw "no file header for $name" }
        $dataAt = 30 + [BitConverter]::ToUInt16($piece, 26) + [BitConverter]::ToUInt16($piece, 28)
        if ($dataAt + $packed -gt $piece.Length) { throw "the header of $name is longer than expected" }
        $out = [IO.MemoryStream]::new()
        if ($method -eq 0) { $out.Write($piece, $dataAt, [int]$packed) }
        elseif ($method -eq 8) {
            $in = [IO.MemoryStream]::new($piece, $dataAt, [int]$packed)
            $z = [IO.Compression.DeflateStream]::new($in, [IO.Compression.CompressionMode]::Decompress)
            $z.CopyTo($out); $z.Close()
        } else { throw "$name is packed in a way this script does not know ($method)" }
        if ($out.Length -ne $size) { throw "$name came out $($out.Length) bytes long, not $size" }
        $rel = ($name -replace '^.*?(?=(bin/x64/|license\.txt$))', '') -replace '/', '\'
        $to = Join-Path $Into $rel
        New-Item -ItemType Directory -Force (Split-Path $to) | Out-Null
        $part = "$to.part"
        [IO.File]::WriteAllBytes($part, $out.ToArray())
        Move-Item -LiteralPath $part -Destination $to -Force -ErrorAction Stop
        Write-Host ("  {0}  {1:N1} MB" -f $rel, ($size / 1MB))
    }
    $entries.Count
}

$features = if ($DlssOnly) { 'DLSS' } else { 'DLSS and frame generation' }
Write-Host "NVIDIA Streamline $StreamlineTag with $features, from github.com/NVIDIA-RTX/Streamline."
$missing = @($dlls | Where-Object { -not (Test-Path -LiteralPath (Join-Path $bin $_) -PathType Leaf) })
if (-not $missing) {
    Write-Host "  all there already: $bin"
} else {
    $url = "https://github.com/NVIDIA-RTX/Streamline/releases/download/$StreamlineTag/streamline-sdk-$StreamlineTag.zip"
    Write-Host "  Source: $url"
    Write-Host "  Destination: $bin"
    $names = ($dlls | ForEach-Object { [regex]::Escape($_) }) -join '|'
    $want = "(^|/)bin/x64/($names|[^/]*license[^/]*\.txt)$|^([^/]+/)?license\.txt$"
    Write-DownloadProgress 'inspect'
    try { [void](Get-FromZip $url $want $sl) }
    catch { Write-Failure 'Downloading selected files with HTTP Range' $_.Exception }
    if (@($dlls | Where-Object { -not (Test-Path -LiteralPath (Join-Path $bin $_) -PathType Leaf) })) {
        Write-Host '  Getting the whole archive instead ...'
        $zip = Join-Path $sdk "streamline-sdk-$StreamlineTag.zip"
        try { Get-File $url $zip }
        catch { Write-Failure 'Downloading the Streamline archive' $_.Exception; throw }
        $into = Join-Path $sdk 'streamline-unpacked'
        Write-DownloadProgress 'extract'
        Write-Host "  Extracting the Streamline archive to $into ..."
        try { Expand-Archive -LiteralPath $zip -DestinationPath $into -Force }
        catch { Write-Failure 'Extracting the Streamline archive' $_.Exception; throw }
        $found = Get-ChildItem -LiteralPath $into -Recurse -Filter 'sl.interposer.dll' |
            Where-Object { $_.FullName -match '\\bin\\x64\\sl\.interposer\.dll$' -and $_.FullName -notmatch '\\development\\' } |
            Select-Object -First 1
        if (-not $found) { throw 'The Streamline archive has no bin\x64\sl.interposer.dll.' }
        $top = Split-Path (Split-Path (Split-Path $found.FullName))
        New-Item -ItemType Directory -Force $bin | Out-Null
        Get-ChildItem -LiteralPath (Join-Path $top 'bin\x64') -File |
            Where-Object { $dlls -contains $_.Name -or $_.Name -match 'license.*\.txt$' } |
            Copy-Item -Destination $bin -Force
        Copy-Item -LiteralPath (Join-Path $top 'license.txt') -Destination $sl -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $into -Recurse -Force -ErrorAction SilentlyContinue
        Remove-Item -LiteralPath $zip -Force
    }
}
Write-DownloadProgress 'verify'
$still = @($dlls | Where-Object { -not (Test-Path -LiteralPath (Join-Path $bin $_) -PathType Leaf) })
if ($still) { throw "Not there after all: $($still -join ', ')" }
Write-Host "  licences: $(Join-Path $sl 'license.txt') (Streamline) and the *.license.txt files in $bin (DLSS, Reflex)"
Write-Host ''
Write-Host 'Done. They are used from the next start.'
