//! Vehicle rows: one-click cursed rides, stance and grip toggles, novelty plates, a full upgrade
//! and alarm disarming.
//!
//! A cursed ride is a spawn plus a follow-up: the vehicle is asked for through the menu's own
//! spawn command, found once the player sits in it, and fitted 60 ticks later, when the game has
//! finished building it. Its powers run from [`tick`] while the player drives that vehicle, so
//! the menu's own switches for the same powers stay as the user left them.

use super::extras::{self, Extra, Kind};
use super::*;
use std::sync::atomic::AtomicBool;

pub(super) const FIRST: u16 = 160;

const RIDE: u16 = 0;
const END_RIDE: u16 = 1;
const ICE: u16 = 2;
const SLAM: u16 = 3;
const STICKY: u16 = 4;
const PLATE: u16 = 5;
const UPGRADE: u16 = 6;
const DISARM: u16 = 7;
const NO_ALARMS: u16 = 8;

struct Build {
    name: &'static str,
    model: u64,
    plate: &'static str,
    /// Engine power, as the Engine Power row counts it.
    power: f32,
    paint: bool,
    neon: bool,
    horn: bool,
    jump: bool,
    plow: bool,
    water: bool,
    ice: bool,
}

const fn build(name: &'static str, model: u64, plate: &'static str, power: f32) -> Build {
    Build { name, model, plate, power, paint: false, neon: true, horn: true, jump: false, plow: false, water: false, ice: false }
}

/// Models are `config/names.json`'s, for build 1.0.2.1.
const BUILDS: [Build; 7] = [
    Build { paint: true, jump: true, ..build("Rocket Wheelchair", 0x7F65_8022_2551_992E, "ROLLIN", 6.0) },
    Build { plow: true, ..build("Plow Taco Van", 0x17CB_D268_6317_A450, "TACOS", 4.0) },
    Build { jump: true, water: true, ..build("Swamp Airboat", 0x1088_0FEC_5B24_5C35, "SWAMP", 5.0) },
    Build { paint: true, jump: true, water: true, ..build("Tow Ring", 0xB65A_13C5_89DA_A389, "FLOAT", 6.0) },
    Build { jump: true, ice: true, ..build("Turbo Golf Cart", 0x7859_CDC2_6928_CE2D, "FORE", 8.0) },
    Build { neon: false, plow: true, ..build("Bulldozer", 0xDB43_99E4_3A1C_19DE, "DOZER", 5.0) },
    Build { paint: true, jump: true, ..build("Airport Tug", 0xF5CC_DB99_2CA0_BFD0, "TUG", 8.0) },
];
const BUILD_NAMES: &[&str] =
    &[BUILDS[0].name, BUILDS[1].name, BUILDS[2].name, BUILDS[3].name, BUILDS[4].name, BUILDS[5].name, BUILDS[6].name];

const PLATES: &[&str] = &["X3VICE", "LEONIDA", "NO KEYS", "NOT COP", "GATOR", "2 FAST", "L8R", "BRB", "TAXI", "SLOW"];

pub(super) const ROWS: &[Extra] = &[
    /* 0 */ Extra { label: "Cursed Ride", desc: "Spawns an odd vehicle with power, jumps and lights built in. Left and right pick it.", kind: Kind::Pick(BUILD_NAMES) },
    /* 1 */ Extra { label: "End Cursed Ride", desc: "Takes the built-in powers off the cursed ride. The vehicle stays.", kind: Kind::Action },
    /* 2 */ Extra { label: "Ice Drift", desc: "Almost no grip: the vehicle you are in slides as if on ice.", kind: Kind::Toggle },
    /* 3 */ Extra { label: "Slammed Stance", desc: "Presses the vehicle you are in down onto its suspension.", kind: Kind::Hold(10) },
    /* 4 */ Extra { label: "Sticky Tyres", desc: "Holds the vehicle to the road while you accelerate.", kind: Kind::Hold(1) },
    /* 5 */ Extra { label: "Novelty Plate", desc: "Puts the chosen text on your plate. Left and right pick it.", kind: Kind::Pick(PLATES) },
    /* 6 */ Extra { label: "Max Performance Upgrade", desc: "Repairs your vehicle and fits the best of every part it can take.", kind: Kind::Action },
    /* 7 */ Extra { label: "Disarm Alarm, Immobiliser & Tracker", desc: "Makes your vehicle, or the nearest one, silent, startable and untracked.", kind: Kind::Action },
    /* 8 */ Extra { label: "No Alarms", desc: "Disarms every vehicle you spawn or get into.", kind: Kind::Toggle },
];

