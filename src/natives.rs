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
struct Cells([u64; 32]);

pub const MAX_ARGS: usize = 32;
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

/// The lock every native handler takes around its body, and the function that releases it, as
/// RVAs. A handler opens with `lea r64, [rip+lock]`, `call acquire` and leaves through a call or
/// jump to `release`; both are read out of the handlers' own code, so no address is fixed. The
/// lock and release are the ones most handlers agree on. (The idea of recovering the lock after a
/// fault is ScriptHook VI's; this is our own reading of the handlers.)
pub fn find_lock(img: &[u8], table: &HashMap<u64, u32>) -> Option<(u32, u32)> {
    let rel = |at: usize| u32_at(img, at).map(|r| i64::from(r as i32));
    let mut sites: HashMap<(i64, i64), HashMap<i64, u32>> = HashMap::new();
    for &rva in table.values().take(800) {
        let rva = rva as usize;
        let Some(code) = img.get(rva..rva + 512) else { continue };
        // `lea r64, [rip+disp32]` (REX.W, 8D, mod 00 rm 101), then `call rel32` within 8 bytes.
        let found = (0..48).find_map(|i| {
            let lea = (code[i] == 0x48 || code[i] == 0x4C) && code[i + 1] == 0x8D && code[i + 2] & 0xC7 == 0x05;
            let call = (i + 7..=i + 15).find(|&j| code[j] == 0xE8)?;
            lea.then_some((i, call))
        });
        let Some((i, j)) = found else { continue };
        let (Some(disp), Some(to)) = (rel(rva + i + 3), rel(rva + j + 1)) else { continue };
        let lock = (rva + i + 7) as i64 + disp;
        let acquire = (rva + j + 5) as i64 + to;
        let targets = sites.entry((lock, acquire)).or_default();
        let mut seen = Vec::new();
        for k in j + 5..code.len() - 5 {
            if code[k] == 0xE8 || code[k] == 0xE9 {
                let t = (rva + k + 5) as i64 + rel(rva + k + 1).unwrap_or(0);
                if t != acquire && !seen.contains(&t) {
                    seen.push(t);
                    *targets.entry(t).or_default() += 1;
                }
            }
        }
    }
    let ((lock, _), targets) = sites.into_iter().max_by_key(|(_, t)| t.values().copied().max().unwrap_or(0))?;
    let (&release, &votes) = targets.iter().max_by_key(|(_, n)| **n)?;
    let inside = |v: i64| v > 0 && (v as usize) < img.len();
    (votes >= 16 && inside(lock) && inside(release)).then_some((lock as u32, release as u32))
}

static TABLE: OnceLock<(usize, HashMap<u64, u32>)> = OnceLock::new();
/// The native lock and its release function in the running title (addresses), if found.
static LOCK: OnceLock<Option<(usize, usize)>> = OnceLock::new();
/// How many native calls have faulted, and the last one's hash and exception code.
static FAULTS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static LAST_FAULT: std::sync::Mutex<Option<(u64, u32)>> = std::sync::Mutex::new(None);

/// The native that faulted last and its exception code, once; `None` if none has since the last call.
pub fn take_fault() -> Option<(u64, u32)> {
    LAST_FAULT.lock().ok()?.take()
}

