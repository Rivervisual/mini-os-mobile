@echo off
title Mini OS Install-OS (1-Click)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\install-os.ps1" %*
echo.
pause
