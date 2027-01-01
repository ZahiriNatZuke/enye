# Builds both programs in release mode and gathers them in dist\Enye.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }
    $dist = Join-Path $root 'dist\Enye'
    New-Item -ItemType Directory -Force $dist | Out-Null
    Copy-Item 'target\release\enye.exe', 'target\release\enye-settings.exe' $dist -Force
    Get-ChildItem $dist | ForEach-Object { '{0,-20} {1,8:N0} KB  sha256 {2}' -f $_.Name, ($_.Length / 1KB), (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLower() }
} finally { Pop-Location }
