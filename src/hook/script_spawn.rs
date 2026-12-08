//! EXPERIMENTAL, off by default, never run in the game: a ped created by the game's own script
//! wrapper instead of the internal ped factory.
//!
//! The entity-creation natives return a task and need a task type of the calling script
//! program, so a mod cannot call them. Script module `native` has a wrapper that passes a valid
//! type itself; this calls that wrapper inside the main story script's VM context, pins the task
//! it returns, and watches the task on later ticks until it holds the new ped.
//!
//! Every fact below is from ScriptHook VI (`Projects/_ext_mods/scripthook-vi`, GPL-3.0: read
//! for facts, no code taken). Each step is written to `x3viceStuff/script_spawn.log` before it
//! is made, so a crash names the step. Nothing here is guarded against a fault.

use super::*;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

// ===== Build-specific constants: Xbox build 1.0.2.1 (PE timestamp 1794606036) ONLY =====
// "SHVI" = Projects/_ext_mods/scripthook-vi. "dump" = read from our game_scarlett_master.exe.

/// The build gate: this build's values of four `rvas.json` keys (config/rvas.json
/// `main_tick_callsite`, `scr_gc_scope_enter`, `scr_gc_scope_exit`, `scr_vm_invoke_method`).
/// The scope pair is also what SHVI names for this build as the script-heap enter and leave
/// functions (src/games/gta6/gta6_profile.cpp:891), so `story_script_scope` entering domain 2
/// is SHVI's "call under script heap 2" (docs/TRAINER.md:295, 338).
const BUILD_MAIN_TICK_CALLSITE: u64 = 0x0B0_C9BD;
const BUILD_SCOPE_ENTER: u64 = 0x64_4B10;
const BUILD_SCOPE_EXIT: u64 = 0x64_4920;
/// `scr_vm_invoke_method`. In this build it saves the thread's state byte (+0x10), sets it to 1
/// (running), calls virtual slot 17 and puts the byte back (dump, 0x51860..0x51899). SHVI has
/// to set that byte by hand before its call (gta6_profile.cpp:871-873, TRAINER.md:287).
const BUILD_VM_INVOKE: u64 = 0x5_1860;
/// Name hash of script module `native` (SHVI samples/trainer/trainer.hpp:921, TRAINER.md:282).
pub(super) const NATIVE_PROGRAM: u32 = 0x4839_1B87;
/// Where a program keeps its own name hash, u32 (SHVI src/games/gta6/vi_script.h:524).
const PROGRAM_NAME_HASH_AT: u64 = 0x10;
/// Code offset of the ped wrapper in that program (trainer.hpp:921, TRAINER.md:282).
pub(super) const PED_WRAPPER_PC: u32 = 0x1_8247;
/// Its argument cells, returning one (trainer.hpp:916 and 1105-1113; gta6_profile.cpp:2170).
const PED_WRAPPER_ARGS: usize = 13;
/// Engine helper `pin(holder[4], object)`: a strong handle (table 2) owned by the current
/// script instance (gta6_profile.cpp:987-996, TRAINER.md:320-322).
const RVA_PIN: u64 = 0x381_A110;
/// Engine helper `unpin(holder)` (same lines).
const RVA_UNPIN: u64 = 0x205_D410;
/// Engine check `owner(out u32)`: the script instance that may own a new entity, 0 = none, and
/// the creation would be refused (gta6_profile.cpp:1498-1503, TRAINER.md:335-337).
const RVA_OWNER: u64 = 0x4F6_1E80;
/// The first two bytes of those three functions, each after a 0xCC pad byte (dump).
const FN_STARTS: [(u64, [u8; 2]); 3] = [(RVA_PIN, [0x41, 0x57]), (RVA_UNPIN, [0x41, 0x57]), (RVA_OWNER, [0x56, 0x57])];
/// A pinned holder's handle has table 2 in its low four bits (gta6_profile.cpp:2288).
const PIN_TABLE: u32 = 2;
/// The task's status byte: bits 16..24 of the word at +0x10 (trainer.hpp:1140).
const TASK_STATUS_AT: u64 = 0x12;
/// Status of a finished task; 3 is seen while it runs (TRAINER.md:334, trainer.hpp:1133).
const TASK_DONE: u8 = 5;
/// The 16-byte entity reference of a finished task (TRAINER.md:334 and 412, trainer.hpp:1000).
const TASK_RESULT_AT: u64 = 0x28;
// ===== end of build-specific constants =====

