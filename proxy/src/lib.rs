//! Universal DirectX 12 `dxgi.dll` drop-in proxy for `menyoo-dx12`.
//!
//! Drop `dxgi.dll` + `menyooStuff/` next to any DirectX 12 Windows `.exe`:
//! - Transparently forwards all 19 `System32\dxgi.dll` exports with zero ABI loss.
//! - Intercepts DX12 swapchain creation via COM vtable hooking (`CreateSwapChain` /
//!   `CreateSwapChainForHwnd`) to capture the live `ID3D12CommandQueue` & `ID3D12Device`.
//! - Composites Vision Hax Post-FX and the Menyoo DX12 overlay directly inside `Present` /
//!   `Present1` with ~0.00 ms GPU overhead whenever the menu & HUD are hidden.
//! - Subclasses the swapchain `HWND` to forward `WM_MOUSEWHEEL` smoothly.
//! - Automatically detects the target image base when a local `menyooStuff/rvas.json` is present.

#![cfg(all(windows, target_arch = "x86_64"))]

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, Once, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_FENCE_FLAG_NONE, D3D12_RESOURCE_BARRIER,
    D3D12_RESOURCE_BARRIER_0, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
    D3D12_RESOURCE_BARRIER_FLAG_NONE, D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
    D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATES,
    D3D12_RESOURCE_TRANSITION_BARRIER, ID3D12CommandAllocator, ID3D12CommandList,
    ID3D12CommandQueue, ID3D12Device, ID3D12Fence, ID3D12GraphicsCommandList, ID3D12Resource,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT, DXGI_FORMAT_B8G8R8A8_TYPELESS, DXGI_FORMAT_B8G8R8A8_UNORM,
    DXGI_FORMAT_R8G8B8A8_TYPELESS, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R10G10B10A2_TYPELESS,
    DXGI_FORMAT_R10G10B10A2_UNORM, DXGI_FORMAT_R16G16B16A16_FLOAT,
    DXGI_FORMAT_R16G16B16A16_TYPELESS,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_PRESENT_PARAMETERS, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_CHAIN_DESC1, IDXGIFactory2,
    IDXGISwapChain1, IDXGISwapChain3,
};
use windows::core::{GUID, HRESULT, IUnknown, Interface};
use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::{
    DisableThreadLibraryCalls, GetModuleFileNameW, GetProcAddress, LoadLibraryW,
};
use windows_sys::Win32::System::Memory::{PAGE_READWRITE, VirtualProtect};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::{CreateEventW, INFINITE, WaitForSingleObject};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, GWLP_WNDPROC, SetWindowLongPtrW, WM_MOUSEWHEEL,
};

const NUM_ALLOCS: usize = 4;

static DLL_HMODULE: AtomicUsize = AtomicUsize::new(0);
static DLL_DIR: OnceLock<PathBuf> = OnceLock::new();
static REAL_DXGI: AtomicUsize = AtomicUsize::new(0);
static INIT_EXPORTS_ONCE: Once = Once::new();
static PROXY_BOOTED: Once = Once::new();
static BASE_SCAN_STARTED: AtomicBool = AtomicBool::new(false);

// Cached real System32\dxgi.dll export addresses for our 3 hooked + 16 pass-through entry points.
static FN_CREATE_FACTORY: AtomicUsize = AtomicUsize::new(0);
static FN_CREATE_FACTORY1: AtomicUsize = AtomicUsize::new(0);
static FN_CREATE_FACTORY2: AtomicUsize = AtomicUsize::new(0);

static mut PASSTHRU_APPLY_COMPAT: usize = 0;
static mut PASSTHRU_COMPAT_STRING: usize = 0;
static mut PASSTHRU_COMPAT_VALUE: usize = 0;
static mut PASSTHRU_D3D10_CREATE_DEV: usize = 0;
static mut PASSTHRU_D3D10_CREATE_LAYERED: usize = 0;
static mut PASSTHRU_D3D10_GET_LAYERED_SZ: usize = 0;
static mut PASSTHRU_D3D10_REG_LAYERS: usize = 0;
static mut PASSTHRU_DECLARE_REMOVAL: usize = 0;
static mut PASSTHRU_DUMP_JOURNAL: usize = 0;
static mut PASSTHRU_GET_DEBUG_IF1: usize = 0;
static mut PASSTHRU_REPORT_ADAPTER: usize = 0;
static mut PASSTHRU_PIX_BEGIN: usize = 0;
static mut PASSTHRU_PIX_END: usize = 0;
static mut PASSTHRU_PIX_STATE: usize = 0;
static mut PASSTHRU_SET_APPCOMPAT: usize = 0;
static mut PASSTHRU_UPDATE_HMD: usize = 0;

