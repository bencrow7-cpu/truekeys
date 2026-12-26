//! The Install tab: pick the game folder, install, update or uninstall truekeys.

use std::path::PathBuf;
use std::sync::mpsc;

use eframe::egui::{self, RichText};

use super::{theme, Shared};
use crate::core::{self, DiskInstallState, Loader, Status};
use crate::pengvin;
#[cfg(windows)]
use crate::app::runner_targets::RunnerTarget;
use crate::app::runner_adapters::{self, VodkaOperation as Job};

/// A status in words, and whether it is good news.
pub fn describe(s: &Status) -> (String, bool) {
    let Some(game) = &s.game else {
        return ("No supported game exe in this folder. Pick the folder that has the game's .exe.".into(), false);
    };
    let game = core::file_name(game);
    let pengvin = match (s.pengvin(), s.vodka) {
        (true, true) => " It is set up for PengVIn and VODKA too.",
        (true, false) => " It is set up for PengVIn too.",
        (false, true) => " It is set up for VODKA too.",
        (false, false) => "",
    };
    match s.loader {
        Loader::Truekeys { current: true } => (format!("{} is installed and up to date ({game}).{pengvin}", crate::PRODUCT_NAME), true),
        Loader::Truekeys { current: false } => (format!("An older {} installation is present ({game}). Update to this version.{pengvin}", crate::PRODUCT_NAME), true),
        Loader::Original => (format!("Supported game found ({game}). Ready to install."), true),
        Loader::Missing if s.original_kept => (format!("Supported game found ({game}). Ready to install."), true),
        Loader::Missing => (format!("The game's {} is missing: restore the game's files first.", core::LOADER), false),
        Loader::Unknown => (format!("{} here isn't the game's own (another mod?). Put the game's file back first.", core::LOADER), false),
    }
}


/// A finished job: the folder's status after it, and its log.
struct Done {
    status: Result<Status, String>,
    disk: Option<DiskInstallState>,
    log: Vec<String>,
    error: Option<String>,
    operation: Job,
    #[cfg(windows)]
    target: RunnerTarget,
}

pub struct InstallTab {
    folder: String,
    #[cfg(windows)]
    vodka_exe: String,
    /// Set up for PengVIn too, once the user has picked (shown on Linux). Until then: as the folder
    /// has it.
    pengvin: Option<bool>,
    /// The same for VODKA (shown everywhere).
    vodka: Option<bool>,
    status: Option<Result<Status, String>>,
    disk: Option<DiskInstallState>,
    log: Vec<String>,
    operation_error: Option<String>,
    #[cfg(windows)]
    inspected_target: Option<RunnerTarget>,
    busy: Option<mpsc::Receiver<Done>>,
    started: bool,
}

