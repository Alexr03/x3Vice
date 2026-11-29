<#
.SYNOPSIS
    Universal Windows installer for Menyoo DX12 (`dxgi.dll` drop-in proxy + standalone preview).
.DESCRIPTION
    Builds `dxgi.dll` and `menyoo-preview.exe`, stages `menyooStuff/` (config, 32 studio preview
    PNGs, Fonts, Sounds, saves, and `rvas.example.json`), and installs drop-in `dxgi.dll` into
    any DirectX 12 game or runner folder — or launches the standalone desktop preview window.
.EXAMPLE
    .\scripts\install.ps1 -Interactive
.EXAMPLE
    .\scripts\install.ps1 -GameDir "C:\Games\MyDX12Game"
.EXAMPLE
    .\scripts\install.ps1 -LaunchPreview
.EXAMPLE
    .\scripts\install.ps1 -Uninstall -GameDir "C:\Games\MyDX12Game"
#>
param(
    [string]$GameDir = "",
    [string]$InstallDir = "",
    [switch]$Interactive,
    [switch]$Uninstall,
    [switch]$SkipBuild,
    [switch]$LaunchPreview
)

$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path "$PSScriptRoot\..").Path

function Show-Banner {
    Write-Host ""
    Write-Host "  ================================================" -ForegroundColor Cyan
    Write-Host "    MENYOO DX12 - Universal DirectX 12 Installer" -ForegroundColor Cyan
    Write-Host "  ================================================" -ForegroundColor Cyan
    Write-Host ""
}

function Pick-FolderDialog([string]$Title) {
    try {
        Add-Type -AssemblyName System.Windows.Forms | Out-Null
        $dlg = New-Object System.Windows.Forms.FolderBrowserDialog
        $dlg.Description = $Title
        $dlg.ShowNewFolderButton = $false
        if ($dlg.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) {
            return $dlg.SelectedPath
        }
    } catch {}
    return ""
}

