# llm-connection Specification

## Purpose
Lets the daemon check the LLM provider AI features run on (an Ollama server at a URL, or Anthropic's API with the key from the environment), list its models, and decide how each provider's replies and failures count for the AI steps.

## Requirements

### Requirement: Check An Ollama Server
The daemon SHALL provide `GET /api/llm/ollama?url=<url>`, which contacts the Ollama server at `url` (saved or not) and responds with HTTP status 200, the server's `version` and its installed `models`, each with its `name`, `size_bytes` and `thinking` (whether Ollama lists `thinking` among the model's capabilities), sorted by name. The check SHALL change no preference.

#### Scenario: Server reachable
- **WHEN** a client requests `GET /api/llm/ollama?url=http://mac.local:11434` and an Ollama 0.40.13 server there has `qwen3:4b` (capable of thinking) and `gemma3:4b` (not) installed
- **THEN** the daemon responds with HTTP status 200, `version` `"0.40.13"` and models `gemma3:4b` with `thinking` `false` then `qwen3:4b` with `thinking` `true`, each with its size in bytes

#### Scenario: Server with no models
- **WHEN** the Ollama server at the URL has no models installed
- **THEN** the daemon responds with HTTP status 200, its version and an empty `models` list

#### Scenario: Trailing slash
- **WHEN** a client requests the check with `url` `http://mac.local:11434/`
- **THEN** the daemon contacts the same server as for `http://mac.local:11434`

#### Scenario: Old path gone
- **WHEN** a client requests `GET /api/ollama?url=http://mac.local:11434`
- **THEN** the daemon doesn't serve it as an API endpoint

### Requirement: Ollama Check Errors
A missing `url` SHALL be rejected with HTTP status 400 and the message `Ollama URL must be stated (missing)`, and a `url` that is not an absolute `http` or `https` URL with HTTP status 400 and the message `Ollama URL must be an http(s) URL (got "<value>")`.

#### Scenario: Missing URL
- **WHEN** a client requests `GET /api/llm/ollama` without `url`
- **THEN** the daemon responds with HTTP status 400 and the message `Ollama URL must be stated (missing)`

#### Scenario: Not an http URL
- **WHEN** a client requests the check with `url` `mac.local:11434`
- **THEN** the daemon responds with HTTP status 400 and the message `Ollama URL must be an http(s) URL (got "mac.local:11434")`

### Requirement: Unreachable Ollama Server
When the server does not answer any request of the check within 5 seconds, refuses the connection, or answers with something that is not an Ollama response, the daemon SHALL respond with HTTP status 502 and the message `Could not reach Ollama at <url>: <reason>`.

#### Scenario: Nothing listening
- **WHEN** a client requests the check for a URL where nothing listens
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach Ollama at <url>: `

#### Scenario: Not an Ollama server
- **WHEN** a client requests the check for a URL whose server answers `/api/version` with an HTML page
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach Ollama at <url>: `

### Requirement: Anthropic API Key From The Environment
The daemon SHALL read the Anthropic API key from `YARRTUBE_ANTHROPIC_API_KEY` at startup; unset or empty means no key. The key SHALL NOT be stored, accepted over HTTP, returned by any endpoint or written to the logs.

#### Scenario: Key set
- **WHEN** the daemon starts with `YARRTUBE_ANTHROPIC_API_KEY` set to a key
- **THEN** Anthropic is available and no response or log line contains the key

#### Scenario: Empty variable
- **WHEN** the daemon starts with `YARRTUBE_ANTHROPIC_API_KEY` set to an empty string
- **THEN** Anthropic is not available

### Requirement: Check Anthropic
The daemon SHALL provide `GET /api/llm/anthropic`, which lists the models the key can use and responds with HTTP status 200 and `models`, each with its `name` (the model id), `display_name` and `context_window` (its maximum input tokens), in the order Anthropic lists them, newest first. The check SHALL change no preference.

