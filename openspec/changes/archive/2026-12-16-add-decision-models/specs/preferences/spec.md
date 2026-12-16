## MODIFIED Requirements

### Requirement: Preferences And Their Defaults
The daemon SHALL keep one set of preferences: `categories_enabled`, `home_show_new_for_you`, `home_show_continue_watching`, `home_show_categories`, `home_show_quick_watches` and `home_show_latest`, each a boolean that defaults to `true`; `theme`, either `"light"` or `"dark"`, that defaults to `"light"`; `ai_enabled`, `summaries_enabled`, `categorization_enabled` and `categorization_without_summary`, booleans that default to `false`; `ai_provider`, `"ollama"`, `"anthropic"` or `"openai"`, that defaults to `"ollama"`; `ollama_url`, an http(s) URL that defaults to unset (`null`); `summaries_model`, defaulting to `"qwen3:4b"`; `summaries_context_length`, defaulting to `12288`; `summaries_temperature`, defaulting to `0.3`; `summaries_thinking`, defaulting to `true`; and `summaries_prompt`, defaulting to the summary prompt shipped with the running version (`prompts/summaries/v3.md`), read alongside `summaries_prompt_is_default`; `categorization_model`, defaulting to `"qwen3:4b"`; `categorization_context_length`, defaulting to Auto (see "Auto Categorization Context Length"), read alongside `categorization_context_length_is_auto`; `categorization_temperature`, defaulting to `0`; `categorization_thinking`, defaulting to `true`; and `categorization_prompt`, defaulting to the categorization prompt shipped with the running version (`prompts/categorization/v2-batch.md`), read alongside `categorization_prompt_is_default`; `anthropic_summaries_model` and `anthropic_categorization_model`, defaulting to `"claude-haiku-5-5"`; `anthropic_summaries_effort` and `anthropic_categorization_effort`, defaulting to `"low"`; `openai_summaries_model`, `openai_categorization_model` and `openai_tagging_model`, defaulting to unset (`null`); and `openai_summaries_effort`, `openai_categorization_effort` and `openai_tagging_effort`, defaulting to `"low"`; `categorization_engine`, either `"chat"` or `"decisions"`, that defaults to `"chat"`; `openrouter_categorization_model`, defaulting to unset (`null`); and `openrouter_categorization_threshold`, a number from 0 to 1 that defaults to `0.55`. Every preference SHALL be read alongside `anthropic_available`, `openai_available` and `openrouter_available` (see "Anthropic Availability", "OpenAI-Compatible Availability" and "OpenRouter Availability"). A preference never saved SHALL read as its default, including after an upgrade that adds a new preference. A stored `theme` that is neither `"light"` nor `"dark"` SHALL read as `"light"`.

#### Scenario: Fresh install
- **WHEN** no preferences have been saved and no category has an AI prompt
- **THEN** every display boolean preference reads as `true`, `theme` reads as `"light"`, `ai_enabled`, `summaries_enabled`, `categorization_enabled` and `categorization_without_summary` read as `false`, `ai_provider` reads as `"ollama"`, `ollama_url` reads as `null`, the summary settings read as `qwen3:4b`, `12288`, `0.3`, thinking on and the shipped prompt, the categorization settings read as `qwen3:4b`, `4096` with `categorization_context_length_is_auto` `true`, `0`, thinking on and the shipped prompt, both Anthropic models read as `claude-haiku-5-5` with effort `low`, and the three OpenAI-compatible models read as `null` with effort `low`, `categorization_engine` reads as `"chat"`, `openrouter_categorization_model` reads as `null` and `openrouter_categorization_threshold` reads as `0.55`

#### Scenario: Preferences survive a restart
- **WHEN** `categories_enabled` is saved as `false` and the daemon restarts
- **THEN** `categories_enabled` reads as `false`

#### Scenario: Upgrading from a version without a theme
- **WHEN** preferences were saved by a version that had no `theme` preference
- **THEN** the saved preferences keep their values and `theme` reads as `"light"`

#### Scenario: Upgrading from a version without AI preferences
- **WHEN** preferences were saved by a version that had no AI preferences
- **THEN** the saved preferences keep their values and every AI, summary and categorization preference reads as its default

#### Scenario: Upgrading from a version without the categorization generation settings
- **WHEN** preferences were saved by a version that had `categorization_model` but no context length, temperature or thinking for categorization
- **THEN** the saved preferences keep their values, the context length reads as Auto, and temperature and thinking read as `0` and `true`, not the summary defaults

#### Scenario: Upgrading from a version without categorization without summary
- **WHEN** preferences were saved by a version that had no `categorization_without_summary`
- **THEN** the saved preferences keep their values and `categorization_without_summary` reads as `false`

