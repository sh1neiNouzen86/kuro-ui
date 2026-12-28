param(
    [switch]$Clean,
    [switch]$RunDemo
)

$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path "$PSScriptRoot\..").Path
$DistDir = Join-Path $RepoRoot 'dist'
$TargetRelease = Join-Path $RepoRoot 'target\release'

Push-Location $RepoRoot
try {
    if ($Clean) {
        cargo clean
        if (Test-Path $DistDir) { Remove-Item $DistDir -Recurse -Force }
    }

    Write-Host "`n=== [1] Running Rust unit tests ===" -ForegroundColor Cyan
    cargo test --workspace
    if ($LASTEXITCODE -ne 0) { throw "cargo test failed" }

    Write-Host "`n=== [2] Building release workspace (kuro-demo.exe + kuro_ui_ffi.dll) ===" -ForegroundColor Cyan
    cargo build --workspace --release
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

    if (Test-Path $DistDir) { Remove-Item $DistDir -Recurse -Force }
    New-Item -ItemType Directory -Path "$DistDir\sdk\include" -Force | Out-Null
    Copy-Item "$TargetRelease\kuro-demo.exe"       "$DistDir\" -Force
    Copy-Item "$TargetRelease\kuro_ui_ffi.dll"     "$DistDir\" -Force
    Copy-Item "$TargetRelease\kuro_ui_ffi.dll.lib" "$DistDir\sdk\" -Force
    Copy-Item "$RepoRoot\crates\kuro-ffi\include\kuro_ui.h" "$DistDir\sdk\include\" -Force

    Write-Host "`n=== [3] Running C99 ABI smoke test ===" -ForegroundColor Cyan
    $gcc = Get-Command gcc -ErrorAction SilentlyContinue
    if ($gcc) {
        $smoke = Join-Path $env:TEMP 'kuro_c_smoke.exe'
        & gcc -std=c99 -Wall -Wextra -Werror `
            -I "$RepoRoot\crates\kuro-ffi\include" `
            "$RepoRoot\tests\c_abi_smoke.c" `
            "$TargetRelease\kuro_ui_ffi.dll" `
            -o $smoke
        if ($LASTEXITCODE -ne 0) { throw "C ABI compile failed" }
        $old = $env:PATH
        $env:PATH = "$TargetRelease;$env:PATH"
        try {
            & $smoke
            if ($LASTEXITCODE -ne 0) { throw "C ABI smoke test failed" }
        } finally {
            $env:PATH = $old
            Remove-Item $smoke -Force -ErrorAction SilentlyContinue
        }
    }

    Write-Host "`n=== DIST ARTIFACTS ===" -ForegroundColor Green
    Get-ChildItem $DistDir -Recurse -File | Select-Object FullName, Length | Format-Table -AutoSize

    if ($RunDemo) {
        Start-Process "$DistDir\kuro-demo.exe"
    }
} finally {
    Pop-Location
}
