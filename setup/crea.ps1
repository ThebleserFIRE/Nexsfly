# Builds Nexsfly and "Nexsfly Setup.exe" without leaving this PC's folder names in the program.
#   powershell -ExecutionPolicy Bypass -File setup\crea.ps1 -Repo user/project
# -Repo turns on updates from that GitHub project. Without it they stay off.
param([string]$Repo = '', [int]$Jobs = [Math]::Max(1, [int]([Environment]::ProcessorCount / 2)))
$ErrorActionPreference = 'Stop'
if ($Repo -and $Repo -notmatch '^[\w.-]+/[\w.-]+$') { throw 'Repo must look like user/project' }
$root = Split-Path $PSScriptRoot -Parent
$cargo = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { "$env:USERPROFILE\.cargo" }
$ver = [regex]::Match([IO.File]::ReadAllText("$root\Cargo.toml"), '(?m)^version\s*=\s*"([^"]+)"').Groups[1].Value

# the last matching rule wins: from the most general to the most specific
$flags = "--remap-path-prefix=$env:USERPROFILE=home", "--remap-path-prefix=$cargo=cargo", "--remap-path-prefix=$root=nexsfly", '-Clink-arg=/PDBALTPATH:%_PDB%'
$env:CARGO_ENCODED_RUSTFLAGS = $flags -join [char]0x1f
$env:NEXSFLY_REPO = if ($Repo) { $Repo } else { $null }
Push-Location $root
try {
    & "$cargo\bin\cargo.exe" build --release -j $Jobs
    if ($LASTEXITCODE) { throw 'build failed' }
} finally { Pop-Location; $env:CARGO_ENCODED_RUSTFLAGS = $null; $env:NEXSFLY_REPO = $null }

$exe = "$root\target\release\nexsfly.exe"
$bytes = [IO.File]::ReadAllBytes($exe)
foreach ($e in [Text.Encoding]::GetEncoding(28591), [Text.Encoding]::Unicode) {
    if ($e.GetString($bytes).IndexOf("\$env:USERNAME\", [StringComparison]::OrdinalIgnoreCase) -ge 0) { throw 'the program still contains folder names of this PC' }
}
$nsis = (Get-Command makensis -ErrorAction SilentlyContinue).Source
if (-not $nsis) { $nsis = "${env:ProgramFiles(x86)}\NSIS\makensis.exe" }
Push-Location $PSScriptRoot
try {
    & $nsis /V2 "-DVER=$ver" "-DEXE=$exe" '-DOUT=Nexsfly Setup.exe' nexsfly.nsi
    if ($LASTEXITCODE) { throw 'installer failed' }
} finally { Pop-Location }
"Done: $PSScriptRoot\Nexsfly Setup.exe ($ver)"
if ($Repo) { "Updates: $Repo" } else { 'Updates: off' }
