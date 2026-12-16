use crate::domain::decision_engine::{
    DecisionAnswer, DecisionCallRejected, DecisionCriteria, DecisionEngineUnavailable,
    DecisionModel, DecisionReply, DecisionRequest, DecisionServer, DecisionState,
};
use crate::domain::video::VideoChapter;
use crate::infrastructure::repositories::decision_repository::DecisionRepository;
use anyhow::Context;
use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::time::Duration;

pub const DEFAULT_OPENROUTER_API_URL: &str = "https://openrouter.ai/api/v1";
const CHECK_TIMEOUT: Duration = Duration::from_secs(5);
const CALL_TIMEOUT: Duration = Duration::from_secs(60);
/// How long connecting may take before OpenRouter counts as unreachable.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// How much of an error body that isn't OpenRouter's is kept.
const ERROR_BODY_CHARS: usize = 300;

/// Never printed: `Debug` shows `OpenRouterApiKey(***)`.
#[derive(Clone)]
pub struct OpenRouterApiKey(String);

impl OpenRouterApiKey {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for OpenRouterApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "OpenRouterApiKey(***)")
    }
}

/// Where OpenRouter's API is and the key to call it with.
#[derive(Clone, Debug)]
pub struct OpenRouterConfig {
    /// Base URL, e.g. `https://openrouter.ai/api/v1`; `YARRTUBE_OPENROUTER_API_URL`
    /// overrides it in tests.
    pub api_url: String,
    pub api_key: OpenRouterApiKey,
}

impl OpenRouterConfig {
    /// The base URL without a trailing slash.
    fn base_url(&self) -> &str {
        self.api_url.trim_end_matches('/')
    }
}

/// OpenRouter's Decisions API: `GET /models?output_modalities=decisions`
/// (model list) and `POST /decisions` (one `noul` per question).
pub struct OpenRouterDecisionsRepository {
    /// `None` without `YARRTUBE_OPENROUTER_API_KEY`: unavailable.
    config: Option<OpenRouterConfig>,
    /// Built once and reused so calls share its connection pool.
    client: Result<reqwest::blocking::Client, reqwest::Error>,
    check_timeout: Duration,
    call_timeout: Duration,
}

impl OpenRouterDecisionsRepository {
    pub fn new(config: Option<OpenRouterConfig>) -> Self {
        let client = reqwest::blocking::Client::builder()
            .connect_timeout(CONNECT_TIMEOUT)
            .build();
        Self {
            config,
            client,
            check_timeout: CHECK_TIMEOUT,
            call_timeout: CALL_TIMEOUT,
        }
    }

    #[cfg(test)]
    pub fn with_call_timeout(mut self, timeout: Duration) -> Self {
        self.call_timeout = timeout;
        self
    }

    /// `config` or an unavailable error.
    fn configured(&self) -> anyhow::Result<&OpenRouterConfig> {
        self.config.as_ref().ok_or_else(|| {
            anyhow::anyhow!("YARRTUBE_OPENROUTER_API_KEY isn't set")
                .context(DecisionEngineUnavailable)
        })
    }

    /// The adapter's pooled HTTP client.
    fn client(&self) -> anyhow::Result<&reqwest::blocking::Client> {
        self.client.as_ref().map_err(|error| {
            anyhow::anyhow!("OpenRouter's HTTP client didn't build: {error}")
                .context(DecisionEngineUnavailable)
        })
    }

    /// The API's model list request.
    fn models_request(
        &self,
        client: &reqwest::blocking::Client,
        config: &OpenRouterConfig,
    ) -> reqwest::blocking::RequestBuilder {
        client
            .get(format!("{}/models", config.base_url()))
            .query(&[("output_modalities", "decisions")])
            .timeout(self.check_timeout)
            .bearer_auth(config.api_key.as_str())
    }

