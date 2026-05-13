#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod domain;
mod repository;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
