//! `truekeys.ini`: which keys drive which game actions, per player state.
//!
//! ```text
//! [options]
//! aim_key = Mouse2          # while held, the [aim] section is looked at first
//! tap_ms = 120              # how long a `tap:` target stays on
//! wheel_ms = 120            # how long one mouse-wheel notch holds its key
//! wheel_gap_ms = 130        # key up between two notches (at most 2 notches wait)
//! kind.9 = boat             # vehicle kind byte -> section
//!
//! [groups]                  # names for lists of targets
//! @LS_UP = MOVE_UD*-1 MOVE_UP_ONLY
//!
//! [foot]                    # parent: [common]
//! W = @LS_UP                # key = targets
//! Space = JUMP DIVE_ASCEND
//! H = tap:OPEN_WHEEL_MENU   # on for tap_ms from the press, however long the key is held
//! J = tap(0-300):A tap(200-320):B   # timed: on from..to ms after the press
//! LShift =                  # empty: the key does nothing here (parents are not asked)
//!
//! [car : vehicle]           # parent named after the colon; `: -` for none
//! ```
//!
//! Targets: `ACTION` (the game's `INPUT_` name without the prefix; value 1), `ACTION*v` (value v,
//! e.g. `MOVE_UD*-1`), `@GROUP`, `pad:BUTTON` (the old way: presses a pad input; `A B X Y LB RB
//! LS RS UP DOWN LEFT RIGHT MENU VIEW LT RT LS_UP LS_DOWN LS_LEFT LS_RIGHT RS_UP RS_DOWN RS_LEFT RS_RIGHT`), any of them after
//! `tap:` or `tap(from-to):`. Values of one action from several keys add up (W and S cancel out).
//!
//! Lookup for a key: the [aim] section first while the aim key is held on foot, then the state's section
//! and its parents. The first section that names the key decides. A state without a section of
//! its own uses `vehicle` (any vehicle state) or `common`.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[path = "key_codes.rs"]
pub(crate) mod key_codes;
use key_codes::KEYS;
pub use key_codes::{key_code, WHEEL_UP, WHEEL_DOWN};

/// Pad inputs for `pad:` targets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pad {
    /// The game's pad-writer button index (2..=15).
    Button(u32),
    LeftTrigger,
    RightTrigger,
    /// Left stick direction, game axes (up = y -1).
    LeftStick(f32, f32),
    /// Right stick direction (up = y -1, as the weapon wheel's pointer).
    RightStick(f32, f32),
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// Action name (no `INPUT_`), its index in the game's table once resolved, value.
    Action(String, Option<usize>, f32),
    Pad(Pad),
    /// A key pressed in the game's own input queue (an alias for a [native] key).
    Key(u16),
    /// `layer:name`: while on, the section `[name]` is looked at first.
    Layer(String),
    /// `level:+0.05` / `level:-0.05`: changes the throttle level by that much on each press (see
    /// [`LEVEL`]).
    Level(f32),
    /// `weapon:1`..`weapon:9` (a weapon slot: equips that slot's next item), `weapon:next` /
    /// `weapon:prev` (the next / previous weapon), on each press (weapons.rs).
    Weapon(WeaponOp),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponOp {
    Slot(u8),
    Next,
    Prev,
}

/// An action value of `*level` (e.g. `VEH_ACCELERATE*level`): the action gets the trigger pressure
/// meter's level (0 to 1, 1 to begin with) instead of a fixed value. The pressure key + the mouse
/// set it, `level:` targets step it; it stays where it is set.
pub const LEVEL: f32 = f32::INFINITY;

#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub what: What,
    pub tap: bool,
    /// `short:` / `short(from-to):`: fires on key release if released before `hold_ms`.
    pub short: bool,
    /// `hold:`: held continuously once the key has been held for at least `hold_ms`.
    pub hold: bool,
    /// `tap(from-to):` ms after the press, or `short(from-to):` ms after release; (0, 0) = tap_ms.
    pub window: (u32, u32),
    /// `toggle:`: one press turns it on, the next off (off too when the player's state changes).
    pub toggle: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Section {
    pub name: String,
    pub parent: Option<String>,
    pub binds: Vec<(u16, Vec<Target>)>,
}

/// What happens to the pad input the host gives the game (`host_pad`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostPad {
    /// Dropped, whatever it comes from.
    Ignore,
    /// Let through, whatever it comes from.
    Keep,
    /// Dropped while the keyboard and mouse are in use, let through while a controller is
    /// (device.rs).
    Auto,
}

/// How the mouse turns the camera (`[mouse]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraMode {
    /// The mouse added into the cameras' own look input, inside their update (camera.rs).
    Native,
    /// The game's own camera heading / pitch requests (camera.rs).
    Direct,
    /// The look actions (`LOOK_LR` / `LOOK_UD`), as a stick would set them.
    Look,
    /// The mod leaves the mouse alone.
    Off,
}

impl CameraMode {
    pub fn name(self) -> &'static str {
        match self {
            CameraMode::Native => "native",
            CameraMode::Direct => "direct",
            CameraMode::Look => "look",
            CameraMode::Off => "off",
        }
    }
}

