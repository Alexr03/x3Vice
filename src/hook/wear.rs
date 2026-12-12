//! What a ped wears, by kind: which pieces may come off, and dressing one ped like another.
//!
//! A ped's pieces each sit in a category (a hash of its name). Some categories are the person
//! (body layers, head, eyes, skin tone): taking one off leaves a hole. Clothes that cover the
//! body only come off a ped that has a body under them; accessories always may; hair stays.
//! The category lists and those rules are Kerosene's (ACDevkit/Kerosene, MIT, `src/metaped.cpp`
//! at ceb9154), found in the game there. The routines called are already in the address table.

use super::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Class {
    /// Part of the person: never listed, never taken off.
    Body,
    Hair,
    /// Clothes over the body.
    Covering,
    Accessory,
    /// Not known: left alone, since on a story model it may be skin.
    Unknown,
}

const BODY: &[&str] = &[
    "basetops", "basebottoms", "bodyuppers", "bodylowers", "fullbody", "heads", "eyes", "teeth", "eyelashes",
    "eyecaps", "fingernails", "hairstrands",
];
/// A story model's own colouring and make-up: these have no `alt` and `proxy` forms.
const BODY_PLAIN: &[&str] = &[
    "skintone", "brows", "browscolor", "lashes", "lashescolor", "haircolor", "makeuplipstick", "makeupeyeshadow",
    "makeupeyeliner",
];
const HAIR: &[&str] = &["hair", "beard"];
const COVERING: &[&str] = &[
    "undies", "bras", "lingerie", "swimsuit", "shirts", "tshirts", "tanktops", "sweatshirts", "hoodies", "jackets",
    "coats", "vests", "gilets", "dress", "pants", "shorts", "skirts", "shoes", "boots", "socks", "gloves",
    "armortorso", "armorarm", "armorleg",
];
const COVERING_PLAIN: &[&str] = &["costume", "cycling"];
const ACCESSORY: &[&str] = &[
    "hats", "helmets", "masks", "shades", "goggles", "headphones", "haircaps", "hairaccessories", "bandanas",
    "neckwear", "necklaces", "rings", "watches", "piercings", "badges", "pins", "patches", "beltbuckles",
    "suspenders", "aprons", "holstersshoulder", "holstersleg", "holstersarm", "backpacks", "handbags", "dufflebags",
    "slings", "bagstraps", "parachutes", "lights", "wings", "wraps",
];
const ACCESSORY_PLAIN: &[&str] = &["bracelets"];

pub(super) fn class(cat: u32) -> Class {
    static MAP: OnceLock<HashMap<u32, Class>> = OnceLock::new();
    let map = MAP.get_or_init(|| {
        let mut m = HashMap::new();
        for (names, plain, class) in [
            (BODY, BODY_PLAIN, Class::Body),
            (HAIR, &[][..], Class::Hair),
            (COVERING, COVERING_PLAIN, Class::Covering),
            (ACCESSORY, ACCESSORY_PLAIN, Class::Accessory),
        ] {
            for name in names {
                for prefix in ["", "alt", "proxy"] {
                    m.insert(trainer::joaat32_lower(&format!("{prefix}{name}")), class);
                }
            }
            for name in plain {
                m.insert(trainer::joaat32_lower(name), class);
            }
        }
        m
    });
    map.get(&cat).copied().unwrap_or(Class::Unknown)
}

/// Every piece on a ped, as (category, item).
pub(super) fn worn(base: u64, rvas: &RvaTable, ped: u64) -> Vec<(u32, u32)> {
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
    let mut reader = trainer::FastSafeReader::new();
    // Three 0x28-byte entries to a block; an entry starts with the piece's definition.
    for i in 0..reader.read::<u32>((data + 0x160) as usize).unwrap_or(0).min(256) {
        let Some(block) = reader.read::<u64>((data + 0x168 + u64::from(i / 3) * 8) as usize) else { break };
        if block <= 0x10000 {
            continue;
        }
        let Some(def) = reader.read::<u64>((block + u64::from(i % 3) * 0x28) as usize).filter(|&d| d > 0x10000) else { continue };
        if let (Some(item), Some(cat)) = (reader.read::<u32>((def + 0x50) as usize), reader.read::<u32>((def + 0x54) as usize))
            && item != 0
            && cat != 0
        {
            out.push((cat, item));
        }
    }
    out
}

