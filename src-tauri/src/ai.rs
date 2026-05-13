use crate::domain::{ClipboardContentType, ClipboardEntry};
use crate::repository::Repository;
use serde::{Deserialize, Serialize};

const PROVIDER_KEY: &str = "ai.provider";
const BASE_URL_KEY: &str = "ai.base_url";
const MODEL_KEY: &str = "ai.model";
const LANGUAGE_KEY: &str = "ai.language";
const API_KEY_KEY: &str = "ai.api_key";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiSettings {
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub language: String,
    pub api_key_configured: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSettingsInput {
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub language: String,
    pub api_key: String,
}

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Debug, Serialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatResponseMessage,
}

#[derive(Debug, Deserialize)]
struct ChatResponseMessage {
    content: String,
}

pub fn default_base_url(provider: &str) -> &'static str {
    match provider {
        "openai" => "https://api.openai.com/v1",
        "custom" => "",
        _ => "https://api.deepseek.com",
    }
}

pub fn default_model(provider: &str) -> &'static str {
    match provider {
        "openai" => "gpt-5-nano",
        "custom" => "",
        _ => "deepseek-chat",
    }
}

pub fn public_settings(repo: &Repository) -> Result<AiSettings, String> {
    let provider = repo
        .get_setting(PROVIDER_KEY)?
        .unwrap_or_else(|| "deepseek".to_string());
    let base_url = repo
        .get_setting(BASE_URL_KEY)?
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default_base_url(&provider).to_string());
    let model = repo
        .get_setting(MODEL_KEY)?
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| default_model(&provider).to_string());
    let language = repo
        .get_setting(LANGUAGE_KEY)?
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "zh".to_string());
    let api_key_configured = repo
        .get_setting(API_KEY_KEY)?
        .is_some_and(|value| !value.trim().is_empty());

    Ok(AiSettings {
        provider,
        base_url,
        model,
        language,
        api_key_configured,
    })
}

pub fn connect_and_save(repo: &Repository, input: AiSettingsInput) -> Result<AiSettings, String> {
    let normalized = normalize_input(repo, input)?;
    test_connection(&normalized)?;
    repo.set_setting(PROVIDER_KEY, &normalized.provider)?;
    repo.set_setting(BASE_URL_KEY, &normalized.base_url)?;
    repo.set_setting(MODEL_KEY, &normalized.model)?;
    repo.set_setting(LANGUAGE_KEY, &normalized.language)?;
    repo.set_setting(API_KEY_KEY, &normalized.api_key)?;
    public_settings(repo)
}

pub fn summarize_entry(repo: &Repository, entry: &ClipboardEntry) -> Result<String, String> {
    if matches!(entry.content_type, ClipboardContentType::Image) {
        return Err("image entries are not supported for AI summary".to_string());
    }

    let settings = private_settings(repo)?;
    let request = summary_request(&settings, entry);
    send_chat_completion(&settings.base_url, &settings.api_key, &request)
}

fn private_settings(repo: &Repository) -> Result<AiSettingsInput, String> {
    let public = public_settings(repo)?;
    let api_key = repo
        .get_setting(API_KEY_KEY)?
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "AI API key is not configured".to_string())?;
    Ok(AiSettingsInput {
        provider: public.provider,
        base_url: public.base_url,
        model: public.model,
        language: public.language,
        api_key,
    })
}

fn normalize_input(repo: &Repository, input: AiSettingsInput) -> Result<AiSettingsInput, String> {
    let provider = input.provider.trim().to_lowercase();
    let base_url = input.base_url.trim().trim_end_matches('/').to_string();
    let model = input.model.trim().to_string();
    let language = match input.language.trim() {
        "en" => "en",
        _ => "zh",
    }
    .to_string();
    let api_key = if input.api_key.trim().is_empty() {
        repo.get_setting(API_KEY_KEY)?
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| "AI API key is required".to_string())?
    } else {
        input.api_key.trim().to_string()
    };

    if base_url.is_empty() {
        return Err("AI base URL is required".to_string());
    }
    if model.is_empty() {
        return Err("AI model is required".to_string());
    }
    if api_key.is_empty() {
        return Err("AI API key is required".to_string());
    }

    Ok(AiSettingsInput {
        provider,
        base_url,
        model,
        language,
        api_key,
    })
}

