## Review

- Categorization engine is a separate `categorization_engine` preference ("chat" default), not a third `ai_provider`: summaries and tagging stay on the chat provider; only categorization switches to decision models.
- Decisions sit behind one `DecisionRepository` port with an `OpenRouterDecisionsRepository` adapter now; a second backend (Radius, already measured in `evals/categories/decisions.md`) is one new adapter file plus a provider preference. Open question: confirm OpenRouter only (upstream-friendly) or both with a `decisions_provider` preference like `ai_provider`; recommended both (same port, two thin adapters, `YARRTUBE_OPENROUTER_API_KEY` / `YARRTUBE_RADIUS_API_KEY`).
- One `POST /api/v1/decisions` per video, one `noul` question per pending category. Prompt mapping follows the eval: shared rules from the saved categorization prompt + category description in `instructions`, the prompt's `Belongs:` / `Does not belong:` lines as `criteria` (whole prompt in `instructions`, no criteria, when those lines are absent).
- Verdict from probability ≥ threshold (default 0.55 from the eval): `yes`/`no`, probability stored as the verdict's `reason` (two-decimal text, compared unrounded) — no new column, not a reason sentence. Refused/missing question is asked alone in one more request, like an unusable chat answer; there is no retry without thinking.
- Model list is live from `GET /api/v1/models?output_modalities=decisions` via `GET /api/llm/openrouter`, mirroring Anthropic's 404/502 and `(not available)` handling, not a free-text field or bundled list.
- No key, removed key, unknown/unlisted model or unreachable OpenRouter waits 6 h without spending an attempt, with no fallback to chat; saving `decisions` without a key is rejected, like Anthropic.
- New types: `CategorizationEngine`, `OpenRouterSettings`, `Threshold`, `DecisionModel`, `DecisionServer`, `DecisionRequest`, `DecisionState`, `DecisionQuestion`, `DecisionCriteria`, `DecisionReply`, `DecisionAnswer`, `DecisionRepository`, `DecisionModelSearcher`, `DecisionEngineUnavailable`, `DecisionCallRejected`, `ReadDecisionServerError`. Changed: `Preferences`, `PreferencesChange`, `ResolvedPreferences`, `PreferencesUpdater`/`Searcher`, `CategorizationModel`, `CategorizationCall`, `CategorizationQuestion`, `VideoCategorizer`, `InfrastructureSettings`/`Container`, `serve.rs`, preferences/llm DTOs, AI page.
- Storage: none (preferences JSON gains keys; verdict `reason` holds the probability). Out of scope: Radius adapter, chat provider changes, category prompt tuning, per-category thresholds.
- Assumptions: decision call timeout 60 s (model check 5 s); 400/429 bodies naming credit or spend limit count as unavailable; non-ASCII-only category names slug to `category` then `_2`; OpenRouter base URL `https://openrouter.ai/api/v1`.
- Risks: OpenRouter model IDs change upstream; jev is near-deterministic but one borderline video (Coding tutorials) flipped 0.49↔0.59 between runs; calls bill the user's key (about $0.0064 per 58 videos).
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Decision settings and the categorization types they feed
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900

  class Preferences
  class CategorizationEngine {
    <<enum>>
    Chat
    Decisions
  }
  class OpenRouterSettings
  class Threshold
  class CategorizationCall
  class CategorizationQuestion
  class DecisionRequest
  class DecisionState
  class DecisionQuestion
  class DecisionCriteria
  class DecisionReply
  class DecisionAnswer

  Preferences *-- CategorizationEngine
  Preferences *-- OpenRouterSettings
  OpenRouterSettings *-- Threshold
  CategorizationCall --> OpenRouterSettings : decisions()
  CategorizationQuestion --> DecisionRequest : decision_request()
  DecisionRequest *-- DecisionState
  DecisionRequest *-- DecisionQuestion
  DecisionQuestion *-- DecisionCriteria

  class Preferences:::changed
  class CategorizationEngine:::new
  class OpenRouterSettings:::new
  class Threshold:::new
  class CategorizationCall:::changed
  class CategorizationQuestion:::changed
  class DecisionRequest:::new
  class DecisionState:::new
  class DecisionQuestion:::new
  class DecisionCriteria:::new
  class DecisionReply:::new
  class DecisionAnswer:::new