extern "system" fn init_real_dxgi_exports() {
    INIT_EXPORTS_ONCE.call_once(|| {
        // Resolve the folder containing this proxy DLL (safe outside DllMain).
        let hmod = DLL_HMODULE.load(Ordering::Relaxed);
        if hmod != 0 {
            let mut buf = [0u16; 1024];
            let len = unsafe {
                GetModuleFileNameW(hmod as *mut c_void, buf.as_mut_ptr(), buf.len() as u32) as usize
            };
            if len > 0 && len < buf.len() {
                let path = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
                if let Some(parent) = path.parent() {
                    let _ = DLL_DIR.set(parent.to_path_buf());
                }
            }
        }

        // Load genuine `%SystemRoot%\System32\dxgi.dll` so we never recurse into ourselves.
        let mut sys = [0u16; 512];
        let n = unsafe { GetSystemDirectoryW(sys.as_mut_ptr(), sys.len() as u32) as usize };
        if n == 0 || n >= sys.len() - 12 {
            return;
        }
        let mut wide: Vec<u16> = sys[..n].to_vec();
        for ch in "\\dxgi.dll\0".encode_utf16() {
            wide.push(ch);
        }
        let h = unsafe { LoadLibraryW(wide.as_ptr()) };
        if h.is_null() {
            return;
        }
        REAL_DXGI.store(h as usize, Ordering::Release);

        let resolve = |name: &[u8]| -> usize {
            unsafe { GetProcAddress(h, name.as_ptr()).map_or(0, |f| f as usize) }
        };
        FN_CREATE_FACTORY.store(resolve(b"CreateDXGIFactory\0"), Ordering::Release);
        FN_CREATE_FACTORY1.store(resolve(b"CreateDXGIFactory1\0"), Ordering::Release);
        FN_CREATE_FACTORY2.store(resolve(b"CreateDXGIFactory2\0"), Ordering::Release);

        unsafe {
            PASSTHRU_APPLY_COMPAT = resolve(b"ApplyCompatResolutionQuirking\0");
            PASSTHRU_COMPAT_STRING = resolve(b"CompatString\0");
            PASSTHRU_COMPAT_VALUE = resolve(b"CompatValue\0");
            PASSTHRU_D3D10_CREATE_DEV = resolve(b"DXGID3D10CreateDevice\0");
            PASSTHRU_D3D10_CREATE_LAYERED = resolve(b"DXGID3D10CreateLayeredDevice\0");
            PASSTHRU_D3D10_GET_LAYERED_SZ = resolve(b"DXGID3D10GetLayeredDeviceSize\0");
            PASSTHRU_D3D10_REG_LAYERS = resolve(b"DXGID3D10RegisterLayers\0");
            PASSTHRU_DECLARE_REMOVAL = resolve(b"DXGIDeclareAdapterRemovalSupport\0");
            PASSTHRU_DUMP_JOURNAL = resolve(b"DXGIDumpJournal\0");
            PASSTHRU_GET_DEBUG_IF1 = resolve(b"DXGIGetDebugInterface1\0");
            PASSTHRU_REPORT_ADAPTER = resolve(b"DXGIReportAdapterConfiguration\0");
            PASSTHRU_PIX_BEGIN = resolve(b"PIXBeginCapture\0");
            PASSTHRU_PIX_END = resolve(b"PIXEndCapture\0");
            PASSTHRU_PIX_STATE = resolve(b"PIXGetCaptureState\0");
            PASSTHRU_SET_APPCOMPAT = resolve(b"SetAppCompatStringPointer\0");
            PASSTHRU_UPDATE_HMD = resolve(b"UpdateHMDEmulationStatus\0");
        }
    });
}

/// Generates a zero-ABI-overhead x64 tail-jump trampoline for pass-through DXGI exports.
/// Preserves all integer & XMM argument registers and stack slots cleanly, even if invoked
/// before `CreateDXGIFactory*` initializes the dispatch table.
macro_rules! dxgi_passthru {
    ($export:ident, $slot:ident) => {
        #[unsafe(no_mangle)]
        #[unsafe(naked)]
        pub unsafe extern "system" fn $export() {
            core::arch::naked_asm!(
                "mov rax, qword ptr [rip + {slot}]",
                "test rax, rax",
                "jnz 2f",
                // Save Win64 volatile argument registers & 16-byte align stack for lazy init.
                "sub rsp, 0x68",
                "mov qword ptr [rsp + 0x20], rcx",
                "mov qword ptr [rsp + 0x28], rdx",
                "mov qword ptr [rsp + 0x30], r8",
                "mov qword ptr [rsp + 0x38], r9",
                "movdqu xmmword ptr [rsp + 0x40], xmm0",
                "movdqu xmmword ptr [rsp + 0x50], xmm1",
                "call {init}",
                "mov rcx, qword ptr [rsp + 0x20]",
                "mov rdx, qword ptr [rsp + 0x28]",
                "mov r8,  qword ptr [rsp + 0x30]",
                "mov r9,  qword ptr [rsp + 0x38]",
                "movdqu xmm0, xmmword ptr [rsp + 0x40]",
                "movdqu xmm1, xmmword ptr [rsp + 0x50]",
                "add rsp, 0x68",
                "mov rax, qword ptr [rip + {slot}]",
                "test rax, rax",
                "jz 3f",
                "2:",
                "jmp rax",
                "3:",
                "mov eax, 0x80004001", // E_NOTIMPL fallback
                "ret",
                slot = sym $slot,
                init = sym init_real_dxgi_exports,
            );
        }
    };
}

