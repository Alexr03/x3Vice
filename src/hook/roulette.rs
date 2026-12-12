//! Chaos Roulette: every so often a random effect starts, runs for a while and is undone.
//!
//! Every effect is something x3Vice already does (a loop flag, a `MainThreadCmd`, a row of
//! `extras::EXTRAS`), switched on here and off again when its time is up. Each claims a channel
//! and no two running effects share one, so they never fight over the same thing. An effect is
//! not picked while the player has the same thing set from the menu, so stopping it puts back
//! the plain default and never the player's own choice.
//!
//! The idea of a timed roulette with one effect per channel is m0's; the code and the effect
//! list are ours.

use super::extras::{self, Extra, Kind};
use super::*;

pub(super) const FIRST: u16 = 250;

const ON: u16 = FIRST;
const PROFILE: u16 = FIRST + 1;
const HIDE_BANNER: u16 = FIRST + 7;

pub(super) const ROWS: &[Extra] = &[
    /* 0 */ Extra { label: "Chaos Roulette", desc: "Starts a random effect every so often and undoes it when its time is up.", kind: Kind::Toggle },
    /* 1 */ Extra { label: "Profile", desc: "How often effects come and how rough they are. Left and right change it.", kind: Kind::Pick(&["Calm", "Classic", "Wild"]) },
    /* 2 */ Extra { label: "Roll One Effect", desc: "Starts one random effect now.", kind: Kind::Action },
    /* 3 */ Extra { label: "Combo", desc: "Starts three random effects at once.", kind: Kind::Action },
    /* 4 */ Extra { label: "Refill Active Timers", desc: "Gives every running effect its full time again.", kind: Kind::Action },
    /* 5 */ Extra { label: "Clear Active Effects", desc: "Ends the running effects. The roulette keeps going.", kind: Kind::Action },
    /* 6 */ Extra { label: "Stop And Restore Everything", desc: "Turns the roulette off and undoes every running effect.", kind: Kind::Action },
    /* 7 */ Extra { label: "Hide Effect Banner", desc: "Keeps the effect's name and timer off the screen.", kind: Kind::Toggle },
];

/// Seconds between rolls, how many effects may run at once, and whether the rough ones are in,
/// by the index of the Profile row's name.
const PROFILES: [(u64, usize, bool); 3] = [(45, 1, false), (25, 3, true), (12, 4, true)];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Channel {
    Time,
    Gravity,
    Feet,
    Weapons,
    Sky,
    Crowd,
    Traffic,
    Police,
    Vehicle,
    Camera,
    Screen,
    Body,
    Sea,
    Weather,
    /// Things that happen once: one at a time, so each has the banner to itself.
    Burst,
}

#[derive(Clone, Copy)]
enum How {
    /// A bit of `LOOP_MASK`, set again every tick (the menu rewrites the whole mask).
    Loop(u64),
    /// The same in `LOOP_MASK_EX`.
    LoopEx(u64),
    /// A row of `EXTRAS` applied every tick and turned off at the end.
    Held(u16),
    /// A row of `EXTRAS` turned on at the start and off at the end.
    Switch(u16),
    /// A row of `EXTRAS` run at the start and another run at the end.
    Pair(u16, u16),
    /// A command at the start and the one that undoes it.
    Cmd(MainThreadCmd, MainThreadCmd),
    /// A command with nothing to undo.
    Once(MainThreadCmd),
    /// Another weather, locked; the one before comes back unlocked.
    Weather,
}

struct Effect {
    name: &'static str,
    channel: Channel,
    secs: u64,
    /// Too rough for the Calm profile.
    rough: bool,
    how: How,
}

const fn fx(name: &'static str, channel: Channel, secs: u64, rough: bool, how: How) -> Effect {
    Effect { name, channel, secs, rough, how }
}

use Channel as C;
use MainThreadCmd as Cmd;

