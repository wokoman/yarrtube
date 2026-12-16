## MODIFIED Requirements

### Requirement: Categorization Section
The "Categorization" card SHALL have a "Categorization" switch beside its heading, with the description "Suggest categories for new videos from channels and playlists that have categorization on." followed by a "Uses your categories" link to `/settings/general`. The switch SHALL be disabled while "Summaries" is off on the page, saved or not, keeping its value, and the description SHALL then be followed by "Needs summaries.". Categorization counts as on below only while both switches are on. Only while categorization is on, it SHALL show:
- a "Categorize videos without subtitles" switch, with the description "Videos without subtitles get no summary. Judge them from the title, description and tags instead." as its help;
- the engine choice described in "Categorization Engine Choice";
- while the chat engine is selected: "Model", disabled while categorization is off, and, while Ollama is selected, an "Advanced" disclosure, closed each time the page opens, holding "Context length", "Temperature" and the "Thinking" switch, and while Anthropic is selected, "Effort" directly in the card;
- while the decisions engine is selected: "Model" as "Decision Model Picker" describes, and "Threshold" as "Decision Threshold Field" describes;
- for every engine, the "Prompt" disclosure.

All of it SHALL be filled with the saved preferences. The whole card SHALL be disabled while "AI features" is off, and SHALL NOT show while `categories_enabled` is off. Changes SHALL be saved with the rest of the page from the save bar, sending only the changed fields; the save bar SHALL name a changed "Categorize videos without subtitles" switch "Categorize videos without subtitles".

#### Scenario: Fresh install
- **WHEN** a user opens `/ai` and nothing has been saved
- **THEN** the "Categorization" switch is off and disabled, and neither "Categorize videos without subtitles", "Model", "Advanced", "Threshold" nor "Prompt" is shown in the card

#### Scenario: Categorization turned on
- **WHEN** a user turns "AI features" on, then "Summaries" and "Categorization" on, with Ollama selected and no category with an AI prompt
- **THEN** the engine choice shows "Chat model" selected, "Model" shows `qwen3:4b`, "Categorize videos without subtitles" is off, and "Advanced" is closed; opening it shows "Auto context length" on with `4096`, `0` and thinking on, and opening "Prompt" shows the shipped prompt, all editable

#### Scenario: Categorize without subtitles turned on
- **WHEN** AI, summaries and categorization are on and a user turns "Categorize videos without subtitles" on and activates "Save changes"
- **THEN** the bar named "Categorize videos without subtitles" and a `PATCH /api/preferences` with only `categorization_without_summary` `true` is sent

#### Scenario: Categorize without subtitles shown for either provider
- **WHEN** Anthropic is selected and summaries and categorization are on
- **THEN** the card shows "Categorize videos without subtitles", "Effort" and the "Prompt" disclosure, and no "Advanced", context length, temperature or thinking

#### Scenario: Summaries off
- **WHEN** AI is on, summaries are off and a user opens `/ai`
- **THEN** the "Categorization" switch is disabled, the card reads "Needs summaries.", and "Model" is disabled

#### Scenario: Turning summaries off on the page
- **WHEN** AI, summaries and categorization are saved on and a user turns "Summaries" off without saving
- **THEN** the "Categorization" switch stays on but is disabled, the card reads "Needs summaries.", "Model" is disabled and neither "Categorize videos without subtitles", "Advanced" nor "Prompt" is shown

#### Scenario: Saving with summaries off
- **WHEN** AI, summaries and categorization are saved on, and a user turns "Summaries" off and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `summaries_enabled` `false` is sent

#### Scenario: Saving categorization
- **WHEN** summaries are on and a user turns "Categorization" on and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `categorization_enabled` `true` is sent and "Saved" is shown

#### Scenario: Saving the advanced settings
- **WHEN** a user opens the categorization "Advanced", turns "Auto context length" off, changes "Context length" to `8192` and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `categorization_context_length` `8192` is sent, and the summary context length is unchanged

#### Scenario: Not a number
- **WHEN** a user empties the categorization "Temperature" and activates "Save changes"
- **THEN** nothing is sent and the bar says `Context length and temperature must be numbers`

#### Scenario: Categories off
- **WHEN** `categories_enabled` is off and a user opens `/ai`
- **THEN** the "Categorization" card is not shown

#### Scenario: Anthropic categorization settings
- **WHEN** Anthropic is selected, the chat engine is selected and summaries and categorization are on
- **THEN** the card shows "Effort" and the "Prompt" disclosure, and no "Advanced", context length, temperature or thinking

