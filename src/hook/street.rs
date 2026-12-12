//! Street events: flashmobs, things falling from the sky, a street party, trash talk, the
//! Florida Man cast and body presets.
//!
//! Which models, speech lines, counts, heights, spacing and body values make up each row follow
//! m0's menu (GPL-3.0, read for facts only); the code is ours. The dances are scenarios from the
//! catalogue in `config/names.json` (Kerosene's list, MIT), started as the Animation Player
//! starts one, because single clips do not play.

use super::extras::{self, Extra, Kind};
use super::*;

pub(super) const FIRST: u16 = 130;

const DANCE_NAMES: &[&str] = &[
    "Hip-Hop",
    "Techno",
    "Hands In The Air",
    "Rock",
    "Latin",
    "Twerk",
    "Awkward",
    "Drunk",
    "Yoga",
    "Sit-Ups",
    "Sleep Face Down",
    "Cheer",
];
/// The scenario of each dance, for women and for men: some exist for one of them only, and the
/// other then gets the nearest one that fits.
const DANCES: &[(u32, u32)] = &[
    (0xA922_7024, 0xA922_7024),
    (0xFC24_3571, 0xFC24_3571),
    (0x4567_35B1, 0x4567_35B1),
    (0x2FA1_F412, 0x2FA1_F412),
    (0x562C_B17D, 0x562C_B17D),
    (0xF953_2E23, 0x07A0_3705),
    (0x431C_74E2, 0x554C_8154),
    (0x49BE_C0A6, 0x3F43_F172),
    (0xEF7C_9ECA, 0xEF7C_9ECA),
    (0x30CF_8238, 0x30CF_8238),
    (0xCCB8_0502, 0xCCB8_0502),
    (0x739E_C644, 0x739E_C644),
];
const TWERK: usize = 5;
const _: () = assert!(DANCE_NAMES.len() == DANCES.len());

const CAST_NAMES: &[&str] = &[
    "Naked John",
    "Two-Headed Alligator",
    "Mutated Crocodile",
    "Mermaid",
    "Swamp Cultist",
    "Club Dancer",
    "Jimmy De Santa",
    "Chimpanzee",
];
#[derive(Clone, Copy, PartialEq)]
enum Body {
    Human,
    Animal,
    /// An animal that dies on dry land unless it cannot be hurt.
    Aquatic,
}
const CAST: &[(u64, Body)] = &[
    (0x2A48_446C_69F9_D5FA, Body::Human),
    (GATOR, Body::Animal),
    (CROC, Body::Animal),
    (0xE525_FB69_0D0F_7922, Body::Aquatic),
    (0x542F_D00A_22F3_D6C9, Body::Human),
    (DANCER, Body::Human),
    (0x3C88_73A0_ACCD_AB46, Body::Human),
    (0x8134_9666_9306_689D, Body::Animal),
];
const _: () = assert!(CAST_NAMES.len() == CAST.len());

const WHALE: u64 = 0xEDAC_520B_2013_A1B1;
const GATOR: u64 = 0x16CE_7804_4EED_2B21;
const CROC: u64 = 0x261B_04D6_FAF1_2141;
const DANCER: u64 = 0x2205_1163_7CE6_AB91;
const WHEELCHAIR: u64 = 0x7F65_8022_2551_992E;

