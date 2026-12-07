$ErrorActionPreference = "Stop"

$Root = Split-Path -Parent $PSScriptRoot
Push-Location $Root
try {
    Write-Host "Running workspace tests..." -ForegroundColor Cyan
    cargo +stable-x86_64-pc-windows-msvc test --workspace
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    Write-Host "Building tiketto (release)..." -ForegroundColor Cyan
    cargo +stable-x86_64-pc-windows-msvc build --release -p tiketto
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

    $exe = Join-Path $Root "target\release\tiketto.exe"
    Write-Host "Done! Binary: $exe" -ForegroundColor Green
} finally {
    Pop-Location
}
