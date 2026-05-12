# Windows Clipboard Tool MVP Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the approved Windows-only clipboard MVP with history, search, pins, tags, file/image capture, a paste queue, settings, tray behavior, and global hotkeys.

**Architecture:** Use Tauri 2 as the desktop shell, React for the main window, and Rust modules for clipboard/system integration and SQLite persistence. Keep Tauri commands thin; domain logic lives in focused Rust modules with unit tests, while React calls typed command wrappers.

**Tech Stack:** Tauri 2, React, TypeScript, Vite, Rust 2021, rusqlite, arboard, tauri-plugin-global-shortcut, tauri-plugin-autostart, Vitest.

---

## File Structure

The implementation should produce this project shape:

- `package.json`: npm scripts and frontend dependencies.
- `vite.config.ts`: Vite + React config with Tauri-friendly dev server.
- `tsconfig.json`, `tsconfig.node.json`: TypeScript settings.
- `index.html`: Vite entry document.
- `src/main.tsx`: React bootstrap.
- `src/App.tsx`: top-level app composition.
- `src/styles.css`: MVP desktop utility styling.
- `src/shared/types.ts`: TypeScript DTOs mirrored from Rust.
- `src/shared/api.ts`: typed wrappers around `invoke`.
- `src/features/clipboard/*`: history list, detail panel, search, item actions.
- `src/features/tags/*`: tag chips and tag editor.
- `src/features/pasteQueue/*`: paste queue panel.
- `src/features/settings/*`: settings panel.
- `src-tauri/Cargo.toml`: Rust dependencies.
- `src-tauri/tauri.conf.json`: window, identifier, bundle metadata.
- `src-tauri/build.rs`: Tauri build hook.
- `src-tauri/src/main.rs`: Tauri builder and command registration.
- `src-tauri/src/app.rs`: startup orchestration, tray, hotkeys, app state.
- `src-tauri/src/domain.rs`: core structs and content hashing.
- `src-tauri/src/repository.rs`: SQLite schema, migrations, CRUD, search, tags, queue.
- `src-tauri/src/commands.rs`: Tauri command handlers.
- `src-tauri/src/clipboard.rs`: clipboard watcher and clipboard writes.
- `src-tauri/src/paste_queue.rs`: paste-next behavior.
- `src-tauri/src/settings.rs`: defaults and settings parsing.
- `src-tauri/src/windows.rs`: Windows-specific source app and paste helpers.

---

## Task 1: Scaffold Tauri React Project

**Files:**
- Create: `package.json`
- Create: `index.html`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `tsconfig.node.json`
- Create: `src/main.tsx`
- Create: `src/App.tsx`
- Create: `src/styles.css`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/src/main.rs`

- [ ] **Step 1: Generate the app skeleton**

Run:

```powershell
npm create tauri-app@latest . -- --template react-ts --manager npm
```

Expected: project files are generated in the current directory without deleting `docs/` or `.gitignore`.

- [ ] **Step 2: Install frontend and Tauri plugins**

Run:

```powershell
npm install
npm install @tauri-apps/api @tauri-apps/plugin-autostart @tauri-apps/plugin-opener lucide-react clsx
npm install -D vitest @testing-library/react @testing-library/user-event @testing-library/jest-dom jsdom
```

Expected: `package-lock.json` is created and dependencies install successfully.

- [ ] **Step 3: Add Rust dependencies**

Modify `src-tauri/Cargo.toml` dependencies to include:

```toml
tauri = { version = "2", features = ["tray-icon", "image-png"] }
tauri-plugin-opener = "2"
tauri-plugin-global-shortcut = "2"
tauri-plugin-autostart = "2"
tauri-plugin-single-instance = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
rusqlite = { version = "0.31", features = ["bundled"] }
chrono = "0.4"
sha2 = "0.10"
base64 = "0.22"
arboard = "3"
image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }
dirs = "5"
```

Expected: Cargo accepts the dependency graph.

- [ ] **Step 4: Verify the scaffold builds**

Run:

```powershell
npm run build
cd src-tauri
cargo test
cd ..
```

Expected: frontend build passes, and Rust tests pass with generated defaults.

- [ ] **Step 5: Commit**

Run:

```powershell
git add package.json package-lock.json index.html vite.config.ts tsconfig.json tsconfig.node.json src src-tauri
git commit -m "chore: scaffold tauri react app"
```

Expected: commit succeeds.

---

## Task 2: Domain Types And Hashing

**Files:**
- Create: `src-tauri/src/domain.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Write failing Rust tests**

Create `src-tauri/src/domain.rs` with tests first:

```rust
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClipboardContentType {
    Text,
    Image,
    File,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub id: i64,
    pub content_type: ClipboardContentType,
    pub content: String,
    pub preview: String,
    pub source_app: Option<String>,
    pub source_app_path: Option<String>,
    pub timestamp: i64,
    pub content_hash: String,
    pub is_pinned: bool,
    pub pinned_order: i64,
    pub use_count: i64,
    pub is_external: bool,
    pub tags: Vec<String>,
}

pub fn now_ms() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn hash_content(content_type: &ClipboardContentType, content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(format!("{:?}:", content_type).as_bytes());
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn preview_for(content_type: &ClipboardContentType, content: &str) -> String {
    match content_type {
        ClipboardContentType::Text => content.chars().take(160).collect(),
        ClipboardContentType::File => content.lines().take(3).collect::<Vec<_>>().join("\n"),
        ClipboardContentType::Image => "Image".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_changes_when_content_type_changes() {
        let text_hash = hash_content(&ClipboardContentType::Text, "same");
        let file_hash = hash_content(&ClipboardContentType::File, "same");
        assert_ne!(text_hash, file_hash);
    }

    #[test]
    fn text_preview_truncates_without_breaking_empty_text() {
        assert_eq!(preview_for(&ClipboardContentType::Text, ""), "");
        assert_eq!(preview_for(&ClipboardContentType::Text, &"a".repeat(200)).len(), 160);
    }

    #[test]
    fn file_preview_uses_first_three_lines() {
        assert_eq!(
            preview_for(&ClipboardContentType::File, "a\nb\nc\nd"),
            "a\nb\nc"
        );
    }
}
```

- [ ] **Step 2: Wire the module**

Modify `src-tauri/src/main.rs` near the top:

```rust
mod domain;
```

- [ ] **Step 3: Run tests**

Run:

```powershell
cd src-tauri
cargo test domain
cd ..
```

Expected: all domain tests pass.

- [ ] **Step 4: Commit**

Run:

```powershell
git add src-tauri/src/domain.rs src-tauri/src/main.rs
git commit -m "feat: add clipboard domain model"
```

Expected: commit succeeds.

---

## Task 3: SQLite Repository And Migrations

