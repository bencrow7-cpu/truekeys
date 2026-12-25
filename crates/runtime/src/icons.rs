//! Which keycap each Xbox button icon becomes, per player state.
//!
//! The game draws a prompt's buttons as `platform_xbsx.input_icons.Main_Button_<N>` from
//! input_icons.gfx (N: see [`BUTTONS`], found by rendering the game's library). Our library
//! (tools/make_icon_library.py) adds keycap N = 1000 + i for keycap i of glyphs.bin. For each
//! button and state this picks the key the player presses for it, the way truekeys.ini binds
//! keys: a key pressing that pad input (`pad:A`), else the key bound to what the button mostly does
//! in that state ([`primary`]). Pure; tested on the host.

use alloc::vec::Vec;

use crate::config::{Config, Pad, What};

pub const KEYCAP_BASE: u32 = 1000;

/// The library's pictures for a controller in use (tools/build_icon_library.py), besides the
/// game's own numbers: the stick icons as a controller has them (the game's numbers hold keyboard
/// & mouse pictures), and every pad and stick icon as a PlayStation controller has it.
pub const PAD_STICK_BASE: u32 = 3000;
pub const PLAYSTATION_BASE: u32 = 4000;
const PAD_ICONS: [u32; 20] = [4, 5, 6, 7, 8, 9, 10, 11, 16, 25, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39];
const STICK_ICONS: [u32; 18] = [12, 13, 14, 15, 17, 18, 19, 20, 58, 21, 22, 23, 24, 26, 27, 28, 29, 59];

/// The library's left-stick pictures with Z Q S D on them (tools/build_icon_library.py ZQSD_BASE):
/// the game's numbers hold W A S D ones.
pub const ZQSD_BASE: u32 = 5000;
/// The left-stick icons with walk keys on them: one way (up, down, left, right), then several.
const WALK_STICKS: [u32; 9] = [12, 13, 14, 15, 17, 18, 19, 20, 58];
/// The walk keys (up, down, left, right) the library has stick pictures for: the game's numbers
/// show W A S D, ZQSD_BASE + the number Z Q S D (AZERTY: keys follow the label).
const WASD: [Option<u16>; 4] = [Some(0x57), Some(0x53), Some(0x41), Some(0x44)];
const ZQSD: [Option<u16>; 4] = [Some(0x5A), Some(0x53), Some(0x51), Some(0x44)];

/// The picture for a left-stick icon while the keyboard is in use, from the player's walk keys
/// (`Config::walk_keys`): W A S D keep the game's number, Z Q S D get the library's Z Q S D
/// pictures (when it has them). Any other walk keys: a one-way icon gets that key's keycap; the
/// icons for several ways keep W A S D (no picture for those keys).
pub fn walk_stick_icon(icon: u32, walk: [Option<u16>; 4], keycaps: &[u16], zqsd_pictures: bool) -> u32 {
    let Some(at) = WALK_STICKS.iter().position(|&n| n == icon) else { return icon };
    if walk == WASD {
        icon
    } else if walk == ZQSD && zqsd_pictures {
        ZQSD_BASE + icon
    } else if at < 4 {
        walk[at].and_then(|key| keycaps.iter().position(|&c| c == key)).map_or(icon, |i| KEYCAP_BASE + i as u32)
    } else {
        icon
    }
}

/// The left-stick icons [`walk_stick_icon`] can change.
pub fn walk_sticks() -> [u32; 9] {
    WALK_STICKS
}

/// The picture a game icon number gets while a controller is in use.
pub fn pad_icon(icon: u32, playstation: bool) -> u32 {
    let stick = STICK_ICONS.contains(&icon);
    if playstation && (stick || PAD_ICONS.contains(&icon)) {
        PLAYSTATION_BASE + icon
    } else if stick {
        PAD_STICK_BASE + icon
    } else {
        icon
    }
}

/// (icon number, pad input, name).
pub const BUTTONS: &[(u32, Pad, &str)] = &[
    (30, Pad::Button(0x6), "A"),
    (31, Pad::Button(0x5), "B"),
    (32, Pad::Button(0x7), "X"),
    (33, Pad::Button(0x4), "Y"),
    (34, Pad::Button(0x2), "LB"),
    (36, Pad::Button(0x3), "RB"),
    (35, Pad::LeftTrigger, "LT"),
    (37, Pad::RightTrigger, "RT"),
    (38, Pad::Button(0xB), "MENU"),
    (39, Pad::Button(0x8), "VIEW"),
    (16, Pad::Button(0x9), "LS"),
    (25, Pad::Button(0xA), "RS"),
    (4, Pad::Button(0xC), "UP"),
    (5, Pad::Button(0xE), "DOWN"),
    (6, Pad::Button(0xF), "LEFT"),
    (7, Pad::Button(0xD), "RIGHT"),
    (12, Pad::LeftStick(0.0, -1.0), "LS_UP"),
    (13, Pad::LeftStick(0.0, 1.0), "LS_DOWN"),
    (14, Pad::LeftStick(-1.0, 0.0), "LS_LEFT"),
    (15, Pad::LeftStick(1.0, 0.0), "LS_RIGHT"),
];

