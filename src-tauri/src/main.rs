#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ai;
mod app;
mod clipboard;
mod commands;
mod domain;
mod paste_queue;
mod repository;
mod settings;
mod windows;
mod windows_clipboard;
mod windows_hotkeys;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            app::show_main_window(app);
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
            commands::copy_entry_to_clipboard,
            commands::read_image_data_url,
            commands::read_file_image_data_url,
            commands::get_ai_settings,
            commands::connect_ai_settings,
            commands::summarize_clipboard_entry
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
