<#
.SYNOPSIS
    Port-Wizard semi-otomatis (0 AI) untuk menyiapkan folder perangkat baru di 01-ports-target/devices/.
    Read-only terhadap HP; tidak pernah mem-flash atau menebak nilai hardware.
#>
param(
    [string]$Device = "",
    [string]$Platform = ""
)

$ErrorActionPreference = "Continue"
$PortsRoot = Split-Path -Parent $PSScriptRoot
$Workspace = Split-Path -Parent $PortsRoot
$Template = Join-Path $PortsRoot "devices\_template"
$CheckScript = Join-Path $Workspace "04-mini-os\tools\check-device.ps1"
$ValidateScript = Join-Path $Workspace "04-mini-os\tools\validate-device.ps1"

Write-Host "=== Port-Wizard Mini OS + DockDroid (0 AI, read-only probe) ===" -ForegroundColor Cyan

if (-not (Test-Path $CheckScript)) {
    Write-Host "[FAIL] check-device.ps1 tidak ditemukan: $CheckScript" -ForegroundColor Red
    exit 1
}

if ([string]::IsNullOrWhiteSpace($Device)) {
    $Device = Read-Host "Nama folder perangkat (huruf kecil/angka/dash, contoh: xiaomi-raphael)"
}
$Device = $Device.Trim().ToLowerInvariant()
if ($Device -notmatch '^[a-z0-9][a-z0-9-]*$' -or $Device -eq "_template") {
    Write-Host "[FAIL] Nama perangkat tidak valid: '$Device'" -ForegroundColor Red
    exit 1
}

$DevDir = Join-Path $PortsRoot "devices\$Device"
if (-not (Test-Path $DevDir)) {
    Copy-Item -Recurse -Path $Template -Destination $DevDir
    Write-Host "[OK] Scaffold dibuat dari _template: $DevDir" -ForegroundColor Green
} else {
    Write-Host "[INFO] Folder perangkat sudah ada: $DevDir" -ForegroundColor Yellow
}

$DraftPath = Join-Path $DevDir "device.draft.toml"
& $CheckScript -OutDraft $DraftPath

Write-Host ""
Write-Host "Menjalankan validasi fail-fast (validate-device.ps1)..." -ForegroundColor Cyan
if ([string]::IsNullOrWhiteSpace($Platform)) {
    & $ValidateScript -Device $Device
} else {
    & $ValidateScript -Device $Device -Platform $Platform
}

Write-Host ""
Write-Host "=== Langkah Lanjutan Manual / AI (~30%) ===" -ForegroundColor Yellow
Write-Host "1. Bandingkan & salin nilai valid dari device.draft.toml ke device.toml (hapus TODO hanya jika sudah pasti dari HP)."
Write-Host "2. Backup stock-boot.img HP asli & isi boot-meta.json (jangan menebak offset/cmdline)."
Write-Host "3. Siapkan kernel SoC di 01-ports-target/platforms/<soc>/ (jika belum ada)."
Write-Host "4. Ekstrak blob hardware ke vendor-blobs/ + catat SHA256 di blobs-manifest.json."
Write-Host "5. Jalankan ulang validate-device.ps1 sampai FAIL=0, lalu build & uji RAM (fastboot boot)."
