use crate::ai::{AiSettings, AiSettingsInput};
use crate::app::AppState;
use crate::domain::{
    is_image_file_path, plain_text_from_rich_text, ClipboardContentType, ClipboardEntry,
};
use base64::Engine;
use tauri::State;

#[tauri::command]
pub fn get_clipboard_history(
    state: State<AppState>,
    query: Option<String>,
) -> Result<Vec<ClipboardEntry>, String> {
    get_clipboard_history_from_state(state.inner(), query)
}

#[tauri::command]
pub fn add_manual_text(state: State<AppState>, content: String) -> Result<i64, String> {
    add_manual_text_to_state(state.inner(), content)
}

#[tauri::command]
pub fn delete_clipboard_entry(state: State<AppState>, id: i64) -> Result<(), String> {
    delete_clipboard_entry_from_state(state.inner(), id)
}

#[tauri::command]
pub fn clear_unpinned_history(state: State<AppState>) -> Result<(), String> {
    clear_unpinned_history_from_state(state.inner())
}

#[tauri::command]
pub fn set_clipboard_pinned(state: State<AppState>, id: i64, pinned: bool) -> Result<(), String> {
    set_clipboard_pinned_in_state(state.inner(), id, pinned)
}

#[tauri::command]
pub fn set_clipboard_tags(
    state: State<AppState>,
    id: i64,
    tags: Vec<String>,
) -> Result<(), String> {
    set_clipboard_tags_in_state(state.inner(), id, tags)
}

#[tauri::command]
pub fn get_paste_queue(state: State<AppState>) -> Result<Vec<i64>, String> {
    get_paste_queue_from_state(state.inner())
}

#[tauri::command]
pub fn set_paste_queue(state: State<AppState>, ids: Vec<i64>) -> Result<(), String> {
    set_paste_queue_in_state(state.inner(), ids)
}

#[tauri::command]
pub fn save_setting(state: State<AppState>, key: String, value: String) -> Result<(), String> {
    save_setting_in_state(state.inner(), key, value)
}

#[tauri::command]
pub fn get_setting(state: State<AppState>, key: String) -> Result<Option<String>, String> {
    get_setting_from_state(state.inner(), key)
}

#[tauri::command]
pub fn copy_entry_to_clipboard(state: State<AppState>, id: i64) -> Result<(), String> {
    copy_entry_to_clipboard_from_state(state.inner(), id)
}

#[tauri::command]
pub fn read_image_data_url(state: State<AppState>, path: String) -> Result<String, String> {
    read_image_data_url_from_state(state.inner(), path)
}

#[tauri::command]
pub fn read_file_image_data_url(
    _state: State<AppState>,
    content: String,
) -> Result<String, String> {
    read_file_image_data_url_from_content(content)
}

#[tauri::command]
pub fn get_ai_settings(state: State<AppState>) -> Result<AiSettings, String> {
    crate::ai::public_settings(&state.repo)
}

#[tauri::command]
pub fn connect_ai_settings(
    state: State<AppState>,
    input: AiSettingsInput,
) -> Result<AiSettings, String> {
    crate::ai::connect_and_save(&state.repo, input)
}

#[tauri::command]
pub fn summarize_clipboard_entry(state: State<AppState>, id: i64) -> Result<String, String> {
    let entry = state
        .repo
        .get_entry(id)?
        .ok_or_else(|| "clipboard entry not found".to_string())?;
    crate::ai::summarize_entry(&state.repo, &entry)
}

fn get_clipboard_history_from_state(
    state: &AppState,
    query: Option<String>,
) -> Result<Vec<ClipboardEntry>, String> {
    state.repo.list_entries(query.as_deref(), 200)
}

fn add_manual_text_to_state(state: &AppState, content: String) -> Result<i64, String> {
    state.repo.upsert_clipboard(
        ClipboardContentType::Text,
        content,
        Some("Manual".to_string()),
        None,
        false,
        true,
    )
}

fn delete_clipboard_entry_from_state(state: &AppState, id: i64) -> Result<(), String> {
    state.repo.delete_entry(id)
}

fn clear_unpinned_history_from_state(state: &AppState) -> Result<(), String> {
    state.repo.clear_unpinned()
}