    /// The decision request body, typed: model, formatted state and the
    /// questions keyed by category slug.
    fn decision_body(request: &DecisionRequest) -> DecisionBody<'_> {
        DecisionBody {
            model: &request.model,
            state: state_text(&request.state),
            questions: request
                .questions
                .iter()
                .map(|question| {
                    (
                        question.key.as_str(),
                        WireQuestion {
                            kind: "noul",
                            instructions: &question.instructions,
                            criteria: question.criteria.as_ref().map(WireCriteria::from),
                        },
                    )
                })
                .collect(),
        }
    }

    /// `error`, tagged `DecisionEngineUnavailable` when it is a connect error
    /// and `DecisionCallRejected` otherwise.
    fn send_error(error: reqwest::Error) -> anyhow::Error {
        let connect = error.is_connect();
        let error = anyhow::Error::new(error);
        if connect {
            error.context(DecisionEngineUnavailable)
        } else {
            error.context(DecisionCallRejected)
        }
    }

    /// OpenRouter's error message, or the start of a body that isn't one;
    /// empty when the body is unreadable, since the status still classifies.
    fn api_error(response: reqwest::blocking::Response) -> String {
        let body = response.text().unwrap_or_default();
        serde_json::from_str::<ErrorEnvelope>(&body)
            .map(|envelope| envelope.error.message().to_string())
            .unwrap_or_else(|_| body.chars().take(ERROR_BODY_CHARS).collect::<String>())
    }

    /// The error a failed decision call maps to.
    fn call_error(status: StatusCode, message: &str) -> anyhow::Error {
        let error = anyhow::anyhow!("OpenRouter answered {status}: {message}");
        match status {
            StatusCode::PAYMENT_REQUIRED
            | StatusCode::UNAUTHORIZED
            | StatusCode::FORBIDDEN
            | StatusCode::NOT_FOUND => error.context(DecisionEngineUnavailable),
            StatusCode::BAD_REQUEST if budget_exhausted(message) => {
                error.context(DecisionEngineUnavailable)
            }
            StatusCode::TOO_MANY_REQUESTS if budget_exhausted(message) => {
                error.context(DecisionEngineUnavailable)
            }
            StatusCode::BAD_REQUEST => error.context(DecisionCallRejected),
            _ => error,
        }
    }
}

impl DecisionRepository for OpenRouterDecisionsRepository {
    fn find(&self) -> anyhow::Result<DecisionServer> {
        let config = self.configured()?;
        let client = self.client()?;
        let response = self
            .models_request(client, config)
            .send()
            .map_err(|error| {
                let error = anyhow::Error::new(error);
                error.context(DecisionEngineUnavailable)
            })?;
        let status = response.status();
        if !status.is_success() {
            let message = Self::api_error(response);
            return Err(anyhow::anyhow!("OpenRouter answered {status}: {message}")
                .context(DecisionEngineUnavailable));
        }
        let listing: ModelsResponse = response
            .json()
            .context("OpenRouter's model list didn't answer as its API does")?;
        Ok(DecisionServer {
            models: listing
                .data
                .into_iter()
                .map(|model| DecisionModel {
                    display_name: model.name.unwrap_or_else(|| model.id.clone()),
                    name: model.id,
                    context_window: model.context_length,
                })
                .collect(),
        })
    }

    fn decide(&self, request: &DecisionRequest) -> anyhow::Result<DecisionReply> {
        let config = self.configured()?;
        let client = self.client()?;
        let response = client
            .post(format!("{}/decisions", config.base_url()))
            .timeout(self.call_timeout)
            .bearer_auth(config.api_key.as_str())
            .json(&Self::decision_body(request))
            .send()
            .map_err(Self::send_error)?;
        let status = response.status();
        if !status.is_success() {
            let message = Self::api_error(response);
            return Err(Self::call_error(status, &message));
        }
        let response: DecisionResponse = response
            .json()
            .context("OpenRouter's decision answer wasn't the Decisions API's")
            .map_err(|error| error.context(DecisionCallRejected))?;
        Ok(DecisionReply {
            answers: request
                .questions
                .iter()
                .map(|question| DecisionAnswer {
                    key: question.key.clone(),
                    probability: response.answers.get(&question.key).and_then(|value| {
                        serde_json::from_value::<DecisionAnswerEntry>(value.clone())
                            .ok()
                            .and_then(|entry| entry.probability())
                    }),
                })
                .collect(),
            input_tokens: response.usage.input_tokens,
            output_tokens: response.usage.output_tokens,
            cost_usd: response.usage.cost,
        })
    }
}