```

```mermaid
---
title: The decision engine port, its adapter and the services that read it
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900

  class DecisionRepository {
    <<port>>
    find() DecisionServer
    decide(request) DecisionReply
  }
  class OpenRouterDecisionsRepository
  class OpenRouterConfig
  class OpenRouterApiKey
  class DecisionModel
  class DecisionServer
  class DecisionModelSearcher
  class DecisionModelSearcherApi {
    <<port>>
    openrouter() DecisionServer
  }
  class VideoCategorizer
  class DecisionEngineUnavailable {
    <<error tag>>
  }
  class DecisionCallRejected {
    <<error tag>>
  }
  class ReadDecisionServerError {
    <<enum>>
    NotConfigured
    Unreachable
  }

  DecisionRepository <|.. OpenRouterDecisionsRepository
  OpenRouterDecisionsRepository --> OpenRouterConfig
  OpenRouterConfig *-- OpenRouterApiKey
  DecisionRepository ..> DecisionServer
  DecisionServer *-- DecisionModel
  DecisionRepository ..> DecisionEngineUnavailable
  DecisionRepository ..> DecisionCallRejected
  DecisionModelSearcher --> DecisionRepository
  DecisionModelSearcher ..|> DecisionModelSearcherApi
  DecisionModelSearcher ..> ReadDecisionServerError
  VideoCategorizer --> DecisionRepository

  class DecisionRepository:::new
  class OpenRouterDecisionsRepository:::new
  class OpenRouterConfig:::new
  class OpenRouterApiKey:::new
  class DecisionModel:::new
  class DecisionServer:::new
  class DecisionModelSearcher:::new
  class DecisionModelSearcherApi:::new
  class VideoCategorizer:::changed
  class DecisionEngineUnavailable:::new
  class DecisionCallRejected:::new
  class ReadDecisionServerError:::new
```

```mermaid
---
title: GET /api/llm/openrouter checks OpenRouter's decision models
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant H as get_openrouter
  end
  box rgb(212,245,212) New
    participant S as DecisionModelSearcher
    participant A as OpenRouterDecisionsRepository
  end
  box Unchanged
    participant API as OpenRouter API
  end
  H->>S: openrouter()
  alt no key (openrouter_available false)
    S-->>H: Err(NotConfigured) -> 404
  else key set
    S->>A: find()
    A->>API: GET {api_url}/models?output_modalities=decisions (Bearer key, 5 s)
    alt connect error / non-2xx / non-API answer
      A-->>H: Err -> Unreachable -> 502 Could not reach OpenRouter: ..
    else ok
      A-->>S: DecisionServer{models: id, name, context_length}
      S-->>H: Ok -> 200 OpenRouterResponse
    end
  end
```

```mermaid
---
title: categorize_video with the decisions engine
---
sequenceDiagram
  box Unchanged
    participant T as categorize_video task
    participant API as OpenRouter API
  end
  box rgb(255,241,194) Changed
    participant VC as VideoCategorizer
  end
  box rgb(212,245,212) New
    participant A as OpenRouterDecisionsRepository
  end
  T->>VC: categorize(video)
  VC->>VC: prepare: engine Decisions, no connection needed, CategorizationCall::decisions
  VC->>A: find()
  alt unavailable or saved model not listed
    VC-->>T: RetryAt(now + 6h), no attempt spent
  else listed
    VC->>A: decide(DecisionRequest{model, state, questions})
    A->>API: POST {api_url}/decisions {model, state, questions}
    alt DecisionEngineUnavailable (401/403/402/404, credit, connect)
      VC-->>T: RetryAt(now + 6h), keep stored verdicts
    else DecisionCallRejected (other 400, dropped, timeout, bad answer)
      VC->>A: decide() once per category, same run
      alt own call rejected
        VC-->>T: Retrying, one more failed attempt (no failed verdict)
      else answer
        VC->>VC: store verdicts
      end
    else server fault (other 429/5xx)
      VC-->>T: failed attempt
    else answer
      VC->>VC: store p >= threshold as yes/no, reason = 2-decimal p
      opt a question refused / missing
        VC->>A: decide(one question) in its own request, same run
        VC->>VC: store usable answer or count as rejected category
      end
    end
  end
