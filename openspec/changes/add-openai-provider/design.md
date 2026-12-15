# Design

## Review

- Effort is sent as `reasoning_effort`, reusing `Effort`, not a provider-specific type: oddin-llm (LiteLLM over SGLang) takes `low`/`medium`/`high`, and OpenRouter lists it as a supported parameter.
- The base URL includes `/v1` (`YARRTUBE_OPENAI_API_URL=https://openrouter.ai/api/v1`), not a host the adapter appends `/v1` to: OpenRouter's base is `/api/v1`.
- The key is optional, not required: local servers (LM Studio, llama.cpp) take none. Availability follows the URL.
- No default model, not `deepseek-v4.1-flash`: ids depend on the server. AI on with `openai` needs a model per feature that's on.
- Strict `json_schema` only, no prompt-only fallback: a server that rejects it gets a rejected call (asked on sergigp/yarrtube#230).
- `ProviderAvailability { anthropic, openai }` replaces the `anthropic_available: bool` threaded through the services; the HTTP field `anthropic_available` stays.
- New/changed public types: `LlmConnection::OpenAi`, `AiProvider::OpenAi`, `OpenAiSettings`, `ProviderAvailability`, `OpenAiConfig`, `OpenAiApiKey`, `OpenAiLlmServerRepository`, `ReadLlmServerError::NotConfigured(LlmConnection)`.
- SQLite schema: none (preferences are a JSON document).
- Out of scope: streaming, tool calls, OpenAI's Responses API, a prompt-only schema fallback, decision models (sergigp/yarrtube#231).
- Risk: servers disagree on error shapes; the mapping keys on HTTP status first and only reads `error.metadata.error_type` / the message for the context-length case.
- Context window: an unlisted window uses the same 131072 cap as Anthropic (`ContextLength::of_window(None)`), not a smaller fallback; a model with a shorter window refuses an oversized call as too long, and the summarizer retries once with a smaller input.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

```mermaid
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900

  class LlmServerRepository {
    <<port>>
    find(connection) LlmServer
    chat(connection, chat) LlmReply
  }
  class RoutingLlmServerRepository
  class OpenAiLlmServerRepository
  class OpenAiConfig
  class LlmConnection {
    <<enum>>
    Ollama(OllamaUrl)
    Anthropic
    OpenAi
  }
  class AiProvider {
    <<enum>>
    Ollama
    Anthropic
    OpenAi
  }
  class OpenAiSettings
  class ProviderAvailability
  class Preferences
  class VideoSummarizer
  class VideoCategorizer
  class VideoTagger

  LlmServerRepository <|.. RoutingLlmServerRepository
  RoutingLlmServerRepository o-- OpenAiLlmServerRepository : Option
  OpenAiLlmServerRepository --> OpenAiConfig
  LlmServerRepository ..> LlmConnection
  Preferences --> AiProvider
  Preferences --> OpenAiSettings
  Preferences ..> ProviderAvailability : apply()
  VideoSummarizer --> LlmServerRepository
  VideoCategorizer --> LlmServerRepository
  VideoTagger --> LlmServerRepository

  class RoutingLlmServerRepository:::changed
  class OpenAiLlmServerRepository:::new
  class OpenAiConfig:::new
  class LlmConnection:::changed
  class AiProvider:::changed
  class OpenAiSettings:::new
  class ProviderAvailability:::new
  class Preferences:::changed
  class VideoSummarizer:::changed
  class VideoCategorizer:::changed
  class VideoTagger:::changed
```

```mermaid
sequenceDiagram
  participant T as summarize/categorize/tag task
  participant S as VideoSummarizer / VideoCategorizer / VideoTagger
  participant R as RoutingLlmServerRepository
  participant O as OpenAiLlmServerRepository
  participant API as OpenAI-compatible server
  T->>S: run(video)
  S->>S: preferences.connection() = OpenAi; model saved? else RetryAt(+6h)
  S->>R: find(&OpenAi)
  R->>O: find()
  O->>API: GET {url}/models
  alt no URL / connect / 401-404
    S-->>T: RetryAt(now + 6h), no attempt spent
  else model not listed
    S-->>T: RetryAt(now + 6h)
  else listed
    S->>R: chat(&OpenAi, LlmChat{model, effort, max_output_tokens, format})
    R->>O: chat(chat)
    O->>API: POST {url}/chat/completions
    alt 401/402/403/404 / connect
      S-->>T: RetryAt(now + 6h)
    else 408/429/5xx / error in 200
      S-->>T: failed attempt (server fault)
    else length / refusal / 400
      S-->>T: failed attempt (rejected call)
    else stop
      S->>S: store summary / verdicts / tags
    end
  end
```

```mermaid
sequenceDiagram
  participant H as get_openai
  participant LS as LlmServerSearcher
  participant R as RoutingLlmServerRepository
  H->>LS: get(LlmConnection::OpenAi)
  alt openai not available
    LS-->>H: Err(NotConfigured(OpenAi)) -> 404
  else
    LS->>R: find(&OpenAi)
    alt Err
      LS-->>H: Unreachable -> 502
    else
      LS-->>H: LlmServer sorted by name -> 200 OpenAiResponse
    end
  end
```

## Types & Signatures

```rust
// src/domain/llm_server/llm_connection.rs
pub enum LlmConnection { Ollama(OllamaUrl), Anthropic, OpenAi }
// missing_model: "<model> isn't listed by the OpenAI-compatible server"
```

```rust
// src/domain/llm_server/errors.rs
pub enum ReadLlmServerError {
    /// 404: "Anthropic isn't configured: set YARRTUBE_ANTHROPIC_API_KEY" /
    /// "The OpenAI-compatible server isn't configured: set YARRTUBE_OPENAI_API_URL"
    NotConfigured(LlmConnection),
    /// 502: "... / Could not reach the OpenAI-compatible server: <reason>"
    Unreachable { connection: LlmConnection, source: anyhow::Error },
}
```

```rust
// src/domain/preferences/ai_provider.rs
pub enum AiProvider { #[default] Ollama, Anthropic, OpenAi }
// new("openai"); error: `AI provider must be "ollama", "anthropic" or "openai" (got "<value>")`
```

```rust
// src/domain/preferences/openai_settings.rs
/// How each AI feature calls the OpenAI-compatible server. No default model:
/// ids depend on the server. The prompts are shared with Ollama.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpenAiSettings {
    pub summaries_model: Option<SummaryModel>,
    pub summaries_effort: Effort,
    pub categorization_model: Option<CategorizationModel>,
    pub categorization_effort: Effort,
    pub tagging_model: Option<TaggingModel>,
    pub tagging_effort: Effort,
}
```

```rust
// src/domain/preferences/provider_availability.rs
/// Which providers the environment configures: an Anthropic key, an
/// OpenAI-compatible URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProviderAvailability { pub anthropic: bool, pub openai: bool }
```

```rust
// src/domain/preferences/preferences.rs
pub struct Preferences { /* ..existing.. */ pub openai: OpenAiSettings }
impl Preferences {
    /// OpenAi -> Some(LlmConnection::OpenAi)
    pub fn connection(&self) -> Option<LlmConnection>;
    /// Also rejects `openai` without a URL, and AI on `openai` with a feature
    /// that's on but has no model ("Pick an OpenAI-compatible model for <feature>").
    pub fn apply(self, change: PreferencesChange, available: ProviderAvailability)
        -> Result<Self, ValidationError>;
    // changes_summaries / changes_categorization / changes_tagging compare `openai` too
}

// src/domain/preferences/preferences_change.rs: + openai_{summaries,categorization,tagging}_model: Option<_> (a saved model can't be unset),
//                                                 + openai_{summaries,categorization,tagging}_effort: Option<Effort>
// src/domain/preferences/resolved_preferences.rs: `anthropic_available: bool` -> `available: ProviderAvailability`
// PreferencesUpdater::new, PreferencesSearcher::new, LlmServerSearcher::new: `anthropic_available: bool` -> `ProviderAvailability`
```

```rust
// src/domain/services/video_summarizer.rs (private)
const HOSTED_SUMMARY_MAX_OUTPUT_TOKENS: u32 = 16_000;
impl SummaryCall { fn openai(model: &SummaryModel, settings: &OpenAiSettings, listed: &LlmModel) -> Self; }

// src/domain/video_category/categorization_call.rs
impl CategorizationCall {
    pub fn openai(model: impl Into<String>, settings: &OpenAiSettings,
                  prompt: CategorizationPrompt, listed: &LlmModel) -> Self;
}

// src/domain/video_tags/tagging_call.rs
impl TaggingCall { pub fn openai(model: &TaggingModel, settings: &OpenAiSettings) -> Self; }

// src/domain/preferences/context_length.rs
// ContextLength::of_window(None) stays MAX for both Anthropic and OpenAI;
// OpenAI calls pass `listed.context_window`.
```

```rust
// src/infrastructure/repositories/openai_llm_server_repository.rs
#[derive(Clone, Debug)]
pub struct OpenAiConfig {
    /// Base URL with `/v1`, trailing slash trimmed.
    pub api_url: String,
    pub api_key: Option<OpenAiApiKey>,
}
/// Never printed: `Debug` shows `OpenAiApiKey(***)`.
#[derive(Clone)]
pub struct OpenAiApiKey(String);

/// An OpenAI-compatible server: `GET /models`, `POST /chat/completions`.
pub struct OpenAiLlmServerRepository { config: OpenAiConfig, check_timeout: Duration }
impl OpenAiLlmServerRepository {
    pub fn new(config: OpenAiConfig) -> Self;
    pub fn find(&self) -> anyhow::Result<LlmServer>;
    /// Tagged `LlmServerUnreachable`: connect, 401, 402, 403, 404.
    /// Plain errors: 408, 429, 5xx, `error` in a 200.
    /// `LlmReply::refused*`: other 4xx (413 and exceeded context as too long),
    /// refusal, content_filter, empty content.
    pub fn chat(&self, chat: &LlmChat) -> anyhow::Result<LlmReply>;
    fn completion_body(chat: &LlmChat) -> serde_json::Value;
}

// src/infrastructure/repositories/llm_server_repository.rs
impl RoutingLlmServerRepository {
    pub fn new(ollama: OllamaLlmServerRepository,
               anthropic: Option<AnthropicLlmServerRepository>,
               openai: Option<OpenAiLlmServerRepository>) -> Self;
}

// src/infrastructure/infrastructure_container.rs
pub struct InfrastructureSettings { /* .. */ pub openai: Option<OpenAiConfig> }
pub struct InfrastructureContainer { /* .. */ pub available: ProviderAvailability }

// src/serve.rs
/// `YARRTUBE_OPENAI_API_URL` (non-empty) plus optional `YARRTUBE_OPENAI_API_KEY`.
fn openai_config() -> anyhow::Result<Option<OpenAiConfig>>;
```

```rust
// src/application/http/llm/mod.rs
pub async fn get_openai(State(s): State<LlmServerSearcher>)
    -> Result<Json<OpenAiResponse>, ApiError>; // GET /api/llm/openai
// src/application/http/llm/dto.rs
pub struct OpenAiResponse { pub models: Vec<OpenAiModelResponse> }
pub struct OpenAiModelResponse { pub name: String, pub context_window: Option<u32> }
// src/application/http/preferences/dto.rs: + openai_available (response only),
//   openai_{summaries,categorization,tagging}_model: string | null, openai_*_effort
```

```ts
// web/src/api/types.ts
export type AiProvider = 'ollama' | 'anthropic' | 'openai'
export interface Preferences { /* .. */ openai_available: boolean
  openai_summaries_model: string | null; openai_summaries_effort: Effort
  openai_categorization_model: string | null; openai_categorization_effort: Effort
  openai_tagging_model: string | null; openai_tagging_effort: Effort }
export interface OpenAiModel { name: string; context_window: number | null }
export interface OpenAiServer { models: OpenAiModel[] }
// web/src/api/client.ts, queries.ts: getOpenAi(); useOpenAi(enabled); useCheckOpenAi()
// web/src/test/helpers.tsx: anOpenAiServer(), anOpenAiModel(); aPreferences gains the fields
```

## Call Stack

1. **Check.** `GET /api/llm/openai` → `llm::get_openai` → `LlmServerSearcher::get(OpenAi)`: without `available.openai` → `NotConfigured(OpenAi)` → 404; else `RoutingLlmServerRepository::find(&OpenAi)` → `OpenAiLlmServerRepository::find()` → `GET {api_url}/models` (bearer when a key is set, 5 s) → `LlmServer { version: None, models: [{ name: id, context_window: max_input_tokens.or(context_length) }] }` sorted by name → `OpenAiResponse`.
2. **Summary.** `VideoSummarizer::prepare` → `connection()` = `OpenAi` → `summary_call`: `preferences.openai.summaries_model` `None` → `Skip::Unavailable` (+6 h); else `check_server` → `SummaryCall::openai(model, &preferences.openai, &listed)` (context `of_window(listed.context_window)`, 16000 out, effort) → `chat(&OpenAi, LlmChat{..})` → `POST {api_url}/chat/completions` `{model, messages:[system,user], max_completion_tokens, reasoning_effort, stream:false}`.
3. **Categorization.** `VideoCategorizer::prepare` → `unchecked_call` / `checked` gain an `OpenAi` arm → `CategorizationCall::openai(..)`, `thinking = false` → `CategorizationQuestion::chat(&call, false)` → body adds `response_format: {type: json_schema, json_schema: {name: "answer", strict: true, schema: closed(schema)}}`.
4. **Tagging.** `VideoTagger::call` gains `OpenAi` → `TaggingCall::openai(..)`; no model saved → `Skip::Unavailable`.
5. **Reply mapping.** 200: `error` present (top-level or in the choice, or `finish_reason` `error`) → plain error; `choices[0].finish_reason` `length` → `stopped_at_limit`; `content_filter` / `message.refusal` / empty content → `refused`; else answer with `usage.prompt_tokens` / `completion_tokens`, thinking from `reasoning_content` or `reasoning`. Non-200: 401/402/403/404 → tagged `LlmServerUnreachable`; 408/429/5xx → plain error; 413 → `refused_as_too_long`; other 4xx → `refused` (`refused_as_too_long` when the body says the context length is exceeded).
6. **Save.** `PATCH /api/preferences` → `PreferencesChange` → `PreferencesUpdater::update` → `stored.apply(change, available)`: rejects `openai` without a URL, then a missing model for an on feature while AI is on with `openai`; existing resets run on `changes_*`.
7. **Startup.** `serve` → `openai_config()` → `InfrastructureSettings.openai` → `RoutingLlmServerRepository::new(.., openai.map(OpenAiLlmServerRepository::new))`, `available = ProviderAvailability { anthropic: anthropic.is_some(), openai: openai.is_some() }` → `LlmServerSearcher`, `PreferencesSearcher`, `PreferencesUpdater`.

## Test Plan

### 1. Behaviour tests

HTTP `application/http/llm/tests.rs`:
1. `it_should_list_openai_models_sorted_by_name`: 200, `deepseek-v4.1-flash` (163840) before `glm-5.3-flash` (1048576).
2. `it_should_answer_404_when_openai_isnt_configured`: `The OpenAI-compatible server isn't configured: set YARRTUBE_OPENAI_API_URL`.
3. `it_should_answer_502_when_openai_cant_be_reached`: message starts `Could not reach the OpenAI-compatible server: `.

HTTP `application/http/preferences/tests.rs`:

4. `it_should_read_the_openai_defaults_and_availability`: three models `null`, efforts `low`, `openai_available` reflects the URL.
5. `it_should_save_the_openai_provider_and_settings`: saved and returned; Ollama and Anthropic settings unchanged.
6. `it_should_reject_the_openai_provider_without_a_url`: 400 `Set YARRTUBE_OPENAI_API_URL to use an OpenAI-compatible server`, nothing saved.
7. `it_should_reject_ai_on_openai_without_a_model_for_an_enabled_feature`: 400 `Pick an OpenAI-compatible model for tagging`.
8. `it_should_accept_ai_on_openai_when_disabled_features_have_no_model`: 200.
9. `it_should_reject_an_unknown_provider_naming_openai`: 400 `AI provider must be "ollama", "anthropic" or "openai" (got "gemini")`.
10. `it_should_ignore_a_sent_openai_available`.
11. `it_should_reset_failed_summaries_when_the_openai_summaries_model_changes`.
12. `it_should_reset_failed_verdicts_when_the_openai_categorization_effort_changes`.
13. `it_should_reset_failed_taggings_when_the_openai_tagging_model_changes`.

Task `application/tasks/summarize_video_task/tests.rs`:

14. `it_should_summarize_with_the_openai_model_and_effort`: chat to `OpenAi` with the model, effort `low`, 16000 max output; summary stored with the model id.
15. `it_should_budget_from_the_capped_openai_context`: a 163840 window budgets from 131072.
16. `it_should_budget_from_the_cap_when_openai_lists_no_window`: no window budgets from 131072, as Anthropic does.
17. `it_should_wait_when_no_openai_summaries_model_is_saved`: no call, status and attempts unchanged, +6 h.
18. `it_should_wait_when_the_openai_model_isnt_listed`.
19. `it_should_wait_when_openai_is_unavailable_during_a_call`.

Task `application/tasks/categorize_video_task/tests.rs`:

20. `it_should_categorize_with_the_openai_model_effort_and_schema`: 12285 max output for 9 categories.
21. `it_should_fall_back_per_category_without_dropping_thinking_on_openai`.
22. `it_should_wait_when_openai_is_unavailable_for_categorization`.

Task `application/tasks/tag_video_task/tests.rs`:

23. `it_should_tag_with_the_openai_model_and_effort`.
24. `it_should_wait_when_no_openai_tagging_model_is_saved`.

Web `web/src/components/AiSettingsView.test.tsx`:

25. `it offers OpenAI-compatible only when a URL is set`.
26. `it saves ai_provider and the picked models when switching to OpenAI-compatible`.
27. `it lists OpenAI-compatible models with a Pick a model placeholder and marks a retired one (not available)`.
28. `it shows "Connected to the OpenAI-compatible server, <n> models" after testing the connection`.
29. `it saves only the changed OpenAI-compatible effort`.
30. `it says the URL isn't set when OpenAI-compatible is saved without one`.

### 2. Infrastructure tests

`OpenAiLlmServerRepository` (mockito):
1. `it_should_send_the_key_as_a_bearer_token`.
2. `it_should_send_no_authorization_without_a_key`.
3. `it_should_post_the_model_messages_max_tokens_and_reasoning_effort`.
4. `it_should_send_the_schema_as_a_strict_json_schema_response_format`: `additionalProperties: false` on every object.
5. `it_should_send_no_temperature`.
6. `it_should_read_the_content_reasoning_and_usage`.
7. `it_should_report_a_length_finish_as_stopped_at_the_limit`.
8. `it_should_report_a_refusal_or_content_filter_as_refused`.
9. `it_should_report_an_empty_answer_as_refused`.
10. `it_should_report_context_length_exceeded_as_refused_as_too_long`.
11. `it_should_report_another_bad_request_as_refused`.
12. `it_should_report_a_rejected_key_or_spent_credit_as_unreachable`: 401, 402, 403.
13. `it_should_report_an_unknown_model_as_unreachable`: 404.
14. `it_should_report_a_connect_error_as_unreachable`.
15. `it_should_fail_on_rate_limits_and_server_errors_as_a_server_fault`: 408, 429, 500, 502, 503.
16. `it_should_fail_on_an_error_in_a_200_as_a_server_fault`.
17. `it_should_list_models_with_their_context_windows`: `max_input_tokens`, `context_length`, neither.
18. `it_should_fail_the_check_on_an_answer_that_isnt_a_model_list`.
19. `it_should_never_print_the_api_key`.
20. `it_should_list_models_and_answer_on_a_real_server`: contract test, `#[ignore]`, needs `YARRTUBE_OPENAI_API_URL` and `YARRTUBE_OPENAI_CONTRACT_MODEL`.

`RoutingLlmServerRepository`:

21. `it_should_route_an_openai_connection_to_openai`.
22. `it_should_report_openai_without_a_url_as_unreachable`.

`SqlitePreferencesRepository`:

23. `it_should_round_trip_the_openai_settings`.
24. `it_should_read_preferences_without_openai_keys_as_their_defaults`.

`serve.rs` config:

25. `it_should_have_no_openai_config_without_a_url`.
26. `it_should_trim_a_trailing_slash_and_keep_an_empty_key_as_none`.