fn test_connection(settings: &AiSettingsInput) -> Result<(), String> {
    let request = ChatRequest {
        model: settings.model.clone(),
        messages: vec![ChatMessage {
            role: "user".to_string(),
            content: "Reply with OK only.".to_string(),
        }],
        temperature: 0.0,
        max_tokens: 8,
    };
    send_chat_completion(&settings.base_url, &settings.api_key, &request).map(|_| ())
}

fn summary_request(settings: &AiSettingsInput, entry: &ClipboardEntry) -> ChatRequest {
    let language = if settings.language == "en" {
        "English"
    } else {
        "Simplified Chinese"
    };
    let content = entry.content.chars().take(8000).collect::<String>();
    ChatRequest {
        model: settings.model.clone(),
        messages: vec![
            ChatMessage {
                role: "system".to_string(),
                content: format!(
                    "You summarize clipboard records. Reply in {language}. Keep the summary concise, factual, and useful."
                ),
            },
            ChatMessage {
                role: "user".to_string(),
                content: format!(
                    "Record type: {:?}\n\nContent:\n{}",
                    entry.content_type, content
                ),
            },
        ],
        temperature: 0.2,
        max_tokens: 220,
    }
}

fn send_chat_completion(
    base_url: &str,
    api_key: &str,
    request: &ChatRequest,
) -> Result<String, String> {
    let endpoint = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(45))
        .build()
        .map_err(|err| err.to_string())?;
    let response = client
        .post(endpoint)
        .bearer_auth(api_key)
        .json(request)
        .send()
        .map_err(|err| err.to_string())?;
    let status = response.status();
    let body = response.text().map_err(|err| err.to_string())?;
    if !status.is_success() {
        return Err(format!("AI request failed ({status}): {body}"));
    }
    parse_chat_response(&body)
}

fn parse_chat_response(body: &str) -> Result<String, String> {
    let parsed: ChatResponse = serde_json::from_str(body).map_err(|err| err.to_string())?;
    parsed
        .choices
        .into_iter()
        .next()
        .map(|choice| choice.message.content.trim().to_string())
        .filter(|content| !content.is_empty())
        .ok_or_else(|| "AI response did not include summary content".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{now_ms, ClipboardContentType};

    fn repo() -> Repository {
        Repository::in_memory().expect("repository opens")
    }

    #[test]
    fn public_settings_default_to_deepseek_without_exposing_key() {
        let repo = repo();

        let settings = public_settings(&repo).expect("settings load");

        assert_eq!(settings.provider, "deepseek");
        assert_eq!(settings.base_url, "https://api.deepseek.com");
        assert_eq!(settings.model, "deepseek-chat");
        assert_eq!(settings.language, "zh");
        assert!(!settings.api_key_configured);
    }

    #[test]
    fn parse_chat_response_extracts_first_message_content() {
        let body = r#"{"choices":[{"message":{"content":"  summary text  "}}]}"#;

        let summary = parse_chat_response(body).expect("response parses");

        assert_eq!(summary, "summary text");
    }

    #[test]
    fn image_entries_are_rejected_before_network_calls() {
        let repo = repo();
        repo.set_setting(API_KEY_KEY, "secret").expect("key saves");
        repo.set_setting(BASE_URL_KEY, "https://api.deepseek.com")
            .expect("url saves");
        repo.set_setting(MODEL_KEY, "deepseek-chat")
            .expect("model saves");
        let entry = ClipboardEntry {
            id: 1,
            content_type: ClipboardContentType::Image,
            content: "C:\\image.png".to_string(),
            preview: "C:\\image.png".to_string(),
            source_app: None,
            source_app_path: None,
            timestamp: now_ms(),
            content_hash: "hash".to_string(),
            is_pinned: false,
            pinned_order: 0,
            use_count: 1,
            is_external: true,
            tags: vec![],
        };

        let err = summarize_entry(&repo, &entry).expect_err("image summary is rejected");

        assert_eq!(err, "image entries are not supported for AI summary");
    }
}
