# Windows Clipboard Tool MVP Design

## Goal

Build a Windows-only clipboard productivity tool inspired by TieZ, focused on the core daily workflow rather than the full feature set.

The first version should feel fast and practical: press a global hotkey, search recent clipboard items, preview the selected item, copy or paste it, organize important entries with pins and tags, and use a simple sequential paste queue for repetitive office work.

## Non-Goals

The MVP will not include cloud sync, WebDAV, MQTT, LAN file transfer, AI actions, cross-platform support, complex theme galleries, DPAPI encryption, OCR, account systems, or mobile companion features.

These are intentionally deferred so the first version can ship with a stable Windows desktop experience.

## Recommended Stack

- Desktop shell: Tauri 2
- Frontend: React, TypeScript, Vite
- Backend: Rust
- Storage: SQLite through Rust-side repository code
- Windows integration: Rust crates and Win32 APIs where needed

This stack keeps the app lightweight while still allowing native clipboard watching, global hotkeys, tray behavior, and controlled filesystem access.

## Product Scope

### Clipboard History

The app records clipboard changes while running in the tray.

Supported content types:

- Text
- Images
- File and folder paths copied from Explorer

Each entry stores content type, preview text, source application when available, timestamp, pinned state, tags, and use count.

The app should deduplicate repeated clipboard content by content hash. If an existing item is copied again, the app updates its timestamp and use count instead of creating noisy duplicates.

### Search And Management

The main window supports searching by text preview, source application, and tag.

Users can:

- Copy an entry back to the clipboard
- Delete one entry
- Clear all unpinned entries
- Pin or unpin an entry
- Add, remove, and rename tags

Pinned entries stay at the top of the list.

### Sequential Paste

Users can add entries to a paste queue and trigger a global hotkey to paste the next queued item.

The MVP queue can be simple:

- Queue is ordered manually by add order
- Paste-next removes or advances the item after successful paste
- Queue state is persisted so an accidental restart does not lose the workflow

### Settings

The MVP settings panel includes:

- Main window hotkey
- Sequential paste hotkey
- Launch at startup toggle
- Capture text toggle
- Capture images toggle
- Capture file paths toggle
- Deduplication toggle
- Clear history action

## UI Design

The main window uses a hybrid of quick launcher and management view.

Default layout:

- Top search input
- Left history list as the primary work area
- Right preview/details area on wide windows, collapsible detail panel on narrow windows
- Compact actions near the selected item

The window should be fast to open and usable with keyboard navigation. The management details should be available without making the default view feel heavy.

Core screens:

- Main clipboard window
- Tag editor modal or side panel
- Sequential paste queue panel
- Settings panel

Initial visual direction:

- Quiet desktop utility, not a marketing-style app
- Dense but readable list rows
- Clear content-type icons
- Stable row heights where possible
- Simple Windows-friendly visual treatment

## Architecture

### Frontend Modules

- `features/clipboard`: history list, preview, search, copy/delete/pin actions
- `features/tags`: tag editor and tag chips
- `features/pasteQueue`: queue panel and queue actions
- `features/settings`: settings form and hotkey controls
- `shared/api`: typed Tauri command wrappers
- `shared/types`: shared TypeScript models

The frontend should not access SQLite directly. It calls Tauri commands and renders returned DTOs.

### Rust Modules

- `app`: Tauri builder, tray, window, hotkey registration
- `commands`: Tauri command handlers
- `clipboard`: clipboard watcher and clipboard write/paste operations
- `repository`: SQLite schema, migrations, and query methods
- `settings`: typed settings access
- `paste_queue`: queue persistence and paste-next behavior
- `windows`: Windows-specific helpers for source app detection and hotkey/paste behavior

Rust owns all system integration and persistence. Commands should be thin adapters over module APIs rather than large mixed-responsibility functions.

## Data Model

### `clipboard_entries`

- `id INTEGER PRIMARY KEY`
- `content_type TEXT NOT NULL`
- `content TEXT NOT NULL`
- `preview TEXT NOT NULL`
- `source_app TEXT`
- `source_app_path TEXT`
- `timestamp INTEGER NOT NULL`
- `content_hash TEXT NOT NULL`
- `is_pinned INTEGER NOT NULL DEFAULT 0`
- `pinned_order INTEGER NOT NULL DEFAULT 0`
- `use_count INTEGER NOT NULL DEFAULT 0`
- `is_external INTEGER NOT NULL DEFAULT 0`

Images may be saved under an app-owned attachments directory, with `content` storing the file path and `is_external = 1`.

### `tags`

- `name TEXT PRIMARY KEY`
- `color TEXT`

### `entry_tags`

- `entry_id INTEGER NOT NULL`
- `tag TEXT NOT NULL`
- Primary key: `(entry_id, tag)`

### `settings`

- `key TEXT PRIMARY KEY`
- `value TEXT NOT NULL`

### `paste_queue`

- `position INTEGER PRIMARY KEY`
- `entry_id INTEGER NOT NULL`

## Data Flow

Clipboard capture:

1. Rust clipboard watcher detects a changed clipboard payload.
2. Content is normalized into an internal clipboard entry.
3. Repository computes or receives a content hash.
4. Repository inserts a new row or updates an existing row when deduplication matches.
5. Backend emits a `clipboard-changed` event.
6. React refetches the visible history page.

Copy from history:

1. User selects an entry and clicks copy or presses Enter.
2. React calls a Tauri command with the entry id.
3. Rust loads the full entry content.
4. Rust writes it to the Windows clipboard.
5. Repository increments use count and may update timestamp.

Sequential paste:

1. User adds entries to the paste queue.
2. Queue is persisted in SQLite.
3. Global paste-next hotkey calls Rust.
4. Rust writes the next entry to clipboard and sends a paste keystroke to the previously focused window.
5. Queue advances after the paste operation returns successfully.

## Error Handling

Expected failures should produce user-visible but non-crashing feedback:

- Clipboard read failure: ignore the cycle and log the reason.
- Clipboard write failure: show a toast and keep the entry unchanged.
- Missing external image/file attachment: show a missing-file preview state.
- SQLite lock or migration failure: show a startup error and avoid data mutation.
- Hotkey registration conflict: keep the previous hotkey and show validation feedback.
- Paste-next without queue items: show a small toast or no-op.

Logs should be written to an app data directory for debugging.

## Testing Strategy

Unit tests:

- Content hash and deduplication behavior
- Repository CRUD and tag queries
- Settings parsing and defaults
- Paste queue ordering and advancement

Integration tests:

- SQLite migrations from empty database
- Insert/search/delete/pin/tag flows
- Queue persistence across restart-like repository reload

Manual Windows verification:

- Text capture from common apps
- Image capture and preview
- File path capture from Explorer
- Global hotkey opens window
- Copy selected entry
- Paste-next hotkey into Notepad
- Tray hide/show and quit

## Milestones

1. Scaffold Tauri + React app and base window.
2. Add SQLite schema, migrations, and repository layer.
3. Implement clipboard watcher for text.
4. Implement history UI with search, copy, delete, and pin.
5. Add image and file path capture.
6. Add tags and tag search.
7. Add sequential paste queue.
8. Add settings, hotkeys, tray behavior, and startup polish.
9. Run build and Windows manual verification checklist.

## Default Decisions

The default implementation will use this set of decisions unless changed during implementation:

- Build Windows-only first.
- Use Tauri 2 rather than Electron or .NET.
- Use a lightweight main window with expandable management details.
- Keep sync and network features out of the MVP.
- Persist images as files in the app data directory.
- Keep sensitive-content encryption out of the first version.
