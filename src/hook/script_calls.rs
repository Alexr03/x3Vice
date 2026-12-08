//! EXPERIMENTAL, off by default, never run in the game: three more requests by the route of
//! `script_spawn.rs` (a script function of module `native`, called inside the story script's
//! scope, its task pinned and watched).
//!
//! - Switch character: the game's own function, a plain call.
//! - Give weapon and spawn vehicle: the game has no script function for these two natives, so
//!   one is written at run time, as ScriptHook VI does. The few bytes of script bytecode go in a
//!   page this module allocates itself, within reach of a 31-bit offset from the program's code.
//!   Nothing of the game's is written to: not its code, not its script programs, not its data.
//!   ScriptHook VI's second place for the bytes (the unused end of the program's own memory) is
//!   left out on purpose; without a free page nearby the request stops.
//!
//! Every fact is from ScriptHook VI (`Projects/_ext_mods/scripthook-vi`, GPL-3.0: read for facts,
//! no code taken). Each step is logged to `x3viceStuff/script_spawn.log` before it is made.

use super::script_spawn::{After, NATIVE_PROGRAM, PED_WRAPPER_PC, Request, WATCH, begin, find_native, log, run};
use super::*;
use windows_sys::Win32::System::Memory::{MEM_FREE, PAGE_READWRITE};

// ===== Build-specific constants: Xbox build 1.0.2.1 (PE timestamp 1794606036) ONLY =====
// "SHVI" = Projects/_ext_mods/scripthook-vi. "dump" = read from our game_scarlett_master.exe.

/// Code offset of `native.func_029143`, the character switch: five cells in, a task out
/// (SHVI samples/trainer/trainer.hpp:1388-1396, docs/TRAINER.md:163).
const SWITCH_PC: u32 = 0x2_9143;
/// The two leads' character hashes (trainer.hpp:1392).
const JASON: u32 = 0x072B_3FF4;
const LUCIA: u32 = 0xD058_819F;
/// How long SHVI keeps the switch task pinned (trainer.hpp:1402).
const SWITCH_HOLD: Duration = Duration::from_secs(30);

/// A script program: type count u32, type records, code pointer, code size u32
/// (SHVI src/games/gta6/vi_script.h:529-531; size: src/games/gta6/gta6_profile.cpp:508).
const PROG_TYPE_COUNT_AT: u64 = 0x2C;
const PROG_TYPES_AT: u64 = 0x30;
const PROG_CODE_AT: u64 = 0xE8;
const PROG_CODE_SIZE_AT: u64 = 0xF8;
/// Code size of module `native` in this build (SHVI src/games/gta6/vi_vehicle_experiment.h:12).
const NATIVE_CODE_SIZE: u32 = 0x3_0528;
/// A type record: size, u64 hash, u32 handle, base record pointer, u32 token of the generic type
/// it closes (vi_script.h:510-514; SHVI src/games/gta6/vi_native_task.h:16).
const TYPE_STRIDE: u64 = 136;
const TYPE_HASH_AT: u64 = 0x10;
const TYPE_HANDLE_AT: u64 = 0x1C;
const TYPE_BASE_AT: u64 = 0x20;
const TYPE_GENERIC_AT: u64 = 0x34;
/// Tokens of `Task<T>` and of its base `Task` (vi_native_task.h:14).
const TASK_OF_T: u32 = 0x8000_002F;
const TASK: u32 = 0x8000_002E;

