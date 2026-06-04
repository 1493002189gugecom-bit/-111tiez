use crate::clipboard::{write_html, write_text};
use crate::domain::{plain_text_from_rich_text, ClipboardContentType};
use crate::repository::Repository;

pub fn paste_next(repo: &Repository) -> Result<(), String> {
    let Some(id) = repo.pop_queue_front()? else {
        return Ok(());
    };
    let Some(entry) = repo.get_entry(id)? else {
        return Ok(());
    };

    match entry.content_type {
        ClipboardContentType::Text | ClipboardContentType::File | ClipboardContentType::Image => {
            write_text(&entry.content)?;
        }
        ClipboardContentType::RichText => {
            let alt_text = plain_text_from_rich_text(&entry.content);
            if entry.content.trim_start().starts_with("{\\rtf") {
                crate::windows_clipboard::write_rtf(&entry.content, &alt_text)?;
            } else {
                write_html(&entry.content, &alt_text)?;
            }
        }
    }

    crate::windows::send_ctrl_v();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ClipboardContentType;

    #[test]
    fn paste_next_ignores_empty_queue() {
        let repo = Repository::in_memory().expect("repository opens");

        paste_next(&repo).expect("empty queue is a no-op");

        assert!(repo.queue_ids().expect("queue loads").is_empty());
    }

    #[test]
    fn paste_next_pops_missing_entry_without_error() {
        let repo = Repository::in_memory().expect("repository opens");
        repo.set_queue(&[404]).expect("queue saves");

        paste_next(&repo).expect("missing entry is skipped");

        assert!(repo.queue_ids().expect("queue loads").is_empty());
    }

    #[test]
    fn paste_next_leaves_remaining_queue_order() {
        let repo = Repository::in_memory().expect("repository opens");
        let first = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "first".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("first insert succeeds");
        let second = repo
            .upsert_clipboard(
                ClipboardContentType::Text,
                "second".to_string(),
                None,
                None,
                false,
                false,
            )
            .expect("second insert succeeds");
        repo.set_queue(&[first, second]).expect("queue saves");

        let _ = repo.pop_queue_front().expect("front pops");

        assert_eq!(repo.queue_ids().expect("queue loads"), vec![second]);
    }
}
