//! Character Looks: a ped dressed in one of its own model's whole outfits.
//!
//! A model such as a story character has a list of looks in the game's outfit data; the game
//! gives a ped one at random and never picks some of them. This steps a ped through them, where
//! it stands, with the game's own dressing.
//!
//! The call order, the whole-look mode of the equip routine, the timings and the choice of the
//! piece request over the look loader (which faults off the game's own thread) are Kerosene's
//! (ACDevkit/Kerosene, MIT, `src/looks.cpp` at ceb9154; its pull request #26 by dschmidt10).
//! Every routine is an address of build 1.0.2.1, already in the address table for the wardrobe.

use super::*;

/// In a model record: the hash its looks are filed under, 0 for a model with none.
const FILED_OFF: u64 = 0x21C;

#[repr(C, align(16))]
#[derive(Clone, Copy, Default)]
struct Key {
    k: Appearance12,
    pad: u32,
}

struct Job {
    ped: u64,
    record: u64,
    key: Key,
    index: u32,
    of: u32,
    t0: Instant,
    next_try: Instant,
    next_ask: Instant,
    refused: u8,
    tried: bool,
}

static JOB: Mutex<Option<Job>> = Mutex::new(None);
static PENDING: AtomicBool = AtomicBool::new(false);
/// The ped last dressed here, its model record and the look it got, so the next one follows.
static LAST: Mutex<(u64, u64, u32)> = Mutex::new((0, 0, 0));

fn log(line: &str) {
    script_spawn::log(&format!("looks: {line}"));
}

/// Starts dressing the player, or the nearest ped, in its model's next look.
pub(super) fn start(base: u64, rvas: &RvaTable, nearest: bool) {
    if [
        rvas.fn_get_model_id_from_hash64,
        rvas.fn_get_model_look_appearance,
        rvas.fn_request_metaped_handle_stream,
        rvas.fn_is_metaped_handle_loaded,
        rvas.fn_lookup_outfit_record,
        rvas.fn_apply_metaped_outfit_direct,
        rvas.entity_model_info_off,
        rvas.model_info_hash64_off,
        rvas.outfit_record_token_off,
    ]
    .contains(&0)
    {
        return log("not available: an address is missing on this build");
    }
    let ped = if nearest { extras::nearest_ped(base, rvas) } else { read_local_ped(base, rvas) };
    let Some(ped) = ped.filter(|&p| ped_has_metaped(base, rvas, p)) else { return log("no ped to dress") };
    let Some(record) = trainer::safe_read::<u64>((ped + rvas.entity_model_info_off) as usize).filter(|&r| r > 0x10000) else {
        return;
    };
    let (Some(hash), Some(filed)) = (
        trainer::safe_read::<u64>((record + rvas.model_info_hash64_off) as usize),
        trainer::safe_read::<u32>((record + FILED_OFF) as usize),
    ) else {
        return;
    };
    if filed == 0 {
        return log("this model has no looks");
    }
    let mut number: u32 = 0x3F_FFFF;
    let get_id: extern "system" fn(u64, *mut u32, u8) -> u64 =
        unsafe { std::mem::transmute((base + rvas.fn_get_model_id_from_hash64) as usize) };
    if get_id(hash, &mut number, 1) != record || number & 0x3F_FFFF == 0x3F_FFFF {
        return log("the game does not know this ped's model");
    }
    number &= 0x3F_FFFF;
    // Past the last look the game gives its invalid key, or look 0 again.
    let get_look: extern "system" fn(*mut Appearance12, u32, u32) -> *mut Appearance12 =
        unsafe { std::mem::transmute((base + rvas.fn_get_model_look_appearance) as usize) };
    let mut keys: Vec<Key> = Vec::new();
    for i in 0..128 {
        let mut key = Key::default();
        get_look(&mut key.k, number, i);
        if key.k.look_id == 0 || key.k.filed_hash != filed || keys.first().is_some_and(|f| f.k.look_id == key.k.look_id) {
            break;
        }
        keys.push(key);
    }
    if keys.is_empty() {
        return log("this model has no looks");
    }
    let index = match LAST.try_lock().ok().map(|g| *g) {
        Some((p, r, i)) if p == ped && r == record => (i + 1) % keys.len() as u32,
        _ => 0,
    };
    let now = Instant::now();
    if let Ok(mut job) = JOB.try_lock() {
        log(&format!("look {index} of {} for ped {ped:#x}", keys.len()));
        *job = Some(Job {
            ped,
            record,
            key: keys[index as usize],
            index,
            of: keys.len() as u32,
            t0: now,
            next_try: now + Duration::from_millis(750),
            next_ask: now,
            refused: 0,
            tried: false,
        });
        PENDING.store(true, Ordering::Relaxed);
    }
}