impl InstallTab {
    pub fn new() -> Self {
        InstallTab { folder: String::new(), #[cfg(windows)] vodka_exe: String::new(), pengvin: None, vodka: None, status: None, disk: None, log: Vec::new(), operation_error: None, #[cfg(windows)] inspected_target: None, busy: None, started: false }
    }

    pub fn busy(&self) -> bool { self.busy.is_some() }

    #[cfg(windows)]
    pub fn refresh_from_shared(&mut self) {
        self.started = false;
        self.status = None;
        self.disk = None;
        self.log.clear();
        self.operation_error = None;
        self.inspected_target = None;
    }

    fn run(&mut self, job: Job, ctx: &egui::Context) {
        if self.busy() { return; }
        #[cfg(windows)]
        let target = RunnerTarget::vodka(&self.folder, &self.vodka_exe);
        #[cfg(windows)]
        let dir = target.game_path().to_path_buf();
        #[cfg(not(windows))]
        let dir = PathBuf::from(self.folder.trim());
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let on_pengvin = self.pengvin;
        let on_vodka = self.vodka;
        #[cfg(windows)]
        let vodka_exe = target.vodka_exe().to_owned();
        std::thread::spawn(move || {
            let mut log = Vec::new();
            let config = pengvin::config();
            let config = config.as_deref();
            let installing = job == Job::Install;
            let mut error = runner_adapters::run_vodka_with(job, &mut log,
                |_log| {
                    #[cfg(windows)]
                    { runner_adapters::vodka_preflight(&dir, &vodka_exe, _log) }
                    #[cfg(not(windows))]
                    { Ok(()) }
                },
                |operation, log| match operation {
                    Job::Inspect => Ok(()),
                    Job::Install => core::install(&dir, on_pengvin, on_vodka, config, log),
                    Job::Uninstall => core::uninstall(&dir, config, log),
                }).err();
            let status = core::inspect(&dir).map_err(|e| format!("Can't read {}: {e}", dir.display()));
            let disk = status.as_ref().ok().map(|s| s.disk_installation(&dir));
            if installing && error.is_none() && !disk.is_some_and(DiskInstallState::current) {
                error = Some("Installation completed but the on-disk verification did not confirm the current package.".into());
            }
            let _ = tx.send(Done { status, disk, log, error, operation: job, #[cfg(windows)] target });
            ctx.request_repaint();
        });
        self.busy = Some(rx);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, shared: &mut Shared) {
        let ctx = ui.ctx().clone();
        if !self.started {
            self.started = true;
            self.folder = shared.settings.game_folder.clone();
            #[cfg(windows)]
            { self.vodka_exe = shared.settings.vodka_exe.clone(); }
            if !self.folder.trim().is_empty() {
                self.run(Job::Inspect, &ctx);
            }
        }
        if let Some(rx) = &self.busy {
            match rx.try_recv() {
            Ok(mut done) => {
                self.busy = None;
                // A folder with the game in it becomes the app's game folder (the Bindings tab's too).
                let supported = done.status.as_ref().is_ok_and(|s| s.game.is_some());
                #[cfg(windows)]
                {
                    if runner_adapters::vodka_register(done.operation, done.error.is_none(), supported, done.disk.is_some_and(DiskInstallState::current)) {
                        if !shared.register_runner_target(&done.target) {
                            done.error = Some("Editor registration stopped: resolve pending binding changes first, then check again.".into());
                        }
                    }
                    self.inspected_target = Some(done.target);
                }
                #[cfg(not(windows))]
                if supported && done.error.is_none() {
                    shared.register_game_folder(&self.folder);
                }
                self.operation_error = done.error.clone();
                self.status = Some(done.status);
                self.disk = done.disk;
                if !done.log.is_empty() || done.error.is_some() {
                    self.log = done.log;
                    if let Some(e) = done.error {
                        shared.toast(format!("Stopped: {e}"), false);
                        self.log.push(format!("Stopped: {e}"));
                    }
                }
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                self.busy = None;
                self.status = Some(Err("Installer worker did not return a result. Check again.".into()));
                self.disk = None;
                self.operation_error = Some("Installer worker did not return a result.".into());
                shared.toast("Installer worker did not return a result. Check again.", false);
                #[cfg(windows)]
                { self.inspected_target = None; }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let busy = self.busy.is_some();

        super::page(ui, 720.0, |ui| {
            super::logo::show(ui, super::logo::Kind::Install);
            ui.label(RichText::new(format!("Install {}", crate::PRODUCT_NAME)).size(22.0).strong());
            ui.label(theme::muted("Native keyboard and mouse controls. Pick the game folder (the one with the game's .exe), then install. Start the game the way you always do."));
            ui.add_space(12.0);

            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::title(ui, "Game folder", None);
                ui.horizontal(|ui| {
                    let w = ui.available_width() - 100.0;
                    let edit = ui.add_enabled(!busy, egui::TextEdit::singleline(&mut self.folder).hint_text("The folder with the game's .exe").desired_width(w).margin(egui::vec2(8.0, 6.0)));
                    if edit.lost_focus() && !self.folder.trim().is_empty() {
                        self.run(Job::Inspect, &ctx);
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Browse…").min_size(egui::vec2(92.0, 30.0))).clicked() {
                        if let Some(p) = rfd::FileDialog::new().set_title("The game folder").pick_folder() {
                            self.folder = p.display().to_string();
                            self.log.clear();
                            self.run(Job::Inspect, &ctx);
                        }
                    }
                });
                ui.add_space(6.0);
                #[cfg(windows)]
                let status = if RunnerTarget::matches_vodka(self.inspected_target.as_ref(), &self.folder, &self.vodka_exe) { self.status.as_ref() } else { None };
                #[cfg(not(windows))]
                let status = self.status.as_ref();
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(theme::muted("Working…"));
                    });
                } else if let Some(s) = status {
                    match s {
                        Ok(s) => {
                            if let Some(error) = &self.operation_error {
                                status_line(ui, &format!("Stopped: {error}"), theme::BAD);
                            } else if let Some(disk) = self.disk {
                                status_line(ui, disk.message(), if disk.current() || disk == DiskInstallState::NotInstalled { theme::GOOD } else { theme::WARN });
                            } else {
                                let (text, good) = describe(s);
                                status_line(ui, &text, if good { theme::GOOD } else { theme::WARN });
                            }
                            if !s.patched_copies.is_empty() {
                                status_line(ui, "A legacy TrueKeys installation (a patched copy of the game) is here; it isn't needed any more. Uninstall removes it.", theme::WARN);
                            }
                        }
                        Err(e) => status_line(ui, e, theme::BAD),
                    }
                }
            });
            ui.add_space(12.0);

            let st = self.status.as_ref().and_then(|s| s.as_ref().ok());
            #[cfg(windows)]
            let pending_ok = shared.settings.pending_target_compatible(&self.folder);
            #[cfg(not(windows))]
            let pending_ok = true;
            if !pending_ok {
                ui.label(RichText::new("Resolve pending native binding changes before selecting another game folder.").color(theme::WARN));
            }
            #[cfg(windows)]
            let current_target = RunnerTarget::matches_vodka(self.inspected_target.as_ref(), &self.folder, &self.vodka_exe);
            #[cfg(not(windows))]
            let current_target = true;
            #[cfg(windows)]
            if !current_target && !busy { ui.label(theme::muted("Check the current game and executable paths before installing or uninstalling.")); }
            #[cfg(windows)]
            let operation_ready = self.operation_error.is_none();
            #[cfg(not(windows))]
            let operation_ready = true;
            let can_install = pending_ok && current_target && operation_ready && st.is_some_and(|s| s.game.is_some() && describe(s).1);
            // Uninstall stays available for a checked target even after ownership preflight stops.
            let installed = pending_ok && current_target && st.is_some_and(Status::anything);
            let label = match st {
                Some(s) if s.up_to_date() => "Reinstall",
                Some(s) if s.installed() => "Update",
                _ => "Install",
            };

            theme::card().show(ui, |ui| {
                ui.set_width(ui.available_width());
                theme::title(ui, "Your host", Some("Only if it applies to you: other hosts need nothing."));
                #[cfg(not(windows))]
                {
                    let mut on = self.pengvin.unwrap_or(st.is_some_and(|s| s.pengvin()));
                    theme::row(ui, "I use PengVIn (native Linux)", Some("Adds a second file and switches PengVIn's own keyboard and mouse mode off in its config.toml."), |ui| {
                        ui.add_enabled_ui(!busy, |ui| {
                            if theme::toggle(ui, &mut on).changed() {
                                self.pengvin = Some(on);
                            }
                        });
                    });
                    theme::divider(ui);
                }
                let mut on = self.vodka.unwrap_or(st.is_some_and(|s| s.vodka));
                theme::row(ui, "I use VODKA", Some("Switches VODKA's own keyboard and mouse mode off, so only the shared keyboard and mouse mappings are active."), |ui| {
                    ui.add_enabled_ui(!busy, |ui| {
                        if theme::toggle(ui, &mut on).changed() {
                            self.vodka = Some(on);
                        }
                    });
                });
            });
            #[cfg(windows)]
            {
                ui.add_space(8.0);
                theme::card().show(ui, |ui| {
                    theme::title(ui, "VODKA executable (optional)", Some("Inspect the actual executable's adjacent bindings.ini and mod folders. External files remain read-only."));
                    ui.horizontal(|ui| {
                        let w = ui.available_width() - 100.0;
                        ui.add_enabled(!busy, egui::TextEdit::singleline(&mut self.vodka_exe).hint_text("Optional VODKA executable").desired_width(w));
                        if ui.add_enabled(!busy, egui::Button::new("Browse…")).clicked() {
                            if let Some(p) = rfd::FileDialog::new().set_title("VODKA executable").add_filter("Executable", &["exe"]).pick_file() {
                                self.vodka_exe = p.display().to_string();
                            }
                        }
                    });
                    if ui.add_enabled(!busy && !self.folder.trim().is_empty(), egui::Button::new("Check (read-only)")).clicked() {
                        self.run(Job::Inspect, &ctx);
                    }
                });
            }
            ui.add_space(16.0);

            #[cfg(windows)]
            let can_act_on_target = RunnerTarget::matches_vodka(self.inspected_target.as_ref(), &self.folder, &self.vodka_exe);
            #[cfg(not(windows))]
            let can_act_on_target = true;
            ui.horizontal(|ui| {
                if ui.add_enabled(!busy && can_install && can_act_on_target, theme::primary(label).min_size(egui::vec2(140.0, 36.0))).clicked() {
                    self.run(Job::Install, &ctx);
                }
                if ui.add_enabled(!busy && installed && can_act_on_target, egui::Button::new("Uninstall").min_size(egui::vec2(110.0, 36.0))).clicked() {
                    self.run(Job::Uninstall, &ctx);
                }
            });

            if !self.log.is_empty() && can_act_on_target {
                ui.add_space(16.0);
                egui::CollapsingHeader::new(theme::muted("What it did")).default_open(true).show(ui, |ui| {
                    egui::Frame::new().fill(theme::CAP_OFF).corner_radius(8).inner_margin(12).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        egui::ScrollArea::vertical().max_height(200.0).stick_to_bottom(true).show(ui, |ui| {
                            for line in &self.log {
                                ui.label(RichText::new(line).monospace().color(theme::MUTED));
                            }
                        });
                    });
                });
            }
        });
    }
}

/// A coloured dot and a line of text.
fn status_line(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.horizontal_top(|ui| {
        let (r, p) = ui.allocate_painter(egui::vec2(10.0, 18.0), egui::Sense::hover());
        p.circle_filled(egui::pos2(r.rect.center().x, r.rect.top() + 9.0), 4.0, color);
        ui.add(egui::Label::new(RichText::new(text).color(theme::TEXT)).wrap());
    });
}

