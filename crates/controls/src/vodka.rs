//! VODKA (a larp-based host) has a keyboard and mouse mode of its own: a pretend controller from the
//! keys, mouse look, its own game-action bindings and key prompts. They change the same places in
//! the game as truekeys, so with truekeys they have to be off. One line of VODKA's bindings file
//! does that: `Enabled = 0`.
//!
//! The installer's VODKA option writes that line into the game folder's `bindings.ini` (where VODKA
//! keeps it unless told otherwise) and puts `vodka = on` in truekeys.ini. VODKA's launcher can use
//! another file (a path picked in its settings, or its data folder's when the game folder isn't
//! writable); it always hands the game the file it uses in `LARP_MNK_BINDINGS`. So at start the
//! plug-in reads that file: with `vodka = on` and the mode still on there, it writes the line and
//! asks for one restart (VODKA reads the file before any game DLL runs). Without `vodka = on` it only
//! says in the log that the two fight.
//!
//! The edit: the last `Enabled` line (VODKA takes the last) becomes `Enabled = 0`, with a comment
//! holding the line that was there (`# truekeys; before: Enabled = 1`), or a new first line when
//! there was none (`before: not set`). VODKA drops everything after a `#`. Putting back restores
//! the old line exactly; with `vodka = off` again the plug-in does that itself. The installer
//! (installer/src/vodka.rs) writes and undoes the same lines.

use alloc::string::String;
use alloc::vec::Vec;

pub const NOTE: &str = "# truekeys; before: ";
pub const UNSET: &str = "not set";

/// VODKA's on / off words (its `parse_flag`); `None`: neither.
pub fn flag(value: &str) -> Option<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// The last `Enabled` line: its index and value (without a comment), if any.
fn enabled_line(lines: &[&str]) -> Option<(usize, String)> {
    lines.iter().enumerate().rev().find_map(|(i, l)| {
        let code = l.split('#').next().unwrap_or("").trim();
        let (k, v) = code.split_once('=')?;
        k.trim().eq_ignore_ascii_case("Enabled").then(|| (i, String::from(v.trim())))
    })
}

/// Whether VODKA's own keyboard mode is on in this file (it is unless a line says otherwise).
pub fn mode_on(text: &str) -> bool {
    let lines: Vec<&str> = text.trim_start_matches('\u{FEFF}').lines().collect();
    enabled_line(&lines).is_none_or(|(_, v)| flag(&v) != Some(false))
}

/// The file with VODKA's own keyboard mode off; `None` when it is off already.
pub fn switch_off(text: &str) -> Option<String> {
    if !mode_on(text) {
        return None;
    }
    let bom = if text.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text[bom.len()..].lines().map(String::from).collect();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    match enabled_line(&refs) {
        Some((i, _)) => lines[i] = alloc::format!("Enabled = 0  {NOTE}{}", lines[i].trim_end()),
        None => lines.insert(0, alloc::format!("Enabled = 0  {NOTE}{UNSET}")),
    }
    let mut out = String::from(bom);
    for l in lines {
        out.push_str(&l);
        out.push_str(eol);
    }
    Some(out)
}

/// The file with truekeys' lines put back as they were (`None`: none of ours in it).
pub fn switch_back(text: &str) -> Option<String> {
    if !text.contains(NOTE) {
        return None;
    }
    let bom = if text.starts_with('\u{FEFF}') { "\u{FEFF}" } else { "" };
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::from(bom);
    for l in text[bom.len()..].lines() {
        match l.split_once(NOTE) {
            Some((_, before)) if before.trim() == UNSET => {}
            Some((_, before)) => {
                out.push_str(before);
                out.push_str(eol);
            }
            None => {
                out.push_str(l);
                out.push_str(eol);
            }
        }
    }
    Some(out)
}

