//! Cleanroom C-ABI and safe Rust SDK for authoring native `*.dll` plugins for `menyoo-dx12`.
//!
//! Drop compiled `cdylib` DLLs into `menyooStuff/plugins/` and load/reload them live from
//! `Main Menu -> Plugins`.
//!
//! # Quick Start
//! ```no_run
//! use menyoo_plugin_sdk::{PluginContext, define_menyoo_plugin};
//!
//! fn on_init(ctx: PluginContext) -> Result<(), String> {
//!     let menu = ctx
//!         .register_submenu("My Plugin", "Custom native plugin actions")
//!         .ok_or_else(|| "Failed to register submenu".to_owned())?;
//!     menu.on_action("Say Hello", "Show an in-game toast", move || {
//!         ctx.notify("My Plugin", "Hello!", "Native Rust plugin is live.");
//!     });
//!     Ok(())
//! }
//!
//! define_menyoo_plugin! {
//!     name: "My Plugin",
//!     version: "1.0.0",
//!     author: "Author",
//!     description: "Example native plugin",
//!     init: on_init,
//! }
//! ```

use std::ffi::{CStr, CString, c_char};
use std::mem::{MaybeUninit, size_of};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicPtr, Ordering};

/// Stable C-ABI version expected by `menyoo-dx12` v2.7.0+.
pub const MENYOO_PLUGIN_API_VERSION: u32 = 1;

/// Log severity levels accepted by [`MenyooPluginApi::log`].
pub const LOG_LEVEL_INFO: u32 = 0;
pub const LOG_LEVEL_WARN: u32 = 1;
pub const LOG_LEVEL_ERROR: u32 = 2;

/// Raw C-ABI callback invoked when a plugin menu Action is selected.
pub type ActionCallback = extern "C" fn(user_data: usize);
/// Raw C-ABI callback invoked when a plugin menu Toggle changes state.
pub type ToggleCallback = extern "C" fn(enabled: bool, user_data: usize);
/// Raw C-ABI callback invoked when a plugin menu Slider changes value.
pub type SliderCallback = extern "C" fn(value: f32, user_data: usize);

/// Metadata filled by the plugin inside `menyoo_plugin_init`.
///
/// All string pointers MUST reference static NUL-terminated UTF-8 strings valid for the lifetime
/// of the loaded plugin DLL.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MenyooPluginInfo {
    pub api_version: u32,
    pub name: *const c_char,
    pub version: *const c_char,
    pub author: *const c_char,
    pub description: *const c_char,
}

impl Default for MenyooPluginInfo {
    fn default() -> Self {
        Self {
            api_version: MENYOO_PLUGIN_API_VERSION,
            name: std::ptr::null(),
            version: std::ptr::null(),
            author: std::ptr::null(),
            description: std::ptr::null(),
        }
    }
}

/// Host function table passed by `menyoo-dx12` to `menyoo_plugin_init`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MenyooPluginApi {
    pub api_version: u32,
    pub struct_size: u32,
    pub log: extern "C" fn(level: u32, msg: *const c_char),
    pub notify: extern "C" fn(title: *const c_char, subtitle: *const c_char, body: *const c_char),
    pub game_base: extern "C" fn() -> u64,
    pub lookup_rva: extern "C" fn(key: *const c_char) -> u64,
    pub safe_read: extern "C" fn(addr: u64, dst: *mut u8, len: usize) -> bool,
    pub safe_write: extern "C" fn(addr: u64, src: *const u8, len: usize) -> bool,
    pub local_ped: extern "C" fn() -> u64,
    pub current_vehicle: extern "C" fn() -> u64,
    pub get_player_pos: extern "C" fn(out_xyz: *mut f32) -> bool,
    pub teleport_player: extern "C" fn(x: f32, y: f32, z: f32) -> bool,
    pub register_submenu: extern "C" fn(title: *const c_char, description: *const c_char) -> u32,
    pub add_action: extern "C" fn(
        submenu_id: u32,
        label: *const c_char,
        description: *const c_char,
        cb: ActionCallback,
        user_data: usize,
    ) -> u32,
    pub add_toggle: extern "C" fn(
        submenu_id: u32,
        label: *const c_char,
        description: *const c_char,
        initial: bool,
        cb: ToggleCallback,
        user_data: usize,
    ) -> u32,
    pub add_slider: extern "C" fn(
        submenu_id: u32,
        label: *const c_char,
        description: *const c_char,
        initial: f32,
        min: f32,
        max: f32,
        step: f32,
        cb: SliderCallback,
        user_data: usize,
    ) -> u32,
}