/// How long a task is watched (it completes in about 200 ms, TRAINER.md:334).
pub(super) const WATCH: Duration = Duration::from_secs(3);

/// The 16 bytes the pin helper fills: handle, instance id, registration, second handle.
#[repr(C, align(16))]
struct Holder([u32; 4]);

/// What to do with what a finished task gives, natives only.
#[derive(Clone, Copy)]
pub(super) enum After {
    Nothing,
    /// A vehicle: put the player in the driver's seat, and delete the last one made this way.
    Vehicle { warp: bool, keep_prev: bool },
    /// An item: make it the weapon in hand.
    Equip(u32),
    /// A ped with a job: what the internal spawn does after creating one.
    Ped { hash64: u64, role: u8, weapon: u32, invincible: bool, add_to_spooner: bool },
}

/// The last vehicle the script route made, as its two handle cells.
static LAST_VEHICLE: Mutex<[u64; 2]> = Mutex::new([0, 0]);
/// Counts requests that got as far as a task: how [`run`] knows it started one.
static STARTED: AtomicU32 = AtomicU32::new(0);

pub(super) struct Job {
    after: After,
    what: &'static str,
    /// The finished task holds an entity; otherwise it is only kept alive for `hold`.
    entity: bool,
    hold: Duration,
    task: u64,
    /// Boxed so its address never moves while the engine may hold it.
    holder: Box<Holder>,
    pinned: bool,
    since: Instant,
    last: Option<u8>,
}

static JOB: Mutex<Option<Job>> = Mutex::new(None);
static PENDING: AtomicBool = AtomicBool::new(false);

/// One line, appended and on disk before this returns (the file is opened per line, unbuffered).
pub(super) fn log(line: &str) {
    use std::io::Write;
    let path = crate::config::resolve_stuff_dir().join("script_spawn.log");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let _ = writeln!(f, "{secs} {line}");
        let _ = f.flush();
    }
}

/// `Err(why)` unless this is the one build the constants above are for.
fn gate(base: u64, rvas: &RvaTable) -> Result<(), String> {
    if rvas.main_tick_callsite != BUILD_MAIN_TICK_CALLSITE
        || rvas.fn_scr_gc_scope_enter != BUILD_SCOPE_ENTER
        || rvas.fn_scr_gc_scope_exit != BUILD_SCOPE_EXIT
        || rvas.fn_scr_vm_invoke_method != BUILD_VM_INVOKE
    {
        return Err("the address table is not build 1.0.2.1's".into());
    }
    if rvas.scr_thread_program_ptr == 0 || rvas.scr_prog_imports_cnt == 0 || rvas.scr_prog_imports_ptr == 0 {
        return Err("the script program offsets are missing from the address table".into());
    }
    for (rva, first) in FN_STARTS {
        if trainer::safe_read::<[u8; 3]>((base + rva - 1) as usize) != Some([0xCC, first[0], first[1]]) {
            return Err(format!("no function starts at {rva:#x}"));
        }
    }
    Ok(())
}

/// Module `native`, from the story program's imports (24-byte entries: program +0, name hash +8).
fn native_program(rvas: &RvaTable, story_thread: u64, reader: &mut trainer::FastSafeReader) -> Option<u64> {
    let story = reader.read::<u64>((story_thread + rvas.scr_thread_program_ptr) as usize).filter(|p| *p > 0x10000)?;
    let count = reader.read::<u32>((story + rvas.scr_prog_imports_cnt) as usize)?.min(256);
    let imports = reader.read::<u64>((story + rvas.scr_prog_imports_ptr) as usize).filter(|p| *p > 0x10000)?;
    (0..u64::from(count)).map(|i| imports + i * 0x18).find_map(|entry| {
        let prog = reader.read::<u64>(entry as usize).filter(|p| *p > 0x10000)?;
        // Both the import entry and the program itself must carry the name.
        (reader.read::<u32>((entry + 8) as usize)? == NATIVE_PROGRAM
            && reader.read::<u32>((prog + PROGRAM_NAME_HASH_AT) as usize)? == NATIVE_PROGRAM)
            .then_some(prog)
    })
}

