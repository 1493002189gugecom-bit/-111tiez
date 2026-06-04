use crate::domain::{
    content_type_key, hash_content, now_ms, preview_for, ClipboardContentType, ClipboardEntry,
};
use rusqlite::{params, Connection, OptionalExtension};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Repository {
    conn: Arc<Mutex<Connection>>,
}

#[allow(dead_code)]
impl Repository {
    pub fn open(path: &Path) -> Result<Self, String> {
        let conn = Connection::open(path).map_err(|err| err.to_string())?;
        let repository = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        repository.migrate()?;
        Ok(repository)
    }

    pub fn in_memory() -> Result<Self, String> {
        let conn = Connection::open_in_memory().map_err(|err| err.to_string())?;
        let repository = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        repository.migrate()?;
        Ok(repository)
    }

    pub fn migrate(&self) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|err| err.to_string())?;
        conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS clipboard_entries (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                content_type TEXT NOT NULL,
                content TEXT NOT NULL,
                preview TEXT NOT NULL,
                source_app TEXT,
                source_app_path TEXT,
                timestamp INTEGER NOT NULL,
                content_hash TEXT NOT NULL,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                pinned_order INTEGER NOT NULL DEFAULT 0,
                use_count INTEGER NOT NULL DEFAULT 1,
                is_external INTEGER NOT NULL DEFAULT 0
            );
            CREATE UNIQUE INDEX IF NOT EXISTS idx_clipboard_entries_content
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
            CREATE INDEX IF NOT EXISTS idx_entry_tags_tag
                ON entry_tags(tag);

            CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS paste_queue (
                position INTEGER PRIMARY KEY,
                entry_id INTEGER NOT NULL
            );
            ",
        )
        .map_err(|err| err.to_string())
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
        let content_type_key = content_type_key(&content_type);
        let content_hash = hash_content(&content_type, &content);
        let preview = preview_for(&content_type, &content);
        let timestamp = now_ms();
        let conn = self.conn.lock().map_err(|err| err.to_string())?;

        let existing_id = conn
            .query_row(
                "SELECT id FROM clipboard_entries WHERE content_type = ?1 AND content_hash = ?2",
                params![content_type_key, content_hash],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|err| err.to_string())?;

        if let Some(id) = existing_id {
            if deduplicate {
                conn.execute(
                    "
                    UPDATE clipboard_entries
                    SET timestamp = ?1,
                        use_count = use_count + 1,
                        source_app = ?2,
                        source_app_path = ?3,
                        is_external = ?4
                    WHERE id = ?5
                    ",
                    params![timestamp, source_app, source_app_path, is_external, id],
                )
                .map_err(|err| err.to_string())?;
            }
            return Ok(id);
        }

        conn.execute(
            "
            INSERT INTO clipboard_entries (
                content_type,
                content,
                preview,
                source_app,
                source_app_path,
                timestamp,
                content_hash,
                is_pinned,
                pinned_order,
                use_count,
                is_external
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, 0, 1, ?8)
            ",
            params![
                content_type_key,
                content,
                preview,
                source_app,
                source_app_path,
                timestamp,
                content_hash,
                is_external
            ],
        )
        .map_err(|err| err.to_string())?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_entries(
        &self,
        query: Option<&str>,
        limit: i64,
    ) -> Result<Vec<ClipboardEntry>, String> {
        let conn = self.conn.lock().map_err(|err| err.to_string())?;
        let sql_without_query = "
            SELECT id, content_type, content, preview, source_app, source_app_path,
                   timestamp, content_hash, is_pinned, pinned_order, use_count, is_external
            FROM clipboard_entries
            ORDER BY is_pinned DESC, pinned_order DESC, timestamp DESC, id DESC
            LIMIT ?1
        ";
        let sql_with_query = "
            SELECT id, content_type, content, preview, source_app, source_app_path,
                   timestamp, content_hash, is_pinned, pinned_order, use_count, is_external
            FROM clipboard_entries
            WHERE preview LIKE ?1
               OR source_app LIKE ?1
               OR EXISTS (
                    SELECT 1
                    FROM entry_tags
                    WHERE entry_tags.entry_id = clipboard_entries.id
                      AND entry_tags.tag LIKE ?1
               )
            ORDER BY is_pinned DESC, pinned_order DESC, timestamp DESC, id DESC
            LIMIT ?2
        ";

        if let Some(query) = query.filter(|value| !value.trim().is_empty()) {
            let pattern = format!("%{}%", query.trim());
            let mut stmt = conn
                .prepare(sql_with_query)
                .map_err(|err| err.to_string())?;
            let rows = stmt
                .query_map(params![pattern, limit], |row| {
                    self.entry_from_row(&conn, row)
                })
                .map_err(|err| err.to_string())?;
            collect_entries(rows)
        } else {
            let mut stmt = conn
                .prepare(sql_without_query)
                .map_err(|err| err.to_string())?;
            let rows = stmt
                .query_map(params![limit], |row| self.entry_from_row(&conn, row))
                .map_err(|err| err.to_string())?;
            collect_entries(rows)
        }
    }

    pub fn get_entry(&self, id: i64) -> Result<Option<ClipboardEntry>, String> {
        let conn = self.conn.lock().map_err(|err| err.to_string())?;
        conn.query_row(
            "
            SELECT id, content_type, content, preview, source_app, source_app_path,
                   timestamp, content_hash, is_pinned, pinned_order, use_count, is_external
            FROM clipboard_entries
            WHERE id = ?1
            ",
            params![id],
            |row| self.entry_from_row(&conn, row),
        )
        .optional()
        .map_err(|err| err.to_string())
    }

    pub fn delete_entry(&self, id: i64) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|err| err.to_string())?;
        let tx = conn.transaction().map_err(|err| err.to_string())?;
        tx.execute("DELETE FROM entry_tags WHERE entry_id = ?1", params![id])
            .map_err(|err| err.to_string())?;
        tx.execute("DELETE FROM paste_queue WHERE entry_id = ?1", params![id])
            .map_err(|err| err.to_string())?;
        tx.execute("DELETE FROM clipboard_entries WHERE id = ?1", params![id])
            .map_err(|err| err.to_string())?;
        tx.commit().map_err(|err| err.to_string())
    }

    pub fn clear_unpinned(&self) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|err| err.to_string())?;
        let tx = conn.transaction().map_err(|err| err.to_string())?;
        tx.execute(
            "
            DELETE FROM entry_tags
            WHERE entry_id IN (
                SELECT id FROM clipboard_entries WHERE is_pinned = 0
            )
            ",
            [],
        )
        .map_err(|err| err.to_string())?;
        tx.execute(
            "
            DELETE FROM paste_queue
            WHERE entry_id IN (
                SELECT id FROM clipboard_entries WHERE is_pinned = 0
            )
            ",
            [],
        )
        .map_err(|err| err.to_string())?;
        tx.execute("DELETE FROM clipboard_entries WHERE is_pinned = 0", [])
            .map_err(|err| err.to_string())?;
        tx.commit().map_err(|err| err.to_string())
    }

    pub fn set_pinned(&self, id: i64, pinned: bool) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|err| err.to_string())?;
        let pinned_order = if pinned { now_ms() } else { 0 };
        conn.execute(
            "
            UPDATE clipboard_entries
            SET is_pinned = ?1, pinned_order = ?2
            WHERE id = ?3
            ",
            params![pinned, pinned_order, id],
        )
        .map_err(|err| err.to_string())?;
        Ok(())
    }

    pub fn set_entry_tags(&self, id: i64, tags: &[String]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|err| err.to_string())?;
        let tx = conn.transaction().map_err(|err| err.to_string())?;
        tx.execute("DELETE FROM entry_tags WHERE entry_id = ?1", params![id])
            .map_err(|err| err.to_string())?;

        let mut normalized_tags = Vec::new();
        for tag in tags
            .iter()
            .map(|tag| tag.trim())
            .filter(|tag| !tag.is_empty())
        {
            if !normalized_tags.contains(&tag.to_string()) {
                normalized_tags.push(tag.to_string());
            }
        }

        for tag in normalized_tags {
            tx.execute(
                "INSERT OR IGNORE INTO tags (name, color) VALUES (?1, NULL)",
                params![tag],
            )
            .map_err(|err| err.to_string())?;
            tx.execute(
                "INSERT OR IGNORE INTO entry_tags (entry_id, tag) VALUES (?1, ?2)",
                params![id, tag],
            )
            .map_err(|err| err.to_string())?;
        }

        tx.commit().map_err(|err| err.to_string())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, String> {
        let conn = self.conn.lock().map_err(|err| err.to_string())?;
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .optional()
        .map_err(|err| err.to_string())
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.conn.lock().map_err(|err| err.to_string())?;
        conn.execute(
            "
            INSERT INTO settings (key, value) VALUES (?1, ?2)
            ON CONFLICT(key) DO UPDATE SET value = excluded.value
            ",
            params![key, value],
        )
        .map_err(|err| err.to_string())?;
        Ok(())
    }

    pub fn set_queue(&self, ids: &[i64]) -> Result<(), String> {
        let mut conn = self.conn.lock().map_err(|err| err.to_string())?;
        let tx = conn.transaction().map_err(|err| err.to_string())?;
        tx.execute("DELETE FROM paste_queue", [])
            .map_err(|err| err.to_string())?;

        for (position, id) in ids.iter().enumerate() {
            tx.execute(
                "INSERT INTO paste_queue (position, entry_id) VALUES (?1, ?2)",
                params![position as i64, id],
            )
            .map_err(|err| err.to_string())?;
        }

        tx.commit().map_err(|err| err.to_string())
    }

    pub fn queue_ids(&self) -> Result<Vec<i64>, String> {
        let conn = self.conn.lock().map_err(|err| err.to_string())?;
        let mut stmt = conn
            .prepare("SELECT entry_id FROM paste_queue ORDER BY position ASC")
            .map_err(|err| err.to_string())?;
        let rows = stmt
            .query_map([], |row| row.get::<_, i64>(0))
            .map_err(|err| err.to_string())?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(|err| err.to_string())
    }

    pub fn pop_queue_front(&self) -> Result<Option<i64>, String> {
        let mut conn = self.conn.lock().map_err(|err| err.to_string())?;
        let tx = conn.transaction().map_err(|err| err.to_string())?;
        let front = tx
            .query_row(
                "SELECT position, entry_id FROM paste_queue ORDER BY position ASC LIMIT 1",
                [],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()
            .map_err(|err| err.to_string())?;

        let Some((position, entry_id)) = front else {
            tx.commit().map_err(|err| err.to_string())?;
            return Ok(None);
        };

        tx.execute(
            "DELETE FROM paste_queue WHERE position = ?1",
            params![position],
        )
        .map_err(|err| err.to_string())?;
        tx.execute(
            "UPDATE paste_queue SET position = position - 1 WHERE position > ?1",
            params![position],
        )
        .map_err(|err| err.to_string())?;
        tx.commit().map_err(|err| err.to_string())?;

        Ok(Some(entry_id))
    }

    fn entry_from_row(
        &self,
        conn: &Connection,
        row: &rusqlite::Row<'_>,
    ) -> rusqlite::Result<ClipboardEntry> {
        let id = row.get::<_, i64>(0)?;
        Ok(ClipboardEntry {
            id,
            content_type: content_type_from_db(&row.get::<_, String>(1)?),
            content: row.get(2)?,
            preview: row.get(3)?,
            source_app: row.get(4)?,
            source_app_path: row.get(5)?,
            timestamp: row.get(6)?,
            content_hash: row.get(7)?,
            is_pinned: row.get(8)?,
            pinned_order: row.get(9)?,
            use_count: row.get(10)?,
            is_external: row.get(11)?,
            tags: tags_for_entry(conn, id)?,
        })
    }
}

