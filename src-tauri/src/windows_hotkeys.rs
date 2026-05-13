use crate::repository::Repository;
use crate::settings::{get_or_default, MAIN_HOTKEY, PASTE_NEXT_HOTKEY};
use tauri::AppHandle;

#[cfg(target_os = "windows")]
pub fn start_hotkey_listener(app: AppHandle, repo: Repository) {
    use std::thread;
    use tauri::Emitter;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_SPACE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    const SHOW_MAIN_ID: i32 = 1;
    const PASTE_NEXT_ID: i32 = 2;

    let _main_hotkey = get_or_default(&repo, MAIN_HOTKEY, "Ctrl+Alt+Space");
    let _paste_next_hotkey = get_or_default(&repo, PASTE_NEXT_HOTKEY, "Alt+V");

    thread::spawn(move || unsafe {
        let show_main_registered = RegisterHotKey(
            None,
            SHOW_MAIN_ID,
            MOD_CONTROL | MOD_ALT | MOD_NOREPEAT,
            VK_SPACE.0 as u32,
        )
        .is_ok();
        let paste_next_registered =
            RegisterHotKey(None, PASTE_NEXT_ID, MOD_ALT | MOD_NOREPEAT, b'V' as u32).is_ok();

        if !show_main_registered && !paste_next_registered {
            return;
        }

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).as_bool() {
            if message.message != WM_HOTKEY {
                continue;
            }

            match message.wParam.0 as i32 {
                SHOW_MAIN_ID if show_main_registered => crate::app::show_main_window(&app),
                PASTE_NEXT_ID if paste_next_registered => {
                    let _ = crate::paste_queue::paste_next(&repo);
                    let _ = app.emit("clipboard-changed", ());
                }
                _ => {}
            }
        }

        if show_main_registered {
            let _ = UnregisterHotKey(None, SHOW_MAIN_ID);
        }
        if paste_next_registered {
            let _ = UnregisterHotKey(None, PASTE_NEXT_ID);
        }
    });
}

#[cfg(not(target_os = "windows"))]
pub fn start_hotkey_listener(_app: AppHandle, _repo: Repository) {}
