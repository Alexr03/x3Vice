//! Script natives, found and called without an address table.
//!
//! Every native handler of the title starts with the profiler gate `cmp dword ptr [rcx+10h], 0`
//! then `js`, and the `js` target loads the native's own 64-bit hash (`mov r64, imm64`). Walking
//! the image's `.pdata` function list and reading that hash gives hash -> handler for whatever
//! build is running, so a feature written against natives does not need `rvas.json`.
//!
//! The scan and the call frame follow VISE's `core/src/core_dll.cpp` (letilav0/VISE, MIT).
//!
//! Natives must be called on the game's script thread. Nothing here checks that.

use std::collections::HashMap;
use std::sync::OnceLock;

/// The frame a handler receives in `rcx`.
#[repr(C)]
struct CallCtx {
    args: *mut u64,
    result: *mut u64,
    arg_count: i32,
    reserved: i32,
}

/// Handlers store vectors with aligned AVX moves, and some write up to 80 bytes of result.
#[repr(C, align(32))]
struct Cells([u64; 16]);

pub const MAX_ARGS: usize = 16;
/// How far into a handler the gate can sit: the longest prologues save several XMM registers first.
const PROLOGUE: usize = 96;

fn u32_at(img: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(img.get(off..off.checked_add(4)?)?.try_into().ok()?))
}

/// The hash a native handler at `rva` carries, if the code there is a native handler.
/// `len` is the function's length, so the gate of the next function is never taken for this one.
pub fn hash_at_entry(img: &[u8], rva: usize, len: usize) -> Option<u64> {
    let entry = img.get(rva..)?;
    let head = &entry[..entry.len().min(PROLOGUE + 18).min(len)];
    // `cmp dword ptr [rcx+10h], 0` within the prologue.
    let cmp_end = head.get(..PROLOGUE.min(head.len()))?.windows(4).position(|w| w == [0x83, 0x79, 0x10, 0x00])? + 4;
    // `js rel8` or `js rel32` right after it.
    let mut target = None;
    for i in cmp_end..(cmp_end + 12).min(head.len().saturating_sub(1)) {
        if head[i] == 0x78 {
            target = Some(rva as i64 + i as i64 + 2 + i64::from(head[i + 1] as i8));
            break;
        }
        if head[i] == 0x0F && head[i + 1] == 0x88 {
            let rel = u32_at(head, i + 2)? as i32;
            target = Some(rva as i64 + i as i64 + 6 + i64::from(rel));
            break;
        }
    }
    let block = img.get(usize::try_from(target?).ok()?..)?;
    let block = &block[..block.len().min(24)];
    // `mov r64, imm64`: REX.W (48 or 49), B8..BF, then the hash.
    block.windows(10).find_map(|w| {
        let imm = u64::from_le_bytes(w[2..10].try_into().ok()?);
        ((w[0] == 0x48 || w[0] == 0x49) && (0xB8..=0xBF).contains(&w[1]) && imm != 0).then_some(imm)
    })
}

/// hash -> handler RVA for a mapped image (`img[rva]`): every function in its `.pdata` list,
/// then the leaf handlers, which have no `.pdata` entry and start with the gate itself.
pub fn scan_image(img: &[u8]) -> HashMap<u64, u32> {
    let mut found = HashMap::new();
    let pe = (|| {
        let nt = u32_at(img, 0x3C)? as usize;
        (img.get(..2)? == b"MZ" && u32_at(img, nt)? == 0x0000_4550).then_some(nt + 24)
    })();
    let Some(opt) = pe else { return found };
    // DataDirectory[3] is the exception directory: 12-byte RUNTIME_FUNCTION entries.
    let (Some(dir), Some(size)) = (u32_at(img, opt + 136), u32_at(img, opt + 140)) else {
        return found;
    };
    for i in 0..size as usize / 12 {
        let at = dir as usize + i * 12;
        let (Some(begin), Some(end)) = (u32_at(img, at), u32_at(img, at + 4)) else { break };
        if let Some(hash) = hash_at_entry(img, begin as usize, end.saturating_sub(begin) as usize) {
            found.entry(hash).or_insert(begin);
        }
    }
    // Leaf handlers: 16-byte aligned code in executable sections that opens with the gate.
    let nt = opt - 24;
    let sections = img.get(nt + 6..nt + 8).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize);
    let first = opt + img.get(nt + 20..nt + 22).map_or(0, |b| u16::from_le_bytes([b[0], b[1]]) as usize);
    for s in 0..sections {
        let h = first + s * 40;
        let (Some(len), Some(va), Some(flags)) = (u32_at(img, h + 8), u32_at(img, h + 12), u32_at(img, h + 36)) else {
            break;
        };
        if flags & 0x2000_0000 == 0 {
            continue; // not executable
        }
        let end = (va as usize + len as usize).min(img.len());
        for rva in (va as usize..end).step_by(16) {
            if img[rva..].starts_with(&[0x83, 0x79, 0x10, 0x00])
                && let Some(hash) = hash_at_entry(img, rva, 24)
            {
                found.entry(hash).or_insert(rva as u32);
            }
        }
    }
    found
}

