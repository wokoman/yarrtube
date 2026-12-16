## MODIFIED Requirements

### Requirement: Preferences And Their Defaults
The daemon SHALL keep one set of preferences: `categories_enabled`, `home_show_new_for_you`, `home_show_continue_watching`, `home_show_categories`, `home_show_quick_watches` and `home_show_latest`, each a boolean that defaults to `true`; `theme`, either `"light"` or `"dark"`, that defaults to `"light"`; `ai_enabled`, `summaries_enabled` and `categorization_enabled`, booleans that default to `false`; `ai_provider`, `"ollama"`, `"anthropic"` or `"openai"`, that defaults to `"ollama"`; `ollama_url`, an http(s) URL that defaults to unset (`null`); `summaries_model`, defaulting to `"qwen3:4b"`; `summaries_context_length`, defaulting to `12288`; `summaries_temperature`, defaulting to `0.3`; `summaries_thinking`, defaulting to `true`; and `summaries_prompt`, defaulting to the summary prompt shipped with the running version (`prompts/summaries/v3.md`), read alongside `summaries_prompt_is_default`; `categorization_model`, defaulting to `"qwen3:4b"`; `categorization_context_length`, defaulting to Auto (see "Auto Categorization Context Length"), read alongside `categorization_context_length_is_auto`; `categorization_temperature`, defaulting to `0`; `categorization_thinking`, defaulting to `true`; and `categorization_prompt`, defaulting to the categorization prompt shipped with the running version (`prompts/categorization/v2-batch.md`), read alongside `categorization_prompt_is_default`; `anthropic_summaries_model` and `anthropic_categorization_model`, defaulting to `"claude-haiku-5-5"`; `anthropic_summaries_effort` and `anthropic_categorization_effort`, defaulting to `"low"`; `openai_summaries_model`, `openai_categorization_model` and `openai_tagging_model`, defaulting to unset (`null`); and `openai_summaries_effort`, `openai_categorization_effort` and `openai_tagging_effort`, defaulting to `"low"`. Every preference SHALL be read alongside `anthropic_available` (see "Anthropic Availability") and `openai_available` (see "OpenAI-Compatible Availability"). A preference never saved SHALL read as its default, including after an upgrade that adds a new preference. A stored `theme` that is neither `"light"` nor `"dark"` SHALL read as `"light"`.

#### Scenario: Fresh install
- **WHEN** no preferences have been saved and no category has an AI prompt
- **THEN** every display boolean preference reads as `true`, `theme` reads as `"light"`, `ai_enabled`, `summaries_enabled` and `categorization_enabled` read as `false`, `ai_provider` reads as `"ollama"`, `ollama_url` reads as `null`, the summary settings read as `qwen3:4b`, `12288`, `0.3`, thinking on and the shipped prompt, the categorization settings read as `qwen3:4b`, `4096` with `categorization_context_length_is_auto` `true`, `0`, thinking on and the shipped prompt, both Anthropic models read as `claude-haiku-5-5` with effort `low`, and the three OpenAI-compatible models read as `null` with effort `low`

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

#### Scenario: Upgrading from a version without providers
- **WHEN** preferences were saved by a version with AI on and an Ollama URL but no `ai_provider`
- **THEN** the saved preferences keep their values, `ai_provider` reads as `"ollama"` and AI keeps running on Ollama

#### Scenario: Upgrading from a version without new for you
- **WHEN** preferences were saved by a version that had no `home_show_new_for_you`
- **THEN** the saved preferences keep their values and `home_show_new_for_you` reads as `true`

#### Scenario: Upgrading from a version without the OpenAI-compatible provider
- **WHEN** preferences were saved by a version with Anthropic settings but no OpenAI-compatible ones
- **THEN** the saved preferences keep their values and every OpenAI-compatible preference reads as its default

#### Scenario: Turning new for you off
- **WHEN** a client sends `PATCH /api/preferences` with only `home_show_new_for_you` `false`
- **THEN** the daemon responds with HTTP status 200 and `home_show_new_for_you` `false`, and every other preference is unchanged

