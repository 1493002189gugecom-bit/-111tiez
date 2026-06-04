use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ClipboardContentType {
    Text,
    Image,
    File,
    RichText,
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
        ClipboardContentType::RichText => "rich_text",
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
        ClipboardContentType::RichText => plain_text_from_rich_text(content)
            .chars()
            .take(160)
            .collect(),
    }
}

pub fn plain_text_from_rich_text(content: &str) -> String {
    if content.trim_start().starts_with("{\\rtf") {
        plain_text_from_rtf(content)
    } else {
        plain_text_from_html(content)
    }
}

pub fn plain_text_from_html(html: &str) -> String {
    let mut text = String::new();
    let mut in_tag = false;
    let mut entity = String::new();
    let mut in_entity = false;

    for ch in html.chars() {
        if in_tag {
            if ch == '>' {
                in_tag = false;
            }
            continue;
        }

        if in_entity {
            if ch == ';' {
                text.push_str(match entity.as_str() {
                    "nbsp" => " ",
                    "amp" => "&",
                    "lt" => "<",
                    "gt" => ">",
                    "quot" => "\"",
                    "apos" => "'",
                    _ => "",
                });
                entity.clear();
                in_entity = false;
            } else if entity.len() < 12 {
                entity.push(ch);
            } else {
                entity.clear();
                in_entity = false;
            }
            continue;
        }

        match ch {
            '<' => in_tag = true,
            '&' => in_entity = true,
            _ => text.push(ch),
        }
    }

    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn plain_text_from_rtf(rtf: &str) -> String {
    let mut text = String::new();
    let mut chars = rtf.chars().peekable();
    let mut depth = 0usize;
    let mut skip_depth: Option<usize> = None;

    while let Some(ch) = chars.next() {
        match ch {
            '{' => {
                depth += 1;
            }
            '}' => {
                if skip_depth == Some(depth) {
                    skip_depth = None;
                }
                depth = depth.saturating_sub(1);
            }
            '\\' => {
                if matches!(chars.peek(), Some('\\' | '{' | '}')) {
                    if let Some(literal) = chars.next() {
                        if skip_depth.is_none() {
                            text.push(literal);
                        }
                    }
                    continue;
                }

                if matches!(chars.peek(), Some('\'')) {
                    chars.next();
                    let hi = chars.next().and_then(|value| value.to_digit(16));
                    let lo = chars.next().and_then(|value| value.to_digit(16));
                    if let (Some(hi), Some(lo)) = (hi, lo) {
                        if skip_depth.is_some() {
                            continue;
                        }
                        text.push(((hi * 16 + lo) as u8) as char);
                    }
                    continue;
                }

                let mut control = String::new();
                while let Some(next) = chars.peek().copied() {
                    if next.is_ascii_alphabetic() {
                        control.push(next);
                        chars.next();
                    } else {
                        break;
                    }
                }

                while matches!(chars.peek(), Some('-' | '0'..='9')) {
                    chars.next();
                }
                if matches!(chars.peek(), Some(' ')) {
                    chars.next();
                }

                match control.as_str() {
                    "par" | "line" | "tab" if skip_depth.is_none() => text.push(' '),
                    "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" => {
                        skip_depth = Some(depth);
                    }
                    _ => {}
                }
            }
            '\n' | '\r' if skip_depth.is_none() => text.push(' '),
            _ if skip_depth.is_none() => text.push(ch),
            _ => {}
        }
    }

    text.split_whitespace().collect::<Vec<_>>().join(" ")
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

pub fn is_image_file_path(path: &str) -> bool {
    let path = path.trim().trim_matches('"');
    let Some(extension) = std::path::Path::new(path).extension() else {
        return false;
    };
    matches!(
        extension.to_string_lossy().to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg"
    )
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
        assert_eq!(
            content_type_key(&ClipboardContentType::RichText),
            "rich_text"
        );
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
    fn rich_text_preview_strips_html_markup() {
        assert_eq!(
            preview_for(
                &ClipboardContentType::RichText,
                "<p><strong>Hello</strong>&nbsp;world</p>"
            ),
            "Hello world"
        );
    }

    #[test]
    fn rich_text_preview_strips_rtf_markup() {
        assert_eq!(
            preview_for(
                &ClipboardContentType::RichText,
                r"{\rtf1\ansi{\fonttbl{\f0 Arial;}}\b Hello\b0 \par world}"
            ),
            "Hello world"
        );
    }

    #[test]
    fn detects_image_file_paths_case_insensitively() {
        assert!(is_image_file_path("C:\\Users\\me\\Desktop\\photo.PNG"));
        assert!(is_image_file_path("D:\\Work\\scan.jpeg"));
        assert!(!is_image_file_path("D:\\Work\\notes.txt"));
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
