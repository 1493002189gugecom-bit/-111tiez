use arboard::Clipboard;

pub fn write_text(content: &str) -> Result<(), String> {
    let mut clipboard = Clipboard::new().map_err(|err| err.to_string())?;
    clipboard
        .set_text(content.to_string())
        .map_err(|err| err.to_string())
}