dxgi_passthru!(ApplyCompatResolutionQuirking, PASSTHRU_APPLY_COMPAT);
dxgi_passthru!(CompatString, PASSTHRU_COMPAT_STRING);
dxgi_passthru!(CompatValue, PASSTHRU_COMPAT_VALUE);
dxgi_passthru!(DXGID3D10CreateDevice, PASSTHRU_D3D10_CREATE_DEV);
dxgi_passthru!(DXGID3D10CreateLayeredDevice, PASSTHRU_D3D10_CREATE_LAYERED);
dxgi_passthru!(DXGID3D10GetLayeredDeviceSize, PASSTHRU_D3D10_GET_LAYERED_SZ);
dxgi_passthru!(DXGID3D10RegisterLayers, PASSTHRU_D3D10_REG_LAYERS);
dxgi_passthru!(DXGIDeclareAdapterRemovalSupport, PASSTHRU_DECLARE_REMOVAL);
dxgi_passthru!(DXGIDumpJournal, PASSTHRU_DUMP_JOURNAL);
dxgi_passthru!(DXGIGetDebugInterface1, PASSTHRU_GET_DEBUG_IF1);
dxgi_passthru!(DXGIReportAdapterConfiguration, PASSTHRU_REPORT_ADAPTER);
dxgi_passthru!(PIXBeginCapture, PASSTHRU_PIX_BEGIN);
dxgi_passthru!(PIXEndCapture, PASSTHRU_PIX_END);
dxgi_passthru!(PIXGetCaptureState, PASSTHRU_PIX_STATE);
dxgi_passthru!(SetAppCompatStringPointer, PASSTHRU_SET_APPCOMPAT);
dxgi_passthru!(UpdateHMDEmulationStatus, PASSTHRU_UPDATE_HMD);

// ---------------------------------------------------------------------------
// DllMain (strictly loader-lock safe)
// ---------------------------------------------------------------------------

#[unsafe(no_mangle)]
pub extern "system" fn DllMain(hinst: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    if reason == 1 {
        // DLL_PROCESS_ATTACH
        DLL_HMODULE.store(hinst as usize, Ordering::Relaxed);
        unsafe {
            let _ = DisableThreadLibraryCalls(hinst);
        }
    }
    1
}

// ---------------------------------------------------------------------------
// Hooked DXGI Factory Creators
// ---------------------------------------------------------------------------

type CreateDxgiFactoryFn = unsafe extern "system" fn(*const GUID, *mut *mut c_void) -> HRESULT;
type CreateDxgiFactory2Fn =
    unsafe extern "system" fn(u32, *const GUID, *mut *mut c_void) -> HRESULT;

#[unsafe(no_mangle)]
pub unsafe extern "system" fn CreateDXGIFactory(
    riid: *const GUID,
    pp_factory: *mut *mut c_void,
) -> HRESULT {
    init_real_dxgi_exports();
    let ptr = FN_CREATE_FACTORY.load(Ordering::Acquire);
    if ptr == 0 {
        return HRESULT(-2147467259i32); // E_FAIL
    }
    let f: CreateDxgiFactoryFn = unsafe { std::mem::transmute(ptr) };
    let hr = unsafe { f(riid, pp_factory) };
    if hr.is_ok() && !pp_factory.is_null() {
        let fac = unsafe { *pp_factory };
        if !fac.is_null() {
            hook_factory_vtable(fac);
        }
    }
    hr
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn CreateDXGIFactory1(
    riid: *const GUID,
    pp_factory: *mut *mut c_void,
) -> HRESULT {
    init_real_dxgi_exports();
    let ptr = FN_CREATE_FACTORY1.load(Ordering::Acquire);
    if ptr == 0 {
        return HRESULT(-2147467259i32);
    }
    let f: CreateDxgiFactoryFn = unsafe { std::mem::transmute(ptr) };
    let hr = unsafe { f(riid, pp_factory) };
    if hr.is_ok() && !pp_factory.is_null() {
        let fac = unsafe { *pp_factory };
        if !fac.is_null() {
            hook_factory_vtable(fac);
        }
    }
    hr
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn CreateDXGIFactory2(
    flags: u32,
    riid: *const GUID,
    pp_factory: *mut *mut c_void,
) -> HRESULT {
    init_real_dxgi_exports();
    let ptr = FN_CREATE_FACTORY2.load(Ordering::Acquire);
    if ptr == 0 {
        return HRESULT(-2147467259i32);
    }
    let f: CreateDxgiFactory2Fn = unsafe { std::mem::transmute(ptr) };
    let hr = unsafe { f(flags, riid, pp_factory) };
    if hr.is_ok() && !pp_factory.is_null() {
        let fac = unsafe { *pp_factory };
        if !fac.is_null() {
            hook_factory_vtable(fac);
        }
    }
    hr
}

// ---------------------------------------------------------------------------
// COM Vtable Hooks (Factory -> SwapChain -> Present / Present1 / ResizeBuffers)
// ---------------------------------------------------------------------------

type CreateSwapChainFn = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    *mut DXGI_SWAP_CHAIN_DESC,
    *mut *mut c_void,
) -> HRESULT;

type CreateSwapChainForHwndFn = unsafe extern "system" fn(
    *mut c_void,
    *mut c_void,
    HWND,
    *const DXGI_SWAP_CHAIN_DESC1,
    *const c_void,
    *mut c_void,
    *mut *mut c_void,
) -> HRESULT;

type PresentFn = unsafe extern "system" fn(*mut c_void, u32, u32) -> HRESULT;
type Present1Fn =
    unsafe extern "system" fn(*mut c_void, u32, u32, *const DXGI_PRESENT_PARAMETERS) -> HRESULT;
type ResizeBuffersFn =
    unsafe extern "system" fn(*mut c_void, u32, u32, u32, DXGI_FORMAT, u32) -> HRESULT;

#[derive(Default)]
struct VtableHooks {
    factory_create_sc: HashMap<usize, usize>,
    factory_create_sc_hwnd: HashMap<usize, usize>,
    sc_present: HashMap<usize, usize>,
    sc_present1: HashMap<usize, usize>,
    sc_resize: HashMap<usize, usize>,
}

static VTABLE_HOOKS: OnceLock<Mutex<VtableHooks>> = OnceLock::new();

fn vtable_hooks() -> &'static Mutex<VtableHooks> {
    VTABLE_HOOKS.get_or_init(|| Mutex::new(VtableHooks::default()))
}

