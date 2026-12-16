use crate::domain::llm_server::{LlmChat, LlmModel, LlmReply, LlmServer, LlmServerUnreachable};
use anyhow::Context;
use reqwest::StatusCode;
use serde::Deserialize;
use std::fmt;
use std::time::Duration;

/// A check is interactive (the "Test connection" button), so an API that
/// doesn't answer fails it quickly.
const CHECK_TIMEOUT: Duration = Duration::from_secs(5);
/// How much of an error body that isn't the API's JSON is kept.
const ERROR_BODY_CHARS: usize = 300;
/// How long connecting may take before the server counts as unreachable.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

/// Where an OpenAI-compatible server is and the key to call it with.
#[derive(Clone, Debug)]
pub struct OpenAiConfig {
    /// Base URL with `/v1`, trailing slash trimmed.
    pub api_url: String,
    pub api_key: Option<OpenAiApiKey>,
}

/// Never printed: `Debug` shows `OpenAiApiKey(***)`.
#[derive(Clone)]
pub struct OpenAiApiKey(String);

impl OpenAiApiKey {
    pub const fn new(value: String) -> Self {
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
pub struct OpenAiLlmServerRepository {
    config: OpenAiConfig,
    check_timeout: Duration,
}

impl OpenAiLlmServerRepository {
    pub const fn new(config: OpenAiConfig) -> Self {
        Self {
            config,
            check_timeout: CHECK_TIMEOUT,
        }
    }

    /// The server's models, sorted by name, with their context windows as
    /// the server lists them.
    pub fn find(&self) -> anyhow::Result<LlmServer> {
        let client = Self::client(self.check_timeout)?;
        let response = self
            .request(client.get(format!("{}/models", self.config.api_url)))
            .send()
            .map_err(Self::send_error)
            .and_then(Self::check_status)?;
        let page: ModelsPage = response
            .json()
            .context("/models didn't answer as an OpenAI-compatible server")?;
        let mut models = page
            .data
            .into_iter()
            .map(LlmModel::from)
            .collect::<Vec<_>>();
        models.sort_unstable_by(|a, b| a.name.cmp(&b.name));
        Ok(LlmServer {
            version: None,
            models,
        })
    }

    /// What the model says to `chat`: `POST /chat/completions`. Errors
    /// tagged `LlmServerUnreachable`: connect, 401, 402, 403, 404. Plain
    /// errors: 408, 429, 5xx, an `error` in a 200. `LlmReply::refused*`:
    /// other 400s, refusal, content filter, empty answer.
    pub fn chat(&self, chat: &LlmChat) -> anyhow::Result<LlmReply> {
        let client = Self::client(chat.timeout)?;
        let response = self
            .request(client.post(format!("{}/chat/completions", self.config.api_url)))
            .json(&Self::completion_body(chat))
            .send()
            .map_err(Self::send_error)?;
        let status = response.status();
        if !status.is_success() {
            return Self::failed(status, &Self::api_error(response));
        }
        let response: ChatResponse = response
            .json()
            .context("/chat/completions didn't answer as an OpenAI-compatible server")?;
        if let Some(error) = response.error {
            let message = error.into_message();
            return Err(Self::answered(StatusCode::OK, &message));
        }
        let Some(choice) = response.choices.into_iter().flatten().next() else {
            return Err(anyhow::anyhow!(
                "OpenAI-compatible server answered without choices"
            ));
        };
        if choice.error.is_some() || choice.finish_reason.as_deref() == Some("error") {
            let message = choice
                .error
                .map_or_else(String::new, ErrorBody::into_message);
            return Err(Self::answered(StatusCode::OK, &message));
        }
        Ok(Self::reply(choice, response.usage.unwrap_or_default()))
    }

    /// What the model answered: stopped at the limit on `length`, refused on
    /// `content_filter`, a refusal, or an empty answer.
    fn reply(choice: Choice, usage: Usage) -> LlmReply {
        let finish_reason = choice.finish_reason.as_deref();
        let Message {
            content,
            refusal,
            reasoning_content,
            reasoning,
        } = choice.message;
        let content = content.unwrap_or_default();
        let thinking = reasoning_content
            .filter(|text| !text.is_empty())
            .or(reasoning)
            .unwrap_or_default();
        let refusal = if finish_reason == Some("length") {
            None
        } else {
            refusal.filter(|refusal| !refusal.is_empty()).or_else(|| {
                if finish_reason == Some("content_filter") {
                    Some("the answer was filtered by content_filter".to_string())
                } else if content.trim().is_empty() {
                    Some("the answer is empty".to_string())
                } else {
                    None
                }
            })
        };
        LlmReply {
            content: if refusal.is_some() {
                String::new()
            } else {
                content
            },
            thinking,
            input_tokens: usage.prompt_tokens,
            output_tokens: usage.completion_tokens,
            stopped_at_limit: finish_reason == Some("length"),
            refusal,
            exceeded_context: false,
        }
    }

    /// The request body: model, system and user messages, output cap, effort
    /// as `reasoning_effort`, no temperature or context length, and the
    /// answer's schema as a strict `json_schema` response format.
    fn completion_body(chat: &LlmChat) -> serde_json::Value {
        let response_format = chat.format.as_ref().map(|schema| {
            serde_json::json!({
                "type": "json_schema",
                "json_schema": {
                    "name": "answer",
                    "strict": true,
                    "schema": Self::closed(schema),
                },
            })
        });
        let mut body = serde_json::json!({
            "model": chat.model,
            "messages": [
                {"role": "system", "content": chat.system},
                {"role": "user", "content": chat.user},
            ],
            "max_completion_tokens": chat.max_output_tokens,
            "reasoning_effort": chat.effort.as_str(),
            "stream": false,
        });
        if let (Some(response_format), Some(fields)) = (response_format, body.as_object_mut()) {
            fields.insert("response_format".to_string(), response_format);
        }
        body
    }

    /// `schema` with `additionalProperties: false` on every object, which
    /// strict structured output requires.
    fn closed(schema: &serde_json::Value) -> serde_json::Value {
        match schema {
            serde_json::Value::Object(fields) => {
                let open = fields.get("type").and_then(serde_json::Value::as_str) == Some("object")
                    && !fields.contains_key("additionalProperties");
                let closing = open.then(|| {
                    (
                        "additionalProperties".to_string(),
                        serde_json::Value::Bool(false),
                    )
                });
                serde_json::Value::Object(
                    fields
                        .iter()
                        .map(|(key, value)| (key.clone(), Self::closed(value)))
                        .chain(closing)
                        .collect(),
                )
            }
            serde_json::Value::Array(items) => items.iter().map(Self::closed).collect(),
            other => other.clone(),
        }
    }

    /// `request` with the bearer token, when a key is configured.
    fn request(
        &self,
        request: reqwest::blocking::RequestBuilder,
    ) -> reqwest::blocking::RequestBuilder {
        match &self.config.api_key {
            Some(key) => request.bearer_auth(key.as_str()),
            None => request,
        }
    }

    /// `response` when it succeeded; else an error, unavailable for a
    /// rejected key or an unknown endpoint.
    fn check_status(
        response: reqwest::blocking::Response,
    ) -> anyhow::Result<reqwest::blocking::Response> {
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let message = Self::api_error(response).message;
        Err(if Self::unavailable_status(status) {
            Self::unavailable(status, &message)
        } else {
            Self::answered(status, &message)
        })
    }

    const fn unavailable_status(status: StatusCode) -> bool {
        matches!(
            status,
            StatusCode::UNAUTHORIZED
                | StatusCode::PAYMENT_REQUIRED
                | StatusCode::FORBIDDEN
                | StatusCode::NOT_FOUND
        )
    }

    /// A call the server answered `status` with `error`: unavailable for a
    /// rejected key, spent credit or unknown endpoint; refused (too long on
    /// 413 or when the context length is exceeded) for a 4xx except 408 and
    /// 429; else a server fault.
    fn failed(status: StatusCode, error: &ApiError) -> anyhow::Result<LlmReply> {
        let message = error.message.as_str();
        if Self::unavailable_status(status) {
            return Err(Self::unavailable(status, message));
        }
        if status == StatusCode::PAYLOAD_TOO_LARGE
            || (status == StatusCode::BAD_REQUEST && error.exceeded_context)
        {
            return Ok(LlmReply::refused_as_too_long(message));
        }
        if status.is_client_error()
            && status != StatusCode::REQUEST_TIMEOUT
            && status != StatusCode::TOO_MANY_REQUESTS
        {
            return Ok(LlmReply::refused(message));
        }
        Err(Self::answered(status, message))
    }

    /// `error`, tagged `LlmServerUnreachable` when it is a connect error.
    fn send_error(error: reqwest::Error) -> anyhow::Error {
        let connect = error.is_connect();
        let error = anyhow::Error::new(error);
        if connect {
            error.context(LlmServerUnreachable)
        } else {
            error
        }
    }

    /// The server answering `status` with `message`, as unavailable.
    fn unavailable(status: StatusCode, message: &str) -> anyhow::Error {
        Self::answered(status, message).context(LlmServerUnreachable)
    }

    fn answered(status: StatusCode, message: &str) -> anyhow::Error {
        anyhow::anyhow!("OpenAI-compatible server answered {status}: {message}")
    }

    /// The server's error body, or the start of a body that isn't one (e.g. a
    /// proxy's page) as its message. An unreadable body is empty, so the status
    /// still decides how the failure is classified.
    fn api_error(response: reqwest::blocking::Response) -> ApiError {
        let body = response.text().unwrap_or_default();
        Self::parse_error_body(&body)
    }

    fn parse_error_body(body: &str) -> ApiError {
        let parsed = serde_json::from_str::<ErrorResponse>(body)
            .map(|response| response.error)
            .or_else(|_| serde_json::from_str::<ErrorBody>(body));
        let raw_message = || body.chars().take(ERROR_BODY_CHARS).collect::<String>();
        let Ok(error) = parsed else {
            let message = raw_message();
            let exceeded_context = ErrorBody::message_exceeded_context(&message);
            return ApiError {
                message,
                exceeded_context,
            };
        };
        let exceeded_context = error.exceeded_context();
        let message = error.into_message();
        ApiError {
            message: if message.is_empty() {
                raw_message()
            } else {
                message
            },
            exceeded_context,
        }
    }

    /// A fresh client per call, as for Ollama.
    fn client(timeout: Duration) -> anyhow::Result<reqwest::blocking::Client> {
        Ok(reqwest::blocking::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(timeout)
            .build()?)
    }
}

#[derive(Deserialize)]
struct ModelsPage {
    data: Vec<ListedModel>,
}

#[derive(Deserialize)]
struct ListedModel {
    id: String,
    max_input_tokens: Option<u32>,
    context_length: Option<u32>,
}

impl From<ListedModel> for LlmModel {
    fn from(model: ListedModel) -> Self {
        Self {
            name: model.id,
            display_name: None,
            size_bytes: None,
            thinking: false,
            context_window: model.max_input_tokens.or(model.context_length),
        }
    }
}

/// What the server said was wrong with a call.
struct ApiError {
    message: String,
    exceeded_context: bool,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Option<Vec<Choice>>,
    usage: Option<Usage>,
    error: Option<ErrorBody>,
}

#[derive(Deserialize)]
struct ErrorResponse {
    error: ErrorBody,
}

/// The error value a server answers with: a plain message or an object with
/// an optional message and code.
#[derive(Deserialize)]
#[serde(untagged)]
enum ErrorBody {
    Text(String),
    Object {
        message: Option<String>,
        code: Option<serde_json::Value>,
        metadata: Option<ErrorMetadata>,
    },
}

#[derive(Deserialize)]
struct ErrorMetadata {
    error_type: Option<String>,
}

impl ErrorBody {
    fn exceeded_context(&self) -> bool {
        match self {
            Self::Text(message) => Self::message_exceeded_context(message),
            Self::Object {
                message,
                code,
                metadata,
            } => {
                code.as_ref().and_then(serde_json::Value::as_str) == Some("context_length_exceeded")
                    || metadata
                        .as_ref()
                        .and_then(|metadata| metadata.error_type.as_deref())
                        == Some("context_length_exceeded")
                    || message
                        .as_deref()
                        .is_some_and(Self::message_exceeded_context)
            }
        }
    }

    fn message_exceeded_context(message: &str) -> bool {
        let message = message.to_lowercase();
        message.contains("maximum context length")
            || message.contains("context_length_exceeded")
            || message.contains("context length")
    }

    fn into_message(self) -> String {
        match self {
            Self::Text(message) => message,
            Self::Object { message, code, .. } => {
                message.unwrap_or_else(|| code.map_or_else(String::new, |code| code.to_string()))
            }
        }
    }
}

#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    message: Message,
    finish_reason: Option<String>,
    error: Option<ErrorBody>,
}

#[derive(Default, Deserialize)]
struct Message {
    content: Option<String>,
    refusal: Option<String>,
    reasoning_content: Option<String>,
    reasoning: Option<String>,
}

#[derive(Clone, Copy, Default, Deserialize)]
struct Usage {
    #[serde(default)]
    prompt_tokens: u32,
    #[serde(default)]
    completion_tokens: u32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::llm_server::{Effort, LlmServerUnreachable, MIN_CHAT_TIMEOUT};

