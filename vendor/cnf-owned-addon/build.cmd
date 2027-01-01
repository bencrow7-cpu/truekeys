@echo off
rem SPDX-License-Identifier: GPL-3.0-or-later
setlocal
cd /d "%~dp0"

if not defined RUSTUP_TOOLCHAIN set "RUSTUP_TOOLCHAIN=1.98.1"
echo Using toolchain %RUSTUP_TOOLCHAIN%, target x86_64-pc-windows-msvc...

cargo build --release --locked --offline --target x86_64-pc-windows-msvc
if errorlevel 1 (
    echo.
    echo Build failed.
    pause
    exit /b 1
)

if not exist "dist" mkdir "dist"
copy /y "target\x86_64-pc-windows-msvc\release\cnf_owned_addon.dll" "dist\AVRT.dll" >nul
if errorlevel 1 (
    echo Copy to dist failed.
    pause
    exit /b 1
)

echo.
echo Build succeeded: %CD%\dist\AVRT.dll
echo To install, copy dist\AVRT.dll into your CNF "bin" folder next to cnf.exe (it must be named AVRT.dll).
echo See README.md for details.
