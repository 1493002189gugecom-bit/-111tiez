use crate::repository::Repository;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tauri::{App, Manager};

#[derive(Clone)]
pub struct AppState {
    pub repo: Repository,
    #[allow(dead_code)]
    pub data_dir: PathBuf,
    #[allow(dead_code)]
    pub(crate) watcher_running: Arc<AtomicBool>,
}

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_dir)?;
    std::fs::create_dir_all(data_dir.join("attachments"))?;

    let db_path = data_dir.join("clipboard.db");
    let repo = Repository::open(&db_path).map_err(|err| {
        std::io::Error::other(format!(
            "open SQLite repository at {}: {}",
            db_path.display(),
            err
        ))
    })?;

    let watcher_running = Arc::new(AtomicBool::new(true));
    let attachments_dir = data_dir.join("attachments");
    crate::clipboard::start_text_watcher(
        app.handle().clone(),
        repo.clone(),
        attachments_dir,
        watcher_running.clone(),
    );

    app.manage(AppState {
        repo,
        data_dir,
        watcher_running,
    });

    setup_tray(app)?;
    setup_hotkeys(app)?;

    Ok(())
}

fn setup_tray(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};

    let show = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let icon = app
        .default_window_icon()
        .cloned()
        .ok_or_else(|| std::io::Error::other("default window icon is missing"))?;

    let _tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("Clipboard Tool")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            if event.id.as_ref() == "show" {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            if event.id.as_ref() == "quit" {
                app.exit(0);
            }
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    ..
                }
            ) {
                if let Some(window) = tray.app_handle().get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
        })
        .build(app)?;

    Ok(())
}

fn setup_hotkeys(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    use crate::settings::{get_or_default, MAIN_HOTKEY, PASTE_NEXT_HOTKEY};
    use tauri_plugin_global_shortcut::{
        Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
    };

    let state = app.state::<AppState>();
    let _main_hotkey = get_or_default(&state.repo, MAIN_HOTKEY, "Ctrl+Alt+Space");
    let _paste_next_hotkey = get_or_default(&state.repo, PASTE_NEXT_HOTKEY, "Alt+V");
    let main = Shortcut::new(Some(Modifiers::ALT | Modifiers::CONTROL), Code::Space);
    let paste_next = Shortcut::new(Some(Modifiers::ALT), Code::KeyV);
    let handle = app.handle().clone();

    app.global_shortcut().on_shortcut(main, |app, _, event| {
        if event.state() == ShortcutState::Pressed {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
    })?;

    app.global_shortcut()
        .on_shortcut(paste_next, move |_, _, event| {
            if event.state() == ShortcutState::Pressed {
                if let Some(state) = handle.try_state::<AppState>() {
                    let _ = crate::paste_queue::paste_next(&state.repo);
                }
            }
        })?;

    Ok(())
}
