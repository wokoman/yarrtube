## MODIFIED Requirements

### Requirement: Tagging Call
Each tagging SHALL be one call to the saved provider's tagging model. The call SHALL send the video's title, its source's name, its duration in minutes, its chapters, the first 1,500 characters of its YouTube description, its genre, its first 15 YouTube tags, its summary when one is stored, how many of its source's tagged videos have each mood, and up to 150 topics already in use, most used first. A video without a summary, description, chapters or tags SHALL still be tagged from what it has. The answer SHALL be a JSON object with `mood` and `topics`.

#### Scenario: Video with a summary
- **WHEN** a video with a stored summary, chapters and YouTube tags is tagged
- **THEN** the call holds its title, channel name, duration, chapters, description, genre, tags and summary

#### Scenario: Video without a summary
- **WHEN** a video of a channel with summaries off is tagged
- **THEN** the call holds its title, channel name, duration and description, holds no summary, and the video is tagged from its answer

#### Scenario: Source's earlier moods
- **WHEN** a channel has 8 videos tagged `listen` and 2 tagged `focus` and its next video is tagged
- **THEN** the call says the channel's tagged videos are 8 `listen` and 2 `focus`

#### Scenario: Topics in use offered
- **WHEN** `chess` is used by 12 videos and `cooking` by 3, and a video is tagged
- **THEN** the call lists `chess` before `cooking` and asks the model to reuse a listed topic when one fits

#### Scenario: Long vocabulary
- **WHEN** 400 topics are in use
- **THEN** the call lists only the 150 most used

#### Scenario: Ollama call
- **WHEN** Ollama is the provider and `tagging_model` is `qwen3:4b` with `tagging_context_length` `8192`
- **THEN** the call uses `qwen3:4b` with a context length of 8192, temperature 0, without thinking, bound to the answer's JSON schema

#### Scenario: Anthropic call
- **WHEN** Anthropic is the provider with `anthropic_tagging_model` `claude-haiku-5-5` and effort `low`
- **THEN** the call uses `claude-haiku-5-5` with effort `low`

#### Scenario: OpenAI-compatible call
- **WHEN** the OpenAI-compatible provider is saved with `openai_tagging_model` `deepseek-v4.1-flash` and effort `low`
- **THEN** the call uses `deepseek-v4.1-flash` with `reasoning_effort` `low`, bound to the answer's strict JSON schema

### Requirement: Tagging Settings Change Retries Failed Taggings
Changing the provider, the Ollama URL, `tagging_model`, `tagging_context_length`, `anthropic_tagging_model`, `anthropic_tagging_effort`, `openai_tagging_model` or `openai_tagging_effort` SHALL put every Failed tagging back to Pending with no failed attempts. Turning `tagging_enabled` on or off SHALL NOT.

#### Scenario: Model changed after failures
- **WHEN** a video's tagging is Failed and a client changes `anthropic_tagging_model`
- **THEN** the video's tagging is Pending with no failed attempts

#### Scenario: OpenAI-compatible model changed after failures
- **WHEN** a video's tagging is Failed and a client changes `openai_tagging_model`
- **THEN** the video's tagging is Pending with no failed attempts

#### Scenario: Only turned on
- **WHEN** a video's tagging is Failed and a client turns `tagging_enabled` on
- **THEN** the video's tagging stays Failed
