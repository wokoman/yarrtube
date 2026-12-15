# Tasks

Test endpoint: oddin-llm (`https://llm.oddin.gg/v1`, `deepseek-v4.1-flash`) for development and the contract test; one OpenRouter smoke test at the end.

## 1. Walking skeleton

- [x] 1.1 Create every type and signature from design.md's Types & Signatures in the files it names, and wire them end to end. Bodies return trivial values; no `todo!()`. Done when `cargo build` succeeds and `scripts/run-tests.sh --lint --web --rust` passes with no new tests. The pieces:
  - **Domain.** `LlmConnection::OpenAi`, `AiProvider::OpenAi`, `OpenAiSettings`, `ProviderAvailability`, `ReadLlmServerError::NotConfigured(LlmConnection)`, `UNLISTED_WINDOW`.
  - **Preferences.** `Preferences.openai`, `apply(change, ProviderAvailability)`, the new `PreferencesChange` fields, `ResolvedPreferences.available`.
  - **Services.** `SummaryCall::openai`, `CategorizationCall::openai`, `TaggingCall::openai`, the `OpenAi` arms; `ProviderAvailability` through `LlmServerSearcher`, `PreferencesSearcher`, `PreferencesUpdater`.
  - **Infrastructure.** `OpenAiConfig`, `OpenAiApiKey`, a stub `OpenAiLlmServerRepository`; `RoutingLlmServerRepository` takes it and returns an `LlmServerUnreachable` error for `OpenAi`.
  - **Config and composition root.** `InfrastructureSettings.openai`, `InfrastructureContainer.available`, `serve.rs` `openai_config()`.
  - **HTTP.** `GET /api/llm/openai` answering 404; the preferences DTO and `StoredPreferences` keys.
  - **Web.** The `types.ts` fields, `getOpenAi` / `useOpenAi` / `useCheckOpenAi`, the fixture builder fields.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_list_openai_models_sorted_by_name`: 200, `deepseek-v4.1-flash` (163840) before `glm-5.3-flash` (1048576).
- [x] 2.2 `it_should_answer_404_when_openai_isnt_configured`: `The OpenAI-compatible server isn't configured: set YARRTUBE_OPENAI_API_URL`.
- [x] 2.3 `it_should_answer_502_when_openai_cant_be_reached`: message starts `Could not reach the OpenAI-compatible server: `.
- [x] 2.4 `it_should_read_the_openai_defaults_and_availability`: three models `null`, efforts `low`, `openai_available` reflects the URL.
- [x] 2.5 `it_should_save_the_openai_provider_and_settings`: saved and returned; Ollama and Anthropic settings unchanged.
- [x] 2.6 `it_should_reject_the_openai_provider_without_a_url`: 400 `Set YARRTUBE_OPENAI_API_URL to use an OpenAI-compatible server`, nothing saved.
- [ ] 2.7 `it_should_reject_ai_on_openai_without_a_model_for_an_enabled_feature`: 400 `Pick an OpenAI-compatible model for tagging`.
- [ ] 2.8 `it_should_accept_ai_on_openai_when_disabled_features_have_no_model`: 200.
- [ ] 2.9 `it_should_reject_an_unknown_provider_naming_openai`: 400 `AI provider must be "ollama", "anthropic" or "openai" (got "gemini")`.
- [ ] 2.10 `it_should_ignore_a_sent_openai_available`
- [ ] 2.11 `it_should_reset_failed_summaries_when_the_openai_summaries_model_changes`
- [ ] 2.12 `it_should_reset_failed_verdicts_when_the_openai_categorization_effort_changes`
- [ ] 2.13 `it_should_reset_failed_taggings_when_the_openai_tagging_model_changes`
- [ ] 2.14 `it_should_summarize_with_the_openai_model_and_effort`: chat to `OpenAi` with the model, effort `low`, 16000 max output; summary stored with the model id.
- [ ] 2.15 `it_should_budget_from_the_capped_openai_context`: a 163840 window budgets from 131072.
- [ ] 2.16 `it_should_budget_from_32768_when_openai_lists_no_window`
- [ ] 2.17 `it_should_wait_when_no_openai_summaries_model_is_saved`: no call, status and attempts unchanged, +6 h.
- [ ] 2.18 `it_should_wait_when_the_openai_model_isnt_listed`
- [ ] 2.19 `it_should_wait_when_openai_is_unavailable_during_a_call`
- [ ] 2.20 `it_should_categorize_with_the_openai_model_effort_and_schema`: 12285 max output for 9 categories.
- [ ] 2.21 `it_should_fall_back_per_category_without_dropping_thinking_on_openai`
- [ ] 2.22 `it_should_wait_when_openai_is_unavailable_for_categorization`
- [ ] 2.23 `it_should_tag_with_the_openai_model_and_effort`
- [ ] 2.24 `it_should_wait_when_no_openai_tagging_model_is_saved`
- [ ] 2.25 Web: `it offers OpenAI-compatible only when a URL is set`
- [ ] 2.26 Web: `it saves ai_provider and the picked models when switching to OpenAI-compatible`
- [ ] 2.27 Web: `it lists OpenAI-compatible models with a Pick a model placeholder and marks a retired one (not available)`
- [ ] 2.28 Web: `it shows "Connected to the OpenAI-compatible server, <n> models" after testing the connection`
- [ ] 2.29 Web: `it saves only the changed OpenAI-compatible effort`
- [ ] 2.30 Web: `it says the URL isn't set when OpenAI-compatible is saved without one`