/// Whether the body names an account credit or spend-limit problem, which
/// waiting or the user fixes, unlike a rate limit.
fn budget_exhausted(message: &str) -> bool {
    let message = message.to_lowercase();
    message.contains("credit") || message.contains("spend limit") || message.contains("spend_limit")
}

/// The decision state as the API reads it.
fn state_text(state: &DecisionState) -> String {
    let chapters = state
        .chapters
        .iter()
        .map(VideoChapter::listed)
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "Title: {}\nChannel: {}\nDuration: {} minutes\nChapters:\n{}\n{}",
        state.title,
        state.channel,
        state.minutes,
        if chapters.is_empty() {
            "(none)"
        } else {
            &chapters
        },
        state.subject.state_text(),
    )
}

#[derive(Serialize)]
struct DecisionBody<'a> {
    model: &'a str,
    state: String,
    questions: BTreeMap<&'a str, WireQuestion<'a>>,
}

#[derive(Serialize)]
struct WireQuestion<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    instructions: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    criteria: Option<WireCriteria<'a>>,
}

#[derive(Serialize)]
struct WireCriteria<'a> {
    #[serde(rename = "true")]
    belongs: &'a str,
    #[serde(rename = "false")]
    does_not_belong: &'a str,
}

impl<'a> From<&'a DecisionCriteria> for WireCriteria<'a> {
    fn from(criteria: &'a DecisionCriteria) -> Self {
        Self {
            belongs: &criteria.belongs,
            does_not_belong: &criteria.does_not_belong,
        }
    }
}

#[derive(Deserialize)]
struct ModelsResponse {
    data: Vec<ListedModel>,
}

#[derive(Deserialize)]
struct ListedModel {
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    context_length: Option<u32>,
}

#[derive(Deserialize)]
struct DecisionResponse {
    /// Decoded entry by entry: one odd answer must not discard the others.
    answers: BTreeMap<String, serde_json::Value>,
    #[serde(default)]
    usage: Usage,
}

#[derive(Deserialize)]
#[serde(tag = "type")]
enum DecisionAnswerEntry {
    #[serde(rename = "noul")]
    Noul { noul: f64 },
    #[serde(other)]
    Other,
}

impl DecisionAnswerEntry {
    fn probability(&self) -> Option<f64> {
        match self {
            Self::Noul { noul } => (0.0..=1.0).contains(noul).then_some(*noul),
            Self::Other => None,
        }
    }
}

#[derive(Deserialize, Default)]
struct Usage {
    #[serde(default)]
    input_tokens: u32,
    #[serde(default)]
    output_tokens: u32,
    #[serde(default)]
    cost: Option<f64>,
}