```

```mermaid
---
title: PATCH /api/preferences with the decision settings
---
sequenceDiagram
  box Unchanged
    participant H as patch_preferences
    participant Repo as PreferencesRepository
    participant V as VerdictRepository
  end
  box rgb(255,241,194) Changed
    participant U as PreferencesUpdater
    participant P as Preferences
  end
  H->>U: update(change)
  U->>P: stored.apply(change, anthropic_available, openrouter_available)
  alt invalid (Decisions without key, bad threshold/model/engine, Anthropic rules)
    P-->>H: Err(ValidationError) -> 400
  else ok
    U->>Repo: save(&updated)
    U->>U: changes_summaries? reset Failed summaries
    U->>V: changes_categorization? delete failed verdicts
    U-->>H: ResolvedPreferences{.., anthropic_available, openrouter_available} -> 200
  end
```

## Types & Signatures

```rust
// src/domain/preferences/categorization_engine.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CategorizationEngine {
    #[default]
    Chat,
    Decisions,
}

impl CategorizationEngine {
    /// `Categorization engine must be "chat" or "decisions" (got "<value>")`
    pub fn new(value: &str) -> Result<Self, ValidationError>;
    pub fn as_str(&self) -> &'static str;
}
```

```rust
// src/domain/preferences/threshold.rs
/// Probability at or above which a decision model's answer is `yes`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Threshold(f64);

impl Threshold {
    /// `Threshold must be between 0 and 1 (got <value>)`
    pub fn new(value: f64) -> Result<Self, ValidationError>;
    pub fn value(&self) -> f64;
}

impl Default for Threshold {
    /// The eval's recommendation: 9 of 9 categories pass with jev at 0.55.
    fn default() -> Self {
        Self(0.55)
    }
}
```

```rust
// src/domain/preferences/openrouter_settings.rs
/// How categorization calls OpenRouter's decision models.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenRouterSettings {
    pub categorization_model: CategorizationModel,
    pub categorization_threshold: Threshold,
}
impl Default for OpenRouterSettings { fn default() -> Self; }

// src/domain/preferences/categorization_model.rs
impl CategorizationModel {
    /// `typesafe/jev-1.14`, the eval's pick (0.55 threshold).
    pub fn openrouter_default() -> Self;
}
```

```rust
// src/domain/preferences/preferences.rs
pub struct Preferences {
    // ..existing fields..
    pub categorization_engine: CategorizationEngine,
    pub openrouter: OpenRouterSettings,
}

impl Preferences {
    /// Also rejects `categorization_engine` `Decisions` without a key (`Set
    /// YARRTUBE_OPENROUTER_API_KEY to use decision models`); existing
    /// Anthropic and Ollama URL rules unchanged.
    pub fn apply(
        self,
        change: PreferencesChange,
        anthropic_available: bool,
        openrouter_available: bool,
    ) -> Result<Self, ValidationError>;
    /// + engine, openrouter model and threshold.
    pub fn changes_categorization(&self, other: &Self) -> bool;
}

// src/domain/preferences/preferences_change.rs
pub struct PreferencesChange {
    // ..existing fields..
    pub categorization_engine: Option<CategorizationEngine>,
    pub openrouter_categorization_model: Option<CategorizationModel>,
    pub openrouter_categorization_threshold: Option<Threshold>,
}

// src/domain/preferences/resolved_preferences.rs
pub struct ResolvedPreferences {
    // ..existing fields..
    /// Whether the daemon has an OpenRouter key.
    pub openrouter_available: bool,
}
impl ResolvedPreferences {
    pub fn new(
        preferences: Preferences,
        categories: &[Category],
        anthropic_available: bool,
        openrouter_available: bool,
    ) -> Self;
}

