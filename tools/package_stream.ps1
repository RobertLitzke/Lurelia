# Build the copy of the game that Sunshine streams, in dist/stream
# (docs/STREAMING.md). It has its own exe, library and worlds, so builds and
# edits in this checkout don't change it until this is run again.
#
#   powershell -ExecutionPolicy Bypass -File tools\package_stream.ps1
#
# -KeepBuild keeps target/stream, for a faster build next time (1 GB or more).
param([switch]$KeepBuild)
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'dist\stream'
$exe = Join-Path $out 'lurelia.exe'
$target = Join-Path $root 'target\stream'

function Assert-NotRunning {
    if (Get-Process lurelia -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }) {
        throw "The streamed game is running from $out. Quit it first."
    }
}

function Copy-Data($rel) {
    # /MIR also removes what is gone from the source, so each call is given
    # one data folder and never $out itself, which holds the saves.
    robocopy (Join-Path $root $rel) (Join-Path $out $rel) /MIR /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "copying $rel failed (robocopy $LASTEXITCODE)" }
}

Assert-NotRunning
$free = (Get-Item $root).PSDrive.Free / 1GB
if ($free -lt 10) { throw ("Only {0:N1} GB free; the build needs 10." -f $free) }

Push-Location $root
try {
    cargo build --locked --profile dist --target-dir $target
    if ($LASTEXITCODE -ne 0) { throw 'the build failed; dist/stream is unchanged' }

    Assert-NotRunning
    New-Item -ItemType Directory -Force $out | Out-Null
    Copy-Item (Join-Path $target 'dist\lurelia.exe') $exe -Force
    Copy-Data 'library'
    Copy-Data 'worlds'
    if (Test-Path (Join-Path $root 'local\worlds')) { Copy-Data 'local\worlds' }

    # The saves start as a copy of the main game's and are separate after
    # that: an older build saving over newer files would drop what it doesn't
    # know, and two copies of the game in one world would overwrite each other.
    $saves = Join-Path $out 'saves'
    if (-not (Test-Path $saves) -and (Test-Path (Join-Path $root 'saves'))) {
        Copy-Item (Join-Path $root 'saves') $saves -Recurse
    }
} finally {
    Pop-Location
}

if (-not $KeepBuild) { Remove-Item $target -Recurse -Force -Confirm:$false }

Write-Output "Packaged to $out"
Write-Output 'In Sunshine (Applications, Add New):'
Write-Output "  Command:            `"$exe`" --stream"
Write-Output "  Working directory:  $out"
exit 0