    const ANSWER: &str = r#"{"choices":[{"message":{"content":"Three games."},"finish_reason":"stop"}],"usage":{"prompt_tokens":900,"completion_tokens":120}}"#;

    #[test]
    fn it_should_send_the_key_as_a_bearer_token() {
        let mut server = mockito::Server::new();
        let completion = server
            .mock("POST", "/v1/chat/completions")
            .match_header("authorization", "Bearer sk-test")
            .with_body(ANSWER)
            .create();

        let result = repository(&server).chat(&chat());

        assert_eq!(
            result.map(|reply| reply.content).map_err(|e| e.to_string()),
            Ok("Three games.".to_string())
        );
        completion.assert();
    }

    #[test]
    fn it_should_send_no_authorization_without_a_key() {
        let mut server = mockito::Server::new();
        let completion = server
            .mock("POST", "/v1/chat/completions")
            .match_header("authorization", mockito::Matcher::Missing)
            .with_body(ANSWER)
            .create();
        let repository = OpenAiLlmServerRepository::new(OpenAiConfig {
            api_url: format!("{}/v1", server.url()),
            api_key: None,
        });

        let result = repository.chat(&chat());

        assert_eq!(
            result.map(|reply| reply.content).map_err(|e| e.to_string()),
            Ok("Three games.".to_string())
        );
        completion.assert();
    }

