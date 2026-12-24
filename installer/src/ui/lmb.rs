//! LMB installation page. Uses the separately built, bundled R37 helper with no shell.
use std::{path::PathBuf, process::Command, os::windows::process::CommandExt, sync::mpsc};
use eframe::egui::{self, RichText};
use super::theme;

#[derive(Default)]
pub struct LmbTab {
    folder: String,
    confirmed_closed: bool,
    log: String,
    job: Option<mpsc::Receiver<(bool, String)>>,
    ok: bool,
}
impl LmbTab {
    pub fn busy(&self) -> bool { self.job.is_some() }

    fn run(&mut self, action: &'static str, ctx: &egui::Context) {
        let folder = PathBuf::from(self.folder.trim());
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        self.job = Some(rx);
        self.log.clear();
        self.confirmed_closed = false;
        std::thread::spawn(move || {
            let result = (|| -> std::io::Result<_> {
                let helper = std::env::current_exe()?.with_file_name("lmb-helper.exe");
                let mut cmd = Command::new(helper);
                cmd.arg(folder).creation_flags(0x08000000).env("PYTHONIOENCODING", "utf-8");
                if !action.is_empty() { cmd.arg(action); }
                cmd.output()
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

    pub fn ui(&mut self, ui: &mut egui::Ui) {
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
            ui.label(RichText::new("Install Trukey for Larpmorebetter").size(22.0).strong());
            ui.label(theme::muted("R37 experimental native loader. Uses the same control mappings as VODKA, with separate runner settings and backups."));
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
                ui.label(RichText::new("Remove R36 probe or any other input owner first.").color(theme::WARN));
                ui.add_enabled(!busy, egui::Checkbox::new(&mut self.confirmed_closed, "The runner and game are closed"));
                let path_ok = !self.folder.trim().is_empty() && PathBuf::from(self.folder.trim()).is_dir();
                ui.horizontal(|ui| {
                    if ui.add_enabled(!busy && path_ok, egui::Button::new("Check (read-only)")).clicked() {
                        self.run("", &ctx);
                    }
                    if ui.add_enabled(!busy && path_ok && self.confirmed_closed, theme::primary("Install")).clicked() {
                        self.run("--install", &ctx);
                    }
                    if ui.add_enabled(!busy && path_ok && self.confirmed_closed, egui::Button::new("Uninstall / restore")).clicked() {
                        self.run("--uninstall", &ctx);
                    }
                });
                ui.label(theme::muted("Reinstall by uninstalling first. LMB bindings are supplied preconfigured; the VODKA binding editor is isolated from this page."));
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
