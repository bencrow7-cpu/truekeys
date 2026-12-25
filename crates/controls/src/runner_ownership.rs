//! R35: read-only launcher ownership diagnostics, based on the documented
//! Larp-more-better 0.8 configuration requirements of JF PC Native Controls.
//! Do not change the process environment here: the runner may already have
//! installed hooks. Absence of variables is not proof of compatibility.

use alloc::string::String;

const EXPECTED: [(&str, &str); 5] = [
    ("LARP_CONTROLS", "pad"),
    ("LARP_MAP_MOUSE", "0"),
    ("LARP_MOUSE_CAMERA", "off"),
    ("LARP_PROMPTS", "xbox"),
    ("LARP_VEHICLE_AUTO_CENTER", "on"),
];

fn report(values: [Option<&str>; 5]) -> Option<String> {
    if values.iter().all(Option::is_none) {
        return None;
    }
    let mut mismatches = 0;
    let mut missing = 0;
    let mut details = String::new();
    for ((name, expected), actual) in EXPECTED.iter().zip(values) {
        if let Some(actual) = actual {
            if !actual.trim().eq_ignore_ascii_case(expected) {
                mismatches += 1;
                details.push_str(&alloc::format!(" {name} (expected {expected});"));
            }
        } else {
            missing += 1;
            details.push_str(&alloc::format!(" {name} (unset);"));
        }
    }
    if mismatches != 0 {
        Some(alloc::format!("RUNNER INPUT WARNING: {mismatches} competing settings, {missing} unset.{details} Review runner configuration before testing; no settings changed."))
    } else if missing != 0 {
        Some(alloc::format!("RUNNER INPUT: ownership not fully verified; {missing} unset.{details} No settings changed."))
    } else {
        Some(String::from("RUNNER INPUT: all five documented LMB 0.8 input settings match; this is not a loader or prompt compatibility test."))
    }
}

#[cfg(not(test))]
pub fn check() -> Option<String> {
    let values = EXPECTED.map(|(name, _)| host::sys::env_var(name).map(|v| String::from_utf16_lossy(&v)));
    report(values.each_ref().map(|v| v.as_deref()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_is_not_a_runner_identification() {
        assert_eq!(report([None; 5]), None);
    }
    #[test]
    fn exact_profile_does_not_claim_loader_support() {
        let s = report([Some("PAD"), Some("0"), Some("off"), Some("xbox"), Some("on")]).unwrap();
        assert!(s.contains("not a loader"));
    }
    #[test]
    fn reports_competition_and_unknowns_without_mutating() {
        let s = report([Some("keyboard"), None, Some("on"), Some("xbox"), Some("on")]).unwrap();
        assert!(s.contains("2 competing settings, 1 unset") && s.contains("LARP_CONTROLS") && s.contains("LARP_MOUSE_CAMERA"));
        assert!(s.contains("no settings changed"));
    }
}