/// Visual settings are independent of travel and hit testing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhoneDot {
    pub rgb: Option<u32>,
    pub opacity: f32,
    pub size: f32,
}
impl PhoneDot {
    pub const DEFAULT: Self = Self { rgb: None, opacity: 1., size: 1. };
}
impl Default for PhoneDot {
    fn default() -> Self { Self::DEFAULT }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouse {
    pub camera: CameraMode,
    pub sensitivity: f32,
    pub aim_sensitivity: f32,
    pub vehicle_sensitivity: f32,
    pub invert_y: bool,
    /// Zoomed aim (scopes) turns slower, by the field of view.
    pub zoom_scale: bool,
    /// How far the mouse moves the weapon-wheel pointer.
    pub wheel_sensitivity: f32,
    /// Vertical turning relative to horizontal (1 = the same).
    pub vertical_sensitivity: f32,
    /// Zero the look's stick ramp after each look update (camera.rs NO_COAST).
    pub no_coast: bool,
    /// Menus: the item under the pointer gets the focus (menu.rs).
    pub menu_hover: bool,
    /// Menus: a left click only goes through over an item the pointer can focus.
    pub menu_click_on_item: bool,
    /// Menus: the Windows cursor shown and let move (hosts hide it and pin it for the mouse look).
    pub menu_cursor: bool,
    /// The Windows cursor stays in the game's window while the game is in front (confine.rs).
    pub confine_cursor: bool,
    /// The plug-in's own menu pointer (when the host hides the cursor): share of the window per
    /// mouse count, x 1920.
    pub menu_pointer_speed: f32,
    /// Relative focus steps. At 0 the phone can use the mouse as a pointer.
    pub phone_navigation_sensitivity: f32,
    /// Pointer on a supported phone, unless focus-step motion was requested.
    pub phone_touch: bool,
    pub phone_touch_speed: Option<f32>,
    pub phone_dot: PhoneDot,
    /// Direct taps on known 16:9 phone poses. Other devices use relative travel.
    pub phone_absolute: bool,
    /// The phone's wheel: viewport speed. At 0 leave the player's menu bindings alone.
    pub phone_scroll_strength: f32,
    /// The arcade shooting games' aim (arcade.rs), on top of `wheel_sensitivity`.
    pub arcade_aim_sensitivity: f32,
    /// The hunter's crosshair: false the speed curve, true linear past `arcade_aim_deadzone`
    /// (`arcade_aim_mode = speed | position`, arcade.rs `Shape`).
    pub arcade_aim_position: bool,
    /// The deflection where the arcade crosshair starts to move (position mode).
    pub arcade_aim_deadzone: f32,
    /// About how long (ms) the position crosshair takes to catch up with the mouse (16..250; a
    /// value of 1..8 is read as that many 60 fps frames, as the setting first was).
    pub arcade_aim_smoothing: u64,
    /// A twin-stick game that shoots on ATTACK (Street Trash 3): while the fire key is held the
    /// stick turns this many degrees one way and back on alternate frames, so the game keeps
    /// shooting (0: held as it is).
    pub arcade_stick_wobble: f32,
    /// The twinshooter's aim: false the twin-stick right stick, true the hunter's crosshair
    /// (`arcade_twinshooter = stick | crosshair`).
    pub arcade_twinshooter_crosshair: bool,
    /// The key that pushes a twin-stick game's right stick (shoots) while held; None: pushed
    /// whenever it has a direction.
    pub arcade_fire_key: Option<u16>,
    /// Log the arcade aim's values (twice a second) and what the game reads.
    pub arcade_aim_log: bool,
    /// Vehicle follow camera: 0 on (the game's), 1 off, 2 auto (held during vehicle aim or fire
    /// and until 1.5 s after the last mouse movement or release).
    pub vehicle_auto_center: u8,
    /// Planes: the mouse is the stick, pitch and rudder (plane.rs).
    pub plane_steer: bool,
    pub plane_sensitivity: f32,
}

impl Mouse {
    /// Use the same policy at startup and after a settings reload.
    pub(crate) fn phone_pointer(&self) -> bool {
        self.phone_touch && self.phone_navigation_sensitivity == 0. && self.camera != CameraMode::Off
    }
}

impl Default for Mouse {
    fn default() -> Self {
        Mouse {
            camera: CameraMode::Native,
            sensitivity: 1.0,
            aim_sensitivity: 0.7,
            vehicle_sensitivity: 1.0,
            invert_y: false,
            zoom_scale: true,
            wheel_sensitivity: 1.0,
            vertical_sensitivity: 1.0,
            no_coast: false,
            menu_hover: true,
            menu_click_on_item: true,
            menu_cursor: true,
            confine_cursor: true,
            menu_pointer_speed: 1.0,
            phone_navigation_sensitivity: 0.0,
            phone_touch: true,
            phone_touch_speed: None,
            phone_dot: PhoneDot::DEFAULT,
            phone_absolute: false,
            phone_scroll_strength: 1.0,
            arcade_aim_sensitivity: 1.0,
            arcade_aim_position: true,
            arcade_aim_deadzone: 0.12,
            arcade_aim_smoothing: 35,
            arcade_stick_wobble: 1.0,
            arcade_twinshooter_crosshair: false,
            arcade_fire_key: Some(0x01),
            arcade_aim_log: false,
            vehicle_auto_center: 1,
            plane_steer: false,
            plane_sensitivity: 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct CarThrottleSettings {
    pub enabled: bool,
    pub start: f32,
    pub end: f32,
    pub ramp_ms: u64,
    pub decay_ms: Option<u64>,
}

impl Default for CarThrottleSettings {
    fn default() -> Self {
        Self { enabled: false, start: 0.20, end: 1.00, ramp_ms: 4000, decay_ms: None }
    }
}

#[derive(Clone, Debug)]
pub struct Config {
    pub sections: Vec<Section>,
    pub aim_key: Option<u16>,
    /// While held in a plane steered by the mouse (`[mouse] plane_steer`), the mouse looks around.
    pub plane_look_key: Option<u16>,
    keypad_keys: [Option<u16>; 4],
    pub tap_ms: u64,
    pub hold_ms: u64,
    pub wheel_ms: u64,
    pub wheel_gap_ms: u64,
    /// `host_pad = ignore`: while the plug-in is on, the pad input the host gives the game (its
    /// own keyboard / mouse to controller mapping, or a controller) is dropped, so keys act only
    /// as truekeys.ini says. `keep`: the host's pad counts too. `auto`: as `ignore` until a
    /// controller is used, which then has the game until a key or the mouse is.
    pub host_pad: HostPad,
    /// `log = on`: truekeys writes a run log (`truekeys-run<N>.log`, the newest 10 kept). Off by
    /// default: writing it costs a little every frame something happens, and old runs add up.
    pub log: bool,
    /// `log_reads = on`: the run log says which actions the game starts / stops reading (finding
    /// what a new screen or minigame listens to).
    pub log_reads: bool,
    /// The trigger pressure meter's key: while held, the mouse's up / down sets the meter (and
    /// doesn't turn the camera). None: no meter (`*level` stays at full).
    pub pressure_key: Option<u16>,
    /// Mouse counts for the meter to go from empty to full.
    pub pressure_counts: f32,
    /// Show the game's toast about the pressure key on each load into the world (toast.rs).
    pub pressure_note: bool,
    /// Opt in to the small pressure panel at the upper left.
    pub pressure_meter_compact: bool,
    /// PengVIn can report the opposite letter for Y and Z on QWERTZ.
    pengvin_swap_yz_prompts: bool,
    /// The game runs under VODKA (set by the installer's VODKA option): its own keyboard and
    /// mouse mode is switched off in the bindings file it uses (vodka.rs).
    pub vodka: bool,
    /// Switches overlay mode (overlay.rs) on and off; None: no key.
    pub overlay_key: Option<u16>,
    /// Actions whose analog value the meter scales whatever presses them (native keys too).
    /// `*level` targets use the meter as their value already.
    pub pressure_actions: Vec<String>,
    pub car_throttle: CarThrottleSettings,
    /// The world map: W A S D pan speed (screen pixels per second).
    pub map_pan_speed: f32,
    /// The world map's cursor: screen pixels per mouse count (at 1920 x 1080).
    pub map_cursor_speed: f32,
    /// The world map: mouse counts the left button may move and still be a click (a waypoint), not a drag.
    pub map_click_slop: i32,
    /// Diagnostic keys; None disables that shortcut. Legacy files keep their F-key defaults.
    pub diagnostic_dump_key: Option<u16>,
    pub diagnostic_record_key: Option<u16>,
    /// Recordings also watch the equipped weapon with hardware watchpoints (devtools.rs).
    pub write_watch: bool,
    /// The world map: a drag moves the map the other way / the wheel zooms the other way.
    pub map_drag_invert: bool,
    pub map_wheel_invert: bool,
    /// Actions the mod also writes into the game's own rows (write-side test).
    pub write_actions: Vec<String>,
    /// Action whose whole object is dumped 80 ms into every key press (SNAP lines).
    pub snap_action: Option<String>,
    /// Diagnostics: log the game code that reads this action (callers.rs).
    pub caller_action: Option<String>,
    /// Action whose counters/flags/value get hardware write watchpoints (WATCH lines).
    pub watch_action: Option<String>,
    /// Action whose bindings are searched for once (SCAN lines).
    pub scan_action: Option<String>,
    /// Rebinds: (action, source u32 for the binding at action+0x28).
    pub rebind: Vec<(String, u32)>,
    /// Action whose pointers are searched for in all memory (MEMSCAN lines).
    pub memscan_action: Option<String>,
    /// (action, other action): the action's first live source entry copied from the other's.
    pub rebind_copy: Vec<(String, String)>,
    /// Actions pressed through the game's own input entry (0x1441CBF80) instead of injected.
    pub native_actions: Vec<String>,
    /// Native keyboard bindings: (action, key code). The game's own keyboard device is attached
    /// to the player's controls and the key is put into the action's live source list.
    pub keybind: Vec<(String, u16)>,
    /// Vehicle kind byte -> section name.
    pub kinds: Vec<(u8, String)>,
    pub mouse: Mouse,
}

impl Default for Config {
    fn default() -> Self {
        Config { sections: Vec::new(), aim_key: None, plane_look_key: None, keypad_keys: [None; 4], tap_ms: 120, hold_ms: 220, wheel_ms: 120, wheel_gap_ms: 130, host_pad: HostPad::Auto, log: false, log_reads: false, pressure_key: Some(0xA4), pressure_counts: 500.0, pressure_note: true, pressure_meter_compact: false, pengvin_swap_yz_prompts: false, vodka: false, overlay_key: None, pressure_actions: Vec::new(), car_throttle: Default::default(), map_pan_speed: 600.0, map_cursor_speed: 1.0, map_click_slop: 30, diagnostic_dump_key: key_code("F11"), diagnostic_record_key: key_code("F8"), write_watch: false, map_drag_invert: false, map_wheel_invert: false, write_actions: Vec::new(), snap_action: None, caller_action: None, watch_action: None, scan_action: None, rebind: Vec::new(), memscan_action: None, rebind_copy: Vec::new(), native_actions: Vec::new(), keybind: Vec::new(), kinds: Vec::new(), mouse: Mouse::default() }
    }
}

/// The ini name of a pad input.
pub fn pad_name(p: Pad) -> &'static str {
    PAD.iter().find(|(_, q)| *q == p).map_or("?", |(n, _)| n)
}

const PAD: &[(&str, Pad)] = &[
    ("LB", Pad::Button(0x2)),
    ("RB", Pad::Button(0x3)),
    ("Y", Pad::Button(0x4)),
    ("B", Pad::Button(0x5)),
    ("A", Pad::Button(0x6)),
    ("X", Pad::Button(0x7)),
    ("VIEW", Pad::Button(0x8)),
    ("LS", Pad::Button(0x9)),
    ("RS", Pad::Button(0xA)),
    ("MENU", Pad::Button(0xB)),
    ("UP", Pad::Button(0xC)),
    ("RIGHT", Pad::Button(0xD)),
    ("DOWN", Pad::Button(0xE)),
    ("LEFT", Pad::Button(0xF)),
    ("LT", Pad::LeftTrigger),
    ("RT", Pad::RightTrigger),
    ("LS_UP", Pad::LeftStick(0.0, -1.0)),
    ("LS_DOWN", Pad::LeftStick(0.0, 1.0)),
    ("LS_LEFT", Pad::LeftStick(-1.0, 0.0)),
    ("LS_RIGHT", Pad::LeftStick(1.0, 0.0)),
    ("RS_UP", Pad::RightStick(0.0, -1.0)),
    ("RS_DOWN", Pad::RightStick(0.0, 1.0)),
    ("RS_LEFT", Pad::RightStick(-1.0, 0.0)),
    ("RS_RIGHT", Pad::RightStick(1.0, 0.0)),
];

pub fn key_name(code: u16) -> String {
    match code {
        0x30..=0x39 | 0x41..=0x5A => String::from(char::from(code as u8)),
        0x70..=0x87 => alloc::format!("F{}", code - 0x6F),
        _ => KEYS.iter().find(|&&(_, c)| c == code).map_or_else(|| alloc::format!("vk{code:#x}"), |&(n, _)| String::from(n)),
    }
}

/// Mouse buttons (read from the OS, not the game's keyboard table).
pub fn is_mouse_button(code: u16) -> bool {
    key_codes::MOUSE_BUTTONS.contains(&code)
}

fn parse_target(word: &str, groups: &[(String, Vec<Target>)], out: &mut Vec<Target>) -> Result<(), String> {
    if let Some(w) = word.strip_prefix("toggle:") {
        if w.starts_with("tap") || w.starts_with("short") || w.starts_with("hold:") || w.starts_with("toggle:") {
            return Err(alloc::format!("toggle: does not combine with tap:/short:/hold: ({word})"));
        }
        let start = out.len();
        parse_target(w, groups, out)?;
        for t in &mut out[start..] {
            t.toggle = true;
        }
        return Ok(());
    }
    if let Some(step) = word.strip_prefix("level:") {
        let d = step.trim_start_matches('+').parse::<f32>().ok().filter(|d| d.is_finite() && *d != 0.0 && d.abs() <= 1.0);
        let d = d.ok_or_else(|| alloc::format!("bad level step in {word} (level:+0.05 or level:-0.05)"))?;
        out.push(Target { what: What::Level(d), tap: false, short: false, hold: false, window: (0, 0), toggle: false });
        return Ok(());
    }
    if let Some(w) = word.strip_prefix("weapon:") {
        let op = match w.to_ascii_lowercase().as_str() {
            "next" => WeaponOp::Next,
            "prev" => WeaponOp::Prev,
            n => match n.parse::<u8>() {
                Ok(k @ 1..=9) => WeaponOp::Slot(k),
                _ => return Err(alloc::format!("bad weapon target {word} (weapon:1 to weapon:9, weapon:next, weapon:prev)")),
            },
        };
        out.push(Target { what: What::Weapon(op), tap: false, short: false, hold: false, window: (0, 0), toggle: false });
        return Ok(());
    }
    if let Some(name) = word.strip_prefix("layer:") {
        if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-') {
            return Err(alloc::format!("bad layer name in {word}"));
        }
        out.push(Target { what: What::Layer(name.to_ascii_lowercase()), tap: false, short: false, hold: false, window: (0, 0), toggle: false });
        return Ok(());
    }
    let parse_window = |times: &str, kind: &str| -> Result<(u32, u32), String> {
        let bad = || alloc::format!("bad {kind} times in {word} ({kind}(from-to): in ms, from < to)");
        let (from, to) = times.split_once('-').ok_or_else(bad)?;
        let (from, to) = (from.trim().parse::<u32>().map_err(|_| bad())?, to.trim().parse::<u32>().map_err(|_| bad())?);
        if from >= to {
            return Err(bad());
        }
        Ok((from, to))
    };
    let (tap, short, hold, window, word) = if let Some(w) = word.strip_prefix("tap:") {
        (true, false, false, (0, 0), w)
    } else if let Some((times, w)) = word.strip_prefix("tap(").and_then(|r| r.split_once("):")) {
        (true, false, false, parse_window(times, "tap")?, w)
    } else if let Some(w) = word.strip_prefix("short:") {
        (false, true, false, (0, 0), w)
    } else if let Some((times, w)) = word.strip_prefix("short(").and_then(|r| r.split_once("):")) {
        (false, true, false, parse_window(times, "short")?, w)
    } else if let Some(w) = word.strip_prefix("hold:") {
        if w.starts_with("tap") || w.starts_with("short") || w.starts_with("hold:") || w.starts_with("toggle:") {
            return Err(alloc::format!("hold: does not combine with tap:/short:/toggle: ({word})"));
        }
        (false, false, true, (0, 0), w)
    } else {
        (false, false, false, (0, 0), word)
    };
    if let Some(g) = word.strip_prefix('@') {
        let list = groups
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(g))
            .ok_or_else(|| alloc::format!("unknown group @{g}"))?;
        for t in &list.1 {
            let timed = tap || short;
            out.push(Target {
                what: t.what.clone(),
                tap: tap || t.tap,
                short: short || t.short,
                hold: hold || t.hold,
                window: if timed { window } else { t.window },
                toggle: t.toggle,
            });
        }
        return Ok(());
    }
    if let Some(kname) = word.strip_prefix("key:") {
        let code = key_code(kname).ok_or_else(|| alloc::format!("unknown key {kname}"))?;
        out.push(Target { what: What::Key(code), tap, short, hold, window, toggle: false });
        return Ok(());
    }
    if let Some(p) = word.strip_prefix("pad:") {
        let pad = PAD
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(p))
            .ok_or_else(|| alloc::format!("unknown pad input {p}"))?;
        out.push(Target { what: What::Pad(pad.1), tap, short, hold, window, toggle: false });
        return Ok(());
    }
    let (name, value) = match word.split_once('*') {
        Some((n, "level")) => (n, LEVEL),
        Some((n, v)) => (n, v.parse::<f32>().map_err(|_| alloc::format!("bad value in {word}"))?),
        None => (word, 1.0),
    };
    let name = name.strip_prefix("INPUT_").unwrap_or(name);
    if name.is_empty() || !name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_') {
        return Err(alloc::format!("bad action name {word}"));
    }
    out.push(Target { what: What::Action(canonical_action(name), None, value), tap, short, hold, window, toggle: false });
    Ok(())
}