**Files:**
- Create: `src-tauri/src/repository.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Write repository tests and implementation**

Create `src-tauri/src/repository.rs`:

```rust
use crate::domain::{hash_content, now_ms, preview_for, ClipboardContentType, ClipboardEntry};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Repository {
    conn: Arc<Mutex<Connection>>,
}

impl Repository {
    pub fn open(path: &Path) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|e| e.to_string())?;
        let repo = Self { conn: Arc::new(Mutex::new(conn)) };
        repo.migrate()?;
        Ok(repo)
    }

    pub fn in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        let repo = Self { conn: Arc::new(Mutex::new(conn)) };
        repo.migrate()?;
        Ok(repo)
    }

    pub fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS clipboard_entries (
                id INTEGER PRIMARY KEY,
                content_type TEXT NOT NULL,
                content TEXT NOT NULL,
                preview TEXT NOT NULL,
                source_app TEXT,
                source_app_path TEXT,
                timestamp INTEGER NOT NULL,
                content_hash TEXT NOT NULL,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                pinned_order INTEGER NOT NULL DEFAULT 0,
                use_count INTEGER NOT NULL DEFAULT 0,
                is_external INTEGER NOT NULL DEFAULT 0
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_clipboard_entries_hash
                ON clipboard_entries(content_type, content_hash);
            CREATE INDEX IF NOT EXISTS idx_clipboard_entries_order
                ON clipboard_entries(is_pinned, pinned_order, timestamp);
            CREATE TABLE IF NOT EXISTS tags (
                name TEXT PRIMARY KEY,
                color TEXT
            );
            CREATE TABLE IF NOT EXISTS entry_tags (
                entry_id INTEGER NOT NULL,
                tag TEXT NOT NULL,
                PRIMARY KEY(entry_id, tag)
            );
            CREATE INDEX IF NOT EXISTS idx_entry_tags_tag ON entry_tags(tag);
            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS paste_queue (
                position INTEGER PRIMARY KEY,
                entry_id INTEGER NOT NULL
            );
            ",
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn upsert_clipboard(
        &self,
        content_type: ClipboardContentType,
        content: String,
        source_app: Option<String>,
        source_app_path: Option<String>,
        is_external: bool,
        deduplicate: bool,
    ) -> Result<i64, String> {
        let hash = hash_content(&content_type, &content);
        let preview = preview_for(&content_type, &content);
        let timestamp = now_ms();
        let content_type_text = content_type_to_db(&content_type);
        let conn = self.conn.lock().map_err(|e| e.to_string())?;

        if deduplicate {
            let existing_id: Option<i64> = conn
                .query_row(
                    "SELECT id FROM clipboard_entries WHERE content_type = ?1 AND content_hash = ?2",
                    params![content_type_text, hash],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            if let Some(id) = existing_id {
                conn.execute(
                    "UPDATE clipboard_entries
                     SET timestamp = ?1, use_count = use_count + 1, source_app = ?2, source_app_path = ?3
                     WHERE id = ?4",
                    params![timestamp, source_app, source_app_path, id],
                )
                .map_err(|e| e.to_string())?;
                return Ok(id);
            }
        }

        conn.execute(
            "INSERT INTO clipboard_entries
             (content_type, content, preview, source_app, source_app_path, timestamp, content_hash, is_external)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                content_type_text,
                content,
                preview,
                source_app,
                source_app_path,
                timestamp,
                hash,
                if is_external { 1 } else { 0 }
            ],
        )
        .map_err(|e| e.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_entries(&self, query: Option<&str>, limit: i64) -> Result<Vec<ClipboardEntry>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let like_query = query.map(|q| format!("%{}%", q.trim()));
        let sql = if like_query.is_some() {
            "SELECT DISTINCT e.id, e.content_type, e.content, e.preview, e.source_app, e.source_app_path,
                    e.timestamp, e.content_hash, e.is_pinned, e.pinned_order, e.use_count, e.is_external
             FROM clipboard_entries e
             LEFT JOIN entry_tags et ON e.id = et.entry_id
             WHERE e.preview LIKE ?1 OR e.source_app LIKE ?1 OR et.tag LIKE ?1
             ORDER BY e.is_pinned DESC, e.pinned_order DESC, e.timestamp DESC, e.id DESC
             LIMIT ?2"
        } else {
            "SELECT e.id, e.content_type, e.content, e.preview, e.source_app, e.source_app_path,
                    e.timestamp, e.content_hash, e.is_pinned, e.pinned_order, e.use_count, e.is_external
             FROM clipboard_entries e
             ORDER BY e.is_pinned DESC, e.pinned_order DESC, e.timestamp DESC, e.id DESC
             LIMIT ?2"
        };

        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = if let Some(value) = like_query {
            stmt.query(params![value, limit]).map_err(|e| e.to_string())?
        } else {
            stmt.query(params![rusqlite::types::Null, limit]).map_err(|e| e.to_string())?
        };

        let mut out = Vec::new();
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let id: i64 = row.get(0).map_err(|e| e.to_string())?;
            out.push(ClipboardEntry {
                id,
                content_type: content_type_from_db(row.get::<_, String>(1).map_err(|e| e.to_string())?.as_str()),
                content: row.get(2).map_err(|e| e.to_string())?,
                preview: row.get(3).map_err(|e| e.to_string())?,
                source_app: row.get(4).map_err(|e| e.to_string())?,
                source_app_path: row.get(5).map_err(|e| e.to_string())?,
                timestamp: row.get(6).map_err(|e| e.to_string())?,
                content_hash: row.get(7).map_err(|e| e.to_string())?,
                is_pinned: row.get::<_, i64>(8).map_err(|e| e.to_string())? == 1,
                pinned_order: row.get(9).map_err(|e| e.to_string())?,
                use_count: row.get(10).map_err(|e| e.to_string())?,
                is_external: row.get::<_, i64>(11).map_err(|e| e.to_string())? == 1,
                tags: self.tags_for_id_with_conn(&conn, id)?,
            });
        }
        Ok(out)
    }

    pub fn get_entry(&self, id: i64) -> Result<Option<ClipboardEntry>, String> {
        Ok(self.list_entries(None, 10_000)?.into_iter().find(|entry| entry.id == id))
    }

    pub fn delete_entry(&self, id: i64) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM entry_tags WHERE entry_id = ?1", params![id]).map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM paste_queue WHERE entry_id = ?1", params![id]).map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM clipboard_entries WHERE id = ?1", params![id]).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn clear_unpinned(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM entry_tags WHERE entry_id IN (SELECT id FROM clipboard_entries WHERE is_pinned = 0)", []).map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM paste_queue WHERE entry_id IN (SELECT id FROM clipboard_entries WHERE is_pinned = 0)", []).map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM clipboard_entries WHERE is_pinned = 0", []).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_pinned(&self, id: i64, pinned: bool) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let order = if pinned { now_ms() } else { 0 };
        conn.execute(
            "UPDATE clipboard_entries SET is_pinned = ?1, pinned_order = ?2 WHERE id = ?3",
            params![if pinned { 1 } else { 0 }, order, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_entry_tags(&self, id: i64, tags: Vec<String>) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM entry_tags WHERE entry_id = ?1", params![id]).map_err(|e| e.to_string())?;
        for tag in tags {
            let clean = tag.trim();
            if clean.is_empty() {
                continue;
            }
            conn.execute("INSERT OR IGNORE INTO tags(name) VALUES (?1)", params![clean]).map_err(|e| e.to_string())?;
            conn.execute("INSERT OR IGNORE INTO entry_tags(entry_id, tag) VALUES (?1, ?2)", params![id, clean]).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.query_row("SELECT value FROM settings WHERE key = ?1", params![key], |row| row.get(0))
            .optional()
            .map_err(|e| e.to_string())
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn set_queue(&self, ids: Vec<i64>) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        conn.execute("DELETE FROM paste_queue", []).map_err(|e| e.to_string())?;
        for (idx, id) in ids.into_iter().enumerate() {
            conn.execute("INSERT INTO paste_queue(position, entry_id) VALUES (?1, ?2)", params![idx as i64, id]).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn queue_ids(&self) -> Result<Vec<i64>, String> {
        let conn = self.conn.lock().map_err(|e| e.to_string())?;
        let mut stmt = conn.prepare("SELECT entry_id FROM paste_queue ORDER BY position ASC").map_err(|e| e.to_string())?;
        let rows = stmt.query_map([], |row| row.get::<_, i64>(0)).map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }

    pub fn pop_queue_front(&self) -> Result<Option<i64>, String> {
        let ids = self.queue_ids()?;
        let Some(first) = ids.first().copied() else {
            return Ok(None);
        };
        self.set_queue(ids.into_iter().skip(1).collect())?;
        Ok(Some(first))
    }

    fn tags_for_id_with_conn(&self, conn: &Connection, id: i64) -> Result<Vec<String>, String> {
        let mut stmt = conn.prepare("SELECT tag FROM entry_tags WHERE entry_id = ?1 ORDER BY tag ASC").map_err(|e| e.to_string())?;
        let rows = stmt.query_map(params![id], |row| row.get::<_, String>(0)).map_err(|e| e.to_string())?;
        rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
    }
}

pub fn content_type_to_db(value: &ClipboardContentType) -> &'static str {
    match value {
        ClipboardContentType::Text => "text",
        ClipboardContentType::Image => "image",
        ClipboardContentType::File => "file",
    }
}

pub fn content_type_from_db(value: &str) -> ClipboardContentType {
    match value {
        "image" => ClipboardContentType::Image,
        "file" => ClipboardContentType::File,
        _ => ClipboardContentType::Text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_deduplicates_and_updates_use_count() {
        let repo = Repository::in_memory().unwrap();
        let first = repo.upsert_clipboard(ClipboardContentType::Text, "hello".into(), None, None, false, true).unwrap();
        let second = repo.upsert_clipboard(ClipboardContentType::Text, "hello".into(), None, None, false, true).unwrap();
        assert_eq!(first, second);
        let entry = repo.get_entry(first).unwrap().unwrap();
        assert_eq!(entry.use_count, 1);
    }

    #[test]
    fn search_finds_tagged_entries() {
        let repo = Repository::in_memory().unwrap();
        let id = repo.upsert_clipboard(ClipboardContentType::Text, "invoice data".into(), Some("Excel".into()), None, false, true).unwrap();
        repo.set_entry_tags(id, vec!["finance".into()]).unwrap();
        let rows = repo.list_entries(Some("finance"), 20).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].id, id);
    }

    #[test]
    fn clear_unpinned_keeps_pinned_entries() {
        let repo = Repository::in_memory().unwrap();
        let keep = repo.upsert_clipboard(ClipboardContentType::Text, "keep".into(), None, None, false, true).unwrap();
        let remove = repo.upsert_clipboard(ClipboardContentType::Text, "remove".into(), None, None, false, true).unwrap();
        repo.set_pinned(keep, true).unwrap();
        repo.clear_unpinned().unwrap();
        assert!(repo.get_entry(keep).unwrap().is_some());
        assert!(repo.get_entry(remove).unwrap().is_none());
    }

    #[test]
    fn queue_persists_order_and_pops_front() {
        let repo = Repository::in_memory().unwrap();
        repo.set_queue(vec![3, 1, 2]).unwrap();
        assert_eq!(repo.queue_ids().unwrap(), vec![3, 1, 2]);
        assert_eq!(repo.pop_queue_front().unwrap(), Some(3));
        assert_eq!(repo.queue_ids().unwrap(), vec![1, 2]);
    }
}
```

- [ ] **Step 2: Wire the module**

Modify `src-tauri/src/main.rs`:

```rust
mod domain;
mod repository;
```

- [ ] **Step 3: Run tests**

Run:

```powershell
cd src-tauri
cargo test repository
cd ..
```

Expected: repository tests pass.

- [ ] **Step 4: Commit**

Run:

```powershell
git add src-tauri/src/repository.rs src-tauri/src/main.rs
git commit -m "feat: add sqlite clipboard repository"
```

Expected: commit succeeds.

---

## Task 4: Tauri State And Commands

**Files:**
- Create: `src-tauri/src/app.rs`
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Add app state**

Create `src-tauri/src/app.rs`:

```rust
use crate::repository::Repository;
use std::path::PathBuf;
use tauri::{App, Manager};

#[derive(Clone)]
pub struct AppState {
    pub repo: Repository,
    pub data_dir: PathBuf,
}

pub fn setup(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_dir)?;
    std::fs::create_dir_all(data_dir.join("attachments"))?;
    let repo = Repository::open(&data_dir.join("clipboard.db"))?;
    app.manage(AppState { repo, data_dir });
    Ok(())
}
```

- [ ] **Step 2: Add command handlers**

Create `src-tauri/src/commands.rs`:

```rust
use crate::app::AppState;
use crate::domain::{ClipboardContentType, ClipboardEntry};
use tauri::State;