#### Scenario: Upgrading from a version without providers
- **WHEN** preferences were saved by a version with AI on and an Ollama URL but no `ai_provider`
- **THEN** the saved preferences keep their values, `ai_provider` reads as `"ollama"` and AI keeps running on Ollama

#### Scenario: Upgrading from a version without the decision engine
- **WHEN** preferences were saved by a version that had no `categorization_engine`
- **THEN** the saved preferences keep their values, `categorization_engine` reads as `"chat"`, `openrouter_categorization_model` reads as `null` and `openrouter_categorization_threshold` reads as `0.55`

#### Scenario: Upgrading from a version without new for you
- **WHEN** preferences were saved by a version that had no `home_show_new_for_you`
- **THEN** the saved preferences keep their values and `home_show_new_for_you` reads as `true`

#### Scenario: Upgrading from a version without the OpenAI-compatible provider
- **WHEN** preferences were saved by a version with Anthropic settings but no OpenAI-compatible ones
- **THEN** the saved preferences keep their values and every OpenAI-compatible preference reads as its default

#### Scenario: Turning new for you off
- **WHEN** a client sends `PATCH /api/preferences` with only `home_show_new_for_you` `false`
- **THEN** the daemon responds with HTTP status 200 and `home_show_new_for_you` `false`, and every other preference is unchanged

### Requirement: Categorization Settings
`categorization_model` SHALL be a non-blank name of at most 200 characters, else rejected with `Categorization model must be named (got "<value>")`. `categorization_context_length` SHALL be an integer from 1024 to 131072, else rejected with `Context length must be between 1024 and 131072 (got <value>)`. `categorization_temperature` SHALL be a number from 0 to 2, else rejected with `Temperature must be between 0 and 2 (got <value>)`. `categorization_prompt` SHALL be free text that is not blank, else rejected with `Categorization prompt must not be empty`; it has no sections or variables. `categorization_without_summary` SHALL be a boolean. Each rejection is HTTP status 400. Changing a categorization setting SHALL NOT affect summaries. Changing any categorization setting other than `categorization_enabled` and `categorization_without_summary` (the engine and the decision settings included) SHALL reset failed categorizations (see "Failed Verdicts Reset" in `video-categorization`).

#### Scenario: Saving categorization settings
- **WHEN** a client sends `PATCH /api/preferences` with `categorization_enabled` `true`, `categorization_model` `"gemma3:4b"`, `categorization_context_length` `8192`, `categorization_temperature` `0.5`, `categorization_thinking` `false` and `categorization_prompt` `"Answer yes or no."`, AI being on
- **THEN** the daemon responds with HTTP status 200 and those values, with `categorization_prompt_is_default` `false`

#### Scenario: Saving categorization without summary
- **WHEN** a client sends `PATCH /api/preferences` with only `categorization_without_summary` `true`
- **THEN** the daemon responds with HTTP status 200 and `categorization_without_summary` `true`, and every other preference is unchanged

#### Scenario: Categorization without summary not a boolean
- **WHEN** a client sends `PATCH /api/preferences` with `categorization_without_summary` `"yes"`
- **THEN** the daemon responds with HTTP status 400 and nothing is saved

#### Scenario: Categorization without summary turned on after a failure
- **WHEN** a video's categorization is Failed with a `failed` verdict and a client saves `categorization_without_summary` `true`
- **THEN** the video's categorization stays Failed and the `failed` verdict is kept

#### Scenario: Blank model
- **WHEN** a client sends `PATCH /api/preferences` with `categorization_model` `"  "`
- **THEN** the daemon responds with HTTP status 400 and the message `Categorization model must be named (got "  ")`

#### Scenario: Context length out of range
- **WHEN** a client sends `PATCH /api/preferences` with `categorization_context_length` `512`
- **THEN** the daemon responds with HTTP status 400 and the message `Context length must be between 1024 and 131072 (got 512)`

#### Scenario: Temperature out of range
- **WHEN** a client sends `PATCH /api/preferences` with `categorization_temperature` `2.5`
- **THEN** the daemon responds with HTTP status 400 and the message `Temperature must be between 0 and 2 (got 2.5)`

#### Scenario: Blank prompt
- **WHEN** a client sends `PATCH /api/preferences` with `categorization_prompt` `"  "`
- **THEN** the daemon responds with HTTP status 400 and the message `Categorization prompt must not be empty`

#### Scenario: Summaries left alone
- **WHEN** a video's summary is Failed and a client changes `categorization_model`
- **THEN** the video's summary stays Failed