// src/domain/services/preferences_updater.rs, preferences_searcher.rs
// constructors gain `openrouter_available: bool` after `anthropic_available`.
```

```rust
// src/domain/decision_engine/decision_model.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionModel {
    /// The model id, e.g. `typesafe/jev-1.14`.
    pub name: String,
    pub display_name: String,
    pub context_window: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionServer {
    pub models: Vec<DecisionModel>,
}
```

```rust
// src/domain/decision_engine/decision_request.rs
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionRequest {
    pub model: String,
    pub state: DecisionState,
    pub questions: Vec<DecisionQuestion>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionState {
    pub title: String,
    pub channel: String,
    pub minutes: i64,
    pub chapters: Vec<VideoChapter>,
    pub summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionQuestion {
    /// Category slug: 1-64 ASCII letters, digits, `_` or `-`, unique in the request.
    pub key: String,
    pub instructions: String,
    /// The category prompt's `Belongs:` and `Does not belong:` lines, when it has both.
    pub criteria: Option<DecisionCriteria>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionCriteria {
    pub belongs: String,
    pub does_not_belong: String,
}
```

```rust
// src/domain/decision_engine/decision_reply.rs
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionReply {
    /// One entry per question asked, in question order.
    pub answers: Vec<DecisionAnswer>,
    pub input_tokens: u32,
    pub output_tokens: u32,
    /// What the provider charged, when it reports it.
    pub cost_usd: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DecisionAnswer {
    pub key: String,
    /// Probability of belonging, 0..=1; `None` when refused, another type or missing.
    pub probability: Option<f64>,
}
```

```rust
// src/domain/decision_engine/errors.rs
/// OpenRouter can't be reached, has no key, rejects the key, is out of
/// credit, doesn't know the model or has no such model: wait, no attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecisionEngineUnavailable;

/// The call was refused, dropped mid-request, timed out or answered nonsense:
/// handled as a rejected call (ask each category alone, then a failed attempt).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecisionCallRejected;

#[derive(Debug)]
pub enum ReadDecisionServerError {
    /// 404 `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`
    NotConfigured,
    /// 502 `Could not reach OpenRouter: <reason>`
    Unreachable { source: anyhow::Error },
}
```

```rust
// src/domain/services/decision_model_searcher.rs
#[derive(Clone)]
pub struct DecisionModelSearcher {
    repository: Arc<dyn DecisionRepository>,
    openrouter_available: bool,
}
impl DecisionModelSearcher {
    pub fn new(repository: Arc<dyn DecisionRepository>, openrouter_available: bool) -> Self;
}
pub trait DecisionModelSearcherApi: Send + Sync {
    fn openrouter(&self) -> Result<DecisionServer, ReadDecisionServerError>;
}
```

```rust
// src/domain/video_category/categorization_call.rs
impl CategorizationCall {
    pub fn ollama(settings: &CategorizationSettings, context_length: ContextLength) -> Self;
    pub fn anthropic(settings: &AnthropicSettings, prompt: CategorizationPrompt, listed: &LlmModel) -> Self;
    /// Model and prompt only; threshold comes from `OpenRouterSettings` and
    /// context length, temperature and effort are unused.
    pub fn decisions(settings: &OpenRouterSettings, prompt: CategorizationPrompt) -> Self;
}

// src/domain/video_category/categorization_question.rs
impl CategorizationQuestion {
    pub fn chat(&self, call: &CategorizationCall, thinking: bool) -> LlmChat;
    /// State plus one `noul` question per category: rules from `call.prompt`
    /// (after a `Rules:` line, else the whole prompt) + description in
    /// `instructions`, `Belongs:` / `Does not belong:` lines in `criteria`.
    pub fn decision_request(&self, call: &CategorizationCall) -> DecisionRequest;
}
```

```rust
// src/domain/services/video_categorizer.rs (private)
struct CategorizationJob {
    preferences: Preferences,
    /// `None` with the decisions engine: it needs no Ollama URL.
    connection: Option<LlmConnection>,
    call: CategorizationCall,
    /// Always `false` on Anthropic and with the decisions engine.
    thinking: bool,
    owner: VideoOwner,
    summary: SummaryText,
    pending: Vec<Category>,
}

enum CheckedModel {
    /// Chat engine: the listed model, as today.
    Chat(LlmModel),
    /// Decisions engine: the saved model is listed; no call setting depends on it.
    Decision,
}

impl VideoCategorizer {
    /// `+ decision_repository`.
    pub fn new(/* ..existing.. */, decision_repository: Arc<dyn DecisionRepository>) -> Self;
    /// Decisions: `decision_repository.find()` must list the saved model;
    /// `DecisionEngineUnavailable` or unlisted -> `Skip::Unavailable`.
    fn check_server(&self, job: &CategorizationJob) -> Result<CheckedModel, Skip>;
    /// Decisions: one decide() for all pending, each refused/rejected
    /// category asked alone; `DecisionCallRejected` -> all rejected.
    fn rejected_categories<'a>(
        &self,
        video: &Video,
        job: &'a CategorizationJob,
    ) -> Result<Vec<Rejection<'a>>, Stop>;
}
```

```rust
// src/infrastructure/repositories/decision_repository.rs
/// Port to the decision models categorization uses.
pub trait DecisionRepository: Send + Sync {
    /// The decision models the provider offers, in its order.
    fn find(&self) -> anyhow::Result<DecisionServer>;
    /// Asks the model about every question in `request`.
    fn decide(&self, request: &DecisionRequest) -> anyhow::Result<DecisionReply>;
}

#[cfg(test)]
pub struct FakeDecisionRepository { /* models, replies, requests, unreachable */ }
#[cfg(test)]
impl FakeDecisionRepository {
    pub fn new(models: Vec<DecisionModel>) -> Self;
    pub fn unreachable() -> Self;
    pub fn failing() -> Self;
    pub fn with_replies(self, replies: Vec<anyhow::Result<DecisionReply>>) -> Self;
    pub fn requests(&self) -> Vec<DecisionRequest>;
}
```

```rust
// src/infrastructure/repositories/openrouter_decisions_repository.rs
const DEFAULT_OPENROUTER_API_URL: &str = "https://openrouter.ai/api/v1";
const CHECK_TIMEOUT: Duration = Duration::from_secs(5);
const CALL_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Clone)]
pub struct OpenRouterConfig {
    /// Base URL, e.g. `https://openrouter.ai/api/v1`; `YARRTUBE_OPENROUTER_API_URL` in tests.
    pub api_url: String,
    pub api_key: OpenRouterApiKey,
}

/// Never printed: `Debug` shows `OpenRouterApiKey(***)`.
#[derive(Clone)]
pub struct OpenRouterApiKey(String);
impl OpenRouterApiKey { pub fn new(value: String) -> Self; }

/// OpenRouter's Decisions API: `GET /models?output_modalities=decisions`
/// (model list) and `POST /decisions` (one `noul` per question).
pub struct OpenRouterDecisionsRepository {
    /// `None` without `YARRTUBE_OPENROUTER_API_KEY`: unavailable.
    config: Option<OpenRouterConfig>,
    check_timeout: Duration,
    call_timeout: Duration,
}
impl OpenRouterDecisionsRepository {
    pub fn new(config: Option<OpenRouterConfig>) -> Self;
    #[cfg(test)]
    pub fn with_call_timeout(self, timeout: Duration) -> Self;
}
impl DecisionRepository for OpenRouterDecisionsRepository { /* .. */ }
```

```rust
// src/infrastructure/infrastructure_container.rs
pub struct InfrastructureSettings {
    // ..existing fields..
    pub openrouter: Option<OpenRouterConfig>,
}
pub struct InfrastructureContainer {
    // ..existing fields..
    pub decision_repository: Arc<dyn DecisionRepository>,
    /// Whether the daemon has an OpenRouter key.
    pub openrouter_available: bool,
}

// src/serve.rs
/// `YARRTUBE_OPENROUTER_API_KEY` (non-empty) plus `YARRTUBE_OPENROUTER_API_URL`
/// (default `https://openrouter.ai/api/v1`).
fn openrouter_config() -> Option<OpenRouterConfig>;
```

```rust
// src/application/http/llm/mod.rs
pub async fn get_openrouter(
    State(s): State<DecisionModelSearcher>,
) -> Result<Json<OpenRouterResponse>, ApiError>; // GET /api/llm/openrouter

// src/application/http/llm/dto.rs
pub struct OpenRouterResponse { pub models: Vec<OpenRouterModelResponse> }
pub struct OpenRouterModelResponse { pub name: String, pub display_name: String, pub context_window: u32 }

// src/application/http/preferences/dto.rs
// response + patch body gain:
//   categorization_engine: "chat" | "decisions"
//   openrouter_categorization_model, openrouter_categorization_threshold
// response only: openrouter_available: bool (ignored in a patch)
```

```ts
// web/src/api/types.ts
export type CategorizationEngine = 'chat' | 'decisions'
export interface Preferences { /* ..existing.. */
  categorization_engine: CategorizationEngine
  openrouter_available: boolean
  openrouter_categorization_model: string
  openrouter_categorization_threshold: number }
export interface OpenRouterModel { name: string; display_name: string; context_window: number }
export interface OpenRouterServer { models: OpenRouterModel[] }
// PreferencesPatch gains categorization_engine, openrouter_categorization_model,
// openrouter_categorization_threshold

// web/src/api/client.ts, queries.ts
fetchOpenRouter() // -> GET /api/llm/openrouter
useOpenRouter(enabled: boolean): UseQueryResult<OpenRouterServer, Error>

// web/src/lib/aiSettingsForm.ts
// AiSettingsForm gains categorization_engine: CategorizationEngine,
// openrouter_categorization_model: string, openrouter_categorization_threshold: string

// web/src/test/helpers.tsx
anOpenRouterServer(overrides?), anOpenRouterModel(overrides?) // aPreferences gains the new fields
```

## Call Stack

1. **OpenRouter check.** `GET /api/llm/openrouter` → `llm::get_openrouter` →
   `DecisionModelSearcher::openrouter()`.
   - `openrouter_available` false → `Err(NotConfigured)` → 404
     `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`.
   - Else → `OpenRouterDecisionsRepository::find()` →
     `GET {api_url}/models?output_modalities=decisions` with
     `Authorization: Bearer <key>`, 5 s timeout. Each entry's `id`, `name`,
     `context_length` → `DecisionModel { name: id, display_name: name,
     context_window: context_length }`, in the listed order → `OpenRouterResponse`.
   - Connect error, non-2xx or non-API body → `Unreachable` → 502
     `Could not reach OpenRouter: <reason>`.
2. **Categorization on decisions.** `categorize_video` task →
   `VideoCategorizer::categorize(video)` → `prepare`:
   - Checks unchanged (AI/categorization on, summary Done, owner categorizes,
     pending non-empty, nothing pending marks it Done as today).
   - `categorization_engine == Decisions`: no `preferences.connection()`,
     `call = CategorizationCall::decisions(&preferences.openrouter, prompt)`,
     `thinking = false`.
   - `check_server`: `decision_repository.find()`. Error tagged
     `DecisionEngineUnavailable` or the saved model absent from `models` →
     `Skip::Unavailable` → `wait_for_server`: `RetryAt(now + 6h)`, nothing
     stored, no attempt. Other error → `Skip::Failed` as today.
   - `rejected_categories` (decisions branch): `CategorizationQuestion::new(...)`
     → `decision_request(&call)` → `decision_repository.decide(&request)` →
     `POST {api_url}/decisions` with `{model, state, questions}` and the bearer key,
     60 s timeout. `state` is the formatted text `Title/Channel/Duration/
     Chapters/Summary`; each question is `{type: "noul", instructions}` plus
     `criteria: {true, false}` when the prompt has both lines.
   - Errors: tagged `DecisionEngineUnavailable` → `Stop::Unavailable` → wait 6 h
     keeping stored verdicts; tagged `DecisionCallRejected` → every asked
     category rejected `Retryable`; any other error (429, 5xx) → `Stop::Server`
     → failed attempt.
   - Reply: log the call (video, categories, input/output tokens, seconds, cost
     when reported). Per question: `Some(p)` → `CategorizationAnswer { belongs:
     p >= preferences.openrouter.categorization_threshold.value(), reason:
     format!("{p:.2}") }` → `store` (verdict model = call model, reason =
     probability text); `None` → rejected `Retryable`, reason `its answer isn't
     usable`. In the fallback each rejected category is asked alone in one more
     decision request, same run; no retry without thinking. Still rejected →
     `ask_each` counts one failed attempt (`Retrying`), or on the 11th `Failed`
     and a `failed` verdict per pending category, as today.
   - Chat engine: existing path unchanged (Ollama/Anthropic).
3. **Save.** `PATCH /api/preferences` → DTO parses `CategorizationEngine::new`,
   `CategorizationModel::new`, `Threshold::new` → `PreferencesUpdater::update`:
   - `stored.apply(change, anthropic_available, openrouter_available)` rejects
     `categorization_engine == Some(Decisions)` without a key; turning decisions
     on adds no Ollama URL requirement.
   - Save, then existing resets when `changes_categorization` (now includes
     engine and OpenRouter settings) → failed verdicts deleted, categorizations
     Pending.
   - Returns `ResolvedPreferences::new(.., anthropic_available, openrouter_available)`.
4. **Read and startup.** `GET /api/preferences` → `PreferencesSearcher::get()` →
   `ResolvedPreferences`. `serve` → `openrouter_config()` →
   `InfrastructureSettings.openrouter` → `InfrastructureContainer`:
   `decision_repository = Arc::new(OpenRouterDecisionsRepository::new(settings.openrouter.clone()))`,
   `openrouter_available = settings.openrouter.is_some()`, passed to
   `DecisionModelSearcher`, `PreferencesSearcher`, `PreferencesUpdater`.

## Test Plan

### 1. Behaviour tests

HTTP `src/application/http/llm/tests.rs`:
1. `it_should_list_openrouter_decision_models_in_the_listed_order`: with a key and a fake listing `typesafe/jev-1.14` then `perplexity/pplx-decider-flash-v1.3:free`, `GET /api/llm/openrouter` answers 200 with both in that order, each `name`, `display_name`, `context_window`.
2. `it_should_answer_404_when_openrouter_isnt_configured`: without a key, 404 with `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`.
3. `it_should_answer_502_when_openrouter_cant_be_reached`: failing fake, 502 with `Could not reach OpenRouter: connection refused`.

HTTP `src/application/http/preferences/tests.rs`:
4. `it_should_read_the_decision_defaults_and_availability`: `categorization_engine` `chat`, model `typesafe/jev-1.14`, threshold `0.55`, `openrouter_available` follows the key.
5. `it_should_save_the_decisions_engine_and_settings`: with a key, patching engine, model and threshold saves them and leaves Ollama, Anthropic and summary settings untouched.
6. `it_should_reject_the_decisions_engine_without_a_key`: 400 `Set YARRTUBE_OPENROUTER_API_KEY to use decision models`, nothing saved.
7. `it_should_reject_an_unknown_engine`: 400 `Categorization engine must be "chat" or "decisions" (got "magic")`.
8. `it_should_reject_a_blank_decision_model`: 400 `Categorization model must be named (got "")`.
9. `it_should_reject_a_threshold_out_of_range`: 400 `Threshold must be between 0 and 1 (got 1.5)`.
10. `it_should_ignore_a_sent_openrouter_available`: without a key, a patch with `openrouter_available: true` still reads `false`.
11. `it_should_reset_failed_verdicts_when_the_engine_changes`: a `failed` verdict is deleted and the categorization is Pending.
12. `it_should_reset_failed_verdicts_when_the_decision_model_changes`: same, only when the model changes.
13. `it_should_reset_failed_verdicts_when_the_decision_threshold_changes`: same, only when the threshold changes.

Task `src/application/tasks/categorize_video_task/tests.rs`:
14. `it_should_categorize_with_the_decision_model`: engine decisions, fake lists `typesafe/jev-1.14`, one decide request with model `typesafe/jev-1.14`, state and questions; probabilities 0.55 → `yes` reason `0.55`, 0.54 → `no` reason `0.54`, verdict model stored; no chat calls.
15. `it_should_round_the_stored_probability_to_two_decimals`: 0.9945 at 0.55 → `yes` reason `0.99`.
16. `it_should_build_one_question_per_category_from_the_rules_and_prompt`: rules after `Rules:`, category description and the ask in `instructions`; `Belongs:` and `Does not belong:` texts as `criteria`.
17. `it_should_put_the_whole_prompt_in_instructions_without_belongs_lines`: prompt without those lines → whole AI prompt in `instructions`, `criteria` None.
18. `it_should_use_the_saved_prompt_whole_when_it_has_no_rules_heading`: saved prompt without `Rules:` → whole saved prompt in each question.
19. `it_should_suffix_colliding_question_keys`: "AI News" and "AI news" → `ai_news` and `ai_news_2`.
20. `it_should_ask_a_refused_question_alone_and_store_the_others`: main request answers `sicilian` 0.91 and `tech` refusal → `sicilian` verdict stored, second request has `tech` only; refused again → Retrying with 1 attempt, no `failed` verdict.
21. `it_should_fall_back_per_category_when_the_decision_request_is_rejected`: fake returns `DecisionCallRejected` for the multi-category request → one request per category, same run, verdicts stored, no retry without thinking.
22. `it_should_count_a_rejected_single_decision_request_as_a_failed_attempt`: one pending category, fake returns `DecisionCallRejected` → Retrying with 1 attempt, category pending, no `failed` verdict.
23. `it_should_give_up_on_the_eleventh_failed_decision_categorization`: 10 failed attempts, single category rejected → Failed, `failed` verdict, not in the category.
24. `it_should_wait_when_openrouter_is_unavailable_for_categorization`: fake `unreachable()` on find and a `DecisionEngineUnavailable` reply on decide in another case → no verdict stored, status and attempts unchanged, `RetryAt` +6h.
25. `it_should_wait_when_the_decision_model_isnt_listed`: fake lists another model → no decide call, status and attempts unchanged, `RetryAt` +6h.
26. `it_should_count_a_decision_server_fault_as_a_failed_attempt`: fake returns a plain error (429/503) → Retrying with 1 attempt.
27. `it_should_log_the_decision_verdict_with_its_probability`: captured info lines include the video, category, `yes` and `0.97`, and the call's tokens.

Web `web/src/components/AiSettingsView.test.tsx`:
28. `it hides the decision engine option without an OpenRouter key`: saved chat, `openrouter_available` false → no "Decision model" option.
29. `it saves only categorization_engine when switching to the decision model and shows its settings`: with a key, selects "Decision model", saves only `categorization_engine`, card shows Model, Threshold, Prompt and hides the chat provider's model, effort, Advanced and thinking.
30. `it lists OpenRouter decision models and marks a saved one not listed as (not available)`: mocked `GET /api/llm/openrouter` lists models; a saved unknown id shows `(not available)`.
31. `it shows a text field for the decision model when the OpenRouter check fails`.
32. `it saves only the changed threshold and rejects one out of range`: 0.7 patches only `openrouter_categorization_threshold`; 1.5 stops the save with `Threshold must be between 0 and 1 (got 1.5)`.
33. `it says the key isn't set when the decisions engine is saved without one`: decisions saved, `openrouter_available` false → notice `Decision models need an API key. Set YARRTUBE_OPENROUTER_API_KEY and restart yarrtube.` and only "Chat model".

### 2. Infrastructure tests

`OpenRouterDecisionsRepository` (mockito):
1. `it_should_list_decision_models_from_output_modalities_decisions`: `GET /models?output_modalities=decisions` with `Authorization: Bearer <key>`; parses `id`, `name`, `context_length`, preserving order.
2. `it_should_fail_the_check_on_an_answer_that_isnt_the_api`: non-JSON or missing fields → error.
3. `it_should_report_the_check_unavailable_without_a_key`: no config → tagged `DecisionEngineUnavailable`, no request sent.
4. `it_should_post_the_decision_with_model_state_and_questions`: `POST /decisions` body holds `model`, text `state` (title, channel, minutes, chapters, summary) and `questions` keyed by slug, each `{type: "noul", instructions}` with `criteria: {true, false}` when present, omitted when None; no temperature, context length, thinking, effort, max tokens or schema keys.
5. `it_should_read_the_noul_probabilities_and_usage`: answer `{type: "noul", noul: 0.98}` → `Some(0.98)`; `refusal` or missing key → `None`; usage input/output tokens and exact `cost` → `DecisionReply`.
6. `it_should_report_a_rejected_key_unknown_model_or_no_credit_as_unavailable`: 401, 403, 404, 402 and 400/429 bodies naming credit or spend limit → tagged `DecisionEngineUnavailable`.
7. `it_should_report_a_capability_bad_request_as_rejected`: 400 naming unsupported `noul` → tagged `DecisionCallRejected`.
8. `it_should_report_another_bad_request_as_rejected`: other 400 → tagged `DecisionCallRejected`.
9. `it_should_report_a_timeout_or_dropped_request_as_rejected`: with a short `with_call_timeout`, a slow mock and a connection closed mid-request → tagged `DecisionCallRejected`.
10. `it_should_report_an_answer_that_isnt_the_decisions_api_as_rejected`: invalid JSON or missing `answers` → tagged `DecisionCallRejected`.
11. `it_should_report_a_rate_limit_or_server_error_as_a_server_fault`: other 429, 500, 503 → plain error (neither unavailable nor rejected tag).
12. `it_should_report_a_connect_error_as_unavailable`: refused connection → tagged `DecisionEngineUnavailable`.
13. `it_should_never_print_the_api_key`: `Debug` of `OpenRouterConfig`/`OpenRouterApiKey` and every error message.
14. `it_should_list_decision_models_and_answer_on_the_real_api`: contract test, `#[ignore = "real OpenRouter: run scripts/run-tests.sh --contract"]`, module `openrouter_contract_tests`; `--contract` runs it only when `YARRTUBE_OPENROUTER_API_KEY` is set, else skips with a message.

`serve.rs` config:
15. `it_should_have_no_openrouter_config_for_an_empty_key`.
16. `it_should_default_the_openrouter_api_url`.

`SqlitePreferencesRepository`:
17. `it_should_round_trip_the_engine_and_openrouter_settings`.
18. `it_should_read_preferences_without_engine_or_openrouter_keys_as_their_defaults`.
