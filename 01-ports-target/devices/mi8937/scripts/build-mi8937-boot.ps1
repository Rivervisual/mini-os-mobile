<#
.SYNOPSIS
    Build os-init (ARM64 musl) dan pack menjadi images/rust-os-mi8937.img siap uji via fastboot boot.
    Gunakan -Fast untuk mode dev cepat (--profile ukur, lto=false, khusus uji RAM).
    Tanpa -Fast memakai --release (ThinLTO) untuk full performance & flash permanen.
#>
param(
    [switch]$Fast
)

$ErrorActionPreference = "Stop"

$DevDir = Split-Path -Parent $PSScriptRoot
$PortsRoot = Split-Path -Parent (Split-Path -Parent $DevDir)
$WorkspaceRoot = Split-Path -Parent $PortsRoot
$ProjectRoot = Join-Path $WorkspaceRoot "04-mini-os"
$ImagesDir = Join-Path $DevDir "images"
$StagingDir = Join-Path $ImagesDir "rootfs-staging"
$PackScript = Join-Path $ProjectRoot "tools\pack-initramfs.py"
$InitramfsOut = Join-Path $ImagesDir "mi8937-initramfs.cpio.gz"
$BootTool = Join-Path $PortsRoot "tools\bootimg_tool.py"
$MetaJson = Join-Path $DevDir "boot-meta.json"
$KernelImg = Join-Path $ImagesDir "kernel-Image.gz-dtb"
$OutBootImg = Join-Path $ImagesDir "rust-os-mi8937.img"
$ProfileName = if ($Fast) { "ukur" } else { "release" }

New-Item -ItemType Directory -Force -Path $StagingDir | Out-Null

if ($Fast) {
    Write-Host "[1/3] Compiling os-init (FAST DEV: --profile ukur, lto=false - khusus uji RAM)..." -ForegroundColor Yellow
} else {
    Write-Host "[1/3] Compiling os-init (FINAL RELEASE: --release, ThinLTO)..." -ForegroundColor Cyan
}
Push-Location $ProjectRoot
try {
    if ($Fast) {
        cargo +stable-x86_64-pc-windows-gnu build --profile ukur --target aarch64-unknown-linux-musl -p os-init
    } else {
        cargo +stable-x86_64-pc-windows-gnu build --release --target aarch64-unknown-linux-musl -p os-init
    }
    if ($LASTEXITCODE -ne 0) { throw "Cargo build gagal." }
} finally {
    Pop-Location
}

$InitBin = Join-Path $ProjectRoot "target\aarch64-unknown-linux-musl\$ProfileName\os-init"
Copy-Item $InitBin (Join-Path $StagingDir "init") -Force

# Bundling binary dockdroid ARM64 terbaru langsung ke initramfs (/root/dockdroid)
$DdBin = Join-Path $WorkspaceRoot "02-dockdroid\target\aarch64-unknown-linux-musl\release\dockdroid"
if (Test-Path $DdBin) {
    $RootDst = Join-Path $StagingDir "root"
    New-Item -ItemType Directory -Force -Path $RootDst | Out-Null
    Copy-Item $DdBin (Join-Path $RootDst "dockdroid") -Force
    Write-Host "[+] Bundled ARM64 dockdroid -> /root/dockdroid" -ForegroundColor DarkGray
}

# Profil perangkat dibaca os-init saat jalan.
$EtcDst = Join-Path $StagingDir "etc"
New-Item -ItemType Directory -Force -Path $EtcDst | Out-Null
Copy-Item (Join-Path $DevDir "device.toml") (Join-Path $EtcDst "device.toml") -Force

# Verifikasi backend compositor cocok dengan display_backend di device.toml (default: mdp).
$DevToml = Get-Content (Join-Path $DevDir "device.toml") -Raw
$ExpectedBackend = "mdp"
if ($DevToml -match '(?m)^\s*display_backend\s*=\s*"([^"]+)"') {
    $ExpectedBackend = $Matches[1].Trim()
}
$BackendFile = Join-Path $ProjectRoot "compositor\out\backend.txt"
if (Test-Path $BackendFile) {
    $BuiltBackend = (Get-Content $BackendFile -Raw).Trim()
    if ($BuiltBackend -ne $ExpectedBackend) {
        throw "Backend compositor ('$BuiltBackend') tidak cocok dengan device.toml ('$ExpectedBackend'). Bangun ulang dengan DISPLAY_BACKEND=$ExpectedBackend sh compositor/build.sh"
    }
} else {
    Write-Warning "compositor/out/backend.txt belum ada - lewati pemeriksaan backend (jalankan sh compositor/build.sh untuk mencatatnya)."
}

# Compositor (bionic) yang menggambar UI. Bangun dulu: sh compositor/build.sh
$GpuDst = Join-Path $StagingDir "root\gpu"
New-Item -ItemType Directory -Force -Path $GpuDst | Out-Null
Copy-Item (Join-Path $ProjectRoot "compositor\out\compositor") $GpuDst -Force
Copy-Item (Join-Path $ProjectRoot "compositor\out\envd") $GpuDst -Force
$Start = [IO.File]::ReadAllText((Join-Path $ProjectRoot "compositor\start.sh")).Replace("`r`n", "`n")
[IO.File]::WriteAllText((Join-Path $GpuDst "start.sh"), $Start)

$FwSrc = Join-Path $DevDir "vendor-blobs\firmware"
$FwDst = Join-Path $StagingDir "lib\firmware"
if (Test-Path $FwSrc) {
    New-Item -ItemType Directory -Force -Path $FwDst | Out-Null
    Copy-Item "$FwSrc\*" $FwDst -Recurse -Force
}

$WifiCfg = Join-Path $DevDir "vendor-blobs\wifi\WCNSS_qcom_cfg.ini"
if (Test-Path $WifiCfg) {
    $PrimaDst = Join-Path $FwDst "wlan\prima"
    New-Item -ItemType Directory -Force -Path $PrimaDst | Out-Null
    Copy-Item $WifiCfg (Join-Path $PrimaDst "WCNSS_qcom_cfg.ini") -Force
}

Write-Host "[2/3] Packing mi8937-initramfs.cpio.gz..." -ForegroundColor Cyan
python $PackScript $StagingDir $InitramfsOut
if ($LASTEXITCODE -ne 0) { throw "Packing initramfs gagal." }

Write-Host "[3/3] Building rust-os-mi8937.img..." -ForegroundColor Cyan
python $BootTool pack $MetaJson $KernelImg $InitramfsOut $OutBootImg
if ($LASTEXITCODE -ne 0) { throw "Packing boot.img gagal." }

if ($Fast) {
    Write-Host "[OK] FAST DEV image siap uji RAM (jangan untuk flash permanen!): $OutBootImg" -ForegroundColor Yellow
} else {
    Write-Host "[OK] FINAL RELEASE image siap uji RAM / flash: $OutBootImg" -ForegroundColor Green
}