/// Safe ergonomic wrapper around the host [`MenyooPluginApi`] table.
#[derive(Clone, Copy)]
pub struct PluginContext {
    api: *const MenyooPluginApi,
}

// SAFETY: Host API callbacks are thread-safe and valid for the lifetime of the loaded plugin.
unsafe impl Send for PluginContext {}
unsafe impl Sync for PluginContext {}

fn to_cstring_lossy(s: &str) -> CString {
    match CString::new(s) {
        Ok(c) => c,
        Err(_) => {
            let cleaned: String = s.chars().filter(|&ch| ch != '\0').collect();
            CString::new(cleaned).unwrap_or_default()
        }
    }
}

impl PluginContext {
    /// Wraps a raw host API pointer after validating non-null, version, and struct size.
    ///
    /// # Safety
    /// `api` must point to a valid [`MenyooPluginApi`] that outlives the plugin's active session.
    pub unsafe fn from_raw(api: *const MenyooPluginApi) -> Option<Self> {
        if api.is_null() {
            return None;
        }
        // SAFETY: Caller guarantees `api` points to a readable `MenyooPluginApi`.
        let tbl = unsafe { &*api };
        if tbl.api_version != MENYOO_PLUGIN_API_VERSION
            || (tbl.struct_size as usize) < size_of::<MenyooPluginApi>()
        {
            return None;
        }
        Some(Self { api })
    }

    #[inline]
    fn api(&self) -> &MenyooPluginApi {
        // SAFETY: Validated non-null and matching layout in `from_raw`.
        unsafe { &*self.api }
    }

    /// Returns the negotiated plugin API version.
    pub fn api_version(&self) -> u32 {
        self.api().api_version
    }

    /// Writes a message to `menyooStuff/plugins.log` at the given severity (`0=info, 1=warn, 2=error`).
    pub fn log(&self, level: u32, msg: &str) {
        let c = to_cstring_lossy(msg);
        (self.api().log)(level, c.as_ptr());
    }

    pub fn log_info(&self, msg: &str) {
        self.log(LOG_LEVEL_INFO, msg);
    }

    pub fn log_warn(&self, msg: &str) {
        self.log(LOG_LEVEL_WARN, msg);
    }

    pub fn log_error(&self, msg: &str) {
        self.log(LOG_LEVEL_ERROR, msg);
    }

    /// Displays an in-game Menyoo bottom-left feed toast notification.
    pub fn notify(&self, title: &str, subtitle: &str, body: &str) {
        let t = to_cstring_lossy(title);
        let s = to_cstring_lossy(subtitle);
        let b = to_cstring_lossy(body);
        (self.api().notify)(t.as_ptr(), s.as_ptr(), b.as_ptr());
    }

    /// Returns the title image base address (`0` if running in standalone preview mode).
    pub fn game_base(&self) -> u64 {
        (self.api().game_base)()
    }

    /// Looks up a named RVA from `rvas.json`, returning `None` if missing or zero.
    pub fn lookup_rva(&self, key: &str) -> Option<u64> {
        let c = to_cstring_lossy(key);
        let rva = (self.api().lookup_rva)(c.as_ptr());
        (rva != 0).then_some(rva)
    }

