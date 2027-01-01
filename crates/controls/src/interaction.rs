//! Native prompts own their key. Suppress only the extra melee alias.
//! A hold prompt can still use that alias on a short release.

use crate::config::{Config, Target, What};
use alloc::{string::String, vec::Vec};
use truekeys_host::lock::Lock;

// The mouse layer has its own bin/throw prompts. For foot bindings use
// every native action sharing the configured melee key, including actions
// known only by index. No icon number, physical key or English text lookup.
const MOUSE_HINTS: [&str; 4] = ["CONTEXT_RT", "SCRIPT_RT", "ID_2B1", "ATTACK"];
const FRESH_MS: u64 = 120;

/// Exact native action, owned layer and cancellation layer; no controller emulation.
pub(crate) const ACTIVITY_PROMPTS: [(&str, &str, &str); 7] = [
    ("r55_activity_x", "r55_activity_x_cancelled", "CONTEXT_X"),
    ("r55_activity_navigation", "r55_activity_navigation_cancelled", "SCRIPT_PAD_LEFT"),
    ("r55_activity_right", "r55_activity_right_cancelled", "SCRIPT_PAD_RIGHT"),
    ("r55_activity_up", "r55_activity_up_cancelled", "SCRIPT_PAD_UP"),
    ("r55_activity_down", "r55_activity_down_cancelled", "SCRIPT_PAD_DOWN"),
    ("r55_activity_view", "r55_activity_view_cancelled", "SCRIPT_RS"),
    ("r55_activity_option", "r55_activity_option_cancelled", "SCRIPT_RLEFT"),
];

/// These are existing RT-family labels, not a claim that any uniquely means TV.
pub(crate) const R56_RT_PROMPTS: [(&str, &str, &str); 3] = [
    ("r56_activity_context_rt", "r56_activity_context_rt_cancelled", "CONTEXT_RT"),
    ("r56_activity_script_rt", "r56_activity_script_rt_cancelled", "SCRIPT_RT"),
    ("r56_activity_dance", "r56_activity_dance_cancelled", "DANCE"),
];

pub(crate) fn scripted_direction(action: &str) -> bool {
    matches!(action, "SCRIPT_PAD_LEFT" | "SCRIPT_PAD_RIGHT" | "SCRIPT_PAD_UP" | "SCRIPT_PAD_DOWN")
}

/// No ordinary aim, combat or generic context prompt can opt into standalone
/// scripted navigation. A known script direction is the positive evidence.
pub(crate) fn standalone_script(eligible: bool, empty: bool, aim: bool, exact_direction: bool) -> bool {
    eligible && empty && !aim && exact_direction
}

struct Hint {
    label: String,
    hash: u32,
    key: u16,
    source: &'static str,
    seen: u64,
    ring: u64,
}

fn fresh(when: u64, now: u64) -> bool {
    when != 0 && now.saturating_sub(when) <= FRESH_MS
}

impl Hint {
    fn hold(&self, now: u64) -> bool {
        // The carried item's single-icon action has no name in actions.tsv.
        // Repeated icons of one button represent a hold ring, not a combo.
        self.source == "foot"
            && self.label != "THROW_CANCEL"
            && (self.label == "ID_2AB"
                || self.label.ends_with("_HOLD")
                || self.label.ends_with("_HOLD_ON")
                || fresh(self.ring, now))
    }
}

pub(crate) struct Hints(Lock<Vec<Hint>>);

pub(crate) fn token_id(part: &str) -> Option<u32> {
    let name = part
        .trim()
        .trim_start_matches('~')
        .split(['~', '|'])
        .next()?;
    if let Some(hex) = name.strip_prefix("INPUTHC_0x") {
        return u32::from_str_radix(hex, 16).ok();
    }
    name.strip_prefix("INPUT_")?;
    Some(truekeys_host::hash::joaat(name))
}

impl Hints {
    pub const fn new() -> Self {
        Self(Lock::new(Vec::new()))
    }

    pub fn configure(&self, cfg: &Config, hashes: &[u32]) {
        let foot = cfg.chain("foot", false);
        let r4 = cfg.has_section("melee_combat");
        let aim = cfg.chain("foot", true);
        let combat = cfg.with_layer(foot.clone(), "melee_combat");
        let mut entries = Vec::new();
        for (label, &key) in cfg.keybind.iter().map(|(name, key)| (name, key)) {
            let hash = if let Some(hex) = label.strip_prefix("ID_") {
                let Some(&id) = usize::from_str_radix(hex, 16)
                    .ok()
                    .and_then(|i| hashes.get(i))
                else {
                    continue;
                };
                id
            } else {
                truekeys_host::hash::joaat(&alloc::format!("INPUT_{label}"))
            };
            let mut add = |source| {
                entries.push(Hint {
                    label: label.clone(),
                    hash,
                    key,
                    source,
                    seen: 0,
                    ring: 0,
                })
            };
            // Only these native RT-family activity prompts opt in. ATTACK/SHOVE
            // are combat/door prompts, not residential activity evidence.
            if cfg.has_section("r31_activity_native")
                && matches!(label.as_str(), "DANCE" | "DANCE_MOVE_B" | "SCRIPT_RT" | "CONTEXT_RT" | "ID_2B1")
                && cfg.binds_in("r31_activity_native", key) {
                add("r31_activity");
            }
            if cfg.has_section("r32_activity_triggers")
                && matches!(label.as_str(), "CONTEXT_RT" | "CONTEXT_LT" | "SCRIPT_RT" | "SCRIPT_LT")
                && cfg.binds_in("r32_activity_triggers", key) {
                add("r32_activity_triggers");
            }
            // Exact advertised script controls only. An unknown hash or ordinary
            // combat prompt must not turn a key into a household/activity key.
            for (section, _, action) in ACTIVITY_PROMPTS.into_iter().chain(R56_RT_PROMPTS) {
                if label == action && cfg.binds_in(section, key) {
                    add(section);
                }
            }
            if cfg.has_section("r32_armed_defense")
                && matches!(label.as_str(), "THROW_CANCEL" | "THROWABLE_INCREASE_THROW_SPEED" | "THROWABLE_DECREASE_THROW_SPEED") {
                add("r32_native_throw");
            }
            if MOUSE_HINTS.contains(&label.as_str()) {
                add("melee");
                if cfg.has_section("melee_timing") { add("melee_timing"); }
            }
            if cfg.has_section("combat_intent") && label == "SHOVE" { add("melee"); }
            if cfg.has_section("r27_drop") && label == "DROP_WEAPON" { add("r27_drop"); }
            // R8 watches the actual carried-item and throw-cancel prompts, even
            // if the configured disposal key has no melee alias to protect.
            if cfg.has_section("carried_aim") && matches!(label.as_str(), "ID_2AB" | "THROW_CANCEL") {
                add("carried_aim");
            }
            if let Some(("foot", targets)) = cfg.lookup_with_source(&foot, key) {
                if targets.iter().any(|t| melee_alias(cfg, t).is_some()) {
                    add("foot");
                }
            }
            if r4 {
                for (name, chain) in [("aim", &aim), ("melee_combat", &combat)] {
                    if let Some((source, targets)) = cfg.lookup_with_source(chain, key) {
                        if source == name && targets.iter().any(|t| context_alias(cfg, source, t).is_some()) {
                            add(name);
                        }
                    }
                }
            }
        }
        *self.0.lock() = entries;
    }

