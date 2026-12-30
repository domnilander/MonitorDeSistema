#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod collector;
mod settings;
mod thermal;

#[path = "../../src-tauri/src/categories.rs"]
mod categories;
#[path = "../../src-tauri/src/energy.rs"]
mod energy;
#[cfg(windows)]
#[path = "../../src-tauri/src/gpu.rs"]
mod gpu;
#[cfg(windows)]
#[path = "../../src-tauri/src/specs.rs"]
mod specs;

fn main() -> eframe::Result {
    let shared = std::sync::Arc::new(settings::Shared::load());
    collector::spawn(std::sync::Arc::clone(&shared));

    let icon = image::load_from_memory(include_bytes!("../assets/logo.png"))
        .ok()
        .map(|image| {
            let rgba = image.into_rgba8();
            let (width, height) = rgba.dimensions();
            eframe::egui::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            }
        });

    let viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Monitor de sistema")
        .with_app_id("com.kromaverso.monitor-de-sistema")
        .with_inner_size([1180.0, 780.0])
        .with_min_inner_size([920.0, 620.0]);
    let viewport = match icon {
        Some(icon) => viewport.with_icon(icon),
        None => viewport,
    };

    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "Monitor de sistema",
        options,
        Box::new(move |creation| {
            Ok(Box::new(app::NativeApp::new(
                creation,
                std::sync::Arc::clone(&shared),
            )))
        }),
    )
}
