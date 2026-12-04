//! Cleanroom example native plugin (`hello_plugin.dll`) demonstrating `menyoo-plugin-sdk` v1.
//!
//! Build with `cargo build --release -p hello-plugin` and copy
//! `target/release/hello_plugin.dll` into `menyooStuff/plugins/`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use menyoo_plugin_sdk::{PluginContext, define_menyoo_plugin};

static DEMO_TOGGLE: AtomicBool = AtomicBool::new(false);
static DEMO_SCALE_BITS: AtomicU32 = AtomicU32::new(1.0f32.to_bits());
static TICK_COUNTER: AtomicU32 = AtomicU32::new(0);

fn on_init(ctx: PluginContext) -> Result<(), String> {
    ctx.log_info("Hello Plugin initializing (menyoo-plugin-sdk v1)...");

    let menu = ctx
        .register_submenu(
            "Hello Plugin (SDK Demo)",
            "Example native Rust plugin showcasing live memory, teleport, toggle & slider APIs!",
        )
        .ok_or_else(|| "Host failed to register plugin submenu".to_owned())?;

    // 1. Live memory & player state inspection action
    menu.on_action(
        "Inspect Player & Base",
        "Reads game_base, lookup_rva(\"local_player_ped\"), safe_read, local_ped & player_pos",
        move || {
            let base = ctx.game_base();
            let rva = ctx.lookup_rva("local_player_ped").unwrap_or(0);
            let ped = ctx.local_ped().unwrap_or(0);
            let probed = if base != 0 && rva != 0 {
                ctx.safe_read::<u64>(base + rva).unwrap_or(0)
            } else {
                0
            };
            let pos_str = match ctx.player_pos() {
                Some([x, y, z]) => format!("({x:.1}, {y:.1}, {z:.1})"),
                None => "(unavailable)".to_owned(),
            };
            let msg = format!(
                "Base=0x{base:X} RVA=0x{rva:X} Ped=0x{ped:X} Read=0x{probed:X} XYZ={pos_str}"
            );
            ctx.log_info(&msg);
            ctx.notify("Hello Plugin", "Live Inspector", &msg);
        },
    );

    // 2. Teleport API action (+3m upward hop)
    menu.on_action(
        "Hop Up +3m (Teleport API)",
        "Reads current player coordinates and teleports +3.0m upward via teleport_player!",
        move || {
            if let Some([x, y, z]) = ctx.player_pos() {
                let target = [x, y, z + 3.0];
                if ctx.teleport_player(target) {
                    let msg = format!("Hopped to ({:.1}, {:.1}, {:.1})!", target[0], target[1], target[2]);
                    ctx.log_info(&msg);
                    ctx.notify("Hello Plugin", "Teleport API", &msg);
                } else {
                    ctx.notify(
                        "Hello Plugin",
                        "Teleport Unavailable",
                        "Launch live gameplay with hook enabled to teleport.",
                    );
                }
            } else {
                ctx.notify(
                    "Hello Plugin",
                    "Position Unavailable",
                    "Player coordinates are not available yet.",
                );
            }
        },
    );

    // 3. Toggle with live ON/OFF state & toast feedback
    menu.on_toggle(
        "Demo Plugin Toggle",
        "Demonstrates native ON/OFF toggle callbacks in menyoo-plugin-sdk!",
        false,
        move |enabled| {
            DEMO_TOGGLE.store(enabled, Ordering::Relaxed);
            let state_lbl = if enabled { "ON" } else { "OFF" };
            let ticks = TICK_COUNTER.load(Ordering::Relaxed);
            let msg = format!("Demo Plugin Toggle -> {state_lbl} (plugin ticks: {ticks})");
            ctx.log_info(&msg);
            ctx.notify("Hello Plugin", &format!("Toggle {state_lbl}"), &msg);
        },
    );

    // 4. Slider (`0.5..=5.0`, step `0.5`) with Left/Right live stepping
    menu.on_slider(
        "Demo Scale Factor",
        "Demonstrates Left/Right native slider callbacks (0.5x - 5.0x, step 0.5)!",
        1.0,
        0.5,
        5.0,
        0.5,
        move |val| {
            DEMO_SCALE_BITS.store(val.to_bits(), Ordering::Relaxed);
            let msg = format!("Demo Scale Factor set to {val:.1}x");
            ctx.log_info(&msg);
            ctx.notify("Hello Plugin", "Slider Updated", &msg);
        },
    );

    ctx.log_info("Hello Plugin initialized cleanly (4 menu items registered).");
    Ok(())
}

fn on_tick(_ctx: PluginContext) {
    TICK_COUNTER.fetch_add(1, Ordering::Relaxed);
}

fn on_shutdown(ctx: PluginContext) {
    DEMO_TOGGLE.store(false, Ordering::Relaxed);
    DEMO_SCALE_BITS.store(1.0f32.to_bits(), Ordering::Relaxed);
    ctx.log_info("Hello Plugin shut down cleanly.");
}

define_menyoo_plugin! {
    name: "Hello Plugin",
    version: "1.0.0",
    author: "Menyoo DX12",
    description: "Cleanroom Rust SDK demo plugin (live memory, teleport, toggle & slider).",
    init: on_init,
    tick: Some(on_tick),
    shutdown: Some(on_shutdown),
}
