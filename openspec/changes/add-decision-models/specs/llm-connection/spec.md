## ADDED Requirements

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
