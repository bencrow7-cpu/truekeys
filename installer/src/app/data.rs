//! Where the app keeps its own files, and its settings.
//!
//! Everything the app keeps (settings, presets, backups, waiting [native] changes) is in a
//! `truekeys-data` folder beside the program, and nowhere else. Settings are one small
//! `settings.ini` of `name = value` lines; anything missing or unreadable falls back to the default.

use std::path::{Path, PathBuf};

use super::files::atomic_write;

/// The app's data folder: `truekeys-data` beside the program (made on first write).
pub fn data_dir() -> PathBuf {
    // Debug builds: TRUEKEYS_DATA=<folder> instead (the snapshot scripts use their own).
    #[cfg(debug_assertions)]
    if let Some(d) = std::env::var_os("TRUEKEYS_DATA") {
        return PathBuf::from(d);
    }
    let beside = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf));
    beside.unwrap_or_else(|| PathBuf::from(".")).join("truekeys-data")
}

/// The app's settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// The game folder (the one with the game's exe and truekeys.ini). Shared by every tab.
    pub game_folder: String,
    /// Installer UI preference (0 VODKA, 1 LMB, 2 both); not a runner setting.
    pub runner_mode: u8,
    pub lmb_folder: String,
    pub vodka_exe: String,
    /// After a save while the game runs, wait for truekeys to read the file and report.
    pub verify_swap: bool,
    /// Put the old file back when truekeys reports problem lines in the new one.
    pub auto_rollback: bool,
    /// How many backups of truekeys.ini to keep.
    pub backups_keep: usize,
    /// Global hotkeys: next profile, and put back the newest backup. Empty: none.
    pub cycle_hotkey: String,
    pub panic_hotkey: String,
    /// The profile applied last (its id), for the profile menu and cycling.
    pub active_profile: String,
    /// [native] changes waiting for the game to close: what they came from, and since when (unix
    /// seconds). The text waits in `pending.ini`.
    pub pending_label: String,
    pub pending_since: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            game_folder: String::new(),
            runner_mode: 0,
            lmb_folder: String::new(),
            vodka_exe: String::new(),
            verify_swap: true,
            auto_rollback: true,
            backups_keep: 60,
            cycle_hotkey: "Alt+F1".into(),
            panic_hotkey: "Ctrl+Alt+F12".into(),
            active_profile: String::new(),
            pending_label: String::new(),
            pending_since: 0,
        }
    }
}

fn on(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "on" | "true" | "1" | "yes" => Some(true),
        "off" | "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

impl Settings {
    /// Reads `name = value` lines; unknown names and bad values are ignored.
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            match k {
                "game_folder" => s.game_folder = v.to_string(),
                "runner_mode" => s.runner_mode = v.parse::<u8>().ok().filter(|n| super::runner_modes::valid(*n)).unwrap_or(0),
                "lmb_folder" => s.lmb_folder = v.to_string(),
                "vodka_exe" => s.vodka_exe = v.to_string(),
                "verify_swap" => s.verify_swap = on(v).unwrap_or(s.verify_swap),
                "auto_rollback" => s.auto_rollback = on(v).unwrap_or(s.auto_rollback),
                "backups_keep" => s.backups_keep = v.parse::<usize>().map(|n| n.clamp(5, 500)).unwrap_or(s.backups_keep),
                "cycle_hotkey" => s.cycle_hotkey = v.to_string(),
                "panic_hotkey" => s.panic_hotkey = v.to_string(),
                "active_profile" => s.active_profile = v.to_string(),
                "pending_label" => s.pending_label = v.to_string(),
                "pending_since" => s.pending_since = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        s
    }

    pub fn text(&self) -> String {
        let b = |v: bool| if v { "on" } else { "off" };
        format!(
            "# truekeys app settings (the app rewrites this file)\n\
             game_folder = {}\nrunner_mode = {}\nlmb_folder = {}\nvodka_exe = {}\nverify_swap = {}\nauto_rollback = {}\nbackups_keep = {}\n\
             cycle_hotkey = {}\npanic_hotkey = {}\nactive_profile = {}\npending_label = {}\npending_since = {}\n",
            self.game_folder,
            self.runner_mode,
            self.lmb_folder.replace(['\r', '\n'], " "),
            self.vodka_exe.replace(['\r', '\n'], " "),
            b(self.verify_swap),
            b(self.auto_rollback),
            self.backups_keep,
            self.cycle_hotkey,
            self.panic_hotkey,
            self.active_profile,
            self.pending_label.replace(['\r', '\n'], " "),
            self.pending_since
        )
    }

    pub fn load(dir: &Path) -> Settings {
        std::fs::read_to_string(dir.join("settings.ini")).map(|t| Settings::parse(&t)).unwrap_or_default()
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        atomic_write(&dir.join("settings.ini"), self.text().as_bytes())
    }

    /// Shared guard for runner target selection and registration. Empty folders
    /// are handled separately by the directory/registration checks.
    pub fn pending_target_compatible(&self, path: &str) -> bool {
        self.pending_label.is_empty() || self.game_folder.is_empty() || self.game_folder == path.trim()
    }

    /// Register a verified target without silently redirecting queued native edits to another game.
    pub fn register_game_folder(&mut self, path: &str) -> Result<(), &'static str> {
        let path = path.trim();
        if path.is_empty() { return Err("No verified game folder."); }
        if !self.pending_target_compatible(path) {
            return Err("Finish or discard the pending native binding changes before switching game folders.");
        }
        self.game_folder = path.to_owned();
        Ok(())
    }

    /// truekeys.ini in the game folder (None without a folder).
    pub fn ini_path(&self) -> Option<PathBuf> {
        let f = self.game_folder.trim();
        (!f.is_empty()).then(|| Path::new(f).join(crate::core::INI))
    }
}