## 3. Infrastructure adapters (TDD)

`OpenAiLlmServerRepository` (mockito):

- [ ] 3.1 `it_should_send_the_key_as_a_bearer_token`
- [ ] 3.2 `it_should_send_no_authorization_without_a_key`
- [ ] 3.3 `it_should_post_the_model_messages_max_tokens_and_reasoning_effort`
- [ ] 3.4 `it_should_send_the_schema_as_a_strict_json_schema_response_format`: `additionalProperties: false` on every object.
- [ ] 3.5 `it_should_send_no_temperature`
- [ ] 3.6 `it_should_read_the_content_reasoning_and_usage`
- [ ] 3.7 `it_should_report_a_length_finish_as_stopped_at_the_limit`
- [ ] 3.8 `it_should_report_a_refusal_or_content_filter_as_refused`
- [ ] 3.9 `it_should_report_an_empty_answer_as_refused`
- [ ] 3.10 `it_should_report_context_length_exceeded_as_refused_as_too_long`
- [ ] 3.11 `it_should_report_another_bad_request_as_refused`
- [ ] 3.12 `it_should_report_a_rejected_key_or_spent_credit_as_unreachable`: 401, 402, 403.
- [ ] 3.13 `it_should_report_an_unknown_model_as_unreachable`: 404.
- [ ] 3.14 `it_should_report_a_connect_error_as_unreachable`
- [ ] 3.15 `it_should_fail_on_rate_limits_and_server_errors_as_a_server_fault`: 408, 429, 500, 502, 503.
- [ ] 3.16 `it_should_fail_on_an_error_in_a_200_as_a_server_fault`
- [ ] 3.17 `it_should_list_models_with_their_context_windows`: `max_input_tokens`, `context_length`, neither.
- [ ] 3.18 `it_should_fail_the_check_on_an_answer_that_isnt_a_model_list`
- [ ] 3.19 `it_should_never_print_the_api_key`
- [ ] 3.20 `it_should_list_models_and_answer_on_a_real_server`: contract test, `#[ignore]`, needs `YARRTUBE_OPENAI_API_URL` and `YARRTUBE_OPENAI_CONTRACT_MODEL`.

`RoutingLlmServerRepository`:

- [ ] 3.21 `it_should_route_an_openai_connection_to_openai`
- [ ] 3.22 `it_should_report_openai_without_a_url_as_unreachable`

`SqlitePreferencesRepository`:

- [ ] 3.23 `it_should_round_trip_the_openai_settings`
- [ ] 3.24 `it_should_read_preferences_without_openai_keys_as_their_defaults`

`serve.rs` config:

- [ ] 3.25 `it_should_have_no_openai_config_without_a_url`
- [ ] 3.26 `it_should_trim_a_trailing_slash_and_keep_an_empty_key_as_none`

## 4. Verification

- [ ] 4.1 Docs: `doc/INSTALLATION.md` (`YARRTUBE_OPENAI_API_URL`, `YARRTUBE_OPENAI_API_KEY`), `doc/AI.md` (the provider, its settings, the error mapping), `doc/ARCHITECTURE.md` (the third adapter). Check every env var and endpoint named against `serve.rs` and `http/mod.rs`.
- [ ] 4.2 Contract: `scripts/run-tests.sh --contract` runs 3.20 when `YARRTUBE_OPENAI_API_URL` and `YARRTUBE_OPENAI_CONTRACT_MODEL` are set and skips it with a message otherwise; run it against oddin-llm (`deepseek-v4.1-flash`).
- [ ] 4.3 e2e: add `e2e-tests/openai-stub.js`, start every daemon with `YARRTUBE_OPENAI_API_URL` pointed at it, and add one AI settings scenario that tests the OpenAI-compatible connection and saves the provider, so the route-coverage reporter sees a 2xx from `GET /api/llm/openai`. Run `scripts/run-tests.sh --e2e`.
- [ ] 4.4 Run `scripts/run-tests.sh --lint --arch --web --rust`; every suite passes.
- [ ] 4.5 Manual (agent):
  1. Start `scripts/run-local.sh --port <free port> --fresh-videos` without `YARRTUBE_OPENAI_API_URL`; open `/settings/ai` with the Playwright MCP browser and assert "OpenAI-compatible" isn't offered.
  2. Restart with `YARRTUBE_OPENAI_API_URL=https://llm.oddin.gg/v1` and the oddin-llm key; select "OpenAI-compatible", activate "Test connection" and assert `Connected to the OpenAI-compatible server, <n> models`.
  3. Pick `deepseek-v4.1-flash` for summaries and tagging, turn AI on and save; assert the `PATCH` body holds only the changed fields.
  4. Seed a channel with one downloaded, subtitled video through the HTTP API; check the logs for the summary, tagging and (with a prompted category) categorization calls to `deepseek-v4.1-flash`, and the stored results.
  5. Repeat step 2 against `https://openrouter.ai/api/v1` with a cheap model as a one-call smoke test.
  6. Stop the server and delete `yarrtube.sqlite3` and the fresh videos dir.
- [ ] 4.6 Manual (human): read a few summaries and categorizations from `deepseek-v4.1-flash` on your own library and judge them.
