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
const ACTION_TABLE: &str = include_str!("../../../data/actions.tsv");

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

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[options]
aim_key = Mouse2
tap_ms = 90
kind.9 = boat

[foot]
W = @LS_UP
Space = JUMP, DIVE_ASCEND
H = tap:OPEN_WHEEL_MENU
LShift =
Q = pad:RB

[groups]
@LS_UP = MOVE_UD*-1 MOVE_UP_ONLY

[common]
Esc = FRONTEND_PAUSE
LShift = SPRINT

[vehicle]
W = VEH_ACCELERATE

[car : vehicle]
Space = VEH_HANDBRAKE

[aim : -]
WheelUp = SNIPER_ZOOM_IN_SECONDARY
"#;

    #[test]
    fn plane_steering_leaves_native_yaw_and_keyboard_roll_in_place() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert!(!cfg.mouse.plane_steer);
        assert_eq!(cfg.plane_look_key, Some(4));
        for (side, letter, num) in [("LEFT", b'A', 0x64), ("RIGHT", b'D', 0x66)] {
            for prefix in ["VEH_FLY", "VEH_PLANE"] {
                let yaw = alloc::format!("{prefix}_YAW_{side}");
                assert!(cfg.keybind.iter().any(|(name, key)| name == &yaw && *key == letter as u16));
            }
            for state in ["plane", "heli"] {
                let chain = cfg.chain(state, false);
                let bindings = cfg.lookup(&chain, num).unwrap();
                assert!(bindings.iter().any(|t| matches!(&t.what, What::Action(name, _, _) if name == "VEH_FLY_ROLL_LR")));
                assert!(cfg.lookup(&chain, letter as u16).unwrap().is_empty());
                assert!(cfg.lookup(&chain, 4).is_none_or(|targets| targets.is_empty()));
            }
        }
        let (cfg, notes) = Config::parse("[options]\nplane_look_key = WheelDown\n");
        assert_eq!(cfg.plane_look_key, None);
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn plane_steering_options() {
        let (c, notes) = Config::parse("");
        assert!(notes.is_empty(), "{notes:?}");
        assert!(!c.mouse.plane_steer, "off unless the file says otherwise");
        assert_eq!(c.plane_look_key, None, "no key in the code");
        let (c, notes) = Config::parse("[options]
plane_look_key = Mouse3
[mouse]
plane_steer = on
plane_sensitivity = 1.5
");
        assert!(notes.is_empty(), "{notes:?}");
        assert!(c.mouse.plane_steer);
        assert_eq!(c.mouse.plane_sensitivity, 1.5);
        assert_eq!(c.plane_look_key, Some(0x04));
        assert!(c.keys().contains(&0x04), "the look key is polled");
        assert_eq!(Config::parse("[options]
plane_look_key =
").0.plane_look_key, None);
        assert_eq!(Config::parse("[mouse]
plane_sensitivity = 0
").1.len(), 1);
    }

    #[test]
    fn compact_meter_is_opt_in_and_only_changes_presentation() {
        for text in [include_str!("../../../config/truekeys.ini"), "[options]\npressure_key = F8\npressure_counts = 750\npressure_note = off\n"] {
            let (normal, notes) = Config::parse(text);
            assert!(notes.is_empty() && !normal.pressure_meter_compact);
            let (small, notes) = Config::parse(&alloc::format!("{text}\n[options]\npressure_meter_compact = ON\n"));
            assert!(notes.is_empty() && small.pressure_meter_compact, "{notes:?}");
            assert_eq!(normal.keys(), small.keys());
            assert_eq!(normal.keybind, small.keybind);
            assert_eq!(normal.pressure_key, small.pressure_key);
            assert_eq!(normal.pressure_counts, small.pressure_counts);
            assert_eq!(normal.pressure_note, small.pressure_note);
            assert_eq!(normal.pressure_actions, small.pressure_actions);
        }
        let (off, notes) = Config::parse("[options]\npressure_meter_compact = off\n");
        assert!(!off.pressure_meter_compact && notes.is_empty());
        let (bad, notes) = Config::parse("[options]\npressure_meter_compact = maybe\n");
        assert!(!bad.pressure_meter_compact && notes.len() == 1);
    }

    #[test]
    fn pressure_options() {
        let (c, notes) = Config::parse("[options]\nthrottle_reset_ms = 2000\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.pressure_key, Some(0xA4), "LAlt unless the file says otherwise");
        assert!(c.keys().contains(&0xA4));
        let (c, notes) = Config::parse("[options]\npressure_key = RAlt\npressure_counts = 800\npressure_actions = INPUT_SCRIPT_RT, script_lt\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.pressure_key, Some(0xA5));
        assert_eq!(c.pressure_counts, 800.0);
        assert_eq!(c.pressure_actions, ["SCRIPT_RT", "SCRIPT_LT"]);
        assert!(c.pressure_note, "on unless the file says otherwise");
        assert!(!Config::parse("[options]\npressure_note = off\n").0.pressure_note);
        assert!(!c.vodka, "off unless the installer's VODKA option set it");
        assert!(Config::parse("[options]\nvodka = on\n").0.vodka);
        assert_eq!(Config::parse("[options]\noverlay_key = F6\n").0.overlay_key, Some(0x75));
        assert_eq!(Config::parse("[options]\noverlay_key =\n").0.overlay_key, None);
        let (c, _) = Config::parse("[options]\npressure_key =\n");
        assert_eq!(c.pressure_key, None);
        let (_, notes) = Config::parse("[options]\npressure_counts = 0\n");
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn parses_sections_groups_and_options() {
        let (c, notes) = Config::parse(SAMPLE);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.aim_key, Some(0x02));
        assert_eq!(c.tap_ms, 90);
        assert_eq!(c.kind_section(9), Some("boat"));
        let foot = c.chain("foot", false);
        let w = c.lookup(&foot, key_code("W").unwrap()).unwrap();
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].what, What::Action("MOVE_UD".into(), None, -1.0));
        assert!(c.lookup(&foot, key_code("H").unwrap()).unwrap()[0].tap);
        // Empty binding stops the lookup: LShift does nothing on foot although [common] binds it.
        assert_eq!(c.lookup(&foot, 0xA0), Some(&[][..]));
        assert_eq!(c.lookup(&foot, 0x1B).unwrap()[0].what, What::Action("FRONTEND_PAUSE".into(), None, 1.0));
        assert_eq!(c.lookup(&foot, key_code("Q").unwrap()).unwrap()[0].what, What::Pad(Pad::Button(3)));
        assert!(c.uses_pad());
    }

    #[test]
    fn map_pan_uses_foot_directions_only() {
        let (stock, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(stock.map_pan_keys(), [87, 83, 65, 68].map(Some));

        let text = "[groups]\n@UP = MOVE_UD*-1 MOVE_UP_ONLY\n[common]\nS = MOVE_DOWN_ONLY\n[foot]\nZ = @UP\nQ = MOVE_LR*-1\nD = MOVE_RIGHT_ONLY\n[car]\nA = MOVE_LEFT_ONLY\n[menu : -]\nQ = key:F13\n[map : -]\nD =\n";
        let (custom, notes) = Config::parse(text);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(custom.map_pan_keys(), [90, 83, 81, 68].map(Some));
        let (reserved, _) = Config::parse(&alloc::format!("{text}Q = key:F13\n"));
        assert_eq!(reserved.map_pan_keys(), [Some(90), Some(83), None, Some(68)]);
    }

    #[test]
    fn keypad_follows_walking_with_per_direction_overrides() {
        let (stock, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert_eq!(stock.keypad_keys(), [Some(0x57), Some(0x53), Some(0x41), Some(0x44)]);

        let (remapped, notes) = Config::parse("[options]\nkeypad_up = Num8\nkeypad_down = auto\nkeypad_right = Mouse2\n[foot]\nZ = MOVE_UP_ONLY\nS = MOVE_DOWN_ONLY\nQ = MOVE_LEFT_ONLY\nD = MOVE_RIGHT_ONLY\n");
        assert_eq!(remapped.keypad_keys(), [Some(0x68), Some(0x53), Some(0x51), Some(0x44)]);
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(notes[0].contains("keypad_right"));
    }

    #[test]
    fn pengvin_yz_only_changes_two_prompt_labels() {
        for (value, pengvin, enabled) in [("on", true, true), ("off", true, false), ("on", false, false), ("bad", true, false)] {
            let text = alloc::format!("[options]\npressure_key = Y\noverlay_key = Z\npengvin_swap_yz_prompts = {value}\n");
            let (cfg, notes) = Config::parse_for_host(&text, pengvin);
            assert_eq!(notes.len(), usize::from(value == "bad"));
            assert_eq!(cfg.pressure_key, Some(0x59));
            assert_eq!(cfg.overlay_key, Some(0x5A));
            assert_eq!(cfg.prompt_label(cfg.pressure_key).as_deref(), Some(if enabled { "Z" } else { "Y" }));
            assert_eq!(cfg.prompt_label(cfg.overlay_key).as_deref(), Some(if enabled { "Y" } else { "Z" }));
            for key in 0..=WHEEL_DOWN {
                assert_eq!(cfg.prompt_key(key) != key, enabled && matches!(key, 0x59 | 0x5A));
                assert_eq!(cfg.prompt_key(cfg.prompt_key(key)), key);
            }
        }
    }

    #[test]
    fn shop_and_atm_keys_follow_the_layout() {
        let (stock, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert_eq!(stock.atm_amount_keys(), [0x41, 0x44]);
        assert_eq!(stock.shop_prev_tab_key(), 0x51);
        assert_eq!(stock.atm_amount_moves(), [true, true]);

        // AZERTY: walk on Z Q S D, previous tab moved to A.
        let text = "[foot]\nZ = MOVE_UP_ONLY\nQ = MOVE_LR*-1\nS = MOVE_DOWN_ONLY\nD = MOVE_LR\n[menu : -]\nA = key:F13\n";
        let (azerty, notes) = Config::parse(text);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(azerty.atm_amount_keys(), [0x51, 0x44]);
        assert_eq!(azerty.shop_prev_tab_key(), 0x41);

        // Nothing walks left/right and no previous-tab alias: the stock keys.
        let (bare, _) = Config::parse("[foot]\nZ = MOVE_UP_ONLY\n[menu : -]\nMouse2 = key:F13\n");
        assert_eq!(bare.atm_amount_keys(), [0x41, 0x44]);
        assert_eq!(bare.shop_prev_tab_key(), 0x51);

        // The player's own amount keys stay theirs: only the one still on its D-pad key moves.
        let (own, _) = Config::parse("[native]\nPageUp = GAME_MENU_DECREASE_AMOUNT\nRight = GAME_MENU_INCREASE_AMOUNT\n");
        assert_eq!(own.atm_amount_moves(), [false, true]);
    }

    #[test]
    fn space_is_the_stock_accept_key() {
        let (stock, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        for action in ["FRONTEND_ACCEPT", "GAME_MENU_ACCEPT", "FRONTEND_RDOWN", "MAP_MENU_ACCEPT", "FEED_MESSAGE_ACCEPT",
            "PHONE_NOTIFICATION_ACCEPT", "SKIP_CUTSCENE"]
        {
            let keys: Vec<u16> = stock.keybind.iter().filter(|(a, _)| a == action).map(|&(_, k)| k).collect();
            assert_eq!(keys, [0x20], "{action}");
        }
        // [menu]: Enter and the left button press the native Space.
        let menu = stock.chain("menu", false);
        for key in [0x0D, 0x01] {
            assert!(stock.lookup(&menu, key).is_some_and(|t| t.iter().any(|t| t.what == What::Key(0x20))), "{key:#x}");
        }
    }

    #[test]
    fn chain_falls_back_and_overlays_aim() {
        let (c, _) = Config::parse(SAMPLE);
        let names = |v: Vec<usize>| v.into_iter().map(|i| c.sections[i].name.clone()).collect::<Vec<_>>();
        assert_eq!(names(c.chain("car", false)), ["car", "vehicle", "common"]);
        assert_eq!(names(c.chain("heli", false)), ["vehicle", "common"]);
        assert_eq!(names(c.chain("foot", true)), ["aim", "foot", "common"]);
        assert_eq!(names(c.chain("car", true)), ["car", "vehicle", "common"]);
        assert_eq!(names(c.chain("menu", false)), Vec::<String>::new());
        let car = c.chain("car", false);
        assert_eq!(c.lookup(&car, 0x1B).unwrap()[0].what, What::Action("FRONTEND_PAUSE".into(), None, 1.0));
    }

    #[test]
    fn notes_bad_lines_and_keeps_the_rest() {
        let (c, notes) = Config::parse("[foot]\nW = MOVE_UD*x\nNotAKey = JUMP\nSpace = JUMP @nope\n");
        assert_eq!(notes.len(), 3, "{notes:?}");
        let foot = c.chain("foot", false);
        assert_eq!(c.lookup(&foot, 0x20).unwrap().len(), 1);
    }

    #[test]
    fn diagnostic_keys_follow_the_ini() {
        let (old, notes) = Config::parse("");
        assert!(notes.is_empty());
        assert_eq!(old.diagnostic_dump_key, key_code("F11"));
        assert_eq!(old.diagnostic_record_key, key_code("F8"));
        let (c, notes) = Config::parse("[options]\ndiagnostic_dump_key = End\ndiagnostic_record_key = Home\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.diagnostic_dump_key, key_code("End"));
        assert_eq!(c.diagnostic_record_key, key_code("Home"));
        let (custom, notes) = Config::parse("[options]\ndiagnostic_dump_key = I\ndiagnostic_record_key =\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(custom.diagnostic_dump_key, key_code("I"));
        assert_eq!(custom.diagnostic_record_key, None);
        let (_, notes) = Config::parse("[options]\ndiagnostic_dump_key = WheelUp\ndiagnostic_record_key = Mouse1\n");
        assert_eq!(notes.len(), 2, "{notes:?}");
    }

    #[test]
    fn rc2_vise_overlay_key_has_no_gameplay_route() {
        let source = include_str!("../../../config/truekeys-swingers-rc2.ini");
        let (c, notes) = Config::parse(source);
        assert!(notes.is_empty(), "{notes:?}");
        let f4 = key_code("F4").unwrap();
        let aim = key_code("NumDecimal").unwrap();
        assert_eq!(c.overlay_key, Some(f4));
        assert!(c.keybind.iter().any(|(a,k)| a == "AIM" && *k == aim));
        assert!(!c.keybind.iter().any(|(_,k)| *k == f4));
        assert!(!c.sections.iter().any(|s| s.binds.iter().any(|(k,targets)| *k == f4 ||
            targets.iter().any(|t| matches!(t.what, What::Key(v) if v == f4)))));
        for key in ["F2", "F3", "F7"] {
            assert!(!c.keys().contains(&key_code(key).unwrap()));
        }
        assert_eq!(Config::parse("[options]\noverlay_key =\n").0.overlay_key, None);
        assert_eq!(Config::parse("[options]\noverlay_key = F6\n").0.overlay_key, key_code("F6"));
        assert!(!Config::parse("[options]\noverlay_key = WheelUp\n").1.is_empty());
    }

    #[test]
    fn timed_taps_parse() {
        let (c, notes) = Config::parse("[car]\nPeriod = tap(0-700):JUMP tap(450-570):DIVE tap:JUMP\n");
        assert!(notes.is_empty(), "{notes:?}");
        let t = c.lookup(&c.chain("car", false), key_code("Period").unwrap()).unwrap();
        assert_eq!((t[0].tap, t[0].window, &t[0].what), (true, (0, 700), &What::Action("JUMP".into(), None, 1.0)));
        assert_eq!((t[1].tap, t[1].window), (true, (450, 570)));
        assert_eq!((t[2].tap, t[2].window), (true, (0, 0)));
        let (_, notes) = Config::parse("[car]\nPeriod = tap(500-400):JUMP tap(x-1):JUMP tap(1-2:JUMP\n");
        assert_eq!(notes.len(), 3, "{notes:?}"); // one note per bad word
    }

    #[test]
    fn level_parses() {
        let (c, notes) = Config::parse("[car]\nW = VEH_ACCELERATE*level layer:throttle\n[throttle : -]\nWheelUp = level:+0.05\nWheelDown = level:-0.05\n");
        assert!(notes.is_empty(), "{notes:?}");
        let w = c.lookup(&c.chain("car", false), key_code("W").unwrap()).unwrap();
        assert_eq!(w[0].what, What::Action("VEH_ACCELERATE".into(), None, LEVEL));
        let chain = c.with_layer(c.chain("car", false), "throttle");
        let down = c.lookup(&chain, WHEEL_DOWN).unwrap();
        assert_eq!(down[0].what, What::Level(-0.05));
        let (_, notes) = Config::parse("[car]\nW = level:0 level:x level:+2\n");
        assert_eq!(notes.len(), 3, "{notes:?}");
    }

    #[test]
    fn talk_leaves_a_mouse_button_held_before_it() {
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let key = |n: &str| key_code(n).unwrap();
        let (e, rmb) = (key("E"), key("Mouse2"));
        // In a taxi: right mouse button (the driver's options), then E (skip the ride) (#43).
        for state in ["passenger", "car"] {
            let chain = c.chain(state, false);
            assert_eq!(c.talk_takes(&chain, e, &[rmb]), Some(rmb));
            // E first: the clicks after it are the replies.
            assert_eq!(c.talk_takes(&chain, e, &[]), None);
            assert_eq!(c.talk_takes(&chain, key("W"), &[rmb]), None);
            assert_eq!(c.with_held_layers(chain, &[], &[e]).1, ["talk"]);
        }
        // G talks to the driver there, as on foot; H is the negative reply.
        for (k, action) in [("G", "INTERACT_LOCKON_POS"), ("H", "INTERACT_LOCKON_NEG")] {
            let targets = c.lookup(&c.chain("passenger", false), key(k)).unwrap();
            assert!(targets.iter().any(|t| matches!(&t.what, What::Action(n, ..) if n == action)), "{k}");
        }
        // On foot: the radio menu still takes the aim button over, and E has no layer.
        let foot = c.chain("foot", true);
        assert_eq!(c.talk_takes(&foot, key("Left"), &[rmb]), None);
        assert_eq!(c.talk_takes(&foot, e, &[rmb]), None);
    }

    #[test]
    fn foot_radio_rail_with_the_aim_key_held() {
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let key = |n: &str| key_code(n).unwrap();
        let what = |chain: &[usize], n: &str| -> Vec<What> {
            c.lookup(chain, key(n)).unwrap_or_default().iter().map(|t| t.what.clone()).collect()
        };
        // Right click on foot is the aim key too; whichever order the keys come in.
        for held in [[key("Left"), key("Mouse2")], [key("Mouse2"), key("Left")]] {
            let (chain, names) = c.with_held_layers(c.chain("foot", true), &[], &held);
            assert_eq!(names, ["radio", "radio_tabs"]);
            assert!(what(&chain, "Left").contains(&What::Key(key("F15"))));
            assert!(matches!(&what(&chain, "WheelUp")[0], What::Action(n, ..) if n == "HUD_QUICK_SELECT_STICK_UP"));
        }
        // Without it: the stations. Aiming alone: X switches shoulder and the wheel zooms.
        let (chain, names) = c.with_held_layers(c.chain("foot", false), &[], &[key("Left")]);
        assert_eq!(names, ["radio"]);
        assert!(matches!(&what(&chain, "WheelUp")[0], What::Action(n, ..) if n == "HUD_QUICK_SELECT_AUDIO_SELECTION_PREV"));
        let (chain, names) = c.with_held_layers(c.chain("foot", true), &[], &[key("Mouse2")]);
        assert!(names.is_empty());
        assert_eq!(what(&chain, "X"), [What::Key(key("F16"))]);
        let shoulder: Vec<u16> = c.keybind.iter().filter(|(a, _)| a == "SWITCH_SHOULDER").map(|&(_, k)| k).collect();
        assert_eq!(shoulder, [key("F16")]);
        // The zoom only takes a native key: the wheel presses it, and no other key has it (#22).
        for (wheel, spare, action) in [("WheelUp", "F17", "SNIPER_ZOOM_IN_SECONDARY"), ("WheelDown", "F18", "SNIPER_ZOOM_OUT_SECONDARY")] {
            assert_eq!(what(&chain, wheel)[0], What::Key(key(spare)));
            let on: Vec<u16> = c.keybind.iter().filter(|(a, _)| a == action).map(|&(_, k)| k).collect();
            assert_eq!(on, [key(spare)]);
        }
        // Aim down the sight: its own native key, pressed by V and the wheel up while aiming; Shift
        // is sprint only, so sprint starts while aiming. V's camera view is a spare key, so V while
        // aiming doesn't switch the camera too.
        let on = |action: &str| -> Vec<u16> { c.keybind.iter().filter(|(a, _)| a == action).map(|&(_, k)| k).collect() };
        assert_eq!(on("ACCURATE_AIM"), [key("F19")]);
        assert_eq!(on("NEXT_CAMERA"), [key("F20")]);
        assert_eq!(on("SPRINT"), [key("LShift")]);
        assert_eq!(what(&chain, "V"), [What::Key(key("F19"))]);
        let up = c.lookup(&chain, key("WheelUp")).unwrap();
        assert!(up.iter().any(|t| t.tap && t.what == What::Key(key("F19"))));
        assert_eq!(what(&chain, "LShift"), []);
        let (foot, _) = c.with_held_layers(c.chain("foot", false), &[], &[]);
        assert_eq!(what(&foot, "V"), [What::Key(key("F20"))]);
    }

    #[test]
    fn toggle_and_layer_parse() {
        let (c, notes) = Config::parse("[car]\nQ = toggle:key:F15 toggle:layer:radio\n[radio : -]\nMouse1 = JUMP\n");
        assert!(notes.is_empty(), "{notes:?}");
        let t = c.lookup(&c.chain("car", false), key_code("Q").unwrap()).unwrap();
        assert_eq!((&t[0].what, t[0].toggle, t[0].tap), (&What::Key(0x7E), true, false));
        assert_eq!((&t[1].what, t[1].toggle), (&What::Layer("radio".into()), true));
        let chain = c.with_layer(c.chain("car", false), "radio");
        assert!(c.lookup(&chain, 0x01).is_some());
        assert!(c.lookup(&c.chain("car", false), 0x01).is_none());
        let (_, notes) = Config::parse("[car]\nQ = toggle:tap:JUMP layer:\n");
        assert_eq!(notes.len(), 2, "{notes:?}");
    }

    #[test]
    fn host_pad_modes() {
        assert_eq!(Config::parse("").0.host_pad, HostPad::Auto);
        for (text, mode) in [("auto", HostPad::Auto), ("ignore", HostPad::Ignore), ("off", HostPad::Ignore), ("keep", HostPad::Keep), ("on", HostPad::Keep)] {
            let (c, notes) = Config::parse(&alloc::format!("[options]\nhost_pad = {text}\n"));
            assert!(notes.is_empty(), "{notes:?}");
            assert_eq!(c.host_pad, mode, "{text}");
        }
        let (c, notes) = Config::parse("[options]\nhost_pad = both\n");
        assert_eq!((c.host_pad, notes.len()), (HostPad::Auto, 1), "{notes:?}");
    }

    #[test]
    fn default_file_parses_cleanly() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        for state in ["foot", "car", "motorbike", "bicycle", "boat", "heli", "plane", "passenger", "menu"] {
            assert!(!c.chain(state, false).is_empty(), "{state}");
        }
    }

    #[test]
    fn dpad_holds_have_both_halves() {
        // The phone and the radar: tap and hold on one key each, natively (the holds' hidden
        // mappings follow these actions' keys in the plug-in); neither key presses an arrow, and
        // the arrows don't press them.
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let (n, z) = (key_code("N").unwrap(), key_code("Z").unwrap());
        let on = |a: &str, k: u16| c.keybind.iter().any(|(n, kk)| n == a && *kk == k);
        assert!(on("PHONE", n), "PHONE on N");
        assert!(["SELECT_RADAR_MODE", "MAINTAIN_RADAR_MODE", "REVEAL_HUD"].iter().all(|a| on(a, z)), "radar on Z");
        for state in ["foot", "car"] {
            let chain = c.chain(state, false);
            for k in ["N", "Z", "Up", "Down"] {
                let presses = c.lookup(&chain, key_code(k).unwrap()).is_some_and(|t| t.iter().any(|t| matches!(t.what, What::Key(_))));
                assert!(!presses, "{state}: {k} presses no other key");
            }
        }
        // Flying: pitch / roll on the numpad only; the arrows keep their D-pad jobs.
        for state in ["heli", "plane"] {
            let chain = c.chain(state, false);
            for k in ["Up", "Down", "Left", "Right"] {
                assert!(c.lookup(&chain, key_code(k).unwrap()).is_none(), "{state}: {k} doesn't fly");
            }
            assert!(c.lookup(&chain, key_code("Num8").unwrap()).is_some(), "{state}: Num8 pitches");
        }
    }

    #[test]
    fn g_and_h_answer_with_or_without_aiming() {
        // The safe's "retry?" prompt asks for the lock-on replies while nobody is aiming.
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        for (key, action) in [("G", "INTERACT_LOCKON_POS"), ("H", "INTERACT_LOCKON_NEG")] {
            for aiming in [false, true] {
                let t = c.lookup(&c.chain("foot", aiming), key_code(key).unwrap()).expect("bound on foot");
                assert!(t.iter().any(|t| matches!(&t.what, What::Action(n, ..) if n == action)), "{key}, aiming: {aiming}");
            }
        }
    }

    #[test]
    fn vehicle_e_talks_and_g_honks() {
        // In vehicles E locks on to a person (natively) and, held, makes the mouse buttons the
        // replies; the horn is on G. One key each: the lock-on is off the Up arrow.
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let on = |a: &str, k: &str| c.keybind.iter().any(|(n, kk)| n == a && *kk == key_code(k).unwrap());
        assert!(on("INTERACT_LOCKON_VEH", "E") && !on("INTERACT_LOCKON_VEH", "Up"));
        assert!(on("VEH_HORN", "G") && !on("VEH_HORN", "E"));
        let e = key_code("E").unwrap();
        for state in ["car", "boat", "passenger"] {
            let t = c.lookup(&c.chain(state, false), e).expect("E in a vehicle");
            assert!(t.iter().any(|t| matches!(&t.what, What::Layer(n) if n == "talk")), "{state}");
        }
        for state in ["heli", "plane"] {
            let has_talk = c.lookup(&c.chain(state, false), e).is_some_and(|t| t.iter().any(|t| matches!(&t.what, What::Layer(n) if n == "talk")));
            assert!(!has_talk, "{state}: no talk layer");
        }
        let g = key_code("G").unwrap();
        let car = c.chain("car", false);
        let confirm = c.lookup(&car, g).expect("G confirms vehicle prompts");
        assert!(confirm.iter().any(|t| t.what == What::Key(g)), "G keeps the native horn / quick ability");
        for action in ["INTERACT_LOCKON_POS", "INTERACT_POS"] {
            assert!(confirm.iter().any(|t| matches!(&t.what, What::Action(n, ..) if n == action)));
        }
        let talk = c.with_layer(car, "talk");
        let talk_g = c.lookup(&talk, g).expect("G in talk layer");
        assert_eq!(talk_g.len(), 1);
        assert_eq!(talk_g[0].what, What::Key(g));
        for k in ["Mouse1", "Mouse2"] {
            assert!(c.binds_in("talk", key_code(k).unwrap()), "{k} replies");
            assert!(c.lookup(&talk, key_code(k).unwrap()).is_some());
        }
    }

    #[test]
    fn grapple_release_is_separate_from_grab_and_other_controls() {
        let (cfg, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let bindings = |name: &str| cfg.keybind.iter().filter_map(|(n, k)| (n == name).then_some(*k)).collect::<Vec<_>>();
        let grab = bindings("MELEE_GRAPPLE");
        let release = bindings("MELEE_GRAPPLE_RELEASE");
        assert_eq!(grab, [key_code("R").unwrap()]);
        assert_eq!(release, [key_code("J").unwrap()]);
        for name in ["MELEE_GRAPPLE_HOLD_ON", "MELEE_GRAPPLE_AUTO_GRAB", "RELOAD"] {
            assert_eq!(bindings(name), grab);
        }
        assert_eq!(cfg.keybind.iter().filter(|(_, k)| *k == release[0]).count(), 1);
        // A different state (such as Photo Studio) can use the same
        // physical key. It must be free in the layers where we grapple.
        for aim in [false, true] {
            let foot = cfg.chain("foot", aim);
            assert!(cfg.lookup(&foot, release[0]).is_none());
            let melee = cfg.with_layer(foot, "melee");
            assert!(cfg.lookup(&melee, release[0]).is_none());
        }
        for section in &cfg.sections {
            for (_, targets) in &section.binds {
                assert!(!targets.iter().any(|t| matches!(t.what, What::Key(k) if k == release[0])));
                assert!(!targets.iter().any(|t| matches!(&t.what, What::Action(a, _, _) if a == "MELEE_GRAPPLE_RELEASE")));
            }
        }
    }

    #[test]
    fn r_also_melees_on_foot() {
        // Doors and objects: R presses the punches' native key F23 too (on foot and aiming, which
        // falls through to [foot]); vehicles keep R as it was.
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let r = key_code("R").unwrap();
        for aim in [false, true] {
            let t = c.lookup(&c.chain("foot", aim), r).expect("R on foot");
            assert!(t.iter().any(|t| matches!(t.what, What::Key(k) if k == key_code("F23").unwrap())));
        }
        assert!(c.lookup(&c.chain("car", false), r).is_none());
    }

    #[test]
    fn r55_context_layers_preserve_r54_and_do_not_open_radio_or_fine_aim() {
        let (old, old_notes) = Config::parse(include_str!("../../../config/truekeys-swingers-rc13.ini"));
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-swingers-1.1-rc1.ini"));
        assert!(old_notes.is_empty() && notes.is_empty(), "{old_notes:?} {notes:?}");
        assert_eq!(c.keybind, old.keybind);
        for section in &old.sections {
            let i = c.index(&section.name).expect("R54 section preserved");
            assert_eq!(alloc::format!("{:?}", c.sections[i].binds),
                alloc::format!("{:?}", section.binds), "{}", section.name);
        }
        let code = |name| key_code(name).unwrap();
        let base = c.chain("foot", true);
        let strike = c.with_layer(base.clone(), "firearm_strike");
        assert!(c.lookup(&strike, code("V")).unwrap().iter().any(|t|
            matches!(t.what, What::Key(k) if k == code("F23"))));
        for (section, cancelled, action) in [
            ("r55_activity_x", "r55_activity_x_cancelled", "CONTEXT_X"),
            ("r55_activity_navigation", "r55_activity_navigation_cancelled", "SCRIPT_PAD_LEFT"),
            ("r55_activity_right", "r55_activity_right_cancelled", "SCRIPT_PAD_RIGHT"),
            ("r55_activity_up", "r55_activity_up_cancelled", "SCRIPT_PAD_UP"),
            ("r55_activity_down", "r55_activity_down_cancelled", "SCRIPT_PAD_DOWN"),
            ("r55_activity_view", "r55_activity_view_cancelled", "SCRIPT_RS"),
            ("r55_activity_option", "r55_activity_option_cancelled", "SCRIPT_RLEFT"),
        ] {
            let key = c.keybind.iter().find(|(name, _)| name == action).unwrap().1;
            let chain = c.with_layer(base.clone(), section);
            let targets = c.lookup(&chain, key).unwrap();
            assert_eq!(targets.len(), 1);
            assert!(matches!(&targets[0].what, What::Action(n, _, v) if n == action && *v == 1.0));
            let (_, layers) = c.with_combat_held_layers(chain.clone(), &[], &[key], false);
            assert!(!layers.iter().any(|n| n == "radio"));
            assert!(c.lookup(&c.with_layer(chain, cancelled), key).unwrap().is_empty());
        }
    }

    #[test]
    fn r32_preserves_r31_and_adds_native_pair_and_armed_defense() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r32.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let (old, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r31.ini"));
        assert_eq!(c.keybind, old.keybind);
        assert_eq!(c.release_throw_binding(), old.release_throw_binding());
        for section in &old.sections {
            let i = c.index(&section.name).expect("R31 section preserved");
            assert_eq!(alloc::format!("{:?}", c.sections[i].binds), alloc::format!("{:?}", section.binds), "{}", section.name);
        }
        let code = |n| key_code(n).unwrap();
        let keys = |chain: &[usize], key: &str| c.lookup(chain, key_code(key).unwrap()).unwrap().iter()
            .map(|t| match t.what { What::Key(k) if !t.tap && !t.short => k, _ => panic!("not a native hold") }).collect::<Vec<_>>();
        let pair = c.with_layer(c.chain("foot", true), "r32_activity_triggers");
        assert_eq!(keys(&pair, "Mouse1"), alloc::vec![code("Mouse1")]);
        assert_eq!(keys(&pair, "Mouse2"), alloc::vec![code("Mouse2")]);
        let defense = c.with_layer(c.chain("foot", true), "r32_armed_defense");
        assert_eq!(keys(&defense, "Mouse2"), alloc::vec![code("Mouse2"), code("F4"), code("F11"), code("NumMul")]);
        assert_eq!(keys(&defense, "Space"), alloc::vec![code("F8"), code("Space")]);
    }

    #[test]
    fn r31_preserves_r30_and_restores_native_activity_and_carried_input() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r31.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let (old, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r30.ini"));
        assert_eq!(c.keybind, old.keybind);
        assert_eq!(c.release_throw_binding(), old.release_throw_binding());
        let removed = ["r30_carried_native", "r30_carried_throw", "r30_armed_guard",
            "r26_weapon_combat", "r26_weapon_guard", "r27_weapon_dodge", "r27_weapon_guard",
            "grapple_press_lockon", "carried_throw"];
        for section in &old.sections {
            if removed.contains(&section.name.as_str()) {
                assert!(!c.has_section(&section.name));
            } else if section.name != "carried_aim" {
                let i = c.index(&section.name).expect("protected R30 section preserved");
                assert_eq!(alloc::format!("{:?}", c.sections[i].binds), alloc::format!("{:?}", section.binds), "{}", section.name);
            }
        }
        let code = |n| key_code(n).unwrap();
        let keys = |chain: &[usize], key: &str| c.lookup(chain, key_code(key).unwrap()).unwrap()
            .iter().map(|t| match t.what { What::Key(k) if !t.tap && !t.short => k, _ => panic!("not a native hold") }).collect::<Vec<_>>();
        for aim in [false, true] {
            let chain = c.with_layer(c.chain("foot", aim), "r31_carried_native");
            assert_eq!(keys(&chain, "Mouse1"), alloc::vec![code("Mouse1")]);
            assert_eq!(keys(&chain, "Mouse2"), alloc::vec![code("Mouse2"), code("F4"), code("F11")]);
            assert!(keys(&chain, "V").is_empty());
            assert!(keys(&chain, "N").is_empty());
        }
        let fallback = c.with_layer(c.chain("foot", true), "r31_native_default");
        assert_eq!(keys(&fallback, "Mouse1"), alloc::vec![code("Mouse1")]);
        assert_eq!(keys(&fallback, "Mouse2"), alloc::vec![code("Mouse2"), code("F4"), code("F11")]);
        assert_eq!(keys(&fallback, "V"), alloc::vec![code("V")]);
        assert!(keys(&fallback, "N").is_empty());
        let activity = c.with_layer(c.chain("foot", false), "r31_activity_native");
        assert_eq!(keys(&activity, "Mouse1"), alloc::vec![code("Mouse1")]);
        let cancelled = c.with_layer(activity, "r31_activity_cancelled");
        assert!(keys(&cancelled, "Mouse1").is_empty());
    }

    #[test]
    fn r30_keeps_all_r29_bindings_and_adds_only_guard_and_native_carried_layers() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r30.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let (old, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r29.ini"));
        assert_eq!(c.keybind, old.keybind);
        assert_eq!(c.release_throw_binding(), old.release_throw_binding());
        for section in &old.sections {
            let i = c.index(&section.name).expect("R29 section preserved");
            assert_eq!(alloc::format!("{:?}", c.sections[i].binds), alloc::format!("{:?}", section.binds), "{}", section.name);
        }
        let code = |n| key_code(n).unwrap();
        let keys = |chain: &[usize], key: &str| c.lookup(chain, key_code(key).unwrap()).unwrap()
            .iter().filter_map(|t| match t.what { What::Key(k) => Some(k), _ => None }).collect::<Vec<_>>();
        let aim = c.chain("foot", true);
        for route in ["r30_carried_native", "r30_carried_throw"] {
            let chain = c.with_layer(aim.clone(), route);
            assert_eq!(keys(&chain, "Mouse2"), alloc::vec![code("F4")]);
            assert_eq!(keys(&chain, "V"), alloc::vec![code("Mouse1")]);
            assert!(keys(&chain, "N").is_empty());
            assert_eq!(keys(&chain, "Mouse1"), if route == "r30_carried_native" { alloc::vec![code("F23")] } else { alloc::vec![] });
        }
        let guard = c.with_layer(aim, "r30_armed_guard");
        assert_eq!(keys(&guard, "Mouse2"), alloc::vec![code("Mouse2"), code("F4"), code("F11"), code("NumMul")]);
        assert_eq!(keys(&guard, "Space"), alloc::vec![code("F8"), code("Space")]);
    }

    #[test]
    fn r29_restores_contextual_lt_only_for_armed_defense_and_moves_throw_cancel() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r29.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let (old, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r28.ini"));
        let code = |n| key_code(n).unwrap();
        assert!(!c.has_section("r27_drop"));
        assert!(!c.has_section("r28_ordinary_dodge"));
        assert!(c.keybind.iter().any(|(a,k)| a == "DROP_WEAPON" && *k == code("Down")));
        assert!(c.keybind.iter().any(|(a,k)| a == "ID_2AB" && *k == code("T")));
        assert!(c.keybind.iter().any(|(a,k)| a == "THROWABLE_DECREASE_THROW_SPEED" && *k == code("NumSub")));
        assert_eq!(c.release_throw_binding(), old.release_throw_binding());
        assert!(c.isolated_throw_cancel().is_none());
        let keys = |chain: &[usize], key: &str| c.lookup(chain, key_code(key).unwrap()).unwrap()
            .iter().filter_map(|t| match t.what { What::Key(k) => Some(k), _ => None }).collect::<Vec<_>>();
        let armed = c.with_layer(c.chain("foot", true), "r27_weapon_attack");
        for route in ["r28_armed_neutral", "release_throw_ready"] {
            let chain = c.with_layer(armed.clone(), route);
            let aim = keys(&chain, "Mouse2");
            assert_eq!(aim, alloc::vec![code("F11"), code("NumMul")]);
            assert_eq!(keys(&chain, "Mouse1"), alloc::vec![code("F23")]);
        }
        let defense = c.with_layer(armed.clone(), "r28_armed_defense");
        assert_eq!(keys(&defense, "Mouse2"), alloc::vec![code("Mouse2"), code("F11"), code("NumMul")]);
        assert_eq!(keys(&defense, "Space"), alloc::vec![code("F8"), code("Space")]);
        let precision = c.with_layer(armed, "release_throw_hold");
        assert_eq!(keys(&precision, "Mouse2"), alloc::vec![code("F4")]);
        assert!(keys(&precision, "Mouse1").is_empty());
        let dedicated = c.with_layer(c.chain("foot", true), "r28_dedicated");
        let dedicated = c.with_layer(dedicated, "r28_dedicated_aim");
        assert_eq!(keys(&dedicated, "Mouse2"), alloc::vec![code("F4")]);
        assert_eq!(keys(&dedicated, "Mouse1"), alloc::vec![code("Mouse1")]);
        assert_eq!(keys(&dedicated, "B"), alloc::vec![code("B")]);
        assert!(keys(&dedicated, "R").is_empty());
        assert_eq!(c.keybind.iter().filter(|(a,_)| a == "THROW_CANCEL").count(), 1);
        assert!(c.keybind.iter().any(|(a,k)| a == "THROW_CANCEL" && *k == code("B")));
        for key in ["V", "N", "X"] { assert!(c.lookup(&dedicated, code(key)).unwrap().is_empty()); }
        assert!(c.keybind.iter().any(|(a,k)| a == "RELOAD" && *k == code("B")));
        assert!(c.keybind.iter().any(|(a,k)| a == "THROWABLE_ACTION" && *k == code("X")));
        for name in ["r27_weapon_attack", "r27_weapon_lock", "r27_weapon_dodge", "r27_weapon_guard",
            "release_throw_hold", "r26_throw_recovery", "unarmed_adaptive",
            "unarmed_defense", "unarmed_native_defense", "grapple_native", "grapple_active_lockon",
            "firearm_aim", "firearm_strike", "r28_armed_neutral", "release_throw_ready", "melee_defense", "armed_melee", "dual_melee"] {
            let a = &c.sections[c.index(name).unwrap()];
            let b = &old.sections[old.index(name).unwrap()];
            assert_eq!(alloc::format!("{:?}", a.binds), alloc::format!("{:?}", b.binds), "{name}");
        }
    }

    #[test]
    fn r28_isolates_grenade_and_armed_defense_from_throwing() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r28.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let (old, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r27.ini"));
        let code = |n| key_code(n).unwrap();
        assert!(!c.has_section("r27_drop"));
        assert!(!c.has_section("r28_ordinary_dodge"));
        assert!(c.keybind.iter().any(|(a,k)| a == "DROP_WEAPON" && *k == code("Down")));
        assert!(c.keybind.iter().any(|(a,k)| a == "ID_2AB" && *k == code("T")));
        assert!(c.keybind.iter().any(|(a,k)| a == "THROWABLE_DECREASE_THROW_SPEED" && *k == code("NumSub")));
        assert_eq!(c.release_throw_binding(), old.release_throw_binding());
        assert!(c.isolated_throw_cancel().is_none());
        let keys = |chain: &[usize], key: &str| c.lookup(chain, key_code(key).unwrap()).unwrap()
            .iter().filter_map(|t| match t.what { What::Key(k) => Some(k), _ => None }).collect::<Vec<_>>();
        let armed = c.with_layer(c.chain("foot", true), "r27_weapon_attack");
        for route in ["r28_armed_neutral", "r28_armed_defense", "release_throw_ready"] {
            let chain = c.with_layer(armed.clone(), route);
            let aim = keys(&chain, "Mouse2");
            assert_eq!(aim, alloc::vec![code("F11"), code("NumMul")]);
            assert_eq!(keys(&chain, "Mouse1"), alloc::vec![code("F23")]);
        }
        let defense = c.with_layer(armed.clone(), "r28_armed_defense");
        assert_eq!(keys(&defense, "Space"), alloc::vec![code("F8"), code("Space")]);
        let precision = c.with_layer(armed, "release_throw_hold");
        assert_eq!(keys(&precision, "Mouse2"), alloc::vec![code("F4")]);
        assert!(keys(&precision, "Mouse1").is_empty());
        let dedicated = c.with_layer(c.chain("foot", true), "r28_dedicated");
        let dedicated = c.with_layer(dedicated, "r28_dedicated_aim");
        assert_eq!(keys(&dedicated, "Mouse2"), alloc::vec![code("F4")]);
        assert_eq!(keys(&dedicated, "Mouse1"), alloc::vec![code("Mouse1")]);
        assert_eq!(keys(&dedicated, "B"), alloc::vec![code("X")]);
        assert_eq!(keys(&dedicated, "R"), alloc::vec![code("NumDiv")]);
        for key in ["V", "N", "X"] { assert!(c.lookup(&dedicated, code(key)).unwrap().is_empty()); }
        assert!(c.keybind.iter().any(|(a,k)| a == "RELOAD" && *k == code("B")));
        assert!(c.keybind.iter().any(|(a,k)| a == "THROWABLE_ACTION" && *k == code("X")));
        for name in ["r27_weapon_attack", "r27_weapon_lock", "r27_weapon_dodge", "r27_weapon_guard",
            "release_throw_hold", "r26_throw_recovery", "unarmed_adaptive",
            "unarmed_defense", "unarmed_native_defense", "grapple_native", "grapple_active_lockon",
            "firearm_aim", "firearm_strike"] {
            let a = &c.sections[c.index(name).unwrap()];
            let b = &old.sections[old.index(name).unwrap()];
            assert_eq!(alloc::format!("{:?}", a.binds), alloc::format!("{:?}", b.binds), "{name}");
        }
    }

    #[test]
    fn r27_armed_routes_preserve_release_throw_and_guard_baselines() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r27.ini");
        let old = include_str!("../../../config/truekeys-custom-v1.5-candidate-r26.ini");
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let (old, _) = Config::parse(old);
        let code = |n| key_code(n).unwrap();
        assert_eq!(c.release_throw_binding(), old.release_throw_binding());
        assert!(c.isolated_throw_cancel().is_none());
        assert!(!c.keybind.iter().any(|(a, _)| a == "THROW_CANCEL"));
        assert!(c.keybind.iter().any(|(a, k)| a == "DUCK" && *k == code("C")));
        assert!(c.keybind.iter().any(|(a, k)| a == "DROP_WEAPON" && *k == code("NumSub")));
        assert!(c.keybind.iter().any(|(a, k)| a == "ID_2AB" && *k == code("T")));
        for name in ["release_throw_ready", "release_throw_hold", "r26_throw_recovery",
            "unarmed_adaptive", "unarmed_defense", "unarmed_native_defense", "grapple_native",
            "grapple_active_lockon", "firearm_aim", "firearm_strike"] {
            let current = &c.sections[c.index(name).unwrap()];
            let previous = &old.sections[old.index(name).unwrap()];
            assert_eq!(alloc::format!("{:?}", current.binds), alloc::format!("{:?}", previous.binds), "{name}");
        }
        let chain = c.with_layer(c.chain("foot", true), "r27_weapon_attack");
        for key in ["Mouse1", "N"] {
            let t = c.lookup(&chain, code(key)).unwrap();
            assert!(t[0].tap && matches!(t[0].what, What::Key(k) if k == code("F23")));
        }
        let chain = c.with_layer(chain, "r27_weapon_lock");
        let aim = c.lookup(&chain, code("Mouse2")).unwrap();
        assert!(!aim.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F4") || k == code("F11"))));
        let chain = c.with_layer(chain, "r26_throw_recovery");
        assert!(c.lookup(&chain, code("Mouse1")).unwrap().is_empty());
        let chain = c.with_layer(c.chain("foot", false), "r27_drop");
        let drop = c.lookup(&chain, code("T")).unwrap();
        assert!(drop[0].hold && matches!(drop[0].what, What::Key(k) if k == code("NumSub")));
    }

    #[test]
    fn r26_only_adds_contextual_layers_and_moves_cancel_to_an_isolated_alias() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r26.ini");
        let old = include_str!("../../../config/truekeys-custom-v1.5-candidate-r25.ini");
        let mappings = |source: &str| source.lines().map(strip_comment).map(str::trim)
            .filter(|line| !line.is_empty()).map(String::from).collect::<Vec<_>>();
        let mut current = mappings(ini);
        let start = current.iter().position(|s| s == "[r26_throw_cancel : -]").unwrap();
        current.truncate(start);
        current.retain(|s| s != "NumDiv =" && s != "C = key:C key:NumDiv");
        let cancel = current.iter().position(|s| s == "NumDiv = THROW_CANCEL").unwrap();
        current[cancel] = String::from("C = THROW_CANCEL");
        assert_eq!(current, mappings(old));
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let code = |n| key_code(n).unwrap();
        assert_eq!(c.isolated_throw_cancel(), Some((code("C"), code("NumDiv"))));
        assert!(c.keybind.iter().any(|(a, k)| a == "DUCK" && *k == code("C")));
        assert!(!c.keybind.iter().any(|(a, k)| a == "THROW_CANCEL" && *k == code("C")));
        let baseline_c = c.lookup(&c.chain("foot", false), code("C")).unwrap();
        assert!(baseline_c.iter().any(|t| matches!(t.what, What::Key(k) if k == code("C"))));
        assert!(baseline_c.iter().any(|t| matches!(t.what, What::Key(k) if k == code("NumDiv"))));
        let chain = c.with_layer(c.chain("foot", true), "r26_throw_cancel");
        let targets = c.lookup(&chain, code("C")).unwrap();
        assert_eq!(targets.len(), 1);
        assert!(matches!(targets[0].what, What::Key(k) if k == code("NumDiv")));
        let chain = c.with_layer(c.chain("foot", true), "r26_throw_recovery");
        for name in ["V", "Mouse1", "N"] {
            assert!(c.lookup(&chain, code(name)).unwrap().is_empty());
        }
        let aim = c.lookup(&chain, code("Mouse2")).unwrap();
        assert_eq!(aim.len(), 1);
        assert!(matches!(aim[0].what, What::Key(k) if k == code("F4")));
        let remap = Config::parse(&ini.replace("C = key:NumDiv", "J = key:NumDiv")).0;
        assert_eq!(remap.isolated_throw_cancel(), Some((code("J"), code("NumDiv"))));
        let old = Config::parse(old).0;
        assert!(old.isolated_throw_cancel().is_none());
    }

    #[test]
    fn r25_release_throw_preserves_baseline_and_suppresses_press_attack() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r25.ini");
        let old = include_str!("../../../config/truekeys-custom-v1.5-candidate-r24.ini");
        let mappings = |source: &str| source.lines().map(strip_comment).map(str::trim)
            .filter(|line| !line.is_empty()).map(String::from).collect::<Vec<_>>();
        let mut current = mappings(ini);
        let start = current.iter().position(|s| s == "[release_throw_ready : -]").unwrap();
        current.truncate(start);
        assert_eq!(current, mappings(old));
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let code = |n| key_code(n).unwrap();
        assert_eq!(c.release_throw_binding(), Some((code("V"), code("Mouse1"))));
        for layer in ["release_throw_ready", "release_throw_hold"] {
            let chain = c.with_layer(c.chain("foot", true), layer);
            assert!(c.lookup(&chain, code("V")).unwrap().is_empty());
            let aim = c.lookup(&chain, code("Mouse2")).unwrap();
            assert_eq!(aim.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F4"))), layer == "release_throw_hold");
            if layer == "release_throw_hold" {
                assert!(c.lookup(&chain, code("Mouse1")).unwrap().is_empty());
                assert!(c.lookup(&chain, code("N")).unwrap().is_empty());
            }
        }
        let remapped = Config::parse(&ini.replace("V = key:Mouse1", "J = key:Mouse1")).0;
        assert_eq!(remapped.release_throw_binding(), Some((code("J"), code("Mouse1"))));
    }

    #[test]
    fn r24_active_lockon_is_grapple_only_and_preserves_r22() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r24.ini");
        let old_ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r22.ini");
        let mappings = |source: &str| source.lines().map(strip_comment).map(str::trim)
            .filter(|line| !line.is_empty()).map(String::from).collect::<Vec<_>>();
        let mut current = mappings(ini);
        let start = current.iter().position(|s| s == "[grapple_active_lockon : -]").unwrap();
        current.drain(start..start+3);
        assert_eq!(current, mappings(old_ini));
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let code = |name| key_code(name).unwrap();
        let chain = c.with_layer(c.chain("foot", true), "grapple_active_lockon");
        let v = c.lookup(&chain, code("V")).unwrap();
        assert_eq!(v.len(), 3);
        for action in ["MELEE_GRAPPLE", "MELEE_GRAPPLE_HOLD_ON", "MELEE_GRAPPLE_AUTO_GRAB"] {
            assert!(v.iter().any(|t| matches!(&t.what, What::Action(a, _, v) if a == action && *v == 1.0) && !t.tap && !t.short && !t.toggle));
        }
        let lt = c.lookup(&chain, code("Mouse2")).unwrap();
        assert_eq!(lt.len(), 3);
        assert!(lt.iter().any(|t| matches!(&t.what, What::Action(a, _, _) if a == "MELEE_STRAFE")));
        assert!(!lt.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F11"))));
        let blocked = c.with_layer(c.chain("foot", true), "grapple_press_cancelled");
        assert!(c.lookup(&blocked, code("V")).unwrap().is_empty());
        let neutral = c.with_layer(c.chain("foot", false), "grapple_press");
        assert!(c.lookup(&neutral, code("V")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F12"))));
        let remap = Config::parse(&ini.replace("V = key:V key:F12", "J = key:V key:F12").replace("V = MELEE_GRAPPLE MELEE_GRAPPLE_HOLD_ON MELEE_GRAPPLE_AUTO_GRAB", "J = MELEE_GRAPPLE MELEE_GRAPPLE_HOLD_ON MELEE_GRAPPLE_AUTO_GRAB")).0;
        assert!(remap.binds_in("grapple_press", code("J")));
        assert!(!remap.binds_in("grapple_press", code("V")));
        assert!(remap.binds_in("grapple_active_lockon", code("J")));
        assert!(!remap.binds_in("grapple_active_lockon", code("V")));
    }

    #[test]
    fn r22_restores_r13_shared_native_x_and_lockon_preserving_release() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r22.ini");
        let (c, notes) = Config::parse(ini);
        let (old, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r21.ini"));
        let (r13, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r13.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert!(c.has_section("grapple_shared_x"));
        let code = |name| key_code(name).unwrap();
        let family = |cfg: &Config| cfg.keybind.iter().filter(|(_, k)| *k == code("F23"))
            .map(|(action, _)| action.clone()).collect::<Vec<_>>();
        assert_eq!(family(&c), family(&r13));
        assert!(!c.keybind.iter().any(|(_, k)| *k == code("NumDiv")));
        for action in ["MELEE_GRAPPLE_ATTACK", "MELEE_GRAPPLE_ATTACK_HOLD_ON", "MELEE_GRAPPLE_ATTACK_LIGHT", "MELEE_GRAPPLE_ATTACK_HEAVY"] {
            assert_eq!(c.keybind.iter().filter(|(a, _)| a == action).count(), 1);
            assert!(c.keybind.iter().any(|(a, k)| a == action && *k == code("F23")));
        }
        let active = c.with_layer(c.with_layer(c.with_layer(c.chain("foot", true), "grapple_active"), "grapple_timing"), "grapple_native");
        let attack = c.lookup(&active, code("Mouse1")).unwrap();
        assert_eq!(attack.len(), 1);
        assert!(!attack[0].tap && !attack[0].hold && !attack[0].short);
        assert!(matches!(attack[0].what, What::Key(k) if k == code("F23")));
        assert!(c.lookup(&active, code("N")).unwrap().is_empty());
        assert!(c.lookup(&active, code("C")).unwrap().is_empty());
        let neutral = c.with_layer(c.chain("foot", false), "unarmed_adaptive");
        assert!(matches!(c.lookup(&neutral, code("Mouse1")).unwrap()[0].what, What::Key(k) if k == code("F23")));
        let old_lt = r13.with_layer(r13.chain("foot", true), "melee_native");
        let lt = c.with_layer(active.clone(), "grapple_press_lockon");
        assert_eq!(alloc::format!("{:?}", c.lookup(&lt, code("Mouse2"))), alloc::format!("{:?}", r13.lookup(&old_lt, code("Mouse2"))));
        for section in ["grapple_timing", "grapple_press", "grapple_press_cancelled", "unarmed_adaptive", "unarmed_defense", "unarmed_native_defense", "melee_timing", "firearm_aim", "dual_melee", "carried_aim", "carried_throw", "context_attack"] {
            for key in ["Mouse1", "N", "Mouse2", "Space", "C", "V", "W", "A", "S", "D"] {
                let a = c.with_layer(c.chain("foot", true), section);
                let b = old.with_layer(old.chain("foot", true), section);
                assert_eq!(alloc::format!("{:?}", c.lookup(&a, code(key))), alloc::format!("{:?}", old.lookup(&b, code(key))));
            }
        }
        let remap = Config::parse(&ini.replace("\r\n", "\n").replace("Mouse1 = key:F23\nN =", "J = key:F23\nN =")).0;
        assert!(remap.binds_in("grapple_native", code("J")));
        assert!(!remap.binds_in("grapple_native", code("Mouse1")));
    }

    #[test]
    fn r21_native_grapple_press_routes_do_not_change_other_contexts() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r21.ini");
        let (c, notes) = Config::parse(ini);
        let (old, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r20.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let code = |name| key_code(name).unwrap();
        let active_chain = |cfg: &Config| {
            let a = cfg.with_layer(cfg.chain("foot", true), "grapple_active");
            let a = cfg.with_layer(a, "grapple_timing");
            cfg.with_layer(a, "grapple_native")
        };
        let a = active_chain(&c);
        let t = c.lookup(&a, code("Mouse1")).unwrap();
        assert_eq!(t.len(), 2);
        for alias in ["F23", "NumDiv"] {
            assert!(t.iter().any(|x| !x.tap && !x.hold && !x.short && !x.toggle && matches!(x.what, What::Key(k) if k == code(alias))));
        }
        assert!(c.lookup(&a, code("N")).unwrap().is_empty());
        assert!(c.lookup(&a, code("C")).unwrap().is_empty());
        let initiating = c.with_layer(a.clone(), "grapple_press");
        let targets = c.lookup(&initiating, code("V")).unwrap();
        assert_eq!(targets.len(), 2);
        assert!(targets.iter().any(|t| !t.tap && matches!(t.what, What::Key(k) if k == code("F12"))));
        let release = c.with_layer(c.chain("foot", true), "grapple_timing");
        assert!(c.lookup(&release, code("V")).unwrap().iter().any(|t| t.tap && matches!(&t.what, What::Action(a, _, _) if a == "MELEE_GRAPPLE_RELEASE")));
        let cancelled = c.with_layer(initiating.clone(), "grapple_press_cancelled");
        assert!(c.lookup(&cancelled, code("V")).unwrap().is_empty());
        let lt = c.with_layer(initiating, "grapple_press_lockon");
        for alias in ["Mouse2", "F4", "F11", "NumMul"] {
            assert!(c.lookup(&lt, code("Mouse2")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code(alias))));
        }
        for key in ["W", "A", "S", "D", "Space", "V", "Mouse2"] {
            assert_eq!(alloc::format!("{:?}", c.lookup(&a, code(key))), alloc::format!("{:?}", old.lookup(&active_chain(&old), code(key))));
        }
        for section in ["unarmed_adaptive", "unarmed_defense", "unarmed_native_defense", "melee_timing", "firearm_aim", "dual_melee", "carried_aim", "carried_throw", "context_attack"] {
            for key in ["Mouse1", "N", "Mouse2", "Space", "C", "V"] {
                let a = c.with_layer(c.chain("foot", true), section);
                let b = old.with_layer(old.chain("foot", true), section);
                assert_eq!(alloc::format!("{:?}", c.lookup(&a, code(key))), alloc::format!("{:?}", old.lookup(&b, code(key))));
            }
        }
        let remap = Config::parse(&ini.replace("V = key:V key:F12", "J = key:V key:F12")).0;
        assert!(remap.binds_in("grapple_press", code("J")));
        assert!(!remap.binds_in("grapple_press", code("V")));
        assert!(remap.lookup(&remap.with_layer(active_chain(&remap), "grapple_press"), code("J")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F12"))));
    }

    #[test]
    fn r20_native_grapple_only_changes_grapple_attacks_and_turn() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r20.ini");
        let old_ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r19.ini");
        let (c, notes) = Config::parse(ini);
        let (old, _) = Config::parse(old_ini);
        assert!(notes.is_empty(), "{notes:?}");
        let code = |name| key_code(name).unwrap();
        let chain = |cfg: &Config, aim| {
            let active = cfg.with_layer(cfg.chain("foot", aim), "melee_timing");
            let active = cfg.with_layer(active, "grapple_active");
            let active = cfg.with_layer(active, "grapple_timing");
            cfg.with_layer(active, "grapple_native")
        };
        for aim in [false, true] {
            let active = chain(&c, aim);
            let t = c.lookup(&active, code("Mouse1")).unwrap();
            assert_eq!(t.len(), 1);
            assert!(!t[0].tap && !t[0].hold && !t[0].short && !t[0].toggle);
            assert!(matches!(t[0].what, What::Key(k) if k == code("NumDiv")));
            assert!(c.lookup(&active, code("N")).unwrap().is_empty());
            assert!(c.lookup(&active, code("C")).unwrap().is_empty());
            let release = c.lookup(&active, code("V")).unwrap();
            assert_eq!(release.len(), 1);
            assert!(release[0].tap && matches!(&release[0].what, What::Action(a, _, _) if a == "MELEE_GRAPPLE_RELEASE"));
            for action in ["MELEE_GRAPPLE_ATTACK", "MELEE_GRAPPLE_ATTACK_HOLD_ON", "MELEE_GRAPPLE_ATTACK_LIGHT", "MELEE_GRAPPLE_ATTACK_HEAVY"] {
                assert_eq!(c.keybind.iter().filter(|(a, _)| a == action).count(), 1);
                assert!(c.keybind.iter().any(|(a, k)| a == action && *k == code("NumDiv")));
            }
            for key in ["W", "A", "S", "D", "Space", "Mouse2"] {
                assert_eq!(alloc::format!("{:?}", c.lookup(&active, code(key))), alloc::format!("{:?}", old.lookup(&chain(&old, aim), code(key))));
            }
        }
        for section in ["unarmed_adaptive", "unarmed_defense", "unarmed_native_defense", "melee_timing", "firearm_aim", "dual_melee"] {
            for key in ["Mouse1", "N", "Mouse2", "Space", "C", "V"] {
                let a = c.with_layer(c.chain("foot", true), section);
                let b = old.with_layer(old.chain("foot", true), section);
                assert_eq!(alloc::format!("{:?}", c.lookup(&a, code(key))), alloc::format!("{:?}", old.lookup(&b, code(key))));
            }
        }
        let remap = Config::parse(&ini.replace("Mouse1 = key:NumDiv", "J = key:NumDiv")).0;
        assert!(matches!(remap.lookup(&chain(&remap, true), code("J")).unwrap()[0].what, What::Key(k) if k == code("NumDiv")));
    }

    #[test]
    fn r19_preserves_attacks_and_quick_dodge_with_native_sustained_defense() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r19.ini");
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        assert!(!c.has_section("unarmed_guard"));
        let code = |name| key_code(name).unwrap();
        let chain = c.with_layer(c.chain("foot", true), "unarmed_adaptive");
        for (key, duration) in [("Mouse1", 100), ("N", 500)] {
            let t = c.lookup(&chain, code(key)).unwrap();
            assert_eq!(t.len(), 1);
            assert!(t[0].tap && t[0].window == (0,duration) && matches!(t[0].what, What::Key(k) if k == code("F23")));
        }
        let dodge = c.with_layer(chain, "unarmed_defense");
        let mouse = c.lookup(&dodge, code("Mouse2")).unwrap();
        assert_eq!(mouse.len(), 2);
        assert!(mouse.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F4"))));
        assert!(mouse.iter().any(|t| matches!(&t.what, What::Action(a, _, _) if a == "MELEE_STRAFE")));
        let block = c.with_layer(dodge, "unarmed_native_defense");
        let mouse = c.lookup(&block, code("Mouse2")).unwrap();
        assert_eq!(mouse.len(), 4);
        for (action, key) in [("AIM", "F4"), ("INTERACT_LOCKON", "F11"), ("CONTEXT_LT", "Mouse2"), ("MELEE_STRAFE", "NumMul")] {
            let alias = code(key);
            assert!(mouse.iter().any(|t| matches!(t.what, What::Key(k) if k == alias)));
            assert!(c.keybind.iter().any(|(a, k)| a == action && *k == alias));
        }
        let space = c.lookup(&block, code("Space")).unwrap();
        assert_eq!(space.len(), 2);
        for key in ["Space", "F8"] {
            assert!(space.iter().any(|t| matches!(t.what, What::Key(k) if k == code(key))));
        }
        for (section, duration) in [("melee_timing", 1000), ("dual_melee", 1000), ("grapple_timing", 450)] {
            let chain = c.with_layer(c.chain("foot", true), section);
            assert_eq!(c.lookup(&chain, code("N")).unwrap()[0].window, (0,duration));
        }
        let gun = c.with_layer(c.chain("foot", true), "firearm_aim");
        assert!(matches!(c.lookup(&gun, code("N")).unwrap()[0].what, What::Key(k) if k == code("F19")));
        assert!(matches!(c.lookup(&gun, code("Mouse2")).unwrap()[0].what, What::Key(k) if k == code("F4")));
        let remap = Config::parse(&ini.replace("Space = key:F8 key:Space", "J = key:F8 key:Space")).0;
        assert!(remap.binds_in("melee_defense", code("J")));
        assert!(remap.binds_in("unarmed_native_defense", code("J")));
        assert!(!remap.binds_in("unarmed_native_defense", code("Space")));
    }

    #[test]
    fn r18_restores_native_pulses_and_changes_guard_only() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r18.ini");
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        assert!(!c.has_section("unarmed_immediate"));
        let code = |name| key_code(name).unwrap();
        let chain = c.with_layer(c.chain("foot", true), "unarmed_adaptive");
        for (key, duration) in [("Mouse1", 100), ("N", 500)] {
            let t = c.lookup(&chain, code(key)).unwrap();
            assert_eq!(t.len(), 1);
            assert!(t[0].tap && t[0].window == (0,duration) && matches!(t[0].what, What::Key(k) if k == code("F23")));
        }
        let dodge = c.with_layer(chain.clone(), "unarmed_defense");
        assert!(c.lookup(&dodge, code("Mouse2")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F4"))));
        let block = c.with_layer(dodge, "unarmed_guard");
        let targets = c.lookup(&block, code("Mouse2")).unwrap();
        assert!(targets.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F11"))));
        assert!(!targets.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F4") || k == code("Mouse2"))));
        assert!(c.lookup(&block, code("Space")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F8"))));
        let gun = c.with_layer(c.chain("foot", true), "firearm_aim");
        assert!(matches!(c.lookup(&gun, code("N")).unwrap()[0].what, What::Key(k) if k == code("F19")));
        for (section, duration) in [("melee_timing", 1000), ("dual_melee", 1000), ("grapple_timing", 450)] {
            let chain = c.with_layer(c.chain("foot", true), section);
            assert_eq!(c.lookup(&chain, code("N")).unwrap()[0].window, (0,duration));
        }
        let remap = Config::parse(&ini.replace("N = tap(0-500):key:F23", "J = tap(0-500):key:F23")).0;
        assert!(remap.binds_in("unarmed_adaptive", code("J")));
        assert!(!remap.binds_in("unarmed_adaptive", code("N")));
    }

    #[test]
    fn r16_unarmed_only_timing_and_defense_preserve_other_routes() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r16.ini");
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let code = |name| key_code(name).unwrap();
        let aim = c.chain("foot", true);
        let unarmed = c.with_layer(aim.clone(), "unarmed_timing");
        assert_eq!(c.lookup(&unarmed, code("N")).unwrap()[0].window, (0,500));
        assert_eq!(c.lookup(&unarmed, code("Mouse1")).unwrap()[0].window, (0,100));
        let defend = c.with_layer(unarmed, "unarmed_defense");
        let mouse = c.lookup(&defend, code("Mouse2")).unwrap();
        assert_eq!(mouse.len(), 2);
        assert!(mouse.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F4"))));
        assert!(!mouse.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F11") || k == code("Mouse2"))));
        assert!(mouse.iter().any(|t| matches!(&t.what, What::Action(a, _, _) if a == "MELEE_STRAFE")));
        assert!(c.lookup(&defend, code("Space")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F8"))));
        assert!(!c.lookup(&defend, code("Space")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F1"))));
        for (section, duration) in [("melee_timing", 1000), ("dual_melee", 1000), ("grapple_timing", 450)] {
            let chain = c.with_layer(aim.clone(), section);
            assert_eq!(c.lookup(&chain, code("N")).unwrap()[0].window, (0,duration));
        }
        let gun = c.with_layer(aim, "firearm_aim");
        assert!(matches!(c.lookup(&gun, code("N")).unwrap()[0].what, What::Key(k) if k == code("F19")));
        assert!(matches!(c.lookup(&gun, code("Mouse2")).unwrap()[0].what, What::Key(k) if k == code("F4")));
        let remap = Config::parse(&ini.replace("N = tap(0-500):key:F23", "J = tap(0-500):key:F23")).0;
        let chain = remap.with_layer(remap.chain("foot", false), "unarmed_timing");
        assert_eq!(remap.lookup(&chain, code("J")).unwrap()[0].window, (0,500));
    }

    #[test]
    fn r15_isolates_grapple_and_firearm_routes() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r15.ini");
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let code = |name| key_code(name).unwrap();
        for (name, key) in [("MELEE_ATTACK", "F23"), ("MELEE_GRAPPLE_ATTACK", "NumDiv"),
            ("MELEE_GRAPPLE", "F12"), ("ACCURATE_AIM", "F19")] {
            assert_eq!(c.keybind.iter().filter(|(a, _)| a == name).map(|(_, k)| *k).collect::<Vec<_>>(), vec![code(key)]);
        }
        assert!(!c.keybind.iter().any(|(a, _)| matches!(a.as_str(), "MELEE_GRAPPLE_RELEASE" | "MELEE_GRAPPLE_ATTACK_HOLD_ON")));
        for key in ["F2", "F3", "F7"] {
            assert!(!c.keybind.iter().any(|(_, k)| *k == code(key)));
        }
        let aim = c.chain("foot", true);
        let gun = c.with_layer(aim.clone(), "firearm_aim");
        assert_eq!(c.lookup(&gun, code("Mouse2")).unwrap().len(), 1);
        assert!(matches!(c.lookup(&gun, code("Mouse2")).unwrap()[0].what, What::Key(k) if k == code("F4")));
        assert!(matches!(c.lookup(&gun, code("N")).unwrap()[0].what, What::Key(k) if k == code("F19")));
        let lock = c.with_layer(aim.clone(), "combat_lockon");
        assert!(c.lookup(&lock, code("Mouse2")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F11"))));
        let grapple = c.with_layer(aim.clone(), "grapple_timing");
        let release = c.lookup(&grapple, code("V")).unwrap();
        assert_eq!(release.len(), 1);
        assert!(release[0].tap && matches!(&release[0].what, What::Action(a, _, _) if a == "MELEE_GRAPPLE_RELEASE"));
        let heavy = c.lookup(&grapple, code("N")).unwrap();
        assert_eq!(heavy.len(), 1);
        assert!(heavy[0].tap && heavy[0].window == (0,450));
        assert!(matches!(heavy[0].what, What::Key(k) if k == code("NumDiv")));
        assert!(c.lookup(&grapple, code("Mouse1")).unwrap().iter().any(|t| t.hold && matches!(&t.what, What::Action(a, _, _) if a == "MELEE_GRAPPLE_ATTACK_HOLD_ON")));
        let dual = c.with_layer(c.with_layer(aim.clone(), "throw_target"), "dual_melee");
        assert!(matches!(c.lookup(&dual, code("V")).unwrap()[0].what, What::Key(k) if k == code("Mouse1")));
        assert_eq!(c.lookup(&dual, code("N")).unwrap()[0].window, (0,1000));
        let remap = Config::parse(&ini.replace("N = tap(0-450):key:NumDiv", "J = tap(0-450):key:NumDiv")).0;
        let chain = remap.with_layer(remap.chain("foot", false), "grapple_timing");
        assert!(matches!(remap.lookup(&chain, code("J")).unwrap()[0].what, What::Key(k) if k == code("NumDiv")));
    }

    #[test]
    fn r14_restores_baseline_fine_aim_and_splits_context_routes() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r14.ini");
        let (c, notes) = Config::parse(ini);
        assert!(notes.is_empty(), "{notes:?}");
        let code = |name| key_code(name).unwrap();
        let aim = c.chain("foot", true);
        let fine = &c.lookup(&aim, code("N")).unwrap()[0];
        assert!(!fine.tap && !fine.toggle && !fine.hold && !fine.short);
        assert!(matches!(fine.what, What::Key(k) if k == code("F19")));
        for (action, key) in [("SHOVE", "N"), ("CONTEXT_X", "N"), ("THROW_CANCEL", "C"),
            ("THROWABLE_ACTION", "X"), ("THROWABLE_TOGGLE_OVER_UNDER", "X")] {
            assert_eq!(c.keybind.iter().filter(|(a, _)| a == action).map(|(_, k)| *k)
                .collect::<Vec<_>>(), vec![code(key)], "{action}");
        }
        assert!(!c.keybind.iter().any(|(a, _)| a == "MELEE_STRAFE"));
        for section in ["carried_aim", "carried_throw", "throw_target"] {
            let chain = c.with_layer(aim.clone(), section);
            let t = c.lookup(&chain, code("Mouse2")).unwrap();
            assert_eq!(t.len(), 1);
            assert!(matches!(t[0].what, What::Key(k) if k == code("F4")));
            assert!(matches!(c.lookup(&chain, code("V")).unwrap()[0].what, What::Key(k) if k == code("Mouse1")));
        }
        let intent = c.with_layer(aim.clone(), "combat_intent");
        let t = c.lookup(&intent, code("Mouse2")).unwrap();
        assert!(!t.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F11"))));
        assert!(t.iter().any(|t| matches!(&t.what, What::Action(a, _, _) if a == "MELEE_STRAFE")));
        let door = c.with_layer(c.chain("foot", false), "context_attack");
        assert!(c.lookup(&door, code("Mouse1")).unwrap().is_empty());
        assert!(c.lookup(&door, code("V")).unwrap().is_empty());
        assert!(c.lookup(&door, code("N")).unwrap().iter().any(|t|
            t.tap && t.window == (0,1000) && matches!(t.what, What::Key(k) if k == code("F23"))));
        let remapped = Config::parse(&ini.replace("N = key:F19", "J = key:F19")).0;
        assert!(matches!(remapped.lookup(&remapped.chain("foot", true), code("J")).unwrap()[0].what,
            What::Key(k) if k == code("F19")));
    }

    #[test]
    fn r13_isolates_v_and_grapple_turn_without_changing_fine_aim() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r13.ini");
        for (text, turn) in [(String::from(ini), "C"), (ini.replace("C = MELEE_GRAPPLE_TURN", "J = MELEE_GRAPPLE_TURN"), "J")] {
            let (c, notes) = Config::parse(&text);
            assert!(notes.is_empty(), "{notes:?}");
            let code = |name| key_code(name).unwrap();
            let foot = c.chain("foot", false);
            let targets = c.lookup(&foot, code("V")).unwrap();
            assert!(!targets.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F23"))));
            let armed = c.with_layer(foot.clone(), "armed_melee");
            let a = c.lookup(&armed, code("V")).unwrap();
            assert_eq!(a.len(), 1);
            assert!(matches!(a[0].what, What::Key(k) if k == code("V")));
            let grap = c.with_layer(foot, "grapple_active");
            assert!(c.lookup(&grap, code(turn)).unwrap().iter().any(|t| matches!(&t.what, What::Action(n, _, _) if n == "MELEE_GRAPPLE_TURN")));
            assert!(!c.keybind.iter().any(|(a,_)| a == "MELEE_GRAPPLE_TURN"));
            let aim = c.chain("foot", true);
            assert!(c.lookup(&aim, code("N")).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == code("F19"))));
            let timing = c.with_layer(aim, "melee_timing");
            assert_eq!(c.lookup(&timing, code("N")).unwrap()[0].window, (0,1000));
        }
    }

    #[test]
    fn r12_uses_shared_native_melee_timing_and_context_throw() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r12.ini");
        for (text, heavy, throw) in [(String::from(ini), "N", "V"),
            (ini.replace("N = tap(0-1000)", "J = tap(0-1000)").replace("V = key:Mouse1", "K = key:Mouse1"), "J", "K")] {
            let (c, notes) = Config::parse(&text);
            assert!(notes.is_empty(), "{notes:?}");
            let code = |name| key_code(name).unwrap();
            let aim = c.chain("foot", true);
            let melee = c.with_layer(aim.clone(), "melee_timing");
            let light = &c.lookup(&melee, code("Mouse1")).unwrap()[0];
            let strong = &c.lookup(&melee, code(heavy)).unwrap()[0];
            assert_eq!(light.window, (0,100));
            assert_eq!(strong.window, (0,1000));
            assert!(light.tap && strong.tap);
            assert!(matches!(light.what, What::Key(k) if k == code("F23")));
            assert!(matches!(strong.what, What::Key(k) if k == code("F23")));
            assert!(c.keybind.iter().any(|(a,k)| a == "MELEE_ATTACK_HEAVY" && *k == code("F23")));
            assert!(c.keybind.iter().any(|(a,k)| a == "THROW_CANCEL" && *k == code("X")));
            for section in ["carried_aim", "carried_throw", "throw_target"] {
                let chain = c.with_layer(aim.clone(), section);
                let targets = c.lookup(&chain, code(throw)).unwrap();
                assert_eq!(targets.len(), 1);
                assert!(matches!(targets[0].what, What::Key(k) if k == code("Mouse1")));
                assert!(c.lookup(&chain, code("N")).unwrap().is_empty());
            }
            let native = c.lookup(&aim, code("N")).unwrap();
            assert!(matches!(native[0].what, What::Key(k) if k == code("F19")));
            let defense = c.with_layer(aim, "melee_defense");
            let space = c.lookup(&defense, code("Space")).unwrap();
            assert!(space.iter().any(|t| matches!(t.what, What::Key(k) if k == code("Space"))));
            assert!(!space.iter().any(|t| matches!(t.what, What::Key(k) if k == code("F1"))));
        }
    }

    #[test]
    fn r11_defense_separates_jump_without_changing_other_melee() {
        let ini = include_str!("../../../config/truekeys-custom-v1.5-candidate-r11.ini");
        for (text, space_name) in [(String::from(ini), "Space"), (ini.replace("Space =", "J ="), "J")] {
            let (c, notes) = Config::parse(&text);
            assert!(notes.is_empty(), "{notes:?}");
            let code = |name| key_code(name).unwrap();
            let lookup = |action: &str| c.keybind.iter().filter(|(a, _)| a == action).map(|(_, k)| *k).collect::<Vec<_>>();
            assert_eq!(lookup("JUMP"), vec![code("F1")]);
            assert_eq!(lookup("MELEE_BLOCK"), vec![code("F8")]);
            assert_eq!(lookup("MELEE_COUNTER"), vec![code("F8")]);
            let foot = c.chain("foot", false);
            let defense = c.with_layer(c.with_layer(c.with_layer(foot.clone(), "melee"), "melee_combat"), "melee_defense");
            let keys = |chain: &[usize], key| c.lookup(chain, key).unwrap_or_default().iter()
                .filter_map(|t| match t.what { What::Key(k) => Some(k), _ => None }).collect::<Vec<_>>();
            assert_eq!(keys(&foot, code(space_name)), vec![code("F1"),code("F8")]);
            assert_eq!(keys(&defense, code(space_name)), vec![code("F8")]);
            assert_eq!(keys(&defense, code("Mouse1")), vec![code("F23")]);
            assert_eq!(keys(&defense, code("V")), vec![code("V"), code("F12")]);
            assert_eq!(lookup("MELEE_ATTACK_HEAVY"), vec![code("F23")]);
            assert_eq!(lookup("MELEE_GRAPPLE_ATTACK_HEAVY"), vec![code("F23")]);
            assert!(keys(&c.chain("car", false), code(space_name)).is_empty());
        }
    }

    #[test]
    fn r10_native_melee_restores_shared_x_and_directional_inputs() {
        let text = include_str!("../../../config/truekeys-custom-v1.5-candidate-r10.ini");
        for (ini, aim_name, up_name) in [(String::from(text), "Mouse2", "W"),
            (text.replace("Mouse2", "Mouse5").replace("\nW = @LS_UP", "\nU = @LS_UP"), "Mouse5", "U")] {
            let (c, notes) = Config::parse(&ini);
            assert!(notes.is_empty(), "{notes:?}");
            let code = |name| key_code(name).unwrap();
            let f23 = code("F23");
            let native: Vec<&str> = c.keybind.iter().filter(|(_, k)| *k == f23).map(|(a, _)| a.as_str()).collect();
            assert_eq!(native.len(), 9);
            assert!(native.contains(&"MELEE_ATTACK_HEAVY"));
            assert!(native.contains(&"MELEE_GRAPPLE_ATTACK_HEAVY"));
            assert!(!c.keybind.iter().any(|(_, k)| *k == code("F8")));
            let aliases = |chain: &[usize], key| -> Vec<u16> {
                c.lookup(chain, key).unwrap_or_default().iter().filter_map(|t|
                    match t.what { What::Key(k) => Some(k), _ => None }).collect()
            };
            let m2 = code(aim_name);
            assert_eq!(c.aim_key, Some(m2));
            let aim = c.chain("foot", true);
            let fine = c.lookup(&aim, code("N")).unwrap();
            assert_eq!(aliases(&aim, code("N")), vec![code("F19")]);
            assert!(fine[0].tap && fine[0].window == (0,100));
            assert!(aliases(&c.chain("foot", false), code("N")).is_empty());
            let chain = c.with_layer(c.with_layer(c.with_layer(aim, "melee"), "melee_combat"), "melee_native");
            let (chain, layers) = c.with_combat_held_layers(chain, &[String::from("melee_native")], &[m2], true);
            assert!(!layers.iter().any(|n| n == "aim_throw"));
            assert_eq!(aliases(&chain, m2), vec![m2,code("F4"),code("F11")]);
            assert!(c.lookup(&chain, code("N")).unwrap_or_default().is_empty());
            assert_eq!(aliases(&chain, code("Mouse1")), vec![f23]);
            assert!(!c.lookup(&chain, code("Mouse1")).unwrap()[0].tap);
            assert_eq!(aliases(&chain, code("V")), vec![code("V"),code("F12")]);
            assert_eq!(c.walk_keys(), [Some(code(up_name)), Some(code("S")), Some(code("A")), Some(code("D"))]);
            for (name, action) in [(up_name,"MELEE_GRAPPLE_MOVE_UP"), ("S","MELEE_GRAPPLE_MOVE_DOWN"),
                ("A","MELEE_GRAPPLE_MOVE_LEFT"), ("D","MELEE_GRAPPLE_MOVE_RIGHT")] {
                assert!(c.lookup(&chain, code(name)).unwrap().iter().any(|t|
                    matches!(&t.what, What::Action(n, _, _) if n == action)));
            }
        }
    }

    #[test]
    fn r9_heavy_melee_and_fine_aim_are_distinct_and_follow_layout() {
        let text = include_str!("../../../config/truekeys-custom-v1.5-candidate-r9.ini");
        for (ini, aim_name, n_name) in [(String::from(text), "Mouse2", "N"),
            (text.replace("Mouse2", "Mouse5").replace("\nN =", "\nJ ="), "Mouse5", "J")] {
            let (c, notes) = Config::parse(&ini);
            assert!(notes.is_empty(), "{notes:?}");
            let n = key_code(n_name).unwrap();
            let m2 = key_code(aim_name).unwrap();
            let f8 = key_code("F8").unwrap();
            let f19 = key_code("F19").unwrap();
            let f23 = key_code("F23").unwrap();
            let f11 = key_code("F11").unwrap();
            let f4 = key_code("F4").unwrap();
            let heavy: Vec<&str> = c.keybind.iter().filter(|(_, k)| *k == f8).map(|(a, _)| a.as_str()).collect();
            assert_eq!(heavy.len(), 2);
            assert!(heavy.contains(&"MELEE_ATTACK_HEAVY"));
            assert!(heavy.contains(&"MELEE_GRAPPLE_ATTACK_HEAVY"));
            assert!(!c.keybind.iter().any(|(a, k)| *k == f23 && a.ends_with("_HEAVY")));
            assert_eq!(c.aim_key, Some(m2));
            let aliases = |chain: &[usize], code| -> Vec<u16> {
                c.lookup(chain, code).unwrap_or_default().iter().filter_map(|t|
                    match t.what { What::Key(k) => Some(k), _ => None }).collect()
            };
            assert!(aliases(&c.chain("foot", false), n).is_empty());
            let fine = c.lookup(&c.chain("foot", true), n).unwrap();
            assert_eq!(fine.len(), 1);
            assert!(fine[0].tap && fine[0].window == (0,100));
            assert_eq!(aliases(&c.chain("foot", true), n), vec![f19]);
            let chain = c.with_layer(c.with_layer(c.with_layer(c.chain("foot", true), "melee"), "melee_combat"), "melee_lockon");
            let chain = c.with_layer(chain, "melee_heavy");
            assert_eq!(aliases(&chain, n), vec![f8]);
            assert!(c.lookup(&chain, n).unwrap()[0].tap);
            assert_eq!(aliases(&chain, m2), vec![m2, f11]);
            assert_eq!(aliases(&chain, key_code("Mouse1").unwrap()), vec![f23]);
            assert_eq!(aliases(&chain, key_code("V").unwrap()), vec![key_code("V").unwrap(), key_code("F12").unwrap()]);
            assert_eq!(aliases(&c.chain("foot", true), m2), vec![f4, f11]);
            assert!(!c.keybind.iter().any(|(_, k)| ["F2","F3","F7"].iter().any(|name| Some(*k)==key_code(name))));
        }
    }

    #[test]
    fn r9_carried_lockon_is_distinct_from_throw_and_knife() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r9.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let m2 = key_code("Mouse2").unwrap();
        let m1 = key_code("Mouse1").unwrap();
        let f4 = key_code("F4").unwrap();
        let f11 = key_code("F11").unwrap();
        for (layer, expected) in [
            ("carried_aim", vec![m2,f4,f11]), ("carried_throw", vec![m2,f4]), ("throw_target", vec![f4])] {
            let chain = c.with_layer(c.chain("foot", true), layer);
            let (chain, layers) = c.with_combat_held_layers(chain, &[String::from(layer)], &[m2], false);
            assert!(layers.iter().any(|n| n == "aim_throw"));
            let aliases = |code| -> Vec<u16> {
                c.lookup(&chain, code).unwrap_or_default().iter().filter_map(|t|
                    match t.what { What::Key(k) => Some(k), _ => None }).collect()
            };
            assert_eq!(aliases(m2), expected);
            assert_eq!(aliases(m1), vec![m1]);
            if layer != "throw_target" {
                assert!(aliases(key_code("N").unwrap()).is_empty());
            }
        }
    }

    #[test]
    fn r8_carry_route_and_fine_aim_follow_remapped_layout() {
        let text = include_str!("../../../config/truekeys-custom-v1.5-candidate-r8.ini");
        for (ini, aim_name, fine_name) in [
            (String::from(text), "Mouse2", "N"),
            (text.replace("Mouse2", "Mouse5").replace("N = tap(0-65)", "J = tap(0-65)"), "Mouse5", "J"),
        ] {
            let (c, notes) = Config::parse(&ini);
            assert!(notes.is_empty(), "{notes:?}");
            let m2 = key_code(aim_name).unwrap();
            let m1 = key_code("Mouse1").unwrap();
            let v = key_code("V").unwrap();
            let n = key_code(fine_name).unwrap();
            let f4 = key_code("F4").unwrap();
            let f11 = key_code("F11").unwrap();
            let f19 = key_code("F19").unwrap();
            let aliases = |chain: &[usize], code| -> Vec<u16> {
                c.lookup(chain, code).unwrap_or_default().iter().filter_map(|t|
                    match t.what { What::Key(k) => Some(k), _ => None }).collect()
            };
            assert_eq!(c.aim_key, Some(m2));
            assert_eq!(c.fine_aim_toggle_alias(), None);
            let fine = c.lookup(&c.chain("foot", true), n).unwrap();
            assert_eq!(fine.len(), 1);
            assert!(fine[0].tap && !fine[0].toggle && fine[0].window == (0, 65));
            assert!(matches!(fine[0].what, What::Key(k) if k == f19));
            assert_eq!(aliases(&c.chain("foot", true), m2), vec![f4, f11]);
            for (layer, aim_aliases) in [("carried_aim", vec![m2, f4]), ("throw_target", vec![f4])] {
                let chain = c.with_layer(c.chain("foot", true), layer);
                let (chain, layers) = c.with_combat_held_layers(chain, &[String::from(layer)], &[m2], false);
                assert!(layers.iter().any(|n| n == "aim_throw"));
                assert_eq!(aliases(&chain, m2), aim_aliases);
                assert_eq!(aliases(&chain, m1), vec![m1]);
                if layer == "carried_aim" {
                    assert_eq!(aliases(&chain, v), vec![v]);
                }
            }
        }
        let (fallback, notes) = Config::parse(&text.replace("tap(0-65):key:F19", "toggle:key:F19"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(fallback.fine_aim_toggle_alias(), key_code("F19"));
    }

    #[test]
    fn r7_throw_pure_aim_and_normal_rmb_preserve_native_bindings() {
        let text = include_str!("../../../config/truekeys-custom-v1.5-candidate-r7.ini");
        for (ini, aim_name) in [(String::from(text), "Mouse2"), (text.replace("Mouse2", "Mouse5"), "Mouse5")] {
            let (c, notes) = Config::parse(&ini);
            assert!(notes.is_empty(), "{notes:?}");
            let m2 = key_code(aim_name).unwrap();
            let m1 = key_code("Mouse1").unwrap();
            let f4 = key_code("F4").unwrap();
            let f11 = key_code("F11").unwrap();
            assert_eq!(c.aim_key, Some(m2));
            let only_aim: Vec<&str> = c.keybind.iter().filter(|(_, k)| *k == f4).map(|(a, _)| a.as_str()).collect();
            assert_eq!(only_aim, vec!["AIM"]);
            assert!(c.keybind.iter().any(|(a, k)| a == "CONTEXT_LT" && *k == m2));
            let aliases = |chain: &[usize], code| -> Vec<u16> {
                c.lookup(chain, code).unwrap_or_default().iter().filter_map(|t|
                    match t.what { What::Key(k) => Some(k), _ => None }).collect()
            };
            for state in ["foot", "car", "passenger"] {
                assert_eq!(aliases(&c.chain(state, true), m2), vec![f4, f11]);
            }
            let chain = c.with_layer(c.chain("foot", true), "throw_target");
            let on = vec![String::from("throw_target")];
            let (chain, layers) = c.with_combat_held_layers(chain, &on, &[m2], false);
            assert!(layers.iter().any(|n| n == "aim_throw"));
            assert_eq!(aliases(&chain, m2), vec![f4]);
            assert_eq!(aliases(&chain, m1), vec![m1]);
            assert!(aliases(&c.with_layer(chain, "radio"), m2).is_empty());
            assert!(aliases(&c.with_wheel(c.chain("foot", true)), m2).is_empty());
        }
    }

    #[test]
    fn r7_fine_aim_toggle_and_shoulder_pulse_are_contextual() {
        let text = include_str!("../../../config/truekeys-custom-v1.5-candidate-r7.ini");
        let (c, notes) = Config::parse(text);
        assert!(notes.is_empty(), "{notes:?}");
        let n = key_code("N").unwrap();
        let y = key_code("Y").unwrap();
        let q = key_code("Q").unwrap();
        let f19 = key_code("F19").unwrap();
        let f16 = key_code("F16").unwrap();
        assert_eq!(c.fine_aim_toggle_alias(), Some(f19));
        let shot = c.lookup(&c.chain("foot", true), y).unwrap();
        assert_eq!(shot.len(), 1);
        assert!(shot[0].tap && !shot[0].toggle && matches!(shot[0].what, What::Key(k) if k == f16));
        assert!(c.lookup(&c.chain("foot", false), y).unwrap().is_empty());
        assert!(c.lookup(&c.chain("car", false), y).unwrap().iter().any(|t|
            matches!(t.what, What::Key(k) if k == key_code("F5").unwrap())));
        let fine = c.lookup(&c.chain("foot", true), n).unwrap().to_vec();
        assert_eq!(fine.len(), 1);
        assert!(fine[0].toggle && !fine[0].tap && matches!(fine[0].what, What::Key(k) if k == f19));
        assert!(c.lookup(&c.chain("foot", false), n).unwrap().is_empty());
        let radio = c.lookup(&c.chain("car", false), q).unwrap().to_vec();
        let mut active = vec![(n, fine), (q, radio.clone())];
        assert!(Config::clear_native_toggle(&mut active, f19));
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].0, q);
        assert_eq!(active[0].1.len(), radio.len());
        assert!(!Config::clear_native_toggle(&mut active, f19));
        let (legacy, _) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r6.ini"));
        assert_eq!(legacy.fine_aim_toggle_alias(), None);
        // Follow the actual native alias and remapped fine aim key; no hardcoded N/F19.
        let (remap, notes) = Config::parse(&text.replace("F19", "F8").replace("N = toggle:", "J = toggle:"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(remap.fine_aim_toggle_alias(), key_code("F8"));
    }

    #[test]
    fn r6_targeted_throw_isolates_only_npc_lockon_and_strafe() {
        let text = include_str!("../../../config/truekeys-custom-v1.5-candidate-r6.ini");
        // Resolve from the INI; the new layer also follows a remapped aim button.
        for (ini, aim_name) in [(String::from(text), "Mouse2"), (text.replace("Mouse2", "Mouse5"), "Mouse5")] {
            let (c, notes) = Config::parse(&ini);
            assert!(notes.is_empty(), "{notes:?}");
            let m1 = key_code("Mouse1").unwrap();
            let m2 = key_code(aim_name).unwrap();
            let f11 = key_code("F11").unwrap();
            let f23 = key_code("F23").unwrap();
            assert_eq!(c.aim_key, Some(m2));
            for (action, key) in [("AIM", m2), ("INTERACT_LOCKON", f11), ("MELEE_STRAFE", f11), ("ATTACK", m1)] {
                let mapped: Vec<u16> = c.keybind.iter().filter(|(a, _)| a == action).map(|(_, k)| *k).collect();
                assert_eq!(mapped, vec![key], "{action}");
            }
            let holds = |chain: &[usize], button, alias| c.lookup(chain, button).unwrap_or_default()
                .iter().any(|t| matches!(t.what, What::Key(k) if k == alias) && !t.tap && !t.hold && !t.short && !t.toggle);
            // Normal aim, melee lock-on and vehicles continue to send the companion.
            for state in ["foot", "car", "passenger"] {
                assert!(holds(&c.chain(state, true), m2, f11), "{state}");
            }
            let chain = c.with_layer(c.chain("foot", true), "throw_target");
            let on = vec![String::from("throw_target")];
            let (chain, layers) = c.with_combat_held_layers(chain, &on, &[m2], false);
            assert!(layers.iter().any(|n| n == "aim_throw"));
            assert!(holds(&chain, m2, m2));
            assert!(!holds(&chain, m2, f11));
            assert!(holds(&chain, m1, m1));
            assert!(!holds(&chain, m1, f23));
            // Radio controls override the isolation layer, not the reverse.
            let radio = c.with_layer(chain.clone(), "radio");
            assert!(!holds(&radio, m2, f11) && !holds(&radio, m2, m2));
            assert!(!holds(&c.with_wheel(c.chain("foot", true)), m2, f11));
            assert!(!holds(&c.chain("menu", false), m2, f11));
            // Both aimed and unaimed combat retain a real held melee input (not a tap),
            // and V continues to grapple independently of F23.
            let v = key_code("V").unwrap();
            let f12 = key_code("F12").unwrap();
            for aim in [false, true] {
                let on = vec![String::from("melee"), String::from("melee_combat")];
                let chain = c.with_layer(c.with_layer(c.chain("foot", aim), "melee"), "melee_combat");
                let (chain, _) = c.with_combat_held_layers(chain, &on, &[m2], true);
                assert!(holds(&chain, m1, f23) && !holds(&chain, m1, m1));
                assert!(holds(&chain, v, f12) && !holds(&chain, v, f23));
            }
        }
    }

    #[test]
    fn r4_candidate_preserves_native_hold_and_independent_grapple() {
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys-custom-v1.5-candidate-r4.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let m1 = key_code("Mouse1").unwrap();
        let m2 = key_code("Mouse2").unwrap();
        let v = key_code("V").unwrap();
        let f23 = key_code("F23").unwrap();
        let f12 = key_code("F12").unwrap();
        let on = vec![String::from("melee"), String::from("melee_combat")];
        let chain = c.with_layer(c.with_layer(c.chain("foot", true), "melee"), "melee_combat");
        let (combat, layers) = c.with_combat_held_layers(chain, &on, &[m2], true);
        assert!(!layers.iter().any(|s| s == "aim_throw"));
        let attack = c.lookup(&combat, m1).unwrap();
        assert_eq!(attack.len(), 1);
        assert!(matches!(attack[0].what, What::Key(k) if k == f23));
        assert!(!attack[0].tap && !attack[0].short && !attack[0].hold && !attack[0].toggle);
        let grapple = c.lookup(&combat, v).unwrap();
        assert!(grapple.iter().any(|t| matches!(t.what, What::Key(k) if k == f12)));
        assert!(!grapple.iter().any(|t| matches!(t.what, What::Key(k) if k == f23)));
        let fallback = c.with_layer(c.chain("foot", true), "melee");
        let (fallback, layers) = c.with_combat_held_layers(fallback, &[String::from("melee")], &[m2], false);
        assert!(layers.iter().any(|s| s == "aim_throw"));
        assert!(matches!(c.lookup(&fallback, m1).unwrap()[0].what, What::Key(k) if k == m1));
        assert!(c.lookup(&fallback, v).unwrap().iter().any(|t| matches!(t.what, What::Key(k) if k == f23)));
        // Space and C are still the game's native defensive/turn actions, not macros.
        for (action, key) in [("MELEE_BLOCK", "Space"), ("MELEE_COUNTER", "Space"), ("MELEE_GRAPPLE_TURN", "C")] {
            assert!(c.keybind.iter().any(|(a,k)| a == action && *k == key_code(key).unwrap()));
        }
    }

    #[test]
    fn left_click_punches_only_without_a_gun() {
        // The native left button only shoots / draws; [melee] (no firearm in hand) adds the punches
        // to it (native, on F23), aiming or not. With a gun out nothing else is on left click, so it never melees.
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        let m1 = key_code("Mouse1").unwrap();
        let native: Vec<&str> = c.keybind.iter().filter(|(_, kc)| *kc == m1).map(|(n, _)| n.as_str()).collect();
        assert!(native.contains(&"ATTACK") && !native.iter().any(|n| n.starts_with("MELEE_ATTACK") || n.starts_with("MELEE_GRAPPLE_ATTACK")), "{native:?}");
        for aim in [false, true] {
            assert!(c.lookup(&c.chain("foot", aim), m1).is_none());
            // Unarmed the game reads the punches only from a native key: left click presses F23.
            let t = c.lookup(&c.with_layer(c.chain("foot", aim), "melee"), m1).expect("[melee] left click");
            assert!(t.iter().any(|t| matches!(t.what, What::Key(k) if k == key_code("F23").unwrap())));
        }
        let f23 = key_code("F23").unwrap();
        for a in ["MELEE_ATTACK", "MELEE_ATTACK_HOLD_ON", "MELEE_GRAPPLE_ATTACK"] {
            assert!(c.keybind.iter().any(|(n, kc)| *kc == f23 && n == a), "{a}");
        }
    }

    #[test]
    fn adjusting_the_cue_does_not_turn_the_shot() {
        // [pool_cue] in front: WASD are named there with nothing to send, aiming (A / D) or not.
        let (c, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        for aiming in [false, true] {
            let chain = c.with_layer(c.chain("foot", aiming), "pool_cue");
            for key in ["W", "A", "S", "D"] {
                assert!(c.lookup(&chain, key_code(key).unwrap()).is_some_and(|t| t.is_empty()), "{key}");
            }
        }
    }

    #[test]
    fn placing_the_cue_ball_does_not_walk() {
        // [pool_ball] in front, aiming or not: WASD send the ball's two axes and nothing else, both
        // of them never 0 (the game moves the ball only then).
        let (c, _) = Config::parse(include_str!("../../../config/truekeys.ini"));
        for aiming in [false, true] {
            let chain = c.with_layer(c.chain("foot", aiming), "pool_ball");
            for key in ["W", "A", "S", "D"] {
                let t = c.lookup(&chain, key_code(key).unwrap()).expect("bound");
                assert_eq!(t.len(), 2, "{key}");
                for ball in ["MINIGAME_POOL_REPOSITION_CUE_BALL_UD", "MINIGAME_POOL_REPOSITION_CUE_BALL_LR"] {
                    assert!(t.iter().any(|t| matches!(&t.what, What::Action(n, _, v) if n == ball && *v != 0.0)), "{key}: {ball}");
                }
            }
        }
    }

    #[test]
    fn every_numeric_alias_matches_the_shipped_action_table() {
        for (i, line) in ACTION_TABLE.lines().enumerate() {
            let mut fields = line.split('\t');
            let number = fields.next().unwrap().trim_start_matches("0x");
            assert_eq!(usize::from_str_radix(number, 16), Ok(i));
            let name = fields.nth(1).and_then(|n| n.trim().strip_prefix("INPUT_")).filter(|n| !n.is_empty());
            let id = format!("ID_{i:03X}");
            assert_eq!(canonical_action(&id), name.unwrap_or(&id), "{id}");
        }
        assert_eq!(canonical_action("INPUT_ID_00132"), "VEH_ARTICULATED_ARM_MOVE_UD");
        assert_eq!(canonical_action("id_0034b"), "ID_0034B");
        assert_eq!(canonical_action("id_35a"), "ID_35A");
        assert_eq!(canonical_action("id_ffff"), "ID_FFFF");
    }

    #[test]
    fn unnamed_and_named_spellings_are_one_action() {
        assert_eq!(canonical_action("ID_132"), "VEH_ARTICULATED_ARM_MOVE_UD");
        assert_eq!(canonical_action("id_2fe"), "MINIGAME_POOL_REPOSITION_CUE_BALL_UD");
        assert_eq!(canonical_action("INPUT_jump"), "JUMP");
        assert_eq!(canonical_action("ID_34B"), "ID_34B"); // still unnamed
        let (a, _) = Config::parse("[native]\nNum8 = ID_132-\n[car]\nNum5 = ID_132\n");
        assert_eq!(a.keybind, [(String::from("VEH_ARTICULATED_ARM_MOVE_UD-"), key_code("Num8").unwrap())]);
        let t = a.lookup(&a.chain("car", false), key_code("Num5").unwrap()).unwrap();
        assert!(matches!(&t[0].what, What::Action(n, _, _) if n == "VEH_ARTICULATED_ARM_MOVE_UD"));
    }

    #[test]
    fn a_leading_utf8_bom_keeps_the_first_mouse_section() {
        for pengvin in [false, true] {
            for (value, mode) in [("on", 0), ("off", 1), ("auto", 2)] {
                let text = format!("\u{feff}[mouse]\r\nvehicle_auto_center = {value}\r\n");
                let (cfg, notes) = Config::parse_for_host(&text, pengvin);
                assert_eq!(cfg.mouse.vehicle_auto_center, mode, "{value}: {notes:?}");
                assert!(notes.is_empty());
            }
        }
    }

    #[test]
    fn vehicle_aim_active_follows_the_layout_and_active_layers() {
        use alloc::collections::BTreeMap;
        let (def, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(def.mouse.vehicle_auto_center, 1);
        assert_eq!(Config::default().mouse.vehicle_auto_center, 1);
        let native = |cfg: &Config, id: usize| {
            let name = canonical_action(&format!("ID_{id:X}"));
            cfg.keybind.iter().find(|(a, _)| *a == name).map(|&(_, k)| k)
        };
        let empty = BTreeMap::new();
        let [m1, m2, drive] = ["Mouse1", "Mouse2", "W"].map(|key| key_code(key).unwrap());
        for key in [m1, m2] {
            let queued = |queue: &[u16]| Config::vehicle_aim_active(
                &[key, drive], queue, &empty, |id| native(&def, id), |_| true,
            );
            assert!(queued(&[key]));
            // The click is still physically held when a layer takes it out of the queue.
            for layer in ["radio", "talk", "wheel"] {
                assert!(def.binds_in(layer, key));
                assert!(!queued(&[]));
            }
        }
        let (custom, notes) = Config::parse(
            "[options]\naim_key = K\n[native]\nJ = VEH_CAR_ATTACK\nH = VEH_CAR_ATTACK\nF14 = ID_10F\n\
             [car]\nJ = CONTEXT\nL = key:F14\n",
        );
        assert!(notes.is_empty(), "{notes:?}");
        let [j, h, k, l, f14] = ["J", "H", "K", "L", "F14"].map(|key| key_code(key).unwrap());
        let aiming = |held: &[u16], queue: &[u16]| Config::vehicle_aim_active(
            held, queue, &empty, |id| native(&custom, id), |_| true,
        );
        assert!(!aiming(&[m1, m2, k, h, f14], &[])); // duplicate source, on-foot aim and stale slot
        assert!(aiming(&[j], &[])); // keyboard native still works alongside CONTEXT
        assert!(!aiming(&[l], &[]));
        assert!(aiming(&[l], &[f14]));
        assert!(aiming(&[], &[f14])); // an alias can outlast its key
    }

    #[test]
    fn vehicle_aim_uses_only_live_actions_in_the_current_context() {
        use alloc::collections::BTreeMap;
        for (id, line) in ACTION_TABLE.lines().enumerate() {
            let Some(name) = line.split('\t').nth(2).and_then(|n| n.strip_prefix("INPUT_VEH_")) else { continue };
            let expected = matches!(name, "AIM" | "ATTACK") || name.ends_with("_AIM") || name.ends_with("_ATTACK");
            for v in [0.0, 1.0, f32::NAN] {
                let values = BTreeMap::from([(id, v)]);
                let aiming = |enabled| Config::vehicle_aim_active(&[], &[], &values, |_| None, |i| enabled && i == id);
                assert_eq!(aiming(true), expected && v == 1.0, "{name}");
                assert!(!aiming(false));
            }
        }
        // A held brake can also send VEH_PASSENGER_AIM, but only a passenger uses it.
        let values = BTreeMap::from([(0x0a6, 1.0), (0x0ba, 1.0)]);
        let active = |id| Config::vehicle_aim_active(&[], &[], &values, |_| None, |i| i == id);
        assert!(!active(0x0a6));
        assert!(active(0x0ba));
    }

    #[test]
    fn a_leading_utf8_bom_is_skipped_before_both_parser_passes() {
        let text = "\u{feff}[groups]\n@advance = MOVE_UD*-1\n[foot]\nZ = @advance\n";
        let (cfg, notes) = Config::parse(text);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(cfg.lookup(&cfg.chain("foot", false), key_code("Z").unwrap()).unwrap().len(), 1);
        let stock = include_str!("../../../config/truekeys.ini");
        assert!(Config::parse(&format!("\u{feff}{stock}")).1.is_empty());
    }

    #[test]
    fn mouse_settings_parse() {
        let text = "# top\n[mouse]\n# how fast\nsensitivity = 1.0\ncamera = look\n\n[foot]\nW = JUMP\n";
        let (c, notes) = Config::parse(text);
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.mouse.camera, CameraMode::Look);
        assert!(c.lookup(&c.chain("foot", false), 0x57).is_some());
        assert_eq!(Config::parse("[mouse]\ncamera = off\n").0.mouse.camera, CameraMode::Off);
        assert_eq!(Config::parse("[mouse]\ncamera = native\n").0.mouse.camera, CameraMode::Native);
    }

    #[test]
    fn weapon_targets_parse() {
        let (c, notes) = Config::parse("[foot]\n1 = weapon:1\nWheelDown = weapon:next\nWheelUp = weapon:prev\n2 = weapon:0 weapon:x\n");
        assert_eq!(notes.len(), 2, "{notes:?}");
        let foot = c.chain("foot", false);
        assert_eq!(c.lookup(&foot, key_code("1").unwrap()).unwrap()[0].what, What::Weapon(WeaponOp::Slot(1)));
        assert_eq!(c.lookup(&foot, WHEEL_DOWN).unwrap()[0].what, What::Weapon(WeaponOp::Next));
        assert_eq!(c.lookup(&foot, WHEEL_UP).unwrap()[0].what, What::Weapon(WeaponOp::Prev));
    }

    #[test]
    fn new_mouse_settings_parse() {
        let (c, notes) = Config::parse("[mouse]\nvertical_sensitivity = 0.8\nno_coast = on\nmenu_hover = off\nmenu_click_on_item = false\nmenu_pointer_speed = 2\nphone_navigation_sensitivity = 0.33\narcade_aim_sensitivity = 1.5\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.mouse.vertical_sensitivity, 0.8);
        assert!(c.mouse.no_coast && !c.mouse.menu_hover && !c.mouse.menu_click_on_item);
        assert_eq!(c.mouse.menu_pointer_speed, 2.0);
        assert_eq!(c.mouse.phone_navigation_sensitivity, 0.33);
        assert_eq!(c.mouse.arcade_aim_sensitivity, 1.5);
        // The arcade aim sensitivity defaults to 1.0 when the ini doesn't name it.
        let (c, notes) = Config::parse("[mouse]\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.mouse.arcade_aim_sensitivity, 1.0);
        assert!(c.mouse.arcade_aim_position && !c.mouse.arcade_twinshooter_crosshair && !c.mouse.arcade_aim_log);
        assert_eq!(c.mouse.arcade_fire_key, Some(0x01));
        let (c, notes) = Config::parse("[mouse]\narcade_aim_mode = position\narcade_aim_deadzone = 0.2\narcade_twinshooter = crosshair\narcade_fire_key =\narcade_aim_log = on\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert!(c.mouse.arcade_aim_position && c.mouse.arcade_twinshooter_crosshair && c.mouse.arcade_aim_log);
        assert_eq!(c.mouse.arcade_aim_deadzone, 0.2);
        assert_eq!(c.mouse.arcade_aim_smoothing, 35);
        assert_eq!(c.mouse.arcade_stick_wobble, 1.0);
        assert_eq!(c.mouse.arcade_fire_key, None);
        let (c, _) = Config::parse("[mouse]\narcade_aim_smoothing = 3\n");
        assert_eq!(c.mouse.arcade_aim_smoothing, 50); // frames, as first written
        let (c, _) = Config::parse("[mouse]\narcade_aim_smoothing = 90\n");
        assert_eq!(c.mouse.arcade_aim_smoothing, 90);
        let (c, _) = Config::parse("[mouse]\narcade_fire_key = Mouse2\n");
        assert_eq!(c.mouse.arcade_fire_key, Some(0x02));
        let (c, _) = Config::parse("[mouse]\narcade_fire_key = F6\n");
        assert!(c.keys().contains(&key_code("F6").unwrap()));
        let (_, notes) = Config::parse("[mouse]\narcade_aim_mode = fast\n");
        assert_eq!(notes.len(), 1, "{notes:?}");
    }

    #[test]
    fn short_and_hold_parse_and_foot_e_splits_pickup_from_carry() {
        let (c, notes) = Config::parse("[options]\nhold_ms = 250\n[foot]\nE = short:key:F21 short(115-195):key:F22 hold:key:F22\n");
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(c.hold_ms, 250);
        let t = c.lookup(&c.chain("foot", false), key_code("E").unwrap()).unwrap();
        assert_eq!(t.len(), 3);
        assert_eq!((t[0].short, t[0].hold, t[0].window, &t[0].what), (true, false, (0, 0), &What::Key(key_code("F21").unwrap())));
        assert_eq!((t[1].short, t[1].hold, t[1].window, &t[1].what), (true, false, (115, 195), &What::Key(key_code("F22").unwrap())));
        assert_eq!((t[2].short, t[2].hold, t[2].window, &t[2].what), (false, true, (0, 0), &What::Key(key_code("F22").unwrap())));
        let (_, notes) = Config::parse("[foot]\nE = short(200-100):key:F21 hold:tap:JUMP toggle:short:key:F21\n");
        assert_eq!(notes.len(), 3, "{notes:?}");

        // Default bindings: PICKUP (LB) and carry/loot/interact (Y / D-pad right) use separate
        // spare native keys F21 / F22, PROMPT_PAGE_NEXT is on Q (on-foot RB), and [foot] E splits
        // short press vs hold cleanly.
        let (def, notes) = Config::parse(include_str!("../../../config/truekeys.ini"));
        assert!(notes.is_empty(), "{notes:?}");
        let on = |a: &str| -> Vec<u16> { def.keybind.iter().filter(|(n, _)| n == a).map(|&(_, k)| k).collect() };
        assert_eq!(on("PICKUP"), [key_code("F21").unwrap()]);
        for a in ["CONTEXT", "CONTEXT_Y", "LOOT", "LOOT2", "TALK", "DYNAMIC_SCENARIO"] {
            assert_eq!(on(a), [key_code("F22").unwrap()], "{a}");
        }
        assert_eq!(on("PROMPT_PAGE_NEXT"), [key_code("Q").unwrap()]);
        let foot_e = def.lookup(&def.chain("foot", false), key_code("E").unwrap()).expect("[foot] E");
        assert!(foot_e.iter().any(|t| t.short && t.what == What::Key(key_code("F21").unwrap())));
        assert!(foot_e.iter().any(|t| t.hold && t.what == What::Key(key_code("F22").unwrap())));
        assert!(!foot_e.iter().any(|t| t.hold && t.what == What::Key(key_code("F21").unwrap())));
    }

    #[test]
    fn extra_option_uses_the_configured_menu_alias() {
        let default = include_str!("../../../config/truekeys.ini");
        assert_eq!(Config::parse(default).0.menu_extra_alias(), Some(0x09));
        let custom = default.replace("Tab = key:Y", "G = key:Y");
        assert_eq!(Config::parse(&custom).0.menu_extra_alias(), Some(0x47));
        assert_eq!(Config::parse(&custom.replace("G = key:Y", "G =")).0.menu_extra_alias(), None);
    }

    #[test]
    fn key_names_round_trip() {
        for n in ["W", "7", "F10", "Mouse2", "WheelUp", "LShift", "Num8", "Period"] {
            assert_eq!(key_name(key_code(n).unwrap()), n);
        }
    }
}
