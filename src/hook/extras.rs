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

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    /// Runs once when chosen.
    Action,
    /// On / off, applied when it changes.
    Toggle,
    /// On / off, applied again every this many game ticks while on (the game forgets it).
    Hold(u64),
    /// A value stepped left and right. At `min` it is off; above it, applied every game tick.
    Slide { min: f32, max: f32, step: f32 },
    /// One of a list of names, changed left and right; choosing the row runs it with that one
    /// (`picked`).
    Pick(&'static [&'static str]),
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
    /* 29 */ Extra { label: "Copy Nearest Ped", desc: "Makes a copy of the nearest ped, in front of you.", kind: Kind::Action },
    /* 30 */ Extra { label: "Switch Character", desc: "Switches between Jason and Lucia.", kind: Kind::Action },
    /* 31 */ Extra { label: "Give Vom Feuer VF5", desc: "Gives you a Vom Feuer VF5.", kind: Kind::Action },
    /* 32 */ Extra { label: "Copy Vehicle", desc: "Copies your vehicle, or the nearest one, 5 m ahead of you.", kind: Kind::Action },
    /* 33 */ Extra { label: "Run Speed", desc: "How fast you walk, run and sprint on foot, up to 5x. Left and right change it.", kind: Kind::Slide { min: 1.0, max: 5.0, step: 0.25 } },
    /* 34 */ Extra { label: "Next Character Look", desc: "Dresses you in the next of your model's own whole outfits, when it has more than one.", kind: Kind::Action },
    /* 35 */ Extra { label: "Next Look For Nearest Ped", desc: "Dresses the nearest ped within 25 m in the next of its model's own outfits.", kind: Kind::Action },
    /* 36 */ Extra { label: "Undress Nearest Ped", desc: "Takes the clothes and accessories off the nearest person within 25 m. Hair stays.", kind: Kind::Action },
    /* 37 */ Extra { label: "Dress Nearest Ped Like Me", desc: "Puts your clothes on the nearest person within 25 m, where they fit that body.", kind: Kind::Action },
    /* 38 */ Extra { label: "Dress Me Like Nearest Ped", desc: "Puts the clothes of the nearest person within 25 m on you.", kind: Kind::Action },
    /* 39 */ Extra { label: "Animal Controls", desc: "As an animal: R or B bites, Space or A jumps, E or X calls. Birds take off with Space.", kind: Kind::Hold(1) },
    /* 40 */ Extra { label: "Heal & Repair", desc: "Full health for you, and the vehicle you are in mended and washed.", kind: Kind::Action },
    /* 41 */ Extra { label: "Wanted Lock (5 Stars)", desc: "Holds your wanted level at five stars until you turn it off.", kind: Kind::Hold(60) },
    /* 42 */ Extra { label: "Time Moves When You Move", desc: "The world slows to a crawl while you stand still and speeds up as you move.", kind: Kind::Hold(1) },
    /* 43 */ Extra { label: "Silence Alarm", desc: "Stops the alarm of the vehicle you are in.", kind: Kind::Action },
];

/// The game's blips made by Minimap Blips: entity pointer and blip id.
static BLIPS: Mutex<Vec<(u64, i32)>> = Mutex::new(Vec::new());

/// A feature group in a file of its own: its first id, its rows, what a row does (by its index
/// in the rows) and its own work on every game tick. Ids below 100 are `EXTRAS`.
struct Group {
    first: u16,
    rows: &'static [Extra],
    apply: fn(u64, &RvaTable, u16, bool),
    tick: fn(u64, &RvaTable, u64),
}
const GROUPS: &[Group] = &[
    Group { first: trips::FIRST, rows: trips::ROWS, apply: trips::apply, tick: trips::tick },
    Group { first: street::FIRST, rows: street::ROWS, apply: street::apply, tick: street::tick },
    Group { first: rides::FIRST, rows: rides::ROWS, apply: rides::apply, tick: rides::tick },
    Group { first: cast::FIRST, rows: cast::ROWS, apply: cast::apply, tick: cast::tick },
    Group { first: groom::FIRST, rows: groom::ROWS, apply: groom::apply, tick: groom::tick },
    Group { first: roulette::FIRST, rows: roulette::ROWS, apply: roulette::apply, tick: roulette::tick },
];