    fn matches(h: &Hint, part: &str, hash: u32) -> bool {
        h.hash == hash
            || part
                .trim()
                .trim_start_matches('~')
                .split(['~', '|'])
                .next()
                .and_then(|s| s.strip_prefix("INPUT_"))
                == Some(&h.label)
    }

    pub fn watches(&self, token: &str) -> bool {
        let entries = self.0.lock();
        token.split(',').any(|part| {
            token_id(part).is_some_and(|id| entries.iter().any(|h| Self::matches(h, part, id)))
        })
    }

    // Record the HUD action independently of the current layer. It can be
    // drawn before [melee] activates or remain cached across a layer change.
    // Only the matching layer's extra melee binding is filtered at dispatch.
    pub fn observe(&self, token: &str, now: u64) {
        self.observe_icons(token, now, false);
    }

    pub fn observe_icons(&self, token: &str, now: u64, ring: bool) {
        let mut entries = self.0.lock();
        for part in token.split(',') {
            let Some(id) = token_id(part) else { continue };
            for h in entries.iter_mut() {
                if Self::matches(h, part, id) {
                    if ACTIVITY_PROMPTS.iter().chain(R56_RT_PROMPTS.iter()).any(|(section, _, _)| *section == h.source) && token.contains(',') { continue; }
                    if ring || (fresh(h.seen, now) && fresh(h.ring, now)) {
                        h.ring = now;
                    }
                    h.seen = now;
                }
            }
        }
    }

    pub fn clear(&self) {
        for h in self.0.lock().iter_mut() {
            h.seen = 0;
            h.ring = 0;
        }
    }

    /// Positive, fresh HUD evidence; never assume that an empty weapon hand
    /// implies a carried object. Both prompts can be refreshed by visible widgets.
    pub fn carried_hint(&self, now: u64) -> bool {
        self.0.lock().iter().any(|h| h.source == "carried_aim" && fresh(h.seen, now))
    }

    pub fn activity_hint(&self, key: u16, now: u64) -> Option<String> {
        self.for_button(key, "r31_activity", now, |h| h.label.clone())
    }

    pub fn dual_trigger_hint(&self, now: u64) -> bool {
        self.0.lock().iter().any(|h| h.source == "r32_activity_triggers" && fresh(h.seen, now))
    }

    /// A configured native key has its exact script/context prompt visible.
    pub fn r55_activity_hint(&self, key: u16, section: &str, now: u64) -> bool {
        self.for_button(key, section, now, |_| ()).is_some()
    }

    pub fn script_direction_hint(&self, now: u64) -> bool {
        self.0.lock().iter().any(|h| scripted_direction(&h.label)
            && ACTIVITY_PROMPTS.iter().any(|(section, _, _)| *section == h.source)
            && fresh(h.seen, now))
    }

    /// If the same key advertises competing RT options, retain native fallback.
    pub fn exact_rt_hint(&self, key: u16, section: &str, now: u64) -> bool {
        let entries = self.0.lock();
        let mut matching = entries.iter().filter(|h| h.key == key && fresh(h.seen, now)
            && R56_RT_PROMPTS.iter().any(|(source, _, _)| *source == h.source));
        matching.next().is_some_and(|h| h.source == section) && matching.next().is_none()
    }

    pub fn native_throw_hint(&self, now: u64) -> bool {
        self.0.lock().iter().any(|h| h.source == "r32_native_throw" && fresh(h.seen, now))
    }

    pub fn weapon_drop_hint(&self, now: u64) -> bool {
        self.0.lock().iter().any(|h| h.source == "r27_drop" && fresh(h.seen, now))
    }

    // ATTACK is shared by contextual actions; only the caller's positively known
    // neutral empty-hand state may use this hint. It is not a globally unique door ID.
    pub fn context_attack(&self, now: u64) -> bool {
        self.0.lock().iter().any(|h| h.source == "melee" && matches!(h.label.as_str(), "ATTACK" | "SHOVE") && fresh(h.seen, now))
    }

    fn for_button<T>(
        &self,
        button: u16,
        source: &str,
        now: u64,
        select: impl FnOnce(&Hint) -> T,
    ) -> Option<T> {
        let entries = self.0.lock();
        // A tap prompt takes precedence even if a hold ring lingers behind it.
        entries
            .iter()
            .filter(|h| h.key == button && h.source == source && fresh(h.seen, now))
            .min_by_key(|h| {
                (
                    h.hold(now),
                    h.label != "THROW_CANCEL",
                    core::cmp::Reverse(h.seen),
                )
            })
            .map(select)
    }
}

/// A carry prompt cannot classify a positively identified firearm as a prop.
pub(crate) fn carried_prompt_for_hand(hint: bool, recognized_melee: bool,
    confirmed_firearm: bool, r32: bool, r55: bool) -> bool {
    hint && !(r32 && recognized_melee) && !(r55 && confirmed_firearm)
}

/// A native paired-trigger activity keeps ownership while either physical trigger
/// remains held, regardless of which is pressed first. Context loss ends ownership.
pub(crate) fn native_trigger_pair(owned: bool, eligible: bool, held: bool, hint: bool) -> bool {
    eligible && held && (owned || hint)
}

/// Own one native activity press until release. A disappearing prompt is
/// normal while scrubbing/dancing; only actual context loss cancels the press.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ActivityPress {
    #[default]
    Idle,
    Native(u16),
    Cancelled(u16),
}

impl ActivityPress {
    pub fn step(&mut self, held: &[u16], start: Option<u16>, eligible: bool) {
        *self = match *self {
            Self::Native(key) if !held.contains(&key) => Self::Idle,
            Self::Native(key) if !eligible => Self::Cancelled(key),
            Self::Cancelled(key) if !held.contains(&key) => Self::Idle,
            Self::Idle if eligible => start.filter(|key| held.contains(key)).map_or(Self::Idle, Self::Native),
            current => current,
        };
    }
}

/// Keep native input for the entire press, even if the prompt is consumed
/// immediately. Holding a punch when a new prompt appears must not change it.
#[derive(Default)]
pub(crate) struct Presses(Vec<Guard>);

struct Guard {
    code: u16,
    source: &'static str,
    filtered: Vec<Target>,
    pending_tap: Option<(u16, u64)>,
}