/// The VM takes `raw * 0x3315` as the instruction number (vi_script.h:30); this is the inverse
/// of 0x3315 modulo 2^16, so `number * OPCODE_INV` is the raw opcode.
const OPCODE_INV: u16 = 0x843D;
/// It decodes operand byte `i` as `(byte ^ KEY[i]) * 0x6D` (vi_script.h:17 and 51-53); 0x65 is
/// the inverse of 0x6D modulo 256 (vi_vehicle_experiment.h:28 encodes with it).
const OPERAND_KEY: [u8; 8] = [0x85, 0x94, 0xA7, 0xB6, 0xC1, 0xD0, 0xE3, 0xF2];
const OPERAND_INV: u8 = 0x65;
/// Instructions as (number, length in bytes with the opcode): numbers vi_native_task.h:21-26 and
/// vi_script.h:35, lengths vi_script.h:112-121.
const ENTER: (u16, usize) = (131, 3); // u8: cells taken << 4
const LOAD_BLOCK: (u16, usize) = (8, 4); // u8 first argument, u8 count: up to 4 cells
const LOAD_CELLS: (u16, usize) = (7, 4); // u8 first argument, u8 count: cell by cell
const PUSH_I32: (u16, usize) = (47, 6); // i32
const NATIVE_CALL: (u16, usize) = (139, 8); // u32 handler RVA, u8 cells in, u8 cells out
const RETURN_ONE: (u16, usize) = (145, 2);
/// `native.func_0044C5`, the game's own two-cell function of exactly the shape built here: its
/// offset, task type and native (vi_native_task.h:17-19; gta6_profile.cpp:2148 checks the same).
const SHAPE_PC: u32 = 0x44C5;
const SHAPE_TYPE: u32 = 0xF80;
const SHAPE_NATIVE_RVA: u32 = 0x03E8_F720;

/// The ped function at `PED_WRAPPER_PC`: its length, and where its task-type and native operands
/// start (vi_vehicle_experiment.h:17 and 26-31).
const PED_FN_LEN: usize = 35;
const PED_FN_TYPE_AT: usize = 19 + 2;
const PED_FN_NATIVE_AT: usize = 25 + 2;
/// FNV-1a 64 of those 35 bytes, computed from vi_vehicle_experiment.h:18-20 (a check value: the
/// bytes themselves are read from the running game).
const PED_FN_FNV: u64 = 0xF6D7_04E4_D037_762C;

/// WEAPON::VI_GIVE_ITEM_TO_PED_ASYNC and its handler (TRAINER.md:342; dump: the handler at this
/// RVA carries this hash).
const GIVE_NATIVE: u64 = 0xF6B9_0B9A_3B4F_8493;
const GIVE_NATIVE_RVA: u32 = 0x04A8_7F20;
/// The closed task type the game's own callers pass it: index in module `native`'s type table
/// and the record's hash (TRAINER.md:344-345, trainer.hpp:685).
const GIVE_TYPE: u32 = 0x8C4;
const GIVE_TYPE_HASH: u64 = 0x8DD8_5191_8FCD_CCA4;
/// The reason hash scripts pass (trainer.hpp:678 and 696).
const GIVE_REASON: u32 = 0xE4DF_46D5;
/// How long SHVI keeps the give task pinned (trainer.hpp:710).
const GIVE_HOLD: Duration = Duration::from_secs(5);
/// The one weapon given: "Vom Feuer VF5" in our config/names.json. SHVI saw the engine accept
/// this hash: HAS_PED_GOT_WEAPON went from 0 to 1 (TRAINER.md:353; trainer_data.inc:27).
const WEAPON_VOM_FEUER_VF5: u32 = 0x9B87_7501;

/// VEHICLE::VI_CREATE_VEHICLE_ASYNC and its handler (TRAINER.md:359, vi_vehicle_experiment.h:31;
/// dump: the handler at this RVA carries this hash).
const VEHICLE_NATIVE: u64 = 0xE964_9529_58DE_F7B3;
const VEHICLE_NATIVE_RVA: u32 = 0x04A8_0260;
/// The closed task type it takes, an index in the same table (vi_vehicle_experiment.h:13).
const VEHICLE_TYPE: u32 = 0xAFA;
// ===== end of build-specific constants =====

/// Windows hands out address space in 64 KiB steps and memory in 4 KiB pages on x64.
const GRANULE: u64 = 0x1_0000;
const PAGE_SIZE: u64 = 0x1000;
/// Each function written gets 64 bytes of our page: 0 the give, 1 the vehicle.
const SLOT: u64 = 0x40;

/// Our page of script bytecode, 0 until one is allocated. Never freed: the VM may keep a pointer.
static PAGE: AtomicU64 = AtomicU64::new(0);

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xCBF2_9CE4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01B3))
}

