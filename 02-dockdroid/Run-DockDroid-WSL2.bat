@echo off
title DockDroid WSL2 + WSLg Native (Zero QEMU!)
cd /d "%~dp0"

echo ============================================================
echo  DockDroid WSL2 (os-project) + WSLg Native Wayland
echo  16 Core, 12 GB RAM, Custom Kernel BinderFS (Tanpa QEMU!)
echo ============================================================
echo.

wsl -d os-project -- sh -c "sed -i 's/\r$//' '/mnt/e/1. Project/031 Xiaomi 3S/02-dockdroid/tools/guest/start_wsl_dockdroid.sh' && sh '/mnt/e/1. Project/031 Xiaomi 3S/02-dockdroid/tools/guest/start_wsl_dockdroid.sh'"
pause
