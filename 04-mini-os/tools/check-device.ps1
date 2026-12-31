<#
.SYNOPSIS
    Pemeriksa HP (read-only) untuk menilai kecocokan HP target dengan Mini OS + DockDroid.
    TIDAK menulis apa pun ke HP dan TIDAK mencetak/menyimpan IMEI atau nomor seri.
#>
param(
    [string]$OutDraft = ""
)

$ErrorActionPreference = "Continue"

$OsRoot = Split-Path -Parent $PSScriptRoot
$Adb = Join-Path $OsRoot "tools\platform-tools\adb.exe"
$Fb = Join-Path $OsRoot "tools\platform-tools\fastboot.exe"
if (-not (Test-Path $Adb)) { $Adb = "adb" }
if (-not (Test-Path $Fb)) { $Fb = "fastboot" }

function Invoke-AdbShell([string]$Cmd) {
    $out = & $Adb shell $Cmd 2>$null
    if ($LASTEXITCODE -ne 0) { return "" }
    return ($out -join "`n").Trim()
}

function Add-Check([string]$Item, [string]$Status, [string]$Detail) {
    $color = switch ($Status) {
        "COCOK"       { "Green" }
        "PERLU KERJA" { "Yellow" }
        "TIDAK BISA"  { "Red" }
        default       { "DarkGray" }
    }
    Write-Host ("[{0,-11}] {1,-22} : {2}" -f $Status, $Item, $Detail) -ForegroundColor $color
}

Write-Host "=== Pemeriksa HP Mini OS + DockDroid (read-only) ===" -ForegroundColor Cyan

$adbDev = (& $Adb devices 2>$null | Select-String "\tdevice$")
$fbDev = (& $Fb devices 2>$null | Select-String "\tfastboot$")

if (-not $adbDev -and -not $fbDev) {
    Write-Host "Tidak ada HP terdeteksi via adb maupun fastboot." -ForegroundColor Yellow
    Write-Host "Hubungkan HP (USB debugging / fastboot mode) lalu jalankan ulang skrip ini."
    exit 0
}

$arch = "tidak diketahui"
$androidVer = "tidak diketahui"
$treble = "tidak diketahui"
$soc = "tidak diketahui"
$compat = "TODO"
$model = "TODO"
$res = "tidak diketahui"
$egl = "TODO"
$unlocked = "tidak diketahui"

if ($adbDev) {
    Write-Host "Mode: ADB (read-only)" -ForegroundColor DarkGray
    $model = Invoke-AdbShell "getprop ro.product.model"
    $soc = Invoke-AdbShell "getprop ro.board.platform"
    $arch = Invoke-AdbShell "getprop ro.product.cpu.abi"
    $androidVer = Invoke-AdbShell "getprop ro.build.version.release"
    $treble = Invoke-AdbShell "getprop ro.treble.enabled"
    $egl = Invoke-AdbShell "getprop ro.hardware.egl"
    $compat = Invoke-AdbShell "tr '\0' ' ' < /proc/device-tree/compatible 2>/dev/null"
    $res = Invoke-AdbShell "wm size 2>/dev/null"
    $kver = Invoke-AdbShell "uname -r"
    $binder = Invoke-AdbShell "ls /dev/binder /dev/binderfs/binder 2>/dev/null | head -n 1"
    $erofs = Invoke-AdbShell "grep -m1 erofs /proc/filesystems 2>/dev/null"
    $cgroup = Invoke-AdbShell "ls /sys/fs/cgroup/cgroup.controllers /sys/fs/cgroup/freezer/freezer.state 2>/dev/null | head -n 1"
    $unlocked = Invoke-AdbShell "getprop ro.boot.flash.locked"

    Add-Check "Arsitektur CPU" $(if ($arch -match "arm64") { "COCOK" } elseif ($arch) { "TIDAK BISA" } else { "UNKNOWN" }) $arch
    Add-Check "Versi Android" $(if ($androidVer -and [int]($androidVer.Split('.')[0]) -ge 9) { "COCOK" } else { "PERLU KERJA" }) "Android $androidVer"
    Add-Check "Treble" $(if ($treble -eq "true") { "COCOK" } else { "PERLU KERJA" }) $treble
    Add-Check "Bootloader" $(if ($unlocked -eq "0") { "COCOK" } elseif ($unlocked -eq "1") { "TIDAK BISA" } else { "UNKNOWN" }) "ro.boot.flash.locked=$unlocked"
    Add-Check "Chipset / SoC" "PERLU KERJA" $soc
    Add-Check "Kernel" "PERLU KERJA" $kver
    Add-Check "Binder" $(if ($binder) { "COCOK" } else { "PERLU KERJA" }) $(if ($binder) { $binder } else { "tidak terbaca" })
    Add-Check "EROFS" $(if ($erofs) { "COCOK" } else { "PERLU KERJA" }) $(if ($erofs) { "didukung" } else { "tidak terbaca / belum aktif" })
    Add-Check "Cgroup freezer" $(if ($cgroup) { "COCOK" } else { "PERLU KERJA" }) $(if ($cgroup) { $cgroup } else { "tidak terbaca" })
    Add-Check "GPU EGL" $(if ($egl) { "COCOK" } else { "PERLU KERJA" }) $egl
    Add-Check "Layar" "PERLU KERJA" $res
} elseif ($fbDev) {
    Write-Host "Mode: FASTBOOT (read-only)" -ForegroundColor DarkGray
    $fbInfo = (& $Fb getvar all 2>&1) -join "`n"
    if ($fbInfo -match "unlocked:\s*(\S+)") { $unlocked = $Matches[1] }
    if ($fbInfo -match "product:\s*(\S+)") { $model = $Matches[1] }
    Add-Check "Bootloader" $(if ($unlocked -eq "yes") { "COCOK" } elseif ($unlocked -eq "no") { "TIDAK BISA" } else { "UNKNOWN" }) "unlocked=$unlocked"
    Add-Check "Produk" "PERLU KERJA" $model
}

if ($OutDraft -ne "") {
    $uiW = "720"
    if ($res -match "(\d+)x(\d+)") { $uiW = $Matches[1] }
    $draft = @"
# Draf otomatis dari check-device.ps1 (tanpa serial/IMEI). Periksa ulang sebelum dipakai!
name = "$model"
compatible = "$(if ($compat) { $compat } else { 'TODO' })"
usb_serial = "rustos-target"
ui_width = $uiW
egl = "$(if ($egl) { $egl } else { 'TODO' })"
gpu_nodes = "TODO"
gpu_props = ""
wifi_driver = "TODO"
android_ram_cap_mb = 0
zram_mb = 1536
"@
    Set-Content -Path $OutDraft -Value $draft -Encoding UTF8
    Write-Host "[OK] Draf device.toml ditulis ke: $OutDraft" -ForegroundColor Green
}