/// How many native calls have faulted and been recovered from.
pub fn fault_count() -> u32 {
    FAULTS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Runs a handler so that a hardware fault inside it comes back as an error instead of ending
/// the game: a vectored handler puts the thread back where it was before the call.
#[cfg(windows)]
mod guard {
    use std::cell::Cell;
    use std::sync::Once;
    use windows_sys::Win32::System::Diagnostics::Debug::{
        AddVectoredExceptionHandler, CONTEXT, EXCEPTION_POINTERS, RtlCaptureContext,
    };

    thread_local! {
        static SAVED: Cell<*const CONTEXT> = const { Cell::new(std::ptr::null()) };
        static FAULT: Cell<u32> = const { Cell::new(0) };
    }

    unsafe extern "system" fn on_exception(info: *mut EXCEPTION_POINTERS) -> i32 {
        // SAFETY: the system passes valid pointers for the duration of the call.
        let code = unsafe { (*(*info).ExceptionRecord).ExceptionCode } as u32;
        // Access violation, illegal instruction, integer divide by zero, privileged instruction.
        if !matches!(code, 0xC000_0005 | 0xC000_001D | 0xC000_0094 | 0xC000_0096) {
            return 0; // not ours: keep searching
        }
        let saved = SAVED.with(|s| s.replace(std::ptr::null()));
        if saved.is_null() {
            return 0; // this thread is not inside a guarded native call
        }
        FAULT.with(|f| f.set(code));
        // SAFETY: `saved` points at the context captured in `call`, whose frame is still live.
        unsafe { *(*info).ContextRecord = *saved };
        -1 // continue execution, from where the context was captured
    }

    /// Calls `handler(arg)`. `Err(code)` if it faulted.
    ///
    /// # Safety
    /// `handler` must be a function taking one pointer argument.
    #[inline(never)]
    pub unsafe fn call(handler: usize, arg: *mut core::ffi::c_void) -> Result<(), u32> {
        static INSTALL: Once = Once::new();
        // SAFETY: registering a handler; it only acts on threads inside `call`.
        INSTALL.call_once(|| unsafe {
            AddVectoredExceptionHandler(1, Some(on_exception));
        });
        // SAFETY: an all-zero CONTEXT is a valid value to capture into.
        let mut saved: CONTEXT = unsafe { std::mem::zeroed() };
        FAULT.with(|f| f.set(0));
        // SAFETY: plain capture. Execution comes back to the next line a second time if the
        // handler faults, with FAULT set: nothing between here and the check may live in a register.
        unsafe { RtlCaptureContext(&mut saved) };
        let fault = FAULT.with(|f| f.get());
        if fault != 0 {
            return Err(fault);
        }
        SAVED.with(|s| s.set(&saved));
        // SAFETY: the caller vouches for `handler`.
        unsafe {
            let f: extern "system" fn(*mut core::ffi::c_void) = std::mem::transmute(handler);
            f(arg);
        }
        SAVED.with(|s| s.set(std::ptr::null()));
        Ok(())
    }
}

/// How deep this thread holds the native lock (0 if it does not).
#[cfg(windows)]
fn lock_depth(lock: usize) -> u32 {
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    // The owner's thread id is the high half of the lock's first qword; the depth is at +16.
    let owner = crate::trainer::safe_read::<u64>(lock).map_or(u32::MAX, |v| (v >> 32) as u32);
    // SAFETY: plain query.
    if owner != unsafe { GetCurrentThreadId() } {
        return 0;
    }
    crate::trainer::safe_read::<u32>(lock + 16).unwrap_or(0)
}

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

/// Finds the title without knowing anything about its build: the mapped executable image of
/// 64 MiB or more that holds natives. Scans it once and returns its base and a copy of the
/// image (for the signature scan); `None` while the title is not mapped yet.
#[cfg(windows)]
pub fn attach() -> Option<(usize, Vec<u8>)> {
    use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEMORY_BASIC_INFORMATION, VirtualQuery};
    let read = |a: usize| crate::trainer::safe_read::<u32>(a);
    let mut at = 0x10000usize;
    while at < 0x7FFF_FFFF_0000 {
        let mut mbi: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
        // SAFETY: plain query of our own address space.
        if unsafe { VirtualQuery(at as *const _, &mut mbi, std::mem::size_of_val(&mbi)) } == 0 {
            break;
        }
        let base = mbi.BaseAddress as usize;
        at = base + mbi.RegionSize.max(0x1000);
        if mbi.State != MEM_COMMIT || base & 0xFFFF != 0 || read(base).map(|v| v as u16) != Some(0x5A4D) {
            continue;
        }
        let size = read(base + 0x3C)
            .filter(|nt| *nt < 0x1000 && read(base + *nt as usize) == Some(0x0000_4550))
            .and_then(|nt| read(base + nt as usize + 24 + 56))
            .map_or(0, |s| s as usize);
        if size < 64 << 20 {
            continue;
        }
        let img = copy_image(base, size);
        let table = scan_image(&img);
        if table.len() > 1000 {
            let lock = find_lock(&img, &table).map(|(l, r)| (base + l as usize, base + r as usize));
            let _ = LOCK.set(lock);
            let _ = TABLE.set((base, table));
            return Some((base, img));
        }
    }
    None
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
    let mut cells = Cells([0; 32]);
    cells.0[..args.len()].copy_from_slice(args);
    let mut result = Cells([0; 32]);
    let mut ctx = CallCtx {
        args: cells.0.as_mut_ptr(),
        result: result.0.as_mut_ptr(),
        arg_count: args.len() as i32,
        reserved: 0,
    };
    let lock = LOCK.get().copied().flatten();
    let depth = lock.map_or(0, |(l, _)| lock_depth(l));
    // SAFETY: `handler` is a native handler found by its embedded hash; the caller vouches
    // for the thread and the arguments.
    let ran = unsafe { guard::call(handler, (&mut ctx as *mut CallCtx).cast()) };
    if let Err(code) = ran {
        // The handler faulted while holding the game's native lock: every other thread that
        // calls a native would wait on it for ever. Give back what this call took.
        if let Some((l, release)) = lock {
            // SAFETY: the title's own release function, on the lock this thread holds.
            let release: extern "system" fn(usize) = unsafe { std::mem::transmute(release) };
            for _ in 0..16 {
                if lock_depth(l) <= depth {
                    break;
                }
                release(l);
            }
        }
        FAULTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if let Ok(mut last) = LAST_FAULT.lock() {
            *last = Some((hash, code));
        }
        return None;
    }
    Some([result.0[0], result.0[1], result.0[2], result.0[3]])
}

