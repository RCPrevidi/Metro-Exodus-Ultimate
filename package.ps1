# package.ps1: builds the add-on and makes dist\Metro-Exodus-Ultimate-<version>.zip.
#   powershell -NoProfile -ExecutionPolicy Bypass -File package.ps1
# Needs Rust (https://rustup.rs) with the MSVC toolchain and the Visual Studio C++ build tools. Only dist\ and target\ are
# written. The folder names of this computer are kept out of the DLL (--remap-path-prefix).
$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$name = 'Metro Exodus Ultimate'
$version = [regex]::Match([IO.File]::ReadAllText("$root\companion\Cargo.toml"), '(?m)^version = "(\d+\.\d+(\.[1-9]\d*)?)').Groups[1].Value

$cargo = Get-Command cargo -ErrorAction SilentlyContinue
$cargo = if ($cargo) { $cargo.Source } else { "$env:USERPROFILE\.cargo\bin\cargo.exe" }
if (-not (Test-Path -LiteralPath $cargo)) { throw 'cargo was not found: install Rust from https://rustup.rs' }

# the last one that fits wins, so the project's own folder comes last
$sep = [string][char]0x1f
$crates = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$crates=cargo", "--remap-path-prefix=$root=.") -join $sep
$env:CARGO_TARGET_DIR = "$root\target"
Push-Location $root
try { & $cargo build --release --locked; if ($LASTEXITCODE -ne 0) { throw "cargo ended with $LASTEXITCODE" } } finally { Pop-Location }

$out = "$root\dist\$name"
New-Item -ItemType Directory -Force $out | Out-Null
Copy-Item "$root\target\release\metro_exodus_ultimate.dll" "$out\MetroExodusUltimate.dll"
# text files with Windows line ends
$utf8 = New-Object Text.UTF8Encoding $false
$texts = [ordered]@{
    "package\$name.cmd" = "$name.cmd"
    'package\MetroExodusUltimate.ini' = 'MetroExodusUltimate.ini'
    'package\XR_APILAYER_NISHIRASU_metro_exodus_ultimate.json' = 'XR_APILAYER_NISHIRASU_metro_exodus_ultimate.json'
    'package\README.txt' = 'README.txt'
    'CHANGELOG.md' = 'CHANGELOG.txt'
    'LICENSE' = 'LICENSE.txt'
    'NOTICE' = 'NOTICE.txt'
    'CREDITS.md' = 'CREDITS.txt'
    'THIRD-PARTY-LICENSES.txt' = 'THIRD-PARTY-LICENSES.txt'
}
foreach ($t in $texts.GetEnumerator()) {
    $s = [IO.File]::ReadAllText("$root\$($t.Key)").Replace("`r`n", "`n").Replace("`n", "`r`n")
    [IO.File]::WriteAllText("$out\$($t.Value)", $s, $utf8)
}
# the knife's sounds, byte for byte
$sounds = @('knife_swing.wav', 'knife_thrust.wav', 'knife_pull.wav', 'knife_draw.wav', 'knife_flip.wav', 'knife_hit.wav')
foreach ($w in $sounds) { Copy-Item "$root\package\$w" "$out\$w" }

# only these files, under one folder, with the forward slashes a zip asks for
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$zip = "$root\dist\Metro-Exodus-Ultimate-$version.zip"
$z = [IO.Compression.ZipArchive]::new([IO.File]::Create($zip), [IO.Compression.ZipArchiveMode]::Create)
try {
    foreach ($f in @('MetroExodusUltimate.dll') + @($texts.Values) + $sounds) {
        [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($z, "$out\$f", "$name/$f", [IO.Compression.CompressionLevel]::Optimal)
    }
} finally { $z.Dispose() }
Get-FileHash $zip, "$out\MetroExodusUltimate.dll" -Algorithm SHA256 | ForEach-Object { '{0}  {1}' -f $_.Hash.ToLower(), (Split-Path $_.Path -Leaf) }