/// The wrapper's cells: model (the whole 64-bit key), position (x and y packed, then z),
/// heading, three flags, two cells, an int, a flag, two cells. The third flag and the flag after
/// the int are 1, as a shipped script passes them; the rest stay 0 (trainer.hpp:1105-1111).
fn wrapper_args(model: u64, at: [f32; 3], heading: f32) -> [u64; PED_WRAPPER_ARGS] {
    let mut a = [0u64; PED_WRAPPER_ARGS];
    a[0] = model;
    a[1] = u64::from(at[0].to_bits()) | u64::from(at[1].to_bits()) << 32;
    a[2] = u64::from(at[2].to_bits());
    a[3] = u64::from(heading.to_bits());
    a[6] = 1;
    a[10] = 1;
    a
}

fn task_state(task: u64) -> (Option<u8>, [u64; 2]) {
    (
        trainer::safe_read::<u8>((task + TASK_STATUS_AT) as usize),
        trainer::safe_read::<[u64; 2]>((task + TASK_RESULT_AT) as usize).unwrap_or([0, 0]),
    )
}

/// One call of a script function of module `native` that returns a task.
pub(super) struct Request<'a> {
    pub what: &'static str,
    /// Code offset of the function in the program.
    pub pc: u32,
    pub argv: &'a [u64],
    /// It creates an entity: a script instance must be able to own one, and the finished task
    /// holds it. Otherwise the task is only pinned for `hold`.
    pub entity: bool,
    pub hold: Duration,
    pub after: After,
}

/// The start of every request: the title line, the build gate, and the one job slot (free).
pub(super) fn begin(base: u64, rvas: &RvaTable, title: &str) -> Option<std::sync::MutexGuard<'static, Option<Job>>> {
    log(&format!("--- {title}"));
    if let Err(why) = gate(base, rvas) {
        log(&format!("stopped: {why}"));
        return None;
    }
    let job = JOB.try_lock().ok()?;
    if job.is_some() {
        log("stopped: the last request is still being watched");
        return None;
    }
    Some(job)
}

/// Module `native` of the running story script, logged.
pub(super) fn find_native(base: u64, rvas: &RvaTable) -> Option<u64> {
    let mut reader = trainer::FastSafeReader::new();
    let Some(thread) = find_main_story_script_thread(base, rvas, &mut reader) else {
        log("stopped: the main story script is not running");
        return None;
    };
    let Some(prog) = native_program(rvas, thread, &mut reader) else {
        log("stopped: program 0x48391B87 (native) is not among the story program's imports");
        return None;
    };
    log(&format!("story thread {thread:#x}, native program {prog:#x}"));
    Some(prog)
}

/// The menu action, on the game tick: makes the request and leaves a job for [`tick`].
pub(super) fn start(base: u64, rvas: &RvaTable) {
    spawn_ped(base, rvas, 0, After::Nothing);
}

/// A ped of `model` (0: a copy of the nearest ped, else of the player) 3 m ahead. `false` when
/// no request was made, so the caller can use another way.
pub(super) fn spawn_ped(base: u64, rvas: &RvaTable, wanted: u64, after: After) -> bool {
    let before = STARTED.load(Ordering::Relaxed);
    spawn_ped_inner(base, rvas, wanted, after);
    STARTED.load(Ordering::Relaxed) != before
}

