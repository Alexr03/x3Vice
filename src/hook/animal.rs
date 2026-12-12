//! Animal Controls: when the player is an animal, an attack, a jump, a call, and flight for birds.
//!
//! The game gives a player animal its movement and nothing else. Here a key or button bites the
//! ped in front (a pounce first when it is a few metres off), jumps, or calls; a bird takes off
//! and flies where the camera looks; and the animal's own reactions are blocked, so nothing moves
//! it but the player. Script natives only.
//!
//! Which native does what, the distances, damage and timings are Kerosene's (ACDevkit/Kerosene,
//! MIT, `src/animals.cpp` at ceb9154); the code is ours. Headings are radians in this game.

use super::extras::{is, lap};
use super::*;

#[derive(Clone, Copy)]
enum Act {
    Idle,
    Bite { target: u64, t: f32, at: [f32; 3] },
    Pounce { target: u64, t: f32, frames: u8, speed: f32 },
    /// Asked the game to jump; a hop follows if it does not.
    Jump { t: f32 },
    Hop { left: u8 },
    Call { t: f32, end: f32, at: [f32; 3] },
    Fly { t: f32, next: f32, landing: bool },
}

struct State {
    ped: u64,
    animal: bool,
    bird: bool,
    water: bool,
    dog: bool,
    /// 0 small, 1 medium, 2 large.
    size: u8,
    weapon: u32,
    prev: u8,
    last: Option<Instant>,
    block: f32,
    idle: f32,
    cleared: bool,
    act: Act,
}

const NEW: State = State {
    ped: 0,
    animal: false,
    bird: false,
    water: false,
    dog: false,
    size: 1,
    weapon: 0,
    prev: 0,
    last: None,
    block: 9.0,
    idle: 0.0,
    cleared: false,
    act: Act::Idle,
};
static STATE: Mutex<State> = Mutex::new(NEW);

fn classify(s: &mut State, name: &str) {
    let any = |words: &[&str]| words.iter().any(|w| name.contains(w));
    s.bird = (name.starts_with("crb_") || any(&["parrot", "goose", "_bat_", "fly_blow"]))
        && !any(&["chicken", "dodo", "peafowl", "turkey"]);
    s.water = name.starts_with("crf_") || any(&["whale", "dolphin", "manatee"]);
    s.dog = name.contains("_dog_");
    s.size = if any(&[
        "bear", "panther", "tiger", "alligator", "crocodile", "caiman", "shark", "boar", "cattle", "horse", "whale",
        "manatee", "dolphin", "bobcat",
    ]) {
        2
    } else if any(&[
        "rat", "mouse", "squirrel", "frog", "toad", "crab", "crawfish", "lobster", "fly_", "tarantula", "chihuahua",
        "maltese", "yorkshire", "rabbit", "finch", "sparrow", "chickadee", "robin",
    ]) {
        0
    } else {
        1
    };
    s.weapon = trainer::joaat32_lower(if any(&["alligator", "crocodile", "caiman"]) {
        "weapon_alligator"
    } else if name.contains("bear") {
        "weapon_bear"
    } else if any(&["panther", "bobcat", "tiger"]) {
        "weapon_cougar"
    } else if name.contains("horse") {
        "weapon_horse"
    } else if name.contains("shark") {
        "weapon_shark"
    } else if name.contains("snake") {
        "weapon_snake"
    } else {
        "weapon_animal"
    });
}

fn handle(base: u64, rvas: &RvaTable, ped: u64) -> Option<[u64; 2]> {
    get_entity_script_handle(base, rvas, ped).map(|h| h.0)
}

fn pos_of(rvas: &RvaTable, ped: u64) -> Option<[f32; 3]> {
    trainer::read_entity_basis_and_pos(ped, rvas).map(|(_, _, _, p)| p)
}