/// What a button mostly does in `state` (the actions to look for, in order).
pub fn primary(state: &str, button: &str) -> &'static [&'static str] {
    let family = match state {
        "foot" | "menu" | "heli" | "plane" | "bicycle" => state,
        _ => "vehicle",
    };
    match (family, button) {
        ("foot", "A") => &["JUMP"],
        ("foot", "B") => &["DUCK", "CONTEXT_B"],
        ("foot", "X") => &["RELOAD", "MELEE_ATTACK"],
        ("foot", "Y") => &["ENTER", "CONTEXT_Y"],
        ("foot", "LB") => &["OPEN_WHEEL_MENU"],
        ("foot", "RB") => &["COVER"],
        ("foot", "LT") => &["AIM"],
        ("foot", "RT") => &["ATTACK"],
        ("foot", "LS") => &["SPRINT"],
        ("foot", "RS") => &["LOOK_BEHIND"],
        ("foot", "DOWN") => &["SELECT_RADAR_MODE"],
        ("foot", "LS_UP") => &["MOVE_UP_ONLY"],
        ("foot", "LS_DOWN") => &["MOVE_DOWN_ONLY"],
        ("foot", "LS_LEFT") => &["MOVE_LEFT_ONLY"],
        ("foot", "LS_RIGHT") => &["MOVE_RIGHT_ONLY"],
        ("menu", "A") => &["FRONTEND_ACCEPT"],
        ("menu", "B") => &["FRONTEND_CANCEL"],
        ("menu", "X") => &["FRONTEND_X"],
        ("menu", "Y") => &["FRONTEND_Y"],
        ("menu", "LB") => &["FRONTEND_LB"],
        ("menu", "RB") => &["FRONTEND_RB"],
        ("menu", "LT") => &["FRONTEND_LT"],
        ("menu", "RT") => &["FRONTEND_RT"],
        ("menu", "LS") => &["FRONTEND_LS"],
        ("menu", "RS") => &["FRONTEND_RS"],
        ("menu", "LS_UP") => &["FRONTEND_NAV_UP"],
        ("menu", "LS_DOWN") => &["FRONTEND_NAV_DOWN"],
        ("menu", "LS_LEFT") => &["FRONTEND_NAV_LEFT"],
        ("menu", "LS_RIGHT") => &["FRONTEND_NAV_RIGHT"],
        ("vehicle", "A") => &["VEH_HANDBRAKE"],
        ("vehicle", "B") => &["VEH_DUCK", "VEH_CAR_BOOST"],
        ("vehicle", "X") => &["VEHICLE_MELEE"],
        ("vehicle", "Y") => &["VEH_EXIT"],
        ("vehicle", "RB") => &["VEH_ATTACK", "VEH_CAR_ATTACK"],
        ("vehicle", "LT") => &["VEH_BRAKE", "VEH_CAR_BRAKE"],
        ("vehicle", "RT") => &["VEH_ACCELERATE", "VEH_CAR_ACCELERATE"],
        ("vehicle", "LS") => &["VEH_HORN"],
        ("vehicle", "RS") => &["LOOK_BEHIND"],
        ("vehicle", "LS_UP") => &["VEH_MOVE_UP_ONLY"],
        ("vehicle", "LS_DOWN") => &["VEH_MOVE_DOWN_ONLY"],
        ("vehicle", "LS_LEFT") => &["VEH_MOVE_LEFT_ONLY", "VEH_CAR_TURN_LEFT_ONLY"],
        ("vehicle", "LS_RIGHT") => &["VEH_MOVE_RIGHT_ONLY", "VEH_CAR_TURN_RIGHT_ONLY"],
        ("bicycle", "A") => &["VEH_PUSHBIKE_SPRINT"],
        ("bicycle", "B") => &["VEH_PUSHBIKE_JUMP"],
        ("bicycle", "Y") => &["VEH_EXIT"],
        ("bicycle", "LT") => &["VEH_PUSHBIKE_FRONT_BRAKE", "VEH_PUSHBIKE_REAR_BRAKE"],
        ("bicycle", "RT") => &["VEH_PUSHBIKE_PEDAL"],
        ("bicycle", "LS") => &["VEH_PUSHBIKE_BELL"],
        ("bicycle", "RS") => &["LOOK_BEHIND"],
        ("heli", "X") => &["VEH_FLY_YAW_LEFT"],
        ("heli", "B") => &["VEH_FLY_YAW_RIGHT"],
        ("heli", "Y") => &["VEH_EXIT"],
        ("heli", "LT") => &["VEH_FLY_THROTTLE_DOWN"],
        ("heli", "RT") => &["VEH_FLY_THROTTLE_UP"],
        ("heli", "RB") => &["VEH_FLY_ATTACK"],
        ("plane", "X") => &["VEH_PLANE_YAW_LEFT", "VEH_FLY_YAW_LEFT"],
        ("plane", "B") => &["VEH_PLANE_YAW_RIGHT", "VEH_FLY_YAW_RIGHT"],
        ("plane", "Y") => &["VEH_EXIT"],
        ("plane", "LT") => &["VEH_PLANE_THROTTLE_DOWN", "VEH_FLY_THROTTLE_DOWN"],
        ("plane", "RT") => &["VEH_PLANE_THROTTLE_UP", "VEH_FLY_THROTTLE_UP"],
        ("plane", "RB") => &["VEH_PLANE_ATTACK", "VEH_FLY_ATTACK"],
        (_, "UP") => &["FRONTEND_UP"],
        (_, "DOWN") => &["FRONTEND_DOWN"],
        (_, "LEFT") => &["FRONTEND_LEFT"],
        (_, "RIGHT") => &["FRONTEND_RIGHT"],
        (_, "MENU") => &["FRONTEND_PAUSE"],
        (_, "VIEW") => &["MAP"],
        _ => &[],
    }
}

/// Keys that are poor stand-ins for a button.
fn avoid(code: u16) -> bool {
    matches!(code, 0x04 | crate::config::WHEEL_UP | crate::config::WHEEL_DOWN)
}

/// The deciding binding of every key in `chain`, in file order (first section that names a key).
fn deciding(cfg: &Config, chain: &[usize]) -> Vec<(u16, usize, usize)> {
    let mut out: Vec<(u16, usize, usize)> = Vec::new(); // (key, section, bind index)
    for &si in chain {
        for (bi, (code, _)) in cfg.sections[si].binds.iter().enumerate() {
            if !out.iter().any(|(c, _, _)| c == code) {
                out.push((*code, si, bi));
            }
        }
    }
    out
}

/// The key that stands for `pad` (whose name is `name`) in `state`, if any.
pub fn key_for(cfg: &Config, state: &str, pad: Pad, name: &str) -> Option<u16> {
    let chain = cfg.chain(state, false);
    let keys = deciding(cfg, &chain);
    let pick = |hit: &dyn Fn(&What) -> bool| -> Option<u16> {
        let mut best: Option<(bool, usize, usize, u16)> = None;
        for (order, &(code, si, bi)) in keys.iter().enumerate() {
            let targets = &cfg.sections[si].binds[bi].1;
            if targets.iter().any(|t| hit(&t.what)) {
                let cand = (avoid(code), targets.len(), order, code);
                if best.is_none_or(|b| (cand.0, cand.1, cand.2) < (b.0, b.1, b.2)) {
                    best = Some(cand);
                }
            }
        }
        best.map(|b| b.3)
    };
    if let Some(k) = pick(&|w| matches!(w, What::Pad(p) if *p == pad)) {
        return Some(k);
    }
    primary(state, name).iter().find_map(|action| key_for_action(cfg, state, action))
}