/// An instruction's operand bytes as the program's code holds them (an instruction uses the first few).
fn operand(value: u64) -> [u8; 8] {
    let v = value.to_le_bytes();
    std::array::from_fn(|i| v[i].wrapping_mul(OPERAND_INV) ^ OPERAND_KEY[i])
}

fn emit(out: &mut Vec<u8>, (number, len): (u16, usize), value: u64) {
    out.extend(number.wrapping_mul(OPCODE_INV).to_le_bytes());
    out.extend(&operand(value)[..len - 2]);
}

/// A script function: take `cells` cells, push them, push the task type, call the native with
/// one cell more, return its task (the sequence of vi_native_task.h:43-58, TRAINER.md:345-346).
fn task_function(cells: u64, task_type: u32, native_rva: u32) -> Vec<u8> {
    let mut f = Vec::new();
    emit(&mut f, ENTER, cells << 4);
    emit(&mut f, if cells <= 4 { LOAD_BLOCK } else { LOAD_CELLS }, cells << 8);
    emit(&mut f, PUSH_I32, u64::from(task_type));
    emit(&mut f, NATIVE_CALL, u64::from(native_rva) | (cells + 1) << 32 | 1 << 40);
    emit(&mut f, RETURN_ONE, 0);
    f
}

/// The ped function with its task type and native replaced (vi_vehicle_experiment.h:26-31).
fn vehicle_function(mut ped_fn: [u8; PED_FN_LEN], native_rva: u32) -> [u8; PED_FN_LEN] {
    ped_fn[PED_FN_TYPE_AT..PED_FN_TYPE_AT + 4].copy_from_slice(&operand(u64::from(VEHICLE_TYPE))[..4]);
    ped_fn[PED_FN_NATIVE_AT..PED_FN_NATIVE_AT + 4].copy_from_slice(&operand(u64::from(native_rva))[..4]);
    ped_fn
}

/// The cells of the give: the ped, then the 48-byte item block (item hash +0x10, count mode 2 =
/// the engine's own amount +0x18, count -1 +0x1C, reason +0x24, flag +0x28), then no
/// cancellation token (trainer.hpp:676-697, TRAINER.md:348-351).
fn give_args(ped: [u64; 2], item: u32) -> [u64; 9] {
    let mut a = [0u64; 9];
    a[0] = ped[0];
    a[1] = ped[1];
    a[4] = u64::from(item);
    a[5] = 2 | 0xFFFF_FFFF << 32;
    a[6] = u64::from(GIVE_REASON) << 32;
    a[7] = 1;
    a
}

/// The cells of the vehicle request: a 96-byte block (model +0x00, -1 +0x1C, position +0x20,
/// heading +0x30, bytes +0x3A and +0x45 set, -1.0 +0x54) and one cell more, left 0
/// (trainer.hpp:877-899).
fn vehicle_args(model: u64, at: [f32; 3], heading: f32) -> [u64; 13] {
    let mut a = [0u64; 13];
    a[0] = model;
    a[3] = 0xFFFF_FFFF << 32;
    a[4] = u64::from(at[0].to_bits()) | u64::from(at[1].to_bits()) << 32;
    a[5] = u64::from(at[2].to_bits());
    a[6] = u64::from(heading.to_bits());
    a[7] = 1 << 16;
    a[8] = 1 << 40;
    a[10] = u64::from((-1.0f32).to_bits()) << 32;
    a
}

/// The code of module `native` and its ped function, after checking that the program is this
/// build's: its name, its code size, and the ped function byte for byte (by check value).
fn native_code(prog: u64) -> Result<(u64, [u8; PED_FN_LEN]), String> {
    let read32 = |at: u64| trainer::safe_read::<u32>((prog + at) as usize);
    if read32(0x10) != Some(NATIVE_PROGRAM) || read32(PROG_CODE_SIZE_AT) != Some(NATIVE_CODE_SIZE) {
        return Err("module native does not have this build's code size".into());
    }
    let code = trainer::safe_read::<u64>((prog + PROG_CODE_AT) as usize).filter(|c| *c > 0x10000).ok_or("module native has no code")?;
    let ped_fn = trainer::safe_read::<[u8; PED_FN_LEN]>((code + u64::from(PED_WRAPPER_PC)) as usize).ok_or("the ped function cannot be read")?;
    if fnv1a(&ped_fn) != PED_FN_FNV {
        return Err(format!("the ped function at {PED_WRAPPER_PC:#x} is not this build's: {ped_fn:02x?}"));
    }
    Ok((code, ped_fn))
}