#[tauri::command]
pub fn get_clipboard_history(state: State<AppState>, query: Option<String>) -> Result<Vec<ClipboardEntry>, String> {
    state.repo.list_entries(query.as_deref(), 200)
}

#[tauri::command]
pub fn add_manual_text(state: State<AppState>, content: String) -> Result<i64, String> {
    state.repo.upsert_clipboard(ClipboardContentType::Text, content, Some("Manual".into()), None, false, true)
}

#[tauri::command]
pub fn delete_clipboard_entry(state: State<AppState>, id: i64) -> Result<(), String> {
    state.repo.delete_entry(id)
}

#[tauri::command]
pub fn clear_unpinned_history(state: State<AppState>) -> Result<(), String> {
    state.repo.clear_unpinned()
}

#[tauri::command]
pub fn set_clipboard_pinned(state: State<AppState>, id: i64, pinned: bool) -> Result<(), String> {
    state.repo.set_pinned(id, pinned)
}

#[tauri::command]
pub fn set_clipboard_tags(state: State<AppState>, id: i64, tags: Vec<String>) -> Result<(), String> {
    state.repo.set_entry_tags(id, tags)
}

#[tauri::command]
pub fn get_paste_queue(state: State<AppState>) -> Result<Vec<i64>, String> {
    state.repo.queue_ids()
}