    /// Page-validated memory read into `buf`. Returns `false` if any page in the range is unreadable.
    pub fn safe_read_bytes(&self, addr: u64, buf: &mut [u8]) -> bool {
        if addr < 0x10000 || buf.is_empty() {
            return false;
        }
        (self.api().safe_read)(addr, buf.as_mut_ptr(), buf.len())
    }

    /// Page-validated typed memory read (`Copy` POD types).
    pub fn safe_read<T: Copy>(&self, addr: u64) -> Option<T> {
        if addr < 0x10000 || size_of::<T>() == 0 {
            return None;
        }
        let mut val = MaybeUninit::<T>::uninit();
        let ok = (self.api().safe_read)(addr, val.as_mut_ptr().cast::<u8>(), size_of::<T>());
        if ok {
            // SAFETY: `safe_read` initialized all `size_of::<T>()` bytes when returning `true`.
            Some(unsafe { val.assume_init() })
        } else {
            None
        }
    }

    /// Page-validated memory write from `data`. Returns `false` if any page in the range is unwritable.
    pub fn safe_write_bytes(&self, addr: u64, data: &[u8]) -> bool {
        if addr < 0x10000 || data.is_empty() {
            return false;
        }
        (self.api().safe_write)(addr, data.as_ptr(), data.len())
    }

    /// Page-validated typed memory write (`Copy` POD types).
    pub fn safe_write<T: Copy>(&self, addr: u64, val: T) -> bool {
        if addr < 0x10000 || size_of::<T>() == 0 {
            return false;
        }
        let ptr = (&val as *const T).cast::<u8>();
        (self.api().safe_write)(addr, ptr, size_of::<T>())
    }

    /// Returns the live local player ped pointer (`None` when unavailable).
    pub fn local_ped(&self) -> Option<u64> {
        let p = (self.api().local_ped)();
        (p > 0x10000).then_some(p)
    }

    /// Returns the player's current vehicle pointer (`None` when on foot or unavailable).
    pub fn current_vehicle(&self) -> Option<u64> {
        let v = (self.api().current_vehicle)();
        (v > 0x10000).then_some(v)
    }

    /// Reads the player's live world `[x, y, z]` coordinates.
    pub fn player_pos(&self) -> Option<[f32; 3]> {
        let mut xyz = [0.0f32; 3];
        if (self.api().get_player_pos)(xyz.as_mut_ptr()) {
            Some(xyz)
        } else {
            None
        }
    }

    /// Queues a safe main-thread teleport of the local player (and active vehicle) to `[x, y, z]`.
    pub fn teleport_player(&self, pos: [f32; 3]) -> bool {
        (self.api().teleport_player)(pos[0], pos[1], pos[2])
    }

    /// Registers a new submenu under `Main Menu -> Plugins`.
    pub fn register_submenu(&self, title: &str, description: &str) -> Option<MenuHandle> {
        let t = to_cstring_lossy(title);
        let d = to_cstring_lossy(description);
        let id = (self.api().register_submenu)(t.as_ptr(), d.as_ptr());
        (id != 0).then_some(MenuHandle { ctx: *self, id })
    }
}

/// Safe handle to a submenu registered under `Main Menu -> Plugins`.
#[derive(Clone, Copy)]
pub struct MenuHandle {
    ctx: PluginContext,
    id: u32,
}

impl MenuHandle {
    pub fn id(&self) -> u32 {
        self.id
    }

    /// Adds a raw C-ABI Action item to this submenu.
    pub fn add_action(
        &self,
        label: &str,
        description: &str,
        cb: ActionCallback,
        user_data: usize,
    ) -> u32 {
        let l = to_cstring_lossy(label);
        let d = to_cstring_lossy(description);
        (self.ctx.api().add_action)(self.id, l.as_ptr(), d.as_ptr(), cb, user_data)
    }