fn flat(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn clear_tasks(me: [u64; 2]) {
    natives::call(0xE9500D321E10C3ED /* TASK::CLEAR_PED_TASKS */, &[Arg::H(me), Arg::B(false), Arg::B(false)]);
}

fn speed(me: [u64; 2]) -> [f32; 3] {
    natives::call(0x95BE623A0D24F67E /* ENTITY::GET_ENTITY_SPEED_VECTOR */, &[Arg::H(me), Arg::B(false)])
        .map_or([0.0; 3], natives::ret_v3)
}

/// The bite: face the ped, play the game's own charge for a moment, and land the hit.
fn bite(base: u64, rvas: &RvaTable, s: &State, me: [u64; 2], at: [f32; 3], target: u64, reach: f32) -> Act {
    let (Some(th), Some(to)) = (handle(base, rvas, target), pos_of(rvas, target)) else { return Act::Idle };
    natives::call(0xBA3B9AE430D463F9 /* ENTITY::SET_ENTITY_HEADING */, &[Arg::H(me), Arg::F((-(to[0] - at[0])).atan2(to[1] - at[1]))]);
    natives::call(
        0x30660C9711C55BEB, /* TASK::TASK_COMBAT_ANIMAL_CHARGE_PED */
        &[Arg::H(me), Arg::H(th), Arg::I(0), Arg::B(true)],
    );
    let d = flat(at, to);
    if d <= reach {
        let (damage, push) = [(10, 4.0), (45, 18.0), (90, 40.0)][s.size as usize];
        natives::call(
            0x29C0E72B968EA831, /* PED::APPLY_DAMAGE_TO_PED */
            &[Arg::H(th), Arg::I(damage), Arg::I(0), Arg::H(me), Arg::B(false), Arg::I(i64::from(s.weapon))],
        );
        let dir = [(to[0] - at[0]) / d.max(0.01), (to[1] - at[1]) / d.max(0.01)];
        natives::call(
            0xCCC0F63B0EA170A2, /* ENTITY::APPLY_FORCE_TO_ENTITY */
            &[
                Arg::H(th),
                Arg::I(1),
                Arg::V([dir[0] * push, dir[1] * push, push * 0.25]),
                Arg::V([0.0; 3]),
                Arg::I(0),
                Arg::B(false),
                Arg::B(true),
                Arg::B(true),
                Arg::B(false),
                Arg::B(true),
            ],
        );
    }
    Act::Bite { target, t: 0.0, at }
}

/// The ped to attack: alive, within `range`, in front or very close; the nearest, one off to the
/// side counting as twice as far.
fn pick(base: u64, rvas: &RvaTable, ped: u64, at: [f32; 3], fwd: [f32; 3], range: f32) -> Option<(u64, f32)> {
    trainer::find_nearby_entities_in_pool(base, rvas, rvas.ped_pool, at, range, &[ped], 32)
        .into_iter()
        .filter_map(|(_, t)| {
            let to = pos_of(rvas, t)?;
            let d = flat(at, to);
            let dot = ((to[0] - at[0]) * fwd[0] + (to[1] - at[1]) * fwd[1]) / d.max(0.01);
            let alive = !natives::call(0x7736AFC7CCE82124 /* PED::IS_PED_DEAD_OR_DYING */, &[Arg::H(handle(base, rvas, t)?), Arg::B(true)])
                .is_some_and(natives::ret_bool);
            (alive && (dot >= 0.2 || d <= range * 0.5)).then_some((t, d, if dot <= 0.5 { d * 2.0 } else { d }))
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(t, d, _)| (t, d))
}

/// One flight order: toward where the camera looks, or down to the ground ahead when landing.
fn fly(base: u64, rvas: &RvaTable, me: [u64; 2], at: [f32; 3], fwd: [f32; 3], landing: bool) -> f32 {
    let cam = trainer::read_camera_mat34(base, rvas).map_or(fwd, |(_, f, _, _)| f);
    let height = natives::call(0x5F709C16F2C4A451 /* ENTITY::GET_ENTITY_HEIGHT_ABOVE_GROUND */, &[Arg::H(me), Arg::B(false)])
        .map_or(0.0, natives::ret_f32);
    let ground = at[2] - height;
    let n = cam[0].hypot(cam[1]).max(0.001);
    let (to, pace) = if landing {
        ([at[0] + cam[0] / n * 4.0, at[1] + cam[1] / n * 4.0, ground], 1.0)
    } else {
        let forward = key_down(0x57) || pad_stick_axes().1 > 0.2;
        let up = f32::from(u8::from(key_down(0x20) || pad_rt())) - f32::from(u8::from(key_down(0x11) || pad_lt()));
        let ahead = if forward { 30.0 } else { 3.0 };
        let z = at[2] + if forward { cam[2] * ahead } else { 0.0 } + up * 10.0;
        ([at[0] + cam[0] * ahead, at[1] + cam[1] * ahead, z.max(ground + 2.0)], if key_down(0x10) || pad_btn(PAD_L3) { 3.0 } else { 2.0 })
    };
    natives::call(
        0x6258DFBD29303D2A, /* TASK::TASK_FLY_TO_COORD */
        &[Arg::H(me), Arg::F(pace), Arg::V(to), Arg::B(landing), Arg::B(false)],
    );
    height
}

/// Called every game tick while Animal Controls is on, and once with `on` false when it goes off.
pub(super) fn tick(base: u64, rvas: &RvaTable, on: bool) {
    const BLOCK: u64 = 0x9268240B607556B2; // PED::SET_BLOCKING_OF_NON_TEMPORARY_EVENTS
    let Ok(mut guard) = STATE.try_lock() else { return };
    let s = &mut *guard;
    let Some(ped) = read_local_ped(base, rvas) else { return };
    let Some(me) = handle(base, rvas, ped) else { return };
    if !on {
        if s.animal && s.ped == ped {
            natives::call(BLOCK, &[Arg::H(me), Arg::B(false)]);
        }
        *s = NEW;
        return;
    }
    let dt = lap(&mut s.last);
    if s.ped != ped {
        let name = read_ped_model_hash64(ped).and_then(crate::names::lookup_ped).map(|e| e.model).unwrap_or_default();
        *s = State { ped, last: s.last, ..NEW };
        s.animal = name.starts_with("cr") || name.starts_with("a_c_") || is(0x0BAB99D665EFF0E3 /* ENTITY::GET_IS_ANIMAL */, me);
        classify(s, &name);
        // Its animal weapon in its paws, when the game has one for it.
        if s.animal
            && !natives::call(0x770BD74372134FD0 /* WEAPON::HAS_PED_GOT_WEAPON */, &[Arg::H(me), Arg::I(i64::from(s.weapon)), Arg::I(0), Arg::B(false)])
                .is_some_and(natives::ret_bool)
        {
            run_cmd_on_main_thread(base, rvas, MainThreadCmd::GiveWeapon { hash32: s.weapon, award_hash32: 0, ammo_award_hash32: 0, equip: true });
        }
    }
    if !s.animal {
        return;
    }
    s.block += dt;
    if s.block >= 1.0 {
        s.block = 0.0;
        natives::call(BLOCK, &[Arg::H(me), Arg::B(true)]);
    }
    // R / B attacks, Space / A jumps, E / X calls; in flight X or B lands.
    let keys = u8::from(key_down(0x52) || pad_btn(PAD_B))
        | u8::from(key_down(0x20) || pad_btn(PAD_A)) << 1
        | u8::from(key_down(0x45) || pad_btn(PAD_X)) << 2
        | u8::from(key_down(0x58) || pad_btn(PAD_B)) << 3;
    let pressed = keys & !s.prev;
    s.prev = keys;
    if BRIDGE.menu_open.load(Ordering::Relaxed) {
        return;
    }
    let Some((_, fwd, _, at)) = trainer::read_entity_basis_and_pos(ped, rvas) else { return };
    let (lx, ly) = pad_stick_axes();
    let moving = [0x57, 0x41, 0x53, 0x44, 0x25, 0x26, 0x27, 0x28].into_iter().any(key_down) || lx.hypot(ly) > 0.25;
    let in_air = is(0xB68DFF497791C813 /* ENTITY::IS_ENTITY_IN_AIR */, me);
    let reach = [1.4, 2.4, 3.2][s.size as usize];
    let live = |t: u64| trainer::is_entity_live_in_pool(base, rvas, rvas.ped_pool, t);

    s.act = match s.act {
        Act::Bite { target, t, at: from } => {
            let t = t + dt;
            if t >= 0.7 || !live(target) || (moving && t > 0.15) || flat(at, from) > 1.2 {
                clear_tasks(me);
                Act::Idle
            } else {
                Act::Bite { target, t, at: from }
            }
        }
        Act::Pounce { target, t, frames, speed: v } => match pos_of(rvas, target).filter(|_| live(target)) {
            None => Act::Idle,
            Some(to) if frames > 0 => {
                // Up 3 m/s and across fast enough to land just short of the ped.
                let h = (-(to[0] - at[0])).atan2(to[1] - at[1]);
                let z = speed(me)[2];
                natives::call(0xBA3B9AE430D463F9 /* ENTITY::SET_ENTITY_HEADING */, &[Arg::H(me), Arg::F(h)]);
                natives::call(
                    0x91692E90E3664484, /* ENTITY::SET_ENTITY_VELOCITY */
                    &[Arg::H(me), Arg::V([-h.sin() * v, h.cos() * v, if frames == 3 || z < 0.5 { 3.0 } else { z }])],
                );
                Act::Pounce { target, t: t + dt, frames: frames - 1, speed: v }
            }
            Some(to) => {
                let d = flat(at, to);
                if d <= reach || (t >= 0.85 && d <= reach + 0.8) {
                    bite(base, rvas, s, me, at, target, reach + 0.8)
                } else if t >= 0.85 {
                    Act::Idle
                } else {
                    Act::Pounce { target, t: t + dt, frames, speed: v }
                }
            }
        },
        Act::Jump { t } if t + dt < 0.2 => Act::Jump { t: t + dt },
        // The game did not jump it: an animal with no jump of its own hops.
        Act::Jump { .. } if !in_air && !is(0xFF5F4068312543A6 /* PED::IS_PED_JUMPING */, me) => Act::Hop { left: 3 },
        Act::Jump { .. } => Act::Idle,
        Act::Hop { left } => {
            let v = speed(me);
            natives::call(
                0x91692E90E3664484, /* ENTITY::SET_ENTITY_VELOCITY */
                &[Arg::H(me), Arg::V([v[0] * 1.1, v[1] * 1.1, [3.5, 5.0, 4.5][s.size as usize]])],
            );
            if left > 1 { Act::Hop { left: left - 1 } } else { Act::Idle }
        }
        Act::Call { t, end, at: from } => {
            if t + dt >= end || moving || flat(at, from) > 0.8 {
                clear_tasks(me);
                Act::Idle
            } else {
                Act::Call { t: t + dt, end, at: from }
            }
        }
        Act::Fly { t, next, landing } => {
            let (mut t, mut next, mut landing) = (t + dt, next - dt, landing);
            let mut over = false;
            if !landing && pressed & 8 != 0 {
                (landing, next, t) = (true, 0.0, 0.0);
            }
            // A bird still on the ground a second after taking off: the game will not fly it.
            if !landing && (1.2..1.6).contains(&t) && !in_air {
                over = true;
            }
            if next <= 0.0 && !over {
                next = 0.3;
                let height = fly(base, rvas, me, at, fwd, landing);
                over = landing && (!in_air || height < 0.8);
            }
            if over || (landing && t >= 8.0) {
                clear_tasks(me);
                Act::Idle
            } else {
                Act::Fly { t, next, landing }
            }
        }
        Act::Idle if pressed & 1 != 0 => match pick(base, rvas, ped, at, fwd, reach + [1.6, 3.5, 4.0][s.size as usize]) {
            None => Act::Idle,
            Some((target, d)) if d <= reach => bite(base, rvas, s, me, at, target, reach),
            Some((target, d)) => Act::Pounce { target, t: 0.0, frames: 3, speed: ((d - reach * 0.6) / 0.6).clamp(3.0, 13.0) },
        },
        Act::Idle if pressed & 2 != 0 && s.bird && !in_air => {
            let n = fwd[0].hypot(fwd[1]).max(0.001);
            natives::call(
                0x6258DFBD29303D2A, /* TASK::TASK_FLY_TO_COORD */
                &[Arg::H(me), Arg::F(2.0), Arg::V([at[0] + fwd[0] / n * 8.0, at[1] + fwd[1] / n * 8.0, at[2] + 12.0]), Arg::B(false), Arg::B(false)],
            );
            Act::Fly { t: 0.0, next: 0.3, landing: false }
        }
        Act::Idle if pressed & 2 != 0 && !in_air && !is(0xED6A4B3D621CD89C /* PED::IS_PED_SWIMMING */, me) => {
            natives::call(0xFB1F984EF51BF79E /* TASK::TASK_JUMP */, &[Arg::H(me), Arg::B(true)]);
            Act::Jump { t: 0.0 }
        }
        Act::Idle if pressed & 4 != 0 => {
            let near = extras::nearest_ped(base, rvas).and_then(|t| handle(base, rvas, t));
            match (s.dog, near) {
                (true, _) => {
                    natives::call(0xC94D0C0D7C403E07 /* TASK::TASK_BARK */, &[Arg::H(me), Arg::H(near.unwrap_or(me)), Arg::B(false)]);
                    Act::Call { t: 0.0, end: 1.2, at }
                }
                (false, Some(th)) => {
                    natives::call(0x8499F169069F0C2A /* TASK::TASK_COMBAT_ANIMAL_WARN */, &[Arg::H(me), Arg::H(th), Arg::I(1500)]);
                    Act::Call { t: 0.0, end: 1.6, at }
                }
                _ => Act::Idle,
            }
        }
        Act::Idle => {
            // Nothing moves the animal but the player: moving on the ground with no key or stick
            // held, its tasks are cleared, and cleared at once if it keeps going.
            let v = speed(me);
            let hs = v[0].hypot(v[1]);
            if moving || hs < 0.6 {
                (s.idle, s.cleared) = (0.0, false);
            } else {
                s.idle += dt;
                if s.idle >= 0.6 && hs > 1.0 && !in_air && !is(0xA7E3A4AAB81B1688 /* PED::IS_PED_RAGDOLL */, me) {
                    if !s.cleared {
                        clear_tasks(me);
                    } else if !(s.water && is(0xED6A4B3D621CD89C /* PED::IS_PED_SWIMMING */, me)) {
                        natives::call(0x834CDF67555CB075 /* TASK::CLEAR_PED_TASKS_IMMEDIATELY */, &[Arg::H(me), Arg::B(false), Arg::B(false)]);
                    }
                    (s.idle, s.cleared) = (0.0, !s.cleared);
                }
            }
            Act::Idle
        }
    };
}