#[tauri::command]
pub fn set_paste_queue(state: State<AppState>, ids: Vec<i64>) -> Result<(), String> {
    state.repo.set_queue(ids)
}

#[tauri::command]
pub fn save_setting(state: State<AppState>, key: String, value: String) -> Result<(), String> {
    state.repo.set_setting(&key, &value)
}

#[tauri::command]
pub fn get_setting(state: State<AppState>, key: String) -> Result<Option<String>, String> {
    state.repo.get_setting(&key)
}
```

- [ ] **Step 3: Register setup and commands**

Modify `src-tauri/src/main.rs`:

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod commands;
mod domain;
mod repository;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app::setup(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_clipboard_history,
            commands::add_manual_text,
            commands::delete_clipboard_entry,
            commands::clear_unpinned_history,
            commands::set_clipboard_pinned,
            commands::set_clipboard_tags,
            commands::get_paste_queue,
            commands::set_paste_queue,
            commands::save_setting,
            commands::get_setting
        ])
        .run(tauri::generate_context!())
        .expect("failed to run app");
}
```

- [ ] **Step 4: Verify command code compiles**

Run:

```powershell
cd src-tauri
cargo test
cd ..
```

Expected: all Rust tests pass.

- [ ] **Step 5: Commit**

Run:

```powershell
git add src-tauri/src/app.rs src-tauri/src/commands.rs src-tauri/src/main.rs
git commit -m "feat: expose clipboard repository commands"
```

Expected: commit succeeds.

---

## Task 5: Frontend API, Types, And History UI

**Files:**
- Create: `src/shared/types.ts`
- Create: `src/shared/api.ts`
- Create: `src/features/clipboard/ClipboardView.tsx`
- Create: `src/features/clipboard/ClipboardView.test.tsx`
- Modify: `src/App.tsx`
- Modify: `src/styles.css`
- Modify: `package.json`

- [ ] **Step 1: Add Vitest config**

Modify `vite.config.ts`:

```ts
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  test: {
    environment: "jsdom",
    globals: true,
    setupFiles: ["./src/test/setup.ts"],
  },
});
```

Create `src/test/setup.ts`:

```ts
import "@testing-library/jest-dom/vitest";
```

Modify `package.json` scripts:

```json
{
  "test": "vitest run",
  "build": "tsc && vite build",
  "dev": "vite",
  "tauri": "tauri"
}
```

- [ ] **Step 2: Add shared types and API wrappers**

Create `src/shared/types.ts`:

```ts
export type ClipboardContentType = "text" | "image" | "file";

export interface ClipboardEntry {
  id: number;
  content_type: ClipboardContentType;
  content: string;
  preview: string;
  source_app: string | null;
  source_app_path: string | null;
  timestamp: number;
  content_hash: string;
  is_pinned: boolean;
  pinned_order: number;
  use_count: number;
  is_external: boolean;
  tags: string[];
}
```

Create `src/shared/api.ts`:

```ts
import { invoke } from "@tauri-apps/api/core";
import type { ClipboardEntry } from "./types";

export const api = {
  history(query?: string) {
    return invoke<ClipboardEntry[]>("get_clipboard_history", { query: query || null });
  },
  addManualText(content: string) {
    return invoke<number>("add_manual_text", { content });
  },
  deleteEntry(id: number) {
    return invoke<void>("delete_clipboard_entry", { id });
  },
  clearUnpinned() {
    return invoke<void>("clear_unpinned_history");
  },
  setPinned(id: number, pinned: boolean) {
    return invoke<void>("set_clipboard_pinned", { id, pinned });
  },
  setTags(id: number, tags: string[]) {
    return invoke<void>("set_clipboard_tags", { id, tags });
  },
  getQueue() {
    return invoke<number[]>("get_paste_queue");
  },
  setQueue(ids: number[]) {
    return invoke<void>("set_paste_queue", { ids });
  },
};
```

- [ ] **Step 3: Write the failing UI test**

Create `src/features/clipboard/ClipboardView.test.tsx`:

```tsx
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ClipboardView } from "./ClipboardView";
import type { ClipboardEntry } from "../../shared/types";

const entries: ClipboardEntry[] = [
  {
    id: 1,
    content_type: "text",
    content: "alpha body",
    preview: "alpha body",
    source_app: "Notepad",
    source_app_path: null,
    timestamp: 1,
    content_hash: "a",
    is_pinned: true,
    pinned_order: 2,
    use_count: 0,
    is_external: false,
    tags: ["work"],
  },
];

describe("ClipboardView", () => {
  it("renders history and selects an entry", async () => {
    render(
      <ClipboardView
        entries={entries}
        query=""
        onQueryChange={() => undefined}
        onRefresh={() => undefined}
        onCopy={() => undefined}
        onDelete={() => undefined}
        onTogglePin={() => undefined}
        onTagsChange={() => undefined}
        queueIds={[]}
        onQueueChange={() => undefined}
      />
    );
    await userEvent.click(screen.getByText("alpha body"));
    expect(screen.getByText("Notepad")).toBeInTheDocument();
    expect(screen.getByText("work")).toBeInTheDocument();
  });

  it("calls copy when copy button is clicked", async () => {
    const onCopy = vi.fn();
    render(
      <ClipboardView
        entries={entries}
        query=""
        onQueryChange={() => undefined}
        onRefresh={() => undefined}
        onCopy={onCopy}
        onDelete={() => undefined}
        onTogglePin={() => undefined}
        onTagsChange={() => undefined}
        queueIds={[]}
        onQueueChange={() => undefined}
      />
    );
    await userEvent.click(screen.getByRole("button", { name: "Copy" }));
    expect(onCopy).toHaveBeenCalledWith(entries[0]);
  });
});
```

- [ ] **Step 4: Implement `ClipboardView`**

Create `src/features/clipboard/ClipboardView.tsx`:

