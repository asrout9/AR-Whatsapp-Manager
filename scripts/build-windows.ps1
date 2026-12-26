<#
.SYNOPSIS
    Build the Windows NSIS installer for AR WhatsApp Manager (CEF runtime).
.DESCRIPTION
    1. Builds the Vite frontend (dist/).
    2. Builds the Rust release binary (ar-whatsapp-manager.exe).
    3. Locates the CEF Windows runtime downloaded by cef-dll-sys (or $env:CEF_PATH).
    4. Stages the executable + CEF DLLs, pak files, and locales together.
    5. Compiles the NSIS installer into dist-windows/.
#>
param(
    [switch]$NoBuild
)

$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$SrcTauri = Join-Path $RootDir "src-tauri"
$Version = "0.1.0"
$BinName = "ar-whatsapp-manager"
$ExeName = "$BinName.exe"

$TargetDir = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $SrcTauri "target" }
$DistWin = Join-Path $RootDir "dist-windows"
$StageDir = Join-Path $DistWin "stage"
$OutInstaller = Join-Path $DistWin "AR-WhatsApp-Manager-$Version-x64-setup.exe"
$IconFile = Join-Path $SrcTauri "icons\icon.ico"
$NsiScript = Join-Path $RootDir "packaging\windows\installer.nsi"

Write-Host "==> Project:    $RootDir"
Write-Host "==> Target dir: $TargetDir"
Write-Host "==> Output:     $OutInstaller"
Write-Host ""

# --- 1. Frontend ---
Write-Host "==> [1/5] Building frontend (vite)..."
Push-Location $RootDir
try {
    if (-not (Test-Path (Join-Path $RootDir "node_modules"))) {
        npm.cmd ci
        if ($LASTEXITCODE -ne 0) { throw "npm ci failed" }
    }
    npx.cmd vite build
    if ($LASTEXITCODE -ne 0) { throw "vite build failed" }
} finally {
    Pop-Location
}

# --- 2. Release binary ---
$ExePath = Join-Path $TargetDir "release\$ExeName"
if (-not $NoBuild -or -not (Test-Path $ExePath)) {
    Write-Host "==> [2/5] Building release binary (cargo)..."
    Push-Location $SrcTauri
    try {
        cargo build --release --bin $BinName
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    } finally {
        Pop-Location
    }
} else {
    Write-Host "==> [2/5] Skipping cargo build (-NoBuild), using existing binary."
}
if (-not (Test-Path $ExePath)) {
    throw "Release binary not found at $ExePath"
}

# --- 3. Locate CEF runtime ---
Write-Host "==> [3/5] Locating CEF runtime (libcef.dll)..."
$CefLib = $null
if ($env:CEF_PATH -and (Test-Path (Join-Path $env:CEF_PATH "libcef.dll"))) {
    $CefLib = Get-Item (Join-Path $env:CEF_PATH "libcef.dll")
} elseif ($env:CEF_PATH -and (Test-Path (Join-Path $env:CEF_PATH "Release\libcef.dll"))) {
    $CefLib = Get-Item (Join-Path $env:CEF_PATH "Release\libcef.dll")
} else {
    $CefLib = Get-ChildItem -Path $TargetDir -Filter "libcef.dll" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
}
if (-not $CefLib) {
    throw "libcef.dll not found under $TargetDir or CEF_PATH"
}
$CefSrc = $CefLib.Directory.FullName
Write-Host "    CEF dir: $CefSrc"

# --- 4. Stage application + CEF runtime ---
Write-Host "==> [4/5] Staging application tree..."
if (Test-Path $StageDir) {
    Remove-Item -Path $StageDir -Recurse -Force
}
New-Item -ItemType Directory -Path $StageDir -Force | Out-Null

Copy-Item -Path $ExePath -Destination (Join-Path $StageDir $ExeName) -Force

# Copy CEF DLLs, paks, snapshots, icudtl.dat, vk_swiftshader_icd.json, etc.
$CefExtensions = @("*.dll", "*.pak", "*.dat", "*.bin", "*.json")
foreach ($ext in $CefExtensions) {
    Get-ChildItem -Path $CefSrc -Filter $ext -File | Copy-Item -Destination $StageDir -Force
}
# Copy CEF Resources directory contents if CEF split Release/ and Resources/
$CefParent = Split-Path $CefSrc -Parent
$CefResources = Join-Path $CefParent "Resources"
if (Test-Path $CefResources) {
    foreach ($ext in @("*.pak", "*.dat", "*.bin")) {
        Get-ChildItem -Path $CefResources -Filter $ext -File | Copy-Item -Destination $StageDir -Force
    }
    $ResLocales = Join-Path $CefResources "locales"
    if (Test-Path $ResLocales) {
        Copy-Item -Path $ResLocales -Destination (Join-Path $StageDir "locales") -Recurse -Force
    }
}
$SrcLocales = Join-Path $CefSrc "locales"
if (Test-Path $SrcLocales) {
    Copy-Item -Path $SrcLocales -Destination (Join-Path $StageDir "locales") -Recurse -Force
}

# --- 5. Build NSIS installer ---
Write-Host "==> [5/5] Building NSIS installer..."
$MakensisCmd = Get-Command "makensis.exe" -ErrorAction SilentlyContinue
if ($MakensisCmd) {
    $MakensisPath = $MakensisCmd.Source
} elseif (Test-Path "C:\Program Files (x86)\NSIS\makensis.exe") {
    $MakensisPath = "C:\Program Files (x86)\NSIS\makensis.exe"
} elseif (Test-Path "C:\Program Files\NSIS\makensis.exe") {
    $MakensisPath = "C:\Program Files\NSIS\makensis.exe"
} else {
    $TauriNsis = Get-ChildItem -Path (Join-Path $env:LOCALAPPDATA "tauri\NSIS") -Filter "makensis.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($TauriNsis) {
        $MakensisPath = $TauriNsis.FullName
    } else {
        throw "makensis.exe (NSIS) not found. Install NSIS and re-run."
    }
}

& $MakensisPath `
    "/DSTAGE_DIR=$StageDir" `
    "/DOUT_FILE=$OutInstaller" `
    "/DICON_FILE=$IconFile" `
    $NsiScript
if ($LASTEXITCODE -ne 0) { throw "makensis failed" }

Write-Host ""
Write-Host "==> DONE"
Write-Host "    Installer: $OutInstaller"
Write-Host "    Size:      $([math]::Round((Get-Item $OutInstaller).Length / 1MB, 2)) MB"
