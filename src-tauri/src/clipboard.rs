use crate::domain::{looks_like_file_list, now_ms, ClipboardContentType};
use crate::repository::Repository;
use arboard::Clipboard;
use image::RgbaImage;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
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

fn save_clipboard_image(
    image: arboard::ImageData<'_>,
    attachments_dir: &Path,
) -> Result<String, String> {
    std::fs::create_dir_all(attachments_dir).map_err(|err| err.to_string())?;
    let path = attachments_dir.join(format!("clip-{}.png", now_ms()));
    let buffer = RgbaImage::from_raw(
        image.width as u32,
        image.height as u32,
        image.bytes.into_owned(),
    )
    .ok_or_else(|| "invalid image buffer".to_string())?;
    buffer.save(&path).map_err(|err| err.to_string())?;
    Ok(path.to_string_lossy().to_string())
}

pub fn start_text_watcher(
    app: AppHandle,
    repo: Repository,
    attachments_dir: PathBuf,
    running: Arc<AtomicBool>,
) {
    thread::spawn(move || {
        let mut last_text = String::new();
        let mut last_image_marker = String::new();

        while running.load(Ordering::Relaxed) {
            if let Ok(mut clipboard) = Clipboard::new() {
                if let Ok(text) = clipboard.get_text() {
                    if !text.trim().is_empty() && text != last_text {
                        last_text = text.clone();
                        let content_type = if looks_like_file_list(&text) {
                            ClipboardContentType::File
                        } else {
                            ClipboardContentType::Text
                        };
                        if repo
                            .upsert_clipboard(
                                content_type,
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

                if let Ok(image) = clipboard.get_image() {
                    let mut hasher = Sha256::new();
                    hasher.update(image.width.to_le_bytes());
                    hasher.update(image.height.to_le_bytes());
                    hasher.update(image.bytes.as_ref());
                    let marker = format!("{:x}", hasher.finalize());
                    if marker != last_image_marker {
                        last_image_marker = marker;
                        if let Ok(path) = save_clipboard_image(image, &attachments_dir) {
                            if repo
                                .upsert_clipboard(
                                    ClipboardContentType::Image,
                                    path,
                                    Some("Clipboard".to_string()),
                                    None,
                                    true,
                                    true,
                                )
                                .is_ok()
                            {
                                let _ = app.emit("clipboard-changed", ());
                            }
                        }
                    }
                }
            }

            thread::sleep(Duration::from_millis(600));
        }
    });
}
