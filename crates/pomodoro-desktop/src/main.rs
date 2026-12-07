#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod ui;

use eframe::egui::{Pos2, ViewportBuilder, WindowLevel};
use pomodoro_core::config::AppConfig;

use crate::ui::PomodoroApp;

const APP_ICON_PNG: &[u8] = include_bytes!("../../../assets/icon.png");

fn main() -> eframe::Result<()> {
    let config = AppConfig::load();

    let mut viewport = ViewportBuilder::default()
        .with_inner_size(PomodoroApp::initial_size(&config))
        .with_decorations(false)
        .with_transparent(true)
        .with_resizable(false)
        .with_window_level(if config.always_on_top {
            WindowLevel::AlwaysOnTop
        } else {
            WindowLevel::Normal
        });

    if let Ok(icon) = eframe::icon_data::from_png_bytes(APP_ICON_PNG) {
        viewport = viewport.with_icon(icon);
    }

    if let Some([x, y]) = config.window_pos {
        viewport = viewport.with_position(Pos2::new(x, y));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Tiketto",
        options,
        Box::new(move |_cc| Ok(Box::new(PomodoroApp::new(config)))),
    )
}
