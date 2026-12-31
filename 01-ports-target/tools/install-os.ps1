<#
.SYNOPSIS
    Installer 1-click untuk HP yang SUDAH terdaftar & didukung di 01-ports-target/devices/.
    Selalu cek baterai, cek bootloader unlocked, uji RAM (fastboot boot) + smoke test RNDIS dulu,
    dan meminta konfirmasi eksplisit sebelum fastboot flash boot.
#>
param(
    [string]$Device = "",
    [string]$Platform = "",
    [switch]$Fast,
    [switch]$SkipBuild,
    [switch]$NoFlash
)

$ErrorActionPreference = "Continue"
$PortsRoot = Split-Path -Parent $PSScriptRoot
$Workspace = Split-Path -Parent $PortsRoot
$ValidateScript = Join-Path $Workspace "04-mini-os\tools\validate-device.ps1"
$BuildScript = Join-Path $Workspace "04-mini-os\tools\build-device.ps1"
$SmokeScript = Join-Path $Workspace "04-mini-os\tools\e2e\smoke_test_rndis.py"

$Adb = "adb"
$Fb = "fastboot"

Write-Host "=== Install-OS (1-Click untuk HP didukung, 0 AI) ===" -ForegroundColor Cyan

# 1. Deteksi model HP bila -Device tidak diberikan.
$adbDev = (& $Adb devices 2>$null | Select-String "\tdevice$")
$fbDev = (& $Fb devices 2>$null | Select-String "\tfastboot$")
if (-not $adbDev -and -not $fbDev) {
    Write-Host "[FAIL] Tidak ada HP terdeteksi via adb/fastboot. Colok USB lalu coba lagi." -ForegroundColor Red
    exit 1
}

$compat = ""
$unlocked = ""
$battery = -1
if ($adbDev) {
    $compat = ((& $Adb shell "tr '\0' ' ' < /proc/device-tree/compatible 2>/dev/null" 2>$null) -join " ").Trim()
    $unlocked = ((& $Adb shell "getprop ro.boot.flash.locked 2>/dev/null" 2>$null) -join "").Trim()
    $battRaw = ((& $Adb shell "cat /sys/class/power_supply/battery/capacity 2>/dev/null" 2>$null) -join "").Trim()
    if ($battRaw -match '^\d+$') { $battery = [int]$battRaw }
    if ($unlocked -eq "1") {
        Write-Host "[FAIL] Bootloader masih terkunci (ro.boot.flash.locked=1)." -ForegroundColor Red
        exit 1
    }
    if ($battery -ge 0 -and $battery -lt 30) {
        Write-Host "[FAIL] Baterai terlalu rendah ($battery%). Isi daya minimal 30% sebelum lanjut." -ForegroundColor Red
        exit 1
    }
    Write-Host "[OK] ADB terdeteksi | baterai=$(if ($battery -ge 0) { "$battery%" } else { 'n/a' }) | locked=$unlocked" -ForegroundColor Green
} elseif ($fbDev) {
    $fbAll = (& $Fb getvar all 2>&1) -join "`n"
    if ($fbAll -match "unlocked:\s*no") {
        Write-Host "[FAIL] Bootloader masih terkunci (unlocked: no)." -ForegroundColor Red
        exit 1
    }
    if ($fbAll -match "product:\s*(\S+)") { $compat = $Matches[1] }
    Write-Host "[OK] Fastboot terdeteksi | product=$compat" -ForegroundColor Green
}

if ([string]::IsNullOrWhiteSpace($Device)) {
    $candidates = Get-ChildItem -Directory (Join-Path $PortsRoot "devices") | Where-Object { $_.Name -ne "_template" }
    foreach ($c in $candidates) {
        $toml = Join-Path $c.FullName "device.toml"
        if (-not (Test-Path $toml)) { continue }
        $txt = Get-Content $toml -Raw
        if ($txt -match 'compatible\s*=\s*"([^"]+)"') {
            $tokens = $Matches[1].Split(' ', [System.StringSplitOptions]::RemoveEmptyEntries)
            foreach ($t in $tokens) {
                if ($t -ne "TODO" -and $compat -like "*$t*") {
                    $Device = $c.Name
                    break
                }
            }
        }
        if ($Device) { break }
    }
}