const BUILD_NAMES: &[&str] = &["Normal", "Muscular", "Round", "Tall & Thin", "Tiny", "Giant", "Curvy"];
/// A build: body size, height in cm (0 leaves it), and for each part of a body morph's name the
/// value of every morph it matches.
const BUILDS: &[(f32, u32, &[(&str, f32)])] = &[
    (1.0, 180, &[]),
    (
        1.12,
        0,
        &[
            ("shoulders", 1.5),
            ("chest", 1.5),
            ("biceps", 1.5),
            ("forearms muscle", 1.5),
            ("neck", 1.35),
            ("lats", 1.5),
            ("abs", 1.5),
            ("waist", -0.9),
            ("belly", -0.8),
        ],
    ),
    (
        1.08,
        0,
        &[
            ("belly", 1.5),
            ("waist", 1.5),
            ("hips width", 1.5),
            ("buttocks size", 1.5),
            ("buttocks weight", 1.5),
            ("thighs weight", 1.5),
            ("upper arms weight", 1.5),
            ("chest weight", 1.5),
        ],
    ),
    (
        1.38,
        220,
        &[
            ("belly", -1.0),
            ("waist", -1.0),
            ("hips width", -1.0),
            ("thighs weight", -1.0),
            ("upper arms weight", -1.0),
            ("shoulders width", -0.8),
        ],
    ),
    (0.5, 140, &[]),
    (2.25, 225, &[("shoulders", 1.2), ("chest", 1.2)]),
    (
        1.0,
        0,
        &[
            ("buttocks size", 1.5),
            ("buttocks weight", 1.5),
            ("buttocks muscle", 1.5),
            ("hips width", 1.5),
            ("breasts", 1.5),
            ("cleavage", 1.5),
            ("waist", -0.95),
        ],
    ),
];
const _: () = assert!(BUILD_NAMES.len() == BUILDS.len());

pub(super) const ROWS: &[Extra] = &[
    /* 0 */ Extra { label: "Flashmob", desc: "You and up to 28 people nearby all start the chosen dance or pose.", kind: Kind::Pick(DANCE_NAMES) },
    /* 1 */ Extra { label: "Stop Flashmob", desc: "You and everyone the flashmob started go back to what they were doing.", kind: Kind::Action },
    /* 2 */ Extra { label: "Whale Drop", desc: "Two humpback whales fall from the sky onto the road ahead.", kind: Kind::Action },
    /* 3 */ Extra { label: "Wheelchair Drop", desc: "Three wheelchairs fall from the sky onto the road ahead.", kind: Kind::Action },
    /* 4 */ Extra { label: "Gator Invasion", desc: "Three two-headed alligators and two mutated crocodiles land ahead of you.", kind: Kind::Action },
    /* 5 */ Extra { label: "Street Party", desc: "Four club dancers appear ahead, fireworks go up and everyone nearby dances.", kind: Kind::Action },
    /* 6 */ Extra { label: "Street Trash Talk", desc: "People near you keep taunting, cursing and insulting out loud.", kind: Kind::Hold(60) },
    /* 7 */ Extra { label: "Florida Man: Spawn", desc: "Puts the chosen character in front of you.", kind: Kind::Pick(CAST_NAMES) },
    /* 8 */ Extra { label: "Florida Man: Play As", desc: "Turns you into the chosen character.", kind: Kind::Pick(CAST_NAMES) },
    /* 9 */ Extra { label: "Body Preset", desc: "Reshapes your body to the chosen build. Normal puts it back.", kind: Kind::Pick(BUILD_NAMES) },
];

/// Work spread over game ticks, done in order.
enum Job {
    /// A ped of this model at this offset from the player.
    Ped(u64, [f32; 3]),
    /// A vehicle of this model, then lifted this far ahead, right and up. `wait` is the vehicle
    /// there was before the spawn began and the ticks left for the new one to appear.
    Veh { model: u64, at: [f32; 3], wait: Option<(u64, u32)> },
    /// Nothing for this many ticks.
    Pause(u32),
    /// Start a flashmob of this dance.
    Mob(usize),
    /// This ped starts this dance.
    Dance(u64, usize),
}

struct Street {
    jobs: VecDeque<Job>,
    /// Peds a flashmob started, the player excluded.
    dancers: Vec<u64>,
    /// Counts trash talk rounds, so the lines rotate.
    round: usize,
}
static STREET: Mutex<Street> = Mutex::new(Street { jobs: VecDeque::new(), dancers: Vec::new(), round: 0 });
/// Whether `STREET.jobs` holds anything: the tick returns at once without it.
static BUSY: AtomicBool = AtomicBool::new(false);