/// `Err` unless type `index` of the program is a closed `Task<T>` (and has `hash`, if given):
/// the checks of gta6_profile.cpp:505-513 and 633-640.
fn closed_task_type(prog: u64, index: u32, hash: Option<u64>) -> Result<(), String> {
    let count = trainer::safe_read::<u32>((prog + PROG_TYPE_COUNT_AT) as usize).unwrap_or(0);
    let types = trainer::safe_read::<u64>((prog + PROG_TYPES_AT) as usize).filter(|t| *t > 0x10000);
    let record = types.filter(|_| count > index).map(|t| t + u64::from(index) * TYPE_STRIDE);
    let at32 = |r: u64, at: u64| trainer::safe_read::<u32>((r + at) as usize);
    let ok = record.is_some_and(|r| {
        at32(r, TYPE_HANDLE_AT) == Some(index)
            && at32(r, TYPE_GENERIC_AT) == Some(TASK_OF_T)
            && trainer::safe_read::<u64>((r + TYPE_BASE_AT) as usize).filter(|b| *b > 0x10000).and_then(|b| at32(b, TYPE_HANDLE_AT))
                == Some(TASK)
            && hash.is_none_or(|h| trainer::safe_read::<u64>((r + TYPE_HASH_AT) as usize) == Some(h))
    });
    if ok { Ok(()) } else { Err(format!("type {index:#x} of module native is not the closed Task type expected")) }
}

/// `Err` unless the running title's handler for `hash` is at `rva`.
fn native_at(base: u64, hash: u64, rva: u32) -> Result<(), String> {
    match natives::handler(hash) {
        Some(h) if h as u64 == base + u64::from(rva) => Ok(()),
        found => Err(format!("native {hash:#018x} is not at {rva:#x} (found {found:x?})")),
    }
}

/// Copies `bytes` into slot `slot` of a page of our own and returns their offset from `code`,
/// which is how the VM addresses a function. The page is the first free one after the program's
/// code that the system gives us; `Err` if there is none. SHVI allows 4 GiB of distance
/// (gta6_profile.cpp:569-579); 2 GiB here, because our call descriptor takes an offset with
/// bit 31 set as something other than a code offset (`ScrFnDesc16::fn_pc`).
fn place(code: u64, slot: u64, bytes: &[u8]) -> Result<u32, String> {
    let reach = |page: u64| page > code && page + PAGE_SIZE - code <= 0x8000_0000;
    let mut page = PAGE.load(Ordering::Relaxed);
    if !reach(page) {
        page = 0;
        let mut at = (code + u64::from(NATIVE_CODE_SIZE) + GRANULE - 1) & !(GRANULE - 1);
        for _ in 0..0x1_0000 {
            if !reach(at) {
                break;
            }
            // SAFETY: plain data, all zero is a valid value.
            let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
            // SAFETY: only fills `info`, whose size is passed.
            if unsafe { VirtualQuery(at as *const _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) } == 0 {
                break;
            }
            if info.State == MEM_FREE {
                // SAFETY: asks the system for one new page at an address it just reported free;
                // it returns null, changing nothing, if it cannot give exactly that.
                let got = unsafe { VirtualAlloc(at as *const _, PAGE_SIZE as usize, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE) } as u64;
                if got == at {
                    page = got;
                    PAGE.store(page, Ordering::Relaxed);
                    break;
                }
            }
            let next = info.BaseAddress as u64 + info.RegionSize as u64;
            if next <= at {
                break;
            }
            at = (next + GRANULE - 1) & !(GRANULE - 1);
        }
    }
    if page == 0 {
        return Err("no free page within 2 GiB after the program's code".into());
    }
    assert!(bytes.len() as u64 <= SLOT && (slot + 1) * SLOT <= PAGE_SIZE);
    let to = page + slot * SLOT;
    // SAFETY: `page` is a committed read-write page this function allocated and never frees, and
    // the slot lies inside it (asserted above); `bytes` is a separate buffer.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), to as *mut u8, bytes.len()) };
    Ok((to - code) as u32)
}

