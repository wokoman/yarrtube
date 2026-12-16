## MODIFIED Requirements

### Requirement: Provider Choice
While `anthropic_available` or `openai_available` is `true`, the "Provider" card SHALL offer an option card per available provider, set to the saved `ai_provider`:
- "Ollama", described "Runs on your own hardware. Free, private, slower on small machines."
- "Anthropic", while `anthropic_available`, described "Claude models in the cloud. Fast and accurate, billed per token to your API key."
- "OpenAI-compatible", while `openai_available`, described "Any server with an OpenAI-compatible API: OpenRouter, vLLM, LM Studio, LiteLLM."

Changing the choice SHALL be saved from the save bar as `ai_provider`. While neither is available, no choice SHALL show, unless a provider that isn't available is saved. Then the card SHALL say `Anthropic needs an API key. Set YARRTUBE_ANTHROPIC_API_KEY and restart yarrtube.` or `The OpenAI-compatible server needs a URL. Set YARRTUBE_OPENAI_API_URL and restart yarrtube.` and offer the available providers.

#### Scenario: No key
- **WHEN** `anthropic_available` and `openai_available` are `false` and the saved provider is Ollama
- **THEN** no provider choice is shown

#### Scenario: Switching to Anthropic
- **WHEN** `anthropic_available` is `true`, a user selects "Anthropic" and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `ai_provider` `"anthropic"` is sent, the Ollama URL field is hidden and the cards show the Anthropic settings

#### Scenario: Key removed
- **WHEN** the saved provider is `"anthropic"` and `anthropic_available` is `false`
- **THEN** the card says `Anthropic needs an API key. Set YARRTUBE_ANTHROPIC_API_KEY and restart yarrtube.` and offers "Ollama"

#### Scenario: Only the OpenAI-compatible server configured
- **WHEN** `openai_available` is `true` and `anthropic_available` is `false`
- **THEN** the card offers "Ollama" and "OpenAI-compatible", and not "Anthropic"

#### Scenario: Switching to an OpenAI-compatible server
- **WHEN** `openai_available` is `true`, a user selects "OpenAI-compatible", picks a model for each feature that's on and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with `ai_provider` `"openai"` and the picked models is sent, the Ollama URL field is hidden and the cards show the OpenAI-compatible settings

### Requirement: Effort Field
While Anthropic or the OpenAI-compatible provider is selected, the "Summaries" and "Categorization" cards SHALL each show "Effort" directly, as a segmented choice of "Low", "Medium" and "High" (accessible names "Summaries effort" and "Categorization effort"). It SHALL be filled with the card's saved effort for the selected provider and saved from the save bar as `anthropic_summaries_effort`, `anthropic_categorization_effort`, `openai_summaries_effort` or `openai_categorization_effort`.

#### Scenario: Changing effort
- **WHEN** Anthropic is selected and a user chooses "Low" in "Summaries effort" and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `anthropic_summaries_effort` `"low"` is sent

#### Scenario: Changing OpenAI-compatible effort
- **WHEN** the OpenAI-compatible provider is selected and a user chooses "High" in "Categorization effort" and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `openai_categorization_effort` `"high"` is sent

### Requirement: Tagging Section
The "Tagging" card SHALL have a "Tagging" switch beside its heading, filled with `tagging_enabled`, with the description "Tag new videos by mood and topic for the home's Just listen and Focus rows. One small call per video." It SHALL have "Model", disabled while tagging is off, listed as in "Model Picker", "Anthropic Model Picker" or "OpenAI-Compatible Model Picker" for the selected provider. Only while tagging is on, it SHALL show, with Ollama, "Context length" directly in the card, and with Anthropic or the OpenAI-compatible provider, "Effort" (accessible name "Tagging effort") as in "Effort Field". The whole card SHALL be disabled while "AI features" is off. Changes SHALL be saved from the save bar, sending only the changed fields, named "Tagging", "Tagging model", "Tagging context length" or "Tagging effort" in the bar.

#### Scenario: Fresh install with AI on
- **WHEN** a user turns "AI features" on with Ollama selected and nothing else saved
- **THEN** the "Tagging" switch is on, "Model" shows `qwen3:4b` and "Context length" shows `8192`

#### Scenario: Anthropic tagging settings
- **WHEN** Anthropic is selected and tagging is on
- **THEN** the card shows "Model" with `claude-haiku-5-5` selected and "Tagging effort" set to "Low", and no context length

#### Scenario: Saving the Anthropic tagging model
- **WHEN** Anthropic is selected, a user picks `claude-sonnet-5-5` in the Tagging "Model" and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `anthropic_tagging_model` `"claude-sonnet-5-5"` is sent and "Saved" shows

#### Scenario: Saving the OpenAI-compatible tagging model
- **WHEN** the OpenAI-compatible provider is selected, a user picks `glm-5.3-flash` in the Tagging "Model" and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `openai_tagging_model` `"glm-5.3-flash"` is sent

#### Scenario: Saving the Ollama context length
- **WHEN** Ollama is selected, a user changes the Tagging "Context length" to `4096` and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `tagging_context_length` `4096` is sent

#### Scenario: Turning tagging off
- **WHEN** a user turns "Tagging" off
- **THEN** the bar says "1 unsaved change" and names "Tagging", "Model" is disabled, and "Save changes" sends only `tagging_enabled` `false`

#### Scenario: AI off
- **WHEN** "AI features" is off
- **THEN** the whole "Tagging" card is disabled

#### Scenario: Categories off
- **WHEN** `categories_enabled` is off
- **THEN** the "Tagging" card is still shown

## ADDED Requirements

### Requirement: Test OpenAI-Compatible Connection
While the OpenAI-compatible provider is selected, activating "Test connection" SHALL check the server and show `Connected to the OpenAI-compatible server, <n> models` on success or the daemon's error message on failure. The button SHALL be disabled while a check is running.

#### Scenario: Server works
- **WHEN** a user selects "OpenAI-compatible" and activates "Test connection", and the server lists 6 models
- **THEN** the page shows `Connected to the OpenAI-compatible server, 6 models`

#### Scenario: Key rejected
- **WHEN** a user activates "Test connection" and the daemon answers with HTTP status 502
- **THEN** the page shows the daemon's error message

### Requirement: OpenAI-Compatible Model Picker
While the OpenAI-compatible provider is selected, in each of the Summaries, Categorization and Tagging sections, when the server's models are known, "Model" SHALL list their ids in the order the daemon gives, with a `Pick a model` placeholder while none is saved; a saved id not in the list SHALL still be listed, marked `(not available)`. When the models are unknown, "Model" SHALL be a text field. On load with the provider saved, the page SHALL check the server once to fetch its models.

#### Scenario: Models listed after testing the connection
- **WHEN** a user selects "OpenAI-compatible", activates "Test connection" and the server lists `deepseek-v4.1-flash` and `glm-5.3-flash`
- **THEN** each "Model" lists `deepseek-v4.1-flash` then `glm-5.3-flash` and shows `Pick a model`

#### Scenario: Retired model
- **WHEN** the saved `openai_summaries_model` is `deepseek-v4-flash` and the server no longer lists it
- **THEN** "Model" lists the server's models and `deepseek-v4-flash (not available)`, with the latter selected

#### Scenario: Check failed
- **WHEN** checking the server fails on load
- **THEN** "Model" is a text field holding the saved model, empty when none is saved