static TABLE: OnceLock<(usize, HashMap<u64, u32>)> = OnceLock::new();

/// A private copy of the running image, `copy[rva]`. A host can leave pages of the title
/// unmapped or unreadable, so the readable regions are copied one by one and the rest stays zero.
#[cfg(windows)]
fn copy_image(base: usize, size: usize) -> Vec<u8> {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEMORY_BASIC_INFORMATION, PAGE_GUARD, PAGE_NOACCESS, VirtualQuery,
    };
    let mut copy = vec![0u8; size];
    let mut at = base;
    while at < base + size {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: plain query of our own address space.
        if unsafe { VirtualQuery(at as *const _, &mut mbi, std::mem::size_of_val(&mbi)) } == 0 {
            break;
        }
        let end = (mbi.BaseAddress as usize + mbi.RegionSize).min(base + size);
        if mbi.State == MEM_COMMIT && mbi.Protect & (PAGE_GUARD | PAGE_NOACCESS) == 0 && mbi.Protect != 0 {
            // SAFETY: the region was just reported committed and readable; code and `.pdata`
            // are never unmapped while the title runs.
            unsafe {
                std::ptr::copy_nonoverlapping(at as *const u8, copy.as_mut_ptr().add(at - base), end - at);
            }
        }
        at = end.max(at + 0x1000);
    }
    copy
}

/// Scans the running title once; returns how many natives were found.
#[cfg(windows)]
pub fn init(base: usize) -> usize {
    TABLE
        .get_or_init(|| {
            let header = |off: usize| crate::trainer::safe_read::<u32>(base + off);
            let size = header(0x3C)
                .and_then(|nt| header(nt as usize + 24 + 56))
                .map_or(0, |s| s as usize);
            if base == 0 || size == 0 {
                return (base, HashMap::new());
            }
            (base, scan_image(&copy_image(base, size)))
        })
        .1
        .len()
}
/// How many natives the scan found (0 before [`init`]).
pub fn count() -> usize {
    TABLE.get().map_or(0, |t| t.1.len())
}

/// The handler's address in the running title.
pub fn handler(hash: u64) -> Option<usize> {
    let (base, table) = TABLE.get()?;
    table.get(&hash).map(|rva| base + *rva as usize)
}

/// Calls a native with raw 8-byte argument cells and returns its first four result cells.
/// Entity handles take two cells each, vectors three (x, y, z).
///
/// # Safety
/// Must run on the game's script thread, with the cells the native expects.
pub unsafe fn invoke(hash: u64, args: &[u64]) -> Option<[u64; 4]> {
    let handler = handler(hash)?;
    if args.len() > MAX_ARGS {
        return None;
    }
    let mut cells = Cells([0; 16]);
    cells.0[..args.len()].copy_from_slice(args);
    let mut result = Cells([0; 16]);
    let mut ctx = CallCtx {
        args: cells.0.as_mut_ptr(),
        result: result.0.as_mut_ptr(),
        arg_count: args.len() as i32,
        reserved: 0,
    };
    // SAFETY: `handler` is a native handler found by its embedded hash; the caller vouches
    // for the thread and the arguments.
    unsafe {
        let call: extern "system" fn(*mut CallCtx) = std::mem::transmute(handler);
        call(&mut ctx);
    }
    Some([result.0[0], result.0[1], result.0[2], result.0[3]])
}

