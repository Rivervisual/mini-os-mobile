<#
.SYNOPSIS
    Boot rust-os-mi8937.img langsung ke RAM Redmi 3S via fastboot boot (0% risiko brick).
#>

$ErrorActionPreference = "Stop"

$DevDir = Split-Path -Parent $PSScriptRoot
$WorkspaceRoot = Split-Path -Parent (Split-Path -Parent (Split-Path -Parent $DevDir))
$Fastboot = Join-Path $WorkspaceRoot "04-mini-os\tools\platform-tools\fastboot.exe"
$BootImg = Join-Path $DevDir "images\rust-os-mi8937.img"

if (-not (Test-Path $Fastboot)) {
    Write-Error "fastboot.exe tidak ditemukan di: $Fastboot"
}
if (-not (Test-Path $BootImg)) {
    Write-Error "rust-os-mi8937.img belum dibuat. Jalankan build-mi8937-boot.ps1 terlebih dahulu."
}

Write-Host "[*] Mengecek perangkat fastboot..." -ForegroundColor Cyan
& $Fastboot devices

Write-Host "[*] Menjalankan fastboot boot (RAM-only, aman)..." -ForegroundColor Green
& $Fastboot boot $BootImg
