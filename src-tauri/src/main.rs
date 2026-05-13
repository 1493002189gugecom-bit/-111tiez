#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod clipboard;
mod commands;
mod domain;
mod paste_queue;
mod repository;
mod settings;
mod windows;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            use tauri::Manager;

            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .setup(|app| {
            app::setup(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_clipboard_history,
            commands::add_manual_text,
            commands::delete_clipboard_entry,
            commands::clear_unpinned_history,
            commands::set_clipboard_pinned,
            commands::set_clipboard_tags,
            commands::get_paste_queue,
            commands::set_paste_queue,
            commands::save_setting,
            commands::get_setting,
            commands::copy_entry_to_clipboard
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
