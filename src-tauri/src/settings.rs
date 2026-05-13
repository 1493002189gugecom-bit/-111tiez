use crate::repository::Repository;

pub const MAIN_HOTKEY: &str = "hotkey.main";
pub const PASTE_NEXT_HOTKEY: &str = "hotkey.paste_next";

pub fn get_or_default(repo: &Repository, key: &str, default_value: &str) -> String {
    repo.get_setting(key)
        .ok()
        .flatten()
        .unwrap_or_else(|| default_value.to_string())
}
