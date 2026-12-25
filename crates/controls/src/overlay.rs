//! Manual external-menu input handoff, adapted from FiveNine/truekeys PR #240 (GPL-3.0).
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
static ON: AtomicBool = AtomicBool::new(false);
pub fn on() -> bool { ON.load(Relaxed) }

#[derive(Default)]
pub struct Switch {
    key: Option<u16>,
    down: bool,
    on: bool,
    resume_wait: bool,
}
impl Switch {
    pub fn step(&mut self, key: Option<u16>, focused: bool, down: bool, inputs_down: bool) -> Option<bool> {
        let was = self.on || self.resume_wait;
        if key != self.key {
            self.key = key;
            self.on = false;
            self.resume_wait = false;
            self.down = down;
        } else if key.is_none() {
            self.on = false;
            self.resume_wait = false;
        } else if focused && down && !self.down {
            self.on = !self.on;
            self.resume_wait = !self.on;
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
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_change_per_press_and_no_alt_tab_repeat() {
        let mut s = Switch::default();
        let key = Some(0x73);
        assert_eq!(s.step(key, true, false, false), None);
        assert_eq!(s.step(key, true, true, false), Some(true));
        assert_eq!(s.step(key, true, true, false), None);
        assert_eq!(s.step(key, false, true, false), None);
        assert_eq!(s.step(key, true, true, false), None);
        assert_eq!(s.step(key, true, false, false), None);
        assert_eq!(s.step(key, true, true, false), None); // close: wait for the key and click to release
        assert_eq!(s.step(key, true, false, true), None);
        assert_eq!(s.step(key, true, false, false), Some(false));
    }
    #[test]
    fn unsetting_or_remapping_releases_handoff() {
        let mut s = Switch::default();
        s.step(Some(0x73), true, false, false);
        assert_eq!(s.step(Some(0x73), true, true, false), Some(true));
        assert_eq!(s.step(None, true, false, false), Some(false));
        assert_eq!(s.step(Some(0x75), true, true, false), None);
        assert_eq!(s.step(Some(0x75), true, false, false), None);
        assert_eq!(s.step(Some(0x75), true, true, false), Some(true));
        assert_eq!(s.step(Some(0x73), true, false, false), Some(false));
    }
}