/// A body under the clothes: both base layers of an ambient ped or of a story model, or one of
/// the two leads, whose look lists neither.
fn has_body(base: u64, rvas: &RvaTable, ped: u64, worn: &[(u32, u32)]) -> bool {
    let has = |name: &str| worn.iter().any(|&(cat, _)| cat == trainer::joaat32_lower(name));
    (has("basetops") && has("basebottoms")) || (has("bodyuppers") && has("bodylowers")) || is_ped_native_protag(base, rvas, ped)
}

/// Takes whole categories off a ped. Never one that is part of the person.
pub(super) fn remove_categories(base: u64, rvas: &RvaTable, ped: u64, cats: &[u32]) -> usize {
    let cats: Vec<u32> = cats.iter().copied().filter(|&c| class(c) != Class::Body).collect();
    if cats.is_empty() || rvas.fn_metaped_remove_categories == 0 || !ped_has_metaped(base, rvas, ped) {
        return 0;
    }
    #[repr(C)]
    struct Slice {
        ptr: *const u32,
        count: u32,
        pad: u32,
    }
    let slice = Slice { ptr: cats.as_ptr(), count: cats.len() as u32, pad: 0 };
    let remove: extern "system" fn(u64, *const Slice, *mut u8, u8) =
        unsafe { std::mem::transmute((base + rvas.fn_metaped_remove_categories) as usize) };
    remove(ped, &slice, std::ptr::null_mut(), 0x1d);
    cats.len()
}

/// The categories that may come off `ped`: accessories always, clothes only over a body.
/// Clothes on a ped with no body come off only in the `replaced` categories, where a new piece
/// takes their place.
fn removable(base: u64, rvas: &RvaTable, ped: u64, replaced: &[u32]) -> Vec<u32> {
    let worn = worn(base, rvas, ped);
    let body = has_body(base, rvas, ped, &worn);
    let mut cats: Vec<u32> = worn
        .iter()
        .map(|&(cat, _)| cat)
        .filter(|&cat| match class(cat) {
            Class::Accessory => true,
            Class::Covering => body || replaced.contains(&cat),
            _ => false,
        })
        .collect();
    cats.sort_unstable();
    cats.dedup();
    cats
}

/// Undress Nearest Ped: its clothes and accessories off, its hair and body left.
pub(super) fn undress_nearest(base: u64, rvas: &RvaTable) {
    if let Some(ped) = resolve_player_or_nearest_npc(base, rvas, true) {
        let cats = removable(base, rvas, ped, &[]);
        remove_categories(base, rvas, ped, &cats);
    }
}

/// Dress Nearest Ped Like Me: what it wears comes off, then each of the player's pieces that has
/// a version for its body goes on (the queue leaves out the ones that have none).
pub(super) fn dress_nearest_like_me(base: u64, rvas: &RvaTable) {
    let Some(ped) = resolve_player_or_nearest_npc(base, rvas, true) else { return };
    apply_inspect_equipped_metaped_parts(base, rvas, false);
    let (_, parts) = inspected_metaped_parts();
    let parts: Vec<_> = parts.into_iter().filter(|p| p.item_hash != 0 && class(p.category_hash) != Class::Body).collect();
    if parts.is_empty() {
        return;
    }
    let replaced: Vec<u32> = parts.iter().map(|p| p.category_hash).collect();
    let cats = removable(base, rvas, ped, &replaced);
    remove_categories(base, rvas, ped, &cats);
    if let Ok(mut q) = METAPED_ITEM_QUEUE.try_lock() {
        q.clear();
        METAPED_QUEUE_LEN.store(0, Ordering::Relaxed);
    }
    for p in &parts {
        enqueue_metaped_item_on_main_ex(base, rvas, p.item_hash, p.var_hash, true, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The names hash to the categories Kerosene lists.
    #[test]
    fn classes() {
        for (cat, want) in [
            (0x34596CE1, Class::Body),      // basetops
            (0x71D870AD, Class::Body),      // proxybodyuppers
            (0x2B7F9BC8, Class::Body),      // skintone
            (0x7C3689DC, Class::Hair),      // althair
            (0x3E3E663E, Class::Covering),  // altundies
            (0xF6D4976D, Class::Covering),  // cycling
            (0xE42FA6F7, Class::Accessory), // bracelets
            (0x398A31B5, Class::Accessory), // proxywraps
            (0x12345678, Class::Unknown),
        ] {
            assert_eq!(class(cat), want, "{cat:#010x}");
        }
    }
}