const EFFECTS: &[Effect] = &[
    fx("Low Gravity", C::Gravity, 30, false, How::Cmd(Cmd::SetWorldGravity(0.25), Cmd::SetWorldGravity(1.0))),
    fx("Slow Motion", C::Time, 20, false, How::Cmd(Cmd::SetTimeScale(0.5), Cmd::SetTimeScale(1.0))),
    fx("Fast Forward", C::Time, 20, false, How::Cmd(Cmd::SetTimeScale(1.6), Cmd::SetTimeScale(1.0))),
    fx("Time Moves When You Move", C::Time, 30, false, How::Held(42)),
    fx("Drunk Walk", C::Feet, 30, false, How::Loop(LOOP_DRUNK_MODE)),
    fx("Super Jump", C::Feet, 30, false, How::Loop(LOOP_SUPER_JUMP)),
    fx("Explosive Bullets", C::Weapons, 30, true, How::Loop(LOOP_EXPLOSIVE_AMMO)),
    fx("Explosive Punches", C::Weapons, 30, true, How::Loop(LOOP_EXPLOSIVE_MELEE)),
    fx("Meteor Shower", C::Sky, 20, true, How::Loop(LOOP_METEOR_SHOWER)),
    fx("Black Hole", C::Sky, 20, true, How::Loop(LOOP_BLACK_HOLE)),
    fx("Riot", C::Crowd, 30, true, How::Loop(LOOP_PED_RIOT)),
    fx("Everyone Flees", C::Crowd, 25, false, How::Held(9)),
    fx("Everyone Surrenders", C::Crowd, 10, false, How::Once(Cmd::MakeNearbyPedsSurrender { radius: 45.0 })),
    fx("Floating Traffic", C::Traffic, 20, false, How::Loop(LOOP_ANTI_GRAV_TRAFFIC)),
    fx("Traffic Mayhem", C::Traffic, 25, true, How::LoopEx(LOOP_EX_MAYHEM_TRAFFIC)),
    fx("Rush Hour", C::Traffic, 40, false, How::Cmd(Cmd::SetVehDensity(3.0), Cmd::SetVehDensity(1.0))),
    fx("Cars Take Off", C::Burst, 6, false, How::Once(Cmd::LaunchNearbyVehicles { radius: 55.0, upward: 18.0 })),
    fx("Shockwave", C::Burst, 6, false, How::Once(Cmd::ForcePushShockwave { radius: 40.0, strength: 30.0 })),
    fx("Fireworks", C::Burst, 8, false, How::Once(Cmd::LaunchFireworkShow)),
    fx("Trip Over", C::Burst, 6, true, How::Once(Cmd::ForcePlayerRagdoll)),
    fx("Three Stars", C::Police, 30, true, How::Cmd(Cmd::SetWantedLevel(3), Cmd::SetWantedLevel(0))),
    fx("Jumping Car", C::Vehicle, 20, false, How::Loop(LOOP_JUMP_AROUND)),
    fx("Burst Tyres", C::Vehicle, 20, true, How::Pair(6, 7)),
    fx("Camera Shake", C::Camera, 20, false, How::Switch(15)),
    fx("Wide Lens", C::Camera, 25, false, How::Cmd(Cmd::SetCameraFov(100.0), Cmd::SetCameraFov(0.0))),
    fx("Night Vision", C::Screen, 20, false, How::Cmd(Cmd::SetNativeVisionFx { kind: 0, enable: true }, Cmd::SetNativeVisionFx { kind: 0, enable: false })),
    fx("Tiny", C::Body, 30, false, How::Cmd(Cmd::SetPlayerScale(0.5), Cmd::SetPlayerScale(1.0))),
    fx("Giant", C::Body, 30, false, How::Cmd(Cmd::SetPlayerScale(2.0), Cmd::SetPlayerScale(1.0))),
    fx("Rough Sea", C::Sea, 40, false, How::Cmd(Cmd::SetWaterSeaState(10), Cmd::SetWaterSeaState(-1))),
    fx("Sudden Weather", C::Weather, 40, false, How::Weather),
];

struct Run {
    effect: usize,
    started: Instant,
    ends: Instant,
    /// What ends it, when that is only known at the start.
    undo: Option<MainThreadCmd>,
}

/// What is running and when the next roll is due. No game calls in here.
struct Wheel {
    runs: Vec<Run>,
    next_roll: Option<Instant>,
    rng: u64,
    last: Option<usize>,
    /// Names of effects started since `take_notices`.
    notices: Vec<&'static str>,
}

impl Wheel {
    const fn new() -> Self {
        Wheel { runs: Vec::new(), next_roll: None, rng: 0, last: None, notices: Vec::new() }
    }

    /// Whether nothing running holds this effect's channel.
    fn free(&self, effect: usize) -> bool {
        self.runs.iter().all(|r| EFFECTS[r.effect].channel != EFFECTS[effect].channel)
    }

    /// Starts the clock of an effect; `false` when its channel is taken.
    fn add(&mut self, effect: usize, now: Instant, undo: Option<MainThreadCmd>) -> bool {
        if !self.free(effect) {
            return false;
        }
        self.runs.push(Run { effect, started: now, ends: now + Duration::from_secs(EFFECTS[effect].secs), undo });
        self.last = Some(effect);
        if self.notices.len() < 8 {
            self.notices.push(EFFECTS[effect].name);
        }
        true
    }