/// The game's action table (index, name hash, INPUT_ name where known).
const ACTION_TABLE: &str = include_str!("parse-actions.tsv");

/// Action IDs in the supported build, in the order of data/actions.tsv.
pub const ACTION_COUNT: usize = 0x35a;

/// Start of each row. Looking up an unnamed ID used to parse the entire table
/// every time, including on every reload of an unchanged binding.
static ACTION_ROWS: [u16; ACTION_COUNT] = {
    let bytes = ACTION_TABLE.as_bytes();
    assert!(bytes.len() <= u16::MAX as usize);
    let mut rows = [0; ACTION_COUNT];
    let (mut row, mut i) = (0, 0);
    while i < bytes.len() {
        if i == 0 || bytes[i - 1] == b'\n' {
            rows[row] = i as u16;
            row += 1;
        }
        i += 1;
    }
    assert!(row == ACTION_COUNT);
    rows
};

/// An action name as the code compares it, upper case: `ID_<hex>` (an action by its index) becomes
/// the action's name when data/actions.tsv has one, so `ID_132` and `VEH_ARTICULATED_ARM_MOVE_UD`
/// are the same action everywhere (files written before the name was known keep working).
pub fn canonical_action(name: &str) -> String {
    let up = name.trim_start_matches("INPUT_").to_ascii_uppercase();
    let Some(index) = up.strip_prefix("ID_").and_then(|h| usize::from_str_radix(h, 16).ok()) else { return up };
    let Some(&start) = ACTION_ROWS.get(index) else { return up };
    ACTION_TABLE[usize::from(start)..].lines().next()
        .and_then(|line| line.split('\t').nth(2))
        .and_then(|name| name.trim().strip_prefix("INPUT_"))
        .filter(|name| !name.is_empty())
        .map(String::from)
        .unwrap_or(up)
}

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty())
}

