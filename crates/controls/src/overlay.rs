//! Overlay mode (`[options] overlay_key`): for another mod's window drawn over the game. The game
//! still counts as in play then, so the cursor stays pinned to the centre (confine.rs) and clicks
//! and keys act behind the overlay. While the mode is on the cursor is out and free in the window,
//! and the game reads every action as let go. The overlay's own keyboard and mouse reads aren't
//! touched: only what the game reads from its actions is.

use core::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ON: AtomicBool = AtomicBool::new(false);

#[inline]
pub fn on() -> bool {
    external() || capturing()
}

/// The mod overlay alone. It takes priority over the pause page.
pub fn external() -> bool {
    ON.load(Relaxed)
}

/// During key capture the camera is deliberately unfocused. Only the original game
/// window in front can supply a notch then. Leave ordinary camera input alone.
pub fn accepts_wheel(external: bool, capture: bool, raw_focus: bool, in_front: impl FnOnce() -> bool) -> bool {
    !external && if capture { in_front() } else { raw_focus }
}

/// The key page waits for a key (keymenu.rs): the game gets none, as in the mode.
#[cfg(not(test))]
fn capturing() -> bool {
    crate::keymenu::capturing()
}
#[cfg(test)]
fn capturing() -> bool {
    false
}

/// Own the complete toggle press, including a hold that crosses a settings reload.
#[derive(Default)]
pub struct Switch {
    pressed: Option<u16>,
    grace_until:u64,
    release_gate:bool,
    on: bool,
}

impl Switch {
    // On the closing edge the same button could otherwise reach both its
    // gameplay alias and the game's own native action on every held frame.
    fn active(&self) -> bool {
        self.on || self.pressed.is_some() || self.release_gate
    }

    /// Losing focus is not a release. Wait for a sample of the original key.
    pub fn step(&mut self, key: Option<u16>, focused: bool, down: impl Fn(u16) -> bool) -> Option<bool> {
        let was = self.active();
        if key.is_none() {
            self.on = false;
        }
        if focused {
            if let Some(code) = self.pressed {
                if !down(code) {
                    self.pressed = None;
                }
            } else if let Some(code) = key.filter(|&code| down(code)) {
                self.on = !self.on;
                self.pressed = Some(code);
            }
        }
        let active = self.active();
        (active != was).then_some(active)
    }

    /// When available the baseline F4 menu supplies its own open/closed state.
    /// The pause key page still owns all input while capturing a binding.
    pub fn observed(&mut self,key:Option<u16>,focused:bool,down:impl Fn(u16)->bool,menu:Option<bool>,now:u64,held:bool)->Option<bool>{
        let was=self.active();
        let opening=focused && self.pressed.is_none() && !self.on && key.is_some_and(&down);
        self.step(key,focused,down);
        if let Some(open)=menu {
            if opening {self.grace_until=now.saturating_add(350)}
            if open {self.grace_until=0;self.release_gate=false}
            self.on=open || now<self.grace_until;
            if was && !self.on {self.release_gate=true}
        }
        if self.release_gate && focused && !held && self.pressed.is_none(){self.release_gate=false}
        let active=self.active();
        (was!=active).then_some(active)
    }
    /// Only accept a buffered exit press after the opening press has been released.
    pub fn exit_key(&self, key: Option<u16>) -> Option<u16> {
        key.filter(|&code| self.on && self.pressed.is_none() && code < crate::config::WHEEL_UP)
    }

    /// Makes the state what the hooks see.
    pub fn publish(&self) {
        ON.store(self.active(), Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::key_code;

    #[test]
    fn only_the_foreground_key_page_can_hear_a_wheel_while_the_camera_sleeps() {
        assert!(accepts_wheel(false, true, false, || true));
        assert!(!accepts_wheel(false, true, true, || false));
        assert!(!accepts_wheel(true, true, false, || panic!()));
        assert!(!accepts_wheel(true, false, true, || panic!()));
        for focused in [true, false] {
            assert_eq!(accepts_wheel(false, false, focused, || panic!()), focused);
        }
    }

    #[test]
    fn one_change_per_press() {
        for name in ["Mouse1", "Mouse5", "F6", "PageDown"] {
            let mut s = Switch::default();
            let key = key_code(name);
            for _ in 0..3 {
                assert_eq!(s.step(key, true, |_| false), None);
                assert_eq!(s.step(key, true, |_| true), Some(true));
                assert_eq!(s.step(key, true, |_| true), None);
                assert_eq!(s.step(key, true, |_| false), None);
                for _ in 0..10 {
                    assert_eq!(s.step(key, true, |_| true), None);
                    assert!(s.active());
                }
                assert_eq!(s.step(key, true, |_| false), Some(false));
                assert!(!s.active());
            }
        }
    }

    #[test]
    fn the_exit_listener_never_reuses_the_open_or_close_press() {
        let key = key_code("Mouse1");
        let mut s = Switch::default();
        for _ in 0..8 {
            assert_eq!(s.exit_key(key), None);
            assert_eq!(s.step(key, true, |_| true), Some(true));
            assert_eq!(s.exit_key(key), None);
            assert_eq!(s.step(key, true, |_| false), None);
            assert_eq!(s.exit_key(key), key);
            assert_eq!(s.step(key, true, |_| true), None);
            assert_eq!(s.exit_key(key), None);
            assert_eq!(s.step(key, true, |_| false), Some(false));
        }
    }

    #[test]
    fn taking_the_key_away_turns_it_off() {
        let mut s = Switch::default();
        s.step(key_code("F6"), true, |_| true);
        assert_eq!(s.step(None, true, |_| false), Some(false));
        assert_eq!(s.step(None, true, |_| panic!("no key to poll")), None);
    }

    #[test]
    fn closing_press_survives_focus_loss_and_live_remapping() {
        let click = key_code("Mouse1").unwrap();
        for next in [None, key_code("F6"), Some(click)] {
            let mut s = Switch::default();
            for down in [true, false, true] {
                s.step(Some(click), true, |_| down);
            }
            assert_eq!(s.step(next, false, |_| panic!("unfocused")), None);
            assert_eq!(s.step(next, true, |code| code == click), None);
            assert!(s.active());
            assert_eq!(s.step(next, true, |_| false), Some(false));
            if next != Some(click) {
                assert_eq!(s.step(next, true, |code| code == click), None);
                assert!(!s.active());
            }
        }
    }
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


#[test]
fn cnf_vise_closes_without_stealing_click(){
 let mut s=Switch::default();
 let k=Some(0x73);
 assert_eq!(s.observed(k,true,|_|true,Some(false),1,false),Some(true));
 assert_eq!(s.observed(k,true,|_|false,Some(true),50,false),None);
 assert_eq!(s.observed(k,true,|_|false,Some(false),200,true),None);
 assert_eq!(s.observed(k,true,|_|false,Some(false),210,false),Some(false));
}