#[derive(Deserialize)]
struct ErrorEnvelope {
    error: ErrorBody,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ErrorBody {
    Object { message: String },
    Text(String),
}

impl ErrorBody {
    fn message(&self) -> &str {
        match self {
            Self::Object { message } => message,
            Self::Text(text) => text,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::decision_engine::{
        DecisionAnswer, DecisionCriteria, DecisionQuestion, DecisionRequest, DecisionState,
    };
    use crate::domain::video_category::CategorizationSubject;
    use crate::domain::video_summary::SummaryText;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;
    use std::time::Duration;

    fn repository(server: &mockito::Server) -> OpenRouterDecisionsRepository {
        OpenRouterDecisionsRepository::new(Some(OpenRouterConfig {
            api_url: server.url(),
            api_key: OpenRouterApiKey::new("sk-or-test".to_string()),
        }))
    }

    fn state() -> DecisionState {
        DecisionState {
            title: "Crushing the Sicilian".to_string(),
            channel: "Some Channel".to_string(),
            minutes: 30,
            chapters: vec![],
            subject: CategorizationSubject::Summary(SummaryText::new("A summary.")),
        }
    }

    fn question(key: &str, criteria: Option<DecisionCriteria>) -> DecisionQuestion {
        DecisionQuestion {
            key: key.to_string(),
            instructions: format!("The video is about {key}."),
            criteria,
        }
    }

    fn request(questions: Vec<DecisionQuestion>) -> DecisionRequest {
        DecisionRequest {
            model: "nace-ai/drex-max-v2".to_string(),
            state: state(),
            questions,
        }
    }

    fn error_body(message: &str) -> String {
        serde_json::json!({"error": {"message": message}}).to_string()
    }

    fn answers_body(answers: serde_json::Value) -> String {
        serde_json::json!({
            "answers": answers,
            "usage": {"input_tokens": 120, "output_tokens": 30, "cost": 0.0064},
        })
        .to_string()
    }

    #[test]
    fn it_should_list_decision_models_from_output_modalities_decisions() {
        let mut server = mockito::Server::new();
        let models = server
            .mock("GET", "/models?output_modalities=decisions")
            .match_header("authorization", "Bearer sk-or-test")
            .with_body(
                serde_json::json!({
                    "data": [
                        {"id": "nace-ai/drex-max-v2", "name": "Nace Drex Max v2", "context_length": 128000},
                        {"id": "perplexity/pplx-decider-flash-v1.3:free", "name": "PPLX Decider Flash", "context_length": 65536},
                    ]
                })
                .to_string(),
            )
            .create();

        let result = repository(&server).find();

        assert_eq!(
            result.map_err(|e| e.to_string()),
            Ok(DecisionServer {
                models: vec![
                    DecisionModel {
                        name: "nace-ai/drex-max-v2".to_string(),
                        display_name: "Nace Drex Max v2".to_string(),
                        context_window: Some(128000),
                    },
                    DecisionModel {
                        name: "perplexity/pplx-decider-flash-v1.3:free".to_string(),
                        display_name: "PPLX Decider Flash".to_string(),
                        context_window: Some(65536),
                    },
                ],
            })
        );
        models.assert();
    }

    #[test]
    fn it_should_list_a_model_that_lacks_a_name_or_context_length() {
        let mut server = mockito::Server::new();
        let _models = server
            .mock("GET", "/models?output_modalities=decisions")
            .with_body(
                serde_json::json!({
                    "data": [
                        {"id": "odd/model"},
                        {"id": "nace-ai/drex-max-v2", "name": "Nace Drex Max v2", "context_length": 128000},
                    ]
                })
                .to_string(),
            )
            .create();

        let result = repository(&server).find();

        assert_eq!(
            result.map_err(|e| e.to_string()),
            Ok(DecisionServer {
                models: vec![
                    DecisionModel {
                        name: "odd/model".to_string(),
                        display_name: "odd/model".to_string(),
                        context_window: None,
                    },
                    DecisionModel {
                        name: "nace-ai/drex-max-v2".to_string(),
                        display_name: "Nace Drex Max v2".to_string(),
                        context_window: Some(128000),
                    },
                ],
            })
        );
    }

    #[test]
    fn it_should_fail_the_check_on_an_answer_that_isnt_the_api() {
        let bodies = ["not json", r#"{"data": [{"name": "x"}]}"#];
        for body in bodies {
            let mut server = mockito::Server::new();
            let _models = server
                .mock("GET", "/models?output_modalities=decisions")
                .with_body(body)
                .create();

            assert!(repository(&server).find().is_err(), "body {body}");
        }
    }

    #[test]
    fn it_should_report_the_check_unavailable_without_a_key() {
        let error = OpenRouterDecisionsRepository::new(None).find().unwrap_err();

        assert!(error.is::<DecisionEngineUnavailable>());
        assert!(format!("{error:#}").contains("YARRTUBE_OPENROUTER_API_KEY isn't set"));
    }

    #[test]
    fn it_should_post_the_decision_with_model_state_and_questions() {
        let mut server = mockito::Server::new();
        let decisions = server
            .mock("POST", "/decisions")
            .match_header("authorization", "Bearer sk-or-test")
            .match_body(mockito::Matcher::Json(serde_json::json!({
                "model": "nace-ai/drex-max-v2",
                "state": "Title: Crushing the Sicilian\nChannel: Some Channel\nDuration: 30 minutes\nChapters:\n1:05 Opening\nSummary: A summary.",
                "questions": {
                    "sicilian": {
                        "type": "noul",
                        "instructions": "The video is about sicilian.",
                        "criteria": {"true": "It covers Sicilian.", "false": "It doesn't."}
                    },
                    "tech": {
                        "type": "noul",
                        "instructions": "The video is about tech."
                    }
                }
            })))
            .with_body(answers_body(serde_json::json!({
                "sicilian": {"type": "noul", "noul": 0.91},
                "tech": {"type": "noul", "noul": 0.12}
            })))
            .create();
        let request = DecisionRequest {
            model: "nace-ai/drex-max-v2".to_string(),
            state: DecisionState {
                title: "Crushing the Sicilian".to_string(),
                channel: "Some Channel".to_string(),
                minutes: 30,
                chapters: vec![VideoChapter {
                    start_seconds: 65,
                    end_seconds: 120,
                    title: "Opening".to_string(),
                }],
                subject: CategorizationSubject::Summary(SummaryText::new("A summary.")),
            },
            questions: vec![
                question(
                    "sicilian",
                    Some(DecisionCriteria {
                        belongs: "It covers Sicilian.".to_string(),
                        does_not_belong: "It doesn't.".to_string(),
                    }),
                ),
                question("tech", None),
            ],
        };

        let result = repository(&server).decide(&request);

        assert_eq!(result.map(|_| ()).map_err(|e| e.to_string()), Ok(()));
        decisions.assert();
    }

    #[test]
    fn it_should_read_the_noul_probabilities_and_usage() {
        let mut server = mockito::Server::new();
        let _decisions = server
            .mock("POST", "/decisions")
            .with_body(answers_body(serde_json::json!({
                "sicilian": {"type": "noul", "noul": 0.98, "confidence": 0.9},
                "tech": {"type": "refusal"},
                "other": {"type": "bool", "noul": 0.4}
            })))
            .create();
        let request = request(vec![
            question("sicilian", None),
            question("tech", None),
            question("missing", None),
            question("other", None),
        ]);

        let reply = repository(&server).decide(&request).unwrap();

        assert_eq!(
            reply,
            DecisionReply {
                answers: vec![
                    DecisionAnswer {
                        key: "sicilian".to_string(),
                        probability: Some(0.98)
                    },
                    DecisionAnswer {
                        key: "tech".to_string(),
                        probability: None
                    },
                    DecisionAnswer {
                        key: "missing".to_string(),
                        probability: None
                    },
                    DecisionAnswer {
                        key: "other".to_string(),
                        probability: None
                    },
                ],
                input_tokens: 120,
                output_tokens: 30,
                cost_usd: Some(0.0064),
            }
        );
    }

    #[test]
    fn it_should_keep_the_good_answers_when_one_entry_is_malformed() {
        let mut server = mockito::Server::new();
        let _decisions = server
            .mock("POST", "/decisions")
            .with_body(answers_body(serde_json::json!({
                "sicilian": {"type": "noul", "noul": 0.98},
                "tech": {"type": "noul", "noul": "high"}
            })))
            .create();
        let request = request(vec![question("sicilian", None), question("tech", None)]);

        let reply = repository(&server).decide(&request).unwrap();

        assert_eq!(
            reply.answers,
            vec![
                DecisionAnswer {
                    key: "sicilian".to_string(),
                    probability: Some(0.98)
                },
                DecisionAnswer {
                    key: "tech".to_string(),
                    probability: None
                },
            ]
        );
    }

    #[test]
    fn it_should_report_a_rejected_key_unknown_model_or_no_credit_as_unavailable() {
        let cases = [
            (401, "Invalid API key"),
            (403, "Forbidden"),
            (404, "Unknown model"),
            (402, "Payment required"),
            (400, "Insufficient credits"),
            (429, "Monthly spend limit reached"),
        ];
        for (status, message) in cases {
            let mut server = mockito::Server::new();
            let _decisions = server
                .mock("POST", "/decisions")
                .with_status(status)
                .with_body(error_body(message))
                .create();

            let error = repository(&server)
                .decide(&request(vec![question("tech", None)]))
                .unwrap_err();

            assert!(
                error.is::<DecisionEngineUnavailable>(),
                "{status}: {error:#}"
            );
        }
    }

    #[test]
    fn it_should_report_a_capability_bad_request_as_rejected() {
        let mut server = mockito::Server::new();
        let _decisions = server
            .mock("POST", "/decisions")
            .with_status(400)
            .with_body(error_body(
                "Invalid question type: noul is not supported by this model",
            ))
            .create();

        let error = repository(&server)
            .decide(&request(vec![question("tech", None)]))
            .unwrap_err();

        assert!(error.is::<DecisionCallRejected>(), "{error:#}");
    }

    #[test]
    fn it_should_report_another_bad_request_as_rejected() {
        let mut server = mockito::Server::new();
        let _decisions = server
            .mock("POST", "/decisions")
            .with_status(400)
            .with_body(error_body("instructions must not be empty"))
            .create();

        let error = repository(&server)
            .decide(&request(vec![question("tech", None)]))
            .unwrap_err();

        assert!(error.is::<DecisionCallRejected>(), "{error:#}");
    }

    #[test]
    fn it_should_report_a_timeout_or_dropped_request_as_rejected() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                thread::sleep(Duration::from_millis(500));
                drop(stream);
            }
        });
        let repo = OpenRouterDecisionsRepository::new(Some(OpenRouterConfig {
            api_url: format!("http://{addr}"),
            api_key: OpenRouterApiKey::new("sk-or-test".to_string()),
        }))
        .with_call_timeout(Duration::from_millis(100));
        let error = repo
            .decide(&request(vec![question("tech", None)]))
            .unwrap_err();
        handle.join().unwrap();
        assert!(error.is::<DecisionCallRejected>(), "timeout: {error:#}");

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            if let Ok((stream, _)) = listener.accept() {
                drop(stream);
            }
        });
        let repo = OpenRouterDecisionsRepository::new(Some(OpenRouterConfig {
            api_url: format!("http://{addr}"),
            api_key: OpenRouterApiKey::new("sk-or-test".to_string()),
        }));
        let error = repo
            .decide(&request(vec![question("tech", None)]))
            .unwrap_err();
        handle.join().unwrap();
        assert!(error.is::<DecisionCallRejected>(), "dropped: {error:#}");
    }

    #[test]
    fn it_should_classify_a_status_even_when_the_error_body_is_unreadable() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut request = [0u8; 4096];
                let _ = stream.read(&mut request);
                let _ = stream.write_all(
                    b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 100\r\nConnection: close\r\n\r\n{\"error\":{\"message\":\"bad",
                );
            }
        });
        let repo = OpenRouterDecisionsRepository::new(Some(OpenRouterConfig {
            api_url: format!("http://{addr}"),
            api_key: OpenRouterApiKey::new("sk-or-test".to_string()),
        }));

        let error = repo
            .decide(&request(vec![question("tech", None)]))
            .unwrap_err();

        handle.join().unwrap();
        assert!(error.is::<DecisionEngineUnavailable>(), "{error:#}");
    }

    #[test]
    fn it_should_report_an_answer_that_isnt_the_decisions_api_as_rejected() {
        for body in ["not json", r#"{"usage": {"input_tokens": 1}}"#] {
            let mut server = mockito::Server::new();
            let _decisions = server.mock("POST", "/decisions").with_body(body).create();

            let error = repository(&server)
                .decide(&request(vec![question("tech", None)]))
                .unwrap_err();

            assert!(error.is::<DecisionCallRejected>(), "{body}: {error:#}");
        }
    }

    #[test]
    fn it_should_report_a_rate_limit_or_server_error_as_a_server_fault() {
        for (status, message) in [
            (429, "Rate limit exceeded"),
            (500, "Internal error"),
            (503, "Unavailable"),
        ] {
            let mut server = mockito::Server::new();
            let _decisions = server
                .mock("POST", "/decisions")
                .with_status(status)
                .with_body(error_body(message))
                .create();

            let error = repository(&server)
                .decide(&request(vec![question("tech", None)]))
                .unwrap_err();

            assert!(!error.is::<DecisionEngineUnavailable>());
            assert!(!error.is::<DecisionCallRejected>());
            assert!(
                error
                    .to_string()
                    .contains(&format!("OpenRouter answered {status}"))
            );
        }
    }

    #[test]
    fn it_should_report_a_connect_error_as_unavailable() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);
        let repo = OpenRouterDecisionsRepository::new(Some(OpenRouterConfig {
            api_url: format!("http://{addr}"),
            api_key: OpenRouterApiKey::new("sk-or-test".to_string()),
        }));

        let error = repo
            .decide(&request(vec![question("tech", None)]))
            .unwrap_err();

        assert!(error.is::<DecisionEngineUnavailable>(), "{error:#}");
    }

    #[test]
    fn it_should_never_print_the_api_key() {
        let secret = "sk-or-secret-123";
        let config = OpenRouterConfig {
            api_url: "https://openrouter.ai/api/v1".to_string(),
            api_key: OpenRouterApiKey::new(secret.to_string()),
        };
        assert!(!format!("{config:?}").contains(secret));
        assert!(!format!("{:?}", config.api_key).contains(secret));

        let mut server = mockito::Server::new();
        let _decisions = server
            .mock("POST", "/decisions")
            .with_status(401)
            .with_body(error_body("Invalid API key"))
            .create();
        let repo = OpenRouterDecisionsRepository::new(Some(OpenRouterConfig {
            api_url: server.url(),
            api_key: OpenRouterApiKey::new(secret.to_string()),
        }));
        let error = repo
            .decide(&request(vec![question("tech", None)]))
            .unwrap_err();
        assert!(!format!("{error:#}").contains(secret));
        assert!(!error.to_string().contains(secret));

        let repo = OpenRouterDecisionsRepository::new(None);
        let error = repo.find().unwrap_err();
        assert!(!format!("{error:#}").contains(secret));
    }
}