/// Where the function goes when no page is free after the code, which is the case under an
/// emulator that reserves the whole window (seen under larp, 2026-12-08): the last 256 bytes of
/// the committed read-write view that holds the program's end, as ScriptHook VI does
/// (gta6_profile.cpp:520-544). Those bytes and 4 KiB before them must be zero (or hold this same
/// function already), and the view must reach at least 4 KiB past the program's end, so nothing
/// the game uses is overwritten. This is the one place x3Vice writes into the script program's
/// own allocation.
fn place_in_tail(prog: u64, rvas: &RvaTable, code: u64, slot: u64, bytes: &[u8]) -> Result<u32, String> {
    use windows_sys::Win32::System::Memory::MEM_COMMIT;
    const TAIL: u64 = 0x100;
    let mut last = code + u64::from(NATIVE_CODE_SIZE);
    let imports = trainer::safe_read::<u64>((prog + rvas.scr_prog_imports_ptr) as usize).unwrap_or(0);
    let count = trainer::safe_read::<u32>((prog + rvas.scr_prog_imports_cnt) as usize).unwrap_or(0);
    if imports > last && count < 4096 {
        last = last.max(imports + u64::from(count) * 24);
    }
    // SAFETY: plain data, all zero is a valid value.
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    // SAFETY: only fills `info`, whose size is passed.
    if unsafe { VirtualQuery(last as *const _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) } == 0
        || info.State != MEM_COMMIT
        || info.Protect != PAGE_READWRITE
    {
        return Err("the program's end is not in a committed read-write view".into());
    }
    let end = info.BaseAddress as u64 + info.RegionSize as u64;
    let stub = end - TAIL;
    if stub < last + PAGE_SIZE || end - code > 0x8000_0000 {
        return Err("the view does not reach 4 KiB past the program's end, or lies beyond 2 GiB".into());
    }
    assert!(bytes.len() as u64 <= SLOT && (slot + 1) * SLOT <= TAIL);
    let to = stub + slot * SLOT;
    let Some(tail) = trainer::safe_read::<[u8; 0x1100]>((stub - PAGE_SIZE) as usize) else {
        return Err("the view's tail cannot be read".into());
    };
    // Each 64-byte slot is either still zero or already holds what an earlier call put there.
    let slot_at = |s: u64| &tail[(PAGE_SIZE + s * SLOT) as usize..(PAGE_SIZE + (s + 1) * SLOT) as usize];
    let ours = slot_at(slot)[..bytes.len()] == *bytes;
    let clean = tail[..PAGE_SIZE as usize].iter().all(|b| *b == 0)
        && (0..TAIL / SLOT).all(|s| s == slot && ours || s != slot && s < 2 || slot_at(s).iter().all(|b| *b == 0))
        && (ours || slot_at(slot).iter().all(|b| *b == 0));
    if !clean {
        return Err("the view's tail is in use".into());
    }
    if !ours {
        log(&format!("no free page: writing the function into the zero tail of the program's view at {to:#x}"));
        // SAFETY: `to..to + len` lies in the last 256 bytes of a committed read-write view,
        // checked zero just above and 4 KiB clear of the program's end; `bytes` is our buffer.
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), to as *mut u8, bytes.len()) };
    }
    Ok((to - code) as u32)
}