```tsx
import { useMemo, useState } from "react";
import { Copy, Pin, PinOff, Plus, RefreshCw, Search, Trash2 } from "lucide-react";
import type { ClipboardEntry } from "../../shared/types";

interface Props {
  entries: ClipboardEntry[];
  query: string;
  onQueryChange: (value: string) => void;
  onRefresh: () => void;
  onCopy: (entry: ClipboardEntry) => void;
  onDelete: (entry: ClipboardEntry) => void;
  onTogglePin: (entry: ClipboardEntry) => void;
  onTagsChange: (entry: ClipboardEntry, tags: string[]) => void;
  queueIds: number[];
  onQueueChange: (ids: number[]) => void;
}

export function ClipboardView(props: Props) {
  const [selectedId, setSelectedId] = useState<number | null>(props.entries[0]?.id ?? null);
  const selected = useMemo(
    () => props.entries.find((entry) => entry.id === selectedId) ?? props.entries[0],
    [props.entries, selectedId]
  );

  function addToQueue(entry: ClipboardEntry) {
    if (!props.queueIds.includes(entry.id)) {
      props.onQueueChange([...props.queueIds, entry.id]);
    }
  }

  return (
    <main className="app-shell">
      <section className="history-pane">
        <div className="toolbar">
          <div className="search-box">
            <Search size={16} />
            <input
              value={props.query}
              onChange={(event) => props.onQueryChange(event.target.value)}
              aria-label="Search clipboard"
            />
          </div>
          <button className="icon-button" onClick={props.onRefresh} aria-label="Refresh">
            <RefreshCw size={16} />
          </button>
        </div>

        <div className="history-list">
          {props.entries.map((entry) => (
            <button
              key={entry.id}
              className={`history-row ${entry.id === selected?.id ? "selected" : ""}`}
              onClick={() => setSelectedId(entry.id)}
            >
              <span className="row-kind">{entry.content_type}</span>
              <span className="row-text">{entry.preview}</span>
              {entry.is_pinned ? <span className="row-pin">Pinned</span> : null}
            </button>
          ))}
        </div>
      </section>

      <aside className="detail-pane">
        {selected ? (
          <>
            <div className="detail-header">
              <span className="row-kind">{selected.content_type}</span>
              <strong>{selected.source_app || "Unknown app"}</strong>
            </div>
            <pre className="preview">{selected.preview}</pre>
            <div className="tag-row">
              {selected.tags.map((tag) => (
                <span className="tag" key={tag}>{tag}</span>
              ))}
            </div>
            <div className="actions">
              <button onClick={() => props.onCopy(selected)}><Copy size={16} />Copy</button>
              <button onClick={() => props.onTogglePin(selected)}>
                {selected.is_pinned ? <PinOff size={16} /> : <Pin size={16} />}
                {selected.is_pinned ? "Unpin" : "Pin"}
              </button>
              <button onClick={() => addToQueue(selected)}><Plus size={16} />Queue</button>
              <button className="danger" onClick={() => props.onDelete(selected)}><Trash2 size={16} />Delete</button>
            </div>
          </>
        ) : (
          <div className="empty">No clipboard entries yet</div>
        )}
      </aside>
    </main>
  );
}
```

- [ ] **Step 5: Wire `App.tsx`**

Modify `src/App.tsx`:

```tsx
import { useEffect, useState } from "react";
import { ClipboardView } from "./features/clipboard/ClipboardView";
import { api } from "./shared/api";
import type { ClipboardEntry } from "./shared/types";
import "./styles.css";

export default function App() {
  const [entries, setEntries] = useState<ClipboardEntry[]>([]);
  const [query, setQuery] = useState("");
  const [queueIds, setQueueIds] = useState<number[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function refresh(nextQuery = query) {
    try {
      setEntries(await api.history(nextQuery));
      setQueueIds(await api.getQueue());
      setError(null);
    } catch (err) {
      setError(String(err));
    }
  }

  useEffect(() => {
    refresh("");
  }, []);

  useEffect(() => {
    const timer = window.setTimeout(() => refresh(query), 150);
    return () => window.clearTimeout(timer);
  }, [query]);

  async function updateQueue(ids: number[]) {
    await api.setQueue(ids);
    setQueueIds(ids);
  }

  return (
    <>
      {error ? <div className="toast">{error}</div> : null}
      <ClipboardView
        entries={entries}
        query={query}
        onQueryChange={setQuery}
        onRefresh={() => refresh()}
        onCopy={() => undefined}
        onDelete={async (entry) => { await api.deleteEntry(entry.id); await refresh(); }}
        onTogglePin={async (entry) => { await api.setPinned(entry.id, !entry.is_pinned); await refresh(); }}
        onTagsChange={async (entry, tags) => { await api.setTags(entry.id, tags); await refresh(); }}
        queueIds={queueIds}
        onQueueChange={updateQueue}
      />
    </>
  );
}
```

- [ ] **Step 6: Add base styling**

Replace `src/styles.css` with:

```css
:root {
  color: #1d2430;
  background: #eef1f5;
  font-family: Inter, "Segoe UI", system-ui, sans-serif;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-width: 720px;
  min-height: 520px;
}

button,
input {
  font: inherit;
}

.app-shell {
  display: grid;
  grid-template-columns: minmax(340px, 1fr) minmax(280px, 420px);
  height: 100vh;
  background: #f6f7f9;
}

.history-pane,
.detail-pane {
  padding: 14px;
  overflow: hidden;
}

.history-pane {
  border-right: 1px solid #d8dde6;
}

.toolbar {
  display: flex;
  gap: 8px;
  margin-bottom: 12px;
}

.search-box {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  padding: 8px 10px;
  background: #ffffff;
  border: 1px solid #d8dde6;
  border-radius: 8px;
}

.search-box input {
  border: 0;
  outline: 0;
  width: 100%;
}

.icon-button,
.actions button {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  border: 1px solid #cfd6e2;
  background: #ffffff;
  border-radius: 8px;
  padding: 8px 10px;
  cursor: pointer;
}

.history-list {
  display: grid;
  gap: 8px;
  overflow: auto;
  height: calc(100vh - 68px);
}

.history-row {
  display: grid;
  grid-template-columns: 64px 1fr auto;
  align-items: center;
  gap: 10px;
  text-align: left;
  padding: 10px;
  border: 1px solid #dfe4ed;
  background: #ffffff;
  border-radius: 8px;
  min-height: 52px;
}

.history-row.selected {
  border-color: #4d7cff;
  box-shadow: 0 0 0 2px rgba(77, 124, 255, 0.14);
}

.row-kind {
  color: #526070;
  font-size: 12px;
  text-transform: uppercase;
}

.row-text {
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.row-pin,
.tag {
  font-size: 12px;
  padding: 3px 7px;
  border-radius: 999px;
  background: #e8edff;
  color: #3154b7;
}

.detail-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.preview {
  min-height: 180px;
  max-height: 320px;
  overflow: auto;
  padding: 12px;
  background: #ffffff;
  border: 1px solid #dfe4ed;
  border-radius: 8px;
  white-space: pre-wrap;
}

.tag-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  min-height: 26px;
  margin: 12px 0;
}

.actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}

.actions .danger {
  color: #b42318;
}

.toast {
  position: fixed;
  top: 12px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 10;
  background: #1d2430;
  color: white;
  padding: 8px 12px;
  border-radius: 8px;
}

.empty {
  color: #6b7280;
}
```

