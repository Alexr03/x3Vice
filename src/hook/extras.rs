//! Features written on script natives only: no address-table function behind any of them.
//!
//! One table, [`EXTRAS`]: a row's index is its id, used by `Action::Extra`, `Row::Extra` in the
//! layout and `MainThreadCmd::Extra`. To add a feature, add a row and an arm in [`apply`], run
//! `python scripts/check-natives.py`, and give it a page in `src/layout.rs`.
//!
//! Which native does what, and the argument values, follow what ScriptHook VI's trainer found
//! working in the game (docs/TRAINER.md); the code is ours.

use super::*;
use std::sync::atomic::AtomicU64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Runs once when chosen.
    Action,
    /// On / off, applied when it changes.
    Toggle,
    /// On / off, applied again every this many game ticks while on (the game forgets it).
    Hold(u64),
}

pub struct Extra {
    pub label: &'static str,
    pub desc: &'static str,
    pub kind: Kind,
}

pub const EXTRAS: &[Extra] = &[
    /* 0 */ Extra { label: "Suicide", desc: "Sets your health to zero.", kind: Kind::Action },
    /* 1 */ Extra { label: "Only You Can Hurt You", desc: "Only damage you cause yourself counts.", kind: Kind::Hold(30) },
    /* 2 */ Extra { label: "Auto-Walk", desc: "Walks forward on its own, the way you are facing.", kind: Kind::Hold(25) },
    /* 3 */ Extra { label: "Perfect Accuracy", desc: "Sets your accuracy to 100.", kind: Kind::Action },
    /* 4 */ Extra { label: "Hazard Lights", desc: "Both indicators on the vehicle you are in.", kind: Kind::Toggle },
    /* 5 */ Extra { label: "Handbrake", desc: "Holds the handbrake on.", kind: Kind::Hold(15) },
    /* 6 */ Extra { label: "Burst Tyres", desc: "Bursts every tyre of the vehicle you are in.", kind: Kind::Action },
    /* 7 */ Extra { label: "Fix Tyres", desc: "Mends every tyre of the vehicle you are in.", kind: Kind::Action },
    /* 8 */ Extra { label: "Mark As Mine", desc: "Tells the game you own the vehicle you are in.", kind: Kind::Action },
    /* 9 */ Extra { label: "Everyone Flees", desc: "Pedestrians run from you.", kind: Kind::Hold(1) },
    /* 10 */ Extra { label: "Kill Nearby Peds", desc: "Everyone within 30 m, except you.", kind: Kind::Action },
    /* 11 */ Extra { label: "Repair Nearby Vehicles", desc: "Every vehicle within 30 m.", kind: Kind::Action },
    /* 12 */ Extra { label: "No Trains", desc: "Stops random trains appearing.", kind: Kind::Hold(60) },
    /* 13 */ Extra { label: "No Boats", desc: "Stops random boats appearing.", kind: Kind::Hold(60) },
    /* 14 */ Extra { label: "No Random Police", desc: "Stops patrols appearing on their own.", kind: Kind::Hold(60) },
    /* 15 */ Extra { label: "Camera Shake", desc: "A steady shake on the gameplay camera.", kind: Kind::Toggle },
    /* 16 */ Extra { label: "Clear Screen Effects", desc: "Removes screen filters and effects left on.", kind: Kind::Action },
    /* 17 */ Extra { label: "Next Radio Station", desc: "Skips the radio forward one station.", kind: Kind::Action },
    /* 18 */ Extra { label: "Hands Up", desc: "The nearest ped within 25 m puts their hands up.", kind: Kind::Action },
    /* 19 */ Extra { label: "Attack Me", desc: "The nearest ped within 25 m fights you.", kind: Kind::Action },
    /* 20 */ Extra { label: "Freeze", desc: "Holds the nearest ped within 25 m in place.", kind: Kind::Action },
    /* 21 */ Extra { label: "Unfreeze", desc: "Lets the nearest ped within 25 m move again.", kind: Kind::Action },
    /* 22 */ Extra { label: "Kill", desc: "Kills the nearest ped within 25 m.", kind: Kind::Action },
    /* 23 */ Extra { label: "Delete", desc: "Removes the nearest ped within 25 m from the world.", kind: Kind::Action },
    /* 24 */ Extra { label: "Minimap Blips", desc: "Puts peds and vehicles within 60 m on the game's own minimap.", kind: Kind::Hold(60) },
    /* 25 */ Extra { label: "Go To Second Character", desc: "Teleports you to the story's other lead, when they are in the world.", kind: Kind::Action },
    /* 26 */ Extra { label: "Bring Second Character", desc: "Moves the story's other lead to just in front of you.", kind: Kind::Action },
    /* 27 */ Extra { label: "Fast Health Recharge", desc: "Your health comes back five times faster.", kind: Kind::Hold(60) },
    /* 28 */ Extra { label: "Sweaty", desc: "Covers your character in sweat. Turn it off to dry.", kind: Kind::Toggle },
    /* 29 */ Extra { label: "Spawn Ped (Script Route)", desc: "Experimental. Copies the nearest ped (or you) 3 m ahead through the game's own script. Does nothing until enabled in natives.txt; see script_spawn.log.", kind: Kind::Action },
    /* 30 */ Extra { label: "Switch Character (Script Route)", desc: "Experimental. Switches between Jason and Lucia through the game's own script. Does nothing until enabled in natives.txt; see script_spawn.log.", kind: Kind::Action },
    /* 31 */ Extra { label: "Give Weapon (Script Route)", desc: "Experimental. Gives you one fixed weapon, the Vom Feuer VF5, through a script function written at run time. Does nothing until enabled in natives.txt; see script_spawn.log.", kind: Kind::Action },
    /* 32 */ Extra { label: "Spawn Vehicle (Script Route)", desc: "Experimental. Copies the vehicle you are in (or the menu's last one) 5 m ahead through a script function written at run time. Does nothing until enabled in natives.txt; see script_spawn.log.", kind: Kind::Action },
];

