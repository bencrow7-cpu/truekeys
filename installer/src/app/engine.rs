//! Saving truekeys.ini safely. truekeys reads the file again within a second while the game runs,
//! except its [native] lines, which are set up when the game starts (changing them mid-game can
//! crash it). So while the game runs a save writes the new file with the old [native] section and
//! holds the new one back until the game has closed. Every write is preceded by a backup and is
//! atomic, with a read-back check.
use std::path::{Path, PathBuf};

use super::files::{atomic_write, read_text};
use super::backups;
use crate::editor::swap;

/// What to write and how.
#[derive(Clone)]
pub struct Request {
    pub folder: PathBuf,
    pub text: String,
    /// What the change is ("Bindings", a profile's name, "Backup"): in backups' names and notes.
    pub label: String,
    pub running: bool,
    pub backups_dir: PathBuf,
    pub backups_keep: usize,
}

/// What happened.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub label: String,
    /// False when the file already said this.
    pub changed: bool,
    pub written: Option<(PathBuf, String)>,
    /// The full new text, when its [native] part waits for the game to close.
    pub staged: Option<String>,
    /// [native] key = action pairs added / removed by the waiting part.
    pub native_added: Vec<String>,
    pub native_removed: Vec<String>,
    pub error: Option<String>,
}

