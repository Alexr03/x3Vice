<#
.SYNOPSIS
    Packages a standalone prebuilt Release .zip (zero Rust required for end users).
#>
param(
    [string]$Version = "v2.0.0",
    [string]$OutDir = "",
    [string]$RvasPath = "",
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path "$PSScriptRoot\..").Path
if (-not $OutDir) { $OutDir = Join-Path $RepoRoot "dist" }

if (-not $SkipBuild) {
    Push-Location $RepoRoot
    try {
        & cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    } finally {
        Pop-Location
    }
}

$pkgName = "Menyoo-DX12-$Version-Windows-x64"
$stage   = Join-Path $OutDir $pkgName
$zipPath = Join-Path $OutDir "$pkgName.zip"

Remove-Item $stage, $zipPath -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path "$stage\scripts", "$stage\config", "$stage\assets\Previews" -Force | Out-Null

Copy-Item "$RepoRoot\Install-Menyoo.cmd"               "$stage\Install-Menyoo.cmd" -Force
Copy-Item "$RepoRoot\scripts\install.ps1"              "$stage\scripts\install.ps1" -Force
Copy-Item "$RepoRoot\target\release\dxgi.dll"          "$stage\dxgi.dll" -Force
Copy-Item "$RepoRoot\target\release\menyoo-preview.exe" "$stage\menyoo-preview.exe" -Force
Copy-Item "$RepoRoot\config\menyooConfig.example.ini"  "$stage\config\menyooConfig.example.ini" -Force
Copy-Item "$RepoRoot\config\rvas.example.json"         "$stage\config\rvas.example.json" -Force
if ($RvasPath -and (Test-Path -LiteralPath $RvasPath)) {
    Copy-Item -LiteralPath $RvasPath -Destination "$stage\config\rvas.json" -Force
}
Copy-Item "$RepoRoot\assets\Previews\*"                "$stage\assets\Previews" -Recurse -Force
Copy-Item "$RepoRoot\LICENSE"                          "$stage\LICENSE" -Force

@"
MENYOO DX12 ($Version) - All-In-One Quick Start (No Rust Needed!)
=================================================================

1. Unzip this entire folder anywhere on your PC.
2. Double-click Install-Menyoo.cmd and press 1.
3. Select the folder that contains your DirectX 12 game or runner .exe.
4. Launch your game normally and press F7 (or RB + D-Pad Left on controller)!

- Press 2 in Install-Menyoo.cmd to preview the menu on desktop without a game.
- To uninstall, double-click Uninstall-Menyoo.cmd inside your game folder.
- Discord: https://discord.gg/P5yrCNCDFT
"@ | Set-Content -LiteralPath "$stage\README.txt" -Encoding ASCII

Compress-Archive -Path $stage -DestinationPath $zipPath -Force
$szMB = [math]::Round((Get-Item $zipPath).Length / 1MB, 2)
Write-Host "Packaged Release ZIP: $zipPath ($szMB MB)" -ForegroundColor Green
