<#
.SYNOPSIS
    One-command Windows installer for Menyoo DX12 (`menyoo-dx12`).
.DESCRIPTION
    Stages the `menyooStuff` config & save directory (default INI settings and cleanroom
    `rvas.example.json`), builds the release `menyoo-preview.exe` binary, and optionally
    launches the interactive Win32 preview window.
#>
param(
    [string]$InstallDir = "$PSScriptRoot\..\menyooStuff",
    [switch]$SkipBuild,
    [switch]$LaunchPreview
)

$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path "$PSScriptRoot\..").Path
$TargetDir = [System.IO.Path]::GetFullPath($InstallDir)

Write-Host ""
Write-Host "  ==============================================" -ForegroundColor Cyan
Write-Host "    MENYOO DX12 — DirectX 12 Overlay Installer" -ForegroundColor Cyan
Write-Host "  ==============================================" -ForegroundColor Cyan
Write-Host ""

$folders = @(
    $TargetDir,
    "$TargetDir\Outfits",
    "$TargetDir\Vehicles",
    "$TargetDir\Spooner",
    "$TargetDir\Sounds",
    "$TargetDir\Fonts",
    "$TargetDir\Previews",
    "$TargetDir\Captures"
)
foreach ($f in $folders) {
    if (-not (Test-Path -LiteralPath $f)) {
        New-Item -ItemType Directory -Path $f -Force | Out-Null
    }
}

$srcPreviews = "$RepoRoot\assets\Previews"
if (Test-Path -LiteralPath $srcPreviews) {
    Copy-Item -Path "$srcPreviews\*" -Destination "$TargetDir\Previews" -Recurse -Force
    Write-Host "[0/2] Staged studio preview PNG cards: $TargetDir\Previews" -ForegroundColor Green
}

$cfgDst = "$TargetDir\menyooConfig.ini"
if (-not (Test-Path -LiteralPath $cfgDst)) {
    Copy-Item -LiteralPath "$RepoRoot\config\menyooConfig.example.ini" -Destination $cfgDst -Force
    Write-Host "[1/2] Created default config: $cfgDst" -ForegroundColor Green
} else {
    Write-Host "[1/2] Preserved existing config: $cfgDst" -ForegroundColor Yellow
}

Copy-Item -LiteralPath "$RepoRoot\config\rvas.example.json" -Destination "$TargetDir\rvas.example.json" -Force

if (-not $SkipBuild) {
    Write-Host "[2/2] Building release binary (`cargo build --release`)..." -ForegroundColor Green
    Push-Location $RepoRoot
    try {
        & cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build failed with exit code $LASTEXITCODE" }
    } finally {
        Pop-Location
    }
} else {
    Write-Host "[2/2] Skipped cargo build (-SkipBuild)." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "  Installation complete!" -ForegroundColor Cyan
Write-Host "  Config directory : $TargetDir" -ForegroundColor White
Write-Host "  Preview launcher : $RepoRoot\target\release\menyoo-preview.exe" -ForegroundColor White
Write-Host "  Env variable     : `$env:MENYOO_DX12_DIR = '$TargetDir'" -ForegroundColor DarkGray
Write-Host ""

if ($LaunchPreview) {
    $env:MENYOO_DX12_DIR = $TargetDir
    Start-Process -FilePath "$RepoRoot\target\release\menyoo-preview.exe"
}
