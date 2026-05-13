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

pub fn content_type_key(content_type: &ClipboardContentType) -> &'static str {
    match content_type {
        ClipboardContentType::Text => "text",
        ClipboardContentType::Image => "image",
        ClipboardContentType::File => "file",
    }
}

pub fn hash_content(content_type: &ClipboardContentType, content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content_type_key(content_type).as_bytes());
    hasher.update(b":");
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

pub fn looks_like_file_list(text: &str) -> bool {
    let paths: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    !paths.is_empty()
        && paths.iter().all(|path| {
            let path = path.trim_matches('"');
            let bytes = path.as_bytes();
            bytes.len() > 3
                && bytes[0].is_ascii_alphabetic()
                && bytes[1] == b':'
                && matches!(bytes[2], b'\\' | b'/')
        })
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
    fn content_type_keys_are_stable_contract_values() {
        assert_eq!(content_type_key(&ClipboardContentType::Text), "text");
        assert_eq!(content_type_key(&ClipboardContentType::Image), "image");
        assert_eq!(content_type_key(&ClipboardContentType::File), "file");
    }

    #[test]
    fn hash_uses_stable_content_type_key_prefix() {
        assert_eq!(
            hash_content(&ClipboardContentType::Text, "hello"),
            "eadf732aba96d643feaa39909a300bc8a25b15fabdf41bf20819b8ce8fd3746f"
        );
    }

    #[test]
    fn text_preview_truncates_without_breaking_empty_text() {
        assert_eq!(preview_for(&ClipboardContentType::Text, ""), "");

        let preview = preview_for(&ClipboardContentType::Text, &"a".repeat(200));
        assert_eq!(preview.chars().count(), 160);
    }

    #[test]
    fn file_preview_uses_first_three_lines() {
        assert_eq!(
            preview_for(&ClipboardContentType::File, "a\nb\nc\nd"),
            "a\nb\nc"
        );
    }

    #[test]
    fn detects_windows_file_path_lists() {
        assert!(looks_like_file_list("C:\\Users\\me\\Desktop\\a.txt"));
        assert!(looks_like_file_list("\"C:\\Users\\me\\Desktop\\a.txt\""));
        assert!(looks_like_file_list("D:\\Work\\a.txt\nD:\\Work\\b.txt"));
        assert!(!looks_like_file_list("normal clipboard text"));
        assert!(!looks_like_file_list("https://example.com/file.txt"));
    }
}