#### Scenario: Decision engine categorization settings
- **WHEN** a key is set, the decisions engine is selected and summaries and categorization are on
- **THEN** the card shows "Model", "Threshold" and the "Prompt" disclosure, and no "Advanced", context length, temperature, thinking, effort or provider "Model"

## ADDED Requirements

### Requirement: Categorization Engine Choice
While categorization is on, the "Categorization" card SHALL offer an engine choice with two options, set to the saved `categorization_engine`:
- "Chat model", described "Your Ollama server or Anthropic turns each video into categories from its summary."
- "Decision model", described "OpenRouter's decision models answer a yes/no question per category with a probability. Faster and cheaper."

Changing the choice SHALL be saved from the save bar as `categorization_engine`; the user also picks a decision model (see "Decision Model Picker") before saving, and a save of `"decisions"` without one leaves the daemon's answer `Pick a decision model` in the bar. While `openrouter_available` is `false`, the "Decision model" option SHALL NOT be offered, unless `"decisions"` is saved. Then the card SHALL say `Decision models need an API key. Set YARRTUBE_OPENROUTER_API_KEY and restart yarrtube.` and offer only "Chat model".

#### Scenario: No OpenRouter key
- **WHEN** `openrouter_available` is `false` and the saved engine is `"chat"`
- **THEN** the "Decision model" option is not shown

#### Scenario: Switching to decisions
- **WHEN** `openrouter_available` is `true`, a user selects "Decision model", picks `nace-ai/drex-max-v2` in "Model" and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with `categorization_engine` `"decisions"` and `openrouter_categorization_model` `"nace-ai/drex-max-v2"` is sent, and the card shows the decision model picker, threshold and prompt

#### Scenario: Switching to decisions without a model
- **WHEN** `openrouter_available` is `true`, no decision model is saved, a user selects "Decision model" and activates "Save changes" without picking one
- **THEN** a `PATCH /api/preferences` with `categorization_engine` `"decisions"` is sent, and the bar says `Pick a decision model`

#### Scenario: Key removed
- **WHEN** the saved engine is `"decisions"` and `openrouter_available` is `false`
- **THEN** the card says `Decision models need an API key. Set YARRTUBE_OPENROUTER_API_KEY and restart yarrtube.` and offers only "Chat model"

### Requirement: Decision Model Picker
While the decisions engine is selected, "Model" SHALL list the ids of OpenRouter's decision models in the order the daemon gives, with a `Pick a model` placeholder while none is saved (`openrouter_categorization_model` is `null`); a saved id not in the list SHALL still be listed, marked `(not available)`. When the models are unknown, "Model" SHALL be a text field holding the saved decision model, empty when none is saved. On load with the decisions engine saved, the page SHALL check OpenRouter once to fetch its models.

#### Scenario: Models listed, none picked
- **WHEN** a user opens `/ai` with the decisions engine saved, no decision model saved, and OpenRouter listing `nace-ai/drex-max-v2` then `openai/gpt-6-luna-decisions`
- **THEN** the decision "Model" lists `nace-ai/drex-max-v2` then `openai/gpt-6-luna-decisions` and shows `Pick a model`

#### Scenario: Saving the picked model
- **WHEN** the decisions engine is selected and a user picks `nace-ai/drex-max-v2` in "Model" and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `openrouter_categorization_model` `"nace-ai/drex-max-v2"` is sent

#### Scenario: Retired model
- **WHEN** the saved decision model is `old/model` and OpenRouter no longer lists it
- **THEN** "Model" lists OpenRouter's decision models and `old/model (not available)`, with the latter selected

#### Scenario: Check failed
- **WHEN** checking OpenRouter fails on load
- **THEN** "Model" is a text field holding the saved decision model, empty when none is saved

### Requirement: Decision Threshold Field
While the decisions engine is selected, "Threshold" SHALL be a number field filled with the saved `openrouter_categorization_threshold`, saved from the save bar as `openrouter_categorization_threshold`. Its help SHALL say a video is put in a category when the decision model's probability is at or above it. A value that isn't a number from 0 to 1 SHALL stop the save and show `Threshold must be between 0 and 1 (got <value>)` in the bar.

#### Scenario: Changing the threshold
- **WHEN** the decisions engine is selected, a user changes "Threshold" to `0.7` and activates "Save changes"
- **THEN** a `PATCH /api/preferences` with only `openrouter_categorization_threshold` `0.7` is sent

#### Scenario: Threshold out of range
- **WHEN** a user sets "Threshold" to `1.5` and activates "Save changes"
- **THEN** nothing is sent and the bar says `Threshold must be between 0 and 1 (got 1.5)`
