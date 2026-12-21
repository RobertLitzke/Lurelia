# The build shared by package_release.ps1 and package_stream.ps1: the dist
# profile, with this machine's folders left out of the exe.

function Invoke-PackagedBuild($root, $target) {
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE '.cargo' }
    $rustupHome = if ($env:RUSTUP_HOME) { $env:RUSTUP_HOME } else { Join-Path $env:USERPROFILE '.rustup' }
    $flags = @(
        # The last prefix that matches wins, so the widest goes first.
        "--remap-path-prefix=$env:USERPROFILE=home",
        "--remap-path-prefix=$rustupHome=rustup",
        "--remap-path-prefix=$cargoHome=cargo",
        "--remap-path-prefix=$root=lurelia",
        '-Cstrip=symbols'
    )
    $before = @($env:CARGO_ENCODED_RUSTFLAGS, $env:LUR_PACKAGED, $env:CARGO_INCREMENTAL)
    try {
        # Paths may hold spaces, so the flags are split on 0x1f.
        $env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
        $env:LUR_PACKAGED = '1'
        $env:CARGO_INCREMENTAL = '0'
        # Cargo reports on stderr, which must not stop the script.
        $ErrorActionPreference = 'Continue'
        cargo build --locked --profile dist --target-dir $target
        $code = $LASTEXITCODE
    } finally {
        $env:CARGO_ENCODED_RUSTFLAGS, $env:LUR_PACKAGED, $env:CARGO_INCREMENTAL = $before
    }
    if ($code -ne 0) { throw 'the build failed; the package is unchanged' }
}

# Whether a file holds this user's folder or the source folder as text.
function Test-LocalPath($file, $root) {
    $text = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($file))
    foreach ($p in @($env:USERPROFILE, $root)) {
        foreach ($form in @($p, $p.Replace('\', '/'), $p.Replace('\', '\\'))) {
            if ($text.IndexOf($form, [StringComparison]::OrdinalIgnoreCase) -ge 0) { return $true }
        }
    }
    $false
}