fn queue(jobs: impl IntoIterator<Item = Job>) {
    if let Ok(mut s) = STREET.try_lock() {
        s.jobs.extend(jobs);
        BUSY.store(!s.jobs.is_empty(), Ordering::Release);
    }
}

/// The player, where they stand, and the level directions the camera looks along and to its right.
fn ahead(base: u64, rvas: &RvaTable) -> Option<(u64, [f32; 3], [f32; 2], [f32; 2])> {
    let me = read_local_ped(base, rvas)?;
    let (right, fwd, _, pos) = trainer::read_entity_basis_and_pos(me, rvas)?;
    let (right, fwd) = trainer::read_camera_mat34(base, rvas)
        .filter(|(_, f, _, _)| f[0].hypot(f[1]) > 0.05)
        .map_or((right, fwd), |(r, f, _, _)| (r, f));
    let level = |v: [f32; 3]| {
        let len = v[0].hypot(v[1]).max(0.001);
        [v[0] / len, v[1] / len]
    };
    Some((me, pos, level(fwd), level(right)))
}

/// How high above the player a drop can start: `want`, less under a roof, and next to the ground
/// when the roof is lower than 6 m.
fn drop_height(base: u64, rvas: &RvaTable, me: u64, pos: [f32; 3], want: f32) -> f32 {
    match worldprobe_raycast_camera(base, rvas, me, [pos[0], pos[1], pos[2] + 1.2], [0.0, 0.0, 1.0], want + 2.5) {
        Some((hit, _)) if hit[2] - pos[2] < 6.0 => 0.35,
        Some((hit, _)) => (hit[2] - pos[2] - 2.5).clamp(2.0, want),
        None => want,
    }
}

/// `count` peds of `model` in a row across the road ahead, from `height` up, each higher than
/// the last.
fn ped_drop(base: u64, rvas: &RvaTable, model: u64, count: u8, height: f32) -> Vec<Job> {
    let Some((me, pos, f, r)) = ahead(base, rvas) else { return Vec::new() };
    let h = drop_height(base, rvas, me, pos, height);
    (0..count)
        .map(|i| {
            let side = (f32::from(i) - (f32::from(count) - 1.0) * 0.5) * 3.4;
            let dist = 10.5 + f32::from(i % 2) * 3.0;
            let up = if h <= 1.0 { 0.35 } else { h + f32::from(i) * 2.2 };
            Job::Ped(model, [f[0] * dist + r[0] * side, f[1] * dist + r[1] * side, up])
        })
        .collect()
}

/// The same for vehicles, which are made one at a time and lifted once they exist.
fn vehicle_drop(base: u64, rvas: &RvaTable, model: u64, count: u8, height: f32) -> Vec<Job> {
    let Some((me, pos, _, _)) = ahead(base, rvas) else { return Vec::new() };
    let h = drop_height(base, rvas, me, pos, height);
    (0..count)
        .map(|i| {
            let side = (f32::from(i) - (f32::from(count) - 1.0) * 0.5) * 4.2;
            Job::Veh { model, at: [11.5 + f32::from(i) * 2.5, side, h + f32::from(i) * 2.5], wait: None }
        })
        .collect()
}

/// The player (on foot) and up to 28 people within 45 m who are alive and on foot start `dance`.
fn flashmob(base: u64, rvas: &RvaTable, s: &mut Street, dance: usize) {
    let Some(me) = read_local_ped(base, rvas) else { return };
    let Some((_, _, _, pos)) = trainer::read_entity_basis_and_pos(me, rvas) else { return };
    if read_current_vehicle(base, rvas).is_none() {
        start_dance(base, rvas, me, dance);
    }
    s.dancers.retain(|&ped| trainer::is_entity_live_in_pool(base, rvas, rvas.ped_pool, ped));
    for (_, ped) in trainer::find_nearby_entities_in_pool(base, rvas, rvas.ped_pool, pos, 45.0, &[me], 28) {
        if is_safe_human_npc(base, rvas, ped, me) {
            s.jobs.push_back(Job::Dance(ped, dance));
        }
    }
}

