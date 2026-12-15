use crate::domain::llm_server::{LlmChat, LlmModel, LlmReply, LlmServer};
use std::fmt;
use std::time::Duration;

const CHECK_TIMEOUT: Duration = Duration::from_secs(5);

/// Where an OpenAI-compatible server is and the key to call it with.
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct OpenAiConfig {
    /// Base URL with `/v1`, trailing slash trimmed.
    pub api_url: String,
    pub api_key: Option<OpenAiApiKey>,
}

/// Never printed: `Debug` shows `OpenAiApiKey(***)`.
#[allow(dead_code)]
#[derive(Clone)]
pub struct OpenAiApiKey(String);

#[allow(dead_code)]
impl OpenAiApiKey {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for OpenAiApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OpenAiApiKey(***)")
    }
}

/// An OpenAI-compatible server: `GET /models`, `POST /chat/completions`.
#[allow(dead_code)]
pub struct OpenAiLlmServerRepository {
    config: OpenAiConfig,
    check_timeout: Duration,
}

#[allow(dead_code)]
impl OpenAiLlmServerRepository {
    pub fn new(config: OpenAiConfig) -> Self {
        Self {
            config,
            check_timeout: CHECK_TIMEOUT,
        }
    }

    pub fn find(&self) -> anyhow::Result<LlmServer> {
        Ok(LlmServer {
            version: None,
            models: vec![],
        })
    }

    pub fn chat(&self, _chat: &LlmChat) -> anyhow::Result<LlmReply> {
        Ok(LlmReply::refused("not implemented"))
    }

    #[allow(dead_code)]
    fn completion_body(_chat: &LlmChat) -> serde_json::Value {
        serde_json::Value::Null
    }
}

#[allow(dead_code)]
fn listed_model(name: String) -> LlmModel {
    LlmModel {
        name,
        display_name: None,
        size_bytes: None,
        thinking: false,
        context_window: None,
    }
}
