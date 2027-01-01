@echo off
rem SPDX-License-Identifier: GPL-3.0-or-later
setlocal
cd /d "%~dp0"

powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0release.ps1" %*
if errorlevel 1 (
    echo.
    echo Release failed.
    pause
    exit /b 1
)