/// The game's blips made by Minimap Blips: entity pointer and blip id.
static BLIPS: Mutex<Vec<(u64, i32)>> = Mutex::new(Vec::new());

/// Which toggles are on, one bit per id.
static ON: AtomicU64 = AtomicU64::new(0);

pub fn is_on(id: u16) -> bool {
    ON.load(Ordering::Relaxed) & (1 << id) != 0
}

/// The menu chose row `id`: flips a toggle (returning its new state) and queues the work.
pub fn choose(id: u16) -> Option<bool> {
    let extra = EXTRAS.get(id as usize)?;
    let on = match extra.kind {
        Kind::Action => true,
        _ => ON.fetch_xor(1 << id, Ordering::Relaxed) & (1 << id) == 0,
    };
    enqueue(MainThreadCmd::Extra { id, on }).then_some(on)
}

/// Everything off again (Reset All).
pub(super) fn reset(base: u64, rvas: &RvaTable) {
    let was = ON.swap(0, Ordering::Relaxed);
    for id in 0..EXTRAS.len() as u16 {
        if was & (1 << id) != 0 {
            apply(base, rvas, id, false);
        }
    }
}

/// Re-applies the held toggles. Called every game tick; does nothing while none is on.
pub(super) fn tick(tick: u64) {
    let on = ON.load(Ordering::Relaxed);
    if on == 0 {
        return;
    }
    let Some((base, rvas)) = HOOK_STATE.try_lock().ok().and_then(|g| g.as_ref().map(|h| (h.base, Arc::clone(&h.rvas))))
    else {
        return;
    };
    for (id, extra) in EXTRAS.iter().enumerate() {
        if let Kind::Hold(every) = extra.kind
            && on & (1 << id) != 0
            && tick % every == 0
        {
            apply(base, &rvas, id as u16, true);
        }
    }
}

fn player(base: u64, rvas: &RvaTable) -> Option<(u64, [u64; 2])> {
    let ped = read_local_ped(base, rvas)?;
    Some((ped, get_entity_script_handle(base, rvas, ped)?.0))
}

fn vehicle(base: u64, rvas: &RvaTable) -> Option<[u64; 2]> {
    Some(get_entity_script_handle(base, rvas, read_current_vehicle(base, rvas)?)?.0)
}

/// The ped closest to the player within 25 m, as a raw pointer.
pub(super) fn nearest_ped(base: u64, rvas: &RvaTable) -> Option<u64> {
    let me = read_local_ped(base, rvas)?;
    let (_, _, _, pos) = trainer::read_entity_basis_and_pos(me, rvas)?;
    trainer::find_nearby_entities_in_pool(base, rvas, rvas.ped_pool, pos, 25.0, &[me], 16)
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, ped)| ped)
}