fn strip_comment(line: &str) -> &str {
    match line.find('#') {
        Some(i) => &line[..i],
        None => line,
    }
}

impl Config {
    /// Both the controls and the icon renderer read the same file, even on other hosts.
    pub fn parse_for_host(text: &str, pengvin: bool) -> (Config, Vec<String>) {
        let (mut cfg, notes) = Self::parse(text);
        cfg.pengvin_swap_yz_prompts &= pengvin;
        (cfg, notes)
    }

    /// The label to draw after resolving a binding. Inputs and aliases keep the host's codes.
    pub fn prompt_key(&self, key: u16) -> u16 {
        match (self.pengvin_swap_yz_prompts, key) {
            (true, 0x59) => 0x5A,
            (true, 0x5A) => 0x59,
            _ => key,
        }
    }

    /// The label in the overlay and pressure help messages and the pressure meter.
    pub fn prompt_label(&self, key: Option<u16>) -> Option<String> {
        key.map(|k| key_name(self.prompt_key(k)))
    }

    /// The configuration in `text`, and one note per line not understood ("line N: why"). Lines
    /// not understood are left out; everything else still applies.
    pub fn parse(text: &str) -> (Config, Vec<String>) {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut cfg = Config::default();
        let mut notes = Vec::new();
        // Groups first, so a binding can use a group defined further down.
        let mut groups: Vec<(String, Vec<Target>)> = Vec::new();
        let mut section = String::new();
        for (n, raw) in text.lines().enumerate() {
            let line = strip_comment(raw).trim();
            if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = String::from(h.split(':').next().unwrap_or("").trim());
                continue;
            }
            if section != "groups" || line.is_empty() {
                continue;
            }
            let Some((name, rest)) = line.split_once('=') else {
                notes.push(alloc::format!("line {}: expected @name = targets", n + 1));
                continue;
            };
            let name = name.trim().trim_start_matches('@');
            let mut list = Vec::new();
            for w in words(rest) {
                if let Err(e) = parse_target(w, &groups, &mut list) {
                    notes.push(alloc::format!("line {}: {e}", n + 1));
                }
            }
            groups.push((String::from(name), list));
        }
        let mut current: Option<usize> = None;
        let mut in_other = false;
        // Sections that name their parent (a missing implicit [common] is fine).
        let mut explicit: Vec<String> = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = strip_comment(raw).trim();
            if line.is_empty() {
                continue;
            }
            if let Some(h) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                let (name, parent) = match h.split_once(':') {
                    Some((a, b)) => (a.trim(), Some(b.trim())),
                    None => (h.trim(), None),
                };
                in_other = name == "options" || name == "groups" || name == "mouse" || name == "native";
                current = None;
                if in_other {
                    if name == "options" {
                        current = None;
                    }
                    section = String::from(name);
                    continue;
                }
                section = String::from(name);
                if parent.is_some() {
                    explicit.push(String::from(name));
                }
                let parent = match parent {
                    Some("-") | Some("") => None,
                    Some(p) => Some(String::from(p)),
                    None if name == "common" => None,
                    None => Some(String::from("common")),
                };
                if let Some(i) = cfg.sections.iter().position(|s| s.name == name) {
                    cfg.sections[i].parent = parent;
                    current = Some(i);
                } else {
                    cfg.sections.push(Section { name: String::from(name), parent, binds: Vec::new() });
                    current = Some(cfg.sections.len() - 1);
                }
                continue;
            }
            let Some((lhs, rhs)) = line.split_once('=') else {
                notes.push(alloc::format!("line {}: expected key = targets", n + 1));
                continue;
            };
            let (lhs, rhs) = (lhs.trim(), rhs.trim());
            if in_other {
                let r = match section.as_str() {
                    "options" => cfg.option(lhs, rhs),
                    "mouse" => cfg.mouse_option(lhs, rhs),
                    "native" => match key_code(lhs) {
                        Some(code) => {
                            for w in rhs.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()) {
                                // `ACTION-` / `ACTION+`: one half of an axis; the name is still canonical.
                                let (bare, half) = match w.strip_suffix('-').or_else(|| w.strip_suffix('+')) {
                                    Some(b) => (b, &w[b.len()..]),
                                    None => (w, ""),
                                };
                                cfg.keybind.push((alloc::format!("{}{half}", canonical_action(bare)), code));
                            }
                            Ok(())
                        }
                        None => Err(alloc::format!("unknown key {lhs}")),
                    },
                    _ => Ok(()),
                };
                if let Err(e) = r {
                    notes.push(alloc::format!("line {}: {e}", n + 1));
                }
                continue;
            }
            let Some(sec) = current else {
                notes.push(alloc::format!("line {}: binding outside a section", n + 1));
                continue;
            };
            let Some(code) = key_code(lhs) else {
                notes.push(alloc::format!("line {}: unknown key {lhs}", n + 1));
                continue;
            };
            let mut targets = Vec::new();
            for w in words(rhs) {
                if let Err(e) = parse_target(w, &groups, &mut targets) {
                    notes.push(alloc::format!("line {}: {e}", n + 1));
                }
            }
            let binds = &mut cfg.sections[sec].binds;
            match binds.iter_mut().find(|(c, _)| *c == code) {
                Some(b) => b.1 = targets,
                None => binds.push((code, targets)),
            }
        }
        for s in &cfg.sections {
            if let Some(p) = &s.parent {
                if explicit.contains(&s.name) && !cfg.sections.iter().any(|o| &o.name == p) {
                    notes.push(alloc::format!("[{}]: parent [{}] does not exist", s.name, p));
                }
            }
        }
        (cfg, notes)
    }

    fn option(&mut self, key: &str, value: &str) -> Result<(), String> {
        let ms = || value.parse::<u64>().map_err(|_| alloc::format!("{key}: expected milliseconds"));
        // Diagnostics poll the physical keyboard table (not wheel notches or mouse buttons).
        let diagnostic_key = || -> Result<Option<u16>, String> {
            if value.is_empty() {
                return Ok(None);
            }
            key_code(value).filter(|&c| c < 0x100 && !is_mouse_button(c)).map(Some)
                .ok_or_else(|| alloc::format!("{key}: expected keyboard key, not {value}"))
        };
        match key {
            "aim_key" if value.is_empty() => self.aim_key = None,
            "aim_key" => self.aim_key = Some(key_code(value).ok_or_else(|| alloc::format!("unknown key {value}"))?),
            "diagnostic_dump_key" => self.diagnostic_dump_key = diagnostic_key()?,
            "diagnostic_record_key" => self.diagnostic_record_key = diagnostic_key()?,
            "plane_look_key" if value.is_empty() => self.plane_look_key = None,
            "plane_look_key" => self.plane_look_key = Some(key_code(value)
                .filter(|&key| key < WHEEL_UP)
                .ok_or_else(|| alloc::format!("{key}: expected a keyboard key or mouse button, not {value}"))?),
            "tap_ms" => self.tap_ms = ms()?,
            "hold_ms" => self.hold_ms = ms()?,
            "wheel_ms" => self.wheel_ms = ms()?,
            "wheel_gap_ms" => self.wheel_gap_ms = ms()?,
            // Gone (the throttle level is the pressure meter now, which stays where it is set);
            // still read so older files load without a note.
            "throttle_reset_ms" => {
                ms()?;
            }
            "pressure_key" if value.is_empty() => self.pressure_key = None,
            "pressure_key" => self.pressure_key = Some(key_code(value).ok_or_else(|| alloc::format!("unknown key {value}"))?),
            "overlay_key" if value.is_empty() => self.overlay_key = None,
            "overlay_key" => self.overlay_key = diagnostic_key()?,
            "pressure_counts" => {
                self.pressure_counts = value.parse::<f32>().ok().filter(|v| v.is_finite() && (20.0..=20_000.0).contains(v)).ok_or_else(|| alloc::format!("{key}: expected 20-20000 mouse counts"))?
            }
            "pressure_note" => {
                self.pressure_note = match value.to_ascii_lowercase().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(alloc::format!("pressure_note: expected on or off, not {value}")),
                }
            }
            "pressure_meter_compact" => {
                self.pressure_meter_compact = match value.to_ascii_lowercase().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(alloc::format!("pressure_meter_compact: expected on or off, not {value}")),
                }
            }
            "pengvin_swap_yz_prompts" => {
                self.pengvin_swap_yz_prompts = match value.to_ascii_lowercase().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(alloc::format!("pengvin_swap_yz_prompts: expected on or off, not {value}")),
                }
            }
            "vodka" => {
                self.vodka = match value.to_ascii_lowercase().as_str() {
                    "on" => true,
                    "off" => false,
                    _ => return Err(alloc::format!("vodka: expected on or off, not {value}")),
                }
            }
            "pressure_actions" => {
                self.pressure_actions = value
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|w| !w.is_empty())
                    .map(|w| w.trim_start_matches("INPUT_").to_uppercase())
                    .collect()
            }
            "keypad_up" | "keypad_down" | "keypad_left" | "keypad_right" => {
                let direction = match key {
                    "keypad_up" => 0,
                    "keypad_down" => 1,
                    "keypad_left" => 2,
                    _ => 3,
                };
                self.keypad_keys[direction] = if value.eq_ignore_ascii_case("auto") {
                    None
                } else {
                    Some(key_code(value)
                        .filter(|&code| !is_mouse_button(code) && code < WHEEL_UP)
                        .ok_or_else(|| alloc::format!("{key}: expected a keyboard key or auto, not {value}"))?)
                };
            }
            "car_throttle_enabled" => {
                self.car_throttle.enabled = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "1" => true,
                    "off" | "false" | "0" => false,
                    _ => return Err(alloc::format!("{key}: expected on or off")),
                }
            }
            "car_throttle_start" | "car_throttle_end" => {
                let pct = value.strip_suffix('%').unwrap_or(value).parse::<f32>().ok().filter(|v| (0.0..=100.0).contains(v))
                    .ok_or_else(|| alloc::format!("{key}: expected 0-100"))? / 100.0;
                if key == "car_throttle_start" { self.car_throttle.start = pct } else { self.car_throttle.end = pct }
            }
            "car_throttle_decay" if value.is_empty() => self.car_throttle.decay_ms = None,
            "car_throttle_time" | "car_throttle_decay" => {
                let secs = value.parse::<f32>().ok().filter(|v| (0.0..=30.0).contains(v))
                    .ok_or_else(|| alloc::format!("{key}: expected 0-30 seconds"))?;
                let ms = (secs * 1000.0 + 0.5) as u64;
                if key == "car_throttle_time" { self.car_throttle.ramp_ms = ms } else { self.car_throttle.decay_ms = Some(ms) }
            }
            "map_pan_speed" | "map_cursor_speed" => {
                let v = value.parse::<f32>().ok().filter(|v| v.is_finite() && *v > 0.0).ok_or_else(|| alloc::format!("{key}: expected a number above 0"))?;
                match key {
                    "map_pan_speed" => self.map_pan_speed = v,
                    _ => self.map_cursor_speed = v,
                }
            }
            "map_click_slop" => self.map_click_slop = value.parse::<i32>().ok().filter(|v| (0..=200).contains(v)).ok_or_else(|| alloc::format!("{key}: expected 0-200"))?,
            "write_watch" => {
                self.write_watch = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "1" => true,
                    "off" | "false" | "0" => false,
                    _ => return Err(alloc::format!("write_watch: expected on or off")),
                }
            }
            "map_drag_invert" | "map_wheel_invert" => {
                let on = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "1" | "yes" => true,
                    "off" | "false" | "0" | "no" => false,
                    _ => return Err(alloc::format!("{key}: expected on or off")),
                };
                if key == "map_drag_invert" { self.map_drag_invert = on } else { self.map_wheel_invert = on }
            }
            "log" | "log_reads" => {
                let on = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "1" => true,
                    "off" | "false" | "0" => false,
                    _ => return Err(alloc::format!("{key}: expected on or off, not {value}")),
                };
                if key == "log" { self.log = on } else { self.log_reads = on }
            }
            "host_pad" => {
                self.host_pad = match value.to_ascii_lowercase().as_str() {
                    "auto" => HostPad::Auto,
                    "ignore" | "off" => HostPad::Ignore,
                    "keep" | "on" => HostPad::Keep,
                    _ => return Err(alloc::format!("host_pad: expected auto, ignore or keep, not {value}")),
                }
            }
            "memscan_action" if value.is_empty() => self.memscan_action = None,
            "memscan_action" => self.memscan_action = Some(value.trim_start_matches("INPUT_").to_uppercase()),
            "keybind" => {
                self.keybind.clear();
                for w in value.split_whitespace() {
                    let (a, kname) = w.split_once(':').ok_or_else(|| alloc::format!("keybind: expected ACTION:Key, got {w}"))?;
                    let code = key_code(kname).ok_or_else(|| alloc::format!("keybind: unknown key {kname}"))?;
                    self.keybind.push((a.trim_start_matches("INPUT_").to_uppercase(), code));
                }
            }
            "native_actions" => {
                self.native_actions = value
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|w| !w.is_empty())
                    .map(|w| w.trim_start_matches("INPUT_").to_uppercase())
                    .collect()
            }
            "rebind_copy" => {
                self.rebind_copy.clear();
                for w in value.split_whitespace() {
                    let (a, b) = w.split_once('=').ok_or_else(|| alloc::format!("rebind_copy: expected ACTION=OTHER, got {w}"))?;
                    self.rebind_copy.push((a.trim_start_matches("INPUT_").to_uppercase(), b.trim_start_matches("INPUT_").to_uppercase()));
                }
            }
            "rebind" => {
                self.rebind.clear();
                for w in value.split_whitespace() {
                    let (a, v) = w.split_once(':').ok_or_else(|| alloc::format!("rebind: expected ACTION:0xSOURCE, got {w}"))?;
                    let v = u32::from_str_radix(v.trim_start_matches("0x"), 16).map_err(|_| alloc::format!("rebind: bad source {v}"))?;
                    self.rebind.push((a.trim_start_matches("INPUT_").to_uppercase(), v));
                }
            }
            "scan_action" if value.is_empty() => self.scan_action = None,
            "scan_action" => self.scan_action = Some(value.trim_start_matches("INPUT_").to_uppercase()),
            "watch_action" if value.is_empty() => self.watch_action = None,
            "watch_action" => self.watch_action = Some(value.trim_start_matches("INPUT_").to_uppercase()),
            "caller_action" if value.is_empty() => self.caller_action = None,
            "caller_action" => self.caller_action = Some(value.trim_start_matches("INPUT_").to_uppercase()),
            "snap_action" if value.is_empty() => self.snap_action = None,
            "snap_action" => self.snap_action = Some(value.trim_start_matches("INPUT_").to_uppercase()),
            "write_actions" => {
                self.write_actions = value
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|w| !w.is_empty())
                    .map(|w| w.trim_start_matches("INPUT_").to_uppercase())
                    .collect()
            }
            k if k.starts_with("kind.") => {
                let kind = k[5..].parse::<u8>().map_err(|_| alloc::format!("{k}: expected kind.<0-255>"))?;
                self.kinds.retain(|(n, _)| *n != kind);
                self.kinds.push((kind, String::from(value)));
            }
            _ => return Err(alloc::format!("unknown option {key}")),
        }
        Ok(())
    }

    fn mouse_option(&mut self, key: &str, value: &str) -> Result<(), String> {
        let num = |lo: f32, hi: f32| {
            value
                .parse::<f32>()
                .ok()
                .filter(|v| v.is_finite() && (lo..=hi).contains(v))
                .ok_or_else(|| alloc::format!("{key}: expected a number {lo}-{hi}"))
        };
        let flag = || match value.to_ascii_lowercase().as_str() {
            "true" | "on" | "yes" | "1" => Ok(true),
            "false" | "off" | "no" | "0" => Ok(false),
            _ => Err(alloc::format!("{key}: expected true or false")),
        };
        let m = &mut self.mouse;
        match key {
            "camera" => {
                m.camera = match value {
                    "native" => CameraMode::Native,
                    "direct" => CameraMode::Direct,
                    "look" => CameraMode::Look,
                    "off" => CameraMode::Off,
                    _ => return Err(String::from("camera: expected native, direct, look or off")),
                }
            }
            "sensitivity" => m.sensitivity = num(0.05, 10.0)?,
            "aim_sensitivity" => m.aim_sensitivity = num(0.05, 10.0)?,
            "vehicle_sensitivity" => m.vehicle_sensitivity = num(0.05, 10.0)?,
            "wheel_sensitivity" => m.wheel_sensitivity = num(0.05, 10.0)?,
            "invert_y" => m.invert_y = flag()?,
            "vertical_sensitivity" => m.vertical_sensitivity = num(0.05, 10.0)?,
            "no_coast" => m.no_coast = flag()?,
            "menu_hover" => m.menu_hover = flag()?,
            "menu_click_on_item" => m.menu_click_on_item = flag()?,
            "menu_cursor" => m.menu_cursor = flag()?,
            "confine_cursor" => m.confine_cursor = flag()?,
            "menu_pointer_speed" => m.menu_pointer_speed = num(0.05, 10.0)?,
            "phone_navigation_sensitivity" => m.phone_navigation_sensitivity = num(0.0, 4.0)?,
            "phone_touch" => m.phone_touch = flag()?,
            "phone_absolute" => m.phone_absolute = flag()?,
            "phone_touch_speed" => m.phone_touch_speed = Some(num(0.05, 10.0)?),
            "phone_touch_size" => m.phone_dot.size = num(0.5, 2.5)?,
            "phone_touch_opacity" => m.phone_dot.opacity = num(0.1, 1.)?,
            "phone_touch_colour" | "phone_touch_color" => {
                let rgb = value.strip_prefix("0x").or_else(|| value.strip_prefix("0X")).unwrap_or(value);
                m.phone_dot.rgb = if value.eq_ignore_ascii_case("auto") {
                    None
                } else if rgb.len() == 6 && rgb.bytes().all(|x|x.is_ascii_hexdigit()) {
                    u32::from_str_radix(rgb, 16).ok()
                } else {
                    return Err(alloc::format!("{key}: expected 6 hex digits (RRGGBB) or auto"));
                };
            }
            "phone_scroll_strength" => m.phone_scroll_strength = num(0.0, 1.0)?,
            "arcade_aim_sensitivity" => m.arcade_aim_sensitivity = num(0.05, 10.0)?,
            "arcade_aim_mode" => {
                m.arcade_aim_position = match value.to_ascii_lowercase().as_str() {
                    "speed" => false,
                    "position" => true,
                    _ => return Err(alloc::format!("{key}: expected speed or position")),
                }
            }
            "arcade_aim_deadzone" => m.arcade_aim_deadzone = num(0.0, 0.5)?,
            "arcade_stick_wobble" => m.arcade_stick_wobble = num(0.0, 10.0)?,
            "arcade_aim_smoothing" => {
                let v = num(1.0, 250.0)?;
                m.arcade_aim_smoothing = if v <= 8.0 { (v * 16.7 + 0.5) as u64 } else { (v as u64).max(16) };
            }
            "arcade_twinshooter" => {
                m.arcade_twinshooter_crosshair = match value.to_ascii_lowercase().as_str() {
                    "stick" => false,
                    "crosshair" => true,
                    _ => return Err(alloc::format!("{key}: expected stick or crosshair")),
                }
            }
            "arcade_fire_key" if value.is_empty() => m.arcade_fire_key = None,
            "arcade_fire_key" => m.arcade_fire_key = Some(key_code(value).ok_or_else(|| alloc::format!("unknown key {value}"))?),
            "arcade_aim_log" => m.arcade_aim_log = flag()?,
            "zoom_scale" => m.zoom_scale = flag()?,
            "plane_steer" => m.plane_steer = flag()?,
            "plane_sensitivity" => m.plane_sensitivity = num(0.05, 10.0)?,
            "vehicle_auto_center" => {
                m.vehicle_auto_center = match value.to_ascii_lowercase().as_str() {
                    "on" | "true" | "1" | "yes" => 0,
                    "off" | "false" | "0" | "no" => 1,
                    "auto" => 2,
                    _ => return Err(alloc::format!("{key}: expected on, off or auto")),
                }
            }
            _ => return Err(alloc::format!("unknown mouse setting {key}")),
        }
        Ok(())
    }

    fn index(&self, name: &str) -> Option<usize> {
        self.sections.iter().position(|s| s.name == name)
    }

    /// The section name for a vehicle kind byte, if the file names one.
    pub fn kind_section(&self, kind: u8) -> Option<&str> {
        self.kinds.iter().find(|(k, _)| *k == kind).map(|(_, s)| s.as_str())
    }

    /// Sections asked for a key in `state`, in order.
    pub fn chain(&self, state: &str, aim: bool) -> Vec<usize> {
        let mut out = Vec::new();
        if aim && state == "foot" {
            if let Some(i) = self.index("aim") {
                out.push(i);
            }
        }
        let vehicle_state = !matches!(state, "foot" | "menu" | "common");
        let start = self
            .index(state)
            .or_else(|| if vehicle_state { self.index("vehicle") } else { None })
            .or_else(|| if state == "menu" { None } else { self.index("common") });
        let mut at = start;
        while let Some(i) = at {
            if out.contains(&i) || out.len() > 12 {
                break;
            }
            out.push(i);
            at = self.sections[i].parent.as_deref().and_then(|p| self.index(p));
        }
        out
    }

    /// `chain` with the layers the held keys bring in front, and those layers' names (`on`: the
    /// layers already in it). A held layer's own keys can bring further ones, as a toggled layer's
    /// can (on foot: Left held = [radio], whose Mouse2 = layer:radio_tabs), so this looks again
    /// until no key adds one.
    pub fn with_held_layers(&self, mut chain: Vec<usize>, on: &[String], held: &[u16]) -> (Vec<usize>, Vec<String>) {
        let mut names: Vec<String> = Vec::new();
        loop {
            let before = names.len();
            for &c in held {
                for t in self.lookup(&chain, c).unwrap_or_default() {
                    if let (What::Layer(n), false) = (&t.what, t.toggle) {
                        if !on.contains(n) && !names.contains(n) {
                            names.push(n.clone());
                        }
                    }
                }
            }
            if names.len() == before {
                return (chain, names);
            }
            for n in &names[before..] {
                chain = self.with_layer(chain, n);
            }
        }
    }

    /// R4: a confirmed melee combat state leaves [melee] ahead of [aim].
    /// Do not put aim_throw on the active chain; all other held layers are unchanged.
    pub fn with_combat_held_layers(&self, chain: Vec<usize>, on: &[String], held: &[u16], combat: bool) -> (Vec<usize>, Vec<String>) {
        if !combat {
            return self.with_held_layers(chain, on, held);
        }
        let mut skip = on.to_vec();
        skip.push(String::from("aim_throw"));
        self.with_held_layers(chain, &skip, held)
    }

    /// The mouse button of `down` (held for the game now) that `key` would let go of by opening
    /// [talk], whose clicks are the replies. Only that layer: the radio menu's Mouse2 is meant to
    /// take over a button that is already held.
    pub fn talk_takes(&self, chain: &[usize], key: u16, down: &[u16]) -> Option<u16> {
        let opens = self.lookup(chain, key)?.iter().any(|t| !t.toggle && matches!(&t.what, What::Layer(n) if n == "talk"));
        down.iter().copied().find(|&c| opens && c != key && is_mouse_button(c) && self.binds_in("talk", c))
    }

    /// `chain` with the [wheel] section in front (used while a key holds the pad's LB, the weapon
    /// wheel button), if the file has one.
    pub fn with_wheel(&self, mut chain: Vec<usize>) -> Vec<usize> {
        if let Some(i) = self.index("wheel") {
            chain.retain(|&c| c != i);
            chain.insert(0, i);
        }
        chain
    }

    /// R7 opt-in: a native accurate-aim alias explicitly toggled in [aim].
    /// Older INIs (and a remapped hold-to-aim configuration) keep legacy behavior.
    pub fn fine_aim_toggle_alias(&self) -> Option<u16> {
        let alias = self.keybind.iter().find(|(action, _)| action == "ACCURATE_AIM")?.1;
        self.sections[self.index("aim")?].binds.iter()
            .any(|(_, targets)| targets.iter().any(|t| t.toggle
                && matches!(t.what, What::Key(k) if k == alias)))
            .then_some(alias)
    }

    /// Reset just the scoped native toggle, never unrelated toggles such as radio.
    pub fn clear_native_toggle(toggled: &mut Vec<(u16, Vec<Target>)>, alias: u16) -> bool {
        let mut removed = false;
        toggled.retain_mut(|(_, ts)| {
            ts.retain(|t| {
                let remove = t.toggle && matches!(t.what, What::Key(k) if k == alias);
                removed |= remove;
                !remove
            });
            !ts.is_empty()
        });
        removed
    }

    /// Physical throw key and its existing native ATTACK alias, not a new action.
    pub fn release_throw_binding(&self) -> Option<(u16, u16)> {
        let alias = self.keybind.iter().find(|(a, _)| a == "ATTACK")?.1;
        self.sections[self.index("carried_aim")?].binds.iter().find_map(|(key, targets)| {
            targets.iter().any(|t| !t.tap && !t.toggle && !t.hold && !t.short
                && matches!(t.what, What::Key(c) if c == alias)).then_some((*key, alias))
        })
    }

    /// R26 cancellation is a native action isolated from the crouch key.
    pub fn isolated_throw_cancel(&self) -> Option<(u16, u16)> {
        let alias = self.keybind.iter().find(|(a, _)| a == "THROW_CANCEL")?.1;
        self.sections[self.index("r26_throw_cancel")?].binds.iter().find_map(|(key, targets)| {
            (targets.len() == 1 && matches!(targets[0].what, What::Key(c) if c == alias)
                && !targets[0].tap && !targets[0].short && !targets[0].hold && !targets[0].toggle
                && !self.keybind.iter().any(|(a, c)| *c == alias && a != "THROW_CANCEL"))
                .then_some((*key, alias))
        })
    }

    /// Whether the file has a section `name`.
    pub fn has_section(&self, name: &str) -> bool {
        self.index(name).is_some()
    }

    /// The menu alias for its native extra option (Tab -> Y in the default bindings).
    pub fn menu_extra_alias(&self) -> Option<u16> {
        let (_, native) = self.keybind.iter().find(|(action, _)| action == "GAME_MENU_EXTRA_OPTION")?;
        self.sections[self.index("menu")?].binds.iter().find_map(|(key, targets)| {
            (targets.len() == 1 && !targets[0].tap && !targets[0].toggle
                && matches!(targets[0].what, What::Key(target) if target == *native)).then_some(*key)
        })
    }

    /// Whether the section `name` binds `key` itself.
    pub fn binds_in(&self, name: &str, key: u16) -> bool {
        self.index(name).is_some_and(|i| self.sections[i].binds.iter().any(|(c, _)| *c == key))
    }

    /// `chain` with the section `name` in front (a `layer:` that is on), if the file has one.
    pub fn with_layer(&self, mut chain: Vec<usize>, name: &str) -> Vec<usize> {
        if let Some(i) = self.index(name) {
            chain.retain(|&c| c != i);
            chain.insert(0, i);
        }
        chain
    }

    /// Whether `targets` hold the pad's LB (the weapon wheel button) while the key is down.
    pub fn holds_wheel(targets: &[Target]) -> bool {
        targets.iter().any(|t| {
            !t.tap
                && !t.short
                && match &t.what {
                    What::Pad(p) => *p == Pad::Button(0x2),
                    What::Key(_) | What::Layer(_) | What::Level(_) | What::Weapon(_) => false,
                    What::Action(n, _, _) => n == "OPEN_WHEEL_MENU",
                }
        })
    }

    /// What `key` does with the sections in `chain` (None: no section names it).
    pub fn lookup<'a>(&'a self, chain: &[usize], key: u16) -> Option<&'a [Target]> {
        self.lookup_with_source(chain, key).map(|(_, targets)| targets)
    }

    pub fn lookup_with_source(&self, chain: &[usize], key: u16) -> Option<(&str, &[Target])> {
        for &i in chain {
            if let Some((_, t)) = self.sections[i].binds.iter().find(|(c, _)| *c == key) {
                return Some((&self.sections[i].name, t));
            }
        }
        None
    }

    /// When a passenger has the stock inherited vehicle wheel, borrow the
    /// native zoom keys for the binoculars. Preserve explicit unbinds, user
    /// overrides and all other wheel targets. Do not send the scope's extra tap.
    pub fn binocular_keys(&self, chain: &[usize]) -> Option<[u16; 2]> {
        let direction = |wheel, inherited: &str, zoom: &str| {
            if self.binds_in("passenger", wheel) {
                return None;
            }
            let [target] = self.lookup(chain, wheel)? else { return None };
            if target.tap || target.toggle || !matches!(&target.what, What::Action(a, _, v) if a == inherited && *v == 1.0) {
                return None;
            }
            let (_, key) = self.keybind.iter().find(|(a, _)| a == zoom)?;
            // Only reuse spare keys dedicated to zoom. A shared key would also
            // trigger its other native actions each time the wheel turns.
            ((0x7C..=0x87).contains(key) && self.keybind.iter().all(|(a, k)| k != key || a.starts_with("SNIPER_ZOOM_"))).then_some(*key)
        };
        let up = direction(WHEEL_UP, "VEH_SELECT_PREV_WEAPON", "SNIPER_ZOOM_IN_SECONDARY")?;
        let down = direction(WHEEL_DOWN, "VEH_SELECT_NEXT_WEAPON", "SNIPER_ZOOM_OUT_SECONDARY")?;
        (up != down).then_some([up, down])
    }

    /// Map panning follows the resolved on-foot layout, including groups and
    /// inherited bindings. Leave mouse gestures and explicit map actions alone.
    pub fn map_pan_keys(&self) -> [Option<u16>; 4] {
        let map = self.index("map");
        self.walk_keys_where(|key| map.is_some_and(|i| self.lookup(&[i], key).is_some_and(|targets| !targets.is_empty())))
    }

    pub(crate) fn native_is(&self, action: &str, vk: u16) -> bool {
        self.keybind.iter().find(|(a, _)| a == action).is_some_and(|&(_, k)| k == vk)
    }

    /// The on-foot walk keys (up, down, left, right), from the resolved [foot] layout.
    pub fn walk_keys(&self) -> [Option<u16>; 4] {
        self.walk_keys_where(|_| false)
    }

    pub(crate) fn keypad_keys(&self) -> [Option<u16>; 4] {
        let walk = self.walk_keys();
        core::array::from_fn(|direction| self.keypad_keys[direction].or(walk[direction]))
    }

    fn walk_keys_where(&self, skip: impl Fn(u16) -> bool) -> [Option<u16>; 4] {
        self.walk_keys_matching(skip, |_| true)
    }

    fn walk_direction(target: &Target) -> Option<usize> {
        let What::Action(name, _, value) = &target.what else { return None };
        Some(match name.as_str() {
            "MOVE_UP_ONLY" => 0,
            "MOVE_DOWN_ONLY" => 1,
            "MOVE_LEFT_ONLY" => 2,
            "MOVE_RIGHT_ONLY" => 3,
            "MOVE_UD" if *value != 0.0 => usize::from(*value > 0.0),
            "MOVE_LR" if *value != 0.0 => 2 + usize::from(*value > 0.0),
            _ => return None,
        })
    }

    fn walk_keys_matching(&self, skip: impl Fn(u16) -> bool, accept: impl Fn(&Target) -> bool) -> [Option<u16>; 4] {
        let foot = self.chain("foot", false);
        let mut keys = [None; 4];
        for key in self.keys() {
            if is_mouse_button(key) || key >= WHEEL_UP || skip(key) {
                continue;
            }
            for target in self.lookup(&foot, key).unwrap_or_default() {
                if let Some(direction) = Self::walk_direction(target).filter(|_| accept(target)) {
                    keys[direction].get_or_insert(key);
                }
            }
        }
        keys
    }

    // Later duplicates of a native action aren't installed by the game.
    pub(crate) fn secondary_tab_right(&self, code: u16) -> Option<bool> {
        self.keybind.iter().find_map(|(name, key)| {
            if *key != code { return None; }
            let right = match name.as_str() {
                "GAME_MENU_TAB_LEFT_SECONDARY" => false,
                "GAME_MENU_TAB_RIGHT_SECONDARY" => true,
                _ => return None,
            };
            (self.keybind.iter().find(|(n, _)| n == name)?.1 == code).then_some(right)
        })
    }

    /// Studio reads only MOVE_UD / MOVE_LR, even if opened from a vehicle.
    /// Resolve the effective walking layout once before assigning action ids.
    /// Never import the rest of a walking group into the editor.
    pub(crate) fn prepare_studio_pan(&mut self) {
        let keys = self.walk_keys_matching(
            |k| self.binds_in("photo", k) || self.secondary_tab_right(k).is_some(),
            |t| !t.tap && !t.short && !t.hold && !t.toggle
                && matches!(&t.what, What::Action(_, _, v) if v.is_finite() && *v != 0.0),
        );
        for (dir, key) in keys.into_iter().enumerate() {
            let Some(key) = key else { continue };
            // An earlier direction might have claimed the same physical key.
            if self.binds_in("photo", key) { continue; }
            let i = match self.index("photo") {
                Some(i) => i,
                None => {
                    self.sections.push(Section { name: "photo".into(), ..Section::default() });
                    self.sections.len() - 1
                }
            };
            let binds = &mut self.sections[i].binds;
            if binds.iter().flat_map(|(_, ts)| ts).any(|t| Self::walk_direction(t) == Some(dir)) {
                continue;
            }
            let axis = if dir < 2 { "MOVE_UD" } else { "MOVE_LR" };
            let sign = if dir % 2 == 0 { -1.0 } else { 1.0 };
            binds.push((key, alloc::vec![Target {
                what: What::Action(axis.into(), None, sign), tap: false, short: false,
                hold: false, window: (0, 0), toggle: false,
            }]));
        }
    }

    /// Which ATM amount actions the controls move to [`Config::atm_amount_keys`] on the amount
    /// screen: those still on their stock D-pad keys (Left / Right) in [native]. A player's own
    /// binding is left alone.
    pub fn atm_amount_moves(&self) -> [bool; 2] {
        let first = |action: &str| self.keybind.iter().find(|(a, _)| a == action).map(|&(_, k)| k);
        [("GAME_MENU_DECREASE_AMOUNT", 0x25), ("GAME_MENU_INCREASE_AMOUNT", 0x27)].map(|(a, stock)| first(a) == Some(stock))
    }

    /// The ATM amount screen's decrease / increase keys: walk left / right (A / D in the stock
    /// layout), so a remapped layout (Q / D on AZERTY) steps the amount with its own keys.
    pub fn atm_amount_keys(&self) -> [u16; 2] {
        let [_, _, left, right] = self.walk_keys();
        [left.unwrap_or(0x41), right.unwrap_or(0x44)]
    }

    /// The shop's previous-tab key: the key [menu] sends the native previous tab (F13) for,
    /// Q in the stock file. The shop runs on foot, where [menu] isn't looked at.
    pub fn shop_prev_tab_key(&self) -> u16 {
        const PREV_TAB: u16 = 0x7C;
        let Some(menu) = self.index("menu") else { return 0x51 };
        self.keys()
            .into_iter()
            .filter(|&key| !is_mouse_button(key) && key < WHEEL_UP && key != PREV_TAB)
            .find(|&key| {
                self.lookup(&[menu], key)
                    .is_some_and(|targets| targets.iter().any(|t| matches!(t.what, What::Key(PREV_TAB))))
            })
            .unwrap_or(0x51)
    }

    /// Read this step's routed outputs. A physical key alone doesn't tell us if a tap, hold,
    /// toggle or alias is actually down. Mouse buttons and internal key slots reach the game
    /// through its keyboard queue, while physical keyboard keys also work directly.
    pub fn vehicle_aim_active(
        held: &[u16],
        queued: &[u16],
        values: &alloc::collections::BTreeMap<usize, f32>,
        native: impl Fn(usize) -> Option<u16>,
        active: impl Fn(usize) -> bool,
    ) -> bool {
        if held.is_empty() && queued.is_empty() && values.is_empty() {
            return false;
        }
        // VEH_AIM / ATTACK, PASSENGER, FLY_ATTACK, PLANE, DRAFT, BOAT and CAR.
        // VEH_FLY_ATTACK_CAMERA only switches views.
        const VEHICLE_AIM_ACTIONS: [usize; 13] = [
            0x0a2, 0x0a3, 0x0ba, 0x0bb, 0x0e6, 0x0e7, 0x0e8, 0x10f, 0x110, 0x119, 0x11a, 0x127, 0x128,
        ];
        VEHICLE_AIM_ACTIONS.into_iter().any(|id| {
            let routed = values.get(&id).is_some_and(|v| v.is_finite() && *v != 0.0)
                || native(id).is_some_and(|key| {
                    queued.contains(&key) || (key < WHEEL_UP && !is_mouse_button(key)
                        && !(0x7c..=0x87).contains(&key) && held.contains(&key))
                });
            // A shared group can send passenger aim on the driver's brake.
            routed && active(id)
        })
    }

    /// Every key named anywhere (the keys worth polling).
    pub fn keys(&self) -> Vec<u16> {
        let mut v: Vec<u16> = self.sections.iter().flat_map(|s| s.binds.iter().map(|(c, _)| *c)).collect();
        if let Some(a) = self.aim_key {
            v.push(a);
        }
        if let Some(l) = self.plane_look_key {
            v.push(l);
        }
        if let Some(p) = self.pressure_key {
            v.push(p);
        }
        v.extend(self.mouse.arcade_fire_key);
        v.extend(self.keybind.iter().map(|(_, c)| *c));
        v.sort_unstable();
        v.dedup();
        v
    }

    /// Fills in action indexes with `find` (name -> index); returns the names it could not find.
    pub fn resolve(&mut self, find: impl Fn(&str) -> Option<usize>) -> Vec<String> {
        let mut missing = Vec::new();
        for s in &mut self.sections {
            for (_, targets) in &mut s.binds {
                for t in targets {
                    if let What::Action(name, id, _) = &mut t.what {
                        *id = find(name);
                        if id.is_none() && !missing.contains(name) {
                            missing.push(name.clone());
                        }
                    }
                }
            }
        }
        missing
    }

    pub fn uses_pad(&self) -> bool {
        self.sections
            .iter()
            .any(|s| s.binds.iter().any(|(_, t)| t.iter().any(|t| matches!(t.what, What::Pad(_)))))
    }

    pub fn summary(&self) -> String {
        let mut s = String::new();
        for sec in &self.sections {
            let _ = core::fmt::Write::write_fmt(
                &mut s,
                format_args!(
                    "[{}{}] {} keys; ",
                    sec.name,
                    sec.parent.as_deref().map(|p| alloc::format!(" : {p}")).unwrap_or_default(),
                    sec.binds.len()
                ),
            );
        }
        s.trim_end_matches("; ").to_string()
    }
}