/// One argument of a native, as VISE's signatures name them (`i32`, `u32`, `f32`, `b`, `h`, `v3`).
#[derive(Clone, Copy, Debug)]
pub enum Arg {
    /// An integer or a hash (`i32`, `u32`, `u64`): one cell.
    I(i64),
    /// `f32`: its bits in the low half of one cell, never converted to an integer.
    F(f32),
    /// `b`: one cell, 0 or 1.
    B(bool),
    /// `h`, an entity handle: two cells.
    H([u64; 2]),
    /// `v3`: two cells, x and y packed into the first, z in the second.
    V([f32; 3]),
    /// A pointer the native reads or writes through (`Any*`, `int*`, a handle by reference):
    /// one cell. Point it at a local that outlives the call, e.g. `Arg::P(&mut out as *mut _ as usize)`.
    P(usize),
}

/// The argument cells for `args`, in order.
pub fn cells(args: &[Arg]) -> Vec<u64> {
    let mut out = Vec::with_capacity(args.len() * 2);
    for a in args {
        match *a {
            Arg::I(v) => out.push(v as u64),
            Arg::F(v) => out.push(u64::from(v.to_bits())),
            Arg::B(v) => out.push(u64::from(v)),
            Arg::P(p) => out.push(p as u64),
            Arg::H(h) => out.extend(h),
            Arg::V([x, y, z]) => {
                out.push(u64::from(x.to_bits()) | u64::from(y.to_bits()) << 32);
                out.push(u64::from(z.to_bits()));
            }
        }
    }
    out
}

/// Calls a native on the game tick. `None` if this build has no such native.
/// Only for code that runs on the game's main tick (the `MainThreadCmd` handlers and loops).
pub fn call(hash: u64, args: &[Arg]) -> Option<[u64; 4]> {
    // SAFETY: the caller is on the game tick and passes the arguments the native documents.
    unsafe { invoke(hash, &cells(args)) }
}

/// A returned `f32`, `b`, `h` or `v3`, read out of the result cells.
pub fn ret_f32(r: [u64; 4]) -> f32 {
    f32::from_bits(r[0] as u32)
}
pub fn ret_bool(r: [u64; 4]) -> bool {
    r[0] as u32 != 0
}
pub fn ret_handle(r: [u64; 4]) -> [u64; 2] {
    [r[0], r[1]]
}
pub fn ret_v3(r: [u64; 4]) -> [f32; 3] {
    [f32::from_bits(r[0] as u32), f32::from_bits((r[0] >> 32) as u32), f32::from_bits(r[1] as u32)]
}

/// Which native stands in for which `rvas.json` key, from `x3viceStuff/natives.txt`
/// (`key`, hash, `on` or `try`, name; tab-separated).
fn routes() -> &'static HashMap<String, (u64, bool)> {
    static ROUTES: OnceLock<HashMap<String, (u64, bool)>> = OnceLock::new();
    ROUTES.get_or_init(|| {
        let path = crate::config::resolve_stuff_dir().join("natives.txt");
        parse_routes(&std::fs::read_to_string(path).unwrap_or_default())
    })
}