/// Removes one of the game's blips. The native takes it by pointer and zeroes it.
fn remove_blip(blip: i32) {
    #[repr(align(16))]
    struct Cell(#[allow(dead_code)] [u64; 2]);
    let mut cell = Cell([u64::from(blip as u32), 0]);
    natives::call(0xB8555AB50D3C3625 /* HUD::REMOVE_BLIP */, &[Arg::P(&mut cell as *mut Cell as usize)]);
}

/// Minimap Blips: a blip for each ped and vehicle near the player, pinned to it so the game
/// moves it; blips of what has gone are removed. As Kerosene does it (a blip at the entity's
/// position, then attached), inside the story script's context because blips belong to a script.
fn sync_blips(base: u64, rvas: &RvaTable, on: bool) {
    let Ok(mut blips) = BLIPS.try_lock() else { return };
    let mut near: Vec<(u64, bool)> = Vec::new();
    if on
        && let Some(me) = read_local_ped(base, rvas)
        && let Some((_, _, _, pos)) = trainer::read_entity_basis_and_pos(me, rvas)
    {
        let own = read_current_vehicle(base, rvas).unwrap_or(0);
        for (pool, vehicle, limit) in [(rvas.ped_pool, false, 20), (rvas.vehicle_pool, true, 12)] {
            for (_, ent) in trainer::find_nearby_entities_in_pool(base, rvas, pool, pos, 60.0, &[me, own], limit) {
                near.push((ent, vehicle));
            }
        }
    }
    let gone: Vec<i32> = blips.iter().filter(|(e, _)| !near.iter().any(|(n, _)| n == e)).map(|&(_, b)| b).collect();
    let fresh: Vec<(u64, bool)> = near.iter().copied().filter(|(n, _)| !blips.iter().any(|(e, _)| e == n)).collect();
    if gone.is_empty() && fresh.is_empty() {
        return;
    }
    let Some(_scope) = story_script_scope(base, rvas) else { return };
    for blip in gone {
        remove_blip(blip);
    }
    blips.retain(|(e, _)| near.iter().any(|(n, _)| n == e));
    for (ent, vehicle) in fresh {
        let (Some(h), Some((_, _, _, pos))) =
            (get_entity_script_handle(base, rvas, ent), trainer::read_entity_basis_and_pos(ent, rvas))
        else {
            continue;
        };
        let style = trainer::joaat32_lower(if vehicle { "blip_style_companion" } else { "blip_style_friendly" });
        let Some(made) = natives::call(0x09692FFDAAB262AC /* MAP::BLIP_ADD_FOR_COORDS */, &[Arg::I(i64::from(style)), Arg::V(pos)])
        else {
            continue;
        };
        let mut blip = made[0] as i32;
        if blip == 0 {
            continue;
        }
        // Pin it to the entity; the hash is the one the game's own scripts pass.
        if let Some(got) = natives::call(
            0x62918CED7CBC0752, /* _UNNAMED::_0x62918CED7CBC0752 */
            &[Arg::I(i64::from(blip)), Arg::H(h.0), Arg::I(0x48C7_6438), Arg::I(0), Arg::B(true)],
        ) && got[0] as i32 != 0
            && got[0] as i32 != -1
        {
            blip = got[0] as i32;
        }
        blips.push((ent, blip));
    }
}

/// Handles of the entities of `pool` within 30 m of the player, the player excluded.
fn nearby(base: u64, rvas: &RvaTable, pool: u64) -> Vec<[u64; 2]> {
    let Some(ped) = read_local_ped(base, rvas) else { return Vec::new() };
    let Some((_, _, _, pos)) = trainer::read_entity_basis_and_pos(ped, rvas) else { return Vec::new() };
    trainer::find_nearby_entities_in_pool(base, rvas, pool, pos, 30.0, &[ped], 48)
        .into_iter()
        .filter_map(|(_, ent)| get_entity_script_handle(base, rvas, ent).map(|h| h.0))
        .collect()
}

pub(super) fn apply(base: u64, rvas: &RvaTable, id: u16, on: bool) {
    const NONE: [u64; 2] = [0, 0];
    match id {
        0 => {
            if let Some((_, me)) = player(base, rvas) {
                natives::call(
                    0x742054EA53D89812, /* ENTITY::SET_ENTITY_HEALTH */
                    &[Arg::H(me), Arg::I(0), Arg::H(NONE), Arg::B(false), Arg::B(false)],
                );
            }
        }
        1 => {
            if let Some((_, me)) = player(base, rvas) {
                natives::call(0xCF6A2BCFB8CA6797 /* ENTITY::SET_ENTITY_ONLY_DAMAGED_BY_PLAYER */, &[Arg::H(me), Arg::B(on)]);
            }
        }
        2 => {
            // The heading is absolute: with 0 the ped turns to face north and walks into a wall.
            if on
                && let Some((_, me)) = player(base, rvas)
                && let Some(index) = natives::call(0x26A8372BB81C7A4F /* PLAYER::GET_PLAYER_INDEX */, &[])
                && let Some(heading) = natives::call(0x91D0AAF83DCF226A /* ENTITY::GET_ENTITY_HEADING */, &[Arg::H(me)])
            {
                natives::call(
                    0xBDD3BCAA05F3F9C3, /* PLAYER::SIMULATE_PLAYER_INPUT_GAIT */
                    &[
                        Arg::I(index[0] as i32 as i64),
                        Arg::F(1.0),
                        Arg::I(1000),
                        Arg::F(natives::ret_f32(heading)),
                        Arg::B(false),
                        Arg::B(false),
                    ],
                );
            }
        }
        3 => {
            if let Some((_, me)) = player(base, rvas) {
                natives::call(0xE2B62149851047A3 /* PED::SET_PED_ACCURACY */, &[Arg::H(me), Arg::I(100)]);
            }
        }
        4 => {
            if let Some(veh) = vehicle(base, rvas) {
                for side in [false, true] {
                    natives::call(
                        0x1561A233A564614A, /* VEHICLE::SET_VEHICLE_INDICATOR_LIGHTS */
                        &[Arg::H(veh), Arg::B(side), Arg::B(on)],
                    );
                }
            }
        }
        5 => {
            if let Some(veh) = vehicle(base, rvas) {
                natives::call(0x3B1668EF6E41AE51 /* VEHICLE::SET_VEHICLE_HANDBRAKE */, &[Arg::H(veh), Arg::B(on)]);
            }
        }
        6 | 7 => {
            if let Some(veh) = vehicle(base, rvas) {
                for tyre in 0..8 {
                    if id == 6 {
                        natives::call(
                            0x7EBEF0D1E7E88C8D, /* VEHICLE::SET_VEHICLE_TYRE_BURST */
                            &[Arg::H(veh), Arg::I(tyre), Arg::B(true), Arg::F(1000.0)],
                        );
                    } else {
                        natives::call(0xE96DF8FD94B93678 /* VEHICLE::SET_VEHICLE_TYRE_FIXED */, &[Arg::H(veh), Arg::I(tyre)]);
                    }
                }
            }
        }
        8 => {
            if let Some(veh) = vehicle(base, rvas) {
                natives::call(
                    0x12C6863A44A5C057, /* VEHICLE::SET_VEHICLE_HAS_BEEN_OWNED_BY_PLAYER */
                    &[Arg::H(veh), Arg::B(true)],
                );
            }
        }
        9 => {
            if on && let Some((_, me)) = player(base, rvas) {
                natives::call(0xD0E214F52A3E6759 /* PLAYER::SET_ALL_RANDOM_PEDS_FLEE_THIS_FRAME */, &[Arg::H(me)]);
            }
        }
        10 => {
            for ped in nearby(base, rvas, rvas.ped_pool) {
                natives::call(
                    0x742054EA53D89812, /* ENTITY::SET_ENTITY_HEALTH */
                    &[Arg::H(ped), Arg::I(0), Arg::H(NONE), Arg::B(false), Arg::B(false)],
                );
            }
        }
        11 => {
            for veh in nearby(base, rvas, rvas.vehicle_pool) {
                natives::call(0x562E51A9867EED7D /* VEHICLE::SET_VEHICLE_FIXED */, &[Arg::H(veh)]);
            }
        }
        12 => {
            natives::call(0x817D5675EEA93911 /* VEHICLE::SET_RANDOM_TRAINS */, &[Arg::B(!on)]);
        }
        13 => {
            natives::call(0xB1C924780BB2BB92 /* VEHICLE::SET_RANDOM_BOATS */, &[Arg::B(!on)]);
        }
        14 => {
            natives::call(0xFDB2AC92EFD1974D /* PED::SET_CREATE_RANDOM_COPS */, &[Arg::B(!on)]);
        }
        15 => {
            natives::call(
                0x3B5BB7C7A8F1CA0A, /* CAM::SET_GAMEPLAY_CAM_SHAKE_AMPLITUDE */
                &[Arg::F(if on { 1.0 } else { 0.0 })],
            );
        }
        16 => {
            natives::call(0xB39B02DE99A9F5F2 /* GRAPHICS::ANIMPOSTFX_STOP_ALL */, &[]);
            natives::call(0x29CB6E04F1C0B50D /* GRAPHICS::CLEAR_TIMECYCLE_MODIFIER */, &[]);
        }
        17 => {
            natives::call(0x71D163DA92244226 /* AUDIO::SKIP_RADIO_FORWARD */, &[]);
        }
        18..=23 => {
            let (Some(ped), Some(me)) = (nearest_ped(base, rvas), read_local_ped(base, rvas)) else { return };
            match id {
                18 => {
                    issue_task_hands_up(base, rvas, ped, me, 15_000);
                }
                19 => {
                    issue_task_combat_ped(base, rvas, ped, me);
                }
                20 | 21 => {
                    if let Some(h) = get_entity_script_handle(base, rvas, ped) {
                        natives::call(
                            0x294E68AB82610485, /* ENTITY::FREEZE_ENTITY_POSITION */
                            &[Arg::H(h.0), Arg::B(id == 20)],
                        );
                    }
                }
                22 => {
                    if let Some(h) = get_entity_script_handle(base, rvas, ped) {
                        natives::call(
                            0x742054EA53D89812, /* ENTITY::SET_ENTITY_HEALTH */
                            &[Arg::H(h.0), Arg::I(0), Arg::H(NONE), Arg::B(false), Arg::B(false)],
                        );
                    }
                }
                _ => {
                    delete_entity_native(base, rvas, 0x42E65B68B32C7387 /* ENTITY::DELETE_ENTITY */, ped, 1);
                }
            }
        }
        24 => sync_blips(base, rvas, on),
        27 => {
            if let Some(index) = natives::call(0x26A8372BB81C7A4F /* PLAYER::GET_PLAYER_INDEX */, &[]) {
                natives::call(
                    0x14308F2177663DBB, /* PLAYER::SET_PLAYER_HEALTH_RECHARGE_MULTIPLIER */
                    &[Arg::I(index[0] as i32 as i64), Arg::F(if on { 5.0 } else { 1.0 })],
                );
            }
        }
        28 => {
            if let Some((_, me)) = player(base, rvas) {
                natives::call(0xA69C82E0D84FBFA0 /* PED::SET_PED_SWEAT */, &[Arg::H(me), Arg::F(if on { 100.0 } else { 0.0 })]);
            }
        }
        25 | 26 => {
            // The other lead exists as a ped in free roam (ScriptHook VI, TRAINER.md).
            let Some(other) = natives::call(0xDA47D31E9BE29968 /* PLAYER::VI_GET_SECONDARY_PLAYER_PED */, &[])
                .map(natives::ret_handle)
                .filter(|h| *h != NONE)
            else {
                return;
            };
            if id == 25 {
                if let Some(at) = natives::call(0x6C660BB25792A0F9 /* ENTITY::GET_ENTITY_COORDS */, &[Arg::H(other), Arg::B(true)])
                    .map(natives::ret_v3)
                    .filter(|p| p.iter().any(|v| *v != 0.0))
                {
                    apply_teleport_safe(base, rvas, [at[0] + 1.0, at[1], at[2]]);
                }
            } else if let Some(me) = read_local_ped(base, rvas)
                && let Some((_, fwd, _, pos)) = trainer::read_entity_basis_and_pos(me, rvas)
            {
                // One call, keeping the ped's tasks (first flag): repeated calls with it false fault.
                natives::call(
                    0xF9F5FD94F97BC258, /* ENTITY::SET_ENTITY_COORDS */
                    &[
                        Arg::H(other),
                        Arg::V([pos[0] + fwd[0] * 3.0, pos[1] + fwd[1] * 3.0, pos[2]]),
                        Arg::B(true),
                        Arg::B(false),
                        Arg::B(false),
                        Arg::B(false),
                        Arg::F(-1.0),
                    ],
                );
            }
        }
        29 => {
            // Dormant unless x3viceStuff/natives.txt routes this key; it ships without it.
            if natives::prefer("feat_script_spawn_ped", 0).is_some() {
                script_spawn::start(base, rvas);
            } else {
                script_spawn::log("Spawn Ped (Script Route) is switched off: no feat_script_spawn_ped route in natives.txt");
            }
        }
        30..=32 => {
            // Dormant like 29: each has its own key, which natives.txt ships without.
            let (key, start): (_, fn(u64, &RvaTable)) = match id {
                30 => ("feat_script_switch_character", script_calls::switch_character),
                31 => ("feat_script_give_weapon", script_calls::give_weapon),
                _ => ("feat_script_spawn_vehicle", script_calls::spawn_vehicle),
            };
            if natives::prefer(key, 0).is_some() {
                start(base, rvas);
            } else {
                script_spawn::log(&format!("{} is switched off: no {key} route in natives.txt", EXTRAS[id as usize].label));
            }
        }
        _ => {}
    }
}
