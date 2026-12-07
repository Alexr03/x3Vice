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
];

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
        _ => {}
    }
}