fn spawn_ped_inner(base: u64, rvas: &RvaTable, wanted: u64, after: After) {
    let Some(mut job) = begin(base, rvas, "Spawn Ped (Script Route)") else { return };
    let Some(me) = read_local_ped(base, rvas) else { return log("stopped: no player ped") };
    let (Some((_, fwd, _, pos)), Some(me_h)) =
        (trainer::read_entity_basis_and_pos(me, rvas), get_entity_script_handle(base, rvas, me))
    else {
        return log("stopped: the player's position or handle could not be read");
    };
    let Some(heading) = natives::call(0x91D0AAF83DCF226A /* ENTITY::GET_ENTITY_HEADING */, &[Arg::H(me_h.0)]) else {
        return log("stopped: GET_ENTITY_HEADING failed");
    };
    let near = if wanted != 0 { wanted } else { extras::nearest_ped(base, rvas).map_or(0, read_entity_model_hash64) };
    let model = if near != 0 { near } else { read_entity_model_hash64(me) };
    if model == 0 {
        return log("stopped: no model key could be read");
    }
    let at = [pos[0] + fwd[0] * 3.0, pos[1] + fwd[1] * 3.0, pos[2]];
    let argv = wrapper_args(model, at, natives::ret_f32(heading));
    log(&format!(
        "model {model:#018x} ({}), at {:.1} {:.1} {:.1}, cells {argv:x?}",
        if wanted != 0 { "chosen" } else if near != 0 { "nearest ped" } else { "player" },
        at[0],
        at[1],
        at[2]
    ));

    let Some(prog) = find_native(base, rvas) else { return };
    run(base, rvas, &mut job, prog, &Request { what: "ped", pc: PED_WRAPPER_PC, argv: &argv, entity: true, hold: WATCH * 3, after });
}

/// Calls the function inside the story script's scope, pins the task it returns and leaves it
/// in `job` for [`tick`]. `job` is the free slot [`begin`] returned.
pub(super) fn run(base: u64, rvas: &RvaTable, job: &mut Option<Job>, prog: u64, req: &Request) -> bool {
    let before = STARTED.load(Ordering::Relaxed);
    run_inner(base, rvas, job, prog, req);
    STARTED.load(Ordering::Relaxed) != before
}

fn run_inner(base: u64, rvas: &RvaTable, job: &mut Option<Job>, prog: u64, req: &Request) {
    log("entering the story script scope");
    let Some(scope) = story_script_scope(base, rvas) else {
        return log("stopped: the story script scope could not be entered");
    };
    let vm = u64::from_le_bytes(scope.vm_ctx.0[0x18..0x20].try_into().unwrap_or([0; 8]));
    if vm <= 0x10000 {
        return log("stopped: no VM pointer in the scope");
    }

    log(&format!("vm {vm:#x}"));
    if req.entity {
        log("asking the engine which script instance would own the entity");
        // SAFETY: `gate` saw a function start at this fixed address of the one build it accepts;
        // it takes one pointer and writes a u32 through it (SHVI gta6_profile.cpp:1502).
        let owner_of: extern "system" fn(*mut u32) -> u8 = unsafe { std::mem::transmute((base + RVA_OWNER) as usize) };
        let mut owner = 0u32;
        owner_of(&mut owner);
        if owner == 0 {
            return log("stopped: owner instance 0, no script instance here may own an entity (nothing was called)");
        }
        log(&format!("owner instance {owner}"));
    }

    log(&format!("calling the {} function at {:#x} with cells {:x?}", req.what, req.pc, req.argv));
    let desc = ScrFnDesc16 { fn_pc: req.pc, flags: 0, prog_ptr: prog };
    // SAFETY: `gate` matched this address to the build whose function it is; same signature
    // as the mission launcher's call, which runs the same way inside this scope.
    let invoke: extern "system" fn(*mut std::ffi::c_void, *const ScrFnDesc16, u32, *const u64, *mut u64, u32) =
        unsafe { std::mem::transmute((base + rvas.fn_scr_vm_invoke_method) as usize) };
    let mut task = 0u64;
    invoke(vm as *mut std::ffi::c_void, &desc, req.argv.len() as u32, req.argv.as_ptr(), &mut task, 1);
    log(&format!("the function returned {task:#x}"));
    // A call that did not run hands the first argument back (TRAINER.md:287).
    if task <= 0x10000 || Some(&task) == req.argv.first() {
        return log("stopped: no task came back");
    }
    let (status, made) = task_state(task);
    log(&format!("task {task:#x} status {status:?} entity {:#x}:{:#x}", made[0], made[1]));
    if status.is_none() {
        return log("stopped: the task cannot be read");
    }
    STARTED.fetch_add(1, Ordering::Relaxed);
    if status == Some(TASK_DONE) && !req.entity {
        // For an item this is the engine's refusal (SHVI trainer.hpp:700); pinned all the same, as there.
        log("the task came back already complete (status 5): refused at once, or done within the call");
    } else if status == Some(TASK_DONE) {
        return if made == [0, 0] {
            log("REFUSED at once: the task is complete with no entity (owner, model or pool); choose it again to retry")
        } else {
            report(base, rvas, made, req.after)
        };
    }

    log("pinning the task");
    let mut holder = Box::new(Holder([0; 4]));
    // SAFETY: `gate` saw a function start at this fixed address; (holder[4], object), called
    // with a script instance current, as the engine and SHVI call it (gta6_profile.cpp:1016).
    let pin: extern "system" fn(*mut u32, u64) -> u8 = unsafe { std::mem::transmute((base + RVA_PIN) as usize) };
    pin(holder.0.as_mut_ptr(), task);
    let pinned = holder.0[0] != 0 && holder.0[0] & 0xF == PIN_TABLE;
    log(&format!("holder {:08x?}, {}", holder.0, if pinned { "pinned" } else { "NOT pinned: the task may be reclaimed" }));
    if holder.0[0] != 0 && !pinned {
        unpin(base, &mut holder);
    }
    *job = Some(Job { after: req.after, what: req.what, entity: req.entity, hold: req.hold, task, holder, pinned, since: Instant::now(), last: status });
    PENDING.store(true, Ordering::Relaxed);
    drop(scope);
    log("left the scope; watching the task");
}

