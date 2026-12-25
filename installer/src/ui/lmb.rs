//! R40 shared game runtime and LMB profile setup.
use std::{path::PathBuf, process::Command, os::windows::process::CommandExt, sync::mpsc};
use eframe::egui::{self, RichText};
use super::theme;

#[derive(Default)]
pub struct LmbTab {
    folder: String,
    game: String,
    vodka_exe: String,
    confirmed_closed: bool,
    log: String,
    job: Option<mpsc::Receiver<(bool, String)>>,
    ok: bool,
}
impl LmbTab {
    pub fn busy(&self) -> bool { self.job.is_some() }

    fn run(&mut self, action: &'static str, ctx: &egui::Context) {
        let folder = PathBuf::from(self.folder.trim());
        let game = PathBuf::from(self.game.trim());
        let vodka_exe = self.vodka_exe.trim().to_string();
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.job = Some(rx);
        self.log.clear();
        self.confirmed_closed = false;
        std::thread::spawn(move || {
            let result = (|| -> std::io::Result<_> {
                let helper = std::env::current_exe()?.with_file_name("lmb-helper.exe");
                let mut cmd = Command::new(helper);
                cmd.arg(&folder).arg(&game).creation_flags(0x08000000).env("PYTHONIOENCODING", "utf-8");
                if !vodka_exe.is_empty() { cmd.arg("--vodka-exe").arg(&vodka_exe); }
                if action != "--install" {
                    if !action.is_empty() { cmd.arg(action); }
                    return cmd.output();
                }
                // Preflight runner ownership before updating the shared game installation.
                let mut check = cmd.output()?;
                if !check.status.success() { return Ok(check); }
                let mut log = Vec::new();
                if let Err(e) = crate::core::install(&game, None, Some(true), None, &mut log) {
                    check.stderr.extend_from_slice(format!("\n{}\nSTOP: {e}",log.join("\n")).as_bytes());
                    return Err(std::io::Error::other(String::from_utf8_lossy(&check.stderr).into_owned()));
                }
                cmd.arg("--install");
                let mut result = cmd.output()?;
                let mut combined = log.join("\n").into_bytes();
                combined.push(b'\n');
                combined.extend_from_slice(&result.stdout);
                result.stdout = combined;
                Ok(result)
            })();
            let message = match result {
                Ok(output) => (
                    output.status.success(),
                    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr)),
                ),
                Err(e) => (false, format!("Could not run the bundled LMB helper: {e}. Extract the entire package.")),
            };
            let _ = tx.send(message);
            ctx.request_repaint();
        });
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, both: bool) {
        if let Some(rx) = &self.job {
            match rx.try_recv() {
                Ok((ok, log)) => { self.ok = ok; self.log = log; self.job = None; }
                Err(mpsc::TryRecvError::Disconnected) => { self.ok = false; self.log = "LMB helper did not return a result.".into(); self.job = None; }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let ctx = ui.ctx().clone();
        let busy = self.busy();
        super::page(ui, 720.0, |ui| {
            super::logo::show(ui, super::logo::Kind::Install);
            ui.label(RichText::new(if both { "Install for both runners" } else { "Install for Larpmorebetter" }).size(22.0).strong());
            ui.label(theme::muted("R40 installs one shared game-directory runtime and INI. Current LMB settings are backed up separately, including changes since R39. VODKA compatibility stays enabled."));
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
                        self.confirmed_closed = false; self.log.clear();
                    }
                    if ui.add_enabled(!busy, egui::Button::new("Browse…")).clicked() {
                        if let Some(p) = rfd::FileDialog::new().set_title("Shared game folder").pick_folder() {
                            self.game = p.display().to_string(); self.confirmed_closed = false; self.log.clear();
                        }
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
                ui.label(RichText::new("Close both runners. Existing R38/R39 backups stay intact. Verified R37 native files are archived.").color(theme::WARN));
                ui.add_enabled(!busy, egui::Checkbox::new(&mut self.confirmed_closed, "The runner and game are closed"));
                let path_ok = !self.folder.trim().is_empty() && PathBuf::from(self.folder.trim()).is_dir() && !self.game.trim().is_empty() && PathBuf::from(self.game.trim()).is_dir();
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
                ui.label(theme::muted("No reinstall when switching runners. Restore LMB settings restores the latest pre-install settings; it does not remove the shared game runtime. Use the VODKA page for shared binding edits."));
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