/// Seconds since 1970 (for "since" stamps).
pub fn unix_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_lives_beside_the_program() {
        if std::env::var_os("TRUEKEYS_DATA").is_none() {
            let exe = std::env::current_exe().unwrap();
            assert_eq!(data_dir(), exe.parent().unwrap().join("truekeys-data"));
        }
    }

    #[test]
    fn r42_settings_runner_and_shared_path_round_trip() {
        let mut s = Settings::default();
        s.runner_mode = 2;
        s.lmb_folder = r"I:\LMB".into();
        s.vodka_exe = r"I:\VODKA\launcher.exe".into();
        s.register_game_folder(r"I:\Shared game").unwrap();
        let back = Settings::parse(&s.text());
        assert_eq!(back, s);
        assert_eq!(back.ini_path(), Some(Path::new(r"I:\Shared game").join(crate::core::INI)));
        assert_eq!(Settings::parse("runner_mode = 7").runner_mode, 0);
        assert_eq!(Settings::parse("game_folder = old").runner_mode, 0);
    }

    #[test]
    fn r42_settings_persist_to_installer_data_directory() {
        let dir = std::env::temp_dir().join(format!("trukey-r42-settings-{}-{}", std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        let mut s = Settings::default();
        s.runner_mode = 2;
        s.lmb_folder = "runner".into();
        s.register_game_folder("shared").unwrap();
        s.save(&dir).unwrap();
        let loaded = Settings::load(&dir);
        assert_eq!(loaded, s);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn r42_registration_preserves_pending_target_and_rejects_empty() {
        let mut s = Settings::default();
        assert!(s.register_game_folder("  ").is_err());
        s.register_game_folder("original").unwrap();
        s.pending_label = "Pending native binding".into();
        assert!(s.register_game_folder("other").is_err());
        assert_eq!(s.game_folder, "original");
        assert!(s.register_game_folder("original").is_ok());
    }

    #[test]
    fn settings_round_trip_and_defaults() {
        let mut s = Settings::default();
        s.game_folder = r"C:\Games\GTA6".into();
        s.auto_rollback = false;
        s.backups_keep = 20;
        s.pending_label = "Driving\n(native part)".into();
        let back = Settings::parse(&s.text());
        assert_eq!(back.game_folder, s.game_folder);
        assert!(!back.auto_rollback);
        assert_eq!(back.backups_keep, 20);
        assert_eq!(back.pending_label, "Driving (native part)");
        let odd = Settings::parse("backups_keep = 1\nverify_swap = maybe\nnonsense\n");
        assert_eq!(odd.backups_keep, 5);
        assert!(odd.verify_swap);
    }
}