/// `X3VICE_NATIVE_SELFTEST=1`: once the player exists, calls four read-only natives on the game
/// tick and writes what came back to `x3viceStuff/natives_selftest.log`, each call announced
/// before it is made so a crash names the native. Proves the call frame in the running game.
#[cfg(windows)]
pub fn selftest_tick(tick: u64) {
    use std::io::Write;
    use std::sync::atomic::{AtomicBool, Ordering};
    static ON: OnceLock<bool> = OnceLock::new();
    static DONE: AtomicBool = AtomicBool::new(false);
    if !*ON.get_or_init(|| std::env::var("X3VICE_NATIVE_SELFTEST").is_ok_and(|v| v == "1"))
        || DONE.load(Ordering::Relaxed)
        || tick % 300 != 0
        || count() == 0
    {
        return;
    }
    let log = |line: String| {
        let path = crate::config::resolve_stuff_dir().join("natives_selftest.log");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{line}");
        }
    };
    let call = |name: &str, hash: u64, args: &[u64]| {
        log(format!("tick {tick}: calling {name} {args:x?}"));
        // SAFETY: read-only natives with the cells VISE documents, on the game tick.
        let r = unsafe { invoke(hash, args) };
        log(format!("  -> {r:x?}"));
        r
    };
    log(format!("tick {tick}: {} natives, thread {:?}", count(), std::thread::current().id()));
    call("MISC::GET_GAME_TIMER", 0x582C_0998_B098_1713, &[]);
    call("CLOCK::GET_CLOCK_HOURS", 0x3D4E_6E66_37D3_0DF7, &[]);
    let Some(ped) = call("PLAYER::PLAYER_PED_ID", 0x6471_F11F_F69D_8A77, &[]) else { return };
    if ped[0] == 0 && ped[1] == 0 {
        log("  no player yet, trying again later".into());
        return;
    }
    if let Some(r) = call("ENTITY::GET_ENTITY_COORDS", 0x6C66_0BB2_5792_A0F9, &[ped[0], ped[1], 1]) {
        let f = |cell: u64, hi: bool| f32::from_bits(if hi { (cell >> 32) as u32 } else { cell as u32 });
        log(format!(
            "  as packed floats: {:.2} {:.2} {:.2}; as one float per cell: {:.2} {:.2} {:.2}",
            f(r[0], false), f(r[0], true), f(r[1], false), f(r[0], false), f(r[1], false), f(r[2], false)
        ));
    }
    DONE.store(true, Ordering::Relaxed);
    log("selftest done".into());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_hash_a_handler_carries() {
        // push rbx; cmp [rcx+10h],0; js +2; ret; nop; mov rcx, imm64
        let mut img = vec![0x40, 0x53, 0x83, 0x79, 0x10, 0x00, 0x78, 0x02, 0xC3, 0x90, 0x48, 0xB9];
        img.extend_from_slice(&0x5192_505E_B68D_5FDDu64.to_le_bytes());
        img.resize(64, 0xCC);
        assert_eq!(hash_at_entry(&img, 0, 64), Some(0x5192_505E_B68D_5FDD));
        // The gate lies past the end of a 4-byte function: that is the next function's.
        assert_eq!(hash_at_entry(&img, 0, 4), None);
        // Without the gate it is not a native handler.
        img[3] = 0x7A;
        assert_eq!(hash_at_entry(&img, 0, 64), None);
        assert_eq!(hash_at_entry(&img, 4096, 64), None);
    }

    /// `X3VICE_GAME_EXE=<game_scarlett_master.exe>` scans a real executable from disk;
    /// `X3VICE_NATIVE_PROFILE=<VISE natives.<build>.json>` also checks it against that list.
    #[test]
    fn scans_a_real_executable() {
        let Ok(path) = std::env::var("X3VICE_GAME_EXE") else { return };
        let file = std::fs::read(path).expect("read exe");
        let nt = u32_at(&file, 0x3C).unwrap() as usize;
        let sections = u16::from_le_bytes(file[nt + 6..nt + 8].try_into().unwrap()) as usize;
        let opt_size = u16::from_le_bytes(file[nt + 20..nt + 22].try_into().unwrap()) as usize;
        let size_of_image = u32_at(&file, nt + 24 + 56).unwrap() as usize;
        let headers = u32_at(&file, nt + 24 + 60).unwrap() as usize;
        // Lay the file out as the loader maps it.
        let mut img = vec![0u8; size_of_image];
        img[..headers].copy_from_slice(&file[..headers]);
        for s in 0..sections {
            let h = nt + 24 + opt_size + s * 40;
            let (va, raw_len, raw) = (
                u32_at(&file, h + 12).unwrap() as usize,
                u32_at(&file, h + 16).unwrap() as usize,
                u32_at(&file, h + 20).unwrap() as usize,
            );
            let n = raw_len.min(file.len().saturating_sub(raw)).min(size_of_image - va);
            img[va..va + n].copy_from_slice(&file[raw..raw + n]);
        }
        let found = scan_image(&img);
        println!("natives found: {}", found.len());
        assert!(found.len() > 1000, "only {} natives found", found.len());

        let Ok(profile) = std::env::var("X3VICE_NATIVE_PROFILE") else { return };
        let text = std::fs::read_to_string(profile).expect("read profile");
        let hex = |s: &str, key: &str| {
            let v = s.split(key).nth(1)?.split('"').nth(1)?;
            u64::from_str_radix(v.trim_start_matches("0x"), 16).ok()
        };
        let (mut listed, mut same, mut missed) = (0, 0, Vec::new());
        for entry in text.split("\"hash\"").skip(1) {
            let entry = format!("\"hash\"{entry}");
            let (Some(hash), Some(rva)) = (hex(&entry, "\"hash\""), hex(&entry, "\"rva\"")) else { continue };
            listed += 1;
            if found.get(&hash) == Some(&(rva as u32)) {
                same += 1;
            } else if missed.len() < 8 {
                missed.push(format!("{hash:#x}@{rva:#x} scan={:x?} entry={:02x?}", found.get(&hash), &img[rva as usize..rva as usize + 24]));
            }
        }
        println!("profile lists {listed}, scan agrees on {same}");
        for m in &missed {
            println!("  missed {m}");
        }
        assert_eq!(listed, same, "the scan disagrees with the profile");
    }
}