    /// Adds a raw C-ABI Toggle item to this submenu.
    pub fn add_toggle(
        &self,
        label: &str,
        description: &str,
        initial: bool,
        cb: ToggleCallback,
        user_data: usize,
    ) -> u32 {
        let l = to_cstring_lossy(label);
        let d = to_cstring_lossy(description);
        (self.ctx.api().add_toggle)(self.id, l.as_ptr(), d.as_ptr(), initial, cb, user_data)
    }

    /// Adds a raw C-ABI Slider item to this submenu.
    #[allow(clippy::too_many_arguments)]
    pub fn add_slider(
        &self,
        label: &str,
        description: &str,
        initial: f32,
        min: f32,
        max: f32,
        step: f32,
        cb: SliderCallback,
        user_data: usize,
    ) -> u32 {
        let l = to_cstring_lossy(label);
        let d = to_cstring_lossy(description);
        (self.ctx.api().add_slider)(
            self.id,
            l.as_ptr(),
            d.as_ptr(),
            initial,
            min,
            max,
            step,
            cb,
            user_data,
        )
    }

    /// Ergonomic closure-based Action item (automatically freed & panic-guarded on unload).
    pub fn on_action<F>(&self, label: &str, description: &str, f: F) -> u32
    where
        F: Fn() + Send + Sync + 'static,
    {
        let raw = __private::register_action_closure(f);
        self.add_action(label, description, __private::action_trampoline, raw)
    }

    /// Ergonomic closure-based Toggle item (automatically freed & panic-guarded on unload).
    pub fn on_toggle<F>(&self, label: &str, description: &str, initial: bool, f: F) -> u32
    where
        F: Fn(bool) + Send + Sync + 'static,
    {
        let raw = __private::register_toggle_closure(f);
        self.add_toggle(label, description, initial, __private::toggle_trampoline, raw)
    }

    /// Ergonomic closure-based Slider item (automatically freed & panic-guarded on unload).
    #[allow(clippy::too_many_arguments)]
    pub fn on_slider<F>(
        &self,
        label: &str,
        description: &str,
        initial: f32,
        min: f32,
        max: f32,
        step: f32,
        f: F,
    ) -> u32
    where
        F: Fn(f32) + Send + Sync + 'static,
    {
        let raw = __private::register_slider_closure(f);
        self.add_slider(
            label,
            description,
            initial,
            min,
            max,
            step,
            __private::slider_trampoline,
            raw,
        )
    }
}

/// Internal runtime support used by [`define_menyoo_plugin!`] and closure callbacks.
#[doc(hidden)]
pub mod __private {
    use super::*;

    type DynAction = Box<dyn Fn() + Send + Sync>;
    type DynToggle = Box<dyn Fn(bool) + Send + Sync>;
    type DynSlider = Box<dyn Fn(f32) + Send + Sync>;

    enum StoredCallback {
        Action(*mut DynAction),
        Toggle(*mut DynToggle),
        Slider(*mut DynSlider),
    }

    // SAFETY: Raw pointers belong exclusively to this plugin's callback arena and are freed only
    // after the host unregisters all plugin menu items during shutdown.
    unsafe impl Send for StoredCallback {}

    impl Drop for StoredCallback {
        fn drop(&mut self) {
            // SAFETY: Each pointer was created by `Box::into_raw(Box::new(...))` once.
            unsafe {
                match *self {
                    Self::Action(p) => drop(Box::from_raw(p)),
                    Self::Toggle(p) => drop(Box::from_raw(p)),
                    Self::Slider(p) => drop(Box::from_raw(p)),
                }
            }
        }
    }

    static ACTIVE_API: AtomicPtr<MenyooPluginApi> = AtomicPtr::new(std::ptr::null_mut());
    static CALLBACK_ARENA: Mutex<Vec<StoredCallback>> = Mutex::new(Vec::new());