#### Scenario: Thinking changed after a failure
- **WHEN** a video's categorization is Failed with a `failed` verdict and a client changes `categorization_thinking`
- **THEN** the video's categorization is Pending and the `failed` verdict is deleted

### Requirement: AI Provider Preference
`ai_provider` SHALL be `"ollama"`, `"anthropic"` or `"openai"`, else rejected with HTTP status 400 and the message `AI provider must be "ollama", "anthropic" or "openai" (got "<value>")`. Saving `"anthropic"` while `anthropic_available` is `false` SHALL be rejected with HTTP status 400 and the message `Set YARRTUBE_ANTHROPIC_API_KEY to use Anthropic`. Saving `"openai"` while `openai_available` is `false` SHALL be rejected with HTTP status 400 and the message `Set YARRTUBE_OPENAI_API_URL to use an OpenAI-compatible server`. Summaries, tagging and categorization with the `"chat"` engine SHALL run on the saved provider; categorization with the `"decisions"` engine SHALL ignore it.

#### Scenario: Choosing Anthropic
- **WHEN** a key is set and a client sends `PATCH /api/preferences` with `ai_provider` `"anthropic"`
- **THEN** the daemon responds with HTTP status 200 and `ai_provider` `"anthropic"`

#### Scenario: Anthropic without a key
- **WHEN** no key is set and a client sends `PATCH /api/preferences` with `ai_provider` `"anthropic"`
- **THEN** the daemon responds with HTTP status 400 and the message `Set YARRTUBE_ANTHROPIC_API_KEY to use Anthropic`, and nothing is saved

#### Scenario: Choosing an OpenAI-compatible server
- **WHEN** `YARRTUBE_OPENAI_API_URL` is set and a client sends `PATCH /api/preferences` with `ai_provider` `"openai"` while AI is off
- **THEN** the daemon responds with HTTP status 200 and `ai_provider` `"openai"`

#### Scenario: OpenAI-compatible without a URL
- **WHEN** no URL is set and a client sends `PATCH /api/preferences` with `ai_provider` `"openai"`
- **THEN** the daemon responds with HTTP status 400 and the message `Set YARRTUBE_OPENAI_API_URL to use an OpenAI-compatible server`, and nothing is saved

#### Scenario: Unknown provider
- **WHEN** a client sends `PATCH /api/preferences` with `ai_provider` `"gemini"`
- **THEN** the daemon responds with HTTP status 400 and the message `AI provider must be "ollama", "anthropic" or "openai" (got "gemini")`

#### Scenario: Key removed after choosing Anthropic
- **WHEN** `ai_provider` `"anthropic"` was saved and the daemon restarts without a key
- **THEN** `ai_provider` still reads as `"anthropic"`, `anthropic_available` as `false`, and AI steps wait as when Anthropic is unavailable

#### Scenario: URL removed after choosing an OpenAI-compatible server
- **WHEN** `ai_provider` `"openai"` was saved and the daemon restarts without a URL
- **THEN** `ai_provider` still reads as `"openai"`, `openai_available` as `false`, and AI steps wait as when the provider is unavailable

#### Scenario: Decisions engine keeps the chat provider
- **WHEN** `ai_provider` is `"ollama"` and `categorization_engine` is `"decisions"`
- **THEN** summaries and tagging run on Ollama, and categorization runs on OpenRouter

## ADDED Requirements

### Requirement: Categorization Engine Preference
`categorization_engine` SHALL be `"chat"` or `"decisions"`, else rejected with HTTP status 400 and the message `Categorization engine must be "chat" or "decisions" (got "<value>")`. Saving `"decisions"` while `openrouter_available` is `false` SHALL be rejected with HTTP status 400 and the message `Set YARRTUBE_OPENROUTER_API_KEY to use decision models`. Saving `"decisions"` also needs a decision model set (see "OpenRouter Categorization Settings"). Turning the engine on SHALL NOT require an Ollama URL or an Anthropic key, and saving `"chat"` SHALL NOT require an OpenRouter key.

#### Scenario: Choosing decisions
- **WHEN** a key is set and a client sends `PATCH /api/preferences` with `categorization_engine` `"decisions"` and `openrouter_categorization_model` `"nace-ai/drex-max-v2"`
- **THEN** the daemon responds with HTTP status 200, `categorization_engine` reads `"decisions"` and `openrouter_categorization_model` reads `"nace-ai/drex-max-v2"`

#### Scenario: Decisions without a key
- **WHEN** no OpenRouter key is set and a client sends `PATCH /api/preferences` with `categorization_engine` `"decisions"` and `openrouter_categorization_model` `"nace-ai/drex-max-v2"`
- **THEN** the daemon responds with HTTP status 400 and the message `Set YARRTUBE_OPENROUTER_API_KEY to use decision models`, and nothing is saved

