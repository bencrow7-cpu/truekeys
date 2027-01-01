param(
    [string]$CnfDir = "",
    [switch]$SkipBuild,
    [string]$OutputDir = "",
    [string]$Tag = ""
)

$ErrorActionPreference = "Stop"

# Exact CNF build this plugin targets (commit ee424ca0e9).
$CnfCommit = "ee424ca0e9"
$CnfExpectedSha256 = "d12f1ea0795b69fc1db42f09c72f811963d143d10fc91fa756f1781616b7588a"
$CnfExpectedSize = 31301120

$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root

if ($OutputDir -eq "") {
    $OutputDir = Join-Path $Root "release"
}

$TagSource = "parameter"
if ($Tag -ne "") {
    $Tag = $Tag.Trim()
} else {
    $TagSource = "git"
    $exactTag = (& git describe --tags --exact-match HEAD 2>$null)
    if ($LASTEXITCODE -eq 0 -and $exactTag) {
        $Tag = ($exactTag | Select-Object -First 1).ToString().Trim()
    } else {
        $describeTag = (& git describe --tags 2>$null)
        if ($LASTEXITCODE -eq 0 -and $describeTag) {
            $Tag = ($describeTag | Select-Object -First 1).ToString().Trim()
        }
    }

    if (-not $Tag) {
        $TagSource = "Cargo.toml fallback"
        $cargoVersion = "0.1.0"
        $cargoToml = Get-Content -LiteralPath (Join-Path $Root "Cargo.toml") -Raw
        if ($cargoToml -match '(?m)^version\s*=\s*"([^"]+)"') {
            $cargoVersion = $Matches[1]
        }
        $Tag = "v$cargoVersion"
        Write-Host "No git tag found for HEAD; falling back to Cargo.toml version as tag: $Tag" -ForegroundColor Yellow
    }
}

# Make the tag safe for file and directory names.
$Tag = ($Tag -replace '[\\/:*?"<>|]', '-').Trim()
if (-not $Tag) {
    throw "Resolved release tag is empty."
}

$PluginCommit = "unknown"
$SourceDirty = $false
try {
    $gitHead = & git rev-parse HEAD 2>$null
    if ($LASTEXITCODE -eq 0 -and $gitHead) {
        $PluginCommit = $gitHead.Trim()
    }
    $dirtyOut = & git status --porcelain 2>$null
    $SourceDirty = [bool]($dirtyOut)
} catch {
}

if ($CnfDir -ne "") {
    $cnfExe = Join-Path $CnfDir "bin\cnf.exe"
    if (-not (Test-Path -LiteralPath $cnfExe -PathType Leaf)) {
        throw "CnfDir was given, but bin\cnf.exe was not found under: $CnfDir"
    }
    $actualCnfSha = (Get-FileHash -LiteralPath $cnfExe -Algorithm SHA256).Hash.ToLowerInvariant()
    $actualCnfSize = (Get-Item -LiteralPath $cnfExe).Length
    if ($actualCnfSha -ne $CnfExpectedSha256 -or $actualCnfSize -ne $CnfExpectedSize) {
        throw "CnfDir cnf.exe does not match commit $CnfCommit. Expected SHA-256 $CnfExpectedSha256 and size $CnfExpectedSize, got $actualCnfSha and size $actualCnfSize."
    }
    Write-Host "Verified local CNF matches commit $CnfCommit (SHA-256 OK)." -ForegroundColor Green
}

if (-not $SkipBuild) {
    if (-not $env:RUSTUP_TOOLCHAIN) {
        $env:RUSTUP_TOOLCHAIN = "1.98.1"
    }
    Write-Host "Building release DLL with toolchain $env:RUSTUP_TOOLCHAIN ..."
    & cargo build --release --locked --offline --target x86_64-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE"
    }
} else {
    Write-Host "SkipBuild specified: packaging existing target DLL." -ForegroundColor Yellow
}

$BuiltDll = Join-Path $Root "target\x86_64-pc-windows-msvc\release\cnf_owned_addon.dll"
if (-not (Test-Path -LiteralPath $BuiltDll -PathType Leaf)) {
    throw "Built DLL not found: $BuiltDll"
}

$PackageName = "CNF-Owned-Addon-$Tag-cnf-$CnfCommit-win64"
$StageDir = Join-Path $OutputDir $PackageName
$ZipPath = Join-Path $OutputDir "$PackageName.zip"

if (Test-Path -LiteralPath $StageDir) {
    Remove-Item -LiteralPath $StageDir -Recurse -Force
}
New-Item -ItemType Directory -Path $StageDir -Force | Out-Null

$OutAvrt = Join-Path $StageDir "AVRT.dll"
Copy-Item -LiteralPath $BuiltDll -Destination $OutAvrt -Force

$LicenseSrc = Join-Path $Root "LICENSE"
if (Test-Path -LiteralPath $LicenseSrc -PathType Leaf) {
    Copy-Item -LiteralPath $LicenseSrc -Destination (Join-Path $StageDir "LICENSE") -Force
}

$AvrtSha = (Get-FileHash -LiteralPath $OutAvrt -Algorithm SHA256).Hash.ToLowerInvariant()

$Usage = @"
CNF Owned Add-on Patch $Tag
================================

