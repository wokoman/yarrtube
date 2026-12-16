# Proposal

## Why

Categorization is the step small local models get wrong and cloud chat models
pay for in tokens and seconds. OpenRouter's Decisions API answers a typed
`noul` question with a calibrated probability and no generated text: one
request covers every pending category, and the eval's pick passed all 9
categories at threshold 0.55 (5 wrong, 10 missed) against Haiku low's 8 of 9
(6 wrong, 8 missed), for $0.0063 against $0.031 per 58 videos (see
`evals/categories/decisions.md`).

## What Changes

- **Optional decision engine for categorization.** A new `categorization_engine`
  preference, `"chat"` (default) or `"decisions"`, separate from `ai_provider`:
  summaries, tagging and chat categorization keep running on Ollama or
  Anthropic; only categorization can use the Decisions API.
- **OpenRouter key from the environment.** `YARRTUBE_OPENROUTER_API_KEY` at
  startup; never stored, accepted over HTTP, returned or logged. Read-only
  `openrouter_available` tells the UI whether it is set. Saving the decisions
  engine without a key is rejected; a saved engine whose key is removed waits
  6 hours per attempt like Anthropic being unavailable.
- **Decision settings.** No default decision model: `openrouter_categorization_model`
  defaults to `null` and the user picks one in the model list; saving the
  decisions engine, or turning categorization on with it, while no model is set
  is rejected with `Pick a decision model`. `openrouter_categorization_threshold`
  is a number 0 to 1, default 0.55 from the eval. Changing the engine, model or
  threshold resets `failed` verdicts like other categorization settings. The
  eval's pick stays only in `evals/categories/decisions.md`.
- **Model list.** `GET /api/llm/openrouter` lists OpenRouter's decision models
  (`GET /api/v1/models?output_modalities=decisions`), with the same 404/502
  errors and `(not available)` picker handling as Anthropic's.
- **Decision calls.** One `POST /api/v1/decisions` per video: `state` is the
  video details (title, channel, minutes, chapters, summary) and `questions`
  holds one `noul` per pending category keyed by its slug. `instructions` is
  the shared categorization rules (the saved categorization prompt's `Rules:`
  text, else the whole prompt) plus the category's AI prompt, with
  `criteria.true`/`criteria.false` from its `Belongs:` / `Does not belong:`
  lines when present, else the prompt as instructions. No temperature,
  context length, thinking, effort, output cap or JSON schema.
- **Verdicts.** A `noul` probability at or above the threshold is `yes`, below
  is `no`; the probability is stored in a new nullable `probability REAL`
  column on `video_category_verdicts` (migration
  `0040_verdict_probability.sql`), not as text in `reason`; `reason` stays
  empty for decision verdicts. A question answered `refusal` or missing is
  handled like an unusable chat answer: asked again alone in one more request,
  then retried on a later attempt.
- **Threshold re-score.** When `openrouter_categorization_threshold` changes,
  every stored decision verdict (one with a probability) is re-scored at once
  from its probability with no API calls, and the videos whose verdict changed
  move in or out of the category immediately. `failed` verdicts are still reset
  as for any categorization setting change.
- **Errors reuse the retry strategy.** Unavailable, wait 6 hours without
  spending an attempt: no key, can't connect, 401/403, 402 budget, 404 model
  not listed, saved model not among the listed decision models. Server fault:
  429 and 5xx. Rejected call: any other 400, a lost connection mid-request, an
  unusable answer, or an individual question refused. Decisions calls never
  retry without thinking.
- **AI page.** The Categorization card gains an engine choice, "Chat model" or
  "Decision model" (shown while `openrouter_available`, or when decisions is
  saved without a key, with the key notice). With decisions selected the card
  shows "Model" (the OpenRouter decision list, or a text field when unknown),
  "Threshold" and the "Prompt" disclosure, and hides the chat provider's
  model, effort, context length, temperature and thinking.
- **Docs.** `doc/INSTALLATION.md` (the env var), `doc/AI.md` (decision engine,
  model, threshold, cost) and `doc/ARCHITECTURE.md` (the decisions port and
  adapter).

## Capabilities

### New Capabilities

### Modified Capabilities