unsafe fn patch_vtable_slot(vtable: *mut usize, slot: usize, hook_fn: usize) -> Option<usize> {
    let slot_ptr = unsafe { vtable.add(slot) };
    let orig = unsafe { *slot_ptr };
    if orig == hook_fn || orig == 0 {
        return None;
    }
    let mut old_prot = 0u32;
    let ok = unsafe {
        VirtualProtect(
            slot_ptr.cast(),
            std::mem::size_of::<usize>(),
            PAGE_READWRITE,
            &mut old_prot,
        ) != 0
    };
    if !ok {
        return None;
    }
    unsafe {
        std::ptr::write_volatile(slot_ptr, hook_fn);
        let mut tmp = 0u32;
        let _ = VirtualProtect(
            slot_ptr.cast(),
            std::mem::size_of::<usize>(),
            old_prot,
            &mut tmp,
        );
    }
    Some(orig)
}

fn hook_factory_vtable(factory_raw: *mut c_void) {
    let Ok(mut hooks) = vtable_hooks().lock() else {
        return;
    };
    let vtable = unsafe { *(factory_raw as *const *mut usize) };
    if vtable.is_null() {
        return;
    }
    let vt_key = vtable as usize;

    // Slot 10: IDXGIFactory::CreateSwapChain
    if !hooks.factory_create_sc.contains_key(&vt_key) {
        if let Some(orig) =
            unsafe { patch_vtable_slot(vtable, 10, hooked_create_swapchain as *const () as usize) }
        {
            hooks.factory_create_sc.insert(vt_key, orig);
        }
    }

    // Check if the factory implements IDXGIFactory2 (Slot 15: CreateSwapChainForHwnd).
    let unk = unsafe { IUnknown::from_raw_borrowed(&factory_raw) };
    if let Some(unk) = unk
        && let Ok(fac2) = unk.cast::<IDXGIFactory2>()
    {
        let vt2 = unsafe { *(fac2.as_raw() as *const *mut usize) };
        let vt2_key = vt2 as usize;
        if !vt2.is_null() && !hooks.factory_create_sc_hwnd.contains_key(&vt2_key) {
            if let Some(orig) = unsafe {
                patch_vtable_slot(
                    vt2,
                    15,
                    hooked_create_swapchain_for_hwnd as *const () as usize,
                )
            } {
                hooks.factory_create_sc_hwnd.insert(vt2_key, orig);
            }
        }
    }
}

thread_local! {
    static IN_CREATE_SC: Cell<bool> = const { Cell::new(false) };
    static IN_PRESENT: Cell<bool> = const { Cell::new(false) };
}

unsafe extern "system" fn hooked_create_swapchain(
    this: *mut c_void,
    p_device: *mut c_void,
    p_desc: *mut DXGI_SWAP_CHAIN_DESC,
    pp_swapchain: *mut *mut c_void,
) -> HRESULT {
    let vt_key = unsafe { *(this as *const usize) };
    let orig_ptr = vtable_hooks()
        .lock()
        .ok()
        .and_then(|h| h.factory_create_sc.get(&vt_key).copied())
        .unwrap_or(0);
    if orig_ptr == 0 {
        return HRESULT(-2147467259i32);
    }
    let orig: CreateSwapChainFn = unsafe { std::mem::transmute(orig_ptr) };

    let was_in = IN_CREATE_SC.with(|c| {
        let prev = c.get();
        c.set(true);
        prev
    });
    let hr = unsafe { orig(this, p_device, p_desc, pp_swapchain) };
    IN_CREATE_SC.with(|c| c.set(was_in));

    if !was_in && hr.is_ok() && !pp_swapchain.is_null() {
        let sc = unsafe { *pp_swapchain };
        let hwnd = if !p_desc.is_null() {
            unsafe { (*p_desc).OutputWindow.0 as HWND }
        } else {
            std::ptr::null_mut()
        };
        if !sc.is_null() && !p_device.is_null() {
            try_register_dx12_swapchain(sc, p_device, hwnd);
        }
    }
    hr
}

