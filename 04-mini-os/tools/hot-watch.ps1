$ErrorActionPreference = "Continue"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

Write-Host "[1/3] Building hot-reload UI DLL (dev-hot + contoh)..." -ForegroundColor Cyan
cargo build --profile dev-hot --target x86_64-pc-windows-gnu -p os-ui-hot --features contoh
if ($LASTEXITCODE -ne 0) { exit 1 }

Write-Host "[2/3] Launching os-preview (stays open across edits)..." -ForegroundColor Cyan
cargo build --profile dev-hot --target x86_64-pc-windows-gnu -p os-preview
if ($LASTEXITCODE -ne 0) { exit 1 }

$previewExe = Join-Path $root "target\x86_64-pc-windows-gnu\dev-hot\os-preview.exe"
$proc = Start-Process -FilePath $previewExe -ArgumentList "--hot" -WorkingDirectory $root -PassThru

$watchDirs = @(
    (Join-Path $root "crates\os-ui\src"),
    (Join-Path $root "crates\os-ui\ui")
)

Write-Host "[3/3] Watching crates\os-ui\src and crates\os-ui\ui for changes..." -ForegroundColor Green

function Get-WatchSignature {
    $files = foreach ($dir in $watchDirs) {
        if (Test-Path $dir) {
            Get-ChildItem -Path $dir -Recurse -File
        }
    }
    if (-not $files) { return "0:0" }
    $latest = ($files | Sort-Object LastWriteTimeUtc -Descending | Select-Object -First 1).LastWriteTimeUtc.Ticks
    return "$($files.Count):$latest"
}

$lastSig = Get-WatchSignature

while (-not $proc.HasExited) {
    Start-Sleep -Milliseconds 400
    $curSig = Get-WatchSignature
    if ($curSig -ne $lastSig) {
        $lastSig = $curSig
        Write-Host "[HotReload] Change detected -> recompiling os-ui-hot (contoh)..." -ForegroundColor Yellow
        $sw = [Diagnostics.Stopwatch]::StartNew()
        cargo build --profile dev-hot --target x86_64-pc-windows-gnu -p os-ui-hot --features contoh
        $sw.Stop()
        if ($LASTEXITCODE -eq 0) {
            Write-Host ("[HotReload] Updated in {0:F2}s!" -f $sw.Elapsed.TotalSeconds) -ForegroundColor Green
        } else {
            Write-Host "[HotReload] Compile error - waiting for fix." -ForegroundColor Red
        }
    }
}