    /// Takes out the runs whose time is up.
    fn take_expired(&mut self, now: Instant) -> Vec<Run> {
        let (done, live) = std::mem::take(&mut self.runs).into_iter().partition(|r| now >= r.ends);
        self.runs = live;
        done
    }

    fn refill(&mut self, now: Instant) {
        for r in &mut self.runs {
            (r.started, r.ends) = (now, now + Duration::from_secs(EFFECTS[r.effect].secs));
        }
    }

    /// Name and the fraction of its time left, oldest first.
    fn list(&self, now: Instant) -> Vec<(String, f32)> {
        self.runs
            .iter()
            .map(|r| {
                let whole = r.ends.duration_since(r.started).as_secs_f32().max(0.001);
                (EFFECTS[r.effect].name.to_owned(), (r.ends.saturating_duration_since(now).as_secs_f32() / whole).clamp(0.0, 1.0))
            })
            .collect()
    }

    /// Xorshift, seeded from the clock the first time.
    fn random(&mut self) -> u64 {
        if self.rng == 0 {
            self.rng = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64) | 1;
        }
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }
}

static WHEEL: Mutex<Wheel> = Mutex::new(Wheel::new());
/// Whether anything is running, so the tick can return without the lock.
static RUNNING: AtomicBool = AtomicBool::new(false);

fn wheel() -> std::sync::MutexGuard<'static, Wheel> {
    WHEEL.lock().unwrap_or_else(|e| e.into_inner())
}

/// The newest running effect's name and the fraction of its time left, for a banner. `None`
/// when nothing runs or the banner is hidden.
#[allow(dead_code)] // called from outside once `mod roulette` is public
pub fn banner() -> Option<(String, f32)> {
    if !RUNNING.load(Ordering::Relaxed) || extras::is_on(HIDE_BANNER) {
        return None;
    }
    wheel().list(Instant::now()).pop()
}

/// Every running effect's name and the fraction of its time left, oldest first.
#[allow(dead_code)] // called from outside once `mod roulette` is public
pub fn active() -> Vec<(String, f32)> {
    if !RUNNING.load(Ordering::Relaxed) {
        return Vec::new();
    }
    wheel().list(Instant::now())
}

/// Names of the effects started since the last call, for a toast each.
#[allow(dead_code)] // called from outside once `mod roulette` is public
pub fn take_notices() -> Vec<&'static str> {
    if !RUNNING.load(Ordering::Relaxed) {
        return Vec::new();
    }
    std::mem::take(&mut wheel().notices)
}

fn profile() -> (u64, usize, bool) {
    PROFILES[extras::picked(PROFILE).map_or(1, |(n, _)| n).min(PROFILES.len() - 1)]
}

/// The weather the game is on and how many there are, when it is not locked and can be put back.
fn weather_now(base: u64, rvas: &RvaTable) -> Option<(i32, i32)> {
    if rvas.weather_struct == 0 || rvas.fn_force_weather == 0 {
        return None;
    }
    let wb = base + rvas.weather_struct;
    let count = trainer::safe_read::<u32>(wb as usize).filter(|c| (2..=512).contains(c))? as i32;
    let locked = trainer::safe_read::<u8>((wb + rvas.weather_force_lock) as usize)?;
    let now = trainer::safe_read::<i32>((wb + rvas.weather_next_type) as usize)?;
    (locked == 0 && (0..count).contains(&now)).then_some((now, count))
}