unsafe extern "system" fn hooked_create_swapchain_for_hwnd(
    this: *mut c_void,
    p_device: *mut c_void,
    hwnd: HWND,
    p_desc: *const DXGI_SWAP_CHAIN_DESC1,
    p_fs_desc: *const c_void,
    p_restrict: *mut c_void,
    pp_swapchain: *mut *mut c_void,
) -> HRESULT {
    let vt_key = unsafe { *(this as *const usize) };
    let orig_ptr = vtable_hooks()
        .lock()
        .ok()
        .and_then(|h| h.factory_create_sc_hwnd.get(&vt_key).copied())
        .unwrap_or(0);
    if orig_ptr == 0 {
        return HRESULT(-2147467259i32);
    }
    let orig: CreateSwapChainForHwndFn = unsafe { std::mem::transmute(orig_ptr) };

    let was_in = IN_CREATE_SC.with(|c| {
        let prev = c.get();
        c.set(true);
        prev
    });
    let hr = unsafe { orig(this, p_device, hwnd, p_desc, p_fs_desc, p_restrict, pp_swapchain) };
    IN_CREATE_SC.with(|c| c.set(was_in));

    if !was_in && hr.is_ok() && !pp_swapchain.is_null() {
        let sc = unsafe { *pp_swapchain };
        if !sc.is_null() && !p_device.is_null() {
            try_register_dx12_swapchain(sc, p_device, hwnd);
        }
    }
    hr
}

// ---------------------------------------------------------------------------
// Per-SwapChain DX12 Overlay Context
// ---------------------------------------------------------------------------

struct SwapChainOverlayCtx {
    device: ID3D12Device,
    queue: ID3D12CommandQueue,
    swapchain3: IDXGISwapChain3,
    allocs: [ID3D12CommandAllocator; NUM_ALLOCS],
    alloc_fence: [u64; NUM_ALLOCS],
    cmd_list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    fence_val: u64,
    fence_event: HANDLE,
    frame_idx: usize,
    fps_last_time: Instant,
    fps_frames: u32,
}

// SAFETY: Access is serialized through `SWAPCHAINS` mutex on the host render thread.
unsafe impl Send for SwapChainOverlayCtx {}

impl Drop for SwapChainOverlayCtx {
    fn drop(&mut self) {
        self.wait_idle();
        if !self.fence_event.0.is_null() {
            unsafe {
                let _ = CloseHandle(self.fence_event.0);
            }
        }
    }
}

impl SwapChainOverlayCtx {
    fn wait_for(&self, target: u64) {
        if target == 0 {
            return;
        }
        unsafe {
            if self.fence.GetCompletedValue() < target {
                if self.fence.SetEventOnCompletion(target, self.fence_event).is_ok() {
                    let _ = WaitForSingleObject(self.fence_event.0, INFINITE);
                }
            }
        }
    }

    fn wait_idle(&self) {
        self.wait_for(self.fence_val);
    }
}

static SWAPCHAINS: OnceLock<Mutex<HashMap<usize, SwapChainOverlayCtx>>> = OnceLock::new();

fn swapchains() -> &'static Mutex<HashMap<usize, SwapChainOverlayCtx>> {
    SWAPCHAINS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn boot_menyoo_proxy_once() {
    PROXY_BOOTED.call_once(|| {
        let stuff_dir = DLL_DIR.get().map(|d| d.join("menyooStuff"));
        if !menyoo_dx12::enable_proxy_mode(stuff_dir) {
            return;
        }
        // Start a lightweight background thread to auto-detect the target image base when
        // a local `menyooStuff/rvas.json` has `main_tick_callsite` configured.
        if !BASE_SCAN_STARTED.swap(true, Ordering::Relaxed) {
            let _ = std::thread::Builder::new()
                .name("menyoo-dx12-base-scan".into())
                .spawn(|| {
                    for _ in 0..180 {
                        let stuff = menyoo_dx12::config::resolve_stuff_dir();
                        let rvas = menyoo_dx12::trainer::RvaTable::load(&stuff);
                        if !rvas.loaded || rvas.main_tick_callsite == 0 {
                            std::thread::sleep(Duration::from_secs(2));
                            continue;
                        }
                        if let Some(base) = menyoo_dx12::auto_detect_title_image_base(&rvas) {
                            menyoo_dx12::set_title_image_base(base);
                            maybe_run_proxy_verify(base);
                            return;
                        }
                        std::thread::sleep(Duration::from_millis(500));
                    }
                    maybe_run_proxy_verify(0);
                });
        }
    });
}

