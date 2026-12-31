@echo off
title Mini OS + DockDroid Launcher
cd /d "%~dp0"

:menu
cls
echo ============================================================
echo   Mini OS + DockDroid
echo ============================================================
echo   1. Mini OS + DockDroid (WSL2 Native)
echo   2. DockDroid + Brave   (WSL2 Native)
echo   3. Preview UI 60 FPS   (Windows)
echo   0. Keluar
echo ============================================================
set /p "pil=Pilih [1/2/3/0]: "

if "%pil%"=="1" (
    call "%~dp004-mini-os\Run-OS-WSL2.bat"
    goto :eof
)
if "%pil%"=="2" (
    call "%~dp002-dockdroid\Run-DockDroid-WSL2.bat"
    goto :eof
)
if "%pil%"=="3" (
    call "%~dp004-mini-os\Start-Preview-60FPS.bat"
    goto :eof
)
if "%pil%"=="0" goto :eof
goto menu