/// Asks for the look's files, then dresses the ped once they are in. `Some` when it is over.
fn step(base: u64, rvas: &RvaTable, job: &mut Job, now: Instant) -> Option<String> {
    if !trainer::is_entity_live_in_pool(base, rvas, rvas.ped_pool, job.ped)
        || trainer::safe_read::<u64>((job.ped + rvas.entity_model_info_off) as usize) != Some(job.record)
    {
        return Some("the ped is gone or changed model".into());
    }
    let zero = Align32Bytes([0; 32]);
    let key = &job.key.k as *const Appearance12;
    let loaded: extern "system" fn(*const Appearance12) -> u8 =
        unsafe { std::mem::transmute((base + rvas.fn_is_metaped_handle_loaded) as usize) };
    let resident = loaded(key) != 0;
    if !resident && now >= job.next_ask {
        // The position is read with an aligned load. A request the game takes answers with the key.
        let mut out = Align32Bytes([0; 32]);
        let pos = Align16Bytes([0; 16]);
        let request: extern "system" fn(*mut [u8; 32], *const Appearance12, u32, *const [u8; 16], *const [u8; 32], *const [u8; 32]) =
            unsafe { std::mem::transmute((base + rvas.fn_request_metaped_handle_stream) as usize) };
        request(&mut out.0, key, 0, &pos.0, &zero.0, &zero.0);
        // SAFETY: `Appearance12` is twelve plain bytes.
        let want: [u8; 12] = unsafe { std::mem::transmute(job.key.k) };
        if out.0[..12] == want {
            job.refused = 0;
        } else {
            job.refused += 1;
            if job.refused >= 3 {
                return Some("the game would not load the look's files".into());
            }
        }
        job.next_ask = now + Duration::from_secs(1);
    }
    if resident && !job.tried {
        job.next_try = now;
    }
    if now >= job.next_try {
        job.tried = true;
        let lookup: extern "system" fn(*const Appearance12) -> u64 =
            unsafe { std::mem::transmute((base + rvas.fn_lookup_outfit_record) as usize) };
        let record = lookup(key);
        if record > 0x10000
            && let Some(stamp) = trainer::safe_read::<u64>((record + rvas.outfit_record_token_off) as usize)
        {
            // Mode 2 is the whole look. It answers 0, changing nothing, while the look is not ready.
            let equip: extern "system" fn(u64, *const Appearance12, u8, u64, *const [u8; 32], *const [u8; 32]) -> u8 =
                unsafe { std::mem::transmute((base + rvas.fn_apply_metaped_outfit_direct) as usize) };
            if equip(job.ped, key, 2, stamp, &zero.0, &zero.0) != 0 {
                if let Ok(mut last) = LAST.try_lock() {
                    *last = (job.ped, job.record, job.index);
                }
                return Some(format!("look {} of {} is on", job.index, job.of));
            }
        }
        job.next_try = now + Duration::from_millis(250);
    }
    (now.duration_since(job.t0) >= Duration::from_secs(10)).then(|| "gave up after 10 s: the game did not take the look".into())
}

/// Called every game tick; does nothing while no look is being put on.
pub(super) fn tick() {
    if !PENDING.load(Ordering::Relaxed) {
        return;
    }
    let Some((base, rvas)) = HOOK_STATE.try_lock().ok().and_then(|g| g.as_ref().map(|h| (h.base, Arc::clone(&h.rvas)))) else {
        return;
    };
    let Ok(mut job) = JOB.try_lock() else { return };
    let over = match job.as_mut() {
        Some(j) => step(base, &rvas, j, Instant::now()),
        None => Some(String::new()),
    };
    if let Some(why) = over {
        if !why.is_empty() {
            log(&why);
        }
        *job = None;
        PENDING.store(false, Ordering::Relaxed);
    }
}