/// Optional default-OFF self-check (`MENYOO_DX12_PROXY_VERIFY_DIR=<dir>`) that exercises
/// `RB + D-Pad Left` open/close/re-open and captures a GPU-composited PNG backbuffer proof.
fn maybe_run_proxy_verify(base: usize) {
    let Some(dir) = std::env::var_os("MENYOO_DX12_PROXY_VERIFY_DIR").filter(|v| !v.is_empty())
    else {
        return;
    };
    let dir = PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    // Wait briefly for first live game ticks & scene render.
    let deadline = Instant::now() + Duration::from_secs(45);
    while Instant::now() < deadline && menyoo_dx12::hook::tick_count() < 120 {
        std::thread::sleep(Duration::from_millis(250));
    }
    std::thread::sleep(Duration::from_secs(3));

    const RB_LEFT: u32 = 0x800 | 0x100;
    const BTN_A: u32 = 0x4;
    let wait_png = |name: &str| -> bool {
        let p = dir.join(name);
        let _ = std::fs::remove_file(&p);
        menyoo_dx12::gpu::request_composited_png(p.clone());
        let dl = Instant::now() + Duration::from_secs(12);
        while Instant::now() < dl && menyoo_dx12::gpu::composited_png_pending() {
            std::thread::sleep(Duration::from_millis(80));
        }
        p.is_file() && std::fs::metadata(&p).map_or(false, |m| m.len() > 20_000)
    };

    // 1. Open with RB + D-Pad Left, release, capture GPU backbuffer PNG.
    let open1 = menyoo_dx12::feed_gamepad_buttons(RB_LEFT, true);
    let _ = menyoo_dx12::feed_gamepad_buttons(0, true);
    std::thread::sleep(Duration::from_millis(600));
    let png1 = wait_png("proxy_01_main.png");

    // 2. Press A to enter Players submenu (shows live XYZ & hook status), capture PNG.
    let _ = menyoo_dx12::feed_gamepad_buttons(BTN_A, true);
    let _ = menyoo_dx12::feed_gamepad_buttons(0, true);
    std::thread::sleep(Duration::from_millis(700));
    let png2 = wait_png("proxy_02_players.png");

    // 3. Close with RB + D-Pad Left, release, and re-open with RB + D-Pad Left!
    let closed = !menyoo_dx12::feed_gamepad_buttons(RB_LEFT, true);
    let _ = menyoo_dx12::feed_gamepad_buttons(0, true);
    let reopen = menyoo_dx12::feed_gamepad_buttons(RB_LEFT, true);
    let _ = menyoo_dx12::feed_gamepad_buttons(0, true);
    let _ = menyoo_dx12::feed_gamepad_buttons(RB_LEFT, true);
    let _ = menyoo_dx12::feed_gamepad_buttons(0, true);

    let report = format!(
        "base={base:#x}\nhook_installed={}\nticks={}\nrb_left_open1={open1}\nrb_left_close={closed}\nrb_left_reopen={reopen}\npng1={png1}\npng2={png2}\n",
        menyoo_dx12::hook::is_installed(),
        menyoo_dx12::hook::tick_count(),
    );
    let _ = std::fs::write(dir.join("proxy_verify.txt"), report);
}

