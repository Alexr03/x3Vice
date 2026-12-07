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
const NATIVE_PROGRAM: u32 = 0x4839_1B87;
/// Where a program keeps its own name hash, u32 (SHVI src/games/gta6/vi_script.h:524).
const PROGRAM_NAME_HASH_AT: u64 = 0x10;
/// Code offset of the ped wrapper in that program (trainer.hpp:921, TRAINER.md:282).
const PED_WRAPPER_PC: u32 = 0x1_8247;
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
const WATCH: Duration = Duration::from_secs(3);

/// The 16 bytes the pin helper fills: handle, instance id, registration, second handle.
#[repr(C, align(16))]
struct Holder([u32; 4]);

struct Job {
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

/// The menu action, on the game tick: makes the request and leaves a job for [`tick`].
pub(super) fn start(base: u64, rvas: &RvaTable) {
    log("--- Spawn Ped (Script Route)");
    if let Err(why) = gate(base, rvas) {
        return log(&format!("stopped: {why}"));
    }
    let Ok(mut job) = JOB.try_lock() else { return };
    if job.is_some() {
        return log("stopped: the last request is still being watched");
    }
    let Some(me) = read_local_ped(base, rvas) else { return log("stopped: no player ped") };
    let (Some((_, fwd, _, pos)), Some(me_h)) =
        (trainer::read_entity_basis_and_pos(me, rvas), get_entity_script_handle(base, rvas, me))
    else {
        return log("stopped: the player's position or handle could not be read");
    };
    let Some(heading) = natives::call(0x91D0AAF83DCF226A /* ENTITY::GET_ENTITY_HEADING */, &[Arg::H(me_h.0)]) else {
        return log("stopped: GET_ENTITY_HEADING failed");
    };
    let near = extras::nearest_ped(base, rvas).map_or(0, read_entity_model_hash64);
    let model = if near != 0 { near } else { read_entity_model_hash64(me) };
    if model == 0 {
        return log("stopped: no model key could be read");
    }
    let at = [pos[0] + fwd[0] * 3.0, pos[1] + fwd[1] * 3.0, pos[2]];
    let argv = wrapper_args(model, at, natives::ret_f32(heading));
    log(&format!(
        "model {model:#018x} ({}), at {:.1} {:.1} {:.1}, cells {argv:x?}",
        if near != 0 { "nearest ped" } else { "player" },
        at[0],
        at[1],
        at[2]
    ));

    let mut reader = trainer::FastSafeReader::new();
    let Some(thread) = find_main_story_script_thread(base, rvas, &mut reader) else {
        return log("stopped: the main story script is not running");
    };
    let Some(prog) = native_program(rvas, thread, &mut reader) else {
        return log("stopped: program 0x48391B87 (native) is not among the story program's imports");
    };
    log(&format!("story thread {thread:#x}, native program {prog:#x}; entering the story script scope"));
    let Some(scope) = story_script_scope(base, rvas) else {
        return log("stopped: the story script scope could not be entered");
    };
    let vm = u64::from_le_bytes(scope.vm_ctx.0[0x18..0x20].try_into().unwrap_or([0; 8]));
    if vm <= 0x10000 {
        return log("stopped: no VM pointer in the scope");
    }

    log(&format!("vm {vm:#x}; asking the engine which script instance would own the ped"));
    // SAFETY: `gate` saw a function start at this fixed address of the one build it accepts;
    // it takes one pointer and writes a u32 through it (SHVI gta6_profile.cpp:1502).
    let owner_of: extern "system" fn(*mut u32) -> u8 = unsafe { std::mem::transmute((base + RVA_OWNER) as usize) };
    let mut owner = 0u32;
    owner_of(&mut owner);
    if owner == 0 {
        return log("stopped: owner instance 0, no script instance here may own a ped (nothing was called)");
    }

    log(&format!("owner instance {owner}; calling the wrapper at {PED_WRAPPER_PC:#x}"));
    let desc = ScrFnDesc16 { fn_pc: PED_WRAPPER_PC, flags: 0, prog_ptr: prog };
    // SAFETY: `gate` matched this address to the build whose function it is; same signature
    // as the mission launcher's call, which runs the same way inside this scope.
    let invoke: extern "system" fn(*mut std::ffi::c_void, *const ScrFnDesc16, u32, *const u64, *mut u64, u32) =
        unsafe { std::mem::transmute((base + rvas.fn_scr_vm_invoke_method) as usize) };
    let mut task = 0u64;
    invoke(vm as *mut std::ffi::c_void, &desc, PED_WRAPPER_ARGS as u32, argv.as_ptr(), &mut task, 1);
    log(&format!("the wrapper returned {task:#x}"));
    // A call that did not run hands the first argument back (TRAINER.md:287).
    if task <= 0x10000 || task == model {
        return log("stopped: no task came back");
    }
    let (status, made) = task_state(task);
    log(&format!("task {task:#x} status {status:?} entity {:#x}:{:#x}", made[0], made[1]));
    if status.is_none() {
        return log("stopped: the task cannot be read");
    }
    if status == Some(TASK_DONE) {
        return if made == [0, 0] {
            log("REFUSED at once: the task is complete with no entity (owner, model or pool); choose it again to retry")
        } else {
            report(made)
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
    *job = Some(Job { task, holder, pinned, since: Instant::now(), last: status });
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

fn report(made: [u64; 2]) {
    let at = natives::call(0x6C660BB25792A0F9 /* ENTITY::GET_ENTITY_COORDS */, &[Arg::H(made), Arg::B(false)])
        .map(natives::ret_v3);
    log(&format!("SPAWNED: entity reference {:#x}:{:#x}, at {at:.1?}", made[0], made[1]));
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
    }
    let timed_out = job.since.elapsed() > WATCH;
    if status.is_some() && status != Some(TASK_DONE) && !timed_out {
        return;
    }
    if job.pinned {
        // The pin belongs to a script instance: release it in the same scope it was made in.
        let Some((base, rvas)) = HOOK_STATE.try_lock().ok().and_then(|g| g.as_ref().map(|h| (h.base, Arc::clone(&h.rvas))))
        else {
            return; // next tick
        };
        match story_script_scope(base, &rvas) {
            Some(_scope) => unpin(base, &mut job.holder),
            None => log("the story script is not running: the task stays pinned"),
        }
    }
    match status {
        Some(TASK_DONE) if made != [0, 0] => report(made),
        Some(TASK_DONE) => log("FAILED: the task completed with no entity"),
        None => log("FAILED: the task is no longer readable"),
        Some(s) => log(&format!("FAILED: still status {s} after 3 s")),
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