    #[test]
    fn it_should_post_the_model_messages_max_tokens_and_reasoning_effort() {
        let mut server = mockito::Server::new();
        let completion = server
            .mock("POST", "/v1/chat/completions")
            .match_body(mockito::Matcher::Json(serde_json::json!({
                "model": "deepseek-v4.1-flash",
                "messages": [
                    {"role": "system", "content": "Be brief."},
                    {"role": "user", "content": "Title: Sicilian"},
                ],
                "max_completion_tokens": 16000,
                "reasoning_effort": "medium",
                "stream": false,
            })))
            .with_body(ANSWER)
            .create();

        let result = repository(&server).chat(&chat());

        assert_eq!(
            result.map(|reply| reply.content).map_err(|e| e.to_string()),
            Ok("Three games.".to_string())
        );
        completion.assert();
    }

    #[test]
    fn it_should_send_the_schema_as_a_strict_json_schema_response_format() {
        let mut server = mockito::Server::new();
        let schema = serde_json::json!({
            "type": "object",
            "properties": {"Tech": {
                "type": "object",
                "properties": {"reason": {"type": "string"}, "belongs": {"type": "boolean"}},
                "required": ["reason", "belongs"],
            }},
            "required": ["Tech"],
        });
        let completion = server
            .mock("POST", "/v1/chat/completions")
            .match_body(mockito::Matcher::Json(serde_json::json!({
                "model": "deepseek-v4.1-flash",
                "messages": [
                    {"role": "system", "content": "Be brief."},
                    {"role": "user", "content": "Title: Sicilian"},
                ],
                "max_completion_tokens": 16000,
                "reasoning_effort": "medium",
                "stream": false,
                "response_format": {
                    "type": "json_schema",
                    "json_schema": {
                        "name": "answer",
                        "strict": true,
                        "schema": {
                            "type": "object",
                            "properties": {"Tech": {
                                "type": "object",
                                "properties": {"reason": {"type": "string"}, "belongs": {"type": "boolean"}},
                                "required": ["reason", "belongs"],
                                "additionalProperties": false,
                            }},
                            "required": ["Tech"],
                            "additionalProperties": false,
                        },
                    },
                },
            })))
            .with_body(ANSWER)
            .create();
        let with_schema = LlmChat {
            format: Some(schema),
            ..chat()
        };

        let result = repository(&server).chat(&with_schema);

        assert_eq!(
            result.map(|reply| reply.content).map_err(|e| e.to_string()),
            Ok("Three games.".to_string())
        );
        completion.assert();
    }

