//! Hair, beard and the fit of clothes: what the wardrobe leaves to chance.
//!
//! Always on: when a piece or an outfit put on through the menu leaves the player without the
//! hair or beard they had a moment before, it is put back. Rows: a lock on hair and beard, a
//! clean shave, taking one kind of piece off, clearing what a new piece clashes with, a tucked
//! chest under a covering top, and headgear kept on where the game hides it.
//!
//! What the game does here was found by m0-mod-menu (GPL-3.0; read for facts only, no code is
//! taken): which categories clash, the three chest shapes and their values, that the game drops
//! hair when a piece is put on, the routine that hides headgear in cutscenes and its call site,
//! and the pointers the shape rebind reads without a check. The category values are the hashes
//! of their names (a test checks them). The code is ours. Every address is of build 1.0.2.1.

use super::*;
use super::extras::{Extra, Kind};

pub(super) const FIRST: u16 = 220;

const LOCK: u16 = 0;
const SMART: u16 = 4;
const LAYER: u16 = 5;
const TAKE_OFF: u16 = 6;
const KEEP: u16 = 7;

pub(super) const ROWS: &[Extra] = &[
    /* 0 */ Extra { label: "Lock Hair & Beard", desc: "Keeps your haircut, hair colour and beard as they are now. They no longer grow or change.", kind: Kind::Toggle },
    /* 1 */ Extra { label: "Lock Current Haircut", desc: "Takes the hair and beard you have now as the look to keep, and turns the lock on.", kind: Kind::Action },
    /* 2 */ Extra { label: "Clean Shave", desc: "Removes your beard, moustache and stubble.", kind: Kind::Action },
    /* 3 */ Extra { label: "Refit Clothes", desc: "Fits your clothes to your body shape again, if they sit wrong after a change.", kind: Kind::Action },
    /* 4 */ Extra { label: "Smart Fit", desc: "Putting a piece on takes off what would show through it, and tucks the chest under tops.", kind: Kind::Toggle },
    /* 5 */ Extra { label: "Jackets Over Shirts", desc: "With Smart Fit, an open jacket or vest goes over your shirt instead of replacing it.", kind: Kind::Toggle },
    /* 6 */ Extra { label: "Take Off", desc: "Takes off one kind of piece. Left and right choose which.", kind: Kind::Pick(TAKE_OFF_NAMES) },
    /* 7 */ Extra { label: "Keep Headgear In Cutscenes", desc: "Cutscenes and vehicles no longer hide the mask, hat or helmet you are wearing.", kind: Kind::Toggle },
];

const SHIRTS: u32 = 0x1B3E_549C;
const TSHIRTS: u32 = 0xB717_4333;
const TANKTOPS: u32 = 0x3F50_F104;
const SWEATSHIRTS: u32 = 0x690F_FEE0;
const JACKETS: u32 = 0xB82D_0DBA;
const HOODIES: u32 = 0x70D4_BE6A;
const VESTS: u32 = 0x485E_E834;
const DRESS: u32 = 0xE067_789F;
const COSTUME: u32 = 0x596D_BAB8;
const PANTS: u32 = 0x1D4C_528A;
const SHORTS: u32 = 0x9173_11A8;
const SKIRTS: u32 = 0xA0E3_AB7F;
const BOOTS: u32 = 0x777E_C6EF;
const SHOES: u32 = 0xD7C6_BADD;
const HATS: u32 = 0x9925_C067;
const SHADES: u32 = 0xD49A_5421;
const MASKS: u32 = 0x7505_EF42;
const GLOVES: u32 = 0xEABE_0032;
const WATCHES: u32 = 0x7FE8_4E9E;
const BACKPACKS: u32 = 0xA0D2_7180;
const BRAS: u32 = 0xA997_270C;
const UNDIES: u32 = 0x768B_C00A;
const HAIR: u32 = 0x864B_03AE;
const HAIRCOLOR: u32 = 0x83BC_550A;
const BEARD: u32 = 0x44D2_709F;
const MUSTACHE: u32 = 0x1A19_EE85;
const STUBBLE: u32 = 0x129C_4311;

