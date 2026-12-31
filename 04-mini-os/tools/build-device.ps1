<#
.SYNOPSIS
    Build boot image Mini OS + DockDroid untuk perangkat mana pun dari 01-ports-target/ (fallback 04-mini-os/device/<hp>/).
    TIDAK pernah auto-flash — hanya menghasilkan image siap uji RAM (`fastboot boot`).
.EXAMPLE
    .\tools\build-device.ps1 -Device mi8937
    .\tools\build-device.ps1 -Device xiaomi-begonia -Platform mtk-mt6785
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$Device,
    [string]$Platform = "",
    [switch]$Fast,
    [switch]$BuildCompositor
)

$ErrorActionPreference = "Stop"

$OsRoot = Split-Path -Parent $PSScriptRoot
$WsRoot = Split-Path -Parent $OsRoot
$PortsRoot = Join-Path $WsRoot "01-ports-target"

# Cari folder perangkat: prioritas 01-ports-target/devices/<Device>, fallback 04-mini-os/device/<Device>.
$DevDir = Join-Path $PortsRoot "devices\$Device"
if (-not (Test-Path $DevDir)) {
    $DevDir = Join-Path $OsRoot "device\$Device"
}
if (-not (Test-Path $DevDir)) {
    throw "Folder perangkat tidak ditemukan untuk '$Device' (cek 01-ports-target\devices\ atau 04-mini-os\device\)."
}

$DeviceToml = Join-Path $DevDir "device.toml"
$MetaJson = Join-Path $DevDir "boot-meta.json"
if (-not (Test-Path $DeviceToml)) { throw "device.toml tidak ditemukan: $DeviceToml" }
if (-not (Test-Path $MetaJson)) { throw "boot-meta.json tidak ditemukan: $MetaJson" }

# Cegah build memakai profil dummy yang masih bertanda TODO.
$TomlText = Get-Content -Raw $DeviceToml
if ($TomlText -match '\bTODO\b') {
    throw "device.toml '$Device' masih berisi nilai TODO - lengkapi dari hardware asli sebelum build."
}

# Baca opsional egl & display_backend dari device.toml untuk validasi awal & info build.
$EglName = ""
$DisplayBackend = "mdp"
if ($TomlText -match '(?m)^egl\s*=\s*"([^"]+)"') { $EglName = $Matches[1].Trim() }
if ($TomlText -match '(?m)^display_backend\s*=\s*"([^"]+)"') { $DisplayBackend = $Matches[1].Trim() }
if ($DisplayBackend -notin @("mdp", "hwc")) {
    throw "display_backend '$DisplayBackend' di device.toml tidak valid (pilih mdp atau hwc)."
}

# Validasi kecocokan gpu-overlay dengan kunci egl (bila overlay ada).
$GpuOvlDir = Join-Path $DevDir "vendor-blobs\gpu-overlay"
if (-not (Test-Path $GpuOvlDir)) { $GpuOvlDir = Join-Path $DevDir "vendor-blobs\gpu-full" }
if ($EglName -ne "" -and (Test-Path $GpuOvlDir)) {
    $Egl64 = Join-Path $GpuOvlDir "lib64\egl\libEGL_$EglName.so"
    $Egl32 = Join-Path $GpuOvlDir "lib\egl\libEGL_$EglName.so"
    if (-not (Test-Path $Egl64) -and -not (Test-Path $Egl32)) {
        throw "Overlay GPU ditemukan di '$GpuOvlDir', tetapi libEGL_$EglName.so tidak ada."
    }
    Write-Host "[+] Validasi overlay GPU cocok: libEGL_$EglName.so" -ForegroundColor DarkGray
}

# Cari kernel image dari perangkat, atau dari platform bila diberikan.
$KernelCandidates = @()
$KernelCandidates += (Join-Path $DevDir "kernel-Image.gz-dtb")
$KernelCandidates += (Join-Path $DevDir "images\kernel-Image.gz-dtb")
$KernelCandidates += (Join-Path $DevDir "kernel\Image.gz-dtb")
if ($Platform -ne "") {
    $PlatDir = Join-Path $PortsRoot "platforms\$Platform\kernel"
    $KernelCandidates += (Join-Path $PlatDir "Image.gz-dtb")
    $KernelCandidates += (Join-Path $PlatDir "Image.gz")
    $KernelCandidates += (Join-Path $PlatDir "Image")
}
$KernelImg = $KernelCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $KernelImg) {
    throw "Kernel image tidak ditemukan untuk '$Device'. Kandidat: $($KernelCandidates -join ', ')"
}

$BootTool = Join-Path $DevDir "bootimg_tool.py"
if (-not (Test-Path $BootTool)) {
    $BootTool = Join-Path $PortsRoot "tools\bootimg_tool.py"
}
$PackScript = Join-Path $OsRoot "tools\pack-initramfs.py"
$StagingDir = Join-Path $OsRoot "target\staging-$Device"
$InitramfsOut = Join-Path $OsRoot "target\$Device-initramfs.cpio.gz"
$OutBootImg = Join-Path $OsRoot "target\rust-os-$Device.img"

