//! External-menu input handoff, adapted from FiveNine/truekeys PR #240 (GPL-3.0).
//! RC4: use the VISE menu extension's read-only visibility signal when available.
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
static ON: AtomicBool = AtomicBool::new(false);
pub fn on() -> bool { ON.load(Relaxed) }

#[derive(Default)]
pub struct Switch {
    key: Option<u16>,
    down: bool,
    on: bool,
    resume_wait: bool,
    opening_until: Option<u64>,
}
impl Switch {
    /// VISE's menu thread updates its visibility asynchronously. Gate the configured
    /// opening key immediately, then follow the reported state instead of toggling blindly.
    /// If no compatible query is available, retain the RC2 manual shared-key behavior.
    pub fn step(&mut self, key: Option<u16>, focused: bool, down: bool,
                inputs_down: bool, observed: Option<bool>, now: u64) -> Option<bool> {
        const OPEN_GRACE_MS: u64 = 250;
        let was = self.on || self.resume_wait;
        let changed = key != self.key;
        let pressed = !changed && focused && down && !self.down;
        if changed {
            self.key = key;
            self.on = false;
            self.resume_wait = false;
            self.opening_until = None;
        }
        if key.is_none() {
            self.on = false;
            self.resume_wait = false;
            self.opening_until = None;
        } else if let Some(open) = observed {
            if open {
                self.on = true;
                self.resume_wait = false;
                self.opening_until = None;
            } else {
                if pressed && !self.on && !self.resume_wait {
                    self.opening_until = Some(now.saturating_add(OPEN_GRACE_MS));
                }
                let pending = self.opening_until.is_some_and(|until| now < until);
                if !pending { self.opening_until = None; }
                if self.on && !pending { self.resume_wait = true; }
                self.on = pending;
            }
        } else {
            // Never carry a provisional opening into the manual fallback.
            if self.opening_until.take().is_some() {
                self.on = false;
                self.resume_wait = true;
            }
            if pressed {
                self.on = !self.on;
                self.resume_wait = !self.on;
            }
        }
        if self.resume_wait && focused && !down && !inputs_down {
            self.resume_wait = false;
        }
        self.down = down;
        let gate = self.on || self.resume_wait;
        (was != gate).then_some(gate)
    }
    pub fn publish(&self) { ON.store(self.on || self.resume_wait, Relaxed); }
}
// Public VISE extension table prefix, ABI 1.1 (append-only):
// https://github.com/letilav0/VISE/blob/v0.9.10/sdk/examples/custom_menu_plugin.cpp
// Only the read-only is_menu_open slot is called. Earlier registration slots
// are opaque, pointer-sized fields; no VISE input or controller state is written.
#[repr(C)]
#[derive(Clone, Copy)]
struct MenuHeader { size: u32, major: u16, minor: u16 }

#[repr(C)]
struct MenuPrefix {
    header: MenuHeader,
    registration_slots: [usize; 6],
    is_menu_open: Option<unsafe extern "C" fn() -> i32>,
}

/// SAFETY: table is returned by the loaded VISE v1 getter, with at least its header readable.
/// Its module must remain referenced for the entire call.
unsafe fn read_open_state(table: *const MenuHeader) -> Option<bool> {
    if table.is_null() { return None; }
    let header = unsafe { table.read_unaligned() };
    if header.major != 1 || header.minor < 1 ||
        (header.size as usize) < core::mem::size_of::<MenuPrefix>() {
        return None;
    }
    let query = unsafe {
        core::ptr::addr_of!((*table.cast::<MenuPrefix>()).is_menu_open).read_unaligned()
    }?;
    match unsafe { query() } { 0 => Some(false), 1 => Some(true), _ => None }
}

