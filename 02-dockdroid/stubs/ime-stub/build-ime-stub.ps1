<#
.SYNOPSIS
    Build & sign ImeStub.apk (~10 KB) menggunakan Android SDK build-tools + JDK 21.
    Membutuhkan: ANDROID_HOME / ANDROID_SDK_ROOT dengan build-tools & platforms;android-33.
#>
param(
    [string]$ApiLevel = "33",
    [string]$OutApk = ""
)

$ErrorActionPreference = "Stop"
$StubDir = $PSScriptRoot
if ([string]::IsNullOrWhiteSpace($OutApk)) {
    $OutApk = Join-Path (Split-Path -Parent (Split-Path -Parent $StubDir)) "android-runtime\arm64\stubs\ImeStub.apk"
}

$SdkRoot = $env:ANDROID_HOME
if (-not $SdkRoot) { $SdkRoot = $env:ANDROID_SDK_ROOT }
if (-not $SdkRoot) { $SdkRoot = Join-Path $env:LOCALAPPDATA "Android\Sdk" }
if (-not (Test-Path $SdkRoot)) {
    Write-Host "[FAIL] Android SDK tidak ditemukan. Set ANDROID_HOME atau pasang cmdline-tools + build-tools;$ApiLevel + platforms;android-$ApiLevel." -ForegroundColor Red
    exit 1
}

$AndroidJar = Join-Path $SdkRoot "platforms\android-$ApiLevel\android.jar"
$BuildTools = Get-ChildItem -Directory (Join-Path $SdkRoot "build-tools") | Sort-Object Name -Descending | Select-Object -First 1
if (-not (Test-Path $AndroidJar) -or -not $BuildTools) {
    Write-Host "[FAIL] Dibutuhkan platforms\android-$ApiLevel\android.jar dan build-tools di $SdkRoot." -ForegroundColor Red
    exit 1
}

$Aapt2 = Join-Path $BuildTools.FullName "aapt2.exe"
$D8Jar = Join-Path $BuildTools.FullName "lib\d8.jar"
$Zipalign = Join-Path $BuildTools.FullName "zipalign.exe"
$ApksignerJar = Join-Path $BuildTools.FullName "lib\apksigner.jar"
$Work = Join-Path $StubDir "build"
if (Test-Path $Work) { Remove-Item -Recurse -Force $Work }
New-Item -ItemType Directory -Force -Path "$Work\compiled", "$Work\gen", "$Work\classes", "$Work\dex" | Out-Null

Write-Host "[1/5] aapt2 compile & link..." -ForegroundColor Cyan
& $Aapt2 compile --dir "$StubDir\res" -o "$Work\compiled\res.zip"
if ($LASTEXITCODE -ne 0) { throw "aapt2 compile gagal ($LASTEXITCODE)" }
& $Aapt2 link -I $AndroidJar --manifest "$StubDir\AndroidManifest.xml" --java "$Work\gen" -o "$Work\unaligned.apk" "$Work\compiled\res.zip"
if ($LASTEXITCODE -ne 0) { throw "aapt2 link gagal ($LASTEXITCODE)" }

Write-Host "[2/5] javac..." -ForegroundColor Cyan
$JavaFiles = @(Get-ChildItem -Recurse "$StubDir\src", "$Work\gen" -Filter "*.java" | ForEach-Object { $_.FullName })
& javac --release 11 -classpath $AndroidJar -d "$Work\classes" $JavaFiles
if ($LASTEXITCODE -ne 0) { throw "javac gagal ($LASTEXITCODE)" }

Write-Host "[3/5] d8..." -ForegroundColor Cyan
$ClassFiles = @(Get-ChildItem -Recurse "$Work\classes" -Filter "*.class" | ForEach-Object { $_.FullName })
& java -cp $D8Jar com.android.tools.r8.D8 --lib $AndroidJar --output "$Work\dex" $ClassFiles
if ($LASTEXITCODE -ne 0) { throw "d8 gagal ($LASTEXITCODE)" }
python -c "import zipfile; z=zipfile.ZipFile(r'$Work\unaligned.apk','a'); z.write(r'$Work\dex\classes.dex','classes.dex'); z.close()"
if ($LASTEXITCODE -ne 0) { throw "embed classes.dex gagal ($LASTEXITCODE)" }

Write-Host "[4/5] zipalign..." -ForegroundColor Cyan
& $Zipalign -f -p 4 "$Work\unaligned.apk" "$Work\aligned.apk"
if ($LASTEXITCODE -ne 0) { throw "zipalign gagal ($LASTEXITCODE)" }

Write-Host "[5/5] sign..." -ForegroundColor Cyan
$Keystore = Join-Path $Work "debug.jks"
& keytool -genkeypair -v -keystore $Keystore -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -storepass android -keypass android -dname "CN=DockDroid,O=MiniOS,C=ID" | Out-Null
if ($LASTEXITCODE -ne 0) { throw "keytool gagal ($LASTEXITCODE)" }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $OutApk) | Out-Null
& java -jar $ApksignerJar sign --ks $Keystore --ks-pass pass:android --key-pass pass:android --out $OutApk "$Work\aligned.apk"
if ($LASTEXITCODE -ne 0) { throw "apksigner gagal ($LASTEXITCODE)" }
Write-Host "[OK] ImeStub.apk dibuat: $OutApk" -ForegroundColor Green