#### Scenario: Models listed
- **WHEN** a key is set and Anthropic lists `claude-sonnet-5-5` then `claude-haiku-5-5`
- **THEN** the daemon responds with HTTP status 200 and models `claude-sonnet-5-5` then `claude-haiku-5-5`, each with its display name and context window

#### Scenario: More models than one page
- **WHEN** Anthropic lists the key's models over two pages
- **THEN** the response holds the models of both pages

### Requirement: Anthropic Models Offered
Anthropic's models SHALL be listed, for the check and for a run's model check, only when they take every call the daemon makes: Anthropic lists them as supporting `low`, `medium` and `high` effort and structured output, or lists no capabilities for them.

#### Scenario: Model without effort
- **WHEN** Anthropic lists `claude-haiku-5-5` and `claude-haiku-4-5-20251001`, whose capabilities say it doesn't support effort
- **THEN** only `claude-haiku-5-5` is listed, so a saved `claude-haiku-4-5-20251001` reads as not available and runs wait for it instead of failing

### Requirement: Anthropic Check Errors
Without a key, the check SHALL respond with HTTP status 404 and the message `Anthropic isn't configured: set YARRTUBE_ANTHROPIC_API_KEY`. When Anthropic can't be connected to within 5 seconds, rejects the key, or answers with an error or something that isn't its API's response, the check SHALL respond with HTTP status 502 and the message `Could not reach Anthropic: <reason>`.

#### Scenario: No key
- **WHEN** no key is set and a client requests `GET /api/llm/anthropic`
- **THEN** the daemon responds with HTTP status 404 and the message `Anthropic isn't configured: set YARRTUBE_ANTHROPIC_API_KEY`

#### Scenario: Key rejected
- **WHEN** Anthropic answers 401 to the model list
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach Anthropic: ` that says the key was rejected, without the key

#### Scenario: Can't connect
- **WHEN** nothing answers at Anthropic's API address
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach Anthropic: `

### Requirement: Anthropic Call Outcomes
An Anthropic call SHALL count as: an answer, its text blocks joined, with `usage` tokens, when it ends with `end_turn`; stopped at the limit on `stop_reason` `max_tokens`; refused on `stop_reason` `refusal` or any other 400, and refused as too long when the 400 says the prompt is too long; Anthropic unavailable on a connection failure, 401, 403, 404, or an exhausted budget (see "Anthropic Budget Exhausted"); and a server fault on any other 429, 5xx or 529.

#### Scenario: Answer
- **WHEN** Anthropic answers with `stop_reason` `end_turn`, a text block `Three games.` and 900 input and 120 output tokens
- **THEN** the call's answer is `Three games.` with 900 input and 120 output tokens

#### Scenario: Stopped at the limit
- **WHEN** Anthropic answers with `stop_reason` `max_tokens`
- **THEN** the call stopped at the limit

#### Scenario: Declined
- **WHEN** Anthropic answers with `stop_reason` `refusal`
- **THEN** the call is refused

#### Scenario: Prompt too long
- **WHEN** Anthropic answers 400 with the message `prompt is too long: 140000 tokens > 131072 maximum`
- **THEN** the call is refused as too long

#### Scenario: Out of credit
- **WHEN** Anthropic answers 400 saying the credit balance is too low
- **THEN** Anthropic is unavailable

#### Scenario: Key revoked
- **WHEN** Anthropic answers 401
- **THEN** Anthropic is unavailable

#### Scenario: Overloaded
- **WHEN** Anthropic answers 529
- **THEN** the call is a server fault

### Requirement: Anthropic Request Shape
Every Anthropic call SHALL send the model, `max_tokens`, the system message, one user message and the effort, and the answer's JSON schema as structured output when the call has one, with `additionalProperties: false` on every object (the API rejects a schema without it). It SHALL NOT send a temperature, a context length or a thinking setting, so the model's default adaptive thinking applies.

#### Scenario: Categorization call
- **WHEN** a categorization call with a JSON schema is sent to Anthropic with effort `medium`
- **THEN** the request holds the model, `max_tokens`, system and user messages, effort `medium` and the schema as structured output with `additionalProperties: false` on every object, and no temperature or thinking setting