/// One past the highest id there can be.
const IDS: usize = 320;

/// The row with this id, in `EXTRAS` or in a group.
pub fn get(id: u16) -> Option<&'static Extra> {
    EXTRAS.get(id as usize).or_else(|| GROUPS.iter().find_map(|g| g.rows.get(id.checked_sub(g.first)? as usize)))
}

/// Which toggles are on, one bit per id.
static ON: [AtomicU64; IDS / 64] = [const { AtomicU64::new(0) }; IDS / 64];

fn bit(id: u16) -> (&'static AtomicU64, u64) {
    (&ON[id as usize / 64 % ON.len()], 1 << (id % 64))
}

pub fn is_on(id: u16) -> bool {
    let (word, mask) = bit(id);
    word.load(Ordering::Relaxed) & mask != 0
}

/// Sets a toggle's state without running it; the state before.
pub(super) fn set_on(id: u16, on: bool) -> bool {
    let (word, mask) = bit(id);
    (if on { word.fetch_or(mask, Ordering::Relaxed) } else { word.fetch_and(!mask, Ordering::Relaxed) }) & mask != 0
}

/// The menu chose row `id`: flips a toggle (returning its new state) and queues the work.
pub fn choose(id: u16) -> Option<bool> {
    let on = match get(id)?.kind {
        Kind::Action | Kind::Pick(_) => true,
        _ => !set_on(id, !is_on(id)),
    };
    enqueue(MainThreadCmd::Extra { id, on }).then_some(on)
}

/// How many steps above its minimum each `Slide` row stands, by id (`ON` has its bit while not
/// 0), and which name a `Pick` row stands on.
static STEPS: [AtomicU32; IDS] = [const { AtomicU32::new(0) }; IDS];

/// The value of a `Slide` row.
pub fn value(id: u16) -> Option<f32> {
    match get(id)?.kind {
        Kind::Slide { min, step, .. } => Some(min + STEPS[id as usize].load(Ordering::Relaxed) as f32 * step),
        _ => None,
    }
}

/// Which name a `Pick` row stands on: its index and the name.
pub fn picked(id: u16) -> Option<(usize, &'static str)> {
    let Kind::Pick(names) = get(id)?.kind else { return None };
    let n = STEPS[id as usize].load(Ordering::Relaxed) as usize % names.len().max(1);
    Some((n, names.get(n)?))
}

/// The menu stepped `Slide` or `Pick` row `id` left (-1) or right (1): a `Slide`'s new value.
pub fn slide(id: u16, dir: i32) -> Option<f32> {
    let (min, max, step) = match get(id)?.kind {
        Kind::Slide { min, max, step } => (min, max, step),
        Kind::Pick(names) => {
            // Round and round the list; nothing runs until the row is chosen.
            let len = names.len().max(1) as i64;
            let n = (i64::from(STEPS[id as usize].load(Ordering::Relaxed)) + i64::from(dir)).rem_euclid(len);
            STEPS[id as usize].store(n as u32, Ordering::Relaxed);
            return None;
        }
        _ => return None,
    };
    let top = ((max - min) / step).round() as i64;
    let n = (i64::from(STEPS[id as usize].load(Ordering::Relaxed)) + i64::from(dir)).clamp(0, top) as u32;
    STEPS[id as usize].store(n, Ordering::Relaxed);
    if n == 0 {
        // Back at the minimum: the tick stops applying it, so undo it once.
        if set_on(id, false) {
            enqueue(MainThreadCmd::Extra { id, on: false });
        }
    } else {
        set_on(id, true);
    }
    value(id)
}

/// Everything off again (Reset All).
pub(super) fn reset(base: u64, rvas: &RvaTable) {
    for id in 0..IDS as u16 {
        STEPS[id as usize].store(0, Ordering::Relaxed);
        if set_on(id, false) {
            apply(base, rvas, id, false);
        }
    }
}