    #[test]
    fn it_should_send_no_temperature() {
        let mut server = mockito::Server::new();
        let completion = server
            .mock("POST", "/v1/chat/completions")
            .match_body(mockito::Matcher::Json(serde_json::json!({
                "model": "deepseek-v4.1-flash",
                "messages": [
                    {"role": "system", "content": "Be brief."},
                    {"role": "user", "content": "Title: Sicilian"},
                ],
                "max_completion_tokens": 16000,
                "reasoning_effort": "medium",
                "stream": false,
            })))
            .with_body(ANSWER)
            .create();
        let warm = LlmChat {
            temperature: 1.0,
            context_length: 4096,
            ..chat()
        };

        let result = repository(&server).chat(&warm);

        assert_eq!(
            result.map(|reply| reply.content).map_err(|e| e.to_string()),
            Ok("Three games.".to_string())
        );
        completion.assert();
    }

    #[test]
    fn it_should_read_the_content_reasoning_and_usage() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":"Three games.","reasoning_content":"Thought.","reasoning":"Other."},"finish_reason":"stop"}],"usage":{"prompt_tokens":900,"completion_tokens":120}}"#,
            )
            .create();

        let reply = repository(&server).chat(&chat()).unwrap();

        assert_eq!(
            reply,
            LlmReply {
                content: "Three games.".to_string(),
                thinking: "Thought.".to_string(),
                input_tokens: 900,
                output_tokens: 120,
                stopped_at_limit: false,
                refusal: None,
                exceeded_context: false,
            }
        );
        let mut fallback = mockito::Server::new();
        let _completion = fallback
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":"Three games.","reasoning":"Another thought."},"finish_reason":"stop"}],"usage":{"prompt_tokens":900,"completion_tokens":120}}"#,
            )
            .create();

        let reply = repository(&fallback).chat(&chat()).unwrap();

        assert_eq!(reply.thinking, "Another thought.");
        let mut empty = mockito::Server::new();
        let _completion = empty
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":"Three games.","reasoning_content":"","reasoning":"Fallback thought."},"finish_reason":"stop"}],"usage":{"prompt_tokens":900,"completion_tokens":120}}"#,
            )
            .create();

        let reply = repository(&empty).chat(&chat()).unwrap();

        assert_eq!(reply.thinking, "Fallback thought.");
    }

    #[test]
    fn it_should_report_a_length_finish_as_stopped_at_the_limit() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":"Three"},"finish_reason":"length"}],"usage":{"prompt_tokens":900,"completion_tokens":16000}}"#,
            )
            .create();

        let reply = repository(&server).chat(&chat()).unwrap();

        assert_eq!(
            reply,
            LlmReply {
                content: "Three".to_string(),
                thinking: String::new(),
                input_tokens: 900,
                output_tokens: 16000,
                stopped_at_limit: true,
                refusal: None,
                exceeded_context: false,
            }
        );
    }

    #[test]
    fn it_should_report_a_refusal_or_content_filter_as_refused() {
        let mut refusal = mockito::Server::new();
        let _completion = refusal
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":null,"refusal":"I can't help with that."},"finish_reason":"stop"}],"usage":{"prompt_tokens":900,"completion_tokens":3}}"#,
            )
            .create();
        let mut filtered = mockito::Server::new();
        let _completion = filtered
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":"partial"},"finish_reason":"content_filter"}],"usage":{"prompt_tokens":900,"completion_tokens":4}}"#,
            )
            .create();

        assert_eq!(
            repository(&refusal).chat(&chat()).unwrap(),
            LlmReply {
                input_tokens: 900,
                output_tokens: 3,
                ..LlmReply::refused("I can't help with that.")
            }
        );
        assert_eq!(
            repository(&filtered).chat(&chat()).unwrap(),
            LlmReply {
                input_tokens: 900,
                output_tokens: 4,
                ..LlmReply::refused("the answer was filtered by content_filter")
            }
        );
    }

    #[test]
    fn it_should_report_an_empty_answer_as_refused() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":""},"finish_reason":"stop"}],"usage":{"prompt_tokens":900,"completion_tokens":2}}"#,
            )
            .create();

        assert_eq!(
            repository(&server).chat(&chat()).unwrap(),
            LlmReply {
                input_tokens: 900,
                output_tokens: 2,
                ..LlmReply::refused("the answer is empty")
            }
        );
    }

    #[test]
    fn it_should_report_context_length_exceeded_as_refused_as_too_long() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(400)
            .with_body(
                r#"{"error":{"message":"too many tokens","type":"invalid_request_error","code":"context_length_exceeded"}}"#,
            )
            .create();

        assert_eq!(
            repository(&server).chat(&chat()).unwrap(),
            LlmReply::refused_as_too_long("too many tokens")
        );
    }

    #[test]
    fn it_should_report_openrouter_context_length_exceeded_as_refused_as_too_long() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(400)
            .with_body(
                r#"{"error":{"message":"input too long","code":400,"metadata":{"provider_name":"provider","error_type":"context_length_exceeded"}}}"#,
            )
            .create();

        assert_eq!(
            repository(&server).chat(&chat()).unwrap(),
            LlmReply::refused_as_too_long("input too long")
        );
    }

    #[test]
    fn it_should_report_a_vllm_context_length_error_as_refused_as_too_long() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(400)
            .with_body(
                r#"{"object":"error","message":"This model's maximum context length is 32768 tokens. However, you requested 40000 tokens.","type":"BadRequestError","param":null,"code":400}"#,
            )
            .create();

        assert_eq!(
            repository(&server).chat(&chat()).unwrap(),
            LlmReply::refused_as_too_long(
                "This model's maximum context length is 32768 tokens. However, you requested 40000 tokens."
            )
        );
    }

    #[test]
    fn it_should_report_a_422_as_refused() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(422)
            .with_body(r#"{"error":{"message":"unprocessable entity"}}"#)
            .create();

        assert_eq!(
            repository(&server).chat(&chat()).unwrap(),
            LlmReply::refused("unprocessable entity")
        );
    }

    #[test]
    fn it_should_report_a_413_as_refused_as_too_long() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(413)
            .with_body(r#"{"error":{"message":"payload too large"}}"#)
            .create();

        assert_eq!(
            repository(&server).chat(&chat()).unwrap(),
            LlmReply::refused_as_too_long("payload too large")
        );
    }

    #[test]
    fn it_should_report_another_bad_request_as_refused() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(400)
            .with_body(
                r#"{"error":{"message":"response_format json_schema is not supported","type":"invalid_request_error"}}"#,
            )
            .create();

        assert_eq!(
            repository(&server).chat(&chat()).unwrap(),
            LlmReply::refused("response_format json_schema is not supported")
        );
    }

    #[test]
    fn it_should_report_a_rejected_key_or_spent_credit_as_unreachable() {
        let rejected = [
            (401, "invalid api key"),
            (402, "Insufficient credits"),
            (403, "Invalid API key"),
        ]
        .map(|(status, message)| {
            let mut server = mockito::Server::new();
            let _completion = server
                .mock("POST", "/v1/chat/completions")
                .with_status(status)
                .with_body(serde_json::json!({"error": {"message": message}}).to_string())
                .create();
            repository(&server)
                .chat(&chat())
                .map_err(|e| (e.is::<LlmServerUnreachable>(), format!("{e:#}")))
        });

        assert_eq!(
            rejected,
            [
                Err((
                    true,
                    "the LLM provider is unavailable: OpenAI-compatible server answered 401 Unauthorized: invalid api key".to_string()
                )),
                Err((
                    true,
                    "the LLM provider is unavailable: OpenAI-compatible server answered 402 Payment Required: Insufficient credits".to_string()
                )),
                Err((
                    true,
                    "the LLM provider is unavailable: OpenAI-compatible server answered 403 Forbidden: Invalid API key".to_string()
                )),
            ]
        );
    }

    #[test]
    fn it_should_keep_the_status_when_the_error_body_cant_be_read() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = [0u8; 1024];
            let _ = std::io::Read::read(&mut stream, &mut request);
            let _ = std::io::Write::write_all(
                &mut stream,
                b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 1000\r\n\r\npartial",
            );
        });
        let repository = OpenAiLlmServerRepository::new(OpenAiConfig {
            api_url: format!("http://{address}/v1"),
            api_key: None,
        });

        let result = repository.chat(&chat());
        server.join().unwrap();

        assert_eq!(
            result.map_err(|e| (e.is::<LlmServerUnreachable>(), format!("{e:#}"))),
            Err((
                true,
                "the LLM provider is unavailable: OpenAI-compatible server answered 401 Unauthorized: "
                    .to_string()
            ))
        );
    }

    #[test]
    fn it_should_report_an_unknown_model_as_unreachable() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(404)
            .with_body(r#"{"error":{"message":"model: deepseek-v4-flash"}}"#)
            .create();

        assert_eq!(
            repository(&server)
                .chat(&chat())
                .map_err(|e| (e.is::<LlmServerUnreachable>(), format!("{e:#}"))),
            Err((
                true,
                "the LLM provider is unavailable: OpenAI-compatible server answered 404 Not Found: model: deepseek-v4-flash".to_string()
            ))
        );
    }

    #[test]
    fn it_should_report_a_connect_error_as_unreachable() {
        // Port 0 can't be connected to, so the connection is always refused.
        let repository = OpenAiLlmServerRepository::new(OpenAiConfig {
            api_url: "http://127.0.0.1:0/v1".to_string(),
            api_key: Some(OpenAiApiKey::new("sk-test".to_string())),
        });

        let result = repository.chat(&chat());

        assert_eq!(
            result.map_err(|e| e.is::<LlmServerUnreachable>()),
            Err(true)
        );
    }

    #[test]
    fn it_should_fail_on_rate_limits_and_server_errors_as_a_server_fault() {
        let faults = [408, 429, 500, 502, 503].map(|status| {
            let mut server = mockito::Server::new();
            let _completion = server
                .mock("POST", "/v1/chat/completions")
                .with_status(status)
                .with_body(r#"{"error":{"message":"Overloaded"}}"#)
                .create();
            repository(&server)
                .chat(&chat())
                .map_err(|e| (e.is::<LlmServerUnreachable>(), format!("{e:#}")))
        });

        assert_eq!(
            faults,
            [
                Err((
                    false,
                    "OpenAI-compatible server answered 408 Request Timeout: Overloaded".to_string()
                )),
                Err((
                    false,
                    "OpenAI-compatible server answered 429 Too Many Requests: Overloaded"
                        .to_string()
                )),
                Err((
                    false,
                    "OpenAI-compatible server answered 500 Internal Server Error: Overloaded"
                        .to_string()
                )),
                Err((
                    false,
                    "OpenAI-compatible server answered 502 Bad Gateway: Overloaded".to_string()
                )),
                Err((
                    false,
                    "OpenAI-compatible server answered 503 Service Unavailable: Overloaded"
                        .to_string()
                )),
            ]
        );
    }

    #[test]
    fn it_should_fail_on_an_error_in_a_200_as_a_server_fault() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_body(r#"{"error":{"code":502,"message":"Bad gateway"}}"#)
            .create();

        assert_eq!(
            repository(&server)
                .chat(&chat())
                .map_err(|e| (e.is::<LlmServerUnreachable>(), format!("{e:#}"))),
            Err((
                false,
                "OpenAI-compatible server answered 200 OK: Bad gateway".to_string()
            ))
        );
    }

    #[test]
    fn it_should_fail_on_an_error_inside_a_choice_as_a_server_fault() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_body(
                r#"{"choices":[{"message":{"content":"partial..."},"finish_reason":"error","error":{"code":502,"message":"Provider returned error"}}],"usage":{"prompt_tokens":900,"completion_tokens":4}}"#,
            )
            .create();

        assert_eq!(
            repository(&server)
                .chat(&chat())
                .map_err(|e| (e.is::<LlmServerUnreachable>(), format!("{e:#}"))),
            Err((
                false,
                "OpenAI-compatible server answered 200 OK: Provider returned error".to_string()
            ))
        );
    }

    #[test]
    fn it_should_list_models_with_their_context_windows() {
        let mut server = mockito::Server::new();
        let models = server
            .mock("GET", "/v1/models")
            .match_header("authorization", "Bearer sk-test")
            .with_body(
                r#"{"data":[
                    {"id":"glm-5.3-flash","max_input_tokens":1048576},
                    {"id":"deepseek-v4.1-flash","context_length":163840},
                    {"id":"bare-model"},
                    {"id":"both","max_input_tokens":100,"context_length":200}
                ]}"#,
            )
            .create();

        let result = repository(&server).find();

        assert_eq!(
            result.map_err(|e| e.to_string()),
            Ok(LlmServer {
                version: None,
                models: vec![
                    model("bare-model", None),
                    model("both", Some(100)),
                    model("deepseek-v4.1-flash", Some(163_840)),
                    model("glm-5.3-flash", Some(1_048_576)),
                ],
            })
        );
        models.assert();
    }

    #[test]
    fn it_should_report_a_rejected_key_on_the_check_as_unreachable() {
        let mut server = mockito::Server::new();
        let _models = server
            .mock("GET", "/v1/models")
            .with_status(401)
            .with_body(r#"{"error":{"message":"invalid api key"}}"#)
            .create();

        let result = repository(&server).find();

        assert_eq!(
            result.map_err(|e| (e.is::<LlmServerUnreachable>(), format!("{e:#}"))),
            Err((
                true,
                "the LLM provider is unavailable: OpenAI-compatible server answered 401 Unauthorized: invalid api key".to_string()
            ))
        );
    }

    #[test]
    fn it_should_fail_a_call_the_server_doesnt_answer_in_time() {
        // Connections queue in the backlog but nobody ever answers.
        let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let repository = OpenAiLlmServerRepository::new(OpenAiConfig {
            api_url: format!("http://{}/v1", silent.local_addr().unwrap()),
            api_key: None,
        });
        let quick = LlmChat {
            timeout: Duration::from_millis(100),
            ..chat()
        };
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(repository.chat(&quick).is_err());
        });

        let failed = receiver.recv_timeout(Duration::from_secs(5));

        assert_eq!(failed, Ok(true));
    }

    fn model(name: &str, context_window: Option<u32>) -> LlmModel {
        LlmModel {
            name: name.to_string(),
            display_name: None,
            size_bytes: None,
            thinking: false,
            context_window,
        }
    }

    #[test]
    fn it_should_fail_the_check_on_an_answer_that_isnt_a_model_list() {
        let failed = ["<html>Router login</html>", r#"{"models":[]}"#].map(|body| {
            let mut server = mockito::Server::new();
            let _models = server.mock("GET", "/v1/models").with_body(body).create();
            repository(&server)
                .find()
                .map_err(|e| (e.is::<LlmServerUnreachable>(), e.to_string()))
        });

        assert_eq!(
            failed,
            [
                Err((
                    false,
                    "/models didn't answer as an OpenAI-compatible server".to_string()
                )),
                Err((
                    false,
                    "/models didn't answer as an OpenAI-compatible server".to_string()
                )),
            ]
        );
    }

    #[test]
    fn it_should_never_print_the_api_key() {
        let mut server = mockito::Server::new();
        let _completion = server
            .mock("POST", "/v1/chat/completions")
            .with_status(401)
            .with_body(r#"{"error":{"message":"invalid api key"}}"#)
            .create();
        let config = OpenAiConfig {
            api_url: format!("{}/v1", server.url()),
            api_key: Some(OpenAiApiKey::new("sk-secret".to_string())),
        };

        let printed = [
            format!("{config:?}"),
            OpenAiLlmServerRepository::new(config)
                .chat(&chat())
                .map_or_else(|e| format!("{e:?} {e:#}"), |_| String::new()),
        ];

        assert_eq!(
            printed.map(|text| text.contains("sk-secret")),
            [false, false]
        );
    }

    fn repository(server: &mockito::Server) -> OpenAiLlmServerRepository {
        OpenAiLlmServerRepository::new(OpenAiConfig {
            api_url: format!("{}/v1", server.url()),
            api_key: Some(OpenAiApiKey::new("sk-test".to_string())),
        })
    }

    fn chat() -> LlmChat {
        LlmChat {
            model: "deepseek-v4.1-flash".to_string(),
            system: "Be brief.".to_string(),
            user: "Title: Sicilian".to_string(),
            context_length: 12288,
            temperature: 0.3,
            thinking: false,
            effort: Effort::Medium,
            max_output_tokens: 16000,
            format: None,
            timeout: MIN_CHAT_TIMEOUT,
        }
    }
}