fn start_dance(base: u64, rvas: &RvaTable, ped: u64, dance: usize) -> bool {
    let (Some(h), Some(&(women, men))) = (get_entity_script_handle(base, rvas, ped), DANCES.get(dance)) else {
        return false;
    };
    let h = h.0;
    if natives::call(0xE2DA35F466854298 /* PED::IS_PED_IN_ANY_VEHICLE */, &[Arg::H(h), Arg::B(false), Arg::B(false), Arg::B(false)])
        .is_some_and(natives::ret_bool)
    {
        return false;
    }
    let scenario = if extras::is(0x8B7745B99260A055 /* PED::IS_PED_MALE */, h) { men } else { women };
    natives::call(0xE9500D321E10C3ED /* TASK::CLEAR_PED_TASKS */, &[Arg::H(h), Arg::B(true), Arg::B(false)]);
    natives::call(
        0xEDD6EAB0ADB4ABC9, /* TASK::TASK_START_SCENARIO_IN_PLACE_HASH */
        &[
            Arg::H(h),
            Arg::I(i64::from(scenario)),
            Arg::I(-1), // no time limit
            Arg::B(true), // play the intro
            Arg::I(0),
            Arg::F(-1.0),
            Arg::B(false),
        ],
    );
    true
}

/// Sets the player's build: size first, then the morphs from a clean body, then the height.
fn set_build(base: u64, rvas: &RvaTable, build: usize) {
    let Some(&(scale, height, parts)) = BUILDS.get(build) else { return };
    BODY_SCALE_BITS.store(scale.to_bits(), Ordering::Relaxed);
    apply_player_scale(base, rvas, scale);
    reset_body_morphs(base, rvas);
    if !parts.is_empty() {
        for m in crate::names::body_morphs() {
            let name = m.name.to_ascii_lowercase();
            // A later part wins, as when each is applied in turn.
            if m.expr_hash != 0
                && let Some((_, v)) = parts.iter().rev().find(|(part, _)| name.contains(part))
            {
                apply_granular_body_morph(base, rvas, m.expr_hash, *v, false);
            }
        }
    }
    if height != 0 {
        apply_ped_height_cm(base, rvas, height);
    }
}

pub(super) fn apply(base: u64, rvas: &RvaTable, row: u16, on: bool) {
    if read_local_ped(base, rvas).is_none() {
        return;
    }
    let pick = extras::picked(FIRST + row).map_or(0, |p| p.0);
    match row {
        0 => queue([Job::Mob(pick)]),
        1 => {
            let Ok(mut s) = STREET.try_lock() else { return };
            s.jobs.retain(|j| !matches!(j, Job::Mob(_) | Job::Dance(..)));
            BUSY.store(!s.jobs.is_empty(), Ordering::Release);
            for ped in std::mem::take(&mut s.dancers) {
                if trainer::is_entity_live_in_pool(base, rvas, rvas.ped_pool, ped) && !clear_ped_tasks_both_native(base, rvas, ped) {
                    clear_ped_tasks_any(base, rvas, ped);
                }
            }
            apply_stop_scripted_anim(base, rvas, false, true);
        }
        2 => queue(ped_drop(base, rvas, WHALE, 2, 18.0)),
        3 => queue(vehicle_drop(base, rvas, WHEELCHAIR, 3, 14.0)),
        4 => {
            let mut jobs = ped_drop(base, rvas, GATOR, 3, 12.0);
            jobs.extend(ped_drop(base, rvas, CROC, 2, 10.0));
            queue(jobs);
        }
        5 => {
            apply_launch_firework_show(base, rvas);
            let mut jobs = ped_drop(base, rvas, DANCER, 4, 2.5);
            // Long enough for the dancers to exist, so they join in.
            jobs.extend([Job::Pause(120), Job::Mob(TWERK)]);
            queue(jobs);
        }
        6 => {
            if !on {
                return;
            }
            let Some((me, pos, _, _)) = ahead(base, rvas) else { return };
            let lines = [rvas.speech_hash_taunt, rvas.speech_hash_curse, rvas.speech_hash_insult, rvas.speech_hash_shocked];
            let round = STREET.try_lock().map_or(0, |mut s| {
                s.round = s.round.wrapping_add(1);
                s.round
            });
            let near = trainer::find_nearby_entities_in_pool(base, rvas, rvas.ped_pool, pos, 32.0, &[me], 6);
            for (i, (_, ped)) in near.into_iter().enumerate() {
                let line = lines[(round + i) % lines.len()];
                // Animals have no lines: they make their own noise.
                if line != 0 && !play_ped_ambient_speech_real(base, rvas, ped, line) {
                    play_animal_vocalization_real(base, rvas, ped, (round + i) % 6);
                }
            }
        }
        7 | 8 => {
            let Some(&(hash64, body)) = CAST.get(pick) else { return };
            if row == 7 {
                enqueue(MainThreadCmd::SpawnPed { hash64, bodyguard: false, add_to_spooner: false });
            } else if body == Body::Human {
                enqueue(MainThreadCmd::SetPlayerSkinHash64(hash64));
            } else {
                enqueue(MainThreadCmd::BecomeAnimalSkin { hash64, aquatic: body == Body::Aquatic });
            }
        }
        9 => set_build(base, rvas, pick),
        _ => {}
    }
}