if ([string]::IsNullOrWhiteSpace($Device)) {
    Write-Host "[FAIL] Model HP belum terdaftar di 01-ports-target/devices/ (compatible='$compat')." -ForegroundColor Red
    Write-Host "Gunakan Port-Wizard.bat untuk menyiapkan profil HP baru." -ForegroundColor Yellow
    exit 1
}

Write-Host "[OK] Profil perangkat cocok: $Device" -ForegroundColor Green

# 2. Validasi fail-fast.
if ([string]::IsNullOrWhiteSpace($Platform)) {
    & $ValidateScript -Device $Device
} else {
    & $ValidateScript -Device $Device -Platform $Platform
}
if ($LASTEXITCODE -ne 0) {
    Write-Host "[FAIL] Validasi perangkat gagal. Perbaiki sebelum build/flash." -ForegroundColor Red
    exit 1
}

# 3. Build image (opsional lewati jika sudah ada).
$ImgPath = Join-Path $Workspace "04-mini-os\target\rust-os-$Device.img"
if (-not $SkipBuild) {
    Write-Host "Membangun image untuk $Device..." -ForegroundColor Cyan
    if ($Fast) {
        & $BuildScript -Device $Device -Fast
    } else {
        & $BuildScript -Device $Device
    }
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[FAIL] Build gagal." -ForegroundColor Red
        exit 1
    }
}

if (-not (Test-Path $ImgPath)) {
    Write-Host "[FAIL] Image tidak ditemukan: $ImgPath" -ForegroundColor Red
    exit 1
}

# 4. Uji RAM dulu via fastboot boot.
if ($adbDev) {
    Write-Host "Masuk mode fastboot..." -ForegroundColor Cyan
    & $Adb reboot bootloader
    Start-Sleep -Seconds 5
}
Write-Host "Uji RAM (fastboot boot): $ImgPath" -ForegroundColor Cyan
& $Fb boot $ImgPath
if ($LASTEXITCODE -ne 0) {
    Write-Host "[FAIL] fastboot boot gagal." -ForegroundColor Red
    exit 1
}

# 5. Smoke test RNDIS otomatis.
Write-Host "Menunggu HP boot & USB RNDIS siap (30 detik)..." -ForegroundColor Cyan
Start-Sleep -Seconds 30
python $SmokeScript
if ($LASTEXITCODE -ne 0) {
    Write-Host "[WARN] Smoke test belum lulus penuh. Flash eMMC DIBATALKAN demi keamanan." -ForegroundColor Red
    exit 1
}

if ($NoFlash) {
    Write-Host "[OK] Uji RAM + smoke test lulus (-NoFlash aktif, eMMC tidak disentuh)." -ForegroundColor Green
    exit 0
}

# 6. Konfirmasi eksplisit sebelum menulis eMMC.
$ans = Read-Host "Smoke test lulus! Ketik FLASH untuk menulis permanen ke partisi boot eMMC"
if ($ans -ne "FLASH") {
    Write-Host "Dibatalkan oleh pengguna. eMMC tidak diubah." -ForegroundColor Yellow
    exit 0
}

& $Adb reboot bootloader 2>$null
Start-Sleep -Seconds 5
& $Fb flash boot $ImgPath
if ($LASTEXITCODE -ne 0) {
    Write-Host "[FAIL] fastboot flash boot gagal." -ForegroundColor Red
    exit 1
}
& $Fb reboot
Write-Host "[OK] Flash selesai. HP sedang reboot dari eMMC." -ForegroundColor Green
