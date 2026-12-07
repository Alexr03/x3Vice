<#
.SYNOPSIS
    Packages a standalone prebuilt Release .zip (zero Rust required for end users).
#>
[CmdletBinding()]
param(
    [string]$Version = "v3.1.8",
    [string]$OutDir = "",
    [string]$RvasPath = "",
    [string]$NamesPath = "",
    [switch]$SkipBuild
)

$ErrorActionPreference = 'Stop'
$RepoRoot = (Resolve-Path -LiteralPath (Split-Path -Parent $PSScriptRoot)).Path
if (-not $OutDir) { $OutDir = Join-Path $RepoRoot "dist" }

function Copy-TreeLiteral([string]$SrcDir, [string]$DstDir) {
    if (-not $SrcDir -or (-not (Test-Path -LiteralPath $SrcDir -PathType Container))) { return }
    if (-not (Test-Path -LiteralPath $DstDir -PathType Container)) {
        New-Item -ItemType Directory -Path $DstDir -Force | Out-Null
    }
    foreach ($item in @(Get-ChildItem -LiteralPath $SrcDir -Force -ErrorAction SilentlyContinue)) {
        $dstPath = Join-Path $DstDir $item.Name
        if ($item.PSIsContainer) {
            Copy-TreeLiteral $item.FullName $dstPath
        } else {
            Copy-Item -LiteralPath $item.FullName -Destination $dstPath -Force
        }
    }
}

if (-not $SkipBuild) {
    Push-Location $RepoRoot
    try {
        & cargo build --release
        if ($LASTEXITCODE -ne 0) { throw "cargo build --release failed" }
    } finally {
        Pop-Location
    }
}

$pkgName = "x3Vice-DX12-$Version-Windows-x64"
$stage   = Join-Path $OutDir $pkgName
$zipPath = Join-Path $OutDir "$pkgName.zip"

Remove-Item $stage, $zipPath -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path "$stage\scripts", "$stage\config", "$stage\config\languages", "$stage\config\scripts", "$stage\x3viceStuff\Previews", "$stage\x3viceStuff\Outfits", "$stage\x3viceStuff\Vehicles", "$stage\x3viceStuff\Spooner", "$stage\x3viceStuff\Maps", "$stage\x3viceStuff\Sounds", "$stage\x3viceStuff\Fonts", "$stage\x3viceStuff\Screenshots", "$stage\x3viceStuff\plugins", "$stage\x3viceStuff\languages", "$stage\x3viceStuff\scripts" -Force | Out-Null

@'
x3Vice DX12 - Plugins & Scripts Quick-Start Guide (x3viceStuff\plugins\)
========================================================================

Want to add your own actions, macros, HUDs, or submenus to x3Vice DX12?
Pick whichever option fits you best:

------------------------------------------------------------------------
OPTION A: ZERO-COMPILE .ms SCRIPTS (30 Seconds -- Notepad Only!)
------------------------------------------------------------------------
No compiler or coding tools needed!
1. Open Notepad and save a plain text file inside:
     x3viceStuff\scripts\my_script.ms
2. Paste any commands you want (one per line):
     # My First x3Vice Script
     notify My Script | Hello from Notepad!
     god_mode on
     never_wanted on
     set_time 18 30
     repeat 2
       set_time_scale 0.50
       wait 600
       set_time_scale 1.00
       wait 400
     end
     notify My Script | Done!
3. Press Ctrl + F7 in-game to hot-reload scripts, then open:
     Main Menu -> Scripts & Macros -> my_script.ms
   (See x3viceStuff\scripts\demo_stunt_boost.ms for a live example.
    Supported commands: notify, wait, teleport, spawn_vehicle, spawn_ped,
    give_item, equip_item, set_weather, set_time, set_time_scale, god_mode,
    never_wanted, rainbomizer_traffic, rainbomizer_peds, repeat N ... end.)