### Requirement: Anthropic Budget Exhausted
An Anthropic call SHALL find Anthropic unavailable, not a server fault or a refusal, when the account's budget is exhausted: a 402 billing error, a 400 saying the credit balance is too low or that the API usage limits are reached, or a 429 with the error code `enforced_spend_limit_reached`.

#### Scenario: Spend limit reached
- **WHEN** Anthropic answers 400 with a message starting `You have reached your specified API usage limits`, 402 `billing_error`, or 429 with the error code `enforced_spend_limit_reached`
- **THEN** Anthropic is unavailable

#### Scenario: Rate limited
- **WHEN** Anthropic answers 429 `rate_limit_error` without that error code
- **THEN** the call is a server fault

### Requirement: OpenAI-Compatible Server From The Environment
The daemon SHALL read the OpenAI-compatible server's base URL from `YARRTUBE_OPENAI_API_URL` and its API key from `YARRTUBE_OPENAI_API_KEY` at startup; unset or empty means none. The provider SHALL be available when the URL is set, with or without a key. A trailing slash on the URL SHALL be ignored. The key SHALL NOT be stored, accepted over HTTP, returned by any endpoint or written to the logs.

#### Scenario: URL and key set
- **WHEN** the daemon starts with `YARRTUBE_OPENAI_API_URL` `https://llm.example.com/v1` and a key
- **THEN** the OpenAI-compatible provider is available, calls go to `https://llm.example.com/v1/...` with the key as a bearer token, and no response or log line contains the key

#### Scenario: URL without a key
- **WHEN** the daemon starts with `YARRTUBE_OPENAI_API_URL` set and no key
- **THEN** the provider is available and its requests carry no `Authorization` header

#### Scenario: No URL
- **WHEN** the daemon starts with `YARRTUBE_OPENAI_API_KEY` set and `YARRTUBE_OPENAI_API_URL` empty
- **THEN** the OpenAI-compatible provider is not available

### Requirement: Check An OpenAI-Compatible Server
The daemon SHALL provide `GET /api/llm/openai`, which lists the server's models from `GET {url}/models` and responds with HTTP status 200 and `models`, each with its `name` (the model id) and `context_window` (the model's `max_input_tokens` or `context_length`, `null` when it lists neither), sorted by name. The check SHALL change no preference.

#### Scenario: Models listed
- **WHEN** the server lists `glm-5.3-flash` with `max_input_tokens` 1048576 and `deepseek-v4.1-flash` with `context_length` 163840
- **THEN** the daemon responds with HTTP status 200 and models `deepseek-v4.1-flash` (163840) then `glm-5.3-flash` (1048576)

#### Scenario: No context window listed
- **WHEN** the server lists a model with only its `id`
- **THEN** the model is listed with `context_window` `null`

### Requirement: OpenAI-Compatible Check Errors
Without a URL, the check SHALL respond with HTTP status 404 and the message `The OpenAI-compatible server isn't configured: set YARRTUBE_OPENAI_API_URL`. When the server can't be connected to within 5 seconds, rejects the key, or answers with an error or something that isn't a model list, the check SHALL respond with HTTP status 502 and the message `Could not reach the OpenAI-compatible server: <reason>`.

#### Scenario: No URL
- **WHEN** no URL is set and a client requests `GET /api/llm/openai`
- **THEN** the daemon responds with HTTP status 404 and the message `The OpenAI-compatible server isn't configured: set YARRTUBE_OPENAI_API_URL`

#### Scenario: Key rejected
- **WHEN** the server answers 401 to the model list
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach the OpenAI-compatible server: ` that says the key was rejected, without the key

#### Scenario: Not a model list
- **WHEN** the server answers `GET {url}/models` with an HTML page
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach the OpenAI-compatible server: `