- [ ] **Step 7: Run frontend tests**

Run:

```powershell
npm test
```

Expected: `ClipboardView` tests pass.

- [ ] **Step 8: Commit**

Run:

```powershell
git add src package.json package-lock.json vite.config.ts
git commit -m "feat: add clipboard history interface"
```

Expected: commit succeeds.

---

## Task 6: Clipboard Writes And Manual Text Loop

**Files:**
- Create: `src-tauri/src/clipboard.rs`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`
- Modify: `src/shared/api.ts`
- Modify: `src/App.tsx`

- [ ] **Step 1: Add clipboard write module**

Create `src-tauri/src/clipboard.rs`:

```rust
use arboard::Clipboard;

pub fn write_text(content: &str) -> Result<(), String> {
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(content.to_string()).map_err(|e| e.to_string())
}
```

- [ ] **Step 2: Add copy command**

Modify `src-tauri/src/commands.rs`:

```rust
#[tauri::command]
pub fn copy_entry_to_clipboard(state: State<AppState>, id: i64) -> Result<(), String> {
    let entry = state.repo.get_entry(id)?.ok_or_else(|| "entry not found".to_string())?;
    match entry.content_type {
        ClipboardContentType::Text | ClipboardContentType::File => crate::clipboard::write_text(&entry.content),
        ClipboardContentType::Image => crate::clipboard::write_text(&entry.content),
    }
}
```

Modify imports:

```rust
use crate::domain::{ClipboardContentType, ClipboardEntry};
```

- [ ] **Step 3: Register module and command**

Modify `src-tauri/src/main.rs`:

```rust
mod clipboard;
```

Add to `generate_handler!`:

```rust
commands::copy_entry_to_clipboard
```

- [ ] **Step 4: Wire frontend copy**

Modify `src/shared/api.ts`:

```ts
copyEntry(id: number) {
  return invoke<void>("copy_entry_to_clipboard", { id });
},
```

Modify `src/App.tsx` copy prop:

```tsx
onCopy={async (entry) => { await api.copyEntry(entry.id); await refresh(); }}
```

- [ ] **Step 5: Verify**

Run:

```powershell
npm run build
cd src-tauri
cargo test
cd ..
```

Expected: build and Rust tests pass.

- [ ] **Step 6: Commit**

Run:

```powershell
git add src src-tauri/src
git commit -m "feat: copy history entries to clipboard"
```

Expected: commit succeeds.

---

## Task 7: Clipboard Watcher For Text

**Files:**
- Modify: `src-tauri/src/clipboard.rs`
- Modify: `src-tauri/src/app.rs`

- [ ] **Step 1: Add watcher loop**

Modify `src-tauri/src/clipboard.rs`:

```rust
use crate::domain::ClipboardContentType;
use crate::repository::Repository;
use arboard::Clipboard;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub fn write_text(content: &str) -> Result<(), String> {
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(content.to_string()).map_err(|e| e.to_string())
}

pub fn start_text_watcher(app: AppHandle, repo: Repository, running: Arc<AtomicBool>) {
    thread::spawn(move || {
        let mut last_text = String::new();
        while running.load(Ordering::Relaxed) {
            if let Ok(mut clipboard) = Clipboard::new() {
                if let Ok(text) = clipboard.get_text() {
                    let trimmed = text.trim();
                    if !trimmed.is_empty() && text != last_text {
                        last_text = text.clone();
                        let _ = repo.upsert_clipboard(
                            ClipboardContentType::Text,
                            text,
                            Some("Clipboard".to_string()),
                            None,
                            false,
                            true,
                        );
                        let _ = app.emit("clipboard-changed", ());
                    }
                }
            }
            thread::sleep(Duration::from_millis(600));
        }
    });
}
```

- [ ] **Step 2: Start watcher in setup**

Modify `src-tauri/src/app.rs`:

```rust
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
```

Add to `setup` after `app.manage(...)`:

```rust
let running = Arc::new(AtomicBool::new(true));
crate::clipboard::start_text_watcher(app.handle().clone(), repo.clone(), running);
```

- [ ] **Step 3: Verify**

Run:

```powershell
cd src-tauri
cargo test
cd ..
npm run build
```

Expected: tests and build pass.

- [ ] **Step 4: Commit**

Run:

```powershell
git add src-tauri/src/clipboard.rs src-tauri/src/app.rs
git commit -m "feat: capture text clipboard history"
```

Expected: commit succeeds.

---

## Task 8: Tags And Queue UI Panels

**Files:**
- Create: `src/features/tags/TagEditor.tsx`
- Create: `src/features/pasteQueue/PasteQueuePanel.tsx`
- Modify: `src/features/clipboard/ClipboardView.tsx`
- Modify: `src/features/clipboard/ClipboardView.test.tsx`

- [ ] **Step 1: Add tag editor**

Create `src/features/tags/TagEditor.tsx`:

```tsx
import { useState } from "react";

interface Props {
  tags: string[];
  onChange: (tags: string[]) => void;
}

export function TagEditor({ tags, onChange }: Props) {
  const [draft, setDraft] = useState("");

  function addTag() {
    const clean = draft.trim();
    if (clean && !tags.includes(clean)) {
      onChange([...tags, clean]);
    }
    setDraft("");
  }

  return (
    <div className="tag-editor">
      <div className="tag-row">
        {tags.map((tag) => (
          <button key={tag} className="tag" onClick={() => onChange(tags.filter((item) => item !== tag))}>
            {tag}
          </button>
        ))}
      </div>
      <div className="tag-input-row">
        <input value={draft} onChange={(event) => setDraft(event.target.value)} aria-label="Add tag" />
        <button onClick={addTag}>Add</button>
      </div>
    </div>
  );
}
```

- [ ] **Step 2: Add queue panel**

Create `src/features/pasteQueue/PasteQueuePanel.tsx`:

```tsx
import type { ClipboardEntry } from "../../shared/types";

interface Props {
  entries: ClipboardEntry[];
  queueIds: number[];
  onQueueChange: (ids: number[]) => void;
}

