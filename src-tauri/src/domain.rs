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