/// The game's own gravity on a vehicle, m/s2.
const GRAVITY: f32 = 9.8;
/// What the Ride Height row applies at its lowest.
const SLAM_GRAVITY: f32 = 23.5;

#[derive(Default)]
struct State {
    /// A cursed ride asked for: which, the vehicle the player sat in and the last one spawned
    /// when it was, and the ticks waited.
    asked: Option<(usize, u64, u64, u32)>,
    /// The new vehicle, its build, and the ticks left before it is fitted.
    fresh: Option<(u64, usize, u32)>,
    /// The cursed ride whose powers are running.
    ride: Option<(u64, usize)>,
    hue: f32,
    /// Vehicles to disarm again while the game finishes building them: vehicle, ticks left.
    disarming: Vec<(u64, u32)>,
    /// What No Alarms last saw: the vehicle the player was in, the last one spawned.
    seen: (u64, u64),
}

static STATE: Mutex<State> =
    Mutex::new(State { asked: None, fresh: None, ride: None, hue: 0.0, disarming: Vec::new(), seen: (0, 0) });
/// False while there is nothing for [`tick`] to do.
static BUSY: AtomicBool = AtomicBool::new(false);

fn live(base: u64, rvas: &RvaTable, veh: u64) -> bool {
    trainer::is_entity_live_in_pool(base, rvas, rvas.vehicle_pool, veh)
}

/// Takes off the factory alarm, immobiliser and security parts, stops the alarm, kills the
/// tracker and clears the door and ignition locks. The parts and the order are the ones m0's
/// disarm uses (trainer-engine/src/hook.rs, facts only).
fn disarm(base: u64, rvas: &RvaTable, veh: u64) {
    let Some(h) = get_entity_script_handle(base, rvas, veh) else { return };
    if rvas.fn_get_veh_mod_by_cat != 0
        && let Some(ent_id) = trainer::safe_read::<u32>((veh + rvas.ped_entity_id) as usize)
        && ent_id != 0
    {
        // SAFETY: the game's part-by-category lookup, called as `query_vehicle_tracker_mod_hash` does.
        let fitted: extern "system" fn(*mut u32, u32, u32) -> *mut u32 =
            unsafe { std::mem::transmute((base + rvas.fn_get_veh_mod_by_cat) as usize) };
        for (label, known) in [("Alarm", 0x02C7_19ADu32), ("Immobilizer", 0x6FBC_4A1B), ("Security Level", 0xB8ED_7590)] {
            let cat = match rvas.veh_mod_category_hash(label) {
                0 => known,
                found => found,
            };
            let mut part = 0u32;
            fitted(&mut part, ent_id, cat);
            if part == 0 {
                continue;
            }
            if let Some(native) = natives::prefer("veh_remove_mod_item_native", rvas.fn_veh_remove_mod_item_native) {
                natives::call(native, &[Arg::H(h.0), Arg::I(i64::from(part))]);
            } else if rvas.fn_veh_remove_mod_item_native != 0 {
                // SAFETY: the same two-argument call `disable_vehicle_tracker_on` makes.
                let remove: extern "system" fn(*const trainer::ScriptHandle, u32) =
                    unsafe { std::mem::transmute((base + rvas.fn_veh_remove_mod_item_native) as usize) };
                remove(&h, part);
            }
        }
    }
    disable_vehicle_tracker_on(base, rvas, veh, false);
    natives::call(0xAF1B44ADE11A2AB3 /* VEHICLE::SET_VEHICLE_ALARM */, &[Arg::H(h.0), Arg::B(false)]);
    bypass_vehicle_immobilizer(base, rvas, veh, false);
}

/// Disarms now and again every 20 ticks for 80: a new vehicle gets its parts a little late.
fn disarm_for_a_while(base: u64, rvas: &RvaTable, s: &mut State, veh: u64) {
    disarm(base, rvas, veh);
    s.disarming.retain(|(v, _)| *v != veh);
    if s.disarming.len() >= 8 {
        s.disarming.remove(0);
    }
    s.disarming.push((veh, 80));
    BUSY.store(true, Ordering::Relaxed);
}