/// F13-F24 are reserved go-betweens. F1-F12 are also aliases when a different configured
/// physical key sends them: e.g. [native] F5 = VEH_HEADLIGHT_NEXT, [vehicle] Y = key:F5.
/// Do not show those aliases as physical F-keys, but keep a genuinely direct F-key binding.
fn function_alias(cfg: &Config, code: u16) -> bool {
    (cfg.has_section("r27_drop") && cfg.keybind.iter().any(|(a,k)| a == "DROP_WEAPON" && *k == code))
        || cfg.isolated_throw_cancel().is_some_and(|(_, alias)| alias == code)
        || (cfg.has_section("unarmed_native_defense") && cfg.keybind.iter().any(|(a, k)| a == "MELEE_STRAFE" && *k == code))
        || (cfg.has_section("grapple_timing") && cfg.keybind.iter().any(|(a, k)| a == "MELEE_GRAPPLE_ATTACK" && *k == code))
        || (0x7C..=0x87).contains(&code)
        || ((0x70..=0x7B).contains(&code) && cfg.sections.iter().any(|s| {
            s.binds.iter().any(|(physical, targets)| *physical != code
                && targets.iter().any(|t| matches!(&t.what, What::Key(k) if *k == code)))
        }))
}

/// The key the player presses for `action` (no `INPUT_`) in `state`: a key a section binds to it
/// (the state's own sections, then its aim and wheel layers), else the action's [native] key, or
/// the key that presses that one when it is a function-key alias. None for an axis (a key pushes it the
/// other way too): those keep the stick picture.
pub fn key_for_action(cfg: &Config, state: &str, action: &str) -> Option<u16> {
    if action == "DROP_WEAPON" && state == "foot" && cfg.has_section("r27_drop") {
        let layer = cfg.with_layer(Vec::new(), "r27_drop");
        if let Some(alias) = cfg.keybind.iter().find(|(a, _)| a == "DROP_WEAPON").map(|(_, c)| *c) {
            if let Some(section) = layer.first().and_then(|i| cfg.sections.get(*i)) {
                if let Some((key, _)) = section.binds.iter().find(|(_, targets)| targets.iter().any(|t| matches!(t.what, What::Key(c) if c == alias))) {
                    return Some(*key);
                }
            }
        }
    }
    if action == "THROW_CANCEL" && state == "foot" {
        if let Some((key, _)) = cfg.isolated_throw_cancel() { return Some(key); }
    }
    let plain = cfg.chain(state, false);
    let hit = |keys: &[(u16, usize, usize)], want: &dyn Fn(&What) -> bool| -> Option<u16> {
        let mut best: Option<(bool, usize, usize, u16)> = None;
        for (order, &(code, si, bi)) in keys.iter().enumerate() {
            let targets = &cfg.sections[si].binds[bi].1;
            if targets.iter().any(|t| want(&t.what)) {
                let cand = (avoid(code), targets.len(), order, code);
                if best.is_none_or(|b| (cand.0, cand.1, cand.2) < (b.0, b.1, b.2)) {
                    best = Some(cand);
                }
            }
        }
        best.map(|b| b.3)
    };
    let chains = [plain.clone(), cfg.chain(state, true), cfg.with_wheel(plain)].map(|chain| deciding(cfg, &chain));
    for keys in &chains {
        if hit(keys, &|w| matches!(w, What::Action(n, _, v) if n == action && *v < 0.0)).is_some() {
            return None;
        }
        if let Some(k) = hit(keys, &|w| matches!(w, What::Action(n, _, v) if n == action && *v > 0.0)) {
            return Some(k);
        }
    }
    let native = cfg.keybind.iter().find(|(n, _)| n == action).map(|&(_, k)| k)?;
    // The observation sequence keeps the passenger state. Mirror the
    // conditional wheel route for its zoom prompts, without relabelling
    // regular passenger controls or the player's custom wheel bindings.
    if state == "passenger" && action.starts_with("SNIPER_ZOOM_") {
        if let Some([up, down]) = cfg.binocular_keys(&cfg.chain(state, false)) {
            if native == up {
                return Some(crate::config::WHEEL_UP);
            }
            if native == down {
                return Some(crate::config::WHEEL_DOWN);
            }
        }
    }
    if !function_alias(cfg, native) {
        return Some(native);
    }
    chains.iter().find_map(|keys| hit(keys, &|w| matches!(w, What::Key(k) if *k == native)))
}

/// The two keys that move a signed axis in the active state, in negative/positive order.
pub fn axis_keys(cfg: &Config, state: &str, action: &str) -> Option<[u16; 2]> {
    let keys = deciding(cfg, &cfg.chain(state, false));
    let find = |direction| {
        keys.iter().find_map(|&(code, si, bi)| {
            cfg.sections[si].binds[bi].1.iter().any(|target| {
                matches!(&target.what, What::Action(name, _, value)
                    if name == action && *value * direction > 0.0)
            }).then_some(code)
        })
    };
    let (left, right) = (find(-1.0)?, find(1.0)?);
    (left != right).then_some([left, right])
}

/// Axes whose prompt names both keys (the stash's left / right, the claw vehicle's "MOVE ARM"
/// up / down: VEH_ARTICULATED_ARM_MOVE_UD, once ID_132), rather than keeping the stick picture.
pub fn is_paired_axis(action: &str) -> bool {
    matches!(action, "GAME_MENU_LEFT_AXIS_X" | "VEH_ARTICULATED_ARM_MOVE_UD")
}

/// The shop's previous / next tab keys: [menu]'s previous-tab key (Q) and the [native] key of
/// GAME_MENU_TAB_RIGHT (E).
pub fn shop_tab_keys(cfg: &Config) -> [u16; 2] {
    let next = cfg.keybind.iter().find(|(action, _)| action == "GAME_MENU_TAB_RIGHT").map_or(0x45, |&(_, key)| key);
    [cfg.shop_prev_tab_key(), next]
}

/// The shop's own action labels follow the native keys routed by the controls.
pub fn shop_hint_key(action: &str, tabs: bool, tab_keys: [u16; 2]) -> Option<u16> {
    match action {
        "FRONTEND_LB" | "GAME_MENU_TAB_LEFT" | "GAME_MENU_TAB_LEFT_ALT" if tabs => Some(tab_keys[0]),
        "FRONTEND_RB" | "GAME_MENU_TAB_RIGHT" | "GAME_MENU_TAB_RIGHT_ALT" if tabs => Some(tab_keys[1]),
        _ => None,
    }
}