/// Where VODKA looks for its bindings file without `LARP_MNK_BINDINGS`, in its order (its
/// `resolve_bindings_path`): the folder above a `bin` one, its exe's folder, then `larp` in its data
/// folder. Empty when the host's exe isn't VODKA's: another host's file is left alone.
pub fn own_files(exe: &[u16], data: Option<&[u16]>) -> Vec<Vec<u16>> {
    let sep = |c: &u16| *c == u16::from(b'\\') || *c == u16::from(b'/');
    let low = |s: &[u16]| String::from_utf16_lossy(s).to_ascii_lowercase();
    let Some(cut) = exe.iter().rposition(sep) else { return Vec::new() };
    let name = low(&exe[cut + 1..]);
    if !matches!(name.as_str(), "vodka.exe" | "vodka-continued.exe") {
        return Vec::new();
    }
    let dir = &exe[..cut];
    let file = |dir: &[u16], tail: &str| dir.iter().copied().chain(tail.encode_utf16()).collect::<Vec<u16>>();
    let mut out = Vec::new();
    if let Some(up) = dir.iter().rposition(sep).filter(|&i| low(&dir[i + 1..]) == "bin") {
        out.push(file(&dir[..up], "\\bindings.ini"));
    }
    out.push(file(dir, "\\bindings.ini"));
    // Do not infer a writable data file relative to the launcher's working directory.
    let absolute = |d: &&[u16]| {
        let Ok(s) = String::from_utf16(d) else { return false };
        let b = s.as_bytes();
        b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/')
            && !s[3..].contains([':', '\0']) && !s[3..].split(['\\', '/']).any(|part| part.ends_with(['.', ' ']))
    };
    if let Some(d) = data.filter(absolute) {
        let end = d.iter().rposition(|c| !sep(c)).map_or(0, |i| i + 1);
        out.push(file(&d[..end], "\\larp\\bindings.ini"));
    }
    out
}

/// A generic bindings.ini or an invalid Enabled setting is not enough evidence.
fn stock_bindings(text: &str) -> bool {
    let (mut aim, mut controls) = (false, false);
    for line in text.trim_start_matches('\u{feff}').lines() {
        let code = line.split('#').next().unwrap_or("").trim();
        let Some((name, value)) = code.split_once('=') else { continue };
        let key = name.trim();
        if flag(value).is_none() {
            if key.eq_ignore_ascii_case("Enabled") {
                return false;
            }
            continue;
        }
        aim |= key.eq_ignore_ascii_case("NativeAim");
        controls |= ["KeyboardDriving", "NativeActions", "AircraftTenkeyless", "WheelWeaponSwitch"]
            .iter().any(|k| key.eq_ignore_ascii_case(k));
    }
    aim && controls
}

/// A launcher may create an empty custom profile or use keys from another VODKA
/// version. Reject obvious mismatches without keeping a second list of supported keys.
fn flat_profile(text: &str) -> bool {
    text.trim_start_matches('\u{feff}').lines().all(|line| {
        let code = line.split('#').next().unwrap_or("").trim();
        code.is_empty() || code.split_once('=').is_some_and(|(name, value)| {
            let key = name.trim();
            !key.is_empty() && !key.starts_with('[') && (!key.eq_ignore_ascii_case("Enabled") || flag(value).is_some())
        })
    })
}

fn disabled(mnk: Option<&str>, mousse: Option<&str>) -> bool {
    mnk.and_then(flag) == Some(false) || matches!(mousse, Some("keys" | "pad"))
}

/// Fall through only on a confirmed missing file. An inaccessible higher
/// priority file is not permission to change a different profile.
fn first_file(files: Vec<Vec<u16>>, mut probe: impl FnMut(&[u16]) -> Option<bool>) -> Option<Vec<u16>> {
    for f in files {
        if probe(&f)? {
            return Some(f);
        }
    }
    None
}


/// The in-game note after switching VODKA's mode off.
pub const RESTART_NOTE: &str = "VODKA's own keyboard mode was on: truekeys switched it off. Restart the game once.";

/// What the start-up check found (for the log and the in-game note).
#[derive(Debug, PartialEq)]
pub enum Found {
    /// Not started by VODKA's launcher (no `LARP_MNK_BINDINGS`), or `LARP_MNK=0` has the mode off.
    NoFile,
    Unchecked,
    /// The mode is off in the file.
    Off,
    /// The mode was on; switched off in the file: it takes effect from the next start.
    SwitchedOff,
    /// The mode is on, and truekeys isn't set up for VODKA (or couldn't write the file).
    On,
}

/// The start-up check: `vodka`: the `vodka = on` option. Returns what it found and a log line.
#[cfg(all(not(test), feature = "lmb"))]
pub fn check(_vodka: bool) -> (Found, String) {
    (Found::NoFile, String::from("LMB: VODKA configuration integration disabled for this runtime"))
}