fn ice(base: u64, rvas: &RvaTable, on: bool) {
    apply_vehicle_drift_mode(base, rvas, on);
    apply_vehicle_grip_mult(base, rvas, if on { 0.25 } else { 1.0 });
}

/// A cursed ride's ice grip ends. The menu keeps a set grip on whatever the player drives next,
/// so it is cleared even when the ride itself is gone; the Ice Drift row's own stays.
fn thaw(base: u64, rvas: &RvaTable, b: &Build) {
    if b.ice && !extras::is_on(FIRST + ICE) {
        ice(base, rvas, false);
        VEH_GRIP_MULT_OVERRIDE_BITS.store(0, Ordering::Relaxed);
    }
}

pub(super) fn apply(base: u64, rvas: &RvaTable, row: u16, on: bool) {
    match row {
        RIDE => {
            let Some((n, _)) = extras::picked(FIRST + RIDE) else { return };
            let Ok(mut s) = STATE.try_lock() else { return };
            let model = BUILDS[n].model;
            if !enqueue(MainThreadCmd::SpawnVehicleHash64 { hash64: model, keep_prev: false, warp_inside: true }) {
                return;
            }
            s.asked = Some((n, read_current_vehicle(base, rvas).unwrap_or(0), DIAG_LAST_SPAWNED_VEH.load(Ordering::Relaxed), 0));
            BUSY.store(true, Ordering::Relaxed);
        }
        END_RIDE => {
            let Ok(mut s) = STATE.try_lock() else { return };
            s.asked = None;
            s.fresh = None;
            if let Some((_, n)) = s.ride.take() {
                thaw(base, rvas, &BUILDS[n]);
            }
        }
        ICE => ice(base, rvas, on),
        SLAM => {
            // The Ride Height row holds its own gravity while it is off zero: leave that alone.
            if LOOP_MASK_EX.load(Ordering::Relaxed) & LOOP_EX_VEH_SLAM_STANCE == 0 {
                apply_vehicle_gravity_float(base, rvas, if on { SLAM_GRAVITY } else { GRAVITY });
            }
        }
        STICKY => {
            if on && !BRIDGE.menu_open.load(Ordering::Relaxed) && LOOP_MASK.load(Ordering::Relaxed) & LOOP_VEH_STICKY_TIRES == 0 {
                step_veh_sticky_tires(base, rvas);
            }
        }
        PLATE => {
            if let Some((_, text)) = extras::picked(FIRST + PLATE)
                && let Some(veh) = active_or_last_vehicle(base, rvas)
            {
                apply_vehicle_plate_text_on(base, rvas, veh, text);
            }
        }
        UPGRADE => {
            if active_or_last_vehicle(base, rvas).is_some() {
                apply_max_upgrade_vehicle(base, rvas);
                max_out_vehicle_lsc_mods(base, rvas);
            }
        }
        DISARM => {
            if let Some(veh) = resolve_target_vehicle_for_tracker(base, rvas)
                && let Ok(mut s) = STATE.try_lock()
            {
                disarm_for_a_while(base, rvas, &mut s, veh);
            }
        }
        NO_ALARMS => {
            if on {
                // Forget what was seen, so the vehicle the player is in now is disarmed too.
                if let Ok(mut s) = STATE.try_lock() {
                    s.seen = (0, 0);
                }
                BUSY.store(true, Ordering::Relaxed);
            }
        }
        _ => {}
    }
}

/// Fits a cursed ride once: plate, neon tubes and, for the golf cart, the ice grip.
fn fit(base: u64, rvas: &RvaTable, veh: u64, b: &Build) {
    apply_vehicle_plate_text_on(base, rvas, veh, b.plate);
    if b.neon {
        apply_vehicle_neon_enabled(base, rvas, true);
        apply_vehicle_neon_channels(base, rvas, [true; 4]);
    }
    if b.ice {
        ice(base, rvas, true);
    }
}