- `llm-connection`: the OpenRouter key, the decision model list check and its
  errors, decisions call outcomes and request shape.
- `preferences`: `categorization_engine`, `openrouter_available`, the OpenRouter
  decision settings and their validation; defaults and failed resets.
- `video-categorization`: the engine choice, what the decision engine is
  asked, decision verdicts (probability column, threshold, immediate re-score
  on threshold change), decision failures and waits, failed resets and
  logging.
- `ai-settings-ui`: the engine choice, the decision model picker, the
  threshold field and what the Categorization card hides while decisions is
  selected.
- `video-retries`: "What Counts As A Failed Attempt" and "Waiting For Ollama"
  cover the decision engine's outcomes.

## Impact

- Rust domain:
  - `domain/preferences`: `CategorizationEngine`, OpenRouter settings and
    availability, `Preferences`/`PreferencesChange`/`ResolvedPreferences`
  - `domain/decision_engine` (new): `DecisionModel`, `DecisionQuestion`,
    `DecisionState`, `DecisionReply`, `LlmConnection`-like error tag
  - `domain/video_category`: `CategorizationCall` gains the decision engine,
    `CategorizationQuestion` builds decision questions, `VideoCategoryVerdict`
    gains `probability: Option<f64>` and `decided`/`rescored`
  - `VideoCategorizer`: engine-based ask/fallback path
  - `VideoCategoryAssigner`: `rescore_decision_verdicts(threshold)` updates
    verdicts and category membership without API calls
  - `PreferencesUpdater`: gains `VideoCategoryAssigner` and re-scores stored
    decision verdicts when the threshold changes
- Rust infrastructure:
  - `OpenRouterDecisionsRepository` (raw `reqwest`), routed by the composition
    root next to the LLM repository
  - `migrations/0040_verdict_probability.sql`: nullable `probability REAL` on
    `video_category_verdicts`; stored preferences JSON gains keys (no SQL
    migration for preferences)
  - `serve.rs`: `YARRTUBE_OPENROUTER_API_KEY`, plus
    `YARRTUBE_OPENROUTER_API_URL` for tests
- HTTP:
  - `application/http/llm`: `GET /api/llm/openrouter`
  - preferences DTOs
- Web: `api/types.ts`, `api/queries.ts` (or client), `AiSettingsView.tsx`,
  `lib/aiSettingsForm.ts`, fixture builders and their tests
- Contract suite: one ignored test against the real OpenRouter Decisions API
  (lists decision models, one tiny `noul` call), run by `--contract` when the
  key is set
- Docs: `doc/INSTALLATION.md`, `doc/AI.md`, `doc/ARCHITECTURE.md`
- Out of scope: a Radius adapter (a separate change behind the same port)
- Cost: none unless the user selects the decision engine; calls are billed to
  the user's OpenRouter key (about $0.006 per 58 categorizations on the eval)

```mermaid
---
title: "Modules touched by adding the decision engine (green new, yellow changed, red removed, plain unchanged callers)"
---
flowchart LR
    classDef new fill:#d4f5d4,stroke:#2e7d32
    classDef changed fill:#fff1c2,stroke:#b58900
    classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4

    subgraph web["Web"]
        UI["AiSettingsView"]:::changed
        Form["aiSettingsForm"]:::changed
    end
    subgraph application["Application"]
        HL["http/llm (+ /api/llm/openrouter)"]:::changed
        HP["http/preferences"]:::changed
        T["categorize_video task"]
    end
    subgraph domain["Domain"]
        P["Preferences + CategorizationEngine"]:::changed
        VC["VideoCategorizer"]:::changed
        CQ["CategorizationQuestion"]:::changed
        DE["decision_engine types"]:::new
        VCV["VideoCategoryVerdict"]:::changed
    end
    subgraph infrastructure["Infrastructure"]
        R["OpenRouterDecisionsRepository"]:::new
        LR["RoutingLlmServerRepository"]
        SP["SqlitePreferencesRepository"]:::changed
        S["serve.rs env"]:::changed
    end
    UI --> HL
    UI --> HP
    UI --> Form
    T --> VC
    HP --> P --> SP
    VC --> CQ
    VC --> DE
    VC --> R
    VC --> LR
    S --> R
```