fn try_register_dx12_swapchain(sc_raw: *mut c_void, device_or_queue: *mut c_void, hwnd: HWND) {
    // Only attach to DirectX 12 swapchains (where `pDevice` is an `ID3D12CommandQueue`).
    let Some(dev_unk) = (unsafe { IUnknown::from_raw_borrowed(&device_or_queue) }) else {
        return;
    };
    let Ok(queue) = dev_unk.cast::<ID3D12CommandQueue>() else {
        return;
    };
    let mut device_opt: Option<ID3D12Device> = None;
    if unsafe { queue.GetDevice(&mut device_opt) }.is_err() {
        return;
    }
    let Some(device) = device_opt else {
        return;
    };
    let Some(sc_unk) = (unsafe { IUnknown::from_raw_borrowed(&sc_raw) }) else {
        return;
    };
    let Ok(swapchain3) = sc_unk.cast::<IDXGISwapChain3>() else {
        return;
    };

    boot_menyoo_proxy_once();

    // Create isolated command allocators, list & fence so we never interfere with host lists.
    let mut allocs_vec = Vec::with_capacity(NUM_ALLOCS);
    for _ in 0..NUM_ALLOCS {
        let Ok(a) = (unsafe {
            device.CreateCommandAllocator::<ID3D12CommandAllocator>(D3D12_COMMAND_LIST_TYPE_DIRECT)
        }) else {
            return;
        };
        allocs_vec.push(a);
    }
    let Ok(allocs): Result<[ID3D12CommandAllocator; NUM_ALLOCS], _> = allocs_vec.try_into() else {
        return;
    };
    let Ok(cmd_list) = (unsafe {
        device.CreateCommandList::<_, _, ID3D12GraphicsCommandList>(
            0,
            D3D12_COMMAND_LIST_TYPE_DIRECT,
            &allocs[0],
            None,
        )
    }) else {
        return;
    };
    let _ = unsafe { cmd_list.Close() };
    let Ok(fence) = (unsafe { device.CreateFence::<ID3D12Fence>(0, D3D12_FENCE_FLAG_NONE) }) else {
        return;
    };
    let ev_raw = unsafe { CreateEventW(std::ptr::null(), 0, 0, std::ptr::null()) };
    if ev_raw.is_null() {
        return;
    }

    if !hwnd.is_null() {
        install_wheel_subclass(hwnd);
    }

    // Hook IDXGISwapChain::Present (slot 8), ResizeBuffers (slot 13), and Present1 (slot 22).
    if let Ok(mut hooks) = vtable_hooks().lock() {
        let vt = unsafe { *(sc_raw as *const *mut usize) };
        let vt_key = vt as usize;
        if !vt.is_null() {
            if !hooks.sc_present.contains_key(&vt_key) {
                if let Some(orig) =
                    unsafe { patch_vtable_slot(vt, 8, hooked_present as *const () as usize) }
                {
                    hooks.sc_present.insert(vt_key, orig);
                }
            }
            if !hooks.sc_resize.contains_key(&vt_key) {
                if let Some(orig) =
                    unsafe { patch_vtable_slot(vt, 13, hooked_resize_buffers as *const () as usize) }
                {
                    hooks.sc_resize.insert(vt_key, orig);
                }
            }
        }
        if let Ok(sc1) = sc_unk.cast::<IDXGISwapChain1>() {
            let vt1 = unsafe { *(sc1.as_raw() as *const *mut usize) };
            let vt1_key = vt1 as usize;
            if !vt1.is_null() && !hooks.sc_present1.contains_key(&vt1_key) {
                if let Some(orig) =
                    unsafe { patch_vtable_slot(vt1, 22, hooked_present1 as *const () as usize) }
                {
                    hooks.sc_present1.insert(vt1_key, orig);
                }
            }
        }
    }

    if let Ok(mut map) = swapchains().lock() {
        map.insert(
            sc_raw as usize,
            SwapChainOverlayCtx {
                device,
                queue,
                swapchain3,
                allocs,
                alloc_fence: [0; NUM_ALLOCS],
                cmd_list,
                fence,
                fence_val: 0,
                fence_event: HANDLE(ev_raw),
                frame_idx: 0,
                fps_last_time: Instant::now(),
                fps_frames: 0,
            },
        );
    }
}

fn normalize_rtv_format(fmt: DXGI_FORMAT) -> DXGI_FORMAT {
    match fmt {
        DXGI_FORMAT_R8G8B8A8_TYPELESS => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => DXGI_FORMAT_B8G8R8A8_UNORM,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
        other => other,
    }
}