/// A cursed ride's powers for this tick. Each is the menu's own, skipped while the menu runs it.
fn drive(base: u64, rvas: &RvaTable, veh: u64, b: &Build, hue: &mut f32, tick: u64) {
    let menu = LOOP_MASK.load(Ordering::Relaxed);
    let mine = |bit: u64| menu & bit == 0;
    if !BRIDGE.menu_open.load(Ordering::Relaxed) {
        if b.horn && mine(LOOP_VEH_HORN_BOOST) {
            step_veh_horn_boost(base, rvas);
        }
        if b.jump && mine(LOOP_VEH_CAR_JUMP) {
            step_veh_car_jump(base, rvas);
        }
        // Engine Power's push, with this build's own figure in place of the menu's.
        if mine(LOOP_VEH_POWER)
            && input_accel_held()
            && let Some((_, fwd, _, _)) = trainer::read_entity_basis_and_pos(veh, rvas)
        {
            let len = fwd[0].hypot(fwd[1]);
            if len > 0.1 {
                let speed = 18.0 + (b.power - 1.0) * 14.0;
                set_vehicle_velocity(base, rvas, veh, [fwd[0] / len * speed, fwd[1] / len * speed, 0.0]);
            }
        }
    }
    if b.water && mine(LOOP_VEH_DRIVE_ON_WATER) {
        step_veh_drive_on_water(base, rvas);
    }
    if b.plow && mine(LOOP_VEH_RAMP_PLOW) && tick % 3 == 0 {
        step_veh_ramp_plow(base, rvas);
    }
    if tick % 6 == 0 && (b.paint || b.neon) {
        *hue = (*hue + 10.0) % 360.0;
        let rgb = trainer::hsv_to_rgb_f32(*hue, 1.0, 1.0);
        if b.neon && mine(LOOP_VEH_RAINBOW_NEON) {
            apply_vehicle_neon_rgb(base, rvas, rgb);
        }
        if b.paint && mine(LOOP_VEH_RAINBOW) && tick % 12 == 0 {
            apply_vehicle_rgb_f32(base, rvas, rgb);
        }
    }
}

pub(super) fn tick(base: u64, rvas: &RvaTable, tick: u64) {
    if !BUSY.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mut guard) = STATE.try_lock() else { return };
    let s = &mut *guard;
    let cur = read_current_vehicle(base, rvas).unwrap_or(0);
    let last = DIAG_LAST_SPAWNED_VEH.load(Ordering::Relaxed);

    if let Some((n, was_in, was_last, waited)) = s.asked {
        // The spawn seats the player in the new vehicle; the internal spawn also records it.
        let made = [cur, last].into_iter().zip([was_in, was_last]).find(|(v, was)| v != was && live(base, rvas, *v));
        s.asked = match made {
            Some((veh, _)) => {
                s.fresh = Some((veh, n, 60));
                None
            }
            None if waited >= 900 => None,
            None => Some((n, was_in, was_last, waited + 1)),
        };
    }
    if let Some((veh, n, left)) = s.fresh {
        s.fresh = if !live(base, rvas, veh) {
            None
        } else if left > 0 || cur != veh {
            // Not fitted from outside it: the fitting calls act on the vehicle the player is in.
            Some((veh, n, left.saturating_sub(1)))
        } else {
            if let Some((_, old)) = s.ride.replace((veh, n)) {
                thaw(base, rvas, &BUILDS[old]);
            }
            fit(base, rvas, veh, &BUILDS[n]);
            None
        };
    }
    if let Some((veh, n)) = s.ride {
        if !live(base, rvas, veh) {
            s.ride = None;
            thaw(base, rvas, &BUILDS[n]);
        } else if cur == veh {
            drive(base, rvas, veh, &BUILDS[n], &mut s.hue, tick);
        }
    }

    let no_alarms = extras::is_on(FIRST + NO_ALARMS);
    if no_alarms && (cur, last) != s.seen {
        let (was_in, was_last) = std::mem::replace(&mut s.seen, (cur, last));
        for (veh, was) in [(cur, was_in), (last, was_last)] {
            if veh != was && live(base, rvas, veh) {
                disarm_for_a_while(base, rvas, s, veh);
            }
        }
    }
    s.disarming.retain_mut(|(veh, left)| {
        *left -= 1;
        let there = live(base, rvas, *veh);
        if there && *left % 20 == 0 {
            disarm(base, rvas, *veh);
        }
        there && *left > 0
    });

    let idle = s.asked.is_none() && s.fresh.is_none() && s.ride.is_none() && s.disarming.is_empty() && !no_alarms;
    if idle {
        BUSY.store(false, Ordering::Relaxed);
    }
}
