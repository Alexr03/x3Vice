<#
.SYNOPSIS
    Packages a standalone prebuilt Release .zip (zero Rust required for end users).
#>
[CmdletBinding()]
param(
    [string]$Version = "v2.0.3",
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
New-Item -ItemType Directory -Path "$stage\scripts", "$stage\config", "$stage\menyooStuff\Previews", "$stage\menyooStuff\Outfits", "$stage\menyooStuff\Vehicles", "$stage\menyooStuff\Spooner", "$stage\menyooStuff\Sounds", "$stage\menyooStuff\Fonts", "$stage\menyooStuff\Screenshots" -Force | Out-Null

Copy-Item "$RepoRoot\Install-Menyoo.cmd"               "$stage\Install-Menyoo.cmd" -Force
Copy-Item "$RepoRoot\scripts\install.ps1"              "$stage\scripts\install.ps1" -Force
Copy-Item "$RepoRoot\target\release\dxgi.dll"          "$stage\dxgi.dll" -Force
Copy-Item "$RepoRoot\target\release\menyoo-preview.exe" "$stage\menyoo-preview.exe" -Force
Copy-Item "$RepoRoot\config\menyooConfig.example.ini"  "$stage\config\menyooConfig.example.ini" -Force
Copy-Item "$RepoRoot\config\menyooConfig.example.ini"  "$stage\menyooStuff\menyooConfig.ini" -Force
Copy-Item "$RepoRoot\config\rvas.example.json"         "$stage\config\rvas.example.json" -Force
Copy-Item "$RepoRoot\config\rvas.example.json"         "$stage\menyooStuff\rvas.example.json" -Force
if ($RvasPath) {
    if (-not (Test-Path -LiteralPath $RvasPath)) {
        throw "RvasPath not found: $RvasPath"
    }
    $rvaJson = Get-Content -LiteralPath $RvasPath -Raw | ConvertFrom-Json
    $nzCount = 0
    foreach ($sec in @("globals", "functions", "hooks")) {
        if ($rvaJson.$sec) {
            foreach ($p in $rvaJson.$sec.PSObject.Properties) {
                if ($p.Value -and ($p.Value -ne "0x0") -and ($p.Value -ne 0)) { $nzCount++ }
            }
        }
    }
    if ($nzCount -lt 10) {
        throw "Refusing to bundle empty rvas.json ($nzCount non-zero entries): $RvasPath"
    }
    Copy-Item -LiteralPath $RvasPath -Destination "$stage\menyooStuff\rvas.json" -Force
    Copy-Item -LiteralPath $RvasPath -Destination "$stage\config\rvas.json" -Force
    Write-Host "[Bundle] Bundled rvas.json ($nzCount active RVAs) in menyooStuff/ and config/." -ForegroundColor Green
}
Copy-Item "$RepoRoot\assets\Previews\*"                "$stage\menyooStuff\Previews" -Recurse -Force
Copy-Item "$RepoRoot\LICENSE"                          "$stage\LICENSE" -Force

@"
MENYOO DX12 ($Version) - All-In-One Quick Start (No Rust Needed!)
=================================================================

EASIEST WAY (Automatic Installer):
1. Unzip this entire folder anywhere on your PC.
2. Double-click Install-Menyoo.cmd and press 1.
3. Select the folder that contains your Windows DirectX 12 engine or game .exe
   (NOT a game data folder, and NOT a desktop GUI launcher shortcut folder —
   if you pick a GUI launcher folder, Install-Menyoo.cmd auto-detects the
   real DirectX 12 engine folder and offers to install directly there!).

OR MANUAL DRAG-AND-DROP:
- Copy BOTH `dxgi.dll` AND the entire `menyooStuff` folder into the same folder as your DirectX 12 engine/game .exe!

IN-GAME:
- Press F7 (or RB + D-Pad Left on controller) to open/close.
- Press F6 to warp straight to your map waypoint (Shift+F6 opens Waypoint Manager).
- Press Ctrl + F7 to hot-reload config & rvas.json live.
- Troubleshooting: check menyooStuff\menyoo_proxy.log right after launching!
- Discord: https://discord.gg/P5yrCNCDFT
"@ | Set-Content -LiteralPath "$stage\README.txt" -Encoding ASCII

Compress-Archive -Path $stage -DestinationPath $zipPath -Force
$szMB = [math]::Round((Get-Item $zipPath).Length / 1MB, 2)
Write-Host "Packaged Release ZIP: $zipPath ($szMB MB)" -ForegroundColor Green