REQUIRED CNF VERSION (READ THIS FIRST)
--------------------------------------
  CNF commit ID : $CnfCommit
  cnf.exe size  : $CnfExpectedSize bytes
  cnf.exe SHA256: $CnfExpectedSha256

This DLL ONLY works with CNF built from commit $CnfCommit (the "cnf-$CnfCommit"
build). If your CNF was updated to a different commit, this plugin will refuse
to hook and write a mismatch message to logs\cnf-owned-addon.log instead of
crashing the game, and Ultimate / Vice City will stay locked. Check your CNF
commit ID or download the matching plugin release for your CNF version.

CONTENTS OF THIS PACKAGE
------------------------
  AVRT.dll         the proxy plugin (rename from cnf_owned_addon.dll already done)
  LICENSE          GNU General Public License v3.0 or later
  USAGE.txt        this file
  SHA256SUMS.txt   SHA-256 checksum of AVRT.dll

WHAT IT UNLOCKS (BY DEFAULT)
----------------------------
  - Ultimate Edition Upgrade       Store ID 9PN4LLBR8RCH
  - Vice City Pack (Vintage Pack)  Store ID 9PLVSSH8849X

It only simulates offline Store durable licences locally. It does not modify
cnf.exe or game files on disk, does not connect to Microsoft Store, and does not
install services or startup entries.

ENGLISH INSTRUCTIONS
--------------------

Install
  1. Close CNF and the game completely.
  2. Open your CNF installation folder (the one containing launch.cmd and
     its bin\ folder).
  3. Copy AVRT.dll from this zip into the bin\ folder NEXT TO cnf.exe:

         <Your CNF folder>\bin\AVRT.dll

     The path must be exactly <CNF>\bin\AVRT.dll (not the game folder, not next
     to launch.cmd). Keep the filename AVRT.dll.
  4. Start CNF normally via launch.cmd (or your usual way of starting cnf.exe).
     No command-line arguments are needed. It coexists with MFG Unlocker's
     winmm.dll in bin\.

Verify it is active
  After reaching the menu, open:

         <Your CNF folder>\logs\cnf-owned-addon.log

  It should contain lines like:
         patched main XStore vtable slots 22, 68 (when_lost), 69 (no_longer)
         patched XStore durables vtable slots 71 and 72
         GRANTED owned addon "9PN4LLBR8RCH" ...
         GRANTED owned addon "9PLVSSH8849X" ...
         is_license_valid(...) -> true
         when_lost(...) -> S_OK reg_token=...

  If you see "prologue mismatch" or "Unsupported cnf.exe" instead, your
  cnf.exe is not the supported commit $CnfCommit build.

Optional: custom add-on Store ID list
  Set environment variable CNF_OWNED before launching CNF, e.g.:
         set CNF_OWNED=9PN4LLBR8RCH,9PLVSSH8849X
  Comma-separated Store IDs. Matching is case-insensitive and ignores any
  "/..." suffix. IDs not listed are passed to CNF's original offline handler.

Uninstall
  Close the game and delete only <CNF>\bin\AVRT.dll.

Safety notes
  - Use OFFLINE, without any anti-cheat. Never use online.
  - Works on 64-bit Windows 10/11 (x86-64). Requires VC++ runtime, which CNF
    already ships in bin\.
  - Do not mix with other patches that modify the same XStore slots.

BUILD INFO
----------
  AVRT.dll SHA256   : $AvrtSha
  Release tag       : $Tag (source: $TagSource)
  Plugin git commit : $PluginCommit$(if ($SourceDirty) { " (built with uncommitted changes)" })
  Built at          : $(Get-Date -Format "yyyy-MM-dd HH:mm:ss K")
  License           : GPL-3.0-or-later (see LICENSE)
"@

$UsagePath = Join-Path $StageDir "USAGE.txt"
[System.IO.File]::WriteAllText($UsagePath, $Usage, [System.Text.ASCIIEncoding]::new())

$SumsPath = Join-Path $StageDir "SHA256SUMS.txt"
$SumsContent = "$($AvrtSha.ToUpperInvariant())  AVRT.dll`r`n"
[System.IO.File]::WriteAllText($SumsPath, $SumsContent, [System.Text.ASCIIEncoding]::new())

if (Test-Path -LiteralPath $ZipPath) {
    Remove-Item -LiteralPath $ZipPath -Force
}
Compress-Archive -Path (Join-Path $StageDir "*") -DestinationPath $ZipPath -CompressionLevel Optimal -Force

$ZipSha = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToLowerInvariant()
$ZipSize = (Get-Item -LiteralPath $ZipPath).Length

Write-Host ""
Write-Host "Release package created:" -ForegroundColor Green
Write-Host "  Folder: $StageDir"
Write-Host "  Zip   : $ZipPath ($ZipSize bytes)"
Write-Host "  SHA256: $ZipSha"
Write-Host "  Target CNF commit: $CnfCommit"
Write-Host ""
Write-Host "Zip contents:"
Get-ChildItem -LiteralPath $StageDir | ForEach-Object { Write-Host ("  " + $_.Name + " (" + $_.Length + " bytes)") }
Write-Host ""
Write-Host "Reminder (GPL): keep this exact source commit/tag available on GitHub alongside the binary release." -ForegroundColor Yellow