/// Resolve only an already-loaded VISE menu. Hold a temporary Windows loader
/// reference across the query so no cached pointer can outlive an unload/reload.
#[cfg(not(test))]
pub fn vise_open() -> Option<bool> {
    use crate::host::win::Lazy;
    static GET_MODULE: Lazy = Lazy::new("kernel32.dll", "GetModuleHandleExW");
    static GET_PROC: Lazy = Lazy::new("kernel32.dll", "GetProcAddress");
    static FREE_MODULE: Lazy = Lazy::new("kernel32.dll", "FreeLibrary");
    let (get_module, get_proc, free_module) = (GET_MODULE.get(), GET_PROC.get(), FREE_MODULE.get());
    if get_module == 0 || get_proc == 0 || free_module == 0 { return None; }
    // GetModuleHandleExW with flags=0 increments the reference count, does not load a file.
    let mut name = [0u16; 14];
    for (dst, src) in name.iter_mut().zip(b"vise-menu.asi") { *dst = u16::from(*src); }
    unsafe {
        let get = core::mem::transmute::<usize, extern "system" fn(u32, *const u16, *mut usize) -> i32>(get_module);
        let proc = core::mem::transmute::<usize, extern "system" fn(usize, *const u8) -> usize>(get_proc);
        let free = core::mem::transmute::<usize, extern "system" fn(usize) -> i32>(free_module);
        let mut module = 0usize;
        if get(0, name.as_ptr(), &mut module) == 0 || module == 0 { return None; }
        let address = proc(module, b"vise_menu_get_ext_v1\0".as_ptr());
        let state = if address == 0 { None } else {
            let getter = core::mem::transmute::<usize, unsafe extern "C" fn() -> *const MenuHeader>(address);
            read_open_state(getter())
        };
        free(module);
        state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_change_per_press_and_no_alt_tab_repeat() {
        let mut s = Switch::default();
        let key = Some(0x73);
        assert_eq!(s.step(key, true, false, false, None, 0), None);
        assert_eq!(s.step(key, true, true, false, None, 0), Some(true));
        assert_eq!(s.step(key, true, true, false, None, 0), None);
        assert_eq!(s.step(key, false, true, false, None, 0), None);
        assert_eq!(s.step(key, true, true, false, None, 0), None);
        assert_eq!(s.step(key, true, false, false, None, 0), None);
        assert_eq!(s.step(key, true, true, false, None, 0), None); // close: wait for the key and click to release
        assert_eq!(s.step(key, true, false, true, None, 0), None);
        assert_eq!(s.step(key, true, false, false, None, 0), Some(false));
    }
    #[test]
    fn unsetting_or_remapping_releases_handoff() {
        let mut s = Switch::default();
        s.step(Some(0x73), true, false, false, None, 0);
        assert_eq!(s.step(Some(0x73), true, true, false, None, 0), Some(true));
        assert_eq!(s.step(None, true, false, false, None, 0), Some(false));
        assert_eq!(s.step(Some(0x75), true, true, false, None, 0), None);
        assert_eq!(s.step(Some(0x75), true, false, false, None, 0), None);
        assert_eq!(s.step(Some(0x75), true, true, false, None, 0), Some(true));
        assert_eq!(s.step(Some(0x73), true, false, false, None, 0), Some(false));
    }

    #[test]
    fn rc4_backspace_submenus_remain_gated_until_actual_close_and_release() {
        let mut s = Switch::default();
        let key = Some(0x73);
        assert_eq!(s.step(key, true, false, false, Some(false), 0), None);
        assert_eq!(s.step(key, true, true, false, Some(false), 10), Some(true));
        assert_eq!(s.step(key, true, false, false, Some(true), 20), None);
        // Backspace held and released within two submenus; visibility stays true.
        for t in [30, 50] {
            assert_eq!(s.step(key, true, false, true, Some(true), t), None);
            assert_eq!(s.step(key, true, false, false, Some(true), t + 10), None);
        }
        // At top level visibility becomes false while Backspace is still held.
        assert_eq!(s.step(key, true, false, true, Some(false), 70), None);
        assert_eq!(s.step(key, true, false, false, Some(false), 80), Some(false));
        // Next F4 press works normally; no persistent toggle desynchronization.
        assert_eq!(s.step(key, true, true, false, Some(false), 90), Some(true));
        assert_eq!(s.step(key, true, false, false, Some(true), 100), None);
        assert_eq!(s.step(key, true, true, false, Some(false), 110), None);
        assert_eq!(s.step(key, true, false, false, Some(false), 120), Some(false));
    }

    #[test]
    fn rc4_open_state_is_authoritative_and_release_wait_survives_focus_loss() {
        let mut s = Switch::default();
        let key = Some(0x73);
        assert_eq!(s.step(key, true, false, false, Some(true), 0), Some(true));
        assert_eq!(s.step(key, false, false, true, Some(false), 10), None);
        assert_eq!(s.step(key, false, false, false, Some(false), 20), None);
        assert_eq!(s.step(key, true, false, true, Some(false), 30), None);
        assert_eq!(s.step(key, true, false, false, Some(false), 40), Some(false));
        assert_eq!(s.step(key, true, false, false, Some(true), 50), Some(true));
        assert_eq!(s.step(None, true, false, false, Some(true), 60), Some(false));
    }

    #[test]
    fn rc4_unacknowledged_open_does_not_leave_controls_stuck() {
        let mut s = Switch::default();
        let key = Some(0x75); // also tests remapped configured key
        assert_eq!(s.step(key, true, false, false, Some(false), 0), None);
        assert_eq!(s.step(key, true, true, false, Some(false), 10), Some(true));
        assert_eq!(s.step(key, true, false, false, Some(false), 20), None);
        assert_eq!(s.step(key, true, false, false, Some(false), 260), Some(false));
        // Query missing after a new provisional opening: release safely.
        assert_eq!(s.step(key, true, true, false, Some(false), 270), Some(true));
        assert_eq!(s.step(key, true, false, false, None, 280), Some(false));
        // Missing ABI keeps RC2 shared-key fallback.
        assert_eq!(s.step(key, true, true, false, None, 290), Some(true));
    }

    #[test]
    fn rc4_abi_query_checks_version_size_pointer_and_return_value() {
        unsafe extern "C" fn opened() -> i32 { 1 }
        unsafe extern "C" fn closed() -> i32 { 0 }
        unsafe extern "C" fn invalid() -> i32 { -1 }
        let short = MenuHeader { size: 8, major: 1, minor: 0 };
        assert_eq!(unsafe { read_open_state(&short) }, None);
        assert_eq!(unsafe { read_open_state(core::ptr::null()) }, None);
        let mut table = MenuPrefix {
            header: MenuHeader { size: core::mem::size_of::<MenuPrefix>() as u32, major: 1, minor: 1 },
            registration_slots: [0; 6], is_menu_open: Some(opened),
        };
        assert_eq!(core::mem::size_of::<MenuPrefix>(), 64);
        assert_eq!(unsafe { read_open_state((&table as *const MenuPrefix).cast()) }, Some(true));
        table.is_menu_open = Some(closed);
        assert_eq!(unsafe { read_open_state((&table as *const MenuPrefix).cast()) }, Some(false));
        table.is_menu_open = Some(invalid);
        assert_eq!(unsafe { read_open_state((&table as *const MenuPrefix).cast()) }, None);
        table.is_menu_open = None;
        assert_eq!(unsafe { read_open_state((&table as *const MenuPrefix).cast()) }, None);
        table.is_menu_open = Some(opened);
        table.header.major = 2;
        assert_eq!(unsafe { read_open_state((&table as *const MenuPrefix).cast()) }, None);
        table.header.major = 1;
        table.header.size = 56;
        assert_eq!(unsafe { read_open_state((&table as *const MenuPrefix).cast()) }, None);
    }
}
