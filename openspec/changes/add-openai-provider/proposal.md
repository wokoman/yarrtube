# Proposal

## Why

AI features run on a user-hosted Ollama server or on Anthropic's API. Many
users have models only behind an OpenAI-compatible endpoint
(`/v1/chat/completions` + `/v1/models`): OpenRouter, vLLM, LM Studio, the
llama.cpp server, LiteLLM and most company gateways. Neither current provider
speaks that API, and a Claude subscription can't be used outside Anthropic's
own apps. A third provider for any OpenAI-compatible server opens AI features
to all of them with one adapter. See sergigp/yarrtube#230.

## What Changes

- **Provider choice.** `ai_provider` gains `openai`. One provider still serves
  every AI feature, and the model is still chosen per feature.
- **Server from the environment.** `YARRTUBE_OPENAI_API_URL` is the server's
  OpenAI base URL, `/v1` included (e.g. `https://openrouter.ai/api/v1`).
  `YARRTUBE_OPENAI_API_KEY` is optional, since local servers often take none;
  when set, it's sent as a bearer token. The key is never stored, accepted over
  HTTP, returned or logged.
  - A read-only `openai_available` preference tells the web UI whether a URL
    is set. Without one, the provider is not offered.
  - Picking `openai`, or turning AI on with it, while no URL is set is
    rejected.
- **Separate settings.** New per-feature settings, kept apart from Ollama's
  and Anthropic's:
  - `openai_summaries_model`, `openai_categorization_model`,
    `openai_tagging_model`, with no default (`null`): model ids depend on the
    server.
  - `openai_summaries_effort`, `openai_categorization_effort`,
    `openai_tagging_effort`, `low`/`medium`/`high`, default `low`.
  - Turning AI on with `openai`, or saving `openai` with AI on, is rejected
    while a feature that's on has no model picked.
  - Prompts stay shared between providers.
- **Calls.** `POST {url}/chat/completions` with the model, a system and a user
  message, `max_completion_tokens`, `reasoning_effort`, and for categorization
  and tagging the answer's JSON schema as
  `response_format: {type: json_schema, strict: true}`. No temperature and no
  context length.
  - The context used for the input budget is the model's context window from
    the model list (`max_input_tokens` or `context_length`), capped at 131072;
    when the server lists none, the cap is used.
  - The categorizer's "retry without thinking" step never applies.
- **Model list.** `GET /api/llm/openai` lists the server's models, from
  `GET {url}/models`, sorted by id.
  - A saved model id the server no longer lists shows `(not available)` in the
    picker.
  - Before a run, a model that isn't listed makes the run wait 6 hours, as an
    uninstalled Ollama model does.
- **Errors reuse the existing retry strategy.** Each outcome maps to an
  existing class:
  - Re-queue in 6 hours without spending an attempt: can't connect, 401, 402,
    403, 404, no URL set, no model picked.
  - Server fault, a failed attempt that never leads to Failed on its own: 408,
    429, 5xx, and a 200 whose body holds an `error`.
  - Rejected call: `finish_reason: length`, `finish_reason: content_filter` or
    a `refusal`, any other 4xx (refused as too long on 413 or when it says the
    context length is exceeded), an empty answer. A server that rejects
    `json_schema` lands here, with no prompt-only fallback.
- **Failed resets.** Changing the provider or any OpenAI-compatible summary,
  categorization or tagging setting resets Failed summaries, `failed` verdicts
  and Failed taggings, as Anthropic's settings do.
- **AI page.** The "Provider" card offers "OpenAI-compatible" next to Ollama
  and Anthropic when a URL is set, with "Test connection". Each feature card
  shows "Model" (the server's list) and "Effort" for it.
- **Docs.** `doc/INSTALLATION.md` (the env vars), `doc/AI.md` (the provider,
  error mapping) and `doc/ARCHITECTURE.md`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `llm-connection`: the OpenAI-compatible server from the environment, its
  check at `GET /api/llm/openai`, its call outcomes and request shape.
- `preferences`: `openai` as a provider, `openai_available`, the six
  OpenAI-compatible settings and their validation.
- `ai-settings-ui`: the third provider choice, its connection test, model
  picker and effort.
- `video-summaries`: "Summary Settings Sent To An OpenAI-Compatible Server";
  "Ollama Unavailable" and "Failed Summaries Reset" cover it.
- `video-categorization`: "Categorization Request Settings For An
  OpenAI-Compatible Server"; unavailability, resets and "no retry without
  thinking" cover it.
- `video-tagging`: the tagging call and the reset of Failed taggings cover it.
- `video-retries`: "What Counts As A Failed Attempt" and "Waiting For Ollama"
  cover its outcomes.

## Impact

- Rust domain:
  - `domain/llm_server`: `LlmConnection::OpenAi`; `ReadLlmServerError::NotConfigured` names its provider
  - `domain/preferences`: `AiProvider::OpenAi`, `OpenAiSettings`, `ProviderAvailability` replacing the `anthropic_available` bool
  - `SummaryCall`, `CategorizationCall`, `TaggingCall` gain `openai` constructors; `VideoSummarizer`, `VideoCategorizer`, `VideoTagger`, `PreferencesUpdater`, `PreferencesSearcher`, `LlmServerSearcher`
- Rust infrastructure:
  - new `OpenAiLlmServerRepository` (raw `reqwest`, as for Anthropic)
  - `RoutingLlmServerRepository` routes `OpenAi`
  - the stored preferences JSON gains keys, so no SQL migration is needed
  - composition root and `serve.rs`: `YARRTUBE_OPENAI_API_URL`, `YARRTUBE_OPENAI_API_KEY`
- HTTP: `GET /api/llm/openai`; preferences DTOs.
- Web: `api/types.ts`, `api/client.ts`, `api/queries.ts`, the fixture builders, `AiSettingsView.tsx`, `lib/aiSettingsForm.ts` and their tests.
- e2e: an OpenAI stub (`e2e-tests/openai-stub.js`) behind every daemon, and one scenario that tests the connection and saves the provider, for the route-coverage reporter.
- Contract suite: one ignored test against a real server (lists models, one tiny call), run by `--contract` when `YARRTUBE_OPENAI_API_URL` and `YARRTUBE_OPENAI_CONTRACT_MODEL` are set.
- Cost: none unless the user picks the provider.

```mermaid
---
title: Modules the change touches (green new, yellow changed, plain unchanged callers)
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph web[Web]
    UI[AiSettingsView]:::changed
  end
  subgraph application[Application]
    HL[http/llm: /api/llm/openai]:::changed
    HP[http/preferences]:::changed
    T[summarize / categorize / tag tasks]
  end
  subgraph domain[Domain]
    P[Preferences + OpenAiSettings + ProviderAvailability]:::changed
    VS[VideoSummarizer]:::changed
    VC[VideoCategorizer]:::changed
    VT[VideoTagger]:::changed
    LS[LlmServerSearcher]:::changed
  end
  subgraph infrastructure[Infrastructure]
    R[RoutingLlmServerRepository]:::changed
    O[OpenAiLlmServerRepository]:::new
    SP[SqlitePreferencesRepository]:::changed
    S[serve.rs env]:::changed
  end
  UI --> HL
  UI --> HP
  HL --> LS --> R
  T --> VS --> R
  T --> VC --> R
  T --> VT --> R
  R --> O
  HP --> P --> SP
  S --> O
```
