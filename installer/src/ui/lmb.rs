//! R42 shared game runtime and LMB profile setup.
use std::{path::PathBuf, sync::mpsc};
use eframe::egui::{self, RichText};
use super::{theme, Shared};
use crate::app::{data::Settings, runner_adapters::{self, SharedOperation}};
use crate::core::DiskInstallState;

enum Done {
    Disk(Result<DiskInstallState, String>),
    Operation { ok: bool, log: String, register: bool, disk: Result<DiskInstallState, String> },
}

#[derive(Default)]
pub struct LmbTab {
    folder: String,
    game: String,
    vodka_exe: String,
    confirmed_closed: bool,
    log: String,
    job: Option<mpsc::Receiver<Done>>,
    disk: Option<Result<DiskInstallState, String>>,
    disk_requested: bool,
    ok: bool,
}
impl LmbTab {
    pub fn busy(&self) -> bool { self.job.is_some() }

    pub fn from_settings(settings: &Settings) -> Self {
        Self { folder: settings.lmb_folder.clone(), game: settings.game_folder.clone(),
               vodka_exe: settings.vodka_exe.clone(), ..Self::default() }
    }

    pub fn sync_from_settings(&mut self, settings: &Settings) {
        if !settings.game_folder.is_empty() { self.game = settings.game_folder.clone(); }
        if !settings.lmb_folder.is_empty() { self.folder = settings.lmb_folder.clone(); }
        if !settings.vodka_exe.is_empty() { self.vodka_exe = settings.vodka_exe.clone(); }
        self.confirmed_closed = false;
        self.log.clear();
        self.disk = None;
        self.disk_requested = false;
    }

    // Read only: no runner helper, registration, settings writes or runtime heartbeat.
    fn refresh_disk(&mut self, ctx: &egui::Context) {
        let game = PathBuf::from(self.game.trim());
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.job = Some(rx);
        self.disk_requested = true;
        self.disk = None;
        std::thread::spawn(move || {
            let result = runner_adapters::disk_status(&game);
            let _ = tx.send(Done::Disk(result));
            ctx.request_repaint();
        });
    }

