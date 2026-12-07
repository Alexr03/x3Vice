<#
.SYNOPSIS
    Builds the release zip: x3Vice.dll and x3viceStuff\, to drag into a mods folder.
#>
[CmdletBinding()]
param(
    [string]$Version = "dev",
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$dist = Join-Path $root "dist"
$stage = Join-Path $dist "stage"
$stuff = Join-Path $stage "x3viceStuff"
$zip = Join-Path $dist "x3Vice-$Version.zip"

if (-not $SkipBuild) {
    cargo build --release --manifest-path "$root\Cargo.toml"
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
}

Remove-Item $stage, $zip -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path $stuff -Force | Out-Null

# The build is a dxgi.dll proxy that also starts when a mod loader loads it under any name.
Copy-Item "$root\target\release\dxgi.dll" "$stage\x3Vice.dll"
Copy-Item "$root\LICENSE" "$stuff\LICENSE.txt"
# No x3viceConfig.ini: the menu writes its own, and a drag-and-drop update must not replace the user's.
Copy-Item "$root\config\rvas.json", "$root\config\names.json", "$root\config\signatures.txt" $stuff
if (Test-Path "$root\config\natives.txt") { Copy-Item "$root\config\natives.txt" $stuff }
Copy-Item "$root\config\languages", "$root\config\scripts" $stuff -Recurse
Copy-Item "$root\assets\Previews" "$stuff\Previews" -Recurse

foreach ($f in "$stage\x3Vice.dll", "$stuff\rvas.json", "$stuff\names.json") {
    if ((Get-Item $f).Length -lt 10KB) { throw "$f is missing or empty" }
}

Compress-Archive -Path "$stage\*" -DestinationPath $zip -Force
Remove-Item $stage -Recurse -Force
Write-Host "Packaged $zip ($([math]::Round((Get-Item $zip).Length / 1MB, 2)) MB)"
