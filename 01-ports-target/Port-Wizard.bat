@echo off
title Mini OS Port-Wizard (0 AI)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\port-wizard.ps1" %*
echo.
pause
