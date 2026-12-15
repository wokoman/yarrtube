## Review

- Categorization engine is a separate `categorization_engine` preference ("chat" default), not a third `ai_provider`: summaries and tagging stay on the chat provider; only categorization switches to decision models.
- Decisions sit behind one `DecisionRepository` port with one `OpenRouterDecisionsRepository` adapter: OpenRouter only (Michal's call, 2026-12-15), not Radius, and no `decisions_provider` preference; a second adapter later is a new file behind the same port.
- One `POST /api/v1/decisions` per video, one `noul` question per pending category. Prompt mapping follows the eval: shared rules from the saved categorization prompt + category description in `instructions`, the prompt's `Belongs:` / `Does not belong:` lines as `criteria` (whole prompt in `instructions`, no criteria, when those lines are absent).
- Verdict from probability ≥ threshold (default 0.55 from the eval): `yes`/`no`, the unrounded probability stored in a new nullable `probability REAL` column on `video_category_verdicts` (migration `0040_verdict_probability.sql`), not as text in `reason`; `reason` stays empty for decision verdicts. Refused/missing question is asked alone in one more request, like an unusable chat answer; there is no retry without thinking.
- A threshold change, or a change to the decisions engine, re-scores every stored decision verdict from `probability` at once (also on a retried PATCH naming either field), no API calls, updating verdicts and category membership (video in or out immediately), not waiting for reconciliation or re-calling the model; `failed` verdicts still reset as for any categorization setting.
- No default decision model: `openrouter_categorization_model` defaults to `null`; saving `categorization_engine` `"decisions"` or turning/keeping categorization on with it without a model is rejected `Pick a decision model`; the eval's pick is only recorded in `evals/categories/decisions.md`, not hard-coded.
- Model list is live from `GET /api/v1/models?output_modalities=decisions` via `GET /api/llm/openrouter`, mirroring Anthropic's 404/502 and `(not available)` handling (with a `Pick a model` placeholder), not a free-text field or bundled list.
- No key, removed key, no model saved, unknown/unlisted model or unreachable OpenRouter waits 6 h without spending an attempt, with no fallback to chat; saving `decisions` without a key is rejected, like Anthropic; saving `decisions` without a model is rejected with `Pick a decision model`.
- New types: `CategorizationEngine`, `OpenRouterSettings`, `Threshold`, `DecisionModel`, `DecisionServer`, `DecisionRequest`, `DecisionState`, `DecisionQuestion`, `DecisionCriteria`, `DecisionReply`, `DecisionAnswer`, `DecisionRepository`, `DecisionModelSearcher`, `DecisionEngineUnavailable`, `DecisionCallRejected`, `ReadDecisionServerError`. Changed: `Preferences`, `PreferencesChange`, `ResolvedPreferences`, `PreferencesUpdater`/`Searcher`, `CategorizationCall`, `CategorizationQuestion`, `VideoCategorizer`, `VideoCategoryVerdict` (+`probability`), `VideoCategoryVerdictRepository`, `VideoCategoryAssigner`, `InfrastructureSettings`/`Container`, `serve.rs`, preferences/llm DTOs, AI page.
- Storage: `0040_verdict_probability.sql` adds `probability REAL` (nullable) to `video_category_verdicts`; preferences JSON gains keys (no SQL migration for preferences). Out of scope: a Radius adapter (separate change behind the same port), chat provider changes, category prompt tuning, per-category thresholds.
- Assumptions: decision call timeout 60 s (model check 5 s); 400/429 bodies naming credit or spend limit count as unavailable; non-ASCII-only category names slug to `category` then `_2`; re-scoring keeps model, probability and decided_at and only changes the verdict; clearing the model while engine is decisions and categorization is off is allowed until categorization turns on; OpenRouter base URL `https://openrouter.ai/api/v1`.
- Risks: OpenRouter model IDs change upstream; borderline probabilities flip between runs; calls bill the user's key (about $0.0064 per 58 videos). Known limit: when chat settings change while a decisions-engine categorization is in flight, its paid answer is dropped by the settings guard.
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
  class CategorizationModel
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
  OpenRouterSettings *-- "0..1" CategorizationModel : model
  CategorizationCall --> CategorizationModel : decisions(model, prompt)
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
title: Re-scoring stored decision verdicts when the threshold changes
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900

  class PreferencesUpdater
  class VideoCategoryAssigner {
    +rescore_decision_verdicts(threshold) Result
  }
  class VideoCategoryVerdictRepository {
    +find_with_probability() Vec~VideoCategoryVerdict~
  }
  class VideoCategoryVerdict {
    +probability Option~f64~
    +decided(model, probability, threshold)
    +rescored(threshold) VideoCategoryVerdict
  }
  class Threshold

  PreferencesUpdater --> VideoCategoryAssigner : rescore on threshold change
  VideoCategoryAssigner --> VideoCategoryVerdictRepository : find_with_probability, save
  VideoCategoryVerdictRepository ..> VideoCategoryVerdict
  VideoCategoryVerdict ..> Threshold

  class PreferencesUpdater:::changed
  class VideoCategoryAssigner:::changed
  class VideoCategoryVerdictRepository:::changed
  class VideoCategoryVerdict:::changed
  class Threshold:::new
```

```mermaid
---
title: video_category_verdicts gains a nullable probability column
---
erDiagram
  video_category_verdicts {
    TEXT video_id PK
    TEXT category_id PK
    TEXT verdict
    TEXT decided_by
    TEXT model
    TEXT reason
    REAL probability "new, nullable; decision verdicts only"
    TEXT decided_at
  }
  class video_category_verdicts changed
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
  VC->>VC: prepare: engine Decisions, no connection needed, call = CategorizationCall::decisions(model, prompt)
  alt no decision model saved
    VC-->>T: RetryAt(now + 6h), no attempt spent
  else model saved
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
        VC->>VC: store VideoCategoryVerdict::decided (yes/no from p >= threshold, probability = p, reason empty)
        opt a question refused / missing
          VC->>A: decide(one question) in its own request, same run
          VC->>VC: store usable answer or count as rejected category
        end
      end
    end
  end
```

```mermaid
---
title: PATCH /api/preferences with the decision settings and threshold re-score
---
sequenceDiagram
  box Unchanged
    participant Repo as PreferencesRepository
  end
  box rgb(255,241,194) Changed
    participant H as patch_preferences
    participant U as PreferencesUpdater
    participant P as Preferences
    participant A as VideoCategoryAssigner
    participant V as VerdictRepository
  end
  H->>U: update(change)
  U->>P: stored.apply(change, anthropic_available, openrouter_available)
  alt invalid (Decisions without key or model, bad threshold/model/engine, Anthropic rules)
    P-->>H: Err(ValidationError) -> 400
  else ok
    U->>Repo: save(&updated)
    U->>U: changes_summaries? reset Failed summaries
    U->>V: changes_categorization? delete failed verdicts
    opt threshold changed
      U->>A: rescore_decision_verdicts(new threshold)
      A->>V: find_with_probability()
      loop each verdict whose yes/no changed
        A->>V: save(rescored verdict)
      end
      A->>V: recompute memberships of changed videos
    end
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
    /// The eval's recommendation: 9 of 9 categories pass at 0.55.
    fn default() -> Self {
        Self(0.55)
    }
}
```

```rust
// src/domain/preferences/openrouter_settings.rs
/// How categorization calls OpenRouter's decision models. No model is
/// defaulted: the user picks one from OpenRouter's list.
#[derive(Debug, Clone, PartialEq)]
pub struct OpenRouterSettings {
    pub categorization_model: Option<CategorizationModel>,
    pub categorization_threshold: Threshold,
}
impl Default for OpenRouterSettings {
    fn default() -> Self {
        Self { categorization_model: None, categorization_threshold: Threshold::default() }
    }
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
    /// YARRTUBE_OPENROUTER_API_KEY to use decision models`), and decisions
    /// without a model (`Pick a decision model`) when the change sets the
    /// engine to `Decisions` or leaves categorization on with it; existing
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
/// Absent leaves a field unchanged; `Some(None)` clears the nullable model.
pub struct PreferencesChange {
    // ..existing fields..
    pub categorization_engine: Option<CategorizationEngine>,
    pub openrouter_categorization_model: Option<Option<CategorizationModel>>,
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
// PreferencesUpdater::new also gains `video_category_assigner: VideoCategoryAssigner`;
// update() re-scores decision verdicts when the threshold changed (after the
// failed-verdict reset) and maps errors to UpdatePreferencesError.
```

```rust
// src/domain/decision_engine/decision_model.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionModel {
    /// The model id OpenRouter gives, e.g. `nace-ai/drex-max-v2`.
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
    /// Category slug: 1-64 lowercase ASCII letters, digits and `_`, unique in the request.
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
    /// The saved decision model and prompt; context length, temperature and
    /// effort are unused.
    pub fn decisions(model: &CategorizationModel, prompt: CategorizationPrompt) -> Self;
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
    /// Decisions: `prepare` treats a `None` saved model as `Skip::Unavailable`
    /// (+6 h); `check_server` needs `decision_repository.find()` to list the
    /// saved model, and `DecisionEngineUnavailable` or unlisted -> `Skip::Unavailable`.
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
// src/domain/video_category/video_category_verdict.rs
pub struct VideoCategoryVerdict {
    // ..existing fields..
    /// The decision model's probability of belonging, 0..=1; decision
    /// verdicts only (`reason` stays `None` for them).
    pub probability: Option<f64>,
}

impl VideoCategoryVerdict {
    /// Chat verdict: probability `None`.
    pub fn answered(
        video_id: VideoId,
        category_id: CategoryId,
        answer: CategorizationAnswer,
        model: &str,
        now: DateTime<Utc>,
    ) -> Self;
    /// Decision verdict: `yes` when `probability >= threshold.value()`, else
    /// `no`, `reason` `None`.
    pub fn decided(
        video_id: VideoId,
        category_id: CategoryId,
        probability: f64,
        threshold: Threshold,
        model: &str,
        now: DateTime<Utc>,
    ) -> Self;
    /// The verdict at `threshold` from the stored probability, keeping model,
    /// probability and decided_at; unchanged without a probability (chat,
    /// failed, user).
    pub fn rescored(&self, threshold: Threshold) -> Self;
}

// src/infrastructure/repositories/sqlite_video_category_verdict_repository.rs
pub trait VideoCategoryVerdictRepository: Send + Sync {
    // ..existing methods; save persists probability..
    /// Every verdict with a probability (decision verdicts).
    fn find_with_probability(&self) -> anyhow::Result<Vec<VideoCategoryVerdict>>;
}

// migrations/0040_verdict_probability.sql
// ALTER TABLE video_category_verdicts ADD COLUMN probability REAL;

// src/domain/services/video_category_assigner.rs
pub trait VideoCategoryAssignerApi: Send + Sync {
    // ..existing methods..
    /// Re-scores every stored decision verdict at `threshold`, saves the ones
    /// whose yes/no changed and updates the membership of every changed video;
    /// no API calls.
    fn rescore_decision_verdicts(&self, threshold: Threshold) -> anyhow::Result<()>;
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
//   openrouter_categorization_threshold: f64
//   openrouter_categorization_model: Option<String> (response: null when unset;
//     patch: absent keeps, null clears, string sets)
// response only: openrouter_available: bool (ignored in a patch)
```

```ts
// web/src/api/types.ts
export type CategorizationEngine = 'chat' | 'decisions'
export interface Preferences { /* ..existing.. */
  categorization_engine: CategorizationEngine
  openrouter_available: boolean
  openrouter_categorization_model: string | null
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
// openrouter_categorization_model: string ('' when none saved; sent as null),
// openrouter_categorization_threshold: string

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
   - `categorization_engine == Decisions`: no `preferences.connection()`;
     `preferences.openrouter.categorization_model` `None` → `Skip::Unavailable`
     (+6 h, no request); else `call = CategorizationCall::decisions(&model, prompt)`,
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
     when reported). Per question: `Some(p)` →
     `VideoCategoryVerdict::decided(video.id, category.id, p, threshold, &call.model, now)`
     (`yes` when `p >= threshold.value()` unrounded, else `no`; `probability:
     Some(p)`, `reason: None`) → `apply_verdict_if` like a chat verdict, logging
     the probability in place of the reason; `None` → rejected `Retryable`,
     reason `its answer isn't usable`. In the fallback each rejected category is asked alone in one more
     decision request, same run; no retry without thinking. Still rejected →
     `ask_each` counts one failed attempt (`Retrying`), or on the 11th `Failed`
     and a `failed` verdict per pending category, as today.
   - Chat engine: existing path unchanged (Ollama/Anthropic).
3. **Save and threshold re-score.** `PATCH /api/preferences` → DTO parses
   `CategorizationEngine::new`, `CategorizationModel::new` (absent keeps,
   null clears, string sets), `Threshold::new` → `PreferencesUpdater::update`:
   - `stored.apply(change, anthropic_available, openrouter_available)` rejects
     an unknown engine, `categorization_engine == Some(Decisions)` without a
     key, `Decisions` without a model when the change sets the engine to
     `Decisions` or leaves categorization on with it (`Pick a decision model`),
     and a bad model/threshold; turning decisions on adds no Ollama URL
     requirement.
   - Save, then existing resets when `changes_categorization` (now includes
     engine and OpenRouter settings) → failed verdicts deleted, categorizations
     Pending.
   - When the resulting engine is `decisions` and the threshold or engine
     changed (or the request named either, so a retried PATCH repairs a
     partial failure), call
     `video_category_assigner.rescore_decision_verdicts(updated threshold)`
     after the reset: under the category lock,
     `verdict_repository.find_with_probability()`, each verdict
     `rescored(threshold)`; save those whose `verdict` changed in one
     transaction (`save_many`); update memberships of the changed videos
     (`desired_for_videos` + `save_and_announce`) so videos enter or leave
     categories immediately. No decision API call, no categorization queued.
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
1. `it_should_list_openrouter_decision_models_in_the_listed_order`: with a key and a fake listing `nace-ai/drex-max-v2` then `perplexity/pplx-decider-flash-v1.3:free`, `GET /api/llm/openrouter` answers 200 with both in that order, each `name`, `display_name`, `context_window`.
2. `it_should_answer_404_when_openrouter_isnt_configured`: without a key, 404 with `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`.
3. `it_should_answer_502_when_openrouter_cant_be_reached`: failing fake, 502 with `Could not reach OpenRouter: connection refused`.

HTTP `src/application/http/preferences/tests.rs`:
4. `it_should_read_the_decision_defaults_and_availability`: `categorization_engine` `chat`, `openrouter_categorization_model` `null`, threshold `0.55`, `openrouter_available` follows the key.
5. `it_should_save_the_decisions_engine_and_settings`: with a key, patching engine, model `nace-ai/drex-max-v2` and threshold saves them and leaves Ollama, Anthropic and summary settings untouched.
6. `it_should_reject_the_decisions_engine_without_a_key`: with a model in the patch, 400 `Set YARRTUBE_OPENROUTER_API_KEY to use decision models`, nothing saved.
7. `it_should_reject_the_decisions_engine_without_a_model`: with a key, engine `chat` and model `null`, patching engine `decisions` → 400 `Pick a decision model`, nothing saved.
8. `it_should_reject_categorization_on_with_decisions_without_a_model`: stored engine `decisions`, categorization off and model `null`, patching `categorization_enabled` `true` → 400 `Pick a decision model`, nothing saved.
9. `it_should_allow_clearing_the_decision_model_while_categorization_is_off`: stored engine `decisions`, categorization off and model `nace-ai/drex-max-v2`, patching model `null` → 200 and `null`.
10. `it_should_reject_an_unknown_engine`: 400 `Categorization engine must be "chat" or "decisions" (got "magic")`.
11. `it_should_reject_a_blank_decision_model`: 400 `Categorization model must be named (got "")`.
12. `it_should_reject_a_threshold_out_of_range`: 400 `Threshold must be between 0 and 1 (got 1.5)`.
13. `it_should_ignore_a_sent_openrouter_available`: without a key, a patch with `openrouter_available: true` still reads `false`.
14. `it_should_reset_failed_verdicts_when_the_engine_changes`: a `failed` verdict is deleted and the categorization is Pending.
15. `it_should_reset_failed_verdicts_when_the_decision_model_changes`: same, only when the model changes.
16. `it_should_reset_failed_verdicts_when_the_decision_threshold_changes`: same, only when the threshold changes.
17. `it_should_move_a_video_out_of_a_category_when_the_threshold_is_raised`: a video with a `yes` decision verdict probability `0.60` at threshold `0.55` is in "Tech"; patching threshold `0.70` flips the verdict to `no` (probability `0.60`, reason `None`, same model and decided_at) and removes the membership at once, with no API call.
18. `it_should_move_a_video_into_a_category_when_the_threshold_is_lowered`: a video with a `no` decision verdict probability `0.60` at threshold `0.70` is outside "Tech"; patching threshold `0.55` flips the verdict to `yes` (probability `0.60`, reason `None`) and adds the membership at once, with no API call.

Task `src/application/tasks/categorize_video_task/tests.rs`:
19. `it_should_categorize_with_the_decision_model`: engine decisions with model `nace-ai/drex-max-v2`, fake lists it, one decide request with model, state and questions; probabilities 0.55 → `yes`, 0.54 → `no` and 0.9945 → `yes`, each verdict stores the unrounded probability and no reason, with the model stored; no chat calls.
20. `it_should_wait_when_no_decision_model_is_saved`: stored engine decisions with `openrouter_categorization_model` `None` → no find or decide call, status and attempts unchanged, `RetryAt` +6h, no verdict.
21. `it_should_build_one_question_per_category_from_the_rules_and_prompt`: rules after `Rules:`, category description and the ask in `instructions`; `Belongs:` and `Does not belong:` texts as `criteria`.
22. `it_should_put_the_whole_prompt_in_instructions_without_belongs_lines`: prompt without those lines → whole AI prompt in `instructions`, `criteria` None.
23. `it_should_use_the_saved_prompt_whole_when_it_has_no_rules_heading`: saved prompt without `Rules:` → whole saved prompt in each question.
24. `it_should_suffix_colliding_question_keys`: "AI News" and "AI news" → `ai_news` and `ai_news_2`.
25. `it_should_ask_a_refused_question_alone_and_store_the_others`: main request answers `sicilian` 0.91 and `tech` refusal → `sicilian` verdict stored, second request has `tech` only; refused again → Retrying with 1 attempt, no `failed` verdict.
26. `it_should_fall_back_per_category_when_the_decision_request_is_rejected`: fake returns `DecisionCallRejected` for the multi-category request → one request per category, same run, verdicts stored, no retry without thinking.
27. `it_should_count_a_rejected_single_decision_request_as_a_failed_attempt`: one pending category, fake returns `DecisionCallRejected` → Retrying with 1 attempt, category pending, no `failed` verdict.
28. `it_should_give_up_on_the_eleventh_failed_decision_categorization`: 10 failed attempts, single category rejected → Failed, `failed` verdict, not in the category.
29. `it_should_wait_when_openrouter_is_unavailable_for_categorization`: fake `unreachable()` on find and a `DecisionEngineUnavailable` reply on decide in another case → no verdict stored, status and attempts unchanged, `RetryAt` +6h.
30. `it_should_wait_when_the_decision_model_isnt_listed`: fake lists another model → no decide call, status and attempts unchanged, `RetryAt` +6h.
31. `it_should_count_a_decision_server_fault_as_a_failed_attempt`: fake returns a plain error (429/503) → Retrying with 1 attempt.
32. `it_should_log_the_decision_verdict_with_its_probability`: captured info lines include the video, category, `yes` and `0.97`, and the call's tokens.

Web `web/src/components/AiSettingsView.test.tsx`:
33. `it hides the decision engine option without an OpenRouter key`: saved chat, `openrouter_available` false → no "Decision model" option.
34. `it saves the decision engine and picked model and shows its settings`: with a key, selects "Decision model", picks `nace-ai/drex-max-v2` and saves → PATCH sends `categorization_engine` `decisions` and `openrouter_categorization_model` `nace-ai/drex-max-v2`; card shows Model, Threshold, Prompt and hides the chat provider's model, effort, Advanced and thinking.
35. `it shows the daemon message when saving decisions without a model`: selects "Decision model" with no saved model and activates "Save changes"; PATCH answered 400 `Pick a decision model` → bar says `Pick a decision model`.
36. `it lists OpenRouter decision models with a placeholder when none is saved`: `GET /api/llm/openrouter` lists models, saved model `null` → list in order with `Pick a model` selected.
37. `it marks a saved decision model not listed as (not available)`: saved unknown id shown at the end `(not available)` and selected.
38. `it shows a text field for the decision model when the OpenRouter check fails`: failed check → text field holding the saved model, empty when none is saved.
39. `it saves only the changed threshold and rejects one out of range`: 0.7 patches only `openrouter_categorization_threshold`; 1.5 stops the save with `Threshold must be between 0 and 1 (got 1.5)`.
40. `it says the key isn't set when the decisions engine is saved without one`: decisions saved, `openrouter_available` false → notice `Decision models need an API key. Set YARRTUBE_OPENROUTER_API_KEY and restart yarrtube.` and only "Chat model".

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

`SqliteVideoCategoryVerdictRepository`:
19. `it_should_round_trip_the_probability_and_keep_the_reason_null`: a decision verdict saves probability `0.97` with `reason` `None` and reads back unchanged; a chat verdict keeps `probability` `None`.
20. `it_should_read_only_verdicts_with_a_probability`: `find_with_probability()` returns decision verdicts and excludes chat, failed and user verdicts.