#[cfg(all(not(test), not(feature = "lmb")))]
pub fn check(vodka: bool) -> (Found, String) {
    // R38: the verified LMB profile owns no native keyboard hooks. Never edit
    // VODKA bindings in a process matching this profile, even if a stale
    // VODKA environment variable is present.
    let profile = [("LARP_CONTROLS", "pad"), ("LARP_MAP_MOUSE", "0"),
        ("LARP_PROMPTS", "xbox"), ("LARP_VEHICLE_AUTO_CENTER", "on")];
    let matches = |name: &str, expected: &str| host::sys::env_var(name)
        .is_some_and(|v| String::from_utf16_lossy(&v).trim().eq_ignore_ascii_case(expected));
    if profile.iter().all(|(name, expected)| matches(name, expected))
        && (matches("LARP_MOUSE_CAMERA", "off") || host::sys::env_var("LARP_MOUSE_CAMERA").is_none())
    {
        return (Found::NoFile, String::from("R38 SHARED: LMB-compatible pad profile detected; VODKA configuration untouched; host_pad follows shared INI"));
    }
    let env = |k| host::sys::env_var(k).and_then(|v| String::from_utf16(&v).ok());
    if disabled(env("LARP_MNK").as_deref(), env("VODKA_MOUSSE_INPUT").as_deref()) {
        return (Found::NoFile, String::from("VODKA: stock keyboard mode is disabled by the host"));
    }
    let given = host::sys::env_var("LARP_MNK_BINDINGS").filter(|v| !v.is_empty());
    let direct = given.is_none();
    let own = || {
        let data = host::sys::env_var("LARP_DATA_DIR").or_else(|| host::sys::env_var("LOCALAPPDATA"));
        first_file(own_files(&host::sys::process_exe(), data.as_deref()), |f| {
            host::sys::regular_file(&host::sys::WidePath::from_units(f))
        })
    };
    let Some(units) = given.or_else(own) else {
        return (Found::NoFile, String::from("VODKA: no confirmed bindings file. Check Enabled in the active profile or set LARP_MNK_BINDINGS."));
    };
    let shown = String::from_utf16_lossy(&units);
    let name = shown.rsplit(['\\', '/']).next().unwrap_or("").trim_end_matches([' ', '.']);
    let path = host::sys::WidePath::from_units(&units);
    let skipped = || (Found::Unchecked, alloc::format!("VODKA: could not safely verify {shown}; no settings replaced."));
    if name.eq_ignore_ascii_case("truekeys.ini") || host::sys::regular_file(&path) != Some(true) { return skipped(); }
    let Some((_, size)) = host::sys::file_stamp(&path) else { return skipped(); };
    if size > 1 << 20 { return skipped(); }
    let Some(bytes) = host::sys::read_file(&path, 1 << 20) else { return skipped(); };
    if bytes.len() as u64 != size { return skipped(); }
    let Ok(text) = core::str::from_utf8(&bytes) else { return skipped(); };
    if !flat_profile(text) || (direct && !stock_bindings(text)) { return skipped(); }
    let save = |new: &str| host::sys::write_existing_checked(&path, &bytes, new.as_bytes());
    if !vodka {
        // Set up for VODKA before and not now: its file as it was.
        if let Some(old) = switch_back(text) {
            let l = if save(&old) {
                alloc::format!("VODKA: vodka = off, so its own keyboard mode setting is back as it was ({shown}); restart the game for it to apply")
            } else {
                alloc::format!("VODKA WARNING: vodka = off, but {shown} couldn't be written to put its Enabled line back")
            };
            return (Found::NoFile, l);
        }
    }
    if !mode_on(text) {
        return (Found::Off, alloc::format!("VODKA: its own keyboard mode is off ({shown})"));
    }
    if !vodka {
        return (
            Found::On,
            alloc::format!(
                "VODKA WARNING: its own keyboard and mouse mode is on ({shown}) and fights truekeys' keys and mouse: run the truekeys installer with the VODKA option, or put Enabled = 0 in that file"
            ),
        );
    }
    let new = switch_off(text).unwrap_or_default();
    if save(&new) {
        (Found::SwitchedOff, alloc::format!("VODKA: its own keyboard mode was on; switched off in {shown} (Enabled = 0): restart the game once for it to apply"))
    } else {
        (Found::On, alloc::format!("VODKA WARNING: its own keyboard mode is on and {shown} couldn't be written: put Enabled = 0 in it by hand"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_vodkas_file_without_its_launcher() {
        let w = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        let files = |exe: &str, data: Option<&str>| {
            own_files(&w(exe), data.map(w).as_deref()).iter().map(|f| String::from_utf16(f).unwrap()).collect::<Vec<_>>()
        };
        // Americas Launcher: beside the exe it built, then VODKA's data folder.
        assert_eq!(
            files(r"C:\Jeux é\vodka\target\release\vodka.exe", Some(r"C:\Local\")),
            [r"C:\Jeux é\vodka\target\release\bindings.ini", r"C:\Local\larp\bindings.ini"]
        );
        // A package with the exe in bin: the package's own folder first.
        assert_eq!(files(r"D:\V\BIN\Vodka.EXE", None), [r"D:\V\bindings.ini", r"D:\V\BIN\bindings.ini"]);
        assert_eq!(files("D:/V/vodka-continued.exe", Some("")), [r"D:/V\bindings.ini"]);
        // Other hosts and unknown paths: nothing of theirs is touched.
        for exe in [r"D:\lmb\larp.exe", r"D:\vodka\game.exe", r"D:\V\vodka-launcher.exe", r"D:\V\vodka-other.exe", "vodka.exe", ""] {
            assert!(files(exe, Some(r"C:\Local")).is_empty(), "{exe}");
        }
    }

    #[test]
    fn explicit_paths_keep_empty_or_custom_layouts_but_skip_other_file_formats() {
        for profile in ["", "# new", "\u{feff}Enabled = 1", "Sprint = Shift\nA = ", "NewAction = Q\n"] {
            assert!(flat_profile(profile));
        }
        for bad in ["[options]\nEnabled = 1", "[render]\nNativeAim=1\nKeyboardDriving=1",
            "Enabled = ?", "not a setting", "= missing name"] {
            assert!(!flat_profile(bad));
        }
    }

    #[test]
    fn only_use_recognized_files_and_stop_at_an_unreadable_parent() {
        let w = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        for data in ["relative", r"C:relative", r"C:\Data\..\Other", r"\\server\share"] {
            assert_eq!(own_files(&w(r"C:\V\vodka.exe"), Some(&w(data))).len(), 1);
        }
        let files = own_files(&w(r"C:\V\bin\vodka.exe"), None);
        assert_eq!(first_file(files.clone(), |p| if p == files[0] { None } else { Some(true) }), None);
        assert_eq!(first_file(files.clone(), |p| Some(p == files[1])), Some(files[1].clone()));
        assert!(stock_bindings("# custom\nNativeAim = yes\nKeyboardDriving = 0"));
        for bad in ["", "Enabled = 1", "NativeAim = 1", "NativeAim = 1\nNativeActions = 1\nEnabled = ?"] {
            assert!(!stock_bindings(bad));
        }
        assert!(disabled(Some("off"), None));
        assert!(disabled(None, Some("keys")));
        assert!(disabled(None, Some("pad")));
        assert!(!disabled(None, None));
    }

    fn round(text: &str) -> String {
        let off = switch_off(text).expect("was on");
        assert!(!mode_on(&off), "{off}");
        assert_eq!(switch_off(&off), None, "a second time changes nothing");
        assert_eq!(switch_back(&off).as_deref(), Some(text), "{off}");
        off
    }

    #[test]
    fn the_mode_goes_off_and_back() {
        let off = round("Sensitivity = 0.135\nEnabled = 1\nMoveUp = W\n");
        assert_eq!(off, "Sensitivity = 0.135\nEnabled = 0  # truekeys; before: Enabled = 1\nMoveUp = W\n");
        // No Enabled line: VODKA's default is on.
        let off = round("MoveUp = W\n");
        assert!(off.starts_with("Enabled = 0  # truekeys; before: not set\n"));
        round("");
        // Windows line ends and a byte order mark stay.
        let off = round("\u{FEFF}Enabled = on # mine\r\nA = Space\r\n");
        assert!(off.starts_with("\u{FEFF}Enabled = 0") && off.contains("\r\nA = Space\r\n"));
    }

    #[test]
    fn the_last_enabled_counts() {
        assert!(!mode_on("Enabled = 1\nenabled = OFF\n"));
        assert!(mode_on("Enabled = 0\nENABLED = yes\n"));
        let off = round("Enabled = 0\nEnabled = 1\n");
        assert!(off.starts_with("Enabled = 0\nEnabled = 0  # truekeys"));
    }

    #[test]
    fn the_users_own_off_stays() {
        let mine = "Enabled = 0 # I use truekeys\n";
        assert_eq!(switch_off(mine), None);
        assert_eq!(switch_back(mine), None);
        // A comment mentioning Enabled is not a line of it.
        assert!(mode_on("# Enabled = 0\nMoveUp = W\n"));
    }
}
