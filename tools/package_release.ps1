# Build the copy of the game to give to other people, in dist/release/lurelia,
# and zip it beside that.
#
#   powershell -ExecutionPolicy Bypass -File tools\package_release.ps1
#
# Only files git tracks go in, so imported maps, local worlds and saves can't.
# (package_stream.ps1 copies those too; never release dist/stream.)
#
# -KeepBuild keeps target/dist-release, for a faster build next time.
# -Target DIR builds in another target folder, and keeps it.
param([switch]$KeepBuild, [string]$Target)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'packaged_build.ps1')

$root = Split-Path -Parent $PSScriptRoot
$out = Join-Path $root 'dist\release\lurelia'
$zip = Join-Path $root 'dist\release\lurelia-windows.zip'
if ($Target) { $KeepBuild = $true } else { $Target = Join-Path $root 'target\dist-release' }
# Test worlds, tracked but not part of the game.
$leaveOut = '^worlds/forest_lab/|\.py$'

$free = (Get-Item $root).PSDrive.Free / 1GB
if ($free -lt 10) { throw ("Only {0:N1} GB free; the build needs 10." -f $free) }

Push-Location $root
try {
    $dirty = @(git status --porcelain -- library worlds src crates Cargo.toml Cargo.lock)
    if ($dirty.Count) { Write-Warning "$($dirty.Count) uncommitted files: new ones are left out, edits go in as they are now." }

    Invoke-PackagedBuild $root $Target

    if (Test-Path $out) { Remove-Item $out -Recurse -Force -Confirm:$false }
    New-Item -ItemType Directory -Force $out | Out-Null
    Copy-Item (Join-Path $Target 'dist\lurelia.exe') $out
    Copy-Item 'LICENSE-MIT', 'LICENSE-APACHE' $out
    python -I tools\third_party_notices.py (Join-Path $out 'THIRD_PARTY_NOTICES.txt')
    if ($LASTEXITCODE -ne 0) { throw 'writing the notices failed' }

    foreach ($f in @(git -c core.quotepath=off ls-files -- library worlds)) {
        if ($f -match $leaveOut -or -not (Test-Path -LiteralPath $f)) { continue }
        $to = Join-Path $out $f
        [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($to)) | Out-Null
        [IO.File]::Copy((Join-Path $root $f), $to, $true)
    }

    $bad = @(Get-ChildItem $out -Recurse -File | Where-Object { $_.Name -match '^ut(99)?_' -or (Test-LocalPath $_.FullName $root) })
    if ($bad.Count) { throw "not fit to release (an imported map, or a path on this machine): $($bad.FullName -join ', ')" }

    if (Test-Path $zip) { Remove-Item $zip -Force -Confirm:$false }
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    [IO.Compression.ZipFile]::CreateFromDirectory($out, $zip, 'Optimal', $true)
} finally {
    Pop-Location
}
if (-not $KeepBuild) { Remove-Item $Target -Recurse -Force -Confirm:$false }

Write-Output "Packaged to $out"
Write-Output ("Zipped to $zip ({0:N0} MB)" -f ((Get-Item $zip).Length / 1MB))
exit 0