fn melee_alias(cfg: &Config, t: &Target) -> Option<u16> {
    match t.what {
        What::Key(key)
            if cfg
                .keybind
                .iter()
                .any(|(a, k)| *k == key && a == "MELEE_ATTACK") =>
        {
            Some(key)
        }
        _ => None,
    }
}

// In R4's combat V layer, guard the extra grapple alias instead of the strike alias.
fn context_alias(cfg: &Config, source: &str, t: &Target) -> Option<u16> {
    if source != "melee_combat" {
        return melee_alias(cfg, t);
    }
    match t.what {
        What::Key(key) if cfg.keybind.iter().any(|(a, k)| *k == key && a == "MELEE_GRAPPLE") => Some(key),
        _ => None,
    }
}

fn without_melee(cfg: &Config, source: &str, targets: &[Target]) -> Option<(u16, Vec<Target>)> {
    let key = targets.iter().find_map(|t| context_alias(cfg, source, t))?;
    Some((
        key,
        targets
            .iter()
            .filter(|t| context_alias(cfg, source, t).is_none())
            .cloned()
            .collect(),
    ))
}

impl Presses {
    pub fn awaiting_release_for(&self, code: u16) -> bool {
        self.0
            .iter()
            .any(|guard| guard.code == code && guard.pending_tap.is_some())
    }

    pub fn awaiting_release(&self) -> bool {
        self.0.iter().any(|guard| guard.pending_tap.is_some())
    }

    /// A recognized contextual prompt has suppressed the extra melee alias.
    /// The custom exclusive-melee path must also permit the native mouse input.
    pub fn guards_mouse_melee(&self, code: u16) -> bool {
        self.0.iter().any(|guard| guard.code == code && matches!(guard.source, "melee" | "melee_timing"))
    }

    // A held native Drop stays with the game. Defer just its extra melee
    // alias to a short release. Cancel wins even if it appeared mid-press.
    pub fn finish_frame(
        &mut self,
        cfg: &Config,
        chain: Option<&[usize]>,
        hints: &Hints,
        held: &[u16],
        now: u64,
    ) -> Option<u16> {
        let mut kick = None;
        self.0.retain_mut(|guard| {
            let down = held.contains(&guard.code);
            if let Some((alias, deadline)) = guard.pending_tap {
                let same_binding = chain
                    .and_then(|c| cfg.lookup_with_source(c, guard.code))
                    .is_some_and(|(source, _)| source == guard.source);
                let cancel =
                    hints.for_button(guard.code, guard.source, now, |h| !h.hold(now)) == Some(true);
                if now >= deadline || cancel || !same_binding {
                    guard.pending_tap = None;
                } else if !down {
                    kick = Some(alias);
                }
            }
            down
        });
        kick
    }

    // Keep an accepted press guarded through a live reload, but use the
    // latest targets for every other binding on that key.
    pub fn reload(&mut self, cfg: &Config) {
        self.0.retain_mut(|guard| {
            let chain = cfg.with_layer(Vec::new(), guard.source);
            let Some((_, filtered)) = cfg
                .lookup(&chain, guard.code)
                .and_then(|ts| without_melee(cfg, guard.source, ts))
            else {
                return false;
            };
            guard.filtered = filtered;
            guard.pending_tap = None;
            true
        });
    }

    pub fn press(
        &mut self,
        cfg: &Config,
        chain: &[usize],
        hints: &Hints,
        code: u16,
        now: u64,
    ) -> Option<String> {
        if self.0.iter().any(|guard| guard.code == code) {
            return None;
        }
        let (source, targets) = match cfg.lookup_with_source(chain, code) {
            Some(active) => active,
            // A native click can start when no layer adds melee. If its
            // prompt is visible at that point, guard the dormant alias so
            // [melee] becoming active cannot turn that hold into a punch.
            None if cfg.binds_in("melee", code) => {
                cfg.lookup_with_source(&cfg.with_layer(Vec::new(), "melee"), code)?
            }
            None => return None,
        };
        let (label, source, hold) = hints.for_button(code, source, now, |h| {
            (h.label.clone(), h.source, h.hold(now))
        })?;
        let (alias, mut filtered) = without_melee(cfg, source, targets)?;
        // R11: restore the old native X tap for a positively observed shove/X
        // context, never for a normal grapple, cancellation, carry or firearm.
        // A short pulse avoids continuing melee after the prompt is consumed.
        let kick = cfg.has_section("melee_defense")
            && matches!(source, "foot" | "melee_combat")
            && matches!(label.as_str(), "SHOVE" | "CONTEXT_X")
            && !hold
            && cfg.keybind.iter().any(|(a, k)| *k == code && a == "SHOVE");
        if kick {
            filtered.retain(|t| !matches!(t.what, What::Key(c)
                if cfg.keybind.iter().any(|(a, k)| *k == c && a == "MELEE_GRAPPLE")));
            if let Some((_, key)) = cfg.keybind.iter().find(|(a, _)| a == "MELEE_ATTACK") {
                filtered.push(Target { what: What::Key(*key), tap: true, short: false,
                    hold: false, window: (0, 0), toggle: false });
            }
        }
        self.0.push(Guard {
            code,
            source,
            filtered,
            pending_tap: (hold && source != "melee_combat").then_some((alias, now.saturating_add(cfg.hold_ms))),
        });
        Some(label)
    }