/// Re-applies the held toggles and runs each group's own work. Called every game tick.
pub(super) fn tick(tick: u64) {
    let Some((base, rvas)) = HOOK_STATE.try_lock().ok().and_then(|g| g.as_ref().map(|h| (h.base, Arc::clone(&h.rvas))))
    else {
        return;
    };
    for g in GROUPS {
        (g.tick)(base, &rvas, tick);
    }
    for (w, word) in ON.iter().enumerate() {
        let mut on = word.load(Ordering::Relaxed);
        while on != 0 {
            let id = (w * 64 + on.trailing_zeros() as usize) as u16;
            on &= on - 1;
            let every = match get(id).map(|e| e.kind) {
                Some(Kind::Hold(every)) => every.max(1),
                Some(Kind::Slide { .. }) => 1,
                _ => continue,
            };
            if tick % every == 0 {
                apply(base, &rvas, id, true);
            }
        }
    }
}

/// A native that takes one ped or entity and answers yes or no (two argument cells, all of them).
pub(super) fn is(hash: u64, h: [u64; 2]) -> bool {
    natives::call(hash, &[Arg::H(h)]).is_some_and(natives::ret_bool)
}

/// Seconds since the previous call with this clock, at most 0.1.
pub(super) fn lap(last: &mut Option<Instant>) -> f32 {
    let now = Instant::now();
    let dt = last.map_or(0.0, |t| now.duration_since(t).as_secs_f32());
    *last = Some(now);
    dt.min(0.1)
}

#[derive(Default)]
struct Boost {
    ped: u64,
    integ: f32,
    ramp: f32,
    /// The speed to keep in a jump: the last speed on the ground, never above the target.
    ground_speed: f32,
    since_push: f32,
    last: Option<Instant>,
}
static BOOST: Mutex<Boost> = Mutex::new(Boost { ped: 0, integ: 0.0, ramp: 0.0, ground_speed: 0.0, since_push: 99.0, last: None });

