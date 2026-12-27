//! RC5: exclusive native script ownership from the RC4 controller/KBM mapper comparison.
//! These are mapper array indices, NOT the action IDs used by the read hook.
//! Require each hash and a common live owner; fail closed on ambiguity or a read failure.
use alloc::vec::Vec;

pub(crate) const SCRIPT: [(usize, u32); 6] = [
    (0x097, 0x26e9cd17), (0x073, 0x2b314a1e),
    (0x149, 0x1af81d9e), (0x260, 0x82a9b758),
    (0x130, 0x0dc15add), (0x0f5, 0xb1da5574),
];
pub(crate) const COMBAT: [(usize, u32); 4] = [
    (0x1a9, 0xf84fa74f), (0x14c, 0x07ce1e61),
    (0x299, 0xc70bfbb8), (0x0fc, 0x215bd5f2),
];

pub(crate) fn owner(mut read: impl FnMut(usize, u32) -> Option<usize>) -> Option<usize> {
    let common = read(SCRIPT[0].0, SCRIPT[0].1)?;
    if common == 0 { return None; }
    for (index, hash) in SCRIPT.into_iter().skip(1) {
        if read(index, hash)? != common { return None; }
    }
    for (index, hash) in COMBAT {
        if read(index, hash)? != 0 { return None; }
    }
    Some(common)
}

/// Cancel held activity keys on owner changes until a real release, including
/// transitions into menus, focus loss or controller handoff. A new press on
/// entry is allowed; a previous gameplay hold is not repurposed.
#[derive(Default)]
pub(crate) struct PressGate {
    owner: Option<usize>,
    blocked: Vec<u16>,
}
impl PressGate {
    pub(crate) fn step(&mut self, owner: Option<usize>, held: &mut Vec<u16>,
        scoped: impl Fn(u16) -> bool, previously_down: impl Fn(u16) -> bool) -> bool {
        self.blocked.retain(|c| held.contains(c));
        let changed = self.owner != owner;
        if changed {
            for &c in held.iter() {
                if scoped(c) && (self.owner.is_some() || previously_down(c)) && !self.blocked.contains(&c) {
                    self.blocked.push(c);
                }
            }
            self.owner = owner;
        }
        held.retain(|c| !self.blocked.contains(c));
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rc5_requires_all_six_same_owner_and_inactive_combat() {
        let read = |i, h| if SCRIPT.contains(&(i,h)) { Some(42) } else if COMBAT.contains(&(i,h)) { Some(0) } else { None };
        assert_eq!(owner(read), Some(42));
        for (index, _) in SCRIPT {
            assert_eq!(owner(|i,h| if i == index { Some(0) } else { read(i,h) }), None);
            assert_eq!(owner(|i,h| if i == index { None } else { read(i,h) }), None);
        }
        assert_eq!(owner(|i,h| if i == SCRIPT[2].0 { Some(43) } else { read(i,h) }), None);
        for (index, _) in COMBAT {
            assert_eq!(owner(|i,h| if i == index { Some(42) } else { read(i,h) }), None);
            assert_eq!(owner(|i,h| if i == index { None } else { read(i,h) }), None);
        }
    }
    #[test]
    fn rc5_remapped_keys_cancel_on_exit_and_owner_change() {
        let mut gate = PressGate::default();
        let key = 0x4a; // arbitrary remapped physical key
        let scoped = |c| c == key;
        let mut held = alloc::vec![key, 0x57];
        assert!(gate.step(Some(1), &mut held, scoped, |_| false));
        assert_eq!(held, [key, 0x57]);
        assert!(gate.step(None, &mut held, scoped, |_| true));
        assert_eq!(held, [0x57]);
        held.push(key);
        assert!(!gate.step(None, &mut held, scoped, |_| false));
        assert_eq!(held, [0x57]);
        gate.step(None, &mut held, scoped, |_| false);
        held.push(key);
        gate.step(Some(2), &mut held, scoped, |_| true);
        assert_eq!(held, [0x57]);
        gate.step(Some(2), &mut held, scoped, |_| false);
        held.push(key);
        gate.step(Some(2), &mut held, scoped, |_| false);
        assert!(held.contains(&key));
        gate.step(Some(3), &mut held, scoped, |_| false);
        assert!(!held.contains(&key));
    }
}