export function PasteQueuePanel({ entries, queueIds, onQueueChange }: Props) {
  const queued = queueIds
    .map((id) => entries.find((entry) => entry.id === id))
    .filter((entry): entry is ClipboardEntry => Boolean(entry));

  return (
    <section className="queue-panel">
      <h2>Paste Queue</h2>
      {queued.length === 0 ? <p className="empty">Queue is empty</p> : null}
      {queued.map((entry, index) => (
        <div className="queue-row" key={`${entry.id}-${index}`}>
          <span>{index + 1}</span>
          <span>{entry.preview}</span>
          <button onClick={() => onQueueChange(queueIds.filter((_, idx) => idx !== index))}>Remove</button>
        </div>
      ))}
      {queued.length > 0 ? <button onClick={() => onQueueChange([])}>Clear Queue</button> : null}
    </section>
  );
}
```

- [ ] **Step 3: Use both panels in `ClipboardView`**

Modify `src/features/clipboard/ClipboardView.tsx` imports:

```tsx
import { PasteQueuePanel } from "../pasteQueue/PasteQueuePanel";
import { TagEditor } from "../tags/TagEditor";
```

Replace the detail tag row with:

```tsx
<TagEditor tags={selected.tags} onChange={(tags) => props.onTagsChange(selected, tags)} />
```

Render the queue panel below actions:

```tsx
<PasteQueuePanel entries={props.entries} queueIds={props.queueIds} onQueueChange={props.onQueueChange} />
```

- [ ] **Step 4: Extend styles**

Append to `src/styles.css`:

```css
.tag-editor,
.queue-panel {
  margin-top: 12px;
}

.tag-input-row,
.queue-row {
  display: flex;
  gap: 8px;
  align-items: center;
  margin-top: 8px;
}

.tag-input-row input {
  flex: 1;
  border: 1px solid #d8dde6;
  border-radius: 8px;
  padding: 8px;
}

.queue-panel h2 {
  font-size: 14px;
  margin: 14px 0 8px;
}

.queue-row {
  justify-content: space-between;
  padding: 8px;
  background: #ffffff;
  border: 1px solid #dfe4ed;
  border-radius: 8px;
}
```

- [ ] **Step 5: Run tests**

Run:

```powershell
npm test
```

Expected: existing UI tests pass.

- [ ] **Step 6: Commit**

Run:

```powershell
git add src/features src/styles.css
git commit -m "feat: add tags and paste queue panels"
```

Expected: commit succeeds.

---

## Task 9: Image And File Path Capture

**Files:**
- Modify: `src-tauri/src/clipboard.rs`
- Modify: `src-tauri/src/app.rs`
- Modify: `src-tauri/src/domain.rs`

- [ ] **Step 1: Add file-list detection helper tests**

Append to `src-tauri/src/domain.rs`:

```rust
pub fn looks_like_file_list(text: &str) -> bool {
    let lines: Vec<&str> = text.lines().filter(|line| !line.trim().is_empty()).collect();
    !lines.is_empty()
        && lines.iter().all(|line| {
            let value = line.trim();
            value.len() > 3 && value.as_bytes().get(1) == Some(&b':') && (value.contains('\\') || value.contains('/'))
        })
}

#[cfg(test)]
mod file_tests {
    use super::*;