/// Run Speed. A ped on foot is moved by its animation, so its speed cannot be set: the move
/// rate is dropped above 1.15 and a set velocity is overwritten the next frame. What works is a
/// relative force of type 1 every tick, about 0.8 m/s per unit; a controller finds the force that
/// holds `mult` times the normal speed. Never in the air, where the push would add up: there,
/// for 0.6 s after the last push, any speed above the one held on the ground is taken off.
/// The method and its constants are Kerosene's (ACDevkit/Kerosene, MIT, `src/player.cpp` at
/// ceb9154), measured in the game there.
fn run_boost(ped: u64, me: [u64; 2], mult: f32) {
    const PER_UNIT: f32 = 0.8;
    const MAX_FORCE: f32 = 70.0;
    let Ok(mut b) = BOOST.try_lock() else { return };
    if b.ped != ped {
        *b = Boost { ped, since_push: 99.0, ..Boost::default() };
    }
    let dt = lap(&mut b.last);
    b.since_push += dt;
    natives::call(0x5AF5C62EF7A407F0 /* PED::SET_PED_MOVE_RATE_OVERRIDE */, &[Arg::H(me), Arg::F(mult.min(1.15))]);
    let Some(v) = natives::call(0x95BE623A0D24F67E /* ENTITY::GET_ENTITY_SPEED_VECTOR */, &[Arg::H(me), Arg::B(false)])
        .map(natives::ret_v3)
    else {
        return;
    };
    let hs = v[0].hypot(v[1]);
    let air = is(0xB68DFF497791C813 /* ENTITY::IS_ENTITY_IN_AIR */, me)
        || is(0x0E3B205C046D5EFD /* PED::IS_PED_FALLING */, me)
        || is(0xFF5F4068312543A6 /* PED::IS_PED_JUMPING */, me);
    if air
        || !is(0x4C80A64DFE011982 /* PED::IS_PED_ON_FOOT */, me)
        || is(0xA7E3A4AAB81B1688 /* PED::IS_PED_RAGDOLL */, me)
        || is(0xED6A4B3D621CD89C /* PED::IS_PED_SWIMMING */, me)
        || is(0xB74019DCAC1734B0 /* PED::IS_PED_CLIMBING */, me)
        || is(0x0A8CF4A1EE838F2E /* PED::IS_PED_VAULTING */, me)
        || is(0x0D0FF113D58B1E2A /* TASK::IS_PED_GETTING_UP */, me)
    {
        (b.integ, b.ramp) = (0.0, 0.0);
        if air && b.since_push < 0.6 && hs > b.ground_speed + 0.5 && hs > 0.1 {
            let k = b.ground_speed / hs;
            natives::call(0x91692E90E3664484 /* ENTITY::SET_ENTITY_VELOCITY */, &[Arg::H(me), Arg::V([v[0] * k, v[1] * k, v[2]])]);
        }
        return;
    }
    b.ground_speed = hs;
    let base = if is(0xD3F03E97A81BA832 /* TASK::IS_PED_SPRINTING */, me) {
        7.0
    } else if is(0xE890D75D3AD79003 /* TASK::IS_PED_RUNNING */, me) {
        4.5
    } else if is(0xD464F8E521B3E7B4 /* TASK::IS_PED_WALKING */, me) {
        1.6
    } else {
        0.0
    };
    // Standing, stopping, or blocked by a wall or a car: no push, so nothing is squeezed through.
    if mult <= 1.001 || base <= 0.0 || hs < 0.5 * base {
        (b.integ, b.ramp) = (0.0, 0.0);
        return;
    }
    let target = base * mult;
    b.ground_speed = hs.min(target);
    let ff = (target - base) / PER_UNIT;
    b.integ = (b.integ + 2.5 * (target - hs) * dt / PER_UNIT).clamp(-ff, MAX_FORCE);
    b.ramp = (b.ramp + dt / 0.3).min(1.0);
    let force = ((ff + b.integ) * b.ramp).clamp(0.0, MAX_FORCE);
    let Some(fw) = natives::call(0xA44F6468DBED263F /* ENTITY::GET_ENTITY_FORWARD_VECTOR */, &[Arg::H(me)]).map(natives::ret_v3)
    else {
        return;
    };
    if force <= 0.0 {
        return;
    }
    // The way the ped is moving, in its own frame (x right, y forward): the force is relative.
    let (lx, ly) = ((v[0] * fw[1] - v[1] * fw[0]) / hs, (v[0] * fw[0] + v[1] * fw[1]) / hs);
    natives::call(
        0xCCC0F63B0EA170A2, /* ENTITY::APPLY_FORCE_TO_ENTITY */
        &[
            Arg::H(me),
            Arg::I(1),
            Arg::V([lx * force, ly * force, 0.0]),
            Arg::V([0.0; 3]),
            Arg::I(0),
            Arg::B(true),
            Arg::B(true),
            Arg::B(true),
            Arg::B(false),
            Arg::B(true),
        ],
    );
    b.since_push = 0.0;
}

#[derive(Default)]
struct Fall {
    ped: u64,
    peak_z: f32,
    anchor_z: f32,
    prev_z: f32,
    last_z: Option<f32>,
    in_air: bool,
    landed: Option<Instant>,
    stuck: Option<Instant>,
    quiet_until: Option<Instant>,
}
static FALL: Mutex<Fall> =
    Mutex::new(Fall { ped: 0, peak_z: 0.0, anchor_z: 0.0, prev_z: 0.0, last_z: None, in_air: false, landed: None, stuck: None, quiet_until: None });

/// Every cause the ragdoll blocking flags name, but the one that lets dead peds fall.
const RAGDOLL_BLOCK: i64 = 0x3FFFF & !(1 << 12);

