//! ESP: markers over the peds and vehicles around the player, with their distance.
//!
//! The game tick takes a snapshot of positions and the camera a few times a second; the overlay
//! projects it. Positions come from the entity pools: listing entities through natives runs the
//! game's script reference pool dry (ScriptHook VI's finding), so this one stays on memory.

use super::*;
use std::sync::atomic::AtomicBool;

pub struct Mark {
    pub x: f32,
    pub y: f32,
    pub metres: f32,
    pub vehicle: bool,
}

#[derive(Clone, Copy)]
struct Snapshot {
    cam: ([f32; 3], [f32; 3], [f32; 3], [f32; 3]), // right, forward, up, position
    vfov: f32,
}

static ON: AtomicBool = AtomicBool::new(false);
static RADAR: AtomicBool = AtomicBool::new(false);
static DIRTY: AtomicBool = AtomicBool::new(false);
static SEEN: Mutex<Option<(Snapshot, Vec<([f32; 3], bool)>)>> = Mutex::new(None);

const RANGE_M: f32 = 120.0;

pub fn is_on() -> bool {
    ON.load(Ordering::Relaxed)
}

pub fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
    DIRTY.store(true, Ordering::Release);
    if !on && let Ok(mut seen) = SEEN.lock() {
        *seen = None;
    }
}

pub fn radar_on() -> bool {
    RADAR.load(Ordering::Relaxed)
}

pub fn set_radar(on: bool) {
    RADAR.store(on, Ordering::Relaxed);
    DIRTY.store(true, Ordering::Release);
}

/// ESP markers or the radar are showing: the snapshot is being taken.
pub fn active() -> bool {
    is_on() || radar_on()
}

/// True once after each new snapshot: the overlay redraws then.
pub fn take_dirty() -> bool {
    active() && DIRTY.swap(false, Ordering::AcqRel)
}

/// The snapshot seen from above, for the radar: each entity as metres to the camera's right
/// and ahead of it, and whether it is a vehicle.
pub fn radar_points() -> Vec<(f32, f32, bool)> {
    let Ok(seen) = SEEN.try_lock() else { return Vec::new() };
    let Some((snap, ref list)) = *seen else { return Vec::new() };
    let (right, fwd, _, cam) = snap.cam;
    // Flatten the camera's axes so looking up or down does not squash the radar.
    let flat = |v: [f32; 3]| {
        let len = v[0].hypot(v[1]).max(0.001);
        [v[0] / len, v[1] / len]
    };
    let (r, f) = (flat(right), flat(fwd));
    list.iter()
        .map(|&(pos, vehicle)| {
            let d = [pos[0] - cam[0], pos[1] - cam[1]];
            (d[0] * r[0] + d[1] * r[1], d[0] * f[0] + d[1] * f[1], vehicle)
        })
        .collect()
}

/// Called every game tick; samples about five times a second while ESP is on.
pub(super) fn tick(tick: u64) {
    if !active() || tick % 6 != 0 {
        return;
    }
    let Some((base, rvas)) = HOOK_STATE.try_lock().ok().and_then(|g| g.as_ref().map(|h| (h.base, Arc::clone(&h.rvas))))
    else {
        return;
    };
    let (Some(cam), Some(ped)) = (trainer::read_camera_mat34(base, &rvas), read_local_ped(base, &rvas)) else {
        return;
    };
    let Some((_, _, _, me)) = trainer::read_entity_basis_and_pos(ped, &rvas) else { return };
    let own_vehicle = read_current_vehicle(base, &rvas).unwrap_or(0);
    let mut marks = Vec::new();
    for (pool, vehicle, limit) in [(rvas.ped_pool, false, 24), (rvas.vehicle_pool, true, 16)] {
        for (_, ent) in trainer::find_nearby_entities_in_pool(base, &rvas, pool, me, RANGE_M, &[ped, own_vehicle], limit) {
            if let Some((_, _, _, pos)) = trainer::read_entity_basis_and_pos(ent, &rvas) {
                marks.push((pos, vehicle));
            }
        }
    }
    let snap = Snapshot { cam, vfov: read_live_camera_vfov_deg(base, &rvas) };
    if let Ok(mut seen) = SEEN.try_lock() {
        *seen = Some((snap, marks));
        DIRTY.store(true, Ordering::Release);
    }
}

/// The snapshot as screen positions for a `w` by `h` canvas, nearest last so it draws on top.
pub fn marks(w: f32, h: f32) -> Vec<Mark> {
    let Ok(seen) = SEEN.try_lock() else { return Vec::new() };
    let Some((snap, ref list)) = *seen else { return Vec::new() };
    let (right, fwd, up, cam) = snap.cam;
    let mut out: Vec<Mark> = list
        .iter()
        .filter_map(|&(pos, vehicle)| {
            // Aim at chest height for a ped, roof height for a vehicle.
            let at = [pos[0], pos[1], pos[2] + if vehicle { 0.8 } else { 0.3 }];
            let [x, y] = crate::coop::world_to_screen(at, cam, right, fwd, up, snap.vfov, w, h)?;
            let d = [pos[0] - cam[0], pos[1] - cam[1], pos[2] - cam[2]];
            Some(Mark { x, y, metres: (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt(), vehicle })
        })
        .collect();
    out.sort_by(|a, b| b.metres.total_cmp(&a.metres));
    out
}