### Requirement: OpenAI-Compatible Call Outcomes
An OpenAI-compatible call SHALL count as: an answer, the first choice's `message.content`, with `usage` tokens and the `reasoning_content` or `reasoning` as its thinking, when it finishes with `stop`; stopped at the limit on `finish_reason` `length`; refused on `finish_reason` `content_filter`, a `message.refusal`, an empty answer or any other 4xx, and refused as too long on 413 or when the error says the context length is exceeded; the provider unavailable on a connection failure, 401, 402, 403 or 404; and a server fault on 408, 429, any 5xx, or a 200 whose body holds an `error` instead of choices.

#### Scenario: Answer
- **WHEN** the server answers with `finish_reason` `stop`, content `Three games.`, 900 prompt and 120 completion tokens
- **THEN** the call's answer is `Three games.` with 900 input and 120 output tokens

#### Scenario: Stopped at the limit
- **WHEN** the server answers with `finish_reason` `length`
- **THEN** the call stopped at the limit

#### Scenario: Context exceeded
- **WHEN** the server answers 400 with an error whose `error_type` or message says `context_length_exceeded`
- **THEN** the call is refused as too long

#### Scenario: Schema rejected
- **WHEN** the server answers 400 because it doesn't take `response_format` `json_schema`
- **THEN** the call is refused

#### Scenario: Out of credit
- **WHEN** the server answers 402
- **THEN** the provider is unavailable

#### Scenario: Error in a 200
- **WHEN** the server answers 200 with a body holding `error` with code 502 and no `choices`
- **THEN** the call is a server fault

#### Scenario: Rate limited
- **WHEN** the server answers 429
- **THEN** the call is a server fault

### Requirement: OpenAI-Compatible Request Shape
Every OpenAI-compatible call SHALL send `POST {url}/chat/completions` with the model, a system message, one user message, `max_completion_tokens`, the effort as `reasoning_effort`, and `stream` `false`. When the call has a JSON schema, it SHALL be sent as `response_format` `{"type": "json_schema", "json_schema": {"name": "answer", "strict": true, "schema": <schema>}}`, with `additionalProperties: false` on every object. It SHALL NOT send a temperature or a context length.

#### Scenario: Categorization call
- **WHEN** a categorization call with a JSON schema is sent with effort `medium`
- **THEN** the request holds the model, system and user messages, `max_completion_tokens`, `reasoning_effort` `medium` and the schema as a strict `json_schema` response format with `additionalProperties: false` on every object, and no temperature

### Requirement: OpenAI-Compatible Models Offered
The model check before a run SHALL find the saved model by its exact id among those `GET {url}/models` lists.

#### Scenario: Model retired
- **WHEN** the saved model is `deepseek-v4-flash` and the server lists only `deepseek-v4.1-flash`
- **THEN** the model is not available and runs wait for it instead of failing

### Requirement: OpenRouter API Key From The Environment
The daemon SHALL read the OpenRouter API key from `YARRTUBE_OPENROUTER_API_KEY` at startup; unset or empty means no key. The key SHALL NOT be stored, accepted over HTTP, returned by any endpoint or written to the logs.

#### Scenario: Key set
- **WHEN** the daemon starts with `YARRTUBE_OPENROUTER_API_KEY` set to a key
- **THEN** OpenRouter is available and no response or log line contains the key

#### Scenario: Empty variable
- **WHEN** the daemon starts with `YARRTUBE_OPENROUTER_API_KEY` set to an empty string
- **THEN** OpenRouter is not available

### Requirement: Check OpenRouter
The daemon SHALL provide `GET /api/llm/openrouter`, which lists OpenRouter's decision models (`GET /api/v1/models?output_modalities=decisions` with the key) and responds with HTTP status 200 and `models`, each with its `name` (the model id), `display_name` and `context_window`, in the order OpenRouter lists them. The check SHALL change no preference.

#### Scenario: Decision models listed
- **WHEN** a key is set and OpenRouter lists `nace-ai/drex-max-v2` then `perplexity/pplx-decider-flash-v1.3:free`
- **THEN** the daemon responds with HTTP status 200 and models `nace-ai/drex-max-v2` then `perplexity/pplx-decider-flash-v1.3:free`, each with its display name and context window