fn unpin(base: u64, holder: &mut Holder) {
    log("unpinning the task");
    // SAFETY: `gate` saw a function start at this fixed address before the holder was filled;
    // it takes the holder the pin helper filled (SHVI gta6_profile.cpp:1024).
    let unpin: extern "system" fn(*mut u32) -> i64 = unsafe { std::mem::transmute((base + RVA_UNPIN) as usize) };
    unpin(holder.0.as_mut_ptr());
    log("unpinned");
}

fn report(base: u64, rvas: &RvaTable, made: [u64; 2], after: After) {
    let at = natives::call(0x6C660BB25792A0F9 /* ENTITY::GET_ENTITY_COORDS */, &[Arg::H(made), Arg::B(false)])
        .map(natives::ret_v3);
    log(&format!("SPAWNED: entity reference {:#x}:{:#x}, at {at:.1?}", made[0], made[1]));
    if let After::Ped { hash64, role, weapon, invincible, add_to_spooner } = after {
        // The follow-up works on the entity itself: find the one this reference names, among
        // the peds around where it was made.
        let (Some(at), Some(me)) = (at, read_local_ped(base, rvas)) else { return log("no follow-up: the ped's place or the player is unknown") };
        let near = trainer::find_nearby_entities_in_pool(base, rvas, rvas.ped_pool, at, 10.0, &[me], 24);
        let found = near.iter().find(|(_, e)| get_entity_script_handle(base, rvas, *e).is_some_and(|h| h.0 == made)).map(|(_, e)| *e);
        let Some(new_ped) = found else { return log(&format!("no follow-up: none of the {} peds nearby has this reference", near.len())) };
        log(&format!("the ped is entity {new_ped:#x}; giving it its role ({role}) and outfit"));
        let model_id = resolve_model_id_any(base, rvas, hash64);
        setup_spawned_ped(base, rvas, me, new_ped, at, hash64, model_id, role, weapon, invincible, add_to_spooner, None);
        return log("follow-up done");
    }
    let After::Vehicle { warp, keep_prev } = after else { return };
    let me = natives::call(0x6471F11FF69D8A77 /* PLAYER::PLAYER_PED_ID */, &[]).map(natives::ret_handle);
    if let (true, Some(me)) = (warp, me) {
        // Seat -1 is the driver's, as Kerosene and ScriptHook VI pass it.
        natives::call(0x61E3F9C208A4F29D /* PED::SET_PED_INTO_VEHICLE */, &[Arg::H(me), Arg::H(made), Arg::I(-1)]);
        log("put the player in the driver's seat");
    }
    let prev = LAST_VEHICLE.lock().map(|mut last| std::mem::replace(&mut *last, made)).unwrap_or([0, 0]);
    if !keep_prev && prev != [0, 0] && prev != made {
        // Deleting acts for the calling script: inside the story scope, as `delete_entity_native`.
        if let Some(_scope) = story_script_scope(base, rvas) {
            let mut by_ref = prev;
            natives::call(0x73B58F071DF56F62 /* VEHICLE::DELETE_VEHICLE */, &[Arg::P(&mut by_ref as *mut [u64; 2] as usize)]);
            log("deleted the vehicle made before");
        }
    }
}