    pub fn active_context() -> Option<PluginContext> {
        let p = ACTIVE_API.load(Ordering::Acquire);
        // SAFETY: Stored by `init_entry` after validation; cleared in `shutdown_entry`.
        unsafe { PluginContext::from_raw(p) }
    }

    pub fn register_action_closure<F>(f: F) -> usize
    where
        F: Fn() + Send + Sync + 'static,
    {
        let boxed: Box<DynAction> = Box::new(Box::new(f));
        let ptr = Box::into_raw(boxed);
        CALLBACK_ARENA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(StoredCallback::Action(ptr));
        ptr as usize
    }

    pub fn register_toggle_closure<F>(f: F) -> usize
    where
        F: Fn(bool) + Send + Sync + 'static,
    {
        let boxed: Box<DynToggle> = Box::new(Box::new(f));
        let ptr = Box::into_raw(boxed);
        CALLBACK_ARENA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(StoredCallback::Toggle(ptr));
        ptr as usize
    }

    pub fn register_slider_closure<F>(f: F) -> usize
    where
        F: Fn(f32) + Send + Sync + 'static,
    {
        let boxed: Box<DynSlider> = Box::new(Box::new(f));
        let ptr = Box::into_raw(boxed);
        CALLBACK_ARENA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(StoredCallback::Slider(ptr));
        ptr as usize
    }

    pub extern "C" fn action_trampoline(user_data: usize) {
        if user_data == 0 {
            return;
        }
        let _ = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: Valid pointer registered in `CALLBACK_ARENA` until plugin shutdown.
            let cb = unsafe { &*(user_data as *const DynAction) };
            cb();
        }));
    }

    pub extern "C" fn toggle_trampoline(enabled: bool, user_data: usize) {
        if user_data == 0 {
            return;
        }
        let _ = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: Valid pointer registered in `CALLBACK_ARENA` until plugin shutdown.
            let cb = unsafe { &*(user_data as *const DynToggle) };
            cb(enabled);
        }));
    }

    pub extern "C" fn slider_trampoline(value: f32, user_data: usize) {
        if user_data == 0 {
            return;
        }
        let _ = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: Valid pointer registered in `CALLBACK_ARENA` until plugin shutdown.
            let cb = unsafe { &*(user_data as *const DynSlider) };
            cb(value);
        }));
    }

    /// Entry helper invoked by [`define_menyoo_plugin!`].
    ///
    /// # Safety
    /// Called across the C-ABI boundary by the `menyoo-dx12` plugin loader.
    pub unsafe fn init_entry(
        api: *const MenyooPluginApi,
        out_info: *mut MenyooPluginInfo,
        name: &'static CStr,
        version: &'static CStr,
        author: &'static CStr,
        description: &'static CStr,
        init_fn: fn(PluginContext) -> Result<(), String>,
    ) -> i32 {
        let Some(ctx) = (unsafe { PluginContext::from_raw(api) }) else {
            return -1;
        };
        if !out_info.is_null() {
            // SAFETY: Host provides a writable `MenyooPluginInfo` pointer.
            unsafe {
                *out_info = MenyooPluginInfo {
                    api_version: MENYOO_PLUGIN_API_VERSION,
                    name: name.as_ptr(),
                    version: version.as_ptr(),
                    author: author.as_ptr(),
                    description: description.as_ptr(),
                };
            }
        }
        ACTIVE_API.store(api as *mut MenyooPluginApi, Ordering::Release);
        match catch_unwind(AssertUnwindSafe(|| init_fn(ctx))) {
            Ok(Ok(())) => 0,
            Ok(Err(err)) => {
                ctx.log_error(&format!("Plugin init failed: {err}"));
                ACTIVE_API.store(std::ptr::null_mut(), Ordering::Release);
                CALLBACK_ARENA
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clear();
                -2
            }
            Err(_) => {
                ctx.log_error("Plugin init panicked");
                ACTIVE_API.store(std::ptr::null_mut(), Ordering::Release);
                CALLBACK_ARENA
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .clear();
                -3
            }
        }
    }

    pub fn tick_entry(tick_fn: Option<fn(PluginContext)>) {
        if let (Some(f), Some(ctx)) = (tick_fn, active_context()) {
            let _ = catch_unwind(AssertUnwindSafe(|| f(ctx)));
        }
    }

    pub fn shutdown_entry(shutdown_fn: Option<fn(PluginContext)>) {
        if let (Some(f), Some(ctx)) = (shutdown_fn, active_context()) {
            let _ = catch_unwind(AssertUnwindSafe(|| f(ctx)));
        }
        ACTIVE_API.store(std::ptr::null_mut(), Ordering::Release);
        CALLBACK_ARENA
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
    }
}