/// Whether the effect cannot run now: the player has the same thing set from the menu (ending
/// the effect would take it from them), or it needs a vehicle and there is none.
fn busy(base: u64, rvas: &RvaTable, how: How) -> bool {
    let loops = LOOP_MASK.load(Ordering::Relaxed);
    let ex = LOOP_MASK_EX.load(Ordering::Relaxed);
    let changed = |bits: &AtomicU32, normal: f32| f32::from_bits(bits.load(Ordering::Relaxed)) != normal;
    let own_time = extras::is_on(42) || changed(&TIME_SCALE_TARGET_BITS, 1.0);
    let in_car = || read_current_vehicle(base, rvas).is_some();
    match how {
        How::Loop(bit) => loops & bit != 0 || (bit == LOOP_JUMP_AROUND && !in_car()),
        How::LoopEx(bit) => ex & bit != 0,
        How::Held(42) => own_time,
        How::Held(id) | How::Switch(id) => extras::is_on(id),
        How::Pair(..) => !in_car(),
        How::Once(_) => false,
        How::Weather => weather_now(base, rvas).is_none(),
        How::Cmd(start, _) => match start {
            Cmd::SetTimeScale(_) => own_time,
            Cmd::SetVehDensity(_) => changed(&VEH_DENSITY_BITS, 1.0) || ex & LOOP_EX_DISABLE_TRAFFIC != 0,
            Cmd::SetPlayerScale(_) => changed(&PLAYER_SCALE_BITS, 1.0) || IS_ANIMAL_PLAYER.load(Ordering::Relaxed),
            Cmd::SetCameraFov(_) => {
                changed(&CAM_FOV_OVERRIDE_BITS, 0.0)
                    || ex & (LOOP_EX_FIRST_PERSON | LOOP_EX_DETACHED_CAM) != 0
                    || loops & LOOP_FREECAM_NOCLIP != 0
            }
            Cmd::SetWaterSeaState(_) => WATER_SEA_STATE.load(Ordering::Relaxed) >= 0,
            Cmd::SetWantedLevel(_) => loops & LOOP_NEVER_WANTED != 0 || ex & LOOP_EX_SIX_STAR_LOCK != 0 || extras::is_on(41),
            _ => false,
        },
    }
}

/// Starts up to `count` random effects that can run now. Commands queued here run later in
/// this same tick.
fn roll(base: u64, rvas: &RvaTable, w: &mut Wheel, count: usize) {
    let Some((_, me)) = extras::player(base, rvas) else { return };
    if extras::is(0x18AFB44582A4E077 /* ENTITY::IS_ENTITY_DEAD */, me) {
        return;
    }
    let rough = profile().2;
    let now = Instant::now();
    for _ in 0..count {
        let open: Vec<usize> = (0..EFFECTS.len())
            .filter(|&i| (rough || !EFFECTS[i].rough) && w.last != Some(i) && w.free(i) && !busy(base, rvas, EFFECTS[i].how))
            .collect();
        if open.is_empty() {
            return;
        }
        let i = open[(w.random() % open.len() as u64) as usize];
        let mut undo = None;
        match EFFECTS[i].how {
            // Held from this tick on, by `hold`.
            How::Loop(_) | How::LoopEx(_) | How::Held(_) => {}
            How::Switch(id) | How::Pair(id, _) => extras::apply(base, rvas, id, true),
            How::Cmd(cmd, _) | How::Once(cmd) => {
                enqueue(cmd);
            }
            How::Weather => {
                let Some((before, kinds)) = weather_now(base, rvas) else { continue };
                let next = (before + 1 + (w.random() % (kinds as u64 - 1)) as i32) % kinds;
                enqueue(Cmd::ForceWeather { prev: next, next, interp: 0.0, lock: true });
                undo = Some(Cmd::ForceWeather { prev: before, next: before, interp: 0.0, lock: false });
            }
        }
        w.add(i, now, undo);
    }
    RUNNING.store(!w.runs.is_empty(), Ordering::Relaxed);
}

/// Keeps a running effect on for this tick.
fn hold(base: u64, rvas: &RvaTable, how: How) {
    match how {
        How::Loop(bit) => {
            LOOP_MASK.fetch_or(bit, Ordering::Release);
        }
        How::LoopEx(bit) => {
            LOOP_MASK_EX.fetch_or(bit, Ordering::Release);
        }
        How::Held(id) => extras::apply(base, rvas, id, true),
        _ => {}
    }
}

fn stop(base: u64, rvas: &RvaTable, run: &Run) {
    match EFFECTS[run.effect].how {
        How::Loop(bit) => {
            LOOP_MASK.fetch_and(!bit, Ordering::Release);
        }
        How::LoopEx(bit) => {
            LOOP_MASK_EX.fetch_and(!bit, Ordering::Release);
        }
        How::Held(id) | How::Switch(id) => extras::apply(base, rvas, id, false),
        How::Pair(_, end) => extras::apply(base, rvas, end, true),
        How::Cmd(_, undo) => {
            enqueue(undo);
        }
        How::Once(_) => {}
        How::Weather => {
            if let Some(undo) = run.undo {
                enqueue(undo);
            }
        }
    }
}

fn stop_all(base: u64, rvas: &RvaTable, w: &mut Wheel) {
    for run in std::mem::take(&mut w.runs) {
        stop(base, rvas, &run);
    }
    RUNNING.store(false, Ordering::Relaxed);
}