    fn run(&mut self, action: &'static str, ctx: &egui::Context) {
        let Some(operation) = SharedOperation::from_flag(action) else {
            self.ok = false;
            self.log = "Unsupported runner operation.".into();
            return;
        };
        let folder = PathBuf::from(self.folder.trim());
        let game = PathBuf::from(self.game.trim());
        let vodka_exe = self.vodka_exe.trim().to_string();
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.job = Some(rx);
        self.log.clear();
        self.confirmed_closed = false;
        self.disk = None;
        self.disk_requested = true;
        std::thread::spawn(move || {
            let result = runner_adapters::run_shared(&folder, &game, &vodka_exe, operation);
            let disk = runner_adapters::disk_status(&game);
            let (ok, log, register) = match result {
                Ok(output) => {
                    let helper_ok = output.status.success();
                    let mut log = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
                    let (ok, register) = runner_adapters::shared_result(operation, helper_ok, &disk);
                    if !operation.non_registering() {
                        log.push_str(if register { "\nShared game folder verified for editor registration." }
                            else { "\nEditor registration not performed: check the operation and disk status." });
                    }
                    (ok, log, register)
                }
                Err(e) => (false, format!("Could not run the bundled LMB helper: {e}. Extract the entire package."), false),
            };
            let message = Done::Operation { ok, log, register, disk };
            let _ = tx.send(message);
            ctx.request_repaint();
        });
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, both: bool, shared: &mut Shared) {
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Ok(Done::Disk(disk)) => { self.disk = Some(disk); self.job = None; }
                Ok(Done::Operation { ok, log, register, disk }) => {
                    self.ok = ok; self.log = log; self.job = None; self.disk = Some(disk);
                    if register {
                        if shared.register_game_folder(&self.game) {
                            shared.settings.lmb_folder = self.folder.trim().to_owned();
                            shared.settings.vodka_exe = self.vodka_exe.trim().to_owned();
                            shared.save_settings();
                            self.log.push_str("\nGame folder registered for Bindings and Settings.");
                        } else {
                            self.ok = false;
                            self.log.push_str("\nEditor registration stopped: resolve pending binding changes first.");
                        }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.ok = false; self.log = "Installer worker did not return a result.".into(); self.job = None; self.disk = Some(Err("No verification result. Refresh to retry.".into())); }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let ctx = ui.ctx().clone();
        if !self.disk_requested && !self.busy() && !shared.busy()
            && !self.game.trim().is_empty() && PathBuf::from(self.game.trim()).is_dir() {
            self.refresh_disk(&ctx);
        }
        let busy = self.busy() || shared.busy();
        super::page(ui, 720.0, |ui| {
            super::logo::show(ui, super::logo::Kind::Install);
            ui.label(RichText::new(if both { "Install for both runners" } else { "Install for Larpmorebetter" }).size(22.0).strong());
            ui.label(theme::muted("One shared game directory for installation, Bindings and Settings."));
            ui.add_space(12.0);
            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::title(ui, "Runner folder", Some("Select the folder containing lmb.toml or the legacy launcher, not the game folder."));
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 100.0;
                    if ui.add_enabled(!busy, egui::TextEdit::singleline(&mut self.folder).hint_text("Larpmorebetter installation folder").desired_width(w)).changed() {
                        self.log.clear();
                        self.confirmed_closed = false;
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Browse…")).clicked() {
                        if let Some(p) = rfd::FileDialog::new().set_title("Larpmorebetter runner folder").pick_folder() {
                            self.folder = p.display().to_string();
                            self.log.clear();
                            self.confirmed_closed = false;
                        }
                    }
                });
                ui.add_space(8.0);
                theme::title(ui, "Shared game folder", Some("Select the game directory used by both runners."));
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 100.0;
                    if ui.add_enabled(!busy, egui::TextEdit::singleline(&mut self.game).hint_text("Game folder").desired_width(w)).changed() {
                        self.confirmed_closed = false; self.log.clear(); self.disk = None; self.disk_requested = false;
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Browse…")).clicked() {
                        if let Some(p) = rfd::FileDialog::new().set_title("Shared game folder").pick_folder() {
                            self.game = p.display().to_string(); self.confirmed_closed = false; self.log.clear();
                            self.disk = None; self.disk_requested = false;
                        }
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    if let Some(disk) = &self.disk {
                        match disk {
                            Ok(s) => { ui.label(RichText::new(s.message()).color(if s.current() { theme::GOOD } else { theme::WARN })); }
                            Err(e) => { ui.label(RichText::new(format!("Disk check failed: {e}")).color(theme::BAD)); }
                        }
                    }
                    if ui.add_enabled(!busy && !self.game.trim().is_empty() && PathBuf::from(self.game.trim()).is_dir(),
                        egui::Button::new("Refresh disk status")).clicked() {
                        self.refresh_disk(&ctx);
                    }
                });
                if both {
                    ui.add_space(8.0);
                    theme::title(ui, "VODKA executable (optional)", Some("Select the executable you actually launch to inspect its adjacent bindings.ini and mod folders; no external file is edited."));
                    ui.horizontal(|ui| {
                        let w = ui.available_width() - 100.0;
                        if ui.add_enabled(!busy, egui::TextEdit::singleline(&mut self.vodka_exe).hint_text("Optional VODKA executable").desired_width(w)).changed() {
                            self.confirmed_closed = false; self.log.clear();
                        }
                        if ui.add_enabled(!busy, egui::Button::new("Browse…")).clicked() {
                            if let Some(p) = rfd::FileDialog::new().set_title("VODKA executable").add_filter("Executable", &["exe"]).pick_file() {
                                self.vodka_exe = p.display().to_string(); self.confirmed_closed = false; self.log.clear();
                            }
                        }
                    });
                }
                ui.label(RichText::new("Close both runners and the game before installing, restoring or cleaning backups.").color(theme::WARN));
                ui.add_enabled(!busy, egui::Checkbox::new(&mut self.confirmed_closed, "The runner and game are closed"));
                let pending_ok = shared.settings.pending_label.is_empty()
                    || shared.settings.game_folder.is_empty()
                    || shared.settings.game_folder == self.game.trim();
                if !pending_ok {
                    ui.label(RichText::new("Resolve pending native binding changes before selecting another game folder.").color(theme::WARN));
                }
                let path_ok = pending_ok && !self.folder.trim().is_empty() && PathBuf::from(self.folder.trim()).is_dir() && !self.game.trim().is_empty() && PathBuf::from(self.game.trim()).is_dir();
                ui.horizontal(|ui| {
                    if ui.add_enabled(!busy && path_ok, egui::Button::new("Check (read-only)")).clicked() {
                        self.run("", &ctx);
                    }
                    if ui.add_enabled(!busy && path_ok && self.confirmed_closed, theme::primary("Install")).clicked() {
                        self.run("--install", &ctx);
                    }
                    if ui.add_enabled(!busy && path_ok && self.confirmed_closed, egui::Button::new("Restore LMB settings")).clicked() {
                        self.run("--restore", &ctx);
                    }
                });
                ui.add_space(8.0);
                if ui.add_enabled(!busy && path_ok && self.confirmed_closed,
                    egui::Button::new("Remove obsolete installation backups"))
                    .on_hover_text("Deletes verified superseded installation snapshots. Keeps the latest restore point, native archives and unrecognized files.").clicked() {
                    self.run("--cleanup-backups", &ctx);
                }
                ui.label(theme::muted("Backup cleanup keeps the latest verified restore point and skips unknown files and native archives."));
                ui.label(theme::muted("No reinstall when switching runners. Restore LMB settings restores the latest pre-install settings; it does not remove the shared game runtime. Use the Bindings tab in any runner mode to edit the shared INI."));
            });
            if busy { ui.spinner(); ui.label("Working…"); }
            if !self.log.is_empty() {
                ui.add_space(12.0);
                ui.label(RichText::new(if self.ok {"Operation completed"} else {"Stopped"}).color(if self.ok { theme::GOOD } else { theme::BAD }));
                egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                    ui.label(RichText::new(&self.log).monospace());
                });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn r42_lmb_tab_loads_and_refreshes_registered_paths() {
        let mut settings = Settings::default();
        settings.lmb_folder = "runner".into();
        settings.vodka_exe = "launcher.exe".into();
        settings.register_game_folder("shared").unwrap();
        let mut tab = LmbTab::from_settings(&settings);
        assert_eq!(tab.game, "shared");
        assert_eq!(tab.folder, "runner");
        assert_eq!(tab.vodka_exe, "launcher.exe");
        settings.register_game_folder("new shared").unwrap();
        tab.confirmed_closed = true;
        tab.sync_from_settings(&settings);
        assert_eq!(tab.game, "new shared");
        assert!(!tab.confirmed_closed);
    }
}