pub(super) fn tick(base: u64, rvas: &RvaTable, _tick: u64) {
    if !BUSY.load(Ordering::Acquire) {
        return;
    }
    let Ok(mut s) = STREET.try_lock() else { return };
    // Up to four dances a tick; anything else one at a time.
    for _ in 0..4 {
        let Some(job) = s.jobs.pop_front() else { break };
        match job {
            Job::Dance(ped, dance) => {
                if trainer::is_entity_live_in_pool(base, rvas, rvas.ped_pool, ped)
                    && start_dance(base, rvas, ped, dance)
                    && !s.dancers.contains(&ped)
                {
                    s.dancers.push(ped);
                }
                continue;
            }
            Job::Ped(model, at) => {
                // One model at a time: a new request drops the one still loading.
                if HAS_PENDING_PED.load(Ordering::Relaxed) {
                    s.jobs.push_front(Job::Ped(model, at));
                } else {
                    start_ped_spawn_ex(base, rvas, model, 0, 0, false, false, Some(at));
                }
            }
            Job::Veh { model, at, wait: None } => {
                if HAS_PENDING_SPAWN.load(Ordering::Relaxed) || HAS_PENDING_VEH_DROP.load(Ordering::Relaxed) {
                    s.jobs.push_front(Job::Veh { model, at, wait: None });
                } else {
                    let before = DIAG_LAST_SPAWNED_VEH.load(Ordering::Relaxed);
                    start_vehicle_spawn(base, rvas, model, true, false);
                    s.jobs.push_front(Job::Veh { model, at, wait: Some((before, 600)) });
                }
            }
            Job::Veh { model, at, wait: Some((before, left)) } => {
                let veh = DIAG_LAST_SPAWNED_VEH.load(Ordering::Relaxed);
                if veh > 0x10000 && veh != before && trainer::is_entity_live_in_pool(base, rvas, rvas.vehicle_pool, veh) {
                    if let Some((_, pos, f, r)) = ahead(base, rvas) {
                        let to = [pos[0] + f[0] * at[0] + r[0] * at[1], pos[1] + f[1] * at[0] + r[1] * at[1], pos[2] + at[2]];
                        teleport_entity_native(base, rvas, veh, to, None, false);
                        set_entity_velocity_native(base, rvas, veh, [0.0, 0.0, -3.5]);
                    }
                } else if left > 1 {
                    s.jobs.push_front(Job::Veh { model, at, wait: Some((before, left - 1)) });
                }
            }
            Job::Pause(left) => {
                if left > 1 {
                    s.jobs.push_front(Job::Pause(left - 1));
                }
            }
            Job::Mob(dance) => flashmob(base, rvas, &mut s, dance),
        }
        break;
    }
    BUSY.store(!s.jobs.is_empty(), Ordering::Release);
}