const TOPS: [u32; 4] = [SHIRTS, TSHIRTS, TANKTOPS, SWEATSHIRTS];
const OUTER: [u32; 3] = [JACKETS, HOODIES, VESTS];
const LEGS: [u32; 3] = [PANTS, SHORTS, SKIRTS];
/// What the lock keeps and what is put back when a change of clothes drops it.
const GROOMING: [u32; 5] = [HAIR, HAIRCOLOR, BEARD, MUSTACHE, STUBBLE];
/// A top that covers the chest.
const COVERS_CHEST: [u32; 9] = [SHIRTS, TSHIRTS, TANKTOPS, SWEATSHIRTS, JACKETS, HOODIES, VESTS, DRESS, COSTUME];

/// The names of Take Off, in the order of `take_off_cats`.
const TAKE_OFF_NAMES: &[&str] = &[
    "Hat", "Glasses", "Mask", "Jacket", "Top", "Bra", "Trousers Or Skirt", "Dress", "Shoes", "Bag", "Watch", "Gloves",
    "Underwear", "Hair", "Facial Hair",
];

fn bags(rvas: &RvaTable) -> Vec<u32> {
    let mut cats = vec![BACKPACKS];
    for c in [
        rvas.metaped_cat_duffel_bag,
        rvas.metaped_cat_bags_3d,
        rvas.metaped_cat_backpack,
        rvas.metaped_cat_fannypack,
        rvas.metaped_cat_back_gear,
    ] {
        if c != 0 && !cats.contains(&c) {
            cats.push(c);
        }
    }
    cats
}

fn take_off_cats(rvas: &RvaTable, which: usize) -> Vec<u32> {
    match which {
        0 => vec![HATS],
        1 => vec![SHADES],
        2 => vec![MASKS],
        3 => OUTER.to_vec(),
        4 => TOPS.to_vec(),
        5 => vec![BRAS],
        6 => LEGS.to_vec(),
        7 => vec![DRESS],
        8 => vec![BOOTS, SHOES],
        9 => bags(rvas),
        10 => vec![WATCHES],
        11 => vec![GLOVES],
        12 => vec![UNDIES],
        13 => vec![HAIR],
        14 => vec![BEARD, MUSTACHE, STUBBLE],
        _ => Vec::new(),
    }
}

