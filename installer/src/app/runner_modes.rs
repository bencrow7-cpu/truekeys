//! Stable installer-local runner mode IDs. The shared runtime and mappings do not depend on these IDs.
//! Future adapters can register selectable modes here and implement their own validated installation route.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallRoute { Vodka, Shared { both: bool } }
#[derive(Clone, Copy)]
pub struct Mode {
    pub id: u8,
    pub label: &'static str,
    route: InstallRoute,
}
pub const MODES: [Mode; 3] = [
    Mode { id: 0, label: "VODKA", route: InstallRoute::Vodka },
    Mode { id: 1, label: "Larpmorebetter", route: InstallRoute::Shared { both: false } },
    Mode { id: 2, label: "Both runners", route: InstallRoute::Shared { both: true } },
];
pub fn valid(id: u8) -> bool { MODES.iter().any(|m| m.id == id) }
pub fn route(id: u8) -> Option<InstallRoute> { MODES.iter().find(|m| m.id == id).map(|m| m.route) }
pub fn lmb_route(id: u8) -> Option<bool> {
    match route(id) { Some(InstallRoute::Shared { both }) => Some(both), _ => None }
}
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
        assert_eq!(route(0), Some(InstallRoute::Vodka));
        assert_eq!(route(1), Some(InstallRoute::Shared { both: false }));
        assert_eq!(route(2), Some(InstallRoute::Shared { both: true }));
        assert_eq!(route(3), None);
    }
}
