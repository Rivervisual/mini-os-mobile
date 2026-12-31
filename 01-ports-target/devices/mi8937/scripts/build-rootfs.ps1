<#
.SYNOPSIS
    Membuat rootfs.img (256 MB ext4) berisi Alpine aarch64 + tools hardware Redmi 3S (Wi-Fi, Audio, Camera, Modem, LXC).
#>

$ErrorActionPreference = "Stop"

$DevDir = Split-Path -Parent $PSScriptRoot
$PortsRoot = Split-Path -Parent (Split-Path -Parent $DevDir)
$TarballName = "alpine-minirootfs-3.25.0-aarch64.tar.gz"
$TarballUrl = "https://dl-cdn.alpinelinux.org/alpine/latest-stable/releases/aarch64/$TarballName"
$TarballPath = Join-Path $DevDir "archive\$TarballName"
$RootfsImg = Join-Path $DevDir "images\rootfs.img"
$BlobsDir = Join-Path $DevDir "vendor-blobs"
$WslScript = Join-Path $PortsRoot "tools\build_rootfs_wsl.sh"

if (-not (Test-Path $TarballPath)) {
    Write-Host "[*] Mengunduh $TarballName..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri $TarballUrl -OutFile $TarballPath
}

$WslRootfs = (wsl wslpath -a "$RootfsImg").Trim()
$WslTarball = (wsl wslpath -a "$TarballPath").Trim()
$WslBlobs = (wsl wslpath -a "$BlobsDir").Trim()
$WslScriptPath = (wsl wslpath -a "$WslScript").Trim()

# Pastikan line ending LF agar bash tidak error
wsl sed -i 's/\r$//' "$WslScriptPath"
wsl -u root bash "$WslScriptPath" "$WslRootfs" "$WslTarball" "$WslBlobs"
if ($LASTEXITCODE -ne 0) { throw "Gagal membuat rootfs.img" }

Write-Host "[OK] rootfs.img selesai dibuat di: $RootfsImg" -ForegroundColor Green