#[cfg(test)]
mod openai_contract_tests {
    use super::*;
    use crate::domain::llm_server::Effort;

    #[test]
    #[ignore = "needs YARRTUBE_OPENAI_API_URL and YARRTUBE_OPENAI_CONTRACT_MODEL"]
    fn it_should_list_models_and_answer_on_a_real_server() {
        let api_url =
            std::env::var("YARRTUBE_OPENAI_API_URL").expect("YARRTUBE_OPENAI_API_URL must be set");
        let model = std::env::var("YARRTUBE_OPENAI_CONTRACT_MODEL")
            .expect("YARRTUBE_OPENAI_CONTRACT_MODEL must be set");
        let repository = OpenAiLlmServerRepository::new(OpenAiConfig {
            api_url: api_url.trim().trim_end_matches('/').to_string(),
            api_key: std::env::var("YARRTUBE_OPENAI_API_KEY")
                .ok()
                .filter(|key| !key.trim().is_empty())
                .map(OpenAiApiKey::new),
        });

        let server = repository.find().expect("GET /models should answer");
        assert!(
            server.model(&model).is_some(),
            "the server should list {model}"
        );
        let reply = repository
            .chat(&LlmChat {
                model,
                system: "Reply with OK.".to_string(),
                user: "Say OK.".to_string(),
                context_length: 12288,
                temperature: 0.0,
                thinking: false,
                effort: Effort::Low,
                max_output_tokens: 1024,
                format: None,
                timeout: Duration::from_secs(120),
            })
            .expect("POST /chat/completions should answer");

        assert!(!reply.content.trim().is_empty(), "the model should answer");
    }
}