fn parse_routes(text: &str) -> HashMap<String, (u64, bool)> {
    text.lines()
        // A route marked `off` is kept in the file but never used.
        .filter(|l| !l.starts_with('#') && l.split('\t').nth(2) != Some("off"))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let hash = u64::from_str_radix(f.get(1)?.trim_start_matches("0x"), 16).ok()?;
            Some((f[0].to_owned(), (hash, f.get(2) == Some(&"on"))))
        })
        .collect()
}

/// The native to use for the feature behind `rvas.json` key `key`, whose address in this
/// build is `rva` (0 = not found). Natives come first: any routed native this build has is
/// used. `X3VICE_NATIVES=verified` uses only those marked `on` (seen working in the game)
/// unless the address is missing, and `X3VICE_NATIVES=off` uses none.
pub fn prefer(key: &str, rva: u64) -> Option<u64> {
    static MODE: OnceLock<String> = OnceLock::new();
    let mode = MODE.get_or_init(|| std::env::var("X3VICE_NATIVES").unwrap_or_default());
    let &(hash, on) = routes().get(key)?;
    let wanted = match mode.as_str() {
        "off" => false,
        "verified" => on || rva == 0,
        _ => true,
    };
    (wanted && handler(hash).is_some()).then_some(hash)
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

/// An executable file laid out as the loader maps it, for tests that scan a real one.
#[cfg(test)]
pub(crate) fn map_file(file: &[u8]) -> Vec<u8> {
    let nt = u32_at(file, 0x3C).unwrap() as usize;
    let sections = u16::from_le_bytes(file[nt + 6..nt + 8].try_into().unwrap()) as usize;
    let opt_size = u16::from_le_bytes(file[nt + 20..nt + 22].try_into().unwrap()) as usize;
    let size_of_image = u32_at(file, nt + 24 + 56).unwrap() as usize;
    let headers = u32_at(file, nt + 24 + 60).unwrap() as usize;
    let mut img = vec![0u8; size_of_image];
    img[..headers].copy_from_slice(&file[..headers]);
    for s in 0..sections {
        let h = nt + 24 + opt_size + s * 40;
        let (va, raw_len, raw) = (
            u32_at(file, h + 12).unwrap() as usize,
            u32_at(file, h + 16).unwrap() as usize,
            u32_at(file, h + 20).unwrap() as usize,
        );
        let n = raw_len.min(file.len().saturating_sub(raw)).min(size_of_image - va);
        img[va..va + n].copy_from_slice(&file[raw..raw + n]);
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_arguments_as_the_title_reads_them() {
        let c = cells(&[Arg::H([7, 9]), Arg::V([1.0, 2.0, 3.0]), Arg::B(true), Arg::F(0.5), Arg::I(-1)]);
        assert_eq!(c[..2], [7, 9]);
        assert_eq!(c[2], u64::from(1.0f32.to_bits()) | u64::from(2.0f32.to_bits()) << 32);
        assert_eq!(c[3..], [u64::from(3.0f32.to_bits()), 1, u64::from(0.5f32.to_bits()), u64::MAX]);
        assert_eq!(ret_v3([c[2], c[3], 0, 0]), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn reads_the_routing_file() {
        let r = parse_routes("# key\thash\tstatus\tname\nveh_fix\t0x10\ton\tVEHICLE::X\nveh_wash\t0x20\ttry\tVEHICLE::Y\n");
        assert_eq!(r["veh_fix"], (0x10, true));
        assert_eq!(r["veh_wash"], (0x20, false));
    }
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
        let img = map_file(&std::fs::read(path).expect("read exe"));
        let found = scan_image(&img);
        println!("natives found: {}", found.len());
        println!("native lock and release: {:x?}", find_lock(&img, &found));
        if crate::signatures::build_of(&img) == (0x6af7_83d4, 0x0b06_d000) {
            // What our native-hook library has for 1.0.2.1.
            assert_eq!(find_lock(&img, &found), Some((0x0AAD_44E0, 0x04D9_DAB0)));
        }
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