$ProfileName = if ($Fast) { "ukur" } else { "release" }
Write-Host "[1/4] Device dir  : $DevDir" -ForegroundColor Cyan
Write-Host "      Kernel img  : $KernelImg" -ForegroundColor DarkGray
Write-Host "      Display BE  : $DisplayBackend (DISPLAY_BACKEND=$DisplayBackend sh compositor/build.sh)" -ForegroundColor DarkGray
if ($Fast) {
    Write-Host "[2/4] Building os-init (FAST DEV: --profile ukur, lto=false - khusus uji RAM)..." -ForegroundColor Yellow
} else {
    Write-Host "[2/4] Building os-init (FINAL RELEASE: --release, ThinLTO)..." -ForegroundColor Cyan
}
Push-Location $OsRoot
try {
    if ($Fast) {
        cargo +stable-x86_64-pc-windows-gnu build --profile ukur --target aarch64-unknown-linux-musl -p os-init
    } else {
        cargo +stable-x86_64-pc-windows-gnu build --release --target aarch64-unknown-linux-musl -p os-init
    }
    if ($LASTEXITCODE -ne 0) { throw "Cargo build os-init gagal." }
} finally {
    Pop-Location
}

if (Test-Path $StagingDir) { Remove-Item -Recurse -Force $StagingDir }
New-Item -ItemType Directory -Force -Path $StagingDir | Out-Null
Copy-Item (Join-Path $OsRoot "target\aarch64-unknown-linux-musl\$ProfileName\os-init") (Join-Path $StagingDir "init") -Force

$EtcDst = Join-Path $StagingDir "etc"
New-Item -ItemType Directory -Force -Path $EtcDst | Out-Null
Copy-Item $DeviceToml (Join-Path $EtcDst "device.toml") -Force

$DdBin = Join-Path $WsRoot "02-dockdroid\target\aarch64-unknown-linux-musl\release\dockdroid"
if (Test-Path $DdBin) {
    $DdDst = Join-Path $StagingDir "root"
    New-Item -ItemType Directory -Force -Path $DdDst | Out-Null
    Copy-Item $DdBin (Join-Path $DdDst "dockdroid") -Force
}

$GpuSrc = Join-Path $OsRoot "compositor\out"
if ($BuildCompositor) {
    $GitBash = "C:\Program Files\Git\bin\bash.exe"
    if (-not (Test-Path $GitBash)) {
        $GitBash = (Get-Command bash -ErrorAction SilentlyContinue).Source
    }
    if (-not $GitBash) {
        throw "Git Bash tidak ditemukan untuk membangun compositor."
    }
    $CompScript = (Join-Path $OsRoot "compositor\build.sh") -replace '\\', '/'
    Write-Host "[+] Membangun compositor (DISPLAY_BACKEND=$DisplayBackend)..." -ForegroundColor Cyan
    $prevBackend = $env:DISPLAY_BACKEND
    $env:DISPLAY_BACKEND = $DisplayBackend
    try {
        & $GitBash $CompScript
        if ($LASTEXITCODE -ne 0) { throw "Build compositor gagal." }
    } finally {
        $env:DISPLAY_BACKEND = $prevBackend
    }
}
if (Test-Path (Join-Path $GpuSrc "compositor")) {
    $GpuDst = Join-Path $StagingDir "root\gpu"
    New-Item -ItemType Directory -Force -Path $GpuDst | Out-Null
    Copy-Item (Join-Path $GpuSrc "compositor") $GpuDst -Force
    Copy-Item (Join-Path $GpuSrc "envd") $GpuDst -Force
    $Start = [IO.File]::ReadAllText((Join-Path $OsRoot "compositor\start.sh")).Replace("`r`n", "`n")
    [IO.File]::WriteAllText((Join-Path $GpuDst "start.sh"), $Start)
}

$FwSrc = Join-Path $DevDir "vendor-blobs\firmware"
if (Test-Path $FwSrc) {
    $FwDst = Join-Path $StagingDir "lib\firmware"
    New-Item -ItemType Directory -Force -Path $FwDst | Out-Null
    Copy-Item "$FwSrc\*" $FwDst -Recurse -Force
}

$QtiSrc = Join-Path $DevDir "vendor-blobs\qti-min"
if (Test-Path (Join-Path $QtiSrc "bin\sensors.qti")) {
    $QtiDst = Join-Path $StagingDir "root\qti-min"
    New-Item -ItemType Directory -Force -Path $QtiDst | Out-Null
    Copy-Item "$QtiSrc\*" $QtiDst -Recurse -Force
}

Write-Host "[3/4] Packing initramfs..." -ForegroundColor Cyan
python $PackScript $StagingDir $InitramfsOut
if ($LASTEXITCODE -ne 0) { throw "Packing initramfs gagal." }

Write-Host "[4/4] Packing boot image..." -ForegroundColor Cyan
python $BootTool pack $MetaJson $KernelImg $InitramfsOut $OutBootImg
if ($LASTEXITCODE -ne 0) { throw "Packing boot.img gagal." }

Write-Host "[OK] Boot image siap uji RAM (jangan langsung flash!): $OutBootImg" -ForegroundColor Green
Write-Host "     Langkah aman: cek baterai HP lalu jalankan: fastboot boot `"$OutBootImg`"" -ForegroundColor DarkGray
