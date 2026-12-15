# Tasks

The defaults (`typesafe/jev-1.14`, threshold `0.55`) come from the 2026-12-15
entry in `evals/categories/decisions.md`: jev passes all 9 categories at 0.55
(5 wrong, 10 missed, $0.0063 per 58 videos), and the same model through Radius
matches it on 521 of 522 verdicts. Open question before task 1: keep the
decisions backend OpenRouter only, or add a `decisions_provider` preference
with a Radius adapter beside OpenRouter (recommended: both; Radius is a new
adapter file behind the same port plus `YARRTUBE_RADIUS_API_KEY`).

## 1. Walking skeleton

- [ ] 1.1 Create every type and signature from design.md's Types & Signatures in the files it names, and wire them end to end. Bodies return trivial values; no `todo!()`. Done when `cargo build` succeeds and `scripts/run-tests.sh --lint --arch --web --rust` passes with no new tests. The pieces:
  - **Domain.** `CategorizationEngine`, `Threshold`, `OpenRouterSettings`, `CategorizationModel::openrouter_default`. `domain/decision_engine` with `DecisionModel`, `DecisionServer`, `DecisionRequest`, `DecisionState`, `DecisionQuestion`, `DecisionCriteria`, `DecisionReply`, `DecisionAnswer`, `DecisionEngineUnavailable`, `DecisionCallRejected`, `ReadDecisionServerError`. `CategorizationCall::decisions`, `CategorizationQuestion::decision_request` (trivial empty request). `DecisionModelSearcher`.
  - **Preferences.** `Preferences` gains `categorization_engine` and `openrouter`; `PreferencesChange` gains the three fields; `Preferences::apply` takes `openrouter_available`; `changes_categorization` starts comparing them; `ResolvedPreferences`, `PreferencesSearcher` and `PreferencesUpdater` gain `openrouter_available`.
  - **Services.** `VideoCategorizer` gains `decision_repository` and `CategorizationJob.connection` becomes `Option<LlmConnection>`; `CheckedModel`; `check_server` and `rejected_categories` keep their chat behaviour and return trivial/unavailable values for decisions.
  - **Infrastructure.** `DecisionRepository` port and `FakeDecisionRepository` in `decision_repository.rs`. Stubs for `OpenRouterDecisionsRepository`, `OpenRouterConfig`, `OpenRouterApiKey`. `InfrastructureSettings.openrouter`, `InfrastructureContainer.decision_repository` and `openrouter_available`; `serve.rs` reads `openrouter_config()`.
  - **HTTP.** `application/http/llm`: `GET /api/llm/openrouter` registered, answering 404 without a key. Preferences DTOs (response + patch) and `StoredPreferences` keys added.
  - **Web.** `types.ts` fields and `CategorizationEngine`, `OpenRouterModel`/`OpenRouterServer`; `client.ts` `fetchOpenRouter`, `queries.ts` `useOpenRouter`; `aiSettingsForm.ts` fields; fixtures in `helpers.tsx`.

## 2. Behaviour (TDD)