------------------------------------------------------------------------
OPTION B: NATIVE 64-BIT .dll PLUGINS (Rust or C/C++, SDK v2)
------------------------------------------------------------------------
Drop any compiled 64-bit Windows *.dll into this folder (x3viceStuff\plugins\).
x3Vice DX12 auto-loads every *.dll here on startup (when [plugins] enabled = true
in x3viceStuff\x3viceConfig.ini) and exposes their submenus under:
  Main Menu -> Plugins

Hot-reload / unload anytime without restarting:
  Main Menu -> Plugins -> Reload Plugins  /  Unload All Plugins
Diagnostics log to: x3viceStuff\plugins.log  (0.00 ms overhead when empty!)

B1. Build the Rust Template (Recommended -- Safe SDK v2):
  1. Clone https://github.com/joeplenty/menyoo-dx12 and install Rust (https://rustup.rs/).
  2. Edit `examples/hello-plugin/src/lib.rs` (uses `crates/x3vice-plugin-sdk` v2:
     nested submenus, actions/toggles/sliders, world/spawn APIs, 2D HUD overlays).
  3. Build & drop in:
       cargo build --release -p hello-plugin
     Copy `target\release\hello_plugin.dll` -> `x3viceStuff\plugins\`.

B2. Build a 25-Line C / C++ Plugin (Zero SDK Dependencies -- C-ABI v2):
  Save as `my_plugin.c` (export `x3vice_plugin_init`; optional `x3vice_plugin_tick`
  and `x3vice_plugin_shutdown`):

    #include <stdint.h>
    #include <stdbool.h>
    #include <stddef.h>

    typedef struct { uint32_t api_version; const char *name, *ver, *author, *desc; } X3VicePluginInfo;
    typedef struct {
        uint32_t api_version, struct_size;
        void     (*log)(uint32_t level, const char* msg);
        void     (*notify)(const char* title, const char* sub, const char* body);
        uint64_t (*game_base)(void);
        uint64_t (*lookup_rva)(const char* key);
        bool     (*safe_read)(uint64_t addr, uint8_t* dst, size_t len);
        bool     (*safe_write)(uint64_t addr, const uint8_t* src, size_t len);
        uint64_t (*local_ped)(void);
        uint64_t (*current_vehicle)(void);
        bool     (*get_player_pos)(float* out_xyz);
        bool     (*teleport_player)(float x, float y, float z);
        uint32_t (*register_submenu)(const char* title, const char* desc);
        uint32_t (*add_action)(uint32_t sub, const char* lbl, const char* desc, void (*cb)(uintptr_t), uintptr_t ud);
        /* Followed by add_toggle, add_slider + 10 SDK v2 callbacks (see crates/x3vice-plugin-sdk/src/lib.rs) */
    } X3VicePluginApi;

    static const X3VicePluginApi* G = NULL;
    static void on_hello(uintptr_t ud) { (void)ud; G->notify("My C Plugin", "Live!", "Hello from C DLL!"); }

    __declspec(dllexport) int32_t x3vice_plugin_init(const X3VicePluginApi* api, X3VicePluginInfo* info) {
        if (!api || api->api_version < 1) return -1;
        G = api;
        if (info) { info->api_version = 2; info->name = "My C Plugin"; info->ver = "1.0"; info->author = "You"; info->desc = "Minimal C plugin"; }
        uint32_t sub = api->register_submenu("My C Plugin", "Custom C/C++ submenu");
        api->add_action(sub, "Say Hello", "Show a live toast", on_hello, 0);
        return 0;
    }

  Compile (x64):
    MSVC:  cl /LD /O2 my_plugin.c
    MinGW: gcc -shared -O2 my_plugin.c -o my_plugin.dll
  Then copy `my_plugin.dll` into `x3viceStuff\plugins\` and press Reload Plugins!

SECURITY NOTE: Only load plugin DLLs from authors you trust -- native DLLs run in-process.
'@ | Set-Content -LiteralPath "$stage\x3viceStuff\plugins\README.txt" -Encoding ASCII

Copy-Item "$RepoRoot\Install-x3Vice.cmd"               "$stage\Install-x3Vice.cmd" -Force
@"
@echo off
title x3Vice DX12 - Universal Uninstaller
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0scripts\install.ps1" -Uninstall
if errorlevel 1 (
    echo.
    echo Uninstaller stopped with an error. Check the message above.
)
echo.
pause
"@ | Set-Content -LiteralPath "$stage\Uninstall-x3Vice.cmd" -Encoding ASCII
Copy-Item "$RepoRoot\scripts\install.ps1"              "$stage\scripts\install.ps1" -Force
Copy-Item "$RepoRoot\target\release\dxgi.dll"          "$stage\dxgi.dll" -Force
Copy-Item "$RepoRoot\target\release\x3vice-preview.exe" "$stage\x3vice-preview.exe" -Force
Copy-Item "$RepoRoot\config\x3viceConfig.example.ini"  "$stage\config\x3viceConfig.example.ini" -Force
Copy-Item "$RepoRoot\config\x3viceConfig.example.ini"  "$stage\x3viceStuff\x3viceConfig.ini" -Force
Copy-Item "$RepoRoot\config\rvas.example.json"         "$stage\config\rvas.example.json" -Force
Copy-Item "$RepoRoot\config\rvas.example.json"         "$stage\x3viceStuff\rvas.example.json" -Force
if (Test-Path -LiteralPath "$RepoRoot\config\names.example.json") {
    Copy-Item "$RepoRoot\config\names.example.json"    "$stage\config\names.example.json" -Force
    Copy-Item "$RepoRoot\config\names.example.json"    "$stage\x3viceStuff\names.example.json" -Force
}
if (Test-Path -LiteralPath "$RepoRoot\config\languages" -PathType Container) {
    Copy-TreeLiteral "$RepoRoot\config\languages" "$stage\config\languages"
    Copy-TreeLiteral "$RepoRoot\config\languages" "$stage\x3viceStuff\languages"
}
if (Test-Path -LiteralPath "$RepoRoot\config\scripts" -PathType Container) {
    Copy-TreeLiteral "$RepoRoot\config\scripts" "$stage\config\scripts"
    Copy-TreeLiteral "$RepoRoot\config\scripts" "$stage\x3viceStuff\scripts"
}
if ($RvasPath) {
    if (-not (Test-Path -LiteralPath $RvasPath)) {
        throw "RvasPath not found: $RvasPath"
    }
    $rvaJson = Get-Content -LiteralPath $RvasPath -Raw | ConvertFrom-Json
    $nzCount = 0
    foreach ($sec in @("globals", "offsets", "functions", "hooks")) {
        if ($rvaJson.$sec) {
            foreach ($p in $rvaJson.$sec.PSObject.Properties) {
                $sv = "$($p.Value)".Trim()
                if ($sv -and ($sv -notmatch '^(0x)?0+$')) { $nzCount++ }
            }
        }
    }
    if ($nzCount -lt 10) {
        throw "Refusing to bundle empty rvas.json ($nzCount non-zero entries): $RvasPath"
    }
    Copy-Item -LiteralPath $RvasPath -Destination "$stage\x3viceStuff\rvas.json" -Force
    Copy-Item -LiteralPath $RvasPath -Destination "$stage\config\rvas.json" -Force
    Write-Host "[Bundle] Bundled rvas.json ($nzCount active RVAs) in x3viceStuff/ and config/." -ForegroundColor Green
}
if ($NamesPath) {
    if (-not (Test-Path -LiteralPath $NamesPath)) {
        throw "NamesPath not found: $NamesPath"
    }
    $namesRaw = Get-Content -LiteralPath $NamesPath -Raw -Encoding UTF8
    $namesCount = 0
    try {
        $namesJson = $namesRaw | ConvertFrom-Json
        foreach ($sec in @("peds", "vehicles", "weapons", "outfits", "animations", "wardrobe_items", "missions", "stats", "body_morphs", "tattoos", "items", "locations", "vehicle_mod_items")) {
            $obj = $namesJson.$sec
            if ($obj) {
                if ($obj -is [System.Array]) {
                    foreach ($entry in $obj) {
                        if ($sec -eq "locations") {
                            if ($entry.name -and (([double]$entry.x -ne 0.0) -or ([double]$entry.y -ne 0.0) -or ([double]$entry.z -ne 0.0))) {
                                $namesCount++
                            }
                            continue
                        }
                        $h = $entry.item_hash
                        if (-not $h) { $h = $entry.expr_hash }
                        if (-not $h) { $h = $entry.dict_hash }
                        if (-not $h) { $h = $entry.script_hash }
                        if (-not $h) { $h = $entry.script_hash32 }
                        if (-not $h) { $h = $entry.hash64 }
                        if (-not $h) { $h = $entry.hash32 }
                        if (-not $h) { $h = $entry.hash }
                        $hs = "$h".Trim()
                        if ($hs -and ($hs -notmatch '^(0x)?0+$')) { $namesCount++ }
                    }
                } else {
                    foreach ($p in $obj.PSObject.Properties) {
                        $k = "$($p.Name)".Trim()
                        if ($k -and ($k -notmatch '^(0x)?0+$')) { $namesCount++ }
                    }
                }
            }
        }
    } catch {
        # Fallback for very large names.json files (>2 MB on Windows PowerShell 5.1).
        foreach ($hit in [regex]::Matches($namesRaw, '"0[xX][0-9a-fA-F]{1,16}"')) {
            if ($hit.Value -notmatch '"0[xX]0+"') { $namesCount++ }
        }
    }
    if ($namesCount -lt 10) {
        throw "Refusing to bundle empty names.json ($namesCount entries): $NamesPath"
    }
    Copy-Item -LiteralPath $NamesPath -Destination "$stage\x3viceStuff\names.json" -Force
    Copy-Item -LiteralPath $NamesPath -Destination "$stage\config\names.json" -Force
    Write-Host "[Bundle] Bundled names.json ($namesCount catalog names) in x3viceStuff/ and config/." -ForegroundColor Green
}
Copy-TreeLiteral "$RepoRoot\assets\Previews"           "$stage\x3viceStuff\Previews"
Copy-Item -LiteralPath "$RepoRoot\LICENSE"             -Destination "$stage\LICENSE" -Force
Copy-Item -LiteralPath "$RepoRoot\README.md"           -Destination "$stage\README.md" -Force
Copy-Item -LiteralPath "$RepoRoot\CHANGELOG.md"        -Destination "$stage\CHANGELOG.md" -Force

@"
x3Vice DX12 ($Version) - All-In-One Quick Start (No Rust Needed!)
=================================================================

EASIEST WAY (Automatic Installer):
1. Unzip this entire folder anywhere on your PC.
2. Double-click Install-x3Vice.cmd and press 1.
3. Select the folder that contains your Windows DirectX 12 engine or game .exe
   (NOT a game data folder, and NOT a desktop GUI launcher shortcut folder --
   if you pick a GUI launcher folder, Install-x3Vice.cmd auto-detects the
   real DirectX 12 engine folder and offers to install directly there!).

OR MANUAL DRAG-AND-DROP:
- Copy BOTH `dxgi.dll` AND the entire `x3viceStuff` folder into the same folder as your DirectX 12 engine/game .exe!

TO UNINSTALL:
- Double-click Uninstall-x3Vice.cmd right here in this folder (auto-detects installed engine folders and cleanly removes dxgi.dll, x3viceStuff & Uninstall-x3Vice.cmd without touching game files or saves!).

IN-GAME:
- Press F7 (or RB + D-Pad Left on controller) to open/close.
- Press F6 to warp straight to your map waypoint (Shift+F6 opens Waypoint Manager).
- Press Ctrl + F7 to hot-reload config, rvas.json, names.json, languages & scripts live.
- Troubleshooting: check x3viceStuff\x3vice_proxy.log right after launching!
- Discord: https://discord.gg/P5yrCNCDFT
"@ | Set-Content -LiteralPath "$stage\README.txt" -Encoding ASCII

Compress-Archive -LiteralPath $stage -DestinationPath $zipPath -Force
$szMB = [math]::Round((Get-Item -LiteralPath $zipPath).Length / 1MB, 2)
Write-Host "Packaged Release ZIP: $zipPath ($szMB MB)" -ForegroundColor Green
