//! Trips (acid, lean, bath salts), Sober Up, two item packs and the joke weapons.
//!
//! Each trip is made of the menu's own effects (sky tint, field of view, game speed, gravity,
//! body size and shape, drunk sway, super run and punch). A trip keeps what it found when it
//! was turned on and puts that back when turned off; the sky is shared, so it goes back when
//! the last trip ends. Which effects, values, items and weapons make up each row follow m0's
//! menu (GPL-3.0, read for facts only); the code is ours.

use super::extras::{self, Extra, Kind};
use super::*;

pub(super) const FIRST: u16 = 100;

const ACID: u16 = 0;
const LEAN: u16 = 1;
const SALTS: u16 = 2;

pub(super) const ROWS: &[Extra] = &[
    /* 0 */ Extra { label: "Acid Trip", desc: "The sky cycles through every colour, your view breathes in and out and you sway.", kind: Kind::Toggle },
    /* 1 */ Extra { label: "Lean", desc: "A purple sky, the world at half speed and everything falling slowly.", kind: Kind::Toggle },
    /* 2 */ Extra { label: "Bath Salts", desc: "A red sky and a bigger, bulkier you who runs fast, punches hard and never flinches.", kind: Kind::Toggle },
    /* 3 */ Extra { label: "Sober Up", desc: "Ends every trip and puts the picture, game speed and your walk back to normal.", kind: Kind::Action },
    /* 4 */ Extra { label: "Give Street Stash", desc: "Adds acid, shrooms, molly, purple drank, cocaine, weed, a joint, a vape and anabolics.", kind: Kind::Action },
    /* 5 */ Extra { label: "Give Booze & Munchies", desc: "Adds whiskey, champagne, beer, hot sauce and donuts to your inventory.", kind: Kind::Action },
    /* 6 */ Extra { label: "Give Joke Weapons", desc: "Eleven silly weapons, from a football to a metal detector. Manure spray in hand.", kind: Kind::Action },
    /* 7 */ Extra { label: "Give Manure Spray", desc: "Puts the manure spray in your hands, full.", kind: Kind::Action },
];

const STREET_STASH: [u32; 9] =
    [0x1447_376B, 0x849E_FA14, 0xF7E3_4C21, 0x2344_AD8C, 0xE60D_02F5, 0xBEFB_879F, 0xA1DE_5A95, 0xDBEC_A8C0, 0xB86E_6A13];
const BOOZE_MUNCHIES: [u32; 5] = [0x2A91_A3B2, 0x2F75_7AA2, 0x9A00_4546, 0xA73A_AF14, 0xB839_9391];
/// Manure spray first: it is the one taken in hand.
const JOKE_WEAPONS: [u32; 11] = [
    0x85E4_1350, 0x0555_971D, 0x4828_1305, 0x300A_EA9F, 0x665A_20B5, 0x7B80_6ACE, 0x0208_AC5F, 0xB77A_8708, 0xF591_E1D5,
    0xD17E_2826, 0x027D_F103,
];

const PURPLE: [f32; 3] = [0.62, 0.16, 0.96];
const RED: [f32; 3] = [0.96, 0.12, 0.16];

/// The bath salts body: part of a body morph's name, and the value for every morph it matches.
const BULK: [(&str, f32); 9] = [
    ("shoulders", 1.5),
    ("chest", 1.5),
    ("biceps", 1.5),
    ("forearms muscle", 1.5),
    ("neck", 1.35),
    ("lats", 1.5),
    ("abs", 1.5),
    ("waist", -0.9),
    ("belly", -0.8),
];

/// What the trips found when they were turned on.
struct Before {
    /// `None` while no trip is on; inside, the sky tint there was, if any.
    sky: Option<Option<[f32; 3]>>,
    fov: f32,
    time: f32,
    scale: f32,
    morphs: Vec<(u32, f32)>,
}
static BEFORE: Mutex<Before> = Mutex::new(Before { sky: None, fov: 0.0, time: 1.0, scale: 1.0, morphs: Vec::new() });

fn trip(row: u16) -> bool {
    extras::is_on(FIRST + row)
}

/// The body morphs of the bath salts body, each within its own range.
fn bulk() -> Vec<(u32, f32)> {
    let mut out = Vec::new();
    for m in crate::names::body_morphs() {
        let name = m.name.to_ascii_lowercase();
        if m.expr_hash != 0
            && let Some((_, v)) = BULK.iter().rev().find(|(part, _)| name.contains(part))
        {
            out.push((m.expr_hash, v.clamp(m.min, m.max)));
        }
    }
    out
}

/// The sky for the trips that are on now, or the one from before when none is.
fn sky(base: u64, rvas: &RvaTable, b: &mut Before) {
    if !(trip(ACID) || trip(LEAN) || trip(SALTS)) {
        match b.sky.take() {
            Some(Some(rgb)) => apply_sky_color(base, rvas, true, rgb),
            Some(None) => apply_sky_color(base, rvas, false, [0.0; 3]),
            None => {}
        }
        return;
    }
    if b.sky.is_none() {
        b.sky = Some(SKY_COLOR_ACTIVE.load(Ordering::Acquire).then(|| {
            [&SKY_COLOR_R_BITS, &SKY_COLOR_G_BITS, &SKY_COLOR_B_BITS].map(|c| f32::from_bits(c.load(Ordering::Relaxed)))
        }));
    }
    // Acid's colours are set on the tick, over the others'.
    if !trip(ACID) {
        apply_sky_color(base, rvas, true, if trip(SALTS) { RED } else { PURPLE });
    }
}

fn give_items(base: u64, rvas: &RvaTable, items: &[u32]) {
    if read_local_ped(base, rvas).is_none() {
        return;
    }
    for &item in items {
        let quantity = crate::names::lookup_inventory_item(item).map_or(1, |it| it.default_qty.max(1));
        apply_give_inventory_item(base, rvas, item, quantity);
    }
}