fn set_clipboard_pinned_in_state(state: &AppState, id: i64, pinned: bool) -> Result<(), String> {
    state.repo.set_pinned(id, pinned)
}

fn set_clipboard_tags_in_state(state: &AppState, id: i64, tags: Vec<String>) -> Result<(), String> {
    state.repo.set_entry_tags(id, &tags)
}

fn get_paste_queue_from_state(state: &AppState) -> Result<Vec<i64>, String> {
    state.repo.queue_ids()
}

fn set_paste_queue_in_state(state: &AppState, ids: Vec<i64>) -> Result<(), String> {
    state.repo.set_queue(&ids)
}

fn save_setting_in_state(state: &AppState, key: String, value: String) -> Result<(), String> {
    state.repo.set_setting(&key, &value)
}

fn get_setting_from_state(state: &AppState, key: String) -> Result<Option<String>, String> {
    state.repo.get_setting(&key)
}

fn copy_entry_to_clipboard_from_state(state: &AppState, id: i64) -> Result<(), String> {
    let entry = state
        .repo
        .get_entry(id)?
        .ok_or_else(|| "clipboard entry not found".to_string())?;

    match entry.content_type {
        ClipboardContentType::Text | ClipboardContentType::File | ClipboardContentType::Image => {
            crate::clipboard::write_text(&entry.content)
        }
        ClipboardContentType::RichText => {
            let alt_text = plain_text_from_rich_text(&entry.content);
            if entry.content.trim_start().starts_with("{\\rtf") {
                crate::windows_clipboard::write_rtf(&entry.content, &alt_text)
            } else {
                crate::clipboard::write_html(&entry.content, &alt_text)
            }
        }
    }
}

fn read_image_data_url_from_state(state: &AppState, path: String) -> Result<String, String> {
    let path = std::path::PathBuf::from(path);
    let attachments_dir = state.data_dir.join("attachments");
    let canonical_path = path.canonicalize().map_err(|err| err.to_string())?;
    let canonical_attachments = attachments_dir
        .canonicalize()
        .map_err(|err| err.to_string())?;

    if !canonical_path.starts_with(&canonical_attachments) {
        return Err("image path is outside attachments directory".to_string());
    }

    let bytes = std::fs::read(&canonical_path).map_err(|err| err.to_string())?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:image/png;base64,{encoded}"))
}

fn read_file_image_data_url_from_content(content: String) -> Result<String, String> {
    let path = first_previewable_image_path(&content)
        .ok_or_else(|| "no previewable image file found".to_string())?;
    let bytes = std::fs::read(&path).map_err(|err| err.to_string())?;
    image::ImageReader::new(std::io::Cursor::new(&bytes))
        .with_guessed_format()
        .map_err(|err| err.to_string())?
        .decode()
        .map_err(|err| err.to_string())?;

    let mime = match path
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase())
        .as_deref()
    {
        Some("jpg") | Some("jpeg") => "image/jpeg",
        _ => "image/png",
    };
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{encoded}"))
}