/// No Ragdoll beyond the one switch: `SET_PED_CAN_RAGDOLL` alone does not hold against
/// explosions, so the player's bumps and every blocking flag are held with it, every tick. With
/// falling blocked the game's high-fall task never ends (it ends in a ragdoll) and the ped stays
/// flailing on the ground, so a landing from 3.5 m or more, or a stop in mid-air on a ledge,
/// stands it up. A move of more than 15 m in a tick is a teleport, not a fall.
/// The method is Kerosene's (ACDevkit/Kerosene, MIT, `src/player.cpp` at ceb9154; by lemonteaau).
pub(super) fn no_ragdoll(rvas: &RvaTable, ped: u64, me: [u64; 2], on: bool) {
    natives::call(0x16F545DA2066C11A /* PED::SET_PED_CAN_RAGDOLL_FROM_PLAYER_IMPACT */, &[Arg::H(me), Arg::B(!on)]);
    let Ok(mut f) = FALL.try_lock() else { return };
    if !on {
        natives::call(0x302FF5B42792EFE0 /* PED::CLEAR_RAGDOLL_BLOCKING_FLAGS */, &[Arg::H(me), Arg::I(RAGDOLL_BLOCK)]);
        *f = Fall::default();
        return;
    }
    natives::call(0x988D727BD996A138 /* PED::SET_RAGDOLL_BLOCKING_FLAGS */, &[Arg::H(me), Arg::I(RAGDOLL_BLOCK)]);
    let Some((_, _, _, pos)) = trainer::read_entity_basis_and_pos(ped, rvas) else { return };
    let z = pos[2];
    let now = Instant::now();
    let quiet = f.quiet_until.is_some_and(|t| now < t);
    if f.ped != ped
        || f.last_z.is_some_and(|l| (z - l).abs() > 15.0)
        || !is(0x4C80A64DFE011982 /* PED::IS_PED_ON_FOOT */, me)
        || is(0x18AFB44582A4E077 /* ENTITY::IS_ENTITY_DEAD */, me)
        || is(0x53BB98DC221A3EDA /* ENTITY::IS_ENTITY_IN_WATER */, me)
        || is(0xB74019DCAC1734B0 /* PED::IS_PED_CLIMBING */, me)
        || is(0x0A8CF4A1EE838F2E /* PED::IS_PED_VAULTING */, me)
        || is(0xF0E3EDFF82317425 /* PED::IS_PED_IN_PARACHUTE_FREE_FALL */, me)
    {
        *f = Fall { ped, last_z: Some(z), quiet_until: f.quiet_until, ..Fall::default() };
        return;
    }
    f.last_z = Some(z);
    let mut recover = false;
    if is(0xB68DFF497791C813 /* ENTITY::IS_ENTITY_IN_AIR */, me) {
        if !f.in_air {
            // A short bounce right after a high landing keeps the earlier peak.
            if f.landed.is_none() || z > f.peak_z {
                f.peak_z = z;
            }
            (f.in_air, f.landed, f.stuck, f.prev_z, f.anchor_z) = (true, None, None, z, z);
        } else {
            f.peak_z = f.peak_z.max(z);
            let step = (z - f.prev_z).abs();
            f.prev_z = z;
            if f.peak_z - z >= 3.5 {
                match f.stuck {
                    None if step < 0.03 => (f.stuck, f.anchor_z) = (Some(now), z),
                    None => {}
                    Some(_) if (z - f.anchor_z).abs() > 0.25 => f.stuck = None,
                    Some(since) => recover = !quiet && now.duration_since(since).as_secs_f32() >= 0.25,
                }
            }
        }
    } else if f.in_air {
        (f.in_air, f.stuck) = (false, None);
        if f.peak_z - z >= 3.5 {
            f.landed = Some(now);
        }
    }
    if !f.in_air && !quiet && f.landed.is_some_and(|t| now.duration_since(t).as_secs_f32() >= 0.10) {
        recover = true;
    }
    if recover {
        natives::call(0x834CDF67555CB075 /* TASK::CLEAR_PED_TASKS_IMMEDIATELY */, &[Arg::H(me), Arg::B(false), Arg::B(false)]);
        natives::call(0x91692E90E3664484 /* ENTITY::SET_ENTITY_VELOCITY */, &[Arg::H(me), Arg::V([0.0; 3])]);
        *f = Fall { ped, last_z: Some(z), quiet_until: Some(now + Duration::from_millis(350)), ..Fall::default() };
    }
}

