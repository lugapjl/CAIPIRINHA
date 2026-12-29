@echo off
setlocal
title CAIPIRINHA Manager
cd /d "%~dp0"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\vidra-manager.ps1"
if errorlevel 1 pause