    /// Keep the native action and any other layer's binding intact.
    pub fn lookup<'a>(
        &'a self,
        cfg: &'a Config,
        chain: &[usize],
        code: u16,
    ) -> Option<&'a [Target]> {
        let (source, targets) = cfg.lookup_with_source(chain, code)?;
        if let Some(guard) = self.0.iter().find(|g| g.code == code && g.source == source) {
            return Some(&guard.filtered);
        }
        Some(targets)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::key_code;

    fn configured(cfg: &Config) -> Hints {
        let hashes: Vec<_> = include_str!("../../../data/actions.tsv")
            .lines()
            .map(|line| {
                let hash = line.split('\t').nth(1).unwrap();
                u32::from_str_radix(hash.trim_start_matches("0x"), 16).unwrap()
            })
            .collect();
        let hints = Hints::new();
        hints.configure(cfg, &hashes);
        hints
    }

    fn stock() -> Config {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        cfg
    }

    fn alias(targets: &[Target], name: &str) -> bool {
        targets
            .iter()
            .any(|t| matches!(t.what, What::Key(c) if c == key_code(name).unwrap()))
    }

    #[test]
    fn r55_confirmed_firearm_never_loses_strike_to_carried_prompt() {
        assert!(carried_prompt_for_hand(true, false, true, true, false)); // old INIs
        assert!(!carried_prompt_for_hand(true, false, true, true, true));
        assert!(carried_prompt_for_hand(true, false, false, true, true)); // actual carry
        assert!(!carried_prompt_for_hand(true, true, false, true, true)); // known melee
        assert!(!carried_prompt_for_hand(false, false, false, true, true));
    }

    #[test]
    fn r55_exact_context_prompts_follow_config_and_expire() {
        let (cfg, notes) = Config::parse("[native]\nJ = CONTEXT_X\nLeft = SCRIPT_PAD_LEFT\n[r55_activity_x : -]\nJ = key:J\n[r55_activity_navigation : -]\nLeft = key:Left\n");
        assert!(notes.is_empty(), "{notes:?}");
        let h = configured(&cfg);
        let j = key_code("J").unwrap();
        let left = key_code("Left").unwrap();
        for label in ["INPUT_ATTACK", "INPUT_SHOVE", "INPUT_CONTEXT_LT", "INPUT_SCRIPT_PAD_RIGHT"] {
            h.observe(label, 100);
            assert!(!h.r55_activity_hint(j, "r55_activity_x", 101));
            assert!(!h.r55_activity_hint(left, "r55_activity_navigation", 101));
        }
        h.observe("INPUT_CONTEXT_X", 110);
        assert!(h.r55_activity_hint(j, "r55_activity_x", 111));
        assert!(!h.r55_activity_hint(key_code("N").unwrap(), "r55_activity_x", 111));
        assert!(!h.r55_activity_hint(left, "r55_activity_navigation", 111));
        h.observe("INPUT_SCRIPT_PAD_LEFT", 120);
        assert!(h.r55_activity_hint(left, "r55_activity_navigation", 121));
        assert!(!h.r55_activity_hint(left, "r55_activity_navigation", 241));
        h.clear();
        assert!(!h.r55_activity_hint(j, "r55_activity_x", 121));
    }

    #[test]
    fn v11_activity_prompt_table_is_exact_and_excludes_combo_tokens() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-swingers-1.1-rc1.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let h = configured(&cfg);
        for (section, _, action) in ACTIVITY_PROMPTS {
            let key = cfg.keybind.iter().find(|(name, _)| name == action).expect("native key exists").1;
            h.clear();
            h.observe(&alloc::format!("INPUT_{action},INPUT_ATTACK"), 100);
            assert!(!h.r55_activity_hint(key, section, 101));
            h.observe(&alloc::format!("INPUT_{action}"), 110);
            assert!(h.r55_activity_hint(key, section, 111));
            assert!(!h.r55_activity_hint(key, section, 231));
        }
    }

    #[test]
    fn rc3_standalone_requires_exact_script_direction_and_empty_hand() {
        assert!(standalone_script(true, true, false, true));
        assert!(!standalone_script(false, true, false, true));
        assert!(!standalone_script(true, false, false, true));
        assert!(!standalone_script(true, true, true, true));
        assert!(!standalone_script(true, true, false, false));
        assert!(!scripted_direction("CONTEXT_X"));
    }

    #[test]
    fn rc3_rt_prompt_is_exact_and_ambiguous_prompts_fall_back() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-swingers-1.1-rc3.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let h = configured(&cfg);
        let key = key_code("Mouse1").unwrap();
        h.observe("INPUT_DANCE,INPUT_ATTACK", 100);
        assert!(!h.exact_rt_hint(key, "r56_activity_dance", 101));
        h.observe("INPUT_DANCE", 110);
        assert!(h.exact_rt_hint(key, "r56_activity_dance", 111));
        h.observe("INPUT_SCRIPT_RT", 112);
        assert!(!h.exact_rt_hint(key, "r56_activity_dance", 113));
        assert!(!h.exact_rt_hint(key, "r56_activity_script_rt", 113));
        assert!(!h.exact_rt_hint(key, "r56_activity_dance", 233));
    }

    #[test]
    fn r32_native_pair_retains_ownership_across_second_trigger_and_release() {
        assert!(!native_trigger_pair(false, true, true, false));
        let first = native_trigger_pair(false, true, true, true);
        assert!(first);
        assert!(native_trigger_pair(first, true, true, false)); // prompt consumed, second trigger held
        assert!(!native_trigger_pair(first, true, false, false)); // both released
        assert!(!native_trigger_pair(first, false, true, true)); // context lost
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r32.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let h = configured(&cfg);
        h.observe("INPUT_CONTEXT_RT", 100);
        assert!(h.dual_trigger_hint(101));
        assert!(!h.dual_trigger_hint(221));
        h.clear();
        h.observe("INPUT_DANCE", 100);
        assert!(!h.dual_trigger_hint(101));
        h.observe("INPUT_ATTACK", 100);
        assert!(!h.native_throw_hint(101));
        h.observe("INPUT_THROW_CANCEL", 100);
        assert!(h.native_throw_hint(101));
    }

    #[test]
    fn r31_activity_prompts_are_fresh_and_remappable_without_combat_prompts() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r31.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let hints = configured(&cfg);
        let click = key_code("Mouse1").unwrap();
        for token in ["INPUT_DANCE", "INPUT_DANCE_MOVE_B", "INPUT_SCRIPT_RT", "INPUT_CONTEXT_RT", "INPUTHC_0x0d1cac3e"] {
            hints.clear();
            hints.observe(token, 100);
            assert!(hints.activity_hint(click, 101).is_some(), "{token}");
            assert!(hints.activity_hint(click, 221).is_none(), "{token}");
        }
        hints.clear();
        for token in ["INPUT_ATTACK", "INPUT_SHOVE", "INPUT_MELEE_ATTACK", "INPUT_CONTEXT_LT", "INPUT_THROW_CANCEL"] {
            hints.observe(token, 100);
            assert!(hints.activity_hint(click, 101).is_none(), "{token}");
        }
        let (remap, _) = Config::parse("[native]\nMouse4 = DANCE SCRIPT_RT\n[r31_activity_native : -]\nMouse4 = key:Mouse4\n");
        let h = configured(&remap);
        h.observe("INPUT_DANCE", 100);
        assert!(h.activity_hint(click, 101).is_none());
        assert!(h.activity_hint(key_code("Mouse4").unwrap(), 101).is_some());
    }

    #[test]
    fn r31_activity_press_keeps_native_hold_and_cancels_until_release() {
        use ActivityPress::*;
        let mut press = Idle;
        let key = key_code("Mouse1").unwrap();
        press.step(&[key], Some(key), false);
        assert_eq!(press, Idle);
        press.step(&[key], Some(key), true);
        assert_eq!(press, Native(key));
        press.step(&[key], None, true);
        assert_eq!(press, Native(key)); // prompt may disappear during the activity
        press.step(&[key], None, false);
        assert_eq!(press, Cancelled(key));
        press.step(&[key], Some(key), true);
        assert_eq!(press, Cancelled(key));
        press.step(&[], None, true);
        assert_eq!(press, Idle);
        press.step(&[key], None, true);
        assert_eq!(press, Idle); // ordinary attack without activity evidence
    }

    #[test]
    fn r8_carry_evidence_uses_fresh_item_prompts_not_npc_prompts() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r8.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let hints = configured(&cfg);
        assert!(!hints.carried_hint(100));
        hints.observe("INPUT_INTERACT_LOCKON_POS", 100);
        assert!(!hints.carried_hint(101));
        assert!(hints.watches("INPUTHC_0xa9f2f468"));
        hints.observe("INPUTHC_0xa9f2f468", 110);
        assert!(hints.carried_hint(111));
        assert!(!hints.carried_hint(1000));
        hints.observe("INPUT_THROW_CANCEL", 1001);
        assert!(hints.carried_hint(1002));
        hints.clear();
        assert!(!hints.carried_hint(1003));
        let (older, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r7.ini"));
        let legacy = configured(&older);
        legacy.observe("INPUT_THROW_CANCEL", 1100);
        assert!(!legacy.carried_hint(1101));
    }

    #[test]
    fn r11_context_tap_only_for_fresh_kick_prompt_keeps_other_routes() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r11.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let v = key_code("V").unwrap();
        let f23 = key_code("F23").unwrap();
        let chain = cfg.with_layer(cfg.with_layer(cfg.chain("foot", true), "melee"), "melee_combat");
        let hints = configured(&cfg);
        for label in ["SHOVE", "CONTEXT_X"] {
            let mut keys = Presses::default();
            hints.clear();
            assert!(keys.press(&cfg, &chain, &hints, v, 100).is_none());
            assert!(alias(keys.lookup(&cfg, &chain, v).unwrap(), "F12"));
            hints.observe(&alloc::format!("INPUT_{label}"), 200);
            assert_eq!(keys.press(&cfg, &chain, &hints, v, 201).as_deref(), Some(label));
            let guarded = keys.lookup(&cfg, &chain, v).unwrap();
            assert!(alias(guarded, "V"));
            assert!(!alias(guarded, "F12"));
            assert!(guarded.iter().any(|t| t.what == What::Key(f23) && t.tap));
            assert_eq!(keys.finish_frame(&cfg, Some(&chain), &hints, &[], 202), None);
            assert!(alias(keys.lookup(&cfg, &chain, v).unwrap(), "F12"));
        }
        hints.clear();
        hints.observe("INPUT_THROW_CANCEL", 300);
        let mut keys = Presses::default();
        assert_eq!(keys.press(&cfg, &chain, &hints, v, 301).as_deref(), Some("THROW_CANCEL"));
        let guarded = keys.lookup(&cfg, &chain, v).unwrap();
        assert!(alias(guarded, "V") && !alias(guarded, "F12") && !alias(guarded, "F23"));
    }

    #[test]
    fn r4_context_v_filters_grapple_but_keeps_native_shove_and_normal_grapple() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r4.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let v = key_code("V").unwrap();
        let chain = cfg.with_layer(cfg.with_layer(cfg.chain("foot", true), "melee"), "melee_combat");
        let hints = configured(&cfg);
        let mut keys = Presses::default();
        assert!(keys.press(&cfg, &chain, &hints, v, 100).is_none());
        assert!(alias(keys.lookup(&cfg, &chain, v).unwrap(), "F12"));
        hints.observe("INPUT_SHOVE", 200);
        assert_eq!(keys.press(&cfg, &chain, &hints, v, 201).as_deref(), Some("SHOVE"));
        let guarded = keys.lookup(&cfg, &chain, v).unwrap();
        assert!(alias(guarded, "V"));
        assert!(!alias(guarded, "F12"));
        assert_eq!(keys.finish_frame(&cfg, Some(&chain), &hints, &[], 300), None);
        assert!(alias(keys.lookup(&cfg, &chain, v).unwrap(), "F12"));
    }

    #[test]
    fn r4_context_mouse_prompt_keeps_throw_native_while_ordinary_melee_returns() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r4.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let click = key_code("Mouse1").unwrap();
        let chain = cfg.with_layer(cfg.with_layer(cfg.chain("foot", true), "melee"), "melee_combat");
        let hints = configured(&cfg);
        let mut keys = Presses::default();
        hints.observe("INPUT_CONTEXT_RT", 200);
        assert_eq!(keys.press(&cfg, &chain, &hints, click, 201).as_deref(), Some("CONTEXT_RT"));
        assert!(keys.guards_mouse_melee(click));
        assert!(!alias(keys.lookup(&cfg, &chain, click).unwrap(), "F23"));
        keys.finish_frame(&cfg, Some(&chain), &hints, &[], 400);
        assert!(keys.press(&cfg, &chain, &hints, click, 500).is_none());
        assert!(alias(keys.lookup(&cfg, &chain, click).unwrap(), "F23"));
    }

    #[test]
    fn cached_dispose_and_throw_stay_native_across_icon_and_layer_changes() {
        let cfg = stock();
        let click = key_code("Mouse1").unwrap();
        let foot = cfg.chain("foot", false);
        let melee = cfg.with_layer(foot.clone(), "melee");
        for first in ["INPUTHC_0x0d1cac3e", "~INPUTHC_0x07ce1e61~"] {
            let hints = configured(&cfg);
            let mut keys = Presses::default();
            let mut widgets = crate::prompt_widgets::Widgets::new();
            if hints.watches(first) {
                widgets.remember(1, 123);
            }
            // Widget created before its icons, then on screen for ten seconds.
            // There are no new callbacks from the icon resolver in that time.
            let visible = |token: &str, now: u64| {
                widgets.visit(
                    |at, bytes| match at {
                        1 => {
                            bytes[..8].copy_from_slice(&123usize.to_le_bytes());
                            bytes[0x155] = 1;
                            bytes[0x160..0x168].copy_from_slice(&2usize.to_le_bytes());
                            bytes[0x1c8] = 1;
                            true
                        }
                        2 => {
                            bytes[..token.len()].copy_from_slice(token.as_bytes());
                            true
                        }
                        _ => false,
                    },
                    |text| hints.observe(text, now),
                );
            };
            visible(first, 10_000);
            assert!(
                keys.press(&cfg, &melee, &hints, click, 10_000).is_some(),
                "{first}"
            );
            assert!(keys.lookup(&cfg, &melee, click).unwrap().is_empty());
            assert!(keys.guards_mouse_melee(click));
            visible("INPUT_ATTACK", 10_200);
            visible("INPUT_THROW_CANCEL", 10_360);
            assert_eq!(
                keys.finish_frame(&cfg, Some(&foot), &hints, &[click], 10_370),
                None
            );
            assert!(keys.lookup(&cfg, &foot, click).is_none());
            assert!(keys.lookup(&cfg, &melee, click).unwrap().is_empty());
            assert_eq!(
                keys.finish_frame(&cfg, Some(&melee), &hints, &[], 11_000),
                None
            );
            assert!(keys.press(&cfg, &melee, &hints, click, 11_100).is_none());
            assert!(!keys.guards_mouse_melee(click));
            assert!(alias(keys.lookup(&cfg, &melee, click).unwrap(), "F23"));
        }
    }

    #[test]
    fn native_throw_started_before_melee_layer_does_not_turn_into_a_punch() {
        let cfg = stock();
        let click = key_code("Mouse1").unwrap();
        let foot = cfg.chain("foot", false);
        let melee = cfg.with_layer(foot.clone(), "melee");
        let hints = configured(&cfg);
        let mut keys = Presses::default();
        hints.observe("INPUT_ID_2B1", 100);
        keys.press(&cfg, &foot, &hints, click, 105);
        assert!(keys.lookup(&cfg, &foot, click).is_none());
        hints.clear();
        assert_eq!(
            keys.finish_frame(&cfg, Some(&melee), &hints, &[click], 500),
            None
        );
        assert!(keys.lookup(&cfg, &melee, click).unwrap().is_empty());
        assert_eq!(
            keys.finish_frame(&cfg, Some(&melee), &hints, &[], 600),
            None
        );
        assert!(alias(keys.lookup(&cfg, &melee, click).unwrap(), "F23"));
    }

    #[test]
    fn native_click_wins_without_cancel_or_aim_and_melee_returns_on_next_press() {
        let cfg = stock();
        let chain = cfg.with_layer(cfg.chain("foot", false), "melee");
        let click = key_code("Mouse1").unwrap();
        for token in [
            "INPUT_CONTEXT_RT",
            "~INPUTHC_0x0d1cac3e~",
            "INPUTHC_0x07ce1e61|0",
            "INPUT_SCRIPT_RT",
        ] {
            let hints = configured(&cfg);
            let mut presses = Presses::default();
            hints.observe(token, 1000);
            assert!(
                presses
                    .press(&cfg, &chain, &hints, click, 1017)
                    .as_deref()
                    .is_some(),
                "{token}"
            );
            assert!(presses.lookup(&cfg, &chain, click).unwrap().is_empty());
            assert!(cfg
                .keybind
                .iter()
                .any(|(a, k)| a == "ATTACK" && *k == click));
            assert!(alias(
                presses
                    .lookup(&cfg, &chain, key_code("R").unwrap())
                    .unwrap(),
                "F23"
            ));
            hints.clear();
            assert_eq!(
                presses.finish_frame(&cfg, Some(&chain), &hints, &[click], 1500),
                None
            );
            assert!(presses.lookup(&cfg, &chain, click).unwrap().is_empty());
            assert_eq!(
                presses.finish_frame(&cfg, Some(&chain), &hints, &[], 1550),
                None
            );
            assert_eq!(
                presses.press(&cfg, &chain, &hints, click, 2000).as_deref(),
                None
            );
            assert!(alias(presses.lookup(&cfg, &chain, click).unwrap(), "F23"));
        }
    }

    #[test]
    fn held_throw_and_cancel_have_independent_releases() {
        let cfg = stock();
        let chain = cfg.with_layer(cfg.chain("foot", false), "melee");
        let click = key_code("Mouse1").unwrap();
        let cancel = key_code("R").unwrap();
        let hints = configured(&cfg);
        let mut presses = Presses::default();
        hints.observe("INPUTHC_0x0d1cac3e", 1000);
        assert_eq!(
            presses.press(&cfg, &chain, &hints, click, 1010).as_deref(),
            Some("ID_2B1")
        );
        assert!(alias(presses.lookup(&cfg, &chain, cancel).unwrap(), "F23"));

        // The throw becomes a regular hold. Its original prompt has expired.
        hints.observe("INPUTHC_0x83809060", 1372);
        assert_eq!(
            presses.press(&cfg, &chain, &hints, cancel, 1400).as_deref(),
            Some("THROW_CANCEL")
        );
        for action in ["THROW_CANCEL", "RELOAD"] {
            assert!(cfg.keybind.iter().any(|(a, k)| a == action && *k == cancel));
        }
        hints.clear();
        assert_eq!(
            presses.finish_frame(&cfg, Some(&chain), &hints, &[click, cancel], 1410),
            None
        );
        assert!(presses.lookup(&cfg, &chain, click).unwrap().is_empty());
        assert!(presses.lookup(&cfg, &chain, cancel).unwrap().is_empty());
        assert_eq!(
            presses.finish_frame(&cfg, Some(&chain), &hints, &[cancel], 1430),
            None
        );
        assert!(alias(presses.lookup(&cfg, &chain, click).unwrap(), "F23"));
        assert!(presses.lookup(&cfg, &chain, cancel).unwrap().is_empty());
        assert_eq!(
            presses.finish_frame(&cfg, Some(&chain), &hints, &[], 1450),
            None
        );
        assert_eq!(
            presses.press(&cfg, &chain, &hints, cancel, 2050).as_deref(),
            None
        );
        assert!(alias(presses.lookup(&cfg, &chain, cancel).unwrap(), "F23"));
    }

    #[test]
    fn cancel_does_not_require_a_bin_or_melee_layer_and_respects_the_wheel() {
        let cfg = stock();
        let foot = cfg.chain("foot", true);
        let wheel = cfg.with_layer(foot.clone(), "wheel");
        let cancel = key_code("R").unwrap();
        let hints = configured(&cfg);
        let mut presses = Presses::default();
        hints.observe("~INPUT_THROW_CANCEL~", 50);
        assert_eq!(
            presses.press(&cfg, &wheel, &hints, cancel, 53).as_deref(),
            None
        );
        assert_eq!(
            presses.press(&cfg, &foot, &hints, cancel, 75).as_deref(),
            Some("THROW_CANCEL")
        );
        assert!(presses.lookup(&cfg, &foot, cancel).unwrap().is_empty());
        assert_eq!(
            presses.lookup(&cfg, &wheel, cancel),
            cfg.lookup(&wheel, cancel)
        );
        assert_eq!(
            presses.finish_frame(&cfg, Some(&foot), &hints, &[], 85),
            None
        );
        hints.observe("INPUT_RELOAD", 500);
        assert_eq!(
            presses.press(&cfg, &foot, &hints, cancel, 510).as_deref(),
            Some("RELOAD")
        );
        assert_eq!(
            presses.finish_frame(&cfg, Some(&foot), &hints, &[], 550),
            None
        );
        assert_eq!(
            presses.press(&cfg, &foot, &hints, cancel, 730).as_deref(),
            None
        );
        assert!(alias(presses.lookup(&cfg, &foot, cancel).unwrap(), "F23"));
    }

    #[test]
    fn drop_kicks_once_on_short_release_and_never_at_or_after_the_threshold() {
        let cfg = stock();
        let chain = cfg.with_layer(cfg.chain("foot", false), "melee");
        let r = key_code("R").unwrap();
        let kick = key_code("F23");
        for duration in [20, cfg.hold_ms - 1, cfg.hold_ms, cfg.hold_ms + 1, 1500] {
            let hints = configured(&cfg);
            let mut keys = Presses::default();
            hints.observe("~INPUTHC_0xa9f2f468~", 980);
            assert_eq!(
                keys.press(&cfg, &chain, &hints, r, 1000).as_deref(),
                Some("ID_2AB")
            );
            assert!(keys.lookup(&cfg, &chain, r).unwrap().is_empty());
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[r], 1000),
                None
            );
            // Prompt can disappear immediately. Include a release where no
            // frame sampled the held key exactly at the threshold.
            hints.clear();
            let expected = if duration < cfg.hold_ms { kick } else { None };
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[], 1000 + duration),
                expected
            );
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[], 1010 + duration),
                None
            );
            assert!(alias(keys.lookup(&cfg, &chain, r).unwrap(), "F23"));
        }
    }

    #[test]
    fn cancel_beats_drop_before_during_and_on_release() {
        let cfg = stock();
        let chain = cfg.chain("foot", true);
        let r = key_code("R").unwrap();
        for cancel_at in [980, 1000, 1040, 1140] {
            let hints = configured(&cfg);
            let mut keys = Presses::default();
            if cancel_at <= 1000 {
                hints.observe("INPUT_THROW_CANCEL", cancel_at);
            }
            hints.observe("INPUT_ID_2AB", 1000);
            let expected = if cancel_at <= 1000 {
                "THROW_CANCEL"
            } else {
                "ID_2AB"
            };
            assert_eq!(
                keys.press(&cfg, &chain, &hints, r, 1000).as_deref(),
                Some(expected)
            );
            if cancel_at == 1040 {
                hints.observe("INPUTHC_0x83809060", cancel_at);
            }
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[r], 1040),
                None
            );
            hints.clear();
            hints.observe("INPUT_ID_2AB", 1130);
            if cancel_at == 1140 {
                hints.observe("INPUTHC_0x83809060", cancel_at);
            }
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[], 1140),
                None
            );
        }
    }

    #[test]
    fn unrelated_held_mouse_input_does_not_invent_a_cancel_prompt() {
        let cfg = stock();
        let chain = cfg.with_layer(cfg.chain("foot", false), "melee");
        let click = key_code("Mouse1").unwrap();
        let r = key_code("R").unwrap();
        let mut keys = Presses::default();
        let hints = configured(&cfg);
        hints.observe("INPUT_ATTACK", 100);
        assert_eq!(
            keys.press(&cfg, &chain, &hints, click, 110).as_deref(),
            Some("ATTACK")
        );
        assert_eq!(keys.press(&cfg, &chain, &hints, r, 900).as_deref(), None);
        assert!(alias(keys.lookup(&cfg, &chain, r).unwrap(), "F23"));
        hints.observe("INPUT_ID_2AB", 1000);
        assert_eq!(
            keys.press(&cfg, &chain, &hints, r, 1010).as_deref(),
            Some("ID_2AB")
        );
        assert_eq!(
            keys.finish_frame(&cfg, Some(&chain), &hints, &[click], 1100),
            key_code("F23")
        );
    }

    #[test]
    fn losing_focus_changing_layers_or_reloading_disarms_a_pending_tap() {
        let cfg = stock();
        let chain = cfg.chain("foot", false);
        let wheel = cfg.with_layer(chain.clone(), "wheel");
        let r = key_code("R").unwrap();
        for mode in 0..3 {
            let mut keys = Presses::default();
            let hints = configured(&cfg);
            hints.observe("INPUT_ID_2AB", 100);
            assert_eq!(
                keys.press(&cfg, &chain, &hints, r, 105).as_deref(),
                Some("ID_2AB")
            );
            if mode == 2 {
                keys.reload(&cfg);
            }
            let context = match mode {
                0 => None,
                1 => Some(wheel.as_slice()),
                _ => Some(chain.as_slice()),
            };
            assert_eq!(keys.finish_frame(&cfg, context, &hints, &[r], 120), None);
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[], 170),
                None
            );
        }
    }

    #[test]
    fn drop_follows_the_configured_key_alias_and_hold_time() {
        let (cfg, notes) = Config::parse("[options]\nhold_ms = 80\n[native]\nF18 = MELEE_ATTACK\nZ = ID_2AB THROW_CANCEL\nR = RELOAD\n[foot]\nZ = key:F18 key:K\nR = key:F18\n");
        assert!(notes.is_empty(), "{notes:?}");
        let chain = cfg.chain("foot", false);
        let drop = key_code("Z").unwrap();
        let r = key_code("R").unwrap();
        for duration in [50, 80] {
            let hints = configured(&cfg);
            let mut keys = Presses::default();
            hints.observe("INPUT_ID_2AB", 100);
            assert_eq!(keys.press(&cfg, &chain, &hints, r, 105).as_deref(), None);
            assert_eq!(
                keys.press(&cfg, &chain, &hints, drop, 110).as_deref(),
                Some("ID_2AB")
            );
            let kept = keys.lookup(&cfg, &chain, drop).unwrap();
            assert_eq!(kept.len(), 1);
            assert!(alias(kept, "K"));
            let expected = if duration < 80 { key_code("F18") } else { None };
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[], 110 + duration),
                expected
            );
        }
    }

    #[test]
    fn remapped_cancel_filters_only_the_extra_melee_target_through_reload() {
        let (cfg, notes) = Config::parse("[native]\nF18 = MELEE_ATTACK\nZ = THROW_CANCEL\nR = RELOAD\n[foot]\nZ = key:F18 key:K\nR = key:F18\n");
        assert!(notes.is_empty(), "{notes:?}");
        let chain = cfg.chain("foot", false);
        let cancel = key_code("Z").unwrap();
        let reload = key_code("R").unwrap();
        let hints = configured(&cfg);
        let mut presses = Presses::default();
        hints.observe("INPUTHC_0x83809060|0", 400);
        assert_eq!(
            presses.press(&cfg, &chain, &hints, reload, 410).as_deref(),
            None
        );
        assert_eq!(
            presses.press(&cfg, &chain, &hints, cancel, 410).as_deref(),
            Some("THROW_CANCEL")
        );
        assert!(alias(presses.lookup(&cfg, &chain, reload).unwrap(), "F18"));
        let kept = presses.lookup(&cfg, &chain, cancel).unwrap();
        assert_eq!(kept.len(), 1);
        assert!(alias(kept, "K"));
        let (next, notes) = Config::parse("[native]\nF18 = MELEE_ATTACK\nZ = THROW_CANCEL\nR = RELOAD\n[foot]\nZ = key:F18 key:J\nR = key:F18\n");
        assert!(notes.is_empty(), "{notes:?}");
        presses.reload(&next);
        let kept = presses
            .lookup(&next, &next.chain("foot", false), cancel)
            .unwrap();
        assert_eq!(kept.len(), 1);
        assert!(alias(kept, "J"));
    }

    #[test]
    fn ordinary_melee_and_unrelated_prompts_stay_live() {
        let cfg = stock();
        let click = key_code("Mouse1").unwrap();
        let chain = cfg.with_layer(cfg.chain("foot", false), "melee");
        let hints = configured(&cfg);
        let mut presses = Presses::default();
        for token in [
            "",
            "INPUT_THROW_CANCEL",
            "INPUT_MELEE_ATTACK",
            "INPUTHC_0xc70bfbb8",
            "INPUT_CONTEXT_LT",
            "INPUT_DRAW_WEAPON",
            "INPUT_VEH_ATTACK",
            "INPUT_ATTACK_OTHER",
        ] {
            hints.observe(token, 42);
            assert_eq!(
                presses.press(&cfg, &chain, &hints, click, 43).as_deref(),
                None
            );
            assert!(alias(presses.lookup(&cfg, &chain, click).unwrap(), "F23"));
        }
        hints.observe("INPUT_CONTEXT_RT", 50);
        assert_eq!(
            presses
                .press(&cfg, &chain, &hints, click, 50 + FRESH_MS + 1)
                .as_deref(),
            None
        );
        hints.observe("INPUTHC_0x07B8BEAF", 8100);
        assert_eq!(
            presses.press(&cfg, &chain, &hints, click, 8120).as_deref(),
            Some("CONTEXT_RT")
        );
        assert!(alias(
            presses
                .lookup(&cfg, &cfg.chain("menu", false), click)
                .unwrap(),
            "Space"
        ));
        assert!(presses
            .lookup(&cfg, &cfg.chain("foot", false), click)
            .is_none());
    }

    #[test]
    fn custom_keys_and_other_targets_and_layers_are_preserved() {
        let (cfg, notes) = Config::parse("[native]\nF18 = MELEE_ATTACK\nMouse4 = CONTEXT_RT\nMouse1 = ATTACK\n[foot]\nK = key:F18\n[melee : -]\nMouse4 = key:F18 key:K\nMouse1 = key:F18\n[other : -]\nMouse4 = key:F18\n");
        assert!(notes.is_empty(), "{notes:?}");
        let side = key_code("Mouse4").unwrap();
        let chain = cfg.with_layer(cfg.chain("foot", true), "melee");
        let hints = configured(&cfg);
        let mut presses = Presses::default();
        hints.observe("~INPUT_CONTEXT_LT,INPUT_CONTEXT_RT~", 200);
        assert_eq!(
            presses
                .press(&cfg, &chain, &hints, key_code("Mouse1").unwrap(), 220)
                .as_deref(),
            None
        );
        assert_eq!(
            presses.press(&cfg, &chain, &hints, side, 220).as_deref(),
            Some("CONTEXT_RT")
        );
        let kept = presses.lookup(&cfg, &chain, side).unwrap();
        assert_eq!(kept.len(), 1);
        assert!(alias(kept, "K"));
        let higher = cfg.with_layer(chain, "other");
        assert!(alias(presses.lookup(&cfg, &higher, side).unwrap(), "F18"));
    }

    #[test]
    fn tap_prompts_on_the_same_key_block_only_the_melee_alias() {
        let cfg = stock();
        let hints = configured(&cfg);
        let chain = cfg.chain("foot", false);
        let r = key_code("R").unwrap();
        let mut keys = Presses::default();
        for (token, label) in [
            ("INPUTHC_0x83809060", "THROW_CANCEL"),
            ("INPUTHC_0x28ca46bf", "ID_2B7"),
            ("INPUTHC_0xe3bf959b", "CONTEXT_X"),
            ("INPUTHC_0xe30cd707", "RELOAD"),
            ("~INPUT_ID_2A7~", "ID_2A7"),
        ] {
            hints.clear();
            assert!(hints.watches(token), "{token}");
            hints.observe(token, 1000);
            assert_eq!(
                keys.press(&cfg, &chain, &hints, r, 1005).as_deref(),
                Some(label)
            );
            assert!(!keys.awaiting_release());
            assert!(keys.lookup(&cfg, &chain, r).unwrap().is_empty());
            hints.clear();
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[], 1050),
                None
            );
            assert!(alias(keys.lookup(&cfg, &chain, r).unwrap(), "F23"));
        }
    }

    #[test]
    fn ring_on_a_remapped_native_prompt_allows_only_a_short_release() {
        let (cfg, notes) = Config::parse("[options]\nhold_ms = 80\n[native]\nF18 = MELEE_ATTACK\nZ = CONTEXT_X THROW_CANCEL\n[foot]\nZ = key:F18 key:K\n");
        assert!(notes.is_empty(), "{notes:?}");
        let hints = configured(&cfg);
        let chain = cfg.chain("foot", false);
        let z = key_code("Z").unwrap();
        for (duration, tap_prompt, expected) in [
            (50, false, key_code("F18")),
            (80, false, None),
            (400, false, None),
            (50, true, None),
        ] {
            hints.clear();
            let mut keys = Presses::default();
            hints.observe_icons("INPUT_CONTEXT_X", 10, true);
            for t in (50..1000).step_by(50) {
                hints.observe("INPUT_CONTEXT_X", t);
            }
            assert_eq!(
                keys.press(&cfg, &chain, &hints, z, 1000).as_deref(),
                Some("CONTEXT_X")
            );
            assert!(keys.awaiting_release());
            assert!(alias(keys.lookup(&cfg, &chain, z).unwrap(), "K"));
            if tap_prompt {
                hints.observe("INPUT_THROW_CANCEL", 1010);
            }
            assert_eq!(
                keys.finish_frame(&cfg, Some(&chain), &hints, &[], 1000 + duration),
                expected
            );
        }
    }
}


/// RC4 research fallback. Recent reads are weak evidence, so require both
/// independent native controls, the caller's neutral activity gate, and no
/// simultaneous melee evidence. This is not a television identifier.
pub(crate) fn rc4_activity_reads(eligible: bool, rt: bool, dance: bool,
    melee_hold: bool, melee_light: bool) -> bool {
    eligible && rt && dance && !melee_hold && !melee_light
}

#[cfg(test)]
#[test]
fn rc4_activity_read_pair_never_wins_in_melee_or_ineligible_context() {
    assert!(rc4_activity_reads(true, true, true, false, false));
    for (eligible, rt, dance, hold, light) in [
        (false, true, true, false, false),
        (true, false, true, false, false),
        (true, true, false, false, false),
        (true, true, true, true, false),
        (true, true, true, false, true),
    ] {
        assert!(!rc4_activity_reads(eligible, rt, dance, hold, light));
    }
}