/// The key a `layer:` section that is on binds to `action` (the first of `layers` that does).
pub fn layer_key_for_action(cfg: &Config, layers: &[&str], action: &str) -> Option<u16> {
    if layers.contains(&"r49_armed_shove") && matches!(action, "SHOVE" | "CONTEXT_X") {
        // Follow the configured native melee alias rather than hard-code V.
        if let Some((_, alias)) = cfg.keybind.iter().find(|(a, _)| a == "MELEE_ATTACK") {
            return cfg.sections.iter().find(|s| s.name == "r49_armed_shove")
                .and_then(|s| s.binds.iter().find(|(_, ts)| ts.iter().any(|t|
                    matches!(t.what, What::Key(k) if k == *alias))))
                .map(|(key, _)| *key);
        }
    }
    if cfg.has_section("combat_intent") && layers.contains(&"context_attack")
        && matches!(action, "ATTACK" | "SHOVE" | "CONTEXT_X" | "MELEE_ATTACK") {
        if let Some((_, alias)) = cfg.keybind.iter().find(|(a, _)| a == "MELEE_ATTACK") {
            if let Some((key, _)) = cfg.sections.iter().find(|s| s.name == "context_attack")
                .and_then(|s| s.binds.iter().find(|(_, ts)| ts.iter().any(|t|
                    matches!(t.what, What::Key(k) if k == *alias)))) {
                return Some(*key);
            }
        }
    }
    if (layers.contains(&"unarmed_timing") || layers.contains(&"unarmed_adaptive")) && action == "MELEE_ATTACK_HEAVY" {
        let name = if layers.contains(&"unarmed_adaptive") { "unarmed_adaptive" } else { "unarmed_timing" };
        if let Some(section) = cfg.sections.iter().find(|s| s.name == name) {
            if let Some((key, _)) = section.binds.iter().flat_map(|(key, ts)|
                ts.iter().filter(|t| t.tap).map(move |t| (*key, t.window.1))).max_by_key(|(_, ms)| *ms) {
                return Some(key);
            }
        }
    }
    // R20 has a single physical native grapple attack key for both tap and hold.
    // Resolve it before inherited timed melee can incorrectly advertise N.
    if layers.contains(&"grapple_native") && action.starts_with("MELEE_GRAPPLE_ATTACK") {
        if let Some((_, alias)) = cfg.keybind.iter().find(|(a, _)| a == "MELEE_GRAPPLE_ATTACK") {
            return cfg.sections.iter().find(|s| s.name == "grapple_native")
                .and_then(|s| s.binds.iter().find(|(_, ts)| ts.iter()
                    .any(|t| matches!(t.what, What::Key(k) if k == *alias))))
                .map(|(key, _)| *key);
        }
    }
    if cfg.has_section("grapple_timing") && layers.contains(&"grapple_timing")
        && action == "MELEE_GRAPPLE_ATTACK_HEAVY" {
        if let Some(section) = cfg.sections.iter().find(|s| s.name == "grapple_timing") {
            if let Some((key, _)) = section.binds.iter().find(|(_, ts)| ts.iter().any(|t| t.tap && t.window.1 >= 450)) {
                return Some(*key);
            }
        }
    }
    if cfg.has_section("melee_timing") {
        // R12 uses the same native X action for the two attack durations; show N
        // for explicitly heavy labels, and the V alias for the native throw/context action.
        if layers.contains(&"melee_timing") && matches!(action, "MELEE_ATTACK_HEAVY" | "MELEE_GRAPPLE_ATTACK_HEAVY") {
            if let Some(section) = cfg.sections.iter().find(|s| s.name == "melee_timing") {
                if let Some((key, _)) = section.binds.iter().find(|(_, ts)| ts.iter().any(|t| t.tap && t.window.1 >= 900)) {
                    return Some(*key);
                }
            }
        }
        if matches!(action, "ATTACK" | "CONTEXT_RT") {
            if let Some((_, alias)) = cfg.keybind.iter().find(|(a, _)| a == "ATTACK") {
                for n in ["context_attack", "carried_throw", "carried_aim", "throw_target"] {
                    if layers.contains(&n) {
                        if let Some(key) = cfg.sections.iter().find(|s| s.name == n)
                            .and_then(|s| s.binds.iter().find(|(_, ts)| ts.iter().any(|t| matches!(t.what, What::Key(k) if k == *alias))))
                            .map(|(k, _)| *k) { return Some(key); }
                    }
                }
            }
        }
    }
    let native_alias = cfg.keybind.iter().find(|(n, _)| n == action)
        .map(|&(_, k)| k).filter(|&k| function_alias(cfg, k));
    layers.iter().find_map(|name| {
        let i = cfg.sections.iter().position(|s| s.name == *name)?;
        cfg.sections[i]
            .binds
            .iter()
            .find(|(_, ts)| ts.iter().any(|t|
                matches!(&t.what, What::Action(n, _, v) if n == action && *v > 0.0)
                    || matches!(&t.what, What::Key(k) if Some(*k) == native_alias)))
            .map(|&(c, _)| c)
    })
}

/// For an action in a layer that a held key of a layer that is on opens (`[radio] Mouse2 =
/// layer:radio_tabs`, then `[radio_tabs] WheelDown = ...`): (the held key, the key in that layer).
pub fn nested_layer_key_for_action(cfg: &Config, layers: &[&str], action: &str) -> Option<(u16, u16)> {
    layers.iter().find_map(|name| {
        let i = cfg.sections.iter().position(|s| s.name == *name)?;
        cfg.sections[i].binds.iter().find_map(|(held, ts)| {
            ts.iter().find_map(|t| match &t.what {
                What::Layer(inner) if !t.toggle => layer_key_for_action(cfg, &[inner.as_str()], action).map(|k| (*held, k)),
                _ => None,
            })
        })
    })
}

/// The key that, held in `state`, opens a layer where the wheel steps the throttle level
/// (`W = ... layer:throttle`, `[throttle] WheelUp = level:+0.05`): its prompts show "key + wheel".
pub fn wheel_level_key(cfg: &Config, state: &str) -> Option<u16> {
    let chain = cfg.chain(state, false);
    let keys = deciding(cfg, &chain);
    keys.iter().find_map(|&(code, si, bi)| {
        cfg.sections[si].binds[bi].1.iter().find_map(|t| match &t.what {
            What::Layer(name) if !t.toggle => {
                let layer = cfg.sections.iter().find(|s| &s.name == name)?;
                layer
                    .binds
                    .iter()
                    .any(|(k, ts)| (*k == crate::config::WHEEL_UP || *k == crate::config::WHEEL_DOWN) && ts.iter().any(|t| matches!(t.what, What::Level(_))))
                    .then_some(code)
            }
            _ => None,
        })
    })
}

