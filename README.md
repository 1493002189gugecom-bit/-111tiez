# Windows Clipboard Tool

A Windows-only clipboard productivity MVP built with Tauri, React, Rust, and SQLite.

## Features

- Text clipboard history
- File-path detection for Windows-style path lists
- Image capture saved under the app data attachments directory
- Search across previews, source app names, and tags
- Pins
- Tags
- Sequential paste queue
- Tray show and quit behavior
- Global hotkeys: Ctrl+Alt+Space to show the app, Alt+V to paste the next queued entry

## Development

```powershell
npm install
npm run tauri dev
```

## Verification

```powershell
npm test
npm run build
cd src-tauri
cargo test
cd ..
```

## Manual Windows Smoke Test

- Start the app with `npm run tauri dev`.
- Copy text from Notepad and confirm it appears in history within about one second.
- Search for the copied text.
- Pin an item and confirm it stays at the top.
- Add a tag and search by that tag.
- Copy a Windows file path and confirm it appears as `file`.
- Add two text entries to the queue, focus Notepad, and press Alt+V twice to paste in order.
- Left-click the tray icon and confirm the window shows.
- Use the tray Quit menu item and confirm the app exits.
