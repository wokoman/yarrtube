## ADDED Requirements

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