pub fn content_type_from_db(value: &str) -> ClipboardContentType {
    match value {
        "image" => ClipboardContentType::Image,
        "file" => ClipboardContentType::File,
        "rich_text" => ClipboardContentType::RichText,
        _ => ClipboardContentType::Text,
    }
}

fn tags_for_entry(conn: &Connection, id: i64) -> rusqlite::Result<Vec<String>> {
    let mut stmt =
        conn.prepare("SELECT tag FROM entry_tags WHERE entry_id = ?1 ORDER BY tag ASC")?;
    let rows = stmt.query_map(params![id], |row| row.get::<_, String>(0))?;
    rows.collect()
}

fn collect_entries(
    rows: rusqlite::MappedRows<
        '_,
        impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<ClipboardEntry>,
    >,
) -> Result<Vec<ClipboardEntry>, String> {
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|err| err.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{now_ms, ClipboardContentType};
    use std::fs;

    fn temp_db_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "clipboard_mvp_repository_{}_{}_{}.db",
            name,
            std::process::id(),
            now_ms()
        ))
    }

    #[test]
    fn constructors_return_migrated_repositories() {
        let repo = Repository::in_memory().expect("repository opens");
        let id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "memory".to_string(),
                None,
                None,
                false,
                true,
            )
            .expect("in-memory repository is migrated");
        assert!(repo.get_entry(id).expect("entry loads").is_some());

        let path = temp_db_path("open");
        let file_repo = Repository::open(&path).expect("file repository opens");
        let file_id = file_repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "file".to_string(),
                None,
                None,
                false,
                true,
            )
            .expect("file repository is migrated");
        assert!(file_repo.get_entry(file_id).expect("entry loads").is_some());
        drop(file_repo);
        fs::remove_file(&path).expect("temp database cleanup succeeds");
    }

    #[test]
    fn upsert_deduplicates_and_updates_use_count() {
        let repo = Repository::in_memory().expect("repository opens");

        let first_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "hello".to_string(),
                Some("First App".to_string()),
                Some("C:\\First.exe".to_string()),
                false,
                true,
            )
            .expect("first insert succeeds");
        let second_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "hello".to_string(),
                Some("Second App".to_string()),
                Some("C:\\Second.exe".to_string()),
                true,
                true,
            )
            .expect("deduplicated upsert succeeds");

        assert_eq!(first_id, second_id);
        let entry = repo
            .get_entry(first_id)
            .expect("entry loads")
            .expect("entry exists");
        assert_eq!(entry.use_count, 2);
        assert_eq!(entry.source_app.as_deref(), Some("Second App"));
        assert_eq!(entry.source_app_path.as_deref(), Some("C:\\Second.exe"));
        assert!(entry.is_external);
    }

    #[test]
    fn upsert_without_deduplicate_reuses_existing_without_incrementing_use_count() {
        let repo = Repository::in_memory().expect("repository opens");

        let first_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "hello".to_string(),
                Some("First App".to_string()),
                None,
                false,
                true,
            )
            .expect("first insert succeeds");
        let second_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "hello".to_string(),
                Some("Second App".to_string()),
                None,
                true,
                false,
            )
            .expect("existing entry is reused");

        assert_eq!(first_id, second_id);
        let entry = repo
            .get_entry(first_id)
            .expect("entry loads")
            .expect("entry exists");
        assert_eq!(entry.use_count, 1);
        assert_eq!(entry.source_app.as_deref(), Some("First App"));
        assert!(!entry.is_external);
    }

    #[test]
    fn search_finds_tagged_entries() {
        let repo = Repository::in_memory().expect("repository opens");

        let keep_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "plain content".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");
        repo.set_entry_tags(keep_id, &[" invoices ".to_string(), "".to_string()])
            .expect("tags update");
        repo.upsert_clipboard(
            ClipboardContentType::Text,
            "other content".to_string(),
            None,
            None,
            false,
            false,
        )
        .expect("insert succeeds");

        let entries = repo
            .list_entries(Some("invoice"), 20)
            .expect("search succeeds");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, keep_id);
        assert_eq!(entries[0].tags, vec!["invoices".to_string()]);
    }

    #[test]
    fn clear_unpinned_keeps_pinned_entries() {
        let repo = Repository::in_memory().expect("repository opens");

        let pinned_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "pinned".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");
        let unpinned_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "unpinned".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");
        repo.set_pinned(pinned_id, true).expect("pin succeeds");
        repo.set_entry_tags(unpinned_id, &["temporary".to_string()])
            .expect("tag succeeds");
        repo.set_queue(&[pinned_id, unpinned_id])
            .expect("queue succeeds");

        repo.clear_unpinned().expect("clear succeeds");

        assert!(repo.get_entry(pinned_id).expect("load succeeds").is_some());
        assert!(repo
            .get_entry(unpinned_id)
            .expect("load succeeds")
            .is_none());
        assert_eq!(repo.queue_ids().expect("queue loads"), vec![pinned_id]);
    }

    #[test]
    fn delete_entry_clears_tags_and_queue_rows() {
        let repo = Repository::in_memory().expect("repository opens");

        let keep_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "keep".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");
        let delete_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "delete".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");
        repo.set_entry_tags(delete_id, &["cleanup".to_string()])
            .expect("tag succeeds");
        repo.set_queue(&[keep_id, delete_id])
            .expect("queue succeeds");

        repo.delete_entry(delete_id).expect("delete succeeds");

        assert!(repo.get_entry(delete_id).expect("load succeeds").is_none());
        assert_eq!(repo.queue_ids().expect("queue loads"), vec![keep_id]);
        assert!(repo
            .list_entries(Some("cleanup"), 20)
            .expect("search succeeds")
            .is_empty());
    }

    #[test]
    fn queue_persists_order_and_pops_front() {
        let repo = Repository::in_memory().expect("repository opens");

        let first_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "first".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");
        let second_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "second".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");
        let third_id = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "third".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("insert succeeds");

        repo.set_queue(&[second_id, first_id, third_id])
            .expect("queue saves");

        assert_eq!(
            repo.queue_ids().expect("queue loads"),
            vec![second_id, first_id, third_id]
        );
        assert_eq!(
            repo.pop_queue_front().expect("pop succeeds"),
            Some(second_id)
        );
        assert_eq!(
            repo.queue_ids().expect("queue loads"),
            vec![first_id, third_id]
        );
    }
}
