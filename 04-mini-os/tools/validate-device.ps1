<#
.SYNOPSIS
    Validator satu perintah (fail-fast di PC) untuk folder perangkat di 01-ports-target/.
    Memeriksa device.toml, boot-meta.json, kernel .config, dan kecocokan vendor-blobs/.
.EXAMPLE
    .\tools\validate-device.ps1 -Device mi8937 -Platform qcom-msm8937
#>
param(
    [Parameter(Mandatory = $true)]
    [string]$Device,
    [string]$Platform = ""
)

$ErrorActionPreference = "Stop"
$OsRoot = Split-Path -Parent $PSScriptRoot
$WsRoot = Split-Path -Parent $OsRoot
$PortsRoot = Join-Path $WsRoot "01-ports-target"
$DevDir = Join-Path $PortsRoot "devices\$Device"

$Pass = 0
$Fail = 0
$Warn = 0

function Check-Ok([string]$Label, [string]$Detail = "") {
    $script:Pass++
    $msg = "[PASS] $Label"
    if ($Detail) { $msg += " ($Detail)" }
    Write-Host $msg -ForegroundColor Green
}
function Check-Fail([string]$Label, [string]$Hint = "") {
    $script:Fail++
    $msg = "[FAIL] $Label"
    if ($Hint) { $msg += " -> $Hint" }
    Write-Host $msg -ForegroundColor Red
}
function Check-Warn([string]$Label, [string]$Hint = "") {
    $script:Warn++
    $msg = "[WARN] $Label"
    if ($Hint) { $msg += " -> $Hint" }
    Write-Host $msg -ForegroundColor Yellow
}

Write-Host "=== Validate Device: $Device ===" -ForegroundColor Cyan

# 1. Folder perangkat
if (-not (Test-Path $DevDir)) {
    Check-Fail "Folder perangkat tidak ditemukan" "cek $DevDir"
    exit 1
}
Check-Ok "Folder perangkat ada" $DevDir

# 2. device.toml
$TomlPath = Join-Path $DevDir "device.toml"
$Egl = ""
$DispBe = "mdp"
if (-not (Test-Path $TomlPath)) {
    Check-Fail "device.toml tidak ada" "salin dari 01-ports-target\devices\_template\device.toml"
} else {
    $TomlText = Get-Content -Raw $TomlPath
    if ($TomlText -match '\bTODO\b') {
        Check-Fail "device.toml masih berisi TODO" "lengkapi dari HP asli (check-device.ps1)"
    } else {
        Check-Ok "device.toml bebas TODO"
    }
    foreach ($key in @("name", "compatible", "ui_width", "userdata", "android_ram_cap_mb", "zram_mb")) {
        if ($TomlText -match "(?m)^$key\s*=") {
            Check-Ok "device.toml kunci '$key'"
        } else {
            Check-Fail "device.toml kurang kunci '$key'" "tambahkan sesuai os-hal/src/device.rs"
        }
    }
    if ($TomlText -match '(?m)^egl\s*=\s*"([^"]*)"') { $Egl = $Matches[1].Trim() }
    if ($TomlText -match '(?m)^display_backend\s*=\s*"([^"]*)"') { $DispBe = $Matches[1].Trim() }
    if ($DispBe -in @("mdp", "hwc")) {
        Check-Ok "display_backend valid" $DispBe
    } else {
        Check-Fail "display_backend tidak valid: '$DispBe'" "pilih 'mdp' atau 'hwc'"
    }
}

# 3. boot-meta.json
$MetaPath = Join-Path $DevDir "boot-meta.json"
if (-not (Test-Path $MetaPath)) {
    Check-Fail "boot-meta.json tidak ada" "ekstrak dari stock-boot.img HP asli"
} else {
    try {
        $null = Get-Content -Raw $MetaPath | ConvertFrom-Json
        Check-Ok "boot-meta.json valid JSON"
    } catch {
        Check-Fail "boot-meta.json JSON rusak" $_.Exception.Message
    }
}

# 4. vendor-blobs/gpu-overlay + blobs-manifest.json
$GpuDir = Join-Path $DevDir "vendor-blobs\gpu-overlay"
if (-not (Test-Path $GpuDir)) { $GpuDir = Join-Path $DevDir "vendor-blobs\gpu-full" }
if (Test-Path $GpuDir) {
    if ($Egl -ne "") {
        $so64 = Join-Path $GpuDir "lib64\egl\libEGL_$Egl.so"
        $so32 = Join-Path $GpuDir "lib\egl\libEGL_$Egl.so"
        if ((Test-Path $so64) -or (Test-Path $so32)) {
            Check-Ok "Overlay GPU cocok dengan egl='$Egl'" "libEGL_$Egl.so"
        } else {
            Check-Fail "Overlay GPU tidak cocok" "libEGL_$Egl.so tidak ditemukan di $GpuDir"
        }
    } else {
        Check-Warn "egl kosong di device.toml" "GPU overlay tidak bisa dicocokkan spesifik"
    }
} else {
    Check-Warn "vendor-blobs/gpu-overlay belum ada" "container akan fallback ke ANGLE/SwiftShader"
}

$ManifestPath = Join-Path $DevDir "blobs-manifest.json"
if (Test-Path $ManifestPath) {
    try {
        $m = Get-Content -Raw $ManifestPath | ConvertFrom-Json
        Check-Ok "blobs-manifest.json valid JSON"
    } catch {
        Check-Fail "blobs-manifest.json JSON rusak" $_.Exception.Message
    }
} else {
    Check-Warn "blobs-manifest.json belum ada" "opsional; template di devices\_template\blobs-manifest.json"
}

# 5. Kernel .config (bila -Platform diisi)
if ($Platform -ne "") {
    $Kcfg = Join-Path $PortsRoot "platforms\$Platform\kernel\config"
    if (-not (Test-Path $Kcfg)) {
        Check-Fail "Kernel config tidak ditemukan" $Kcfg
    } else {
        $CfgText = Get-Content -Raw $Kcfg
        $Required = @(
            "CONFIG_NAMESPACES",
            "CONFIG_PID_NS",
            "CONFIG_IPC_NS",
            "CONFIG_UTS_NS",
            "CONFIG_NET_NS",
            "CONFIG_SYSVIPC",
            "CONFIG_CGROUPS",
            "CONFIG_OVERLAY_FS",
            "CONFIG_ANDROID_BINDERFS",
            "CONFIG_ZRAM",
            "CONFIG_EROFS_FS",
            "CONFIG_USB_CONFIGFS_RNDIS"
        )
        foreach ($opt in $Required) {
            if ($CfgText -match "(?m)^$opt=(y|m)$") {
                Check-Ok "Kernel $opt"
            } else {
                Check-Fail "Kernel kurang $opt" "aktifkan $opt=y di $Kcfg"
            }
        }
        if ($CfgText -match "(?m)^CONFIG_CGROUP_FREEZER=(y|m)$") {
            Check-Ok "Kernel CONFIG_CGROUP_FREEZER"
        } else {
            Check-Warn "Kernel tanpa CONFIG_CGROUP_FREEZER" "pastikan kernel 5.2+ atau backport cgroup.freeze v2"
        }
    }
}

Write-Host "`nRingkasan: PASS=$Pass | WARN=$Warn | FAIL=$Fail" -ForegroundColor Cyan
if ($Fail -gt 0) { exit 1 }
exit 0