fn first_previewable_image_path(content: &str) -> Option<std::path::PathBuf> {
    for raw_path in content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let path = std::path::PathBuf::from(raw_path.trim_matches('"'));
        if path.is_file() && is_image_file_path(raw_path) {
            return Some(path);
        }

        if path.is_dir() {
            let Ok(entries) = std::fs::read_dir(path) else {
                continue;
            };
            for entry in entries.flatten() {
                let candidate = entry.path();
                let candidate_text = candidate.to_string_lossy();
                if candidate.is_file() && is_image_file_path(&candidate_text) {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::now_ms;
    use crate::repository::Repository;
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;

    fn test_state() -> AppState {
        AppState {
            repo: Repository::in_memory().expect("repository opens"),
            data_dir: std::env::temp_dir().join(format!(
                "clipboard_mvp_commands_{}_{}",
                std::process::id(),
                now_ms()
            )),
            watcher_running: Arc::new(AtomicBool::new(false)),
        }
    }

    #[test]
    fn manual_text_is_added_as_deduplicated_manual_clipboard_entry() {
        let state = test_state();

        let first_id =
            add_manual_text_to_state(&state, "hello from command".to_string()).expect("adds text");
        let second_id =
            add_manual_text_to_state(&state, "hello from command".to_string()).expect("dedupes");

        assert_eq!(first_id, second_id);
        let entries = get_clipboard_history_from_state(&state, None).expect("history loads");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].content, "hello from command");
        assert_eq!(entries[0].source_app.as_deref(), Some("Manual"));
        assert_eq!(entries[0].source_app_path, None);
        assert!(!entries[0].is_external);
        assert_eq!(entries[0].use_count, 2);
    }

    #[test]
    fn commands_update_tags_pins_queue_and_settings() {
        let state = test_state();
        let first_id = add_manual_text_to_state(&state, "first".to_string()).expect("adds first");
        let second_id =
            add_manual_text_to_state(&state, "second".to_string()).expect("adds second");

        set_clipboard_tags_in_state(
            &state,
            first_id,
            vec![" work ".to_string(), "work".to_string(), "".to_string()],
        )
        .expect("tags save");
        set_clipboard_pinned_in_state(&state, first_id, true).expect("pin saves");
        set_paste_queue_in_state(&state, vec![second_id, first_id]).expect("queue saves");
        save_setting_in_state(&state, "theme".to_string(), "dark".to_string())
            .expect("setting saves");

        let filtered =
            get_clipboard_history_from_state(&state, Some("work".to_string())).expect("searches");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].id, first_id);
        assert_eq!(filtered[0].tags, vec!["work".to_string()]);
        assert!(filtered[0].is_pinned);
        assert_eq!(
            get_paste_queue_from_state(&state).expect("queue loads"),
            vec![second_id, first_id]
        );
        assert_eq!(
            get_setting_from_state(&state, "theme".to_string()).expect("setting loads"),
            Some("dark".to_string())
        );
    }

    #[test]
    fn delete_and_clear_delegate_to_repository() {
        let state = test_state();
        let pinned_id =
            add_manual_text_to_state(&state, "pinned".to_string()).expect("adds pinned");
        let deleted_id =
            add_manual_text_to_state(&state, "deleted".to_string()).expect("adds deleted");
        let cleared_id =
            add_manual_text_to_state(&state, "cleared".to_string()).expect("adds cleared");

        set_clipboard_pinned_in_state(&state, pinned_id, true).expect("pin saves");
        set_paste_queue_in_state(&state, vec![pinned_id, deleted_id, cleared_id])
            .expect("queue saves");

        delete_clipboard_entry_from_state(&state, deleted_id).expect("delete succeeds");
        clear_unpinned_history_from_state(&state).expect("clear succeeds");

        let entries = get_clipboard_history_from_state(&state, None).expect("history loads");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, pinned_id);
        assert_eq!(
            get_paste_queue_from_state(&state).expect("queue loads"),
            vec![pinned_id]
        );
    }

    #[test]
    fn copy_missing_entry_returns_error() {
        let state = test_state();

        let err = copy_entry_to_clipboard_from_state(&state, 404).expect_err("copy fails");

        assert_eq!(err, "clipboard entry not found");
    }

    #[test]
    fn image_data_url_rejects_paths_outside_attachments() {
        let state = test_state();
        let attachments_dir = state.data_dir.join("attachments");
        std::fs::create_dir_all(&attachments_dir).expect("attachments dir is created");
        let path = std::env::temp_dir().join(format!(
            "clipboard-mvp-outside-{}-{}.png",
            std::process::id(),
            now_ms()
        ));
        std::fs::write(&path, b"not really png").expect("outside image exists");

        let err = read_image_data_url_from_state(&state, path.to_string_lossy().to_string())
            .expect_err("outside path is rejected");

        std::fs::remove_file(&path).expect("outside image cleanup succeeds");
        assert_eq!(err, "image path is outside attachments directory");
    }

    #[test]
    fn file_image_data_url_reads_previewable_external_image_path() {
        let path = std::env::temp_dir().join(format!(
            "clipboard-mvp-image-{}-{}.png",
            std::process::id(),
            now_ms()
        ));
        let image = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]));
        image.save(&path).expect("image fixture is written");

        let url = read_file_image_data_url_from_content(path.to_string_lossy().to_string())
            .expect("image file is converted");

        std::fs::remove_file(&path).expect("image fixture cleanup succeeds");
        assert!(url.starts_with("data:image/png;base64,"));
    }
}