    #[test]
    fn detects_windows_file_paths() {
        assert!(looks_like_file_list("C:\\Users\\me\\Desktop\\a.txt"));
        assert!(looks_like_file_list("D:\\Work\\a.txt\nD:\\Work\\b.txt"));
        assert!(!looks_like_file_list("normal clipboard text"));
    }
}
```

- [ ] **Step 2: Capture file-like text as file entries**

Modify watcher insert block in `src-tauri/src/clipboard.rs`:

```rust
let content_type = if crate::domain::looks_like_file_list(&text) {
    ClipboardContentType::File
} else {
    ClipboardContentType::Text
};
let _ = repo.upsert_clipboard(
    content_type,
    text,
    Some("Clipboard".to_string()),
    None,
    false,
    true,
);
```

- [ ] **Step 3: Add PNG image persistence helper**

Modify `src-tauri/src/clipboard.rs` imports:

```rust
use std::path::Path;
```

Add this helper:

```rust
fn save_clipboard_image(image: arboard::ImageData<'_>, attachments_dir: &Path) -> Result<String, String> {
    std::fs::create_dir_all(attachments_dir).map_err(|e| e.to_string())?;
    let filename = format!("clip-{}.png", crate::domain::now_ms());
    let path = attachments_dir.join(filename);
    let buffer = image::RgbaImage::from_raw(
        image.width as u32,
        image.height as u32,
        image.bytes.into_owned(),
    )
    .ok_or_else(|| "invalid image buffer".to_string())?;
    buffer.save(&path).map_err(|e| e.to_string())?;
    Ok(path.to_string_lossy().to_string())
}
```

- [ ] **Step 4: Pass the attachments directory into the watcher**

Change watcher signature in `src-tauri/src/clipboard.rs`:

```rust
pub fn start_text_watcher(app: AppHandle, repo: Repository, attachments_dir: std::path::PathBuf, running: Arc<AtomicBool>) {
```

Modify `src-tauri/src/app.rs` watcher call:

```rust
let attachments_dir = data_dir.join("attachments");
crate::clipboard::start_text_watcher(app.handle().clone(), repo.clone(), attachments_dir, running);
```

- [ ] **Step 5: Add image capture**

Add inside the watcher after text handling:

```rust
if let Ok(image) = clipboard.get_image() {
    let marker = format!("image:{}x{}", image.width, image.height);
    if marker != last_text {
        last_text = marker.clone();
        let saved_path = match save_clipboard_image(image, &attachments_dir) {
            Ok(path) => path,
            Err(_) => {
                thread::sleep(Duration::from_millis(600));
                continue;
            }
        };
        let _ = repo.upsert_clipboard(
            ClipboardContentType::Image,
            saved_path,
            Some("Clipboard".to_string()),
            None,
            true,
            true,
        );
        let _ = app.emit("clipboard-changed", ());
    }
}
```

- [ ] **Step 6: Run tests**

Run:

```powershell
cd src-tauri
cargo test
cd ..
```

Expected: all Rust tests pass.

- [ ] **Step 7: Commit**

Run:

```powershell
git add src-tauri/src/domain.rs src-tauri/src/clipboard.rs src-tauri/src/app.rs
git commit -m "feat: capture file paths and clipboard images"
```

Expected: commit succeeds.

---

## Task 10: Settings, Tray, And Global Hotkeys

**Files:**
- Create: `src/features/settings/SettingsPanel.tsx`
- Create: `src-tauri/src/settings.rs`
- Create: `src-tauri/src/paste_queue.rs`
- Create: `src-tauri/src/windows.rs`
- Modify: `src-tauri/src/app.rs`
- Modify: `src-tauri/src/main.rs`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src/App.tsx`

- [ ] **Step 1: Add settings defaults**

Create `src-tauri/src/settings.rs`:

```rust
use crate::repository::Repository;

pub const MAIN_HOTKEY: &str = "hotkey.main";
pub const PASTE_NEXT_HOTKEY: &str = "hotkey.paste_next";

pub fn get_or_default(repo: &Repository, key: &str, default_value: &str) -> String {
    repo.get_setting(key).ok().flatten().unwrap_or_else(|| default_value.to_string())
}
```

- [ ] **Step 2: Add paste queue service**

Create `src-tauri/src/paste_queue.rs`:

```rust
use crate::clipboard::write_text;
use crate::domain::ClipboardContentType;
use crate::repository::Repository;

pub fn paste_next(repo: &Repository) -> Result<(), String> {
    let Some(id) = repo.pop_queue_front()? else {
        return Ok(());
    };
    let Some(entry) = repo.get_entry(id)? else {
        return Ok(());
    };
    match entry.content_type {
        ClipboardContentType::Text | ClipboardContentType::File | ClipboardContentType::Image => write_text(&entry.content)?,
    }
    crate::windows::send_ctrl_v();
    Ok(())
}
```

- [ ] **Step 3: Add Windows paste helper**

Create `src-tauri/src/windows.rs`:

```rust
#[cfg(target_os = "windows")]
pub fn send_ctrl_v() {
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        keybd_event, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_CONTROL,
    };
    unsafe {
        keybd_event(VK_CONTROL.0 as u8, 0, Default::default(), 0);
        keybd_event(b'V', 0, Default::default(), 0);
        keybd_event(b'V', 0, KEYEVENTF_KEYUP, 0);
        keybd_event(VK_CONTROL.0 as u8, 0, KEYEVENTF_KEYUP, 0);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn send_ctrl_v() {}
```

Add Windows dependency in `src-tauri/Cargo.toml`:

```toml
[target.'cfg(target_os = "windows")'.dependencies]
windows = { version = "0.61", features = ["Win32_UI_Input_KeyboardAndMouse"] }
```

- [ ] **Step 4: Register tray and hotkeys**

Modify `src-tauri/src/app.rs` setup after state creation:

```rust
setup_tray(app)?;
setup_hotkeys(app)?;
```

Add functions:

```rust
fn setup_tray(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, TrayIconBuilder, TrayIconEvent};

    let show = MenuItem::with_id(app, "show", "Show", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;
    let _tray = TrayIconBuilder::new()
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
            if matches!(event, TrayIconEvent::Click { button: MouseButton::Left, .. }) {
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
    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};
    let main = Shortcut::new(Some(Modifiers::ALT), Code::Space);
    let paste_next = Shortcut::new(Some(Modifiers::ALT), Code::KeyV);
    let handle = app.handle().clone();
    app.global_shortcut().on_shortcut(main, move |app, _, event| {
        if event.state() == ShortcutState::Pressed {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
    })?;
    app.global_shortcut().on_shortcut(paste_next, move |_, _, event| {
        if event.state() == ShortcutState::Pressed {
            if let Some(state) = handle.try_state::<AppState>() {
                let _ = crate::paste_queue::paste_next(&state.repo);
            }
        }
    })?;
    Ok(())
}
```

- [ ] **Step 5: Register modules and plugins**

Modify `src-tauri/src/main.rs`:

```rust
mod paste_queue;
mod settings;
mod windows;
```

Add plugins to builder:

```rust
.plugin(tauri_plugin_global_shortcut::Builder::new().build())
.plugin(tauri_plugin_autostart::init(
    tauri_plugin_autostart::MacosLauncher::LaunchAgent,
    Some(vec!["--minimized"]),
))
.plugin(tauri_plugin_single_instance::init(|app, _, _| {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}))
```

- [ ] **Step 6: Add basic settings panel**

Create `src/features/settings/SettingsPanel.tsx`:

```tsx
interface Props {
  onAddSample: () => void;
  onClearUnpinned: () => void;
}

export function SettingsPanel({ onAddSample, onClearUnpinned }: Props) {
  return (
    <section className="settings-panel">
      <h2>Settings</h2>
      <p>Main hotkey: Alt+Space</p>
      <p>Paste next: Alt+V</p>
      <button onClick={onAddSample}>Add sample text</button>
      <button className="danger" onClick={onClearUnpinned}>Clear unpinned history</button>
    </section>
  );
}
```

Render this in `App.tsx` below `ClipboardView` only after the core layout is stable, or add it to the detail pane as a compact section.

- [ ] **Step 7: Verify**

Run:

```powershell
npm run build
cd src-tauri
cargo test
cd ..
```

Expected: build and tests pass. Manual verification: `npm run tauri dev`, Alt+Space shows app, Alt+V pastes the next queued text item into Notepad.

- [ ] **Step 8: Commit**

Run:

```powershell
git add src src-tauri
git commit -m "feat: add tray hotkeys settings and paste queue"
```

Expected: commit succeeds.

---

## Task 11: Final Verification And MVP Polish

**Files:**
- Modify: `README.md`
- Modify: files touched by failing verification only

- [ ] **Step 1: Add README**

Create `README.md`:

```markdown
# Windows Clipboard Tool

A Windows-only clipboard productivity MVP built with Tauri, React, Rust, and SQLite.

## Features

- Text clipboard history
- File-path detection
- Image capture saved under the app data attachments directory
- Search
- Pins
- Tags
- Sequential paste queue
- Tray behavior
- Global hotkeys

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
```

- [ ] **Step 2: Run automated verification**

Run:

```powershell
npm test
npm run build
cd src-tauri
cargo test
cd ..
```

Expected: all commands pass.

- [ ] **Step 3: Run manual Windows smoke test**

Run:

```powershell
npm run tauri dev
```

Manual expected results:

- App starts without a startup error.
- Copy text from Notepad and it appears in history within one second.
- Search filters the copied text.
- Pin keeps an item at the top.
- Add a tag and search by that tag.
- Copy a file path from Explorer and it appears as `file`.
- Add two text entries to the queue and press Alt+V in Notepad twice; both paste in order.
- Tray left-click shows the window.
- Tray Quit exits the app.

- [ ] **Step 4: Commit**

Run:

```powershell
git add README.md src src-tauri package.json package-lock.json
git commit -m "docs: add mvp usage and verification notes"
```

Expected: commit succeeds.

---

## Self-Review Notes

Spec coverage:

- Clipboard history: covered by Tasks 2, 3, 6, 7, 9.
- Search and management: covered by Tasks 3, 4, 5, 8.
- Sequential paste: covered by Tasks 3, 8, 10.
- Settings, hotkeys, tray: covered by Task 10.
- Testing and verification: covered throughout and finalized in Task 11.

The MVP captures images by saving PNG files under the app data attachments directory in Task 9. Rich image preview polish can be improved after the first Windows smoke test, but the stored history entry will already point at a real file.
