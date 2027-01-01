#![cfg_attr(windows, windows_subsystem = "windows")]

#[allow(dead_code)] // wired up step by step
mod app;
mod core;
extern crate alloc;
#[allow(dead_code)] mod runtime_config;
#[allow(dead_code)] // filled in step by step; the Bindings tab uses it
mod editor;
mod ini;
#[cfg(windows)]
mod fonts;
mod hash;
mod payload;

mod ui;




use eframe::egui;

pub const PRODUCT_NAME: &str = "TrueKeYs Swingers Edition";


fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(PRODUCT_NAME)
            .with_app_id("truekeys-cnf")
            // Windows and X11 show this; Wayland's taskbar uses the desktop entry (Settings adds it).
            .with_icon(ui::logo::window_icon())
            .with_inner_size([1240.0, 800.0])
            .with_min_inner_size([980.0, 640.0]),
        // No dithering: its noise moves image pixels by a level (the logo is drawn pixel for
        // pixel, src/ui/logo.rs), and the UI's flat colours have no banding for it to hide.
        dithering: false,
        ..Default::default()
    };
    eframe::run_native(
        PRODUCT_NAME,
        options,
        Box::new(|cc| {
            #[cfg(windows)]
            if let Err(e) = fonts::install(&cc.egui_ctx) {
                rfd::MessageDialog::new()
                    .set_title(PRODUCT_NAME)
                    .set_description(format!("Can't show the window: {e}."))
                    .set_level(rfd::MessageLevel::Error)
                    .show();
                return Err(e.into());
            }
            #[cfg(not(windows))]
            ui::theme::linux_fonts(&cc.egui_ctx);
            Ok(Box::new(ui::App::new(cc)))
        }),
    )
}