function Resolve-Binaries {
    $dll = @(
        "$RepoRoot\dxgi.dll",
        "$RepoRoot\target\release\dxgi.dll"
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    $exe = @(
        "$RepoRoot\menyoo-preview.exe",
        "$RepoRoot\target\release\menyoo-preview.exe"
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    return @{ Dll = $dll; Exe = $exe }
}

function Ensure-Built {
    $bins = Resolve-Binaries
    if ($bins.Dll -and $bins.Exe) {
        if ($bins.Dll -eq "$RepoRoot\dxgi.dll") {
            Write-Host "[Ready] Using prebuilt Release dxgi.dll (no Rust required)." -ForegroundColor Green
            return $bins
        }
    }
    if ($SkipBuild) {
        Write-Host "[Build] Skipped (-SkipBuild)." -ForegroundColor Yellow
        return $bins
    }
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "No prebuilt dxgi.dll found and Rust/Cargo is not installed. Download the prebuilt Release .zip from GitHub Releases, or install Rust 1.88+ from https://rustup.rs/."
    }
    Write-Host "[Build] Building dxgi.dll + menyoo-preview.exe (cargo build --release)..." -ForegroundColor Green
    Push-Location $RepoRoot
    try {
        & cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed (exit $LASTEXITCODE)" }
    } finally {
        Pop-Location
    }
    $bins = Resolve-Binaries
    if (-not $bins.Dll) { throw "Expected dxgi.dll after build." }
    if (-not $bins.Exe) { throw "Expected menyoo-preview.exe after build." }
    return $bins
}

function Stage-StuffDir([string]$TargetStuff) {
    $folders = @(
        $TargetStuff,
        "$TargetStuff\Outfits",
        "$TargetStuff\Vehicles",
        "$TargetStuff\Spooner",
        "$TargetStuff\Sounds",
        "$TargetStuff\Fonts",
        "$TargetStuff\Previews",
        "$TargetStuff\Captures"
    )
    foreach ($f in $folders) {
        if (-not (Test-Path -LiteralPath $f)) {
            New-Item -ItemType Directory -Path $f -Force | Out-Null
        }
    }

    $srcPreviews = @(
        "$RepoRoot\menyooStuff\Previews",
        "$RepoRoot\assets\Previews"
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if ($srcPreviews) {
        Copy-Item -Path "$srcPreviews\*" -Destination "$TargetStuff\Previews" -Recurse -Force
    }

    $srcCfg = @(
        "$RepoRoot\config\menyooConfig.example.ini",
        "$RepoRoot\menyooStuff\menyooConfig.ini"
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    $cfgDst = "$TargetStuff\menyooConfig.ini"
    if ($srcCfg -and (-not (Test-Path -LiteralPath $cfgDst))) {
        Copy-Item -LiteralPath $srcCfg -Destination $cfgDst -Force
        Write-Host "[Config] Created default config: $cfgDst" -ForegroundColor Green
    } else {
        Write-Host "[Config] Preserved existing config: $cfgDst" -ForegroundColor Yellow
    }

    if (Test-Path -LiteralPath "$RepoRoot\config\rvas.example.json") {
        Copy-Item -LiteralPath "$RepoRoot\config\rvas.example.json" -Destination "$TargetStuff\rvas.example.json" -Force
    }
    $bundledRvas = @(
        "$RepoRoot\menyooStuff\rvas.json",
        "$RepoRoot\config\rvas.json"
    ) | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    $rvasDst = "$TargetStuff\rvas.json"
    if ($bundledRvas) {
        $needInstallRvas = -not (Test-Path -LiteralPath $rvasDst)
        if (-not $needInstallRvas) {
            $existingTxt = Get-Content -LiteralPath $rvasDst -Raw -ErrorAction SilentlyContinue
            if (-not $existingTxt -or ($existingTxt -match '"main_tick_callsite"\s*:\s*"?0x0"?')) {
                $needInstallRvas = $true
                Write-Host "[Schema] Replacing empty template rvas.json with working Release rvas.json..." -ForegroundColor Yellow
            }
        }
        if ($needInstallRvas) {
            Copy-Item -LiteralPath $bundledRvas -Destination $rvasDst -Force
            Write-Host "[Schema] Installed ready-to-use rvas.json: $rvasDst" -ForegroundColor Green
        } else {
            Write-Host "[Schema] Preserved existing populated rvas.json: $rvasDst" -ForegroundColor Yellow
        }
    }
}

function Install-IntoGameFolder([string]$Dir) {
    $Dir = $Dir.Trim().Trim('"')
    if (-not $Dir -or -not (Test-Path -LiteralPath $Dir -PathType Container)) {
        throw "Folder not found: '$Dir'"
    }
    $Dir = (Resolve-Path -LiteralPath $Dir).Path

    # Clear Windows Mark-of-the-Web (Zone.Identifier) on downloaded Release binaries so LoadLibrary never blocks dxgi.dll.
    try {
        Get-ChildItem -LiteralPath $RepoRoot -Include "dxgi.dll","menyoo-preview.exe","*.ps1","*.cmd" -Recurse -ErrorAction SilentlyContinue |
            Unblock-File -ErrorAction SilentlyContinue
    } catch {}

    # Warn if user picked a console/Xbox content folder (MicrosoftGame.Config) instead of their PC runner .exe folder!
    $hasMsGameCfg = Test-Path -LiteralPath (Join-Path $Dir "MicrosoftGame.Config")
    $exes = @(Get-ChildItem -LiteralPath $Dir -Filter "*.exe" -File -ErrorAction SilentlyContinue)
    if ($hasMsGameCfg) {
        Write-Host ""
        Write-Host "  [!] WARNING: MicrosoftGame.Config detected in '$Dir'!" -ForegroundColor Yellow
        Write-Host "      If you launch this game through a PC runner/emulator," -ForegroundColor Yellow
        Write-Host "      you MUST install dxgi.dll into the RUNNER .exe folder (NOT the game data folder)!" -ForegroundColor Yellow
        Write-Host ""
    } elseif ($exes.Count -eq 0) {
        Write-Host ""
        Write-Host "  [!] WARNING: No .exe found in '$Dir'!" -ForegroundColor Yellow
        Write-Host "      dxgi.dll MUST sit in the EXACT folder as your game or runner .exe." -ForegroundColor Yellow
        Write-Host ""
    }

    $bins = Ensure-Built

    $srcDll = $bins.Dll
    if (-not $srcDll -or -not (Test-Path -LiteralPath $srcDll)) {
        throw "Could not find dxgi.dll."
    }
    $dstDll = Join-Path $Dir "dxgi.dll"
    $marker = Join-Path $Dir "menyooStuff\.menyoo_dxgi_installed"

    # Back up any non-Menyoo dxgi.dll already in the target folder.
    if ((Test-Path -LiteralPath $dstDll) -and (-not (Test-Path -LiteralPath $marker))) {
        $bak = "$dstDll.bak"
        if (-not (Test-Path -LiteralPath $bak)) {
            Copy-Item -LiteralPath $dstDll -Destination $bak -Force
            Write-Host "[Backup] Existing dxgi.dll saved to $bak" -ForegroundColor Yellow
        }
    }

    Copy-Item -LiteralPath $srcDll -Destination $dstDll -Force
    try { Unblock-File -LiteralPath $dstDll -ErrorAction SilentlyContinue } catch {}
    $stuff = Join-Path $Dir "menyooStuff"
    Stage-StuffDir $stuff
    Set-Content -LiteralPath $marker -Value "menyoo-dx12-proxy" -Encoding ASCII

    # Drop a 1-click uninstaller right into the target folder.
    $uninst = Join-Path $Dir "Uninstall-Menyoo.cmd"
    @"
@echo off
echo Removing Menyoo DX12 proxy (dxgi.dll)...
if exist "%~dp0dxgi.dll" del /f /q "%~dp0dxgi.dll"
if exist "%~dp0menyooStuff\.menyoo_dxgi_installed" del /f /q "%~dp0menyooStuff\.menyoo_dxgi_installed"
if exist "%~dp0dxgi.dll.bak" (
    ren "%~dp0dxgi.dll.bak" "dxgi.dll"
    echo Restored previous dxgi.dll from backup.
)
echo Done! (Your menyooStuff\ config and saves were kept.)
pause
"@ | Set-Content -LiteralPath $uninst -Encoding ASCII

    Write-Host ""
    Write-Host "  Installed Menyoo DX12 successfully!" -ForegroundColor Cyan
    Write-Host "  Game / Runner folder : $Dir" -ForegroundColor White
    Write-Host "  Proxy DLL            : $dstDll" -ForegroundColor White
    Write-Host "  Config & Previews    : $stuff" -ForegroundColor White
    Write-Host "  Uninstaller          : $uninst" -ForegroundColor DarkGray
    Write-Host ""
    Write-Host "  NEXT STEPS:" -ForegroundColor Green
    if (Test-Path -LiteralPath "$stuff\rvas.json") {
        Write-Host "   1. Launch your game normally." -ForegroundColor White
        Write-Host "   2. Press F7 (or RB + D-Pad Left on controller) in-game!" -ForegroundColor White
    } else {
        Write-Host "   1. (Optional for live trainer cheats) Put your rvas.json inside:" -ForegroundColor White
        Write-Host "      $stuff\rvas.json" -ForegroundColor Yellow
        Write-Host "   2. Launch your game normally." -ForegroundColor White
        Write-Host "   3. Press F7 (or RB + D-Pad Left on controller) in-game!" -ForegroundColor White
    }
    Write-Host ""
}

function Uninstall-FromGameFolder([string]$Dir) {
    $Dir = $Dir.Trim().Trim('"')
    if (-not $Dir -or -not (Test-Path -LiteralPath $Dir -PathType Container)) {
        throw "Folder not found: '$Dir'"
    }
    $dstDll = Join-Path $Dir "dxgi.dll"
    $bak = "$dstDll.bak"
    $marker = Join-Path $Dir "menyooStuff\.menyoo_dxgi_installed"
    if (Test-Path -LiteralPath $dstDll) { Remove-Item -LiteralPath $dstDll -Force }
    if (Test-Path -LiteralPath $marker) { Remove-Item -LiteralPath $marker -Force }
    if (Test-Path -LiteralPath $bak) {
        Move-Item -LiteralPath $bak -Destination $dstDll -Force
        Write-Host "[Uninstall] Restored previous dxgi.dll from backup." -ForegroundColor Yellow
    }
    Write-Host "[Uninstall] Removed Menyoo DX12 proxy from $Dir (saved configs kept)." -ForegroundColor Green
}

Show-Banner

if ($Uninstall) {
    if (-not $GameDir) { $GameDir = Pick-FolderDialog "Pick the folder to uninstall Menyoo DX12 from" }
    if (-not $GameDir) { $GameDir = Read-Host "Paste the game/runner folder path" }
    Uninstall-FromGameFolder $GameDir
    exit 0
}

if ($Interactive -and (-not $GameDir) -and (-not $InstallDir) -and (-not $LaunchPreview)) {
    Write-Host "  Choose an option:" -ForegroundColor White
    Write-Host "   [1] Install into ANY DirectX 12 game or runner (drop-in dxgi.dll)" -ForegroundColor Green
    Write-Host "   [2] Launch Standalone Desktop Preview (test UI without a game)" -ForegroundColor Cyan
    Write-Host "   [3] Uninstall dxgi.dll from a game folder" -ForegroundColor Yellow
    Write-Host ""
    $choice = Read-Host "  Enter 1, 2, or 3"
    switch ($choice.Trim()) {
        "1" {
            Write-Host "  Pick the folder that contains your game or runner .exe..." -ForegroundColor Cyan
            $picked = Pick-FolderDialog "Select the folder containing your DirectX 12 game or runner .exe"
            if (-not $picked) {
                $picked = Read-Host "  Paste the folder path containing your .exe"
            }
            Install-IntoGameFolder $picked
            exit 0
        }
        "2" {
            $LaunchPreview = $true
        }
        "3" {
            $picked = Pick-FolderDialog "Select the folder to remove Menyoo dxgi.dll from"
            if (-not $picked) {
                $picked = Read-Host "  Paste the folder path to uninstall from"
            }
            Uninstall-FromGameFolder $picked
            exit 0
        }
        default {
            Write-Host "Cancelled." -ForegroundColor Yellow
            exit 0
        }
    }
}

if ($GameDir) {
    Install-IntoGameFolder $GameDir
    exit 0
}

# Default / Legacy preview staging mode
$TargetDir = if ($InstallDir) { [System.IO.Path]::GetFullPath($InstallDir) } else { [System.IO.Path]::GetFullPath("$RepoRoot\menyooStuff") }
Stage-StuffDir $TargetDir
$bins = Ensure-Built

Write-Host ""
Write-Host "  Ready!" -ForegroundColor Cyan
Write-Host "  Proxy DLL        : $($bins.Dll)" -ForegroundColor White
Write-Host "  Preview launcher : $($bins.Exe)" -ForegroundColor White
Write-Host "  Config directory : $TargetDir" -ForegroundColor White
Write-Host ""

if ($LaunchPreview) {
    $env:MENYOO_DX12_DIR = $TargetDir
    Start-Process -FilePath $bins.Exe
}