/// Switch to the other story character: the game's own `native.func_029143` with the other
/// lead's hash, no cancellation token and the flags 0, 1, 0 that scripts pass (trainer.hpp:1388-1396).
pub(super) fn switch_character(base: u64, rvas: &RvaTable) {
    let Some(mut job) = begin(base, rvas, "Switch Character (Script Route)") else { return };
    let now = natives::call(0x26A8372BB81C7A4F /* PLAYER::GET_PLAYER_INDEX */, &[]).and_then(|index| {
        natives::call(0x6BB683FC651CCE47 /* PLAYER::VI_GET_PLAYER_CHARACTER_HASH */, &[Arg::I(index[0] as i32 as i64)])
    });
    let to = match now.map(|r| r[0] as u32) {
        Some(JASON) => LUCIA,
        Some(LUCIA) => JASON,
        other => return log(&format!("stopped: the current character is neither lead ({other:x?})")),
    };
    log(&format!("the current character is {:#010x}; switching to {to:#010x}", if to == LUCIA { JASON } else { LUCIA }));
    let Some(prog) = find_native(base, rvas) else { return };
    let code = match native_code(prog) {
        Ok((code, _)) => code,
        Err(why) => return log(&format!("stopped: {why}")),
    };
    // A function starts by taking its cells; five here, or this is not the function.
    let head = trainer::safe_read::<[u8; 3]>((code + u64::from(SWITCH_PC)) as usize);
    let enter = ENTER.0.wrapping_mul(OPCODE_INV).to_le_bytes();
    if !head.is_some_and(|h| h[..2] == enter && (h[2] ^ OPERAND_KEY[0]).wrapping_mul(0x6D) >> 4 == 5) {
        return log(&format!("stopped: no five-cell function starts at {SWITCH_PC:#x}: {head:02x?}"));
    }
    let argv = [u64::from(to), 0, 0, 1, 0];
    run(base, rvas, &mut job, prog, &Request { what: "character switch", pc: SWITCH_PC, argv: &argv, entity: false, hold: SWITCH_HOLD, after: After::Nothing });
}

/// Give the player one fixed weapon through a script function written into our own page.
pub(super) fn give_weapon(base: u64, rvas: &RvaTable) {
    give_item(base, rvas, WEAPON_VOM_FEUER_VF5, false);
}

/// Give the player `item` (a weapon hash), and take it in hand if `equip`. `false` when no
/// request was made, so the caller can use another way.
pub(super) fn give_item(base: u64, rvas: &RvaTable, item: u32, equip: bool) -> bool {
    let mut started = false;
    give_item_inner(base, rvas, item, equip, &mut started);
    started
}

fn give_item_inner(base: u64, rvas: &RvaTable, item: u32, equip: bool, started: &mut bool) {
    let Some(mut job) = begin(base, rvas, "Give Weapon (Script Route)") else { return };
    let Some(ped) = read_local_ped(base, rvas).and_then(|me| get_entity_script_handle(base, rvas, me)) else {
        return log("stopped: no player ped handle");
    };
    let argv = give_args(ped.0, item);
    let Some(prog) = find_native(base, rvas) else { return };
    let function = task_function(argv.len() as u64, GIVE_TYPE, GIVE_NATIVE_RVA);
    let checked = native_at(base, GIVE_NATIVE, GIVE_NATIVE_RVA)
        .and_then(|()| closed_task_type(prog, GIVE_TYPE, Some(GIVE_TYPE_HASH)))
        .and_then(|()| native_code(prog))
        .and_then(|(code, _)| {
            // The game's own function of this shape must be what the same builder makes of its
            // type and native: that proves the opcodes and the operand encoding on the live code.
            let own = task_function(2, SHAPE_TYPE, SHAPE_NATIVE_RVA);
            let mut live = vec![0u8; own.len()];
            if trainer::safe_read_bytes((code + u64::from(SHAPE_PC)) as usize, &mut live) && live == own {
                Ok(code)
            } else {
                Err(format!("the game's function at {SHAPE_PC:#x} is {live:02x?}, the builder makes {own:02x?}"))
            }
        });
    let code = match checked {
        Ok(code) => code,
        Err(why) => return log(&format!("stopped: {why}")),
    };
    log(&format!("item {item:#010x}; writing {} bytes of script function {function:02x?} to a page of our own", function.len()));
    let pc = match place(code, 0, &function).or_else(|_| place_in_tail(prog, rvas, code, 0, &function)) {
        Ok(pc) => pc,
        Err(why) => return log(&format!("stopped: {why} (nothing was written or called)")),
    };
    log(&format!("the function is at {:#x}, offset {pc:#x} from the code at {code:#x}", code + u64::from(pc)));
    let after = if equip { After::Equip(item) } else { After::Nothing };
    *started = run(base, rvas, &mut job, prog, &Request { what: "item give", pc, argv: &argv, entity: false, hold: GIVE_HOLD, after });
}