/// The item is in the inventory once its task is done: take it in hand (arguments as Kerosene's
/// checked SET_CURRENT_PED_WEAPON(ped, w, TRUE, 0, FALSE, FALSE, 0)).
fn equip(item: u32) {
    let Some(me) = natives::call(0x6471F11FF69D8A77 /* PLAYER::PLAYER_PED_ID */, &[]).map(natives::ret_handle) else { return };
    natives::call(
        0xAB6883F352096D4D, /* WEAPON::SET_CURRENT_PED_WEAPON */
        &[Arg::H(me), Arg::I(i64::from(item)), Arg::B(true), Arg::I(0), Arg::B(false), Arg::B(false), Arg::I(0)],
    );
}

/// Watches the pending task. Called every game tick; does nothing while there is none.
pub(super) fn tick() {
    if !PENDING.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mut slot) = JOB.try_lock() else { return };
    let Some(job) = slot.as_mut() else { return PENDING.store(false, Ordering::Relaxed) };
    let (status, made) = task_state(job.task);
    if status != job.last {
        job.last = status;
        log(&format!("task status {status:?} after {} ms", job.since.elapsed().as_millis()));
        if let (Some(TASK_DONE), After::Equip(item)) = (status, job.after) {
            equip(item);
        }
    }
    let timed_out = job.since.elapsed() > job.hold;
    // A task with no entity to read is held for the whole time, done or not (SHVI trainer.hpp:742-745).
    if status.is_some() && !timed_out && !(job.entity && status == Some(TASK_DONE)) {
        return;
    }
    let Some((base, rvas)) = HOOK_STATE.try_lock().ok().and_then(|g| g.as_ref().map(|h| (h.base, Arc::clone(&h.rvas)))) else {
        return; // next tick
    };
    if job.pinned {
        // The pin belongs to a script instance: release it in the same scope it was made in.
        match story_script_scope(base, &rvas) {
            Some(_scope) => unpin(base, &mut job.holder),
            None => log("the story script is not running: the task stays pinned"),
        }
    }
    match status {
        _ if !job.entity => {
            log(&format!("{}: released after {} ms, last status {status:?}", job.what, job.since.elapsed().as_millis()));
            // Again, for an item that reached the inventory after its task was done.
            if let After::Equip(item) = job.after {
                equip(item);
            }
        }
        Some(TASK_DONE) if made != [0, 0] => report(base, &rvas, made, job.after),
        Some(TASK_DONE) => log("FAILED: the task completed with no entity"),
        None => log("FAILED: the task is no longer readable"),
        Some(s) => log(&format!("FAILED: still status {s} after {} s", job.hold.as_secs())),
    }
    *slot = None;
    PENDING.store(false, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrapper_cells_match_what_a_shipped_script_passes() {
        let a = wrapper_args(0x6B13_B6B4_3F95_9856, [1.0, 2.0, 3.0], 0.5);
        assert_eq!(a.len(), 13);
        assert_eq!(a[0], 0x6B13_B6B4_3F95_9856);
        assert_eq!(a[1], u64::from(1.0f32.to_bits()) | u64::from(2.0f32.to_bits()) << 32);
        assert_eq!(a[2], u64::from(3.0f32.to_bits()));
        assert_eq!(a[3], u64::from(0.5f32.to_bits()));
        let ones: Vec<usize> = (4..13).filter(|i| a[*i] != 0).collect();
        assert_eq!(ones, [6, 10]);
        assert_eq!(natives::cells(&[Arg::V([1.0, 2.0, 3.0])]), a[1..3]);
    }
}
