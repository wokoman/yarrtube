## ADDED Requirements

### Requirement: Summary Settings Sent To An OpenAI-Compatible Server
With the OpenAI-compatible provider, every request SHALL use the saved `openai_summaries_model` and `openai_summaries_effort` and an output cap of 16000 tokens (see "OpenAI-Compatible Request Shape" in `llm-connection`). The context length used for the input budget SHALL be the model's context window as the server lists it, capped at 131072; when the server lists none, the cap is used. The Ollama and Anthropic summary settings SHALL NOT be used.

#### Scenario: DeepSeek request
- **WHEN** the provider is OpenAI-compatible, the saved model is `deepseek-v4.1-flash` with effort `low`, and the server lists it with a 163840-token context window
- **THEN** each request asks `deepseek-v4.1-flash` with `reasoning_effort` `low`, at most 16000 output tokens and no temperature, and the input budget is computed from a context length of 131072

#### Scenario: No context window listed
- **WHEN** the provider is OpenAI-compatible and the server lists the saved model with no context window
- **THEN** the input budget is computed from a context length of 131072

#### Scenario: Summary stored with the model id
- **WHEN** the server answers with a summary
- **THEN** it is stored with the model name `deepseek-v4.1-flash`

## MODIFIED Requirements

### Requirement: Ollama Unavailable
When the AI provider is unavailable the generation SHALL stop with a logged warning, store nothing, leave the summary's status and failed attempts unchanged and re-queue it 6 hours later (see "Waiting For Ollama" in `video-retries`), without failing the task. With Ollama, that is when it can't be connected to before or during generation, or the saved model isn't installed on it; with Anthropic, when no key is set, the saved Anthropic model isn't listed before generation, or a call finds Anthropic unavailable (see `llm-connection`); with an OpenAI-compatible server, when no URL is set, no summaries model is saved, the saved model isn't listed before generation, or a call finds the server unavailable (see `llm-connection`).

#### Scenario: Ollama down
- **WHEN** a summary task runs while nothing answers at the Ollama URL
- **THEN** Ollama is not asked to summarize, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Model not installed
- **WHEN** the saved model isn't among those Ollama lists
- **THEN** Ollama is not asked to summarize, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Ollama goes down between parts
- **WHEN** a transcript in 3 parts is summarized and Ollama can't be connected to for the second part's call
- **THEN** no summary is stored, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Anthropic model retired
- **WHEN** the provider is Anthropic and the saved Anthropic summaries model isn't among those Anthropic lists
- **THEN** Anthropic is not asked to summarize, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Out of credit
- **WHEN** the provider is Anthropic and the call answers that the credit balance is too low
- **THEN** no summary is stored, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: No key
- **WHEN** the saved provider is Anthropic and the daemon has no key
- **THEN** nothing is called, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: OpenAI-compatible model not listed
- **WHEN** the provider is OpenAI-compatible and the saved summaries model isn't among those the server lists
- **THEN** the server is not asked to summarize, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: OpenAI-compatible key rejected
- **WHEN** the provider is OpenAI-compatible and the call is answered 401
- **THEN** no summary is stored, the summary keeps its status and failed attempts, and it is re-queued 6 hours later

### Requirement: Failed Summaries Reset
Saving a change to the AI provider, the Ollama URL or any summary setting (the Ollama model, context length, temperature and thinking, the Anthropic summaries model and effort, the OpenAI-compatible summaries model and effort, and the prompt) SHALL put every video whose summary is Failed back to Pending with no failed attempts, because the new settings may succeed. Saving the same values SHALL change nothing.

#### Scenario: Context length raised
- **WHEN** a video's summary is Failed and the context length is changed
- **THEN** its summary is Pending and a later sync schedules its summary

#### Scenario: Unrelated change
- **WHEN** a video's summary is Failed and a preference unrelated to summaries is changed
- **THEN** its summary stays Failed

#### Scenario: Provider switched
- **WHEN** a video's summary is Failed and the provider is changed from Ollama to Anthropic
- **THEN** its summary is Pending with no failed attempts

#### Scenario: Anthropic effort changed
- **WHEN** a video's summary is Failed and `anthropic_summaries_effort` is changed
- **THEN** its summary is Pending with no failed attempts

#### Scenario: OpenAI-compatible model changed
- **WHEN** a video's summary is Failed and `openai_summaries_model` is changed
- **THEN** its summary is Pending with no failed attempts
