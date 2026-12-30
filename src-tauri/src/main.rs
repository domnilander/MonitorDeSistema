#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod categories;
mod commands;
mod energy;
mod gpu;
mod monitor;
mod server;
mod specs;
mod state;
mod tray;
mod shell;

use std::sync::Arc;

use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

fn main() {
    use commands::*;
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| shell::show_main(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec!["--tray"])))
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            specs::refresh_in_background(dir.clone());
            let shared = Arc::new(state::Shared::load(dir));
            app.manage(shared.clone());

            let handle = app.handle().clone();
            shell::build_tray(&handle)?;
            monitor::spawn(handle.clone(), shared.clone());
            server::spawn(shared, handle.clone());

            // Started with Windows: stay in the tray.
            if !std::env::args().any(|a| a == "--tray") {
                shell::show_main(&handle);
            }
            Ok(())
        })
        .on_window_event(shell::on_window_event)
        .invoke_handler(tauri::generate_handler![
            initial, set_settings, set_autostart, save_categories, reset_categories, assign_process,
            end_processes, reveal, hardware_specs, open_main, show_mini, hide_mini, open_logs, quit,
            energy_report, export_energy, save_png
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o kMonitor");
}