/// What a piece newly put on in `cat` should not be worn with (itself included). `layer`: an
/// open jacket or vest keeps the shirt under it; a hoodie never does.
fn clashes(rvas: &RvaTable, cat: u32, layer: bool) -> Vec<u32> {
    let join = |parts: &[&[u32]]| parts.concat();
    match cat {
        SHIRTS | TSHIRTS | TANKTOPS | SWEATSHIRTS => join(&[&TOPS[..], &[DRESS, BRAS]]),
        JACKETS | VESTS if layer => join(&[&OUTER[..], &[SWEATSHIRTS, DRESS]]),
        JACKETS | HOODIES | VESTS => join(&[&OUTER[..], &TOPS, &[DRESS, BRAS]]),
        DRESS | COSTUME => join(&[&TOPS[..], &OUTER, &LEGS, &[DRESS, COSTUME, BRAS]]),
        PANTS | SHORTS | SKIRTS => join(&[&LEGS[..], &[DRESS, UNDIES]]),
        BOOTS | SHOES => vec![BOOTS, SHOES],
        BRAS => join(&[&TOPS[..], &OUTER, &[DRESS]]),
        UNDIES => join(&[&LEGS[..], &[DRESS]]),
        _ => {
            let bags = bags(rvas);
            if bags.contains(&cat) { bags } else { Vec::new() }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Piece {
    cat: u32,
    item: u32,
    /// Its colour or texture. Only read for hair and beard, the pieces that are put back.
    var: u32,
}

struct State {
    ped: u64,
    model: u64,
    /// What the player wore when last seen with nothing being put on.
    before: Vec<Piece>,
    /// How many times in a row lost hair was put back without it staying.
    tries: u8,
    second_look: bool,
    /// The hair and beard the lock keeps, and the model they are for.
    locked: Vec<Piece>,
    locked_model: u64,
}

static STATE: Mutex<State> =
    Mutex::new(State { ped: 0, model: 0, before: Vec::new(), tries: 0, second_look: false, locked: Vec::new(), locked_model: 0 });
/// The wardrobe's counters as last seen: a change means the menu has put something on.
static SEEN_APPLIED: AtomicU64 = AtomicU64::new(0);
static SEEN_OUTFIT: AtomicU64 = AtomicU64::new(0);
/// When to look at what the change left, in `mono_now_ms`; 0 when nothing is waited for.
static LOOK_AT: AtomicU64 = AtomicU64::new(0);
static WAS_OUTFIT: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
/// The chest is held tucked by Smart Fit.
static TUCKED: AtomicBool = AtomicBool::new(false);

/// The player, when a person and not an animal.
fn person(base: u64, rvas: &RvaTable) -> Option<u64> {
    let ped = read_local_ped(base, rvas)?;
    (!IS_ANIMAL_PLAYER.load(Ordering::Relaxed)
        && trainer::is_entity_live_in_pool(base, rvas, rvas.ped_pool, ped)
        && ped_has_metaped(base, rvas, ped))
    .then_some(ped)
}

/// The wardrobe is putting something on, or the player's model is changing.
fn busy() -> bool {
    METAPED_QUEUE_LEN.load(Ordering::Relaxed) > 0
        || HAS_PENDING_OUTFIT_APPLY.load(Ordering::Relaxed)
        || HAS_PENDING_PED.load(Ordering::Relaxed)
        || ACTIVE_METAPED_STREAM.try_lock().map_or(true, |g| g.is_some())
}

/// Every piece on a ped. The list is laid out as `wear::worn` reads it; the colour of a piece
/// is one of the values beside it, the one the game says is that item's.
fn worn(base: u64, rvas: &RvaTable, ped: u64) -> Vec<Piece> {
    let mut out = Vec::new();
    if rvas.fn_get_ped_metaped_data == 0 || !ped_has_metaped(base, rvas, ped) {
        return out;
    }
    let Some(id) = trainer::safe_read::<u32>((ped + rvas.ped_entity_id) as usize) else { return out };
    let data: extern "system" fn(u32) -> u64 = unsafe { std::mem::transmute((base + rvas.fn_get_ped_metaped_data) as usize) };
    let data = data(id);
    if data <= 0x10000 {
        return out;
    }
    let kind = read_ped_metaped_type(base, rvas, ped);
    let valid: Option<extern "system" fn(u8, u32, u32) -> u8> = (rvas.fn_metaped_validate_item_var != 0)
        .then(|| unsafe { std::mem::transmute((base + rvas.fn_metaped_validate_item_var) as usize) });
    let mut reader = trainer::FastSafeReader::new();
    for i in 0..reader.read::<u32>((data + 0x160) as usize).unwrap_or(0).min(256) {
        let Some(block) = reader.read::<u64>((data + 0x168 + u64::from(i / 3) * 8) as usize) else { break };
        if block <= 0x10000 {
            continue;
        }
        let slot = block + u64::from(i % 3) * 0x28;
        let Some(def) = reader.read::<u64>(slot as usize).filter(|&d| d > 0x10000) else { continue };
        let (Some(item), Some(cat)) = (reader.read::<u32>((def + 0x50) as usize), reader.read::<u32>((def + 0x54) as usize))
        else {
            continue;
        };
        if item == 0 || cat == 0 {
            continue;
        }
        let mut var = 0;
        if GROOMING.contains(&cat) {
            var = match valid {
                Some(valid) => [0x18, 0x08, 0x0C, 0x10, 0x14, 0x1C, 0x20, 0x24]
                    .map(|off| slot + off)
                    .into_iter()
                    .chain([0x58, 0x5C, 0x60, 0x64, 0x68, 0x6C].map(|off| def + off))
                    .filter_map(|at| reader.read::<u32>(at as usize))
                    .find(|&v| v != 0 && v != item && v != cat && valid(kind, item, v) != 0)
                    .unwrap_or(0),
                None => reader.read::<u32>((slot + 0x18) as usize).unwrap_or(0),
            };
        }
        out.push(Piece { cat, item, var });
    }
    out
}

fn grooming(pieces: &[Piece]) -> Vec<Piece> {
    pieces.iter().copied().filter(|p| GROOMING.contains(&p.cat)).collect()
}

/// A body under the clothes, so taking a piece off leaves no hole (the rule of `wear`).
fn has_body(base: u64, rvas: &RvaTable, ped: u64, worn: &[Piece]) -> bool {
    let has = |name: &str| worn.iter().any(|p| p.cat == trainer::joaat32_lower(name));
    (has("basetops") && has("basebottoms")) || (has("bodyuppers") && has("bodylowers")) || is_ped_native_protag(base, rvas, ped)
}

/// The shape rebind reads the ped's drawable, a routine of it and the ped's expression slots
/// without checking any of them: a ped that is still being built has none and the game faults.
fn can_rebind(base: u64, rvas: &RvaTable, ped: u64) -> bool {
    let ptr = |at: u64| trainer::safe_read::<u64>(at as usize).filter(|&p| p > 0x10000);
    rvas.fn_apply_ped_metaped_exprs != 0
        && trainer::is_entity_live_in_pool(base, rvas, rvas.ped_pool, ped)
        && ped_has_metaped(base, rvas, ped)
        && ptr(ped + 0x28).and_then(ptr).and_then(|vtable| ptr(vtable + 0x120)).is_some()
        && (rvas.fn_get_ped_expr_slot == 0 || resolve_ped_expr_map_ptr(base, rvas, ped) > 0x10000)
}

/// Sets the three chest shapes: tucked under a top, or as they were made. Not when the player
/// has set breast size or cleavage themselves.
fn set_chest(base: u64, rvas: &RvaTable, ped: u64, tucked: bool) {
    const BREASTS: u32 = 0x70B0_D600;
    const CLEAVAGE: u32 = 0x046F_C973;
    const CHEST_WEIGHT: u32 = 0x4C36_E931;
    let ns = metaped_expr_ns(rvas);
    if ns == 0 || rvas.fn_set_ped_metaped_expr == 0 {
        return;
    }
    if CUSTOM_BODY_MORPHS.try_lock().is_ok_and(|m| m.iter().any(|&(h, v)| v.abs() > 0.01 && (h == BREASTS || h == CLEAVAGE))) {
        return;
    }
    let set: extern "system" fn(u64, u64, f32) = unsafe { std::mem::transmute((base + rvas.fn_set_ped_metaped_expr) as usize) };
    for (shape, value) in [(BREASTS, -0.90), (CLEAVAGE, -0.90), (CHEST_WEIGHT, -0.40)] {
        set(ped, ns | u64::from(shape), if tucked { value } else { 0.0 });
    }
}

/// Binds the player's body shape to what they wear again. `chest`: also tuck or release the
/// chest. The game copies the model's own shapes back in during a rebind, so the chest is set
/// before and after it. Nothing is rebound when no shape is set: a rebind for nothing can
/// loosen the hair.
fn refit(base: u64, rvas: &RvaTable, ped: u64, chest: Option<bool>) {
    let fat = f32::from_bits(BODY_FAT_BITS.load(Ordering::Relaxed));
    let muscle = f32::from_bits(BODY_MUSCLE_BITS.load(Ordering::Relaxed));
    let shown = effective_muscle_expr_value(muscle, f32::from_bits(BODY_MUSCLE_DEF_BITS.load(Ordering::Relaxed)));
    let shaped = fat.abs() > 0.01 || shown.abs() > 0.01 || HAS_CUSTOM_BODY_MORPHS.load(Ordering::Relaxed);
    if chest.is_none() && !shaped {
        return;
    }
    if let Some(tucked) = chest {
        set_chest(base, rvas, ped, tucked);
    }
    if !can_rebind(base, rvas, ped) {
        return;
    }
    rebind_ped_metaped_exprs(base, rvas, ped);
    if shaped {
        reapply_locked_granular_body_morphs(base, rvas);
        sync_player_body_skeleton(base, rvas, fat, muscle);
    }
    if let Some(tucked) = chest {
        set_chest(base, rvas, ped, tucked);
    }
}

/// Tucks the chest of a woman wearing a covering top, and lets it go when she no longer is.
fn fit_chest(base: u64, rvas: &RvaTable, ped: u64, worn: &[Piece]) {
    let covered = read_ped_metaped_type(base, rvas, ped) == 1 && worn.iter().any(|p| COVERS_CHEST.contains(&p.cat));
    if covered || TUCKED.load(Ordering::Relaxed) {
        TUCKED.store(covered, Ordering::Relaxed);
        refit(base, rvas, ped, Some(covered));
    }
}

/// Takes categories off the player and forgets them, so nothing here puts them back.
fn take_off(base: u64, rvas: &RvaTable, cats: &[u32]) {
    let Some(ped) = person(base, rvas) else { return };
    for &cat in cats {
        apply_remove_metaped_category(base, rvas, cat, false);
    }
    if let Ok(mut st) = STATE.try_lock() {
        st.before.retain(|p| !cats.contains(&p.cat));
        st.locked.retain(|p| !cats.contains(&p.cat));
    }
    if extras::is_on(FIRST + SMART) {
        let worn: Vec<Piece> = worn(base, rvas, ped).into_iter().filter(|p| !cats.contains(&p.cat)).collect();
        fit_chest(base, rvas, ped, &worn);
    }
}

fn lock_now(base: u64, rvas: &RvaTable) {
    let Some(ped) = person(base, rvas) else { return };
    if let Ok(mut st) = STATE.try_lock() {
        st.locked = grooming(&worn(base, rvas, ped));
        st.locked_model = read_ped_model_hash64(ped).unwrap_or(0);
    }
}

/// The menu has put something on and it has had time to land: puts back hair and beard the
/// change dropped, then clears what the new pieces clash with.
fn after_change(base: u64, rvas: &RvaTable) {
    let outfit = WAS_OUTFIT.load(Ordering::Relaxed);
    let Some(ped) = person(base, rvas) else { return };
    let Ok(mut st) = STATE.try_lock() else { return };
    let model = read_ped_model_hash64(ped).unwrap_or(0);
    let mut now = worn(base, rvas, ped);
    if st.ped != ped || st.model != model {
        (st.ped, st.model, st.before, st.tries, st.second_look) = (ped, model, now, 0, false);
        return;
    }
    let fresh: Vec<u32> = now.iter().filter(|p| !st.before.contains(p)).map(|p| p.cat).collect();
    // A mask or a costume hides the hair on purpose. Twice is enough for hair that will not stay.
    let lost: Vec<Piece> =
        grooming(&st.before).into_iter().filter(|b| !now.iter().any(|p| p.cat == b.cat)).collect();
    if !lost.is_empty() && st.tries < 2 && !fresh.contains(&MASKS) && !fresh.contains(&COSTUME) {
        st.tries += 1;
        for p in lost {
            enqueue_metaped_item_on_main_ex(base, rvas, p.item, p.var, false, true);
        }
        return;
    }
    st.tries = 0;
    // Hair or a beard chosen in the menu is the one to keep from now on.
    if extras::is_on(FIRST + LOCK) && st.locked_model == model {
        for p in now.iter().filter(|p| GROOMING.contains(&p.cat) && fresh.contains(&p.cat)) {
            st.locked.retain(|l| l.cat != p.cat);
            st.locked.push(*p);
        }
    }
    if extras::is_on(FIRST + SMART) {
        // A whole outfit is the game's own set: nothing in it clashes.
        if !outfit && has_body(base, rvas, ped, &now) {
            let layer = extras::is_on(FIRST + LAYER);
            let mut off: Vec<u32> = fresh.iter().flat_map(|&cat| clashes(rvas, cat, layer)).collect();
            off.retain(|c| !fresh.contains(c) && now.iter().any(|p| p.cat == *c));
            off.sort_unstable();
            off.dedup();
            if wear::remove_categories(base, rvas, ped, &off) != 0 {
                now.retain(|p| !off.contains(&p.cat));
            }
        }
        fit_chest(base, rvas, ped, &now);
    }
    // The game dresses a ped over several frames: look once more before taking this as settled.
    if st.second_look {
        (st.second_look, st.before) = (false, now);
        WAS_OUTFIT.store(false, Ordering::Relaxed);
    } else {
        st.second_look = true;
        LOOK_AT.store(mono_now_ms() + 600, Ordering::Relaxed);
    }
}

/// Twice a second while nothing is being put on: remembers what the player wears, and every two
/// seconds puts back locked hair or beard the game has changed.
fn look(base: u64, rvas: &RvaTable, tick: u64) {
    if busy() {
        return;
    }
    let Some(ped) = person(base, rvas) else { return };
    let Ok(mut st) = STATE.try_lock() else { return };
    let model = read_ped_model_hash64(ped).unwrap_or(0);
    let now = worn(base, rvas, ped);
    if extras::is_on(FIRST + LOCK) && tick % 120 == 0 {
        if st.locked_model != model || st.locked.is_empty() {
            // The other lead, or nothing kept yet: their own hair is the one to keep.
            (st.locked, st.locked_model) = (grooming(&now), model);
        } else {
            // Under a mask or a costume the hair is hidden on purpose.
            let covered = now.iter().any(|p| p.cat == MASKS || p.cat == COSTUME);
            for l in st.locked.iter().filter(|l| !(covered && l.cat == HAIR)) {
                if !now.iter().any(|p| p.cat == l.cat && p.item == l.item) {
                    enqueue_metaped_item_on_main_ex(base, rvas, l.item, l.var, false, true);
                }
            }
        }
    }
    (st.ped, st.model, st.before) = (ped, model, now);
    WAS_OUTFIT.store(false, Ordering::Relaxed);
}

pub(super) fn tick(base: u64, rvas: &RvaTable, tick: u64) {
    if !STARTED.load(Ordering::Relaxed) {
        STARTED.store(true, Ordering::Relaxed);
        extras::set_on(FIRST + LAYER, true);
    }
    let (applied, outfit) = (METAPED_APPLIED_COUNT.load(Ordering::Relaxed), LAST_OUTFIT_APPLY_TICK.load(Ordering::Relaxed));
    let new_outfit = SEEN_OUTFIT.swap(outfit, Ordering::Relaxed) != outfit;
    if SEEN_APPLIED.swap(applied, Ordering::Relaxed) != applied || new_outfit {
        if new_outfit {
            WAS_OUTFIT.store(true, Ordering::Relaxed);
        }
        LOOK_AT.store(mono_now_ms() + 600, Ordering::Relaxed);
        return;
    }
    let at = LOOK_AT.load(Ordering::Relaxed);
    if at != 0 {
        if mono_now_ms() >= at && !busy() {
            LOOK_AT.store(0, Ordering::Relaxed);
            after_change(base, rvas);
        }
    } else if tick % 30 == 0 {
        if keep::ON.load(Ordering::Relaxed) {
            keep::follow(base, rvas);
        }
        look(base, rvas, tick);
    }
}

pub(super) fn apply(base: u64, rvas: &RvaTable, row: u16, on: bool) {
    match row {
        LOCK => {
            if on {
                lock_now(base, rvas);
            }
        }
        1 => {
            extras::set_on(FIRST + LOCK, true);
            lock_now(base, rvas);
        }
        2 => take_off(base, rvas, &[BEARD, MUSTACHE, STUBBLE]),
        3 => {
            if let Some(ped) = person(base, rvas) {
                let chest = (extras::is_on(FIRST + SMART) && read_ped_metaped_type(base, rvas, ped) == 1)
                    .then(|| worn(base, rvas, ped).iter().any(|p| COVERS_CHEST.contains(&p.cat)));
                if let Some(tucked) = chest {
                    TUCKED.store(tucked, Ordering::Relaxed);
                }
                refit(base, rvas, ped, chest);
            }
        }
        SMART => {
            if let Some(ped) = person(base, rvas) {
                // On: fit what is worn now. Off: let a tucked chest go.
                let worn = if on { worn(base, rvas, ped) } else { Vec::new() };
                fit_chest(base, rvas, ped, &worn);
            }
        }
        TAKE_OFF => {
            if let Some((which, _)) = extras::picked(FIRST + TAKE_OFF) {
                take_off(base, rvas, &take_off_cats(rvas, which));
            }
        }
        KEEP => {
            if !keep::set(base, rvas, on) {
                extras::set_on(FIRST + KEEP, false);
            }
        }
        _ => {}
    }
}

/// Keep Headgear In Cutscenes. In a cutscene, a vehicle or some interiors the game lists the
/// categories to hide on a ped (masks, hats, helmets and the like) with one routine, called from
/// one place. That call is sent here instead: for a ped of the player's model the list is left
/// empty, for every other ped the game's routine runs as before. The four bytes of the call's
/// target are the only thing written into the game, once, and only if the call is the expected
/// one. Pieces a mission's script takes off itself are not kept.
mod keep {
    use super::*;

    /// The call, and the routine it calls: (ped, its look, the list to fill).
    const CALL: u64 = 0x006E_80FA;
    const ROUTINE: u64 = 0x006E_8DF0;

    pub(super) static ON: AtomicBool = AtomicBool::new(false);
    static ROUTINE_AT: AtomicUsize = AtomicUsize::new(0);
    /// The player's model record, and where a ped holds its own.
    static MODEL: AtomicU64 = AtomicU64::new(0);
    static MODEL_OFF: AtomicU64 = AtomicU64::new(0);

    /// Runs on whichever of the game's threads dresses the ped: atomics only.
    extern "system" fn hide(ped: u64, look: u64, list: u64) {
        if ON.load(Ordering::Relaxed) && ped > 0x10000 {
            let model = MODEL.load(Ordering::Relaxed);
            // SAFETY: the game's routine reads the same live ped.
            let own = unsafe { std::ptr::read_unaligned((ped + MODEL_OFF.load(Ordering::Relaxed)) as *const u64) };
            if model != 0 && own == model {
                return;
            }
        }
        // SAFETY: set before the call was redirected; the routine's own three arguments.
        let routine: extern "system" fn(u64, u64, u64) = unsafe { std::mem::transmute(ROUTINE_AT.load(Ordering::Relaxed)) };
        routine(ped, look, list);
    }

    /// Keeps up with which model the player is.
    pub(super) fn follow(base: u64, rvas: &RvaTable) {
        let model = read_local_ped(base, rvas)
            .and_then(|ped| trainer::safe_read::<u64>((ped + rvas.entity_model_info_off) as usize))
            .unwrap_or(0);
        MODEL_OFF.store(rvas.entity_model_info_off, Ordering::Relaxed);
        MODEL.store(model, Ordering::Relaxed);
    }

    /// Turns it on or off; false when the game's call is not where this build has it.
    pub(super) fn set(base: u64, rvas: &RvaTable, on: bool) -> bool {
        if !on {
            ON.store(false, Ordering::Relaxed);
            return true;
        }
        follow(base, rvas);
        if ROUTINE_AT.load(Ordering::Relaxed) == 0 && !redirect(base) {
            return false;
        }
        ON.store(true, Ordering::Relaxed);
        true
    }

    fn redirect(base: u64) -> bool {
        let (call, routine) = ((base + CALL) as usize, (base + ROUTINE) as usize);
        let (Some(0xE8u8), Some(rel)) = (trainer::safe_read::<u8>(call), trainer::safe_read::<i32>(call + 1)) else {
            return false;
        };
        if (call + 5).wrapping_add_signed(rel as isize) != routine {
            return false;
        }
        // The call reaches 2 GiB: a jump to `hide` on a page near it.
        let Some(page) = alloc_near(call) else { return false };
        let Ok(rel) = i32::try_from(page as isize - (call + 5) as isize) else { return false };
        let mut jump = [0xFF, 0x25, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        jump[6..].copy_from_slice(&(hide as *const () as u64).to_le_bytes());
        ROUTINE_AT.store(routine, Ordering::Relaxed);
        let mut old = 0u32;
        // SAFETY: a fresh page of ours, then the call's four-byte target, both flushed.
        unsafe {
            std::ptr::copy_nonoverlapping(jump.as_ptr(), page, jump.len());
            let _ = FlushInstructionCache(GetCurrentProcess(), page.cast(), jump.len());
            if VirtualProtect(call as *const _, 5, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
                ROUTINE_AT.store(0, Ordering::Relaxed);
                return false;
            }
            std::ptr::write_unaligned((call + 1) as *mut i32, rel);
            let mut back = 0u32;
            let _ = VirtualProtect(call as *const _, 5, old, &mut back);
            let _ = FlushInstructionCache(GetCurrentProcess(), call as *const _, 5);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each category is the hash of its name.
    #[test]
    fn categories() {
        for (cat, name) in [
            (SHIRTS, "shirts"),
            (TSHIRTS, "tshirts"),
            (TANKTOPS, "tanktops"),
            (SWEATSHIRTS, "sweatshirts"),
            (JACKETS, "jackets"),
            (HOODIES, "hoodies"),
            (VESTS, "vests"),
            (DRESS, "dress"),
            (COSTUME, "costume"),
            (PANTS, "pants"),
            (SHORTS, "shorts"),
            (SKIRTS, "skirts"),
            (BOOTS, "boots"),
            (SHOES, "shoes"),
            (HATS, "hats"),
            (SHADES, "shades"),
            (MASKS, "masks"),
            (GLOVES, "gloves"),
            (WATCHES, "watches"),
            (BACKPACKS, "backpacks"),
            (BRAS, "bras"),
            (UNDIES, "undies"),
            (HAIR, "hair"),
            (HAIRCOLOR, "haircolor"),
            (BEARD, "beard"),
            (MUSTACHE, "mustache"),
            (STUBBLE, "stubble"),
        ] {
            assert_eq!(cat, trainer::joaat32_lower(name), "{name}");
        }
    }

    /// A new piece never clears its own kind's partner on purpose, and Take Off has a list for
    /// every name.
    #[test]
    fn clash_rules() {
        let rvas = RvaTable::default();
        assert!(!clashes(&rvas, JACKETS, true).contains(&SHIRTS));
        assert!(clashes(&rvas, JACKETS, false).contains(&SHIRTS));
        assert!(clashes(&rvas, HOODIES, true).contains(&SHIRTS));
        assert!(clashes(&rvas, HATS, true).is_empty());
        assert!((0..TAKE_OFF_NAMES.len()).all(|i| !take_off_cats(&rvas, i).is_empty()));
        assert!(take_off_cats(&rvas, TAKE_OFF_NAMES.len()).is_empty());
    }
}