pub(super) fn apply(base: u64, rvas: &RvaTable, row: u16, on: bool) {
    let mut w = wheel();
    match row {
        0 if on => w.next_roll = None, // the tick rolls the first one at once
        0 | 5 => stop_all(base, rvas, &mut w),
        1 => w.next_roll = Some(Instant::now() + Duration::from_secs(profile().0)),
        2 => roll(base, rvas, &mut w, 1),
        3 => roll(base, rvas, &mut w, 3),
        4 => w.refill(Instant::now()),
        6 => {
            extras::set_on(ON, false);
            stop_all(base, rvas, &mut w);
        }
        _ => {}
    }
}

/// Whether a roll should wait: the screen is faded or the character is being switched.
fn held_up() -> bool {
    [
        0xAD6886E212DF34E0, /* STREAMING::IS_PLAYER_SWITCH_IN_PROGRESS */
        0x20D007B80AB8D37F, /* CAM::IS_SCREEN_FADED_OUT */
        0x184772FFFD0C6410, /* CAM::IS_SCREEN_FADING_OUT */
    ]
    .into_iter()
    .any(|hash| natives::call(hash, &[]).is_some_and(natives::ret_bool))
}

pub(super) fn tick(base: u64, rvas: &RvaTable, tick: u64) {
    let on = extras::is_on(ON);
    if !on && !RUNNING.load(Ordering::Relaxed) {
        return;
    }
    let Some((_, me)) = extras::player(base, rvas) else { return };
    let mut w = wheel();
    let now = Instant::now();
    if tick % 10 == 0 && extras::is(0x18AFB44582A4E077 /* ENTITY::IS_ENTITY_DEAD */, me) {
        stop_all(base, rvas, &mut w);
        w.next_roll = Some(now + Duration::from_secs(10));
        return;
    }
    for run in w.take_expired(now) {
        stop(base, rvas, &run);
    }
    for run in &w.runs {
        hold(base, rvas, EFFECTS[run.effect].how);
    }
    if on && w.next_roll.is_none_or(|due| now >= due) {
        let (every, most, _) = profile();
        if held_up() {
            w.next_roll = Some(now + Duration::from_secs(2));
        } else {
            if w.runs.len() < most {
                roll(base, rvas, &mut w, 1);
            }
            w.next_roll = Some(now + Duration::from_secs(every));
        }
    }
    RUNNING.store(!w.runs.is_empty(), Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_effect_per_channel() {
        let mut w = Wheel::new();
        let now = Instant::now();
        for i in 0..EFFECTS.len() {
            w.add(i, now, None);
        }
        for (n, a) in w.runs.iter().enumerate() {
            for b in &w.runs[n + 1..] {
                assert_ne!(EFFECTS[a.effect].channel, EFFECTS[b.effect].channel);
            }
        }
        // The first effect of every channel got in, and nothing else.
        let mut channels: Vec<Channel> = Vec::new();
        for e in EFFECTS {
            if !channels.contains(&e.channel) {
                channels.push(e.channel);
            }
        }
        assert_eq!(w.runs.len(), channels.len());
        assert!(!w.add(0, now, None));
    }

    #[test]
    fn an_effect_ends_when_its_time_is_up() {
        let mut w = Wheel::new();
        let now = Instant::now();
        assert!(w.add(0, now, None));
        let secs = EFFECTS[0].secs;
        assert!(w.take_expired(now + Duration::from_secs(secs - 1)).is_empty());
        let half = w.list(now + Duration::from_secs(secs / 2))[0].1;
        assert!((half - 0.5).abs() < 0.05, "{half}");
        w.refill(now + Duration::from_secs(secs - 1));
        assert!(w.take_expired(now + Duration::from_secs(secs)).is_empty());
        let done = w.take_expired(now + Duration::from_secs(2 * secs - 1));
        assert_eq!(done.len(), 1);
        assert!(w.runs.is_empty() && w.free(0));
    }

    #[test]
    fn the_tables_are_sound() {
        assert!((20..=30).contains(&EFFECTS.len()));
        assert!(ROWS.len() <= 30);
        for row in ROWS {
            assert!(row.desc.len() < 90 && !row.desc.contains('!'), "{}", row.label);
        }
        for (n, e) in EFFECTS.iter().enumerate() {
            assert!(e.secs >= 5, "{}", e.name);
            assert!(EFFECTS[n + 1..].iter().all(|o| o.name != e.name), "{}", e.name);
        }
        // Calm has something to roll on most channels.
        assert!(EFFECTS.iter().filter(|e| !e.rough).count() >= 15);
    }
}