pub(super) fn player(base: u64, rvas: &RvaTable) -> Option<(u64, [u64; 2])> {
    let ped = read_local_ped(base, rvas)?;
    Some((ped, get_entity_script_handle(base, rvas, ped)?.0))
}

pub(super) fn vehicle(base: u64, rvas: &RvaTable) -> Option<[u64; 2]> {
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
pub(super) fn nearby(base: u64, rvas: &RvaTable, pool: u64) -> Vec<[u64; 2]> {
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
        33 => {
            if let Some((ped, me)) = player(base, rvas) {
                if on {
                    run_boost(ped, me, value(33).unwrap_or(1.0));
                } else {
                    natives::call(0x5AF5C62EF7A407F0 /* PED::SET_PED_MOVE_RATE_OVERRIDE */, &[Arg::H(me), Arg::F(1.0)]);
                }
            }
        }
        40 => {
            if let Some((_, me)) = player(base, rvas)
                && let Some(max) = natives::call(0x92E8F3C3EA28A89F /* ENTITY::GET_ENTITY_MAX_HEALTH */, &[Arg::H(me), Arg::B(false)])
                && max[0] as i32 > 0
            {
                natives::call(
                    0x742054EA53D89812, /* ENTITY::SET_ENTITY_HEALTH */
                    &[Arg::H(me), Arg::I(i64::from(max[0] as i32)), Arg::H(NONE), Arg::B(false), Arg::B(false)],
                );
            }
            if let Some(veh) = vehicle(base, rvas) {
                natives::call(0x562E51A9867EED7D /* VEHICLE::SET_VEHICLE_FIXED */, &[Arg::H(veh)]);
                natives::call(0x116EA2F58A73CB9F /* VEHICLE::SET_VEHICLE_DIRT_LEVEL */, &[Arg::H(veh), Arg::F(0.0)]);
            }
        }
        41 => {
            // The menu's own wanted-level setter, again and again: the game has no lock of its own.
            if on {
                apply_set_wanted_level_6star(base, rvas, 5);
            }
        }
        42 => {
            // 0.1x standing still, full speed from 6 m/s (a run) up.
            let scale = if on
                && let Some((_, me)) = player(base, rvas)
                && let Some(v) = natives::call(0x95BE623A0D24F67E /* ENTITY::GET_ENTITY_SPEED_VECTOR */, &[Arg::H(me), Arg::B(false)])
                    .map(natives::ret_v3)
            {
                ((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() / 6.0).clamp(0.1, 1.0)
            } else {
                1.0
            };
            natives::call(0xAF7AB7A9697D509F /* MISC::SET_TIME_SCALE */, &[Arg::F(scale)]);
        }
        43 => {
            if let Some(veh) = vehicle(base, rvas) {
                natives::call(0xAF1B44ADE11A2AB3 /* VEHICLE::SET_VEHICLE_ALARM */, &[Arg::H(veh), Arg::B(false)]);
            }
        }
        34 | 35 => looks::start(base, rvas, id == 35),
        36 => wear::undress_nearest(base, rvas),
        39 => animal::tick(base, rvas, on),
        37 => wear::dress_nearest_like_me(base, rvas),
        38 => apply_take_nearest_npc_outfit(base, rvas, true),
        29 => script_spawn::start(base, rvas),
        30 => script_calls::switch_character(base, rvas),
        31 => script_calls::give_weapon(base, rvas),
        32 => script_calls::spawn_vehicle(base, rvas),
        _ => {
            if let Some(g) = GROUPS.iter().find(|g| id >= g.first && usize::from(id - g.first) < g.rows.len()) {
                (g.apply)(base, rvas, id - g.first, on);
            }
        }
    }
}
