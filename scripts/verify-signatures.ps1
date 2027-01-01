<#
.SYNOPSIS
    Verifies every EXE and DLL in -Dir is Authenticode signed and timestamped.
#>
param([string]$Dir = "$PSScriptRoot\..\dist")

$ErrorActionPreference = 'Stop'
$files = @(Get-ChildItem $Dir -File | Where-Object { $_.Extension -in '.exe', '.dll' })
if ($files.Count -eq 0) { throw "Nothing to verify in $Dir" }

foreach ($file in $files) {
    $sig = Get-AuthenticodeSignature -FilePath $file.FullName
    if ($sig.Status -in 'NotSigned', 'HashMismatch', 'NotSupportedFileFormat', 'Incompatible') {
        throw "$($file.Name): signature status $($sig.Status)"
    }
    if (-not $sig.TimeStamperCertificate) {
        throw "$($file.Name): signature is not timestamped"
    }
    Write-Host "[VERIFIED] $($file.Name)"
}
