@echo off
title Mini OS + DockDroid (WSL2 Native - Zero QEMU!)
cd /d "%~dp0"

echo ============================================================
echo  Mini OS + DockDroid (WSLg Native Window!)
echo  16 Core, 12 GB RAM, Custom Kernel BinderFS, ZERO QEMU!
echo ============================================================
echo.

wsl -d os-project -u root -- sh "/mnt/e/1. Project/031 Xiaomi 3S/04-mini-os/tools/run-os-wsl2.sh"
pause
