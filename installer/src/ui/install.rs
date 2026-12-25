//! The Install tab: pick the game folder, install, update or uninstall truekeys.

use std::path::PathBuf;
use std::sync::mpsc;

use eframe::egui::{self, RichText};

use super::{theme, Shared};
use crate::core::{self, DiskInstallState, Loader, Status};
use crate::pengvin;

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

enum Job {
    Inspect,
    Install,
    Uninstall,
}

/// A finished job: the folder's status after it, and its log.
struct Done {
    status: Result<Status, String>,
    disk: Option<DiskInstallState>,
    log: Vec<String>,
    error: Option<String>,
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
    busy: Option<mpsc::Receiver<Done>>,
    started: bool,
}

impl InstallTab {
    pub fn new() -> Self {
        InstallTab { folder: String::new(), #[cfg(windows)] vodka_exe: String::new(), pengvin: None, vodka: None, status: None, disk: None, log: Vec::new(), busy: None, started: false }
    }

    pub fn busy(&self) -> bool { self.busy.is_some() }

    #[cfg(windows)]
    pub fn refresh_from_shared(&mut self) {
        self.started = false;
        self.status = None;
        self.disk = None;
        self.log.clear();
    }

    fn run(&mut self, job: Job, ctx: &egui::Context) {
        let dir = PathBuf::from(self.folder.trim());
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let on_pengvin = self.pengvin;
        let on_vodka = self.vodka;
        #[cfg(windows)]
        let vodka_exe = self.vodka_exe.trim().to_string();
        std::thread::spawn(move || {
            let mut log = Vec::new();
            let config = pengvin::config();
            let config = config.as_deref();
            // The R40 Windows package uses the same read-only inventory on the VODKA page.
            #[cfg(windows)]
            let preflight = if matches!(&job, Job::Inspect | Job::Install) {
                use std::os::windows::process::CommandExt;
                (|| -> Result<(), String> {
                    let helper = std::env::current_exe().map_err(|e| e.to_string())?.with_file_name("lmb-helper.exe");
                    let mut cmd = std::process::Command::new(helper);
                    cmd.arg(&dir).arg("--game-only").creation_flags(0x08000000).env("PYTHONIOENCODING", "utf-8");
                    if !vodka_exe.is_empty() { cmd.arg("--vodka-exe").arg(&vodka_exe); }
                    let out = cmd.output().map_err(|e| format!("Could not run the bundled preflight helper: {e}"))?;
                    log.extend(String::from_utf8_lossy(&out.stdout).lines().map(str::to_string));
                    log.extend(String::from_utf8_lossy(&out.stderr).lines().map(str::to_string));
                    if out.status.success() { Ok(()) } else { Err("Input ownership preflight stopped; review the report.".into()) }
                })()
            } else { Ok(()) };
            #[cfg(not(windows))]
            let preflight: Result<(), String> = Ok(());
            let installing = matches!(&job, Job::Install);
            let mut error = if let Err(e) = preflight { Some(e) } else { match job {
                Job::Inspect => None,
                Job::Install => core::install(&dir, on_pengvin, on_vodka, config, &mut log).err(),
                Job::Uninstall => core::uninstall(&dir, config, &mut log).err(),
            } };
            let status = core::inspect(&dir).map_err(|e| format!("Can't read {}: {e}", dir.display()));
            let disk = status.as_ref().ok().map(|s| s.disk_installation(&dir));
            if installing && error.is_none() && !disk.is_some_and(DiskInstallState::current) {
                error = Some("Installation completed but the on-disk verification did not confirm the current package.".into());
            }
            let _ = tx.send(Done { status, disk, log, error });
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
            Ok(done) => {
                self.busy = None;
                // A folder with the game in it becomes the app's game folder (the Bindings tab's too).
                if done.status.as_ref().is_ok_and(|s| s.game.is_some()) && done.error.is_none() {
                    #[cfg(windows)]
                    { shared.settings.vodka_exe = self.vodka_exe.trim().to_owned(); }
                    shared.register_game_folder(&self.folder);
                }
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
                let status = self.status.as_ref();
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(theme::muted("Working…"));
                    });
                } else if let Some(s) = status {
                    match s {
                        Ok(s) => {
                            if let Some(disk) = self.disk {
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
            let can_install = st.is_some_and(|s| s.game.is_some() && describe(s).1);
            let installed = st.is_some_and(Status::anything);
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

            ui.horizontal(|ui| {
                if ui.add_enabled(!busy && can_install, theme::primary(label).min_size(egui::vec2(140.0, 36.0))).clicked() {
                    self.run(Job::Install, &ctx);
                }
                if ui.add_enabled(!busy && installed, egui::Button::new("Uninstall").min_size(egui::vec2(110.0, 36.0))).clicked() {
                    self.run(Job::Uninstall, &ctx);
                }
            });

            if !self.log.is_empty() {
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

