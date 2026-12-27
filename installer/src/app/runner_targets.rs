//! A runner operation owns a snapshot of the requested paths. Keep the legacy
//! settings format and shared game registration policy in one place; views
//! must not persist editable fields after an asynchronous verification.
use std::path::Path;
use super::data::Settings;

#[derive(Clone, Debug, PartialEq, Eq)]
enum RunnerPaths {
    Vodka { executable: String },
    Shared { runner: String, executable: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerTarget {
    game: String,
    paths: RunnerPaths,
}

impl RunnerTarget {
    pub fn vodka(game: &str, executable: &str) -> Self {
        Self { game: game.trim().into(), paths: RunnerPaths::Vodka { executable: executable.trim().into() } }
    }

    pub fn shared(runner: &str, game: &str, executable: &str) -> Self {
        Self { game: game.trim().into(), paths: RunnerPaths::Shared {
            runner: runner.trim().into(), executable: executable.trim().into(),
        } }
    }

    /// Only inspection of the identical editable paths authorizes using that
    /// result. Changing either path invalidates the view's previous readiness.
    pub fn matches_vodka(inspected: Option<&Self>, game: &str, executable: &str) -> bool {
        inspected == Some(&Self::vodka(game, executable))
    }

    pub fn game(&self) -> &str { &self.game }
    pub fn game_path(&self) -> &Path { Path::new(&self.game) }
    pub fn vodka_exe(&self) -> &str {
        match &self.paths {
            RunnerPaths::Vodka { executable } | RunnerPaths::Shared { executable, .. } => executable,
        }
    }
    pub fn shared_runner(&self) -> Option<&Path> {
        match &self.paths {
            RunnerPaths::Shared { runner, .. } => Some(Path::new(runner)),
            RunnerPaths::Vodka { .. } => None,
        }
    }

    /// A directory existing is only a UI readiness condition, not a successful
    /// helper check, ownership decision, or disk verification.
    pub fn shared_directories_present(&self) -> bool {
        !self.game.is_empty() && self.game_path().is_dir()
            && self.shared_runner().is_some_and(|p| !p.as_os_str().is_empty() && p.is_dir())
    }

    /// Called only after a successful existing adapter verification. Validate
    /// the shared game first, so rejecting a pending-target change cannot save
    /// a new launcher or runner path beside the old registered game.
    pub fn apply_registration(&self, settings: &mut Settings) -> Result<(), &'static str> {
        settings.register_game_folder(&self.game)?;
        if let RunnerPaths::Shared { runner, .. } = &self.paths {
            settings.lmb_folder = runner.clone();
        }
        settings.vodka_exe = self.vodka_exe().to_owned();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r53_vodka_target_check_cannot_authorize_edited_paths() {
        let t = RunnerTarget::vodka("game folder", "launcher.exe");
        assert!(RunnerTarget::matches_vodka(Some(&t), " game folder ", " launcher.exe "));
        assert!(!RunnerTarget::matches_vodka(Some(&t), "other game", "launcher.exe"));
        assert!(!RunnerTarget::matches_vodka(Some(&t), "game folder", "other.exe"));
        assert!(!RunnerTarget::matches_vodka(Some(&t), "", "launcher.exe"));
        assert!(!RunnerTarget::matches_vodka(None, "game folder", "launcher.exe"));
        let shared = RunnerTarget::shared("runner", "game folder", "launcher.exe");
        assert!(!RunnerTarget::matches_vodka(Some(&shared), "game folder", "launcher.exe"));
    }

    #[test]
    fn r51_target_snapshot_preserves_spaces_and_route_specific_paths() {
        let mut edit = String::from(" game folder ");
        let target = RunnerTarget::shared(" runner folder ", &edit, " launcher folder/vodka.exe ");
        edit.clear();
        assert_eq!(target.game(), "game folder");
        assert_eq!(target.shared_runner(), Some(Path::new("runner folder")));
        assert_eq!(target.vodka_exe(), "launcher folder/vodka.exe");
        let vodka = RunnerTarget::vodka(" game folder ", "");
        assert_eq!(vodka.game_path(), Path::new("game folder"));
        assert_eq!(vodka.shared_runner(), None);
        assert_eq!(vodka.vodka_exe(), "");
        assert!(!RunnerTarget::shared("", "", "").shared_directories_present());
    }

    #[test]
    fn r51_target_rejected_registration_leaves_all_settings_unchanged() {
        let mut s = Settings::default();
        s.register_game_folder("original").unwrap();
        s.lmb_folder = "original runner".into();
        s.vodka_exe = "original launcher".into();
        s.pending_label = "Pending native bindings".into();
        s.pending_since = 123;
        let before = s.clone();
        for t in [RunnerTarget::vodka("other", "new launcher"),
                  RunnerTarget::shared("new runner", "other", "new launcher"),
                  RunnerTarget::shared("new runner", "", "new launcher")] {
            assert!(t.apply_registration(&mut s).is_err());
            assert_eq!(s, before);
        }
        assert!(!s.pending_target_compatible("other"));
        assert!(s.pending_target_compatible(" original "));
    }

    #[test]
    fn r51_target_registration_preserves_unrelated_settings_and_legacy_format() {
        let mut s = Settings::default();
        s.runner_mode = 2;
        s.active_profile = "retained".into();
        s.backups_keep = 42;
        RunnerTarget::shared("runner", "game", "launcher").apply_registration(&mut s).unwrap();
        RunnerTarget::vodka("game", "new launcher").apply_registration(&mut s).unwrap();
        assert_eq!(s.lmb_folder, "runner");
        assert_eq!(s.game_folder, "game");
        assert_eq!(s.vodka_exe, "new launcher");
        assert_eq!(s.runner_mode, 2);
        assert_eq!(s.active_profile, "retained");
        assert_eq!(s.backups_keep, 42);
        assert_eq!(Settings::parse(&s.text()), s);
        s.pending_label = "Same target pending".into();
        RunnerTarget::shared("runner2", "game", "").apply_registration(&mut s).unwrap();
        assert_eq!(s.pending_label, "Same target pending");
        assert_eq!(s.lmb_folder, "runner2");
    }
}
