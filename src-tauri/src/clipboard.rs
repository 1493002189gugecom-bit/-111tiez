use crate::domain::ClipboardContentType;
use crate::repository::Repository;
use arboard::Clipboard;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub fn write_text(content: &str) -> Result<(), String> {
    let mut clipboard = Clipboard::new().map_err(|err| err.to_string())?;
    clipboard
        .set_text(content.to_string())
        .map_err(|err| err.to_string())
}

pub fn start_text_watcher(app: AppHandle, repo: Repository, running: Arc<AtomicBool>) {
    thread::spawn(move || {
        let mut last_text = String::new();

        while running.load(Ordering::Relaxed) {
            if let Ok(mut clipboard) = Clipboard::new() {
                if let Ok(text) = clipboard.get_text() {
                    if !text.trim().is_empty() && text != last_text {
                        last_text = text.clone();
                        if repo
                            .upsert_clipboard(
                                ClipboardContentType::Text,
                                text,
                                Some("Clipboard".to_string()),
                                None,
                                false,
                                true,
                            )
                            .is_ok()
                        {
                            let _ = app.emit("clipboard-changed", ());
                        }
                    }
                }
            }

            thread::sleep(Duration::from_millis(600));
        }
    });
}
