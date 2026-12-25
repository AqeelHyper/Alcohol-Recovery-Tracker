// No console window beside the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod body;
mod figure;
mod recovery;
mod storage;
mod theme;
mod units;

use eframe::egui::ViewportBuilder;

fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/figure/icon.png"))
        .expect("the icon is part of the app");
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title(app::TITLE)
            .with_icon(icon)
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([420.0, 360.0]),
        ..Default::default()
    };
    eframe::run_native(
        "alcohol-recovery-tracker",
        options,
        Box::new(|context| {
            Ok(Box::new(app::App::new(
                &context.egui_ctx,
                storage::Store::default_location(),
                Box::new(|| chrono::Local::now().naive_local()),
            )))
        }),
    )
}