- [ ] 2.1 `it_should_list_openrouter_decision_models_in_the_listed_order`: `GET /api/llm/openrouter` returns the models in the order the repository lists them, with name, display name and context window.
- [ ] 2.2 `it_should_answer_404_when_openrouter_isnt_configured`: no key gives 404 `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`.
- [ ] 2.3 `it_should_answer_502_when_openrouter_cant_be_reached`: an unreachable repository gives 502 `Could not reach OpenRouter: connection refused`.
- [ ] 2.4 `it_should_read_the_decision_defaults_and_availability`: engine `chat`, decision model `typesafe/jev-1.14`, threshold `0.55`, `openrouter_available` follows the key.
- [ ] 2.5 `it_should_save_the_decisions_engine_and_settings`: with a key, engine, model and threshold save and leave the Ollama, Anthropic and summary settings untouched.
- [ ] 2.6 `it_should_reject_the_decisions_engine_without_a_key`: 400 `Set YARRTUBE_OPENROUTER_API_KEY to use decision models` and nothing saved.
- [ ] 2.7 `it_should_reject_an_unknown_engine`: 400 `Categorization engine must be "chat" or "decisions" (got "magic")`.
- [ ] 2.8 `it_should_reject_a_blank_decision_model`: 400 `Categorization model must be named (got "")`.
- [ ] 2.9 `it_should_reject_a_threshold_out_of_range`: 400 `Threshold must be between 0 and 1 (got 1.5)`.
- [ ] 2.10 `it_should_ignore_a_sent_openrouter_available`: `openrouter_available` is read-only, as `anthropic_available`.
- [ ] 2.11 `it_should_reset_failed_verdicts_when_the_engine_changes`: `changes_categorization` compares the engine.
- [ ] 2.12 `it_should_reset_failed_verdicts_when_the_decision_model_changes`: same for the OpenRouter model.
- [ ] 2.13 `it_should_reset_failed_verdicts_when_the_decision_threshold_changes`: same for the threshold.
- [ ] 2.14 `it_should_categorize_with_the_decision_model`: one decide request with the saved model, state and questions; 0.55 → `yes` reason `0.55`, 0.54 → `no` reason `0.54`, verdicts stored with the decision model and no chat calls.
- [ ] 2.15 `it_should_round_the_stored_probability_to_two_decimals`: 0.9945 → `yes` reason `0.99`.
- [ ] 2.16 `it_should_build_one_question_per_category_from_the_rules_and_prompt`: rules after `Rules:` and the description in `instructions`, `Belongs:`/`Does not belong:` as `criteria`.
- [ ] 2.17 `it_should_put_the_whole_prompt_in_instructions_without_belongs_lines`: no both lines → whole AI prompt in `instructions`, no criteria.
- [ ] 2.18 `it_should_use_the_saved_prompt_whole_when_it_has_no_rules_heading`: saved prompt without `Rules:` goes whole into each question.
- [ ] 2.19 `it_should_suffix_colliding_question_keys`: "AI News" and "AI news" → `ai_news`, `ai_news_2`.
- [ ] 2.20 `it_should_ask_a_refused_question_alone_and_store_the_others`: a refused question is asked alone in a second request; refused again → Retrying with 1 attempt, no `failed` verdict.
- [ ] 2.21 `it_should_fall_back_per_category_when_the_decision_request_is_rejected`: `DecisionCallRejected` on a multi-category request → one request per category in the same run, no retry without thinking.
- [ ] 2.22 `it_should_count_a_rejected_single_decision_request_as_a_failed_attempt`: rejected single-category request → Retrying with 1 attempt, category pending, no `failed` verdict.
- [ ] 2.23 `it_should_give_up_on_the_eleventh_failed_decision_categorization`: 10 failed attempts then rejected → Failed with a `failed` verdict.
- [ ] 2.24 `it_should_wait_when_openrouter_is_unavailable_for_categorization`: unavailable on the check or on the call → nothing stored, status and attempts kept, `RetryAt` +6h.
- [ ] 2.25 `it_should_wait_when_the_decision_model_isnt_listed`: unlisted model → no decide call, status and attempts kept, `RetryAt` +6h.
- [ ] 2.26 `it_should_count_a_decision_server_fault_as_a_failed_attempt`: plain error (429/503) → Retrying with 1 attempt.
- [ ] 2.27 `it_should_log_the_decision_verdict_with_its_probability`: info lines carry the video, category, verdict, probability text, tokens and duration.
- [ ] 2.28 Web: `it hides the decision engine option without an OpenRouter key`.
- [ ] 2.29 Web: `it saves only categorization_engine when switching to the decision model and shows its settings`, hiding the chat provider's model, effort, Advanced and thinking.
- [ ] 2.30 Web: `it lists OpenRouter decision models and marks a saved one not listed as (not available)`.
- [ ] 2.31 Web: `it shows a text field for the decision model when the OpenRouter check fails`.
- [ ] 2.32 Web: `it saves only the changed threshold and rejects one out of range` (`Threshold must be between 0 and 1 (got 1.5)`).
- [ ] 2.33 Web: `it says the key isn't set when the decisions engine is saved without one`.

## 3. Infrastructure adapters (TDD)

`OpenRouterDecisionsRepository`:

- [ ] 3.1 `it_should_list_decision_models_from_output_modalities_decisions`
- [ ] 3.2 `it_should_fail_the_check_on_an_answer_that_isnt_the_api`
- [ ] 3.3 `it_should_report_the_check_unavailable_without_a_key`
- [ ] 3.4 `it_should_post_the_decision_with_model_state_and_questions`
- [ ] 3.5 `it_should_read_the_noul_probabilities_and_usage`
- [ ] 3.6 `it_should_report_a_rejected_key_unknown_model_or_no_credit_as_unavailable`
- [ ] 3.7 `it_should_report_a_capability_bad_request_as_rejected`
- [ ] 3.8 `it_should_report_another_bad_request_as_rejected`
- [ ] 3.9 `it_should_report_a_timeout_or_dropped_request_as_rejected`
- [ ] 3.10 `it_should_report_an_answer_that_isnt_the_decisions_api_as_rejected`
- [ ] 3.11 `it_should_report_a_rate_limit_or_server_error_as_a_server_fault`
- [ ] 3.12 `it_should_report_a_connect_error_as_unavailable`
- [ ] 3.13 `it_should_never_print_the_api_key`
- [ ] 3.14 `it_should_list_decision_models_and_answer_on_the_real_api`: contract test, `#[ignore = "real OpenRouter: run scripts/run-tests.sh --contract"]`, module `openrouter_contract_tests`. Add `run_openrouter_contract` to `scripts/run-tests.sh` beside `run_anthropic_contract`: run `cargo test --locked -- --ignored openrouter_contract` only when `YARRTUBE_OPENROUTER_API_KEY` is set, else print skipped and why.

`serve.rs` config:

- [ ] 3.15 `it_should_have_no_openrouter_config_for_an_empty_key`
- [ ] 3.16 `it_should_default_the_openrouter_api_url`

`SqlitePreferencesRepository`:

- [ ] 3.17 `it_should_round_trip_the_engine_and_openrouter_settings`
- [ ] 3.18 `it_should_read_preferences_without_engine_or_openrouter_keys_as_their_defaults`

## 4. Verification

- [ ] 4.1 Docs:
  - `doc/INSTALLATION.md`: add `YARRTUBE_OPENROUTER_API_KEY` to the env table (never stored, returned or logged; optional decision engine).
  - `doc/AI.md`: the decision engine choice, model and threshold defaults from `evals/categories/decisions.md`, cost (about $0.0064 per 58 categorizations), what it sends (state and one question per category), why it has no temperature/thinking/effort, and the error mapping to waiting, server fault and rejected call.
  - `doc/ARCHITECTURE.md`: the `DecisionRepository` port, `OpenRouterDecisionsRepository` and `DecisionModelSearcher`.
  - `evals/categories/decisions.md` and `evals/categories/README.md`: no change needed (the 2026-12-15 entry already covers OpenRouter and Radius).
  Check every env var and endpoint named in the docs against `serve.rs` and `http/mod.rs`.
- [ ] 4.2 Run `scripts/run-tests.sh --lint --arch --web --rust`; every suite passes.
- [ ] 4.3 E2E route coverage needs a 2xx from `GET /api/llm/openrouter` through the UI: add `e2e-tests/openrouter-stub.js` (decision models list at `/models?output_modalities=decisions`, minimal `/decisions` answer), start every daemon with `YARRTUBE_OPENROUTER_API_KEY` and `YARRTUBE_OPENROUTER_API_URL` pointed at it, and add one scenario in `e2e-tests/tests/aiSettings.spec.js` that selects "Decision model" and sees the listed models. Run `scripts/run-tests.sh --e2e` once to confirm every route is covered.
- [ ] 4.4 Manual (agent):
  1. Start `scripts/run-local.sh --port <free port> --fresh-videos` without `YARRTUBE_OPENROUTER_API_KEY`. Open `/ai` with the Playwright MCP browser and assert no "Decision model" option is shown.
  2. Restart with a real key (never echo it). Assert "Decision model" is offered, select it, assert the Model list shows OpenRouter's decision models (`typesafe/jev-1.14` present) and selecting one plus a threshold sends a `PATCH` with only the changed fields.
  3. Seed a channel with one downloaded, subtitled video through the HTTP API, let its categorization run on the decision engine, and check the logs for the OpenRouter call (tokens, cost, duration) and a stored verdict whose reason is `0.xx`.
  4. Stop the server and delete `yarrtube.sqlite3` and the fresh videos dir.
- [ ] 4.5 Manual (human): read a few decision verdicts on your own library and judge them; check the OpenRouter spend against the per-video estimate in `doc/AI.md`; confirm whether the Radius adapter is wanted (the open backend question).