#### Scenario: Non-decision models left out
- **WHEN** OpenRouter's model list has entries without the `decisions` output modality
- **THEN** the response holds only the models OpenRouter lists as decision models

### Requirement: OpenRouter Check Errors
Without a key, the check SHALL respond with HTTP status 404 and the message `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`. When OpenRouter can't be connected to within 5 seconds, rejects the key, or answers with an error or something that isn't its API's response, the check SHALL respond with HTTP status 502 and the message `Could not reach OpenRouter: <reason>`.

#### Scenario: No key
- **WHEN** no key is set and a client requests `GET /api/llm/openrouter`
- **THEN** the daemon responds with HTTP status 404 and the message `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`

#### Scenario: Key rejected
- **WHEN** OpenRouter answers 401 to the model list
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach OpenRouter: ` that says the key was rejected, without the key

#### Scenario: Can't connect
- **WHEN** nothing answers at OpenRouter's API address
- **THEN** the daemon responds with HTTP status 502 and a message starting `Could not reach OpenRouter: `

### Requirement: OpenRouter Decisions Call Outcomes
An OpenRouter decisions call SHALL count as: an answer when OpenRouter responds 200 with `answers`, each question's answer usable when it is `{type: "noul", noul: <number 0..1>}` and unusable when it is `refusal`, another type or missing; an unavailable provider on a connection failure, 401, 403, 404, 402, or a 400 or 429 saying the account is out of credit or its spend limit is reached; a server fault on any other 429 or 5xx; and a rejected call on any other 400, a connection dropped mid-request, a timeout, or an answer that isn't the Decisions API's.

#### Scenario: Answer
- **WHEN** OpenRouter answers 200 with `answers` holding `{"tech": {"type": "noul", "noul": 0.98}}` and 387 input tokens
- **THEN** the call's answer is the probability 0.98 for `tech` with 387 input tokens

#### Scenario: Refused question
- **WHEN** OpenRouter answers 200 with `{"tech": {"type": "refusal"}}` beside a usable question
- **THEN** the call is an answer and `tech` has no usable answer

#### Scenario: Out of credit
- **WHEN** OpenRouter answers 402, or 400 saying the credit balance is too low, or 429 saying the spend limit is reached
- **THEN** OpenRouter is unavailable

#### Scenario: Key revoked
- **WHEN** OpenRouter answers 401
- **THEN** OpenRouter is unavailable

#### Scenario: Unknown model
- **WHEN** OpenRouter answers 404
- **THEN** OpenRouter is unavailable

#### Scenario: Capability error
- **WHEN** OpenRouter answers 400 saying the model doesn't accept `noul` questions
- **THEN** the call is rejected

#### Scenario: Rate limited
- **WHEN** OpenRouter answers 429 without naming a spend limit
- **THEN** the call is a server fault

#### Scenario: Server error
- **WHEN** OpenRouter answers 503
- **THEN** the call is a server fault

### Requirement: OpenRouter Decision Request Shape
Every OpenRouter decision call SHALL send the model, a string `state` and the `questions` map to `https://openrouter.ai/api/v1/decisions` (overridable by `YARRTUBE_OPENROUTER_API_URL`), with the key as a bearer token. Each question SHALL have `"type": "noul"`, `instructions` and, when the category prompt has them, `criteria.true` and `criteria.false`; question keys SHALL be 1 to 64 ASCII letters, digits, underscores or hyphens. The call SHALL NOT send a temperature, context length, thinking or effort setting, output cap or JSON schema.

#### Scenario: Categorization call
- **WHEN** a decision categorization asks about "Tech" with threshold 0.55
- **THEN** the request holds the saved model, the video details as `state`, one `noul` question keyed `tech` with `instructions` and its `criteria`, the bearer token, and no temperature, context length, thinking, effort, output cap or schema