#### Scenario: Unknown engine
- **WHEN** a client sends `PATCH /api/preferences` with `categorization_engine` `"magic"`
- **THEN** the daemon responds with HTTP status 400 and the message `Categorization engine must be "chat" or "decisions" (got "magic")`

#### Scenario: Key removed after choosing decisions
- **WHEN** `categorization_engine` `"decisions"` was saved and the daemon restarts without a key
- **THEN** `categorization_engine` still reads as `"decisions"`, `openrouter_available` as `false`, and categorizations wait as when the decision engine is unavailable

### Requirement: OpenRouter Availability
`openrouter_available` SHALL read as `true` when the daemon has an OpenRouter key (see `llm-connection`) and `false` otherwise. It SHALL be read-only: a `PATCH /api/preferences` that sends it SHALL ignore it.

#### Scenario: Key set
- **WHEN** the daemon runs with `YARRTUBE_OPENROUTER_API_KEY` set and a client requests `GET /api/preferences`
- **THEN** `openrouter_available` is `true` and no field holds the key

#### Scenario: Sent by a client
- **WHEN** no key is set and a client sends `PATCH /api/preferences` with `openrouter_available` `true`
- **THEN** the daemon responds with HTTP status 200 and `openrouter_available` `false`

### Requirement: OpenRouter Categorization Settings
`openrouter_categorization_model` SHALL be `null` or a non-blank name of at most 200 characters, else rejected with HTTP status 400 and the message `Categorization model must be named (got "<value>")`. Saving `categorization_engine` `"decisions"`, or turning `categorization_enabled` on with it, or leaving categorization on with it, while the resulting `openrouter_categorization_model` is `null` SHALL be rejected with HTTP status 400 and the message `Pick a decision model`. `openrouter_categorization_threshold` SHALL be a number from 0 to 1, else rejected with HTTP status 400 and the message `Threshold must be between 0 and 1 (got <value>)`. Saving them SHALL NOT change the Ollama or Anthropic categorization settings, and the reverse. Changing the model or threshold SHALL reset failed categorizations (see "Failed Verdicts Reset" in `video-categorization`); a threshold change also re-scores stored decision verdicts at once (see "Decision Verdicts" in `video-categorization`).

#### Scenario: Saving decision settings
- **WHEN** a key is set and a client sends `PATCH /api/preferences` with `categorization_engine` `"decisions"`, `openrouter_categorization_model` `"nace-ai/drex-max-v2"` and `openrouter_categorization_threshold` `0.8`
- **THEN** the daemon responds with HTTP status 200 and those values, and `categorization_model` and `anthropic_categorization_model` are unchanged

#### Scenario: Blank decision model
- **WHEN** a client sends `PATCH /api/preferences` with `openrouter_categorization_model` `""`
- **THEN** the daemon responds with HTTP status 400 and the message `Categorization model must be named (got "")`

#### Scenario: Decisions without a model
- **WHEN** a key is set, `categorization_engine` is `"chat"` and `openrouter_categorization_model` is `null`, and a client sends `PATCH /api/preferences` with `categorization_engine` `"decisions"`
- **THEN** the daemon responds with HTTP status 400 and the message `Pick a decision model`, and nothing is saved

#### Scenario: Turning categorization on without a model
- **WHEN** a key is set, `categorization_engine` is `"decisions"`, categorization is off and `openrouter_categorization_model` is `null`, and a client sends `PATCH /api/preferences` with `categorization_enabled` `true`
- **THEN** the daemon responds with HTTP status 400 and the message `Pick a decision model`, and nothing is saved

#### Scenario: Clearing the decision model while categorization is off
- **WHEN** a key is set, `categorization_engine` is `"decisions"`, categorization is off and `openrouter_categorization_model` is `"nace-ai/drex-max-v2"`, and a client sends `PATCH /api/preferences` with `openrouter_categorization_model` `null`
- **THEN** the daemon responds with HTTP status 200 and `openrouter_categorization_model` `null`

#### Scenario: Threshold out of range
- **WHEN** a client sends `PATCH /api/preferences` with `openrouter_categorization_threshold` `1.5`
- **THEN** the daemon responds with HTTP status 400 and the message `Threshold must be between 0 and 1 (got 1.5)`

#### Scenario: Chat settings kept while on decisions
- **WHEN** `categorization_model` is `gemma3:4b`, the engine is switched to `"decisions"` with a model and back to `"chat"`
- **THEN** `categorization_model` reads as `gemma3:4b`