fn give_weapons(base: u64, rvas: &RvaTable, weapons: &[u32]) {
    if read_local_ped(base, rvas).is_none() {
        return;
    }
    // Through the menu's own give, one command each; the first is taken in hand.
    for (n, &hash32) in weapons.iter().enumerate() {
        enqueue(MainThreadCmd::GiveWeapon { hash32, award_hash32: 0, ammo_award_hash32: 0, equip: n == 0 });
    }
    enqueue(MainThreadCmd::InstantRefillWeaponAmmo);
}

pub(super) fn apply(base: u64, rvas: &RvaTable, row: u16, on: bool) {
    match row {
        ACID | LEAN | SALTS => {
            let mut b = BEFORE.lock().unwrap_or_else(|e| e.into_inner());
            match (row, on) {
                (ACID, true) => {
                    let locked = LOOP_MASK_EX.load(Ordering::Relaxed) & LOOP_EX_CAM_FOV_LOCK != 0;
                    b.fov = if locked { f32::from_bits(CAM_FOV_OVERRIDE_BITS.load(Ordering::Relaxed)) } else { 0.0 };
                }
                (ACID, false) => apply_camera_fov(base, rvas, b.fov),
                (LEAN, true) => {
                    let t = f32::from_bits(TIME_SCALE_TARGET_BITS.load(Ordering::Relaxed));
                    b.time = if t.is_finite() && t > 0.05 { t } else { 1.0 };
                    apply_time_scale(base, rvas, 0.55);
                    apply_world_gravity(base, rvas, 0.45);
                }
                (LEAN, false) => {
                    apply_time_scale(base, rvas, b.time);
                    apply_world_gravity(base, rvas, 1.0);
                }
                (_, true) => {
                    let s = f32::from_bits(BODY_SCALE_BITS.load(Ordering::Relaxed));
                    b.scale = if s.is_finite() && s > 0.1 { s } else { 1.0 };
                    b.morphs = CUSTOM_BODY_MORPHS.try_lock().map(|m| m.clone()).unwrap_or_default();
                    apply_player_scale(base, rvas, 1.12);
                    for (hash, v) in bulk() {
                        apply_granular_body_morph(base, rvas, hash, v, false);
                    }
                }
                (_, false) => {
                    apply_player_scale(base, rvas, b.scale);
                    for (hash, _) in bulk() {
                        let v = b.morphs.iter().find(|(h, _)| *h == hash).map_or(0.0, |m| m.1);
                        apply_granular_body_morph(base, rvas, hash, v, false);
                    }
                    // Unless the menu's own Unflinchable is on.
                    if LOOP_MASK_EX.load(Ordering::Relaxed) & LOOP_EX_NO_HIT_REACTIONS == 0 {
                        apply_no_hit_reactions(base, rvas, false, LOOP_MASK.load(Ordering::Relaxed));
                    }
                }
            }
            sky(base, rvas, &mut b);
        }
        3 => {
            for row in [ACID, LEAN, SALTS] {
                if extras::set_on(FIRST + row, false) {
                    apply(base, rvas, row, false);
                }
            }
            // Then whatever else was left on the picture, the game's speed and the walk.
            extras::set_on(42, false); // Time Moves When You Move
            apply_time_scale(base, rvas, 1.0);
            apply_world_gravity(base, rvas, 1.0);
            apply_sky_color(base, rvas, false, [0.0; 3]);
            apply_camera_fov(base, rvas, 0.0);
            apply_native_vision_fx(base, rvas, 0, false);
            apply_native_vision_fx(base, rvas, 1, false);
            natives::call(0xB39B02DE99A9F5F2 /* GRAPHICS::ANIMPOSTFX_STOP_ALL */, &[]);
            natives::call(0x29CB6E04F1C0B50D /* GRAPHICS::CLEAR_TIMECYCLE_MODIFIER */, &[]);
            apply_set_movement_clipset_style(base, rvas, 0);
        }
        4 => give_items(base, rvas, &STREET_STASH),
        5 => give_items(base, rvas, &BOOZE_MUNCHIES),
        6 => give_weapons(base, rvas, &JOKE_WEAPONS),
        7 => give_weapons(base, rvas, &JOKE_WEAPONS[..1]),
        _ => {}
    }
}

pub(super) fn tick(base: u64, rvas: &RvaTable, tick: u64) {
    let (acid, salts) = (trip(ACID), trip(SALTS));
    if !(acid || salts) {
        return;
    }
    let loops = LOOP_MASK.load(Ordering::Relaxed);
    if acid && tick % 4 == 0 {
        let phase = tick as f32 * 0.04;
        apply_sky_color(base, rvas, true, trainer::hsv_to_rgb_f32((phase * 48.0).rem_euclid(360.0), 0.92, 0.96));
        apply_camera_fov(base, rvas, 84.0 + (phase * 1.4).sin() * 12.0);
        // The menu's own Drunk Mode already sways when it is on.
        if loops & LOOP_DRUNK_MODE == 0 {
            step_drunk_mode(base, rvas, tick);
        }
    }
    if salts {
        // Each of these already runs when the menu's own switch for it is on.
        let loops_ex = LOOP_MASK_EX.load(Ordering::Relaxed);
        if loops & LOOP_SUPER_RUN == 0 {
            step_super_run(base, rvas);
        }
        if loops_ex & LOOP_EX_SUPER_PUNCH == 0 {
            step_super_punch(base, rvas);
        }
        if loops_ex & LOOP_EX_NO_HIT_REACTIONS == 0 && tick % 15 == 0 {
            apply_no_hit_reactions(base, rvas, true, loops);
        }
    }
}