/// The key for `action` in the first state that has one (vehicles first, then on foot, then the
/// rest): for a prompt whose action the current state doesn't bind.
pub fn key_for_action_anywhere(cfg: &Config, action: &str) -> Option<u16> {
    ["car", "vehicle", "motorbike", "boat", "heli", "plane", "bicycle", "foot", "passenger", "menu"]
        .iter()
        .find_map(|state| key_for_action(cfg, state, action))
}

/// Some contextual prompts use the button builder instead of an action token.
pub fn context_button_key(cfg: &Config, state: &str, door: bool, icon: u32) -> Option<u16> {
    if cfg.has_section("grapple_timing") && state == "foot" && door && matches!(icon, 32 | 37) {
        return layer_key_for_action(cfg, &["context_attack"], "SHOVE");
    }
    None
}

/// (Xbox icon number, keycap icon number) for every button with a key in `state`.
/// `keycaps` lists the key code of keycap i (glyphs.bin order).
pub fn icon_map(cfg: &Config, state: &str, keycaps: &[u16]) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for &(n, pad, name) in BUTTONS {
        if let Some(k) = key_for(cfg, state, pad, name) {
            if let Some(i) = keycaps.iter().position(|&c| c == k) {
                out.push((n, KEYCAP_BASE + i as u32));
            }
        }
    }
    out
}

/// One of the two script triggers (the safe drill's gauges, meter.rs).
pub fn is_script_trigger(action: &str) -> bool {
    matches!(action, "SCRIPT_LT" | "SCRIPT_RT")
}

/// The action whose key a pool prompt shows instead of `action`'s. The cue is pulled back with a
/// button (MINIGAME_POOL_SET_POWER) or, on a pad, the left stick down too: MINIGAME_POOL_SHOOT_UD
/// (once ID_300) in the ring,
/// MOVE_DOWN_ONLY in the help line. No key sends that one, so both show the button's key.
pub fn pool_pull_action(action: &str, near_table: bool) -> Option<&'static str> {
    (action == "MINIGAME_POOL_SHOOT_UD" || (near_table && action == "MOVE_DOWN_ONLY")).then_some("MINIGAME_POOL_SET_POWER")
}

/// The two axes of the pool table's "adjust cue" (the mouse: pool.rs in the controls). Placing the
/// ball is the same two, but its prompt asks for INPUTGROUP_MOVE.
pub fn is_pool_cue_axis(action: &str) -> bool {
    matches!(action, "MINIGAME_POOL_REPOSITION_CUE_BALL_UD" | "MINIGAME_POOL_REPOSITION_CUE_BALL_LR")
}