/// Declares the C-ABI entry points (`menyoo_plugin_init`, `menyoo_plugin_tick`,
/// `menyoo_plugin_shutdown`) for a native `menyoo-dx12` plugin with zero manual FFI boilerplate.
#[macro_export]
macro_rules! define_menyoo_plugin {
    (
        name: $name:literal,
        version: $version:literal,
        author: $author:literal,
        description: $description:literal,
        init: $init:path $(,)?
    ) => {
        $crate::define_menyoo_plugin! {
            name: $name,
            version: $version,
            author: $author,
            description: $description,
            init: $init,
            tick: None,
            shutdown: None,
        }
    };
    (
        name: $name:literal,
        version: $version:literal,
        author: $author:literal,
        description: $description:literal,
        init: $init:path,
        tick: $tick:path $(,)?
    ) => {
        $crate::define_menyoo_plugin! {
            name: $name,
            version: $version,
            author: $author,
            description: $description,
            init: $init,
            tick: Some($tick),
            shutdown: None,
        }
    };
    (
        name: $name:literal,
        version: $version:literal,
        author: $author:literal,
        description: $description:literal,
        init: $init:path,
        shutdown: $shutdown:path $(,)?
    ) => {
        $crate::define_menyoo_plugin! {
            name: $name,
            version: $version,
            author: $author,
            description: $description,
            init: $init,
            tick: None,
            shutdown: Some($shutdown),
        }
    };
    (
        name: $name:literal,
        version: $version:literal,
        author: $author:literal,
        description: $description:literal,
        init: $init:path,
        tick: $tick:expr,
        shutdown: $shutdown:expr $(,)?
    ) => {
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn menyoo_plugin_init(
            api: *const $crate::MenyooPluginApi,
            out_info: *mut $crate::MenyooPluginInfo,
        ) -> i32 {
            const NAME: &::std::ffi::CStr =
                match ::std::ffi::CStr::from_bytes_with_nul(concat!($name, "\0").as_bytes()) {
                    Ok(s) => s,
                    Err(_) => panic!("plugin name must not contain interior NUL bytes"),
                };
            const VERSION: &::std::ffi::CStr =
                match ::std::ffi::CStr::from_bytes_with_nul(concat!($version, "\0").as_bytes()) {
                    Ok(s) => s,
                    Err(_) => panic!("plugin version must not contain interior NUL bytes"),
                };
            const AUTHOR: &::std::ffi::CStr =
                match ::std::ffi::CStr::from_bytes_with_nul(concat!($author, "\0").as_bytes()) {
                    Ok(s) => s,
                    Err(_) => panic!("plugin author must not contain interior NUL bytes"),
                };
            const DESCRIPTION: &::std::ffi::CStr =
                match ::std::ffi::CStr::from_bytes_with_nul(concat!($description, "\0").as_bytes())
                {
                    Ok(s) => s,
                    Err(_) => panic!("plugin description must not contain interior NUL bytes"),
                };
            // SAFETY: Validated inside `init_entry`.
            unsafe {
                $crate::__private::init_entry(
                    api,
                    out_info,
                    NAME,
                    VERSION,
                    AUTHOR,
                    DESCRIPTION,
                    $init,
                )
            }
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn menyoo_plugin_tick() {
            $crate::__private::tick_entry($tick);
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn menyoo_plugin_shutdown() {
            $crate::__private::shutdown_entry($shutdown);
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU32};

    static LOGS: AtomicU32 = AtomicU32::new(0);
    static NOTIFIES: AtomicU32 = AtomicU32::new(0);
    static TELEPORTS: AtomicU32 = AtomicU32::new(0);
    static ACTIONS: AtomicU32 = AtomicU32::new(0);
    static TOGGLE_STATE: AtomicBool = AtomicBool::new(false);
    static SLIDER_VAL_BITS: AtomicU32 = AtomicU32::new(0);

    extern "C" fn mock_log(_level: u32, _msg: *const c_char) {
        LOGS.fetch_add(1, Ordering::Relaxed);
    }
    extern "C" fn mock_notify(_t: *const c_char, _s: *const c_char, _b: *const c_char) {
        NOTIFIES.fetch_add(1, Ordering::Relaxed);
    }
    extern "C" fn mock_game_base() -> u64 {
        0x14000_0000
    }
    extern "C" fn mock_lookup_rva(key: *const c_char) -> u64 {
        if key.is_null() {
            return 0;
        }
        let s = unsafe { CStr::from_ptr(key) }.to_str().unwrap_or("");
        if s == "local_player_ped" { 0x1234 } else { 0 }
    }
    extern "C" fn mock_safe_read(addr: u64, dst: *mut u8, len: usize) -> bool {
        if addr < 0x10000 || dst.is_null() || len == 0 {
            return false;
        }
        unsafe { std::ptr::copy_nonoverlapping(addr as *const u8, dst, len) };
        true
    }
    extern "C" fn mock_safe_write(addr: u64, src: *const u8, len: usize) -> bool {
        if addr < 0x10000 || src.is_null() || len == 0 {
            return false;
        }
        unsafe { std::ptr::copy_nonoverlapping(src, addr as *mut u8, len) };
        true
    }
    extern "C" fn mock_local_ped() -> u64 {
        0x2000_0000
    }
    extern "C" fn mock_current_vehicle() -> u64 {
        0
    }
    extern "C" fn mock_get_player_pos(out_xyz: *mut f32) -> bool {
        if out_xyz.is_null() {
            return false;
        }
        unsafe {
            *out_xyz.add(0) = 10.0;
            *out_xyz.add(1) = 20.0;
            *out_xyz.add(2) = 30.0;
        }
        true
    }
    extern "C" fn mock_teleport_player(_x: f32, _y: f32, _z: f32) -> bool {
        TELEPORTS.fetch_add(1, Ordering::Relaxed);
        true
    }
    extern "C" fn mock_register_submenu(_t: *const c_char, _d: *const c_char) -> u32 {
        7
    }
    extern "C" fn mock_add_action(
        _sub: u32,
        _l: *const c_char,
        _d: *const c_char,
        cb: ActionCallback,
        ud: usize,
    ) -> u32 {
        cb(ud);
        101
    }
    extern "C" fn mock_add_toggle(
        _sub: u32,
        _l: *const c_char,
        _d: *const c_char,
        initial: bool,
        cb: ToggleCallback,
        ud: usize,
    ) -> u32 {
        cb(!initial, ud);
        102
    }
    extern "C" fn mock_add_slider(
        _sub: u32,
        _l: *const c_char,
        _d: *const c_char,
        initial: f32,
        _min: f32,
        _max: f32,
        step: f32,
        cb: SliderCallback,
        ud: usize,
    ) -> u32 {
        cb(initial + step, ud);
        103
    }

    #[test]
    fn sdk_abi_layout_and_context_roundtrip() {
        assert_eq!(MENYOO_PLUGIN_API_VERSION, 1);
        assert_eq!(
            size_of::<MenyooPluginInfo>(),
            size_of::<u64>() * 5 // u32 + 4B pad + 4 pointers on x64
        );
        assert_eq!(
            size_of::<MenyooPluginApi>(),
            size_of::<u32>() * 2 + size_of::<usize>() * 14
        );

        let api = MenyooPluginApi {
            api_version: MENYOO_PLUGIN_API_VERSION,
            struct_size: size_of::<MenyooPluginApi>() as u32,
            log: mock_log,
            notify: mock_notify,
            game_base: mock_game_base,
            lookup_rva: mock_lookup_rva,
            safe_read: mock_safe_read,
            safe_write: mock_safe_write,
            local_ped: mock_local_ped,
            current_vehicle: mock_current_vehicle,
            get_player_pos: mock_get_player_pos,
            teleport_player: mock_teleport_player,
            register_submenu: mock_register_submenu,
            add_action: mock_add_action,
            add_toggle: mock_add_toggle,
            add_slider: mock_add_slider,
        };

        // Version mismatch & null must be rejected cleanly
        assert!(unsafe { PluginContext::from_raw(std::ptr::null()) }.is_none());
        let mut bad_api = api;
        bad_api.api_version = 99;
        assert!(unsafe { PluginContext::from_raw(&bad_api) }.is_none());

        let ctx = unsafe { PluginContext::from_raw(&api) }.expect("valid ctx");
        assert_eq!(ctx.api_version(), 1);
        assert_eq!(ctx.game_base(), 0x14000_0000);
        assert_eq!(ctx.lookup_rva("local_player_ped"), Some(0x1234));
        assert_eq!(ctx.lookup_rva("missing_key"), None);
        assert_eq!(ctx.local_ped(), Some(0x2000_0000));
        assert_eq!(ctx.current_vehicle(), None);
        assert_eq!(ctx.player_pos(), Some([10.0, 20.0, 30.0]));
        assert!(ctx.teleport_player([10.0, 20.0, 33.0]));
        assert_eq!(TELEPORTS.load(Ordering::Relaxed), 1);

        let mut slot = 0x1122_3344_5566_7788u64;
        let ptr = (&mut slot as *mut u64) as u64;
        assert_eq!(ctx.safe_read::<u64>(ptr), Some(0x1122_3344_5566_7788));
        assert!(ctx.safe_write::<u64>(ptr, 0xAABB_CCDD_EEFF_0011));
        assert_eq!(slot, 0xAABB_CCDD_EEFF_0011);

        let menu = ctx.register_submenu("Demo", "Desc").expect("submenu");
        assert_eq!(menu.id(), 7);
        assert_eq!(
            menu.on_action("Act", "D", || {
                ACTIONS.fetch_add(1, Ordering::Relaxed);
            }),
            101
        );
        assert_eq!(
            menu.on_toggle("Tog", "D", false, |on| {
                TOGGLE_STATE.store(on, Ordering::Relaxed);
            }),
            102
        );
        assert_eq!(
            menu.on_slider("Sld", "D", 1.0, 0.5, 5.0, 0.5, |v| {
                SLIDER_VAL_BITS.store(v.to_bits(), Ordering::Relaxed);
            }),
            103
        );
        assert_eq!(ACTIONS.load(Ordering::Relaxed), 1);
        assert!(TOGGLE_STATE.load(Ordering::Relaxed));
        assert!((f32::from_bits(SLIDER_VAL_BITS.load(Ordering::Relaxed)) - 1.5).abs() < 1e-6);

        ctx.log_info("hello");
        ctx.notify("Title", "Sub", "Body");
        assert_eq!(LOGS.load(Ordering::Relaxed), 1);
        assert_eq!(NOTIFIES.load(Ordering::Relaxed), 1);
        __private::shutdown_entry(None);
    }
}
