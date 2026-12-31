# Guardrail batas 1 pintu hardware (`os-hal`).
# - Gagal (exit 1) jika:
#   1) `Device::load(` dipanggil di luar `04-mini-os/crates/os-hal/src/device.rs`
#   2) `sed ... device.toml` muncul di `04-mini-os/crates/os-init/`
# - Peringatan jika token vendor hardcoded muncul di luar komentar pada `os-init/` atau `os-ui/`.

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..\..")
$MiniOs = Join-Path $RepoRoot "04-mini-os\crates"
$Failed = $false

function Test-NoCommentMatch {
    param(
        [string]$FilePath,
        [string]$Pattern
    )
    $hits = @()
    $lines = Get-Content -LiteralPath $FilePath
    for ($i = 0; $i -lt $lines.Count; $i++) {
        $trimmed = $lines[$i].TrimStart()
        if ($trimmed.StartsWith("//") -or $trimmed.StartsWith("//!")) {
            continue
        }
        if ($lines[$i] -match $Pattern) {
            $hits += "{0}:{1}: {2}" -f $FilePath, ($i + 1), $trimmed
        }
    }
    return $hits
}

Write-Host "[hal-guard] Memeriksa batas 1 pintu os-hal..."

# 1. Larang Device::load() di luar os-hal/src/device.rs
$DeviceLoadAllowed = (Resolve-Path (Join-Path $MiniOs "os-hal\src\device.rs")).Path
$RsFiles = Get-ChildItem -Path $MiniOs -Recurse -File -Filter "*.rs"
$LoadViolations = @()
foreach ($f in $RsFiles) {
    if ($f.FullName -eq $DeviceLoadAllowed) { continue }
    $LoadViolations += Test-NoCommentMatch -FilePath $f.FullName -Pattern "Device::load\s*\("
}
if ($LoadViolations.Count -gt 0) {
    Write-Host "[ERROR] Ditemukan Device::load() di luar os-hal/src/device.rs:" -ForegroundColor Red
    $LoadViolations | ForEach-Object { Write-Host "  $_" -ForegroundColor Red }
    $Failed = $true
} else {
    Write-Host "[OK] Device::load() hanya di os-hal/src/device.rs" -ForegroundColor Green
}

# 2. Larang sed ... device.toml di os-init
$InitFiles = Get-ChildItem -Path (Join-Path $MiniOs "os-init\src") -Recurse -File -Filter "*.rs"
$SedViolations = @()
foreach ($f in $InitFiles) {
    $SedViolations += Test-NoCommentMatch -FilePath $f.FullName -Pattern "sed.*device\.toml"
}
if ($SedViolations.Count -gt 0) {
    Write-Host "[ERROR] Ditemukan parsing sed terhadap device.toml di os-init:" -ForegroundColor Red
    $SedViolations | ForEach-Object { Write-Host "  $_" -ForegroundColor Red }
    $Failed = $true
} else {
    Write-Host "[OK] Tidak ada sed device.toml di os-init" -ForegroundColor Green
}

# 3. Larang panggilan modul vendor SoC langsung di os-init & os-ui
$VendorFiles = @()
$VendorFiles += $InitFiles
$UiDir = Join-Path $MiniOs "os-ui\src"
if (Test-Path $UiDir) {
    $VendorFiles += Get-ChildItem -Path $UiDir -Recurse -File -Filter "*.rs"
}
$SocBypass = @()
foreach ($f in $VendorFiles) {
    $SocBypass += Test-NoCommentMatch -FilePath $f.FullName -Pattern "sensor_qrtr::|soc::(qcom|mtk|exynos|unisoc|kirin|tensor)::"
}
if ($SocBypass.Count -gt 0) {
    Write-Host "[ERROR] Ditemukan panggilan langsung modul SoC vendor di luar os-hal:" -ForegroundColor Red
    $SocBypass | ForEach-Object { Write-Host "  $_" -ForegroundColor Red }
    $Failed = $true
} else {
    Write-Host "[OK] Tidak ada panggilan langsung sensor_qrtr/soc::<vendor> di os-init/os-ui" -ForegroundColor Green
}

# 4. Peringatan token vendor hardcoded di os-init & os-ui
$VendorWarnings = @()
foreach ($f in $VendorFiles) {
    $VendorWarnings += Test-NoCommentMatch -FilePath $f.FullName -Pattern "wcnss_wlan|kgsl-3d0|msm8937|7824900|m_gyro_misc|m_acc_misc|stpbt|stpgps|mt6785|mali0"
}
if ($VendorWarnings.Count -gt 0) {
    Write-Host "[WARN] Ditemukan token vendor hardcoded di luar os-hal:" -ForegroundColor Yellow
    $VendorWarnings | ForEach-Object { Write-Host "  $_" -ForegroundColor Yellow }
} else {
    Write-Host "[OK] Tidak ada token vendor hardcoded (QCOM/MTK) di os-init/os-ui" -ForegroundColor Green
}

if ($Failed) {
    exit 1
}
Write-Host "[hal-guard] LULUS." -ForegroundColor Green
exit 0