/// Spawn a copy of the vehicle the player is in (or the menu's last vehicle) 5 m ahead, through
/// the ped function copied into our own page with the vehicle's task type and native.
pub(super) fn spawn_vehicle(base: u64, rvas: &RvaTable) {
    spawn_vehicle_model(base, rvas, 0, After::Vehicle { warp: false, keep_prev: true });
}

/// A vehicle of `model` (0: a copy of yours, else of the nearest one) 5 m ahead. `false` when no
/// request was made, so the caller can use another way.
pub(super) fn spawn_vehicle_model(base: u64, rvas: &RvaTable, wanted: u64, after: After) -> bool {
    let mut started = false;
    spawn_vehicle_inner(base, rvas, wanted, after, &mut started);
    started
}

fn spawn_vehicle_inner(base: u64, rvas: &RvaTable, wanted: u64, after: After, started: &mut bool) {
    let Some(mut job) = begin(base, rvas, "Spawn Vehicle (Script Route)") else { return };
    let Some(me) = read_local_ped(base, rvas) else { return log("stopped: no player ped") };
    let (Some((_, fwd, _, pos)), Some(me_h)) =
        (trainer::read_entity_basis_and_pos(me, rvas), get_entity_script_handle(base, rvas, me))
    else {
        return log("stopped: the player's position or handle could not be read");
    };
    let Some(heading) = natives::call(0x91D0AAF83DCF226A /* ENTITY::GET_ENTITY_HEADING */, &[Arg::H(me_h.0)]) else {
        return log("stopped: GET_ENTITY_HEADING failed");
    };
    // Your vehicle, else the nearest one within 120 m.
    let model = if wanted != 0 { Some(wanted) } else { active_or_last_vehicle(base, rvas)
        .or_else(|| trainer::find_nearby_entities_in_pool(base, rvas, rvas.vehicle_pool, pos, 120.0, &[me], 16).into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, v)| v))
        .map(read_entity_model_hash64) }
    .unwrap_or(0);
    if model == 0 {
        return log("stopped: no vehicle to copy (none within 120 m)");
    }
    let at = [pos[0] + fwd[0] * 5.0, pos[1] + fwd[1] * 5.0, pos[2]];
    let argv = vehicle_args(model, at, natives::ret_f32(heading));
    log(&format!("model {model:#018x}, at {:.1} {:.1} {:.1}", at[0], at[1], at[2]));
    let Some(prog) = find_native(base, rvas) else { return };
    let checked = native_at(base, VEHICLE_NATIVE, VEHICLE_NATIVE_RVA)
        .and_then(|()| closed_task_type(prog, VEHICLE_TYPE, None))
        .and_then(|()| native_code(prog));
    let (code, ped_fn) = match checked {
        Ok(found) => found,
        Err(why) => return log(&format!("stopped: {why}")),
    };
    let function = vehicle_function(ped_fn, VEHICLE_NATIVE_RVA);
    log(&format!("writing {} bytes of script function {function:02x?} to a page of our own", function.len()));
    let pc = match place(code, 1, &function).or_else(|_| place_in_tail(prog, rvas, code, 1, &function)) {
        Ok(pc) => pc,
        Err(why) => return log(&format!("stopped: {why} (nothing was written or called)")),
    };
    log(&format!("the function is at {:#x}, offset {pc:#x} from the code at {code:#x}", code + u64::from(pc)));
    // A model that is not loaded yet takes longer than a copy of one that is.
    *started = run(base, rvas, &mut job, prog, &Request { what: "vehicle", pc, argv: &argv, entity: true, hold: WATCH * 3, after });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the VM does with an operand byte (vi_script.h:17).
    fn decoded(bytes: &[u8]) -> u64 {
        bytes.iter().enumerate().fold(0, |v, (i, b)| v | u64::from((b ^ OPERAND_KEY[i]).wrapping_mul(0x6D)) << (8 * i))
    }

    #[test]
    fn the_encoding_inverts_the_vms_decoding() {
        assert_eq!(OPCODE_INV.wrapping_mul(0x3315), 1);
        assert_eq!(OPERAND_INV.wrapping_mul(0x6D), 1);
        assert_eq!(decoded(&operand(0x0102_0304_0506_0708)), 0x0102_0304_0506_0708);
        // The first three and last two bytes of the game's 13-cell ped function.
        let mut f = Vec::new();
        emit(&mut f, ENTER, 13 << 4);
        emit(&mut f, RETURN_ONE, 0);
        assert_eq!(f, [0x37, 0xAB, 0x95, 0x8D, 0xE6]);
    }

    #[test]
    fn the_give_function_is_enter_load_type_native_return() {
        let f = task_function(9, GIVE_TYPE, GIVE_NATIVE_RVA);
        assert_eq!(f.len(), 3 + 4 + 6 + 8 + 2);
        let number = |at: usize| u16::from_le_bytes([f[at], f[at + 1]]).wrapping_mul(0x3315);
        assert_eq!([number(0), number(3), number(7), number(13), number(21)], [131, 7, 47, 139, 145]);
        assert_eq!(decoded(&f[2..3]), 9 << 4);
        assert_eq!(decoded(&f[5..7]), 0x0900);
        assert_eq!(decoded(&f[9..13]), 0x8C4);
        assert_eq!(decoded(&f[15..21]), 0x04A8_7F20 | 10 << 32 | 1 << 40);
        // Four cells or fewer are loaded as one block, as the game's own function does.
        let own = task_function(2, SHAPE_TYPE, SHAPE_NATIVE_RVA);
        assert_eq!(u16::from_le_bytes([own[3], own[4]]).wrapping_mul(0x3315), 8);
        assert_eq!(decoded(&own[5..7]), 0x0200);
    }

    #[test]
    fn the_vehicle_function_differs_from_the_ped_one_in_two_operands() {
        let ped: [u8; PED_FN_LEN] = std::array::from_fn(|i| i as u8);
        let veh = vehicle_function(ped, VEHICLE_NATIVE_RVA);
        let changed: Vec<usize> = (0..PED_FN_LEN).filter(|i| ped[*i] != veh[*i]).collect();
        assert!(changed.iter().all(|i| (21..25).contains(i) || (27..31).contains(i)));
        assert_eq!(decoded(&veh[21..25]), 0xAFA);
        assert_eq!(decoded(&veh[27..31]), 0x04A8_0260);
    }

    #[test]
    fn the_cells_lay_the_blocks_out_as_the_engine_reads_them() {
        let bytes = |cells: &[u64]| cells.iter().flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>();
        let u32_at = |b: &[u8], at: usize| u32::from_le_bytes(b[at..at + 4].try_into().unwrap());

        let give = give_args([0x11, 0x22], 0x9B87_7501);
        assert_eq!(give[..2], [0x11, 0x22]);
        let block = &bytes(&give)[16..64];
        assert_eq!(u32_at(block, 0x10), 0x9B87_7501);
        assert_eq!([u32_at(block, 0x18), u32_at(block, 0x1C)], [2, u32::MAX]);
        assert_eq!(u32_at(block, 0x24), 0xE4DF_46D5);
        assert_eq!(block[0x28], 1);
        assert_eq!(give[8], 0);

        let veh = vehicle_args(0x6B13_B6B4_3F95_9856, [1.0, 2.0, 3.0], 0.5);
        let block = &bytes(&veh)[..96];
        assert_eq!(veh[0], 0x6B13_B6B4_3F95_9856);
        assert_eq!(u32_at(block, 0x1C), u32::MAX);
        assert_eq!([u32_at(block, 0x20), u32_at(block, 0x24), u32_at(block, 0x28)], [1.0f32, 2.0, 3.0].map(f32::to_bits));
        assert_eq!(u32_at(block, 0x30), 0.5f32.to_bits());
        let set: Vec<usize> = (0x38..0x4E).filter(|i| block[*i] != 0).collect();
        assert_eq!(set, [0x3A, 0x45]);
        assert_eq!(u32_at(block, 0x54), (-1.0f32).to_bits());
        assert_eq!(veh[12], 0);
    }
}
