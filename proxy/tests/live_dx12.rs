#![cfg(all(windows, target_arch = "x86_64"))]

use std::ffi::c_void;
use std::path::PathBuf;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_11_0;
use windows::Win32::Graphics::Direct3D12::{
    D3D12_COMMAND_LIST_TYPE_DIRECT, D3D12_COMMAND_QUEUE_DESC, D3D12CreateDevice,
    ID3D12CommandQueue, ID3D12Device,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_ALPHA_MODE_UNSPECIFIED, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    DXGI_SCALING_STRETCH, DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIFactory4, IDXGISwapChain1,
};
use windows::core::{GUID, HRESULT, Interface};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, RegisterClassW, WS_OVERLAPPEDWINDOW, WNDCLASSW,
};

#[test]
fn live_dxgi_proxy_loads_forwards_and_presents_dx12_swapchain() {
    // Locate the built `dxgi.dll` in target/{release,debug}.
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest_dir.parent().unwrap();
    let dll_path = [
        root.join("target").join("release").join("dxgi.dll"),
        root.join("target").join("debug").join("dxgi.dll"),
    ]
    .into_iter()
    .find(|p| p.is_file());
    let Some(dll_path) = dll_path else {
        eprintln!("Skipping live dxgi.dll test (build proxy first with `cargo build`).");
        return;
    };

    // Point MENYOO_DX12_DIR to a temp folder with `display_fps = true` so the proxy's real
    // DX12 overlay shader path executes on the GPU backbuffer during Present!
    let tmp = std::env::temp_dir().join(format!("menyoo_proxy_test_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);
    let _ = std::fs::write(tmp.join("menyooConfig.ini"), "display_fps = true\n");
    unsafe {
        std::env::set_var("MENYOO_DX12_DIR", &tmp);
    }

    let wide: Vec<u16> = dll_path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let hmod = unsafe { LoadLibraryW(wide.as_ptr()) };
    assert!(!hmod.is_null(), "LoadLibraryW failed for {:?}", dll_path);

    // 1. Verify pass-through export trampoline works cleanly before/after factory creation.
    let p_decl = unsafe { GetProcAddress(hmod, b"DXGIDeclareAdapterRemovalSupport\0".as_ptr()) };
    assert!(p_decl.is_some(), "DXGIDeclareAdapterRemovalSupport export missing");
    let decl_fn: unsafe extern "system" fn() -> HRESULT =
        unsafe { std::mem::transmute(p_decl.unwrap()) };
    let _ = unsafe { decl_fn() };

    // 2. Call our proxy's CreateDXGIFactory2 to obtain a hooked IDXGIFactory4.
    let p_fac2 = unsafe { GetProcAddress(hmod, b"CreateDXGIFactory2\0".as_ptr()) };
    assert!(p_fac2.is_some(), "CreateDXGIFactory2 export missing");
    let create_fac2: unsafe extern "system" fn(u32, *const GUID, *mut *mut c_void) -> HRESULT =
        unsafe { std::mem::transmute(p_fac2.unwrap()) };

    let mut fac_raw: *mut c_void = std::ptr::null_mut();
    let hr = unsafe { create_fac2(0, &IDXGIFactory4::IID, &mut fac_raw) };
    assert!(hr.is_ok() && !fac_raw.is_null(), "CreateDXGIFactory2 failed: {hr:?}");
    let factory: IDXGIFactory4 = unsafe { IDXGIFactory4::from_raw(fac_raw) };

    // 3. Create real DX12 device + direct command queue (skip gracefully on headless machines).
    let mut dev_opt: Option<ID3D12Device> = None;
    if unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_11_0, &mut dev_opt) }.is_err() {
        eprintln!("Skipping live GPU swapchain check (no DX12 adapter available).");
        let _ = std::fs::remove_dir_all(&tmp);
        return;
    }
    let device = dev_opt.unwrap();
    let queue: ID3D12CommandQueue = unsafe {
        device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
            Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
            ..Default::default()
        })
    }
    .expect("CreateCommandQueue");

    // 4. Create a hidden Win32 window & DX12 swapchain through our hooked factory.
    let cls_name: Vec<u16> = "MenyooDxgiProxyTestWnd\0".encode_utf16().collect();
    let wc = WNDCLASSW {
        lpfnWndProc: Some(DefWindowProcW),
        lpszClassName: cls_name.as_ptr(),
        ..Default::default()
    };
    unsafe { RegisterClassW(&wc) };
    let hwnd = unsafe {
        CreateWindowExW(
            0,
            cls_name.as_ptr(),
            cls_name.as_ptr(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            640,
            360,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null(),
        )
    };
    assert!(!hwnd.is_null(), "CreateWindowExW failed");

    let sc_desc = DXGI_SWAP_CHAIN_DESC1 {
        Width: 640,
        Height: 360,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
        AlphaMode: DXGI_ALPHA_MODE_UNSPECIFIED,
        ..Default::default()
    };
    let sc: IDXGISwapChain1 = unsafe {
        factory.CreateSwapChainForHwnd(&queue, HWND(hwnd), &sc_desc, None, None)
    }
    .expect("CreateSwapChainForHwnd through dxgi.dll proxy failed");

    // 5. Present 6 frames (exercises our proxy's Present hook, command list, barrier, and
    //    real DX12 Menyoo overlay shader pass!), ResizeBuffers, then Present 4 more frames!
    for i in 0..6 {
        let phr = unsafe { sc.Present(0, windows::Win32::Graphics::Dxgi::DXGI_PRESENT(0)) };
        assert!(phr.is_ok(), "Present #{i} failed: {phr:?}");
    }
    let rhr = unsafe { sc.ResizeBuffers(2, 800, 450, DXGI_FORMAT_R8G8B8A8_UNORM, Default::default()) };
    assert!(rhr.is_ok(), "ResizeBuffers through dxgi.dll proxy failed: {rhr:?}");
    for i in 0..4 {
        let phr = unsafe { sc.Present(0, windows::Win32::Graphics::Dxgi::DXGI_PRESENT(0)) };
        assert!(phr.is_ok(), "Post-resize Present #{i} failed: {phr:?}");
    }

    unsafe {
        let _ = DestroyWindow(hwnd);
    }
    let _ = std::fs::remove_dir_all(&tmp);
}