impl Outcome {
    /// One sentence for the user, and whether it is good news.
    pub fn describe(&self) -> (String, bool) {
        let n = &self.label;
        if let Some(e) = &self.error {
            return (format!("{n}: {e}"), false);
        }
        if !self.changed && self.staged.is_none() {
            return (format!("{n}: already in place."), true);
        }
        let waiting = self.native_added.len() + self.native_removed.len();
        let t = if self.staged.is_some(){
            format!("{n}: saved. {waiting} native key change{} pending until CNF closes.",plural(waiting))
        } else {format!("{n}: saved and verified on disk.")};
        (t, true)
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

/// Writes `req.text` to the game folder's truekeys.ini (see the module notes).
pub fn apply(req: &Request) -> Outcome {
    let mut out = Outcome { label: req.label.clone(), ..Default::default() };
    let ini = req.folder.join(crate::core::INI);
    #[cfg(windows)]
    if let Some(local)=std::env::var_os("LOCALAPPDATA"){
        if let Ok(path)=std::fs::read_to_string(PathBuf::from(local).join("cnf/game.txt")){
            let selected=std::path::Path::new(path.trim_start_matches('\u{feff}').trim().trim_matches('"'));
            if selected.is_file() && selected.file_name().is_some_and(|x|x.eq_ignore_ascii_case("game_scarlett_master.exe")) &&
              selected.parent().and_then(|d| d.canonicalize().ok())!=req.folder.canonicalize().ok(){
                out.error=Some("CNF selected a different game folder. Check files on Install before saving.".into());return out
            }
        }
    }
    if req.text.len() > 1<<20 {out.error=Some("The runtime cannot load an INI over 1 MiB.".into());return out}
    let current = read_text(&ini);
    if current.is_none() && ini.exists() {out.error=Some("Cannot read the current INI. Save cancelled.".into());return out}
    let (_,notes)=crate::runtime_config::Config::parse(&req.text);
    if !notes.is_empty(){
        let (_,previous)=crate::runtime_config::Config::parse(current.as_deref().unwrap_or(""));
        if let Some(problem)=notes.iter().find(|n|!previous.contains(n)){
            out.error=Some(format!("Runtime parser rejected the edit. {problem}"));return out
        }
    }
    let plan = swap::plan_swap(current.as_deref(), &req.text, req.running);
    out.staged = plan.staged.clone();
    (out.native_added, out.native_removed) = plan.diff.clone();
    out.changed = current.as_deref() != Some(plan.write.as_str());
    if !out.changed {
        out.written = current.map(|text| (ini, text));
        return out;
    }
    if current.is_some() {
        if let Err(e) = backups::create(&ini, &req.backups_dir, &format!("before-{}", req.label)) {
            out.error = Some(format!("couldn't back up truekeys.ini first ({e}); nothing was written"));
            return out;
        }
        backups::prune(&req.backups_dir, req.backups_keep);
    }
    if let Err(e) = atomic_write(&ini, plan.write.as_bytes()) {
        out.error = Some(if e.kind() == std::io::ErrorKind::PermissionDenied {
            "Windows wouldn't let the app write truekeys.ini (a game in Program Files may need the app run as administrator)".into()
        } else {
            format!("couldn't write truekeys.ini ({e})")
        });
        return out;
    }
    match std::fs::read(&ini) {
        Ok(bytes) if bytes==plan.write.as_bytes()=>out.written=Some((ini,plan.write)),
        _=>out.error=Some("Could not verify truekeys.ini. Check the file before continuing.".into()),
    }
    out
}

/// The [native] changes waiting for the game to close: kept in the app's data folder.
pub fn pending_path(data_dir: &Path) -> PathBuf {
    data_dir.join("pending.ini")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup(name: &str) -> (PathBuf, Request) {
        let d = std::env::temp_dir().join(format!("truekeys-test-engine-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("game")).unwrap();
        let req = Request {
            folder: d.join("game"),
            text: String::new(),
            label: "Bindings".into(),
            running: false,
            backups_dir: d.join("backups"),
            backups_keep: 10,
        };
        (d, req)
    }

    const OLD: &str = "[native]\nSpace = JUMP\n\n[foot]\nW = MOVE_UD*-1\n";
    const NEW: &str = "[native]\nLShift = JUMP\n\n[foot]\nW = MOVE_UD*-1\nS = MOVE_UD\n";

    #[test]
    fn closed_game_gets_the_whole_file_after_a_backup() {
        let (d, mut req) = setup("closed");
        std::fs::write(req.folder.join("truekeys.ini"), OLD).unwrap();
        req.text = NEW.into();
        let out = apply(&req);
        assert!(out.error.is_none() && out.changed && out.staged.is_none());
        assert_eq!(std::fs::read_to_string(req.folder.join("truekeys.ini")).unwrap(), NEW);
        assert_eq!(backups::list(&req.backups_dir).len(), 1);
        assert!(out.describe().1);
        // The same text again: nothing written, no new backup.
        let again = apply(&req);
        assert!(!again.changed);
        assert_eq!(backups::list(&req.backups_dir).len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn running_game_keeps_native_and_stages_it() {
        let (d, mut req) = setup("running");
        std::fs::write(req.folder.join("truekeys.ini"), OLD).unwrap();
        req.text = NEW.into();
        req.running = true;
        let out = apply(&req);
        let written = std::fs::read_to_string(req.folder.join("truekeys.ini")).unwrap();
        assert!(written.contains("Space = JUMP") && written.contains("S = MOVE_UD"), "{written}");
        assert_eq!(out.staged.as_deref(), Some(NEW));
        assert!(out.describe().0.contains("pending"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn pressure_save_live_and_cold() {
        let (d,mut req)=setup("pressure");
        let p=req.folder.join("truekeys.ini");
        let orig=crate::editor::default_ini();
        std::fs::write(&p,orig).unwrap();
        for (live,k) in [(true,"0"),(false,"P")]{
            req.running=live;
            req.text=orig.replace("pressure_key = P",&format!("pressure_key = {k}"));
            let out=apply(&req);
            assert!(out.error.is_none() && out.staged.is_none(),"{out:?}");
            let text=std::fs::read_to_string(&p).unwrap();
            assert_eq!(text,req.text);
            let (cfg,notes)=crate::runtime_config::Config::parse(&text);
            assert!(notes.is_empty());
            assert_eq!(cfg.pressure_key,crate::runtime_config::key_code(k));
        }
        req.text=orig.replace("pressure_key = P","pressure_key = BogusKey");
        assert!(apply(&req).error.is_some());
        assert_eq!(std::fs::read_to_string(&p).unwrap(),orig);
        std::fs::remove_dir_all(d).unwrap();
    }
}