### Requirement: AI Provider Preference
`ai_provider` SHALL be `"ollama"`, `"anthropic"` or `"openai"`, else rejected with HTTP status 400 and the message `AI provider must be "ollama", "anthropic" or "openai" (got "<value>")`. Saving `"anthropic"` while `anthropic_available` is `false` SHALL be rejected with HTTP status 400 and the message `Set YARRTUBE_ANTHROPIC_API_KEY to use Anthropic`. Saving `"openai"` while `openai_available` is `false` SHALL be rejected with HTTP status 400 and the message `Set YARRTUBE_OPENAI_API_URL to use an OpenAI-compatible server`. Every AI feature SHALL run on the saved provider.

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

## ADDED Requirements

### Requirement: OpenAI-Compatible Availability
`openai_available` SHALL read as `true` when the daemon has an OpenAI-compatible server URL (see `llm-connection`) and `false` otherwise. It SHALL be read-only: a `PATCH /api/preferences` that sends it SHALL ignore it.

#### Scenario: URL set
- **WHEN** the daemon runs with `YARRTUBE_OPENAI_API_URL` set and a client requests `GET /api/preferences`
- **THEN** `openai_available` is `true` and no field holds the key

#### Scenario: Sent by a client
- **WHEN** no URL is set and a client sends `PATCH /api/preferences` with `openai_available` `true`
- **THEN** the daemon responds with HTTP status 200 and `openai_available` `false`

### Requirement: OpenAI-Compatible Generation Settings
`openai_summaries_model`, `openai_categorization_model` and `openai_tagging_model` SHALL be `null` or non-blank names of at most 200 characters, else rejected with HTTP status 400 and `Summary model must be named (got "<value>")`, `Categorization model must be named (got "<value>")` or `Tagging model must be named (got "<value>")`. Saving them SHALL NOT change the Ollama or Anthropic settings, and the reverse. With `ai_provider` `"openai"` and AI on, a feature that is on SHALL have its model set: a save that leaves it `null` SHALL be rejected with HTTP status 400 and the message `Pick an OpenAI-compatible model for <feature>`, where `<feature>` is `summaries`, `categorization` or `tagging`.

#### Scenario: Saving settings
- **WHEN** a client sends `PATCH /api/preferences` with `openai_summaries_model` `"deepseek-v4.1-flash"` and `openai_categorization_effort` `"medium"`
- **THEN** the daemon responds with HTTP status 200 and those values, and `summaries_model` and `anthropic_summaries_model` are unchanged

#### Scenario: Blank model
- **WHEN** a client sends `PATCH /api/preferences` with `openai_tagging_model` `""`
- **THEN** the daemon responds with HTTP status 400 and the message `Tagging model must be named (got "")`

#### Scenario: AI on without a model
- **WHEN** the URL is set, summaries and tagging are on, `openai_tagging_model` is `null`, and a client sends `PATCH /api/preferences` with `ai_provider` `"openai"`, `ai_enabled` `true` and `openai_summaries_model` `"deepseek-v4.1-flash"`
- **THEN** the daemon responds with HTTP status 400 and the message `Pick an OpenAI-compatible model for tagging`, and nothing is saved

#### Scenario: Feature off needs no model
- **WHEN** the URL is set, only summaries are on, and a client sends `PATCH /api/preferences` with `ai_provider` `"openai"`, `ai_enabled` `true`, `tagging_enabled` `false` and `openai_summaries_model` `"deepseek-v4.1-flash"`
- **THEN** the daemon responds with HTTP status 200

### Requirement: OpenAI-Compatible Effort
`openai_summaries_effort`, `openai_categorization_effort` and `openai_tagging_effort` SHALL be `"low"`, `"medium"` or `"high"`, else rejected with HTTP status 400 and the message `Effort must be "low", "medium" or "high" (got "<value>")`.

#### Scenario: Unknown effort
- **WHEN** a client sends `PATCH /api/preferences` with `openai_summaries_effort` `"max"`
- **THEN** the daemon responds with HTTP status 400 and the message `Effort must be "low", "medium" or "high" (got "max")`