fn transition_barrier(
    res: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                pResource: unsafe { std::mem::transmute_copy(res) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}

fn composite_on_swapchain(sc_raw: *mut c_void) {
    menyoo_dx12::note_present_frame();

    let Ok(mut map) = swapchains().lock() else {
        return;
    };
    let Some(ctx) = map.get_mut(&(sc_raw as usize)) else {
        return;
    };

    // Keep live FPS/frametime HUD accurate without host code changes.
    ctx.fps_frames = ctx.fps_frames.saturating_add(1);
    let elapsed = ctx.fps_last_time.elapsed();
    if elapsed >= Duration::from_millis(250) {
        let secs = elapsed.as_secs_f32().max(0.001);
        let fps = ctx.fps_frames as f32 / secs;
        let frame_ms = 1000.0 / fps.max(0.1);
        let mut snap = menyoo_dx12::host_bridge::latest_perf();
        snap.fps = fps;
        snap.frame_ms = frame_ms;
        menyoo_dx12::host_bridge::update_perf(snap);
        ctx.fps_last_time = Instant::now();
        ctx.fps_frames = 0;
    }

    let want_postfx = menyoo_dx12::live_postfx_params().is_some();
    let want_overlay = menyoo_dx12::has_overlay_to_draw();
    if !want_postfx && !want_overlay {
        return;
    }

    let slot = ctx.frame_idx % NUM_ALLOCS;
    ctx.wait_for(ctx.alloc_fence[slot]);

    let back_idx = unsafe { ctx.swapchain3.GetCurrentBackBufferIndex() };
    let Ok(back) = (unsafe { ctx.swapchain3.GetBuffer::<ID3D12Resource>(back_idx) }) else {
        return;
    };
    let desc = unsafe { back.GetDesc() };
    let format = normalize_rtv_format(desc.Format);
    let size = (desc.Width as u32, desc.Height);
    if size.0 == 0 || size.1 == 0 {
        return;
    }

    if unsafe { ctx.allocs[slot].Reset() }.is_err() {
        return;
    }
    if unsafe { ctx.cmd_list.Reset(&ctx.allocs[slot], None) }.is_err() {
        return;
    }

    let b_in = transition_barrier(&back, D3D12_RESOURCE_STATE_PRESENT, D3D12_RESOURCE_STATE_RENDER_TARGET);
    unsafe { ctx.cmd_list.ResourceBarrier(&[b_in]) };

    let mut drew = false;
    if want_postfx {
        drew |= menyoo_dx12::record_present_postfx(&ctx.device, &ctx.cmd_list, &back, format);
    }
    if want_overlay {
        drew |= menyoo_dx12::record_present_overlay(&ctx.device, &ctx.cmd_list, &back, format, size);
    }

    let b_out = transition_barrier(&back, D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_PRESENT);
    unsafe { ctx.cmd_list.ResourceBarrier(&[b_out]) };

    if unsafe { ctx.cmd_list.Close() }.is_ok() && drew {
        let lists: [Option<ID3D12CommandList>; 1] = [Some(ctx.cmd_list.clone().into())];
        unsafe { ctx.queue.ExecuteCommandLists(&lists) };
        ctx.fence_val = ctx.fence_val.wrapping_add(1);
        let _ = unsafe { ctx.queue.Signal(&ctx.fence, ctx.fence_val) };
        ctx.alloc_fence[slot] = ctx.fence_val;
        ctx.frame_idx = ctx.frame_idx.wrapping_add(1);
    }
}

unsafe extern "system" fn hooked_present(
    this: *mut c_void,
    sync_interval: u32,
    flags: u32,
) -> HRESULT {
    let vt_key = unsafe { *(this as *const usize) };
    let orig_ptr = vtable_hooks()
        .lock()
        .ok()
        .and_then(|h| h.sc_present.get(&vt_key).copied())
        .unwrap_or(0);
    if orig_ptr == 0 {
        return HRESULT(-2147467259i32);
    }
    let orig: PresentFn = unsafe { std::mem::transmute(orig_ptr) };

    let was_in = IN_PRESENT.with(|c| {
        let prev = c.get();
        c.set(true);
        prev
    });
    if !was_in {
        composite_on_swapchain(this);
    }
    let hr = unsafe { orig(this, sync_interval, flags) };
    IN_PRESENT.with(|c| c.set(was_in));
    hr
}

unsafe extern "system" fn hooked_present1(
    this: *mut c_void,
    sync_interval: u32,
    flags: u32,
    present_params: *const DXGI_PRESENT_PARAMETERS,
) -> HRESULT {
    let vt_key = unsafe { *(this as *const usize) };
    let orig_ptr = vtable_hooks()
        .lock()
        .ok()
        .and_then(|h| h.sc_present1.get(&vt_key).copied())
        .unwrap_or(0);
    if orig_ptr == 0 {
        return HRESULT(-2147467259i32);
    }
    let orig: Present1Fn = unsafe { std::mem::transmute(orig_ptr) };

    let was_in = IN_PRESENT.with(|c| {
        let prev = c.get();
        c.set(true);
        prev
    });
    if !was_in {
        composite_on_swapchain(this);
    }
    let hr = unsafe { orig(this, sync_interval, flags, present_params) };
    IN_PRESENT.with(|c| c.set(was_in));
    hr
}

unsafe extern "system" fn hooked_resize_buffers(
    this: *mut c_void,
    buffer_count: u32,
    width: u32,
    height: u32,
    new_format: DXGI_FORMAT,
    flags: u32,
) -> HRESULT {
    if let Ok(map) = swapchains().lock()
        && let Some(ctx) = map.get(&(this as usize))
    {
        ctx.wait_idle();
    }
    let vt_key = unsafe { *(this as *const usize) };
    let orig_ptr = vtable_hooks()
        .lock()
        .ok()
        .and_then(|h| h.sc_resize.get(&vt_key).copied())
        .unwrap_or(0);
    if orig_ptr == 0 {
        return HRESULT(-2147467259i32);
    }
    let orig: ResizeBuffersFn = unsafe { std::mem::transmute(orig_ptr) };
    unsafe { orig(this, buffer_count, width, height, new_format, flags) }
}

// ---------------------------------------------------------------------------
// HWND Subclass for Smooth Mouse-Wheel Scrolling
// ---------------------------------------------------------------------------

static ORIG_WNDPROCS: OnceLock<Mutex<HashMap<usize, isize>>> = OnceLock::new();

fn orig_wndprocs() -> &'static Mutex<HashMap<usize, isize>> {
    ORIG_WNDPROCS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn install_wheel_subclass(hwnd: HWND) {
    let key = hwnd as usize;
    let Ok(mut map) = orig_wndprocs().lock() else {
        return;
    };
    if map.contains_key(&key) {
        return;
    }
    let prev = unsafe { SetWindowLongPtrW(hwnd, GWLP_WNDPROC, proxy_wndproc as *const () as isize) };
    if prev != 0 {
        map.insert(key, prev);
    }
}

unsafe extern "system" fn proxy_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_MOUSEWHEEL {
        let delta = ((wparam >> 16) as u16) as i16 as i32;
        menyoo_dx12::notify_mouse_wheel(delta);
    }
    let prev = orig_wndprocs()
        .lock()
        .ok()
        .and_then(|m| m.get(&(hwnd as usize)).copied())
        .unwrap_or(0);
    if prev != 0 {
        let f: unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT =
            unsafe { std::mem::transmute(prev) };
        return unsafe { CallWindowProcW(Some(f), hwnd, msg, wparam, lparam) };
    }
    0
}
