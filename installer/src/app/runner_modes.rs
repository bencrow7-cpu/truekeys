//! Stable installer-local runner mode IDs. The shared runtime and mappings do not depend on these IDs.
//! Future adapters can register selectable modes here; adapter validation/installation must be added separately.
#[derive(Clone, Copy)]
pub struct Mode {
    pub id: u8,
    pub label: &'static str,
    // Existing shared helper routes: None = VODKA, Some(false) = LMB, Some(true) = Both.
    lmb: Option<bool>,
}
pub const MODES: [Mode; 3] = [
    Mode { id: 0, label: "VODKA", lmb: None },
    Mode { id: 1, label: "Larpmorebetter", lmb: Some(false) },
    Mode { id: 2, label: "Both runners", lmb: Some(true) },
];
pub fn valid(id: u8) -> bool { MODES.iter().any(|m| m.id == id) }
pub fn lmb_route(id: u8) -> Option<bool> { MODES.iter().find(|m| m.id == id).and_then(|m| m.lmb) }
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn swingers_runner_mode_ids_and_routes_are_compatible() {
        assert_eq!(MODES.map(|m| m.id), [0, 1, 2]);
        assert_eq!(lmb_route(0), None);
        assert_eq!(lmb_route(1), Some(false));
        assert_eq!(lmb_route(2), Some(true));
        assert!(!valid(3));
    }
}