#[cfg(test)]
mod openrouter_contract_tests {
    use super::*;
    use crate::domain::decision_engine::{DecisionQuestion, DecisionRequest, DecisionState};
    use crate::domain::video_category::CategorizationSubject;
    use crate::domain::video_summary::SummaryText;

    #[test]
    #[ignore = "real OpenRouter: run scripts/run-tests.sh --contract"]
    fn it_should_list_decision_models_and_answer_on_the_real_api() {
        let repository = OpenRouterDecisionsRepository::new(Some(OpenRouterConfig {
            api_url: std::env::var("YARRTUBE_OPENROUTER_API_URL")
                .unwrap_or_else(|_| DEFAULT_OPENROUTER_API_URL.to_string()),
            api_key: OpenRouterApiKey::new(
                std::env::var("YARRTUBE_OPENROUTER_API_KEY")
                    .expect("YARRTUBE_OPENROUTER_API_KEY must be set"),
            ),
        }));

        let models = repository.find().unwrap().models;
        assert!(!models.is_empty());
        let model = models
            .iter()
            .find(|model| model.name == "nace-ai/drex-max-v2")
            .or_else(|| models.first())
            .unwrap()
            .name
            .clone();
        let reply = repository
            .decide(&DecisionRequest {
                model,
                state: DecisionState {
                    title: "A clear sky".to_string(),
                    channel: "Contract test".to_string(),
                    minutes: 1,
                    chapters: vec![],
                    subject: CategorizationSubject::Summary(SummaryText::new(
                        "The sky is blue on a clear day.",
                    )),
                },
                questions: vec![DecisionQuestion {
                    key: "sky".to_string(),
                    instructions: "The video says the sky is blue.".to_string(),
                    criteria: None,
                }],
            })
            .unwrap();

        assert_eq!(reply.answers.len(), 1);
        assert!(matches!(reply.answers[0].probability, Some(p) if (0.0..=1.0).contains(&p)));
        assert!(reply.input_tokens > 0);
    }
}