/// The fishing reel prompt names one or both of its right-stick axes.
pub fn fishing_reel_hint(token: &str) -> bool {
    let is_axis = |name: &str| {
        let name = name.trim().trim_matches('~');
        name.eq_ignore_ascii_case("INPUTHC_0x4fd4e558") // MINIGAME_FISHING_RIGHT_AXIS_X (once ID_292), horizontal
            || name.eq_ignore_ascii_case("INPUTHC_0x95f2f193") // MINIGAME_FISHING_RIGHT_AXIS_Y (once ID_293), vertical
    };
    let token = token.split('|').next().unwrap_or("");
    match token.split_once(',') {
        Some((first, second)) => is_axis(first) && is_axis(second),
        None => is_axis(token),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn r26_cancel_prompt_shows_physical_c_not_internal_alias() {
        use super::{key_for_action, layer_key_for_action, Config};
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r26.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let c = crate::config::key_code("C").unwrap();
        assert_eq!(key_for_action(&cfg, "foot", "THROW_CANCEL"), Some(c));
        assert_eq!(layer_key_for_action(&cfg, &["r26_throw_cancel"], "THROW_CANCEL"), Some(c));
        assert_eq!(key_for_action(&cfg, "foot", "DUCK"), Some(c));
    }

    #[test]
    fn a_controller_in_use_gets_its_own_pictures() {
        use super::{pad_icon, PAD_STICK_BASE, PLAYSTATION_BASE};
        // A (30) and the left stick up (12): an Xbox pad keeps the game's button, a PlayStation
        // one gets its own; the sticks never keep the keyboard & mouse pictures.
        assert_eq!((pad_icon(30, false), pad_icon(30, true)), (30, PLAYSTATION_BASE + 30));
        assert_eq!((pad_icon(12, false), pad_icon(12, true)), (PAD_STICK_BASE + 12, PLAYSTATION_BASE + 12));
        // Keycaps and pictures already swapped stay.
        for icon in [0, 1004, 2000, PAD_STICK_BASE + 12, PLAYSTATION_BASE + 30] {
            assert_eq!((pad_icon(icon, false), pad_icon(icon, true)), (icon, icon));
        }
    }

    use super::*;

    #[test]
    fn r22_shared_x_uses_the_configured_grapple_prompt() {
        use crate::config::key_code;
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r22.ini");
        let (cfg, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let layers = ["melee_timing", "grapple_active", "grapple_timing", "grapple_native"];
        let remap = Config::parse(&ini.replace("\r\n", "\n").replace("Mouse1 = key:F23\nN =", "J = key:F23\nN =")).0;
        for a in ["MELEE_GRAPPLE_ATTACK", "MELEE_GRAPPLE_ATTACK_LIGHT", "MELEE_GRAPPLE_ATTACK_HEAVY", "MELEE_GRAPPLE_ATTACK_HOLD_ON"] {
            assert_eq!(layer_key_for_action(&cfg, &layers, a), key_code("Mouse1"));
            assert_eq!(layer_key_for_action(&remap, &layers, a), key_code("J"));
        }
    }

    #[test]
    fn r20_grapple_prompt_uses_native_physical_attack_not_inherited_heavy() {
        use crate::config::key_code;
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r20.ini");
        let (cfg, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let layers = ["melee_timing", "grapple_active", "grapple_timing", "grapple_native"];
        let remap = Config::parse(&ini.replace("Mouse1 = key:NumDiv", "J = key:NumDiv")).0;
        for a in ["MELEE_GRAPPLE_ATTACK", "MELEE_GRAPPLE_ATTACK_LIGHT", "MELEE_GRAPPLE_ATTACK_HEAVY", "MELEE_GRAPPLE_ATTACK_HOLD_ON"] {
            assert_eq!(layer_key_for_action(&cfg, &layers, a), key_code("Mouse1"));
            assert_eq!(layer_key_for_action(&remap, &layers, a), key_code("J"));
        }
    }

    #[test]
    fn r19_native_strafe_prompt_follows_physical_aim_key() {
        use crate::config::key_code;
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r19.ini");
        let (cfg, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(layer_key_for_action(&cfg, &["unarmed_native_defense"], "MELEE_STRAFE"), key_code("Mouse2"));
        let remap = Config::parse(&ini.replace("Mouse2 = key:Mouse2 key:F4 key:F11 key:NumMul", "J = key:Mouse2 key:F4 key:F11 key:NumMul")).0;
        assert_eq!(layer_key_for_action(&remap, &["unarmed_native_defense"], "MELEE_STRAFE"), key_code("J"));
        assert_eq!(layer_key_for_action(&cfg, &["unarmed_adaptive"], "MELEE_ATTACK_HEAVY"), key_code("N"));
    }

    #[test]
    fn r18_adaptive_heavy_prompt_follows_configured_key() {
        use crate::config::key_code;
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r18.ini");
        let (cfg, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(layer_key_for_action(&cfg, &["unarmed_adaptive"], "MELEE_ATTACK_HEAVY"), key_code("N"));
        let remap = Config::parse(&ini.replace("N = tap(0-500):key:F23", "J = tap(0-500):key:F23")).0;
        assert_eq!(layer_key_for_action(&remap, &["unarmed_adaptive"], "MELEE_ATTACK_HEAVY"), key_code("J"));
    }

    #[test]
    fn r16_unarmed_heavy_prompt_follows_configured_key() {
        use crate::config::key_code;
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r16.ini");
        let (cfg, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(layer_key_for_action(&cfg, &["unarmed_timing"], "MELEE_ATTACK_HEAVY"), key_code("N"));
        let remap = Config::parse(&ini.replace("N = tap(0-500):key:F23", "J = tap(0-500):key:F23")).0;
        assert_eq!(layer_key_for_action(&remap, &["unarmed_timing"], "MELEE_ATTACK_HEAVY"), key_code("J"));
    }

    #[test]
    fn r49_shove_hint_follows_configured_trial_key_only_in_its_layer() {
        let ini = include_str!("../../../config/truekeys-swingers-rc8.ini");
        let (cfg, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(layer_key_for_action(&cfg, &["r49_armed_shove"], "SHOVE"), key_code("V"));
        assert_eq!(layer_key_for_action(&cfg, &["r49_armed_shove"], "CONTEXT_X"), key_code("V"));
        assert_eq!(layer_key_for_action(&cfg, &[], "SHOVE"), None);
        assert_eq!(layer_key_for_action(&cfg, &["r49_armed_shove"], "ATTACK"), None);
        let (remap, notes) = Config::parse(&ini.replace("V = tap(0-100):key:F23  # RC8 trial", "J = tap(0-100):key:F23  # RC8 trial"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(layer_key_for_action(&remap, &["r49_armed_shove"], "SHOVE"), key_code("J"));
    }

    #[test]
    fn r15_contextual_button_builder_uses_door_key_only_in_context() {
        use crate::config::key_code;
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r15.ini");
        let (cfg, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(context_button_key(&cfg, "foot", true, 32), key_code("N"));
        assert_eq!(context_button_key(&cfg, "foot", true, 37), key_code("N"));
        assert_eq!(context_button_key(&cfg, "foot", false, 32), None);
        assert_eq!(context_button_key(&cfg, "car", true, 32), None);
        assert_eq!(context_button_key(&cfg, "foot", true, 30), None);
        let remap = Config::parse(&ini.replace("N = key:N tap(0-1000)", "J = key:N tap(0-1000)")).0;
        assert_eq!(context_button_key(&remap, "foot", true, 32), key_code("J"));
        assert_eq!(layer_key_for_action(&cfg, &["grapple_timing"], "MELEE_GRAPPLE_ATTACK_HEAVY"), key_code("N"));
    }

    #[test]
    fn r14_context_door_prompt_follows_heavy_key() {
        use crate::config::key_code;
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r14.ini");
        for (text, key) in [(alloc::string::String::from(ini), "N"),
            (ini.replace("N = key:N tap(0-1000)", "J = key:N tap(0-1000)"), "J")] {
            let (cfg, notes) = Config::parse(&text);
            assert!(notes.is_empty(), "{notes:?}");
            for action in ["ATTACK", "SHOVE", "CONTEXT_X", "MELEE_ATTACK"] {
                assert_eq!(layer_key_for_action(&cfg, &["context_attack"], action), key_code(key));
            }
        }
    }

    #[test]
    fn walk_stick_pictures_follow_the_layout() {
        let keycaps: Vec<u16> = (0x41..=0x5A).collect(); // A..Z: keycap i is 'A' + i
        let cap = |key: u16| KEYCAP_BASE + u32::from(key - 0x41);
        let qwerty = Config::parse(include_str!("../../../config/truekeys.ini")).0;
        let wasd = qwerty.walk_keys();
        for n in WALK_STICKS {
            assert_eq!(walk_stick_icon(n, wasd, &keycaps, true), n, "{n}");
        }
        // AZERTY: walking on Z Q S D.
        let azerty = Config::parse("[foot]\nZ = MOVE_UP_ONLY\nQ = MOVE_LR*-1\nS = MOVE_DOWN_ONLY\nD = MOVE_LR\n").0;
        let zqsd = azerty.walk_keys();
        assert_eq!(zqsd, ZQSD);
        for n in WALK_STICKS {
            assert_eq!(walk_stick_icon(n, zqsd, &keycaps, true), ZQSD_BASE + n, "{n}");
        }
        // An older library without the Z Q S D pictures: the one-way icons get the keycaps.
        assert_eq!(walk_stick_icon(12, zqsd, &keycaps, false), cap(0x5A));
        assert_eq!(walk_stick_icon(14, zqsd, &keycaps, false), cap(0x51));
        // Other walk keys (E S D F): one-way icons get those keycaps, the rest stay.
        let esdf = [Some(0x45), Some(0x44), Some(0x53), Some(0x46)];
        assert_eq!([12, 13, 14, 15].map(|n| walk_stick_icon(n, esdf, &keycaps, true)), [cap(0x45), cap(0x44), cap(0x53), cap(0x46)]);
        assert_eq!(walk_stick_icon(17, esdf, &keycaps, true), 17);
        // Not a left-stick icon with keys on it: unchanged.
        for icon in [26, 30, 1004, 2000] {
            assert_eq!(walk_stick_icon(icon, zqsd, &keycaps, true), icon);
        }
    }

    #[test]
    fn stash_axis_keys_follow_effective_bindings() {
        const AXIS: &str = "GAME_MENU_LEFT_AXIS_X";
        let (defaults, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(axis_keys(&defaults, "foot", AXIS), Some([0x41, 0x44]));
        let (custom, _) = Config::parse(
            "[foot]\nJ = GAME_MENU_LEFT_AXIS_X*-1\nL = GAME_MENU_LEFT_AXIS_X\n[menu : -]\nJ = GAME_MENU_LEFT_AXIS_X*-1\n",
        );
        assert_eq!(axis_keys(&custom, "foot", AXIS), Some([0x4A, 0x4C]));
        assert_eq!(axis_keys(&custom, "menu", AXIS), None);
    }

    #[test]
    fn claw_arm_prompt_shows_the_numpad_keys() {
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(is_paired_axis("VEH_ARTICULATED_ARM_MOVE_UD"));
        assert_eq!(axis_keys(&c, "car", "VEH_ARTICULATED_ARM_MOVE_UD"), Some([key_code("Num8").unwrap(), key_code("Num5").unwrap()]));
    }

    #[test]
    fn pulling_the_cue_back_shows_the_button() {
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        for (asked, near) in [("MINIGAME_POOL_SHOOT_UD", false), ("MINIGAME_POOL_SHOOT_UD", true), ("MOVE_DOWN_ONLY", true)] {
            let action = pool_pull_action(asked, near).expect("a pool prompt");
            assert_eq!(key_for_action(&c, "foot", action), key_code("Mouse1"), "{asked}");
        }
        assert_eq!(pool_pull_action("MOVE_DOWN_ONLY", false), None);
        assert_eq!(pool_pull_action("MOVE_UP_ONLY", true), None);
        // Nothing sends MINIGAME_POOL_SHOOT_UD: if a key ever does, its prompts should show that key.
        assert_eq!(key_for_action_anywhere(&c, "MINIGAME_POOL_SHOOT_UD"), None);
        assert!(is_pool_cue_axis("MINIGAME_POOL_REPOSITION_CUE_BALL_UD") && is_pool_cue_axis("MINIGAME_POOL_REPOSITION_CUE_BALL_LR") && !is_pool_cue_axis("MINIGAME_POOL_SHOOT_UD"));
    }

    #[test]
    fn only_fishing_reel_axes_use_the_scroll_hint() {
        assert!(fishing_reel_hint("INPUTHC_0x4fd4e558,INPUTHC_0x95f2f193"));
        assert!(fishing_reel_hint("~INPUTHC_0x95F2F193~, ~INPUTHC_0x4fd4e558~|"));
        assert!(fishing_reel_hint("~INPUTHC_0x95f2f193~"));
        assert!(!fishing_reel_hint("INPUTHC_0x69b10623")); // Left-stick lean
        assert!(!fishing_reel_hint("INPUTHC_0xa1cd103a")); // Hook
        assert!(!fishing_reel_hint("INPUTHC_0x4fd4e558,INPUTHC_0xa1cd103a"));
    }

    use crate::config::key_code;


    #[test]
    fn default_bindings_give_pc_keys_per_state() {
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let k = |state: &str, name: &str| {
            let &(_, pad, _) = BUTTONS.iter().find(|b| b.2 == name).unwrap();
            key_for(&c, state, pad, name)
        };
        assert_eq!(k("foot", "A"), key_code("Space"));
        assert_eq!(k("foot", "LS_UP"), key_code("W"));
        assert_eq!(k("foot", "RT"), key_code("Mouse1"));
        assert_eq!(k("car", "RT"), key_code("W"));
        assert_eq!(k("car", "Y"), key_code("F"));
        assert_eq!(k("menu", "A"), key_code("Space"));
        assert_eq!(k("menu", "B"), key_code("LCtrl"));
        assert_eq!(k("menu", "X"), key_code("R"));
        assert_eq!(k("menu", "LB"), key_code("Q"));
        assert_eq!(k("menu", "RB"), key_code("E"));
        assert_eq!(k("foot", "LB"), key_code("Tab"));
        assert_eq!(k("foot", "RB"), key_code("Q"));
        let a = |state: &str, action: &str| key_for_action(&c, state, action);
        assert_eq!(a("foot", "GAME_MENU_CANCEL"), key_code("LCtrl"));
        // Every accept prompt reads Space, in menus and in in-world screens (ATM, shops, pickers).
        for state in ["foot", "car", "menu"] {
            for action in ["FRONTEND_ACCEPT", "GAME_MENU_ACCEPT", "FRONTEND_RDOWN", "MAP_MENU_ACCEPT",
                "FEED_MESSAGE_ACCEPT", "PHONE_NOTIFICATION_ACCEPT", "SKIP_CUTSCENE"]
            {
                assert_eq!(a(state, action), key_code("Space"), "{state} {action}");
            }
        }
        assert_eq!(a("foot", "HUD_QUICK_SELECT_NEXT_WHEEL"), key_code("Mouse2"));
        assert_eq!(a("foot", "HUD_QUICK_SELECT_QUICK_USE_SECONDARY"), key_code("F"));
        assert_eq!(a("foot", "PHONE"), key_code("N"));
        // Through a spare key, pressed while aiming: the wheel zooms a scope, X switches shoulder.
        assert_eq!(a("foot", "SNIPER_ZOOM_IN_SECONDARY"), key_code("WheelUp"));
        assert_eq!(a("foot", "SNIPER_ZOOM_OUT_SECONDARY"), key_code("WheelDown"));
        assert_eq!(a("passenger", "SNIPER_ZOOM_IN_SECONDARY"), key_code("WheelUp"));
        assert_eq!(a("passenger", "SNIPER_ZOOM_OUT_SECONDARY"), key_code("WheelDown"));
        assert_eq!(a("passenger", "VEH_SELECT_PREV_WEAPON"), key_code("WheelUp"));
        assert_eq!(a("passenger", "VEH_SELECT_NEXT_WEAPON"), key_code("WheelDown"));
        assert_eq!(a("foot", "SWITCH_SHOULDER"), key_code("X"));
        // Dropped-weapon pickup (F21) and interact / loot / carry (F22) both still display [E].
        for action in ["PICKUP", "LOOT", "LOOT2", "CONTEXT", "CONTEXT_Y", "DYNAMIC_SCENARIO", "TALK"] {
            assert_eq!(a("foot", action), key_code("E"), "{action}");
        }
        assert_eq!(a("foot", "PROMPT_PAGE_NEXT"), key_code("Q"));
        assert_eq!(a("car", "CONTEXT"), key_code("E"));
        assert_eq!(a("foot", "MOVE_UD"), None);
        assert_eq!(a("foot", "NOT_AN_ACTION"), None);
        let caps = [key_code("Space").unwrap(), key_code("W").unwrap()];
        let m = icon_map(&c, "foot", &caps);
        assert!(m.contains(&(30, 1000)) && m.contains(&(12, 1001)));
    }

    #[test]
    fn layer_keys_for_radio_menu() {
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let on = ["radio"];
        assert_eq!(layer_key_for_action(&c, &on, "HUD_QUICK_SELECT_AUDIO_SELECTION_NEXT"), Some(crate::config::WHEEL_DOWN));
        assert_eq!(nested_layer_key_for_action(&c, &on, "HUD_QUICK_SELECT_RIGHT_AXIS_Y"), Some((0x02, crate::config::WHEEL_DOWN)));
        assert_eq!(nested_layer_key_for_action(&c, &[], "HUD_QUICK_SELECT_RIGHT_AXIS_Y"), None);
    }

    #[test]
    fn low_function_aliases_display_regular_keys() {
        // A real, unaliased F7 remains F7; the headlight uses a short aliased F5.
        // Remapped bindings must follow the physical key, not a hardcoded key name.
        let (c, notes) = Config::parse("[native]\nF5 = VEH_HEADLIGHT_NEXT\nF7 = OPEN_PHOTO_MODE\nF6 = LOOK_BEHIND\nF9 = EMOTE_GREET\n[common]\nLCtrl = key:F6\n[foot]\nI = key:F9\n[vehicle]\nK = tap:key:F5\n[car : vehicle]\nLCtrl =\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(key_for_action(&c, "car", "VEH_HEADLIGHT_NEXT"), key_code("K"));
        assert_eq!(key_for_action(&c, "foot", "OPEN_PHOTO_MODE"), key_code("F7"));
        assert_eq!(key_for_action(&c, "foot", "EMOTE_GREET"), key_code("I"));
        assert_eq!(key_for_action(&c, "foot", "LOOK_BEHIND"), key_code("LCtrl"));
        assert_eq!(key_for_action(&c, "car", "LOOK_BEHIND"), None);
        assert_eq!(key_for_action(&c, "foot", "VEH_HEADLIGHT_NEXT"), None);
    }

    #[test]
    fn custom_v1_prompts_follow_user_confirmed_layout() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-baseline-v1.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        for (state, action, key) in [
            ("foot", "ID_2A5", "E"), ("foot", "ID_2B6", "E"),
            ("car", "ID_2A5", "E"), ("car", "ID_2B6", "E"), ("car", "VEH_HEADLIGHT_NEXT", "Y"),
            ("foot", "EMOTE_GREET", "E"), ("foot", "REVIVE", "E"),
            ("foot", "EMOTE_TAUNT", "Q"), ("foot", "MELEE_GRAPPLE", "V"),
            ("foot", "INTERACT_LOCKON_Y", "Mouse3"), ("foot", "LOOK_BEHIND", "LCtrl"),
            ("car", "VEH_CAR_BOOST", "LCtrl"), ("foot", "NEXT_CAMERA", "RBracket"),
            ("foot", "ACCURATE_AIM", "N"), ("foot", "SWITCH_SHOULDER", "Y"),
            ("foot", "SNIPER_ZOOM_IN_SECONDARY", "WheelUp"), ("menu", "GAME_MENU_TAB_LEFT", "Q"),
        ] {
            assert_eq!(key_for_action(&c, state, action), key_code(key), "{state}: {action}");
        }
        assert_eq!(layer_key_for_action(&c, &["melee"], "MELEE_ATTACK"), key_code("Mouse1"));
        assert_eq!(c.diagnostic_dump_key, key_code("End"));
        assert_eq!(c.diagnostic_record_key, key_code("Home"));
    }

    #[test]
    fn r7_new_aliases_keep_player_facing_prompts() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r7.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        for (action, key) in [("AIM", "Mouse2"), ("INTERACT_LOCKON", "Mouse2"),
            ("MELEE_STRAFE", "Mouse2"), ("ACCURATE_AIM", "N"), ("SWITCH_SHOULDER", "Y")] {
            assert_eq!(key_for_action(&c, "foot", action), key_code(key), "{action}");
        }
        assert_eq!(layer_key_for_action(&c, &["throw_target"], "AIM"), key_code("Mouse2"));
        assert_eq!(key_for_action(&c, "car", "VEH_HEADLIGHT_NEXT"), key_code("Y"));
    }

    #[test]
    fn r6_lockon_prompts_show_the_mouse_not_the_internal_alias() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r6.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        for a in ["AIM", "INTERACT_LOCKON", "MELEE_STRAFE"] {
            assert_eq!(key_for_action(&c, "foot", a), key_code("Mouse2"), "{a}");
        }
        assert_eq!(key_for_action(&c, "foot", "INTERACT_LOCKON_VEH"), Some(key_code("Up").unwrap()));
    }

    #[test]
    fn a_vehicle_action_has_its_key_from_another_state() {
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert_eq!(key_for_action(&c, "foot", "VEH_ACCELERATE"), None);
        assert_eq!(key_for_action_anywhere(&c, "VEH_ACCELERATE"), Some(0x57));
    }

    #[test]
    fn the_throttle_has_no_wheel_by_default() {
        // The level is the pressure meter (pressure_key + mouse) now: rev prompts show plain W.
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert_eq!(wheel_level_key(&c, "car"), None);
        // A file that still steps it with the wheel while W is held keeps the "W + wheel" icon.
        let (c, _) = Config::parse("[car]\nW = VEH_ACCELERATE*level layer:throttle\n[throttle : -]\nWheelUp = level:+0.05\nWheelDown = level:-0.05\n");
        assert_eq!(wheel_level_key(&c, "car"), Some(0x57));
        assert_eq!(wheel_level_key(&c, "foot"), None);
    }
    #[test]
    fn shop_hints_only_override_the_active_shop_actions() {
        assert_eq!(shop_hint_key("GAME_MENU_TAB_LEFT", true, [0x51, 0x45]), Some(0x51));
        assert_eq!(shop_hint_key("GAME_MENU_TAB_RIGHT_ALT", true, [0x51, 0x45]), Some(0x45));
        assert_eq!(shop_hint_key("GAME_MENU_ACCEPT", true, [0x51, 0x45]), None);
        assert_eq!(shop_hint_key("GAME_MENU_TAB_LEFT", false, [0x51, 0x45]), None);
        assert_eq!(shop_hint_key("SHOP_BUY", true, [0x51, 0x45]), None);
    }
}
