<#
.SYNOPSIS
    Signs kuro-ui Windows binaries (EXE, DLL) with Authenticode SHA-256 + RFC 3161 timestamp.
#>
param(
    [string[]]$Targets = @(),
    [string]$PfxPath = $env:KURO_CERT_PFX,
    [string]$PfxPassword = $env:KURO_CERT_PASSWORD,
    [string]$TimestampUrl = 'http://timestamp.digicert.com'
)

$ErrorActionPreference = 'Stop'
if ($Targets.Count -eq 0) { throw 'No targets provided' }
if (-not $PfxPath) { throw 'KURO_CERT_PFX is missing' }

$signtool = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
    Sort-Object FullName -Descending | Select-Object -First 1
if (-not $signtool) { throw 'Windows SDK signtool.exe not found' }

foreach ($target in $Targets) {
    $args = @('sign', '/fd', 'SHA256', '/f', $PfxPath)
    if ($PfxPassword) { $args += @('/p', $PfxPassword) }
    $args += @('/tr', $TimestampUrl, '/td', 'SHA256', $target)
    & $signtool.FullName @args
    if ($LASTEXITCODE -ne 0) { throw "signtool failed for $target" }
    Write-Host "[SIGNED] $target"
}
