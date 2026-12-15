# Tasks

The threshold default `0.55` and the eval's pick come from the 2026-12-15 entry
in `evals/categories/decisions.md` (9 of 9 categories at 0.55, 5 wrong, 10
missed, $0.0063 per 58 videos; the same model through Radius matches on 521 of
522 verdicts). No model is defaulted: `openrouter_categorization_model` starts
`null` and the user picks one from OpenRouter's list (`Pick a decision model`
rejects saving decisions without one); the eval's pick stays in
`evals/categories/decisions.md` only. Decision (2026-12-15): OpenRouter only,
no `decisions_provider` preference; a Radius adapter comes in a separate change
behind the same port.

## 1. Walking skeleton

- [ ] 1.1 Create every type and signature from design.md's Types & Signatures in the files it names, and wire them end to end. Bodies return trivial values; no `todo!()`. Done when `cargo build` succeeds and `scripts/run-tests.sh --lint --arch --web --rust` passes with no new tests. The pieces:
  - **Domain.** `CategorizationEngine`, `Threshold`, `OpenRouterSettings` (model `Option`, default `None`; threshold default `0.55`). `domain/decision_engine` with `DecisionModel`, `DecisionServer`, `DecisionRequest`, `DecisionState`, `DecisionQuestion`, `DecisionCriteria`, `DecisionReply`, `DecisionAnswer`, `DecisionEngineUnavailable`, `DecisionCallRejected`, `ReadDecisionServerError`. `CategorizationCall::decisions`, `CategorizationQuestion::decision_request` (trivial empty request). `DecisionModelSearcher`. `VideoCategoryVerdict` gains `probability: Option<f64>` plus `decided`/`rescored`; `VideoCategoryVerdictRepository` gains `find_with_probability`; `VideoCategoryAssignerApi` gains `rescore_decision_verdicts`; `migrations/0040_verdict_probability.sql` adds nullable `probability REAL`.
  - **Preferences.** `Preferences` gains `categorization_engine` and `openrouter`; `PreferencesChange` gains the three fields (model `Option<Option<CategorizationModel>>`); `Preferences::apply` takes `openrouter_available`; `changes_categorization` starts comparing them; `ResolvedPreferences`, `PreferencesSearcher` and `PreferencesUpdater` gain `openrouter_available`; `PreferencesUpdater` gains `video_category_assigner` and its `update` re-scores verdicts on a threshold change.
  - **Services.** `VideoCategorizer` gains `decision_repository` and `CategorizationJob.connection` becomes `Option<LlmConnection>`; `CheckedModel`; `check_server` and `rejected_categories` keep their chat behaviour and return trivial/unavailable values for decisions.
  - **Infrastructure.** `DecisionRepository` port and `FakeDecisionRepository` in `decision_repository.rs`. Stubs for `OpenRouterDecisionsRepository`, `OpenRouterConfig`, `OpenRouterApiKey`. `InfrastructureSettings.openrouter`, `InfrastructureContainer.decision_repository` and `openrouter_available`; `serve.rs` reads `openrouter_config()`.
  - **HTTP.** `application/http/llm`: `GET /api/llm/openrouter` registered, answering 404 without a key. Preferences DTOs (response + patch) gain the fields, with `openrouter_categorization_model` nullable (absent keeps, null clears); `StoredPreferences` keys added.
  - **Web.** `types.ts` fields (`openrouter_categorization_model: string | null`) and `CategorizationEngine`, `OpenRouterModel`/`OpenRouterServer`; `client.ts` `fetchOpenRouter`, `queries.ts` `useOpenRouter`; `aiSettingsForm.ts` fields; fixtures in `helpers.tsx`.

## 2. Behaviour (TDD)

- [ ] 2.1 `it_should_list_openrouter_decision_models_in_the_listed_order`: `GET /api/llm/openrouter` returns the models in the order the repository lists them, with name, display name and context window.
- [ ] 2.2 `it_should_answer_404_when_openrouter_isnt_configured`: no key gives 404 `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`.
- [ ] 2.3 `it_should_answer_502_when_openrouter_cant_be_reached`: an unreachable repository gives 502 `Could not reach OpenRouter: connection refused`.
- [ ] 2.4 `it_should_read_the_decision_defaults_and_availability`: engine `chat`, decision model `null`, threshold `0.55`, `openrouter_available` follows the key.
- [ ] 2.5 `it_should_save_the_decisions_engine_and_settings`: with a key, engine, model `nace-ai/drex-max-v2` and threshold save and leave the Ollama, Anthropic and summary settings untouched.
- [ ] 2.6 `it_should_reject_the_decisions_engine_without_a_key`: with a model in the patch, 400 `Set YARRTUBE_OPENROUTER_API_KEY to use decision models` and nothing saved.
- [ ] 2.7 `it_should_reject_the_decisions_engine_without_a_model`: with a key and model `null`, patching engine `decisions` gives 400 `Pick a decision model`, nothing saved.
- [ ] 2.8 `it_should_reject_categorization_on_with_decisions_without_a_model`: stored engine `decisions`, categorization off, model `null`; patching `categorization_enabled` `true` gives 400 `Pick a decision model`, nothing saved.
- [ ] 2.9 `it_should_allow_clearing_the_decision_model_while_categorization_is_off`: stored engine `decisions`, categorization off, model set; patching `openrouter_categorization_model` `null` gives 200 and `null`.
- [ ] 2.10 `it_should_reject_an_unknown_engine`: 400 `Categorization engine must be "chat" or "decisions" (got "magic")`.
- [ ] 2.11 `it_should_reject_a_blank_decision_model`: 400 `Categorization model must be named (got "")`.
- [ ] 2.12 `it_should_reject_a_threshold_out_of_range`: 400 `Threshold must be between 0 and 1 (got 1.5)`.
- [ ] 2.13 `it_should_ignore_a_sent_openrouter_available`: `openrouter_available` is read-only, as `anthropic_available`.
- [ ] 2.14 `it_should_reset_failed_verdicts_when_the_engine_changes`: `changes_categorization` compares the engine.
- [ ] 2.15 `it_should_reset_failed_verdicts_when_the_decision_model_changes`: same for the OpenRouter model.
- [ ] 2.16 `it_should_reset_failed_verdicts_when_the_decision_threshold_changes`: same for the threshold.
- [ ] 2.17 `it_should_move_a_video_out_of_a_category_when_the_threshold_is_raised`: a `yes` decision verdict at probability `0.60` with threshold `0.55` is in "Tech"; patching threshold `0.70` flips it to `no` (probability `0.60`, reason `None`, same model and decided_at) and removes the membership immediately, with no API call.
- [ ] 2.18 `it_should_move_a_video_into_a_category_when_the_threshold_is_lowered`: a `no` decision verdict at probability `0.60` with threshold `0.70` is outside "Tech"; patching threshold `0.55` flips it to `yes` (probability `0.60`, reason `None`) and adds the membership immediately, with no API call.
- [ ] 2.19 `it_should_categorize_with_the_decision_model`: one decide request with the saved model `nace-ai/drex-max-v2`, state and questions; 0.55 → `yes`, 0.54 → `no`, 0.9945 → `yes`; each verdict stores the unrounded probability with no reason, the model stored, no chat calls.
- [ ] 2.20 `it_should_wait_when_no_decision_model_is_saved`: stored engine decisions with `openrouter_categorization_model` `None` → no find or decide call, status and attempts kept, `RetryAt` +6h, no verdict.
- [ ] 2.21 `it_should_build_one_question_per_category_from_the_rules_and_prompt`: rules after `Rules:` and the description in `instructions`, `Belongs:`/`Does not belong:` as `criteria`.
- [ ] 2.22 `it_should_put_the_whole_prompt_in_instructions_without_belongs_lines`: no both lines → whole AI prompt in `instructions`, no criteria.
- [ ] 2.23 `it_should_use_the_saved_prompt_whole_when_it_has_no_rules_heading`: saved prompt without `Rules:` goes whole into each question.
- [ ] 2.24 `it_should_suffix_colliding_question_keys`: "AI News" and "AI news" → `ai_news`, `ai_news_2`.
- [ ] 2.25 `it_should_ask_a_refused_question_alone_and_store_the_others`: a refused question is asked alone in a second request; refused again → Retrying with 1 attempt, no `failed` verdict.
- [ ] 2.26 `it_should_fall_back_per_category_when_the_decision_request_is_rejected`: `DecisionCallRejected` on a multi-category request → one request per category in the same run, no retry without thinking.
- [ ] 2.27 `it_should_count_a_rejected_single_decision_request_as_a_failed_attempt`: rejected single-category request → Retrying with 1 attempt, category pending, no `failed` verdict.
- [ ] 2.28 `it_should_give_up_on_the_eleventh_failed_decision_categorization`: 10 failed attempts then rejected → Failed with a `failed` verdict.
- [ ] 2.29 `it_should_wait_when_openrouter_is_unavailable_for_categorization`: unavailable on the check or on the call → nothing stored, status and attempts kept, `RetryAt` +6h.
- [ ] 2.30 `it_should_wait_when_the_decision_model_isnt_listed`: unlisted model → no decide call, status and attempts kept, `RetryAt` +6h.
- [ ] 2.31 `it_should_count_a_decision_server_fault_as_a_failed_attempt`: plain error (429/503) → Retrying with 1 attempt.
- [ ] 2.32 `it_should_log_the_decision_verdict_with_its_probability`: info lines carry the video, category, verdict, probability, tokens and duration.
- [ ] 2.33 Web: `it hides the decision engine option without an OpenRouter key`.
- [ ] 2.34 Web: `it saves the decision engine and picked model and shows its settings`, hiding the chat provider's model, effort, Advanced and thinking.
- [ ] 2.35 Web: `it shows the daemon message when saving decisions without a model` (400 `Pick a decision model` in the bar).
- [ ] 2.36 Web: `it lists OpenRouter decision models with a placeholder when none is saved` (`Pick a model`).
- [ ] 2.37 Web: `it marks a saved decision model not listed as (not available)`.
- [ ] 2.38 Web: `it shows a text field for the decision model when the OpenRouter check fails` (empty when none saved).
- [ ] 2.39 Web: `it saves only the changed threshold and rejects one out of range` (`Threshold must be between 0 and 1 (got 1.5)`).
- [ ] 2.40 Web: `it says the key isn't set when the decisions engine is saved without one`.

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

`SqliteVideoCategoryVerdictRepository`:

- [ ] 3.19 `it_should_round_trip_the_probability_and_keep_the_reason_null`
- [ ] 3.20 `it_should_read_only_verdicts_with_a_probability`

## 4. Verification

- [ ] 4.1 Docs:
  - `doc/INSTALLATION.md`: add `YARRTUBE_OPENROUTER_API_KEY` to the env table (never stored, returned or logged; optional decision engine).
  - `doc/AI.md`: the decision engine choice, model picked from OpenRouter's list (no default; the eval's pick is in `evals/categories/decisions.md`), threshold default `0.55`, changing the threshold re-scores stored verdicts immediately with no API call, cost (about $0.0064 per 58 categorizations), what it sends (state and one question per category), why it has no temperature/thinking/effort, and the error mapping to waiting, server fault and rejected call.
  - `doc/ARCHITECTURE.md`: the `DecisionRepository` port, `OpenRouterDecisionsRepository`, `DecisionModelSearcher`, and decision verdicts storing `probability` while `reason` stays empty.
  - `evals/categories/decisions.md` and `evals/categories/README.md`: no change needed (the 2026-12-15 entry already covers OpenRouter and Radius).
  Check every env var and endpoint named in the docs against `serve.rs` and `http/mod.rs`.
- [ ] 4.2 Run `scripts/run-tests.sh --lint --arch --web --rust`; every suite passes.
- [ ] 4.3 E2E route coverage needs a 2xx from `GET /api/llm/openrouter` through the UI: add `e2e-tests/openrouter-stub.js` (decision models list at `/models?output_modalities=decisions`, minimal `/decisions` answer), start every daemon with `YARRTUBE_OPENROUTER_API_KEY` and `YARRTUBE_OPENROUTER_API_URL` pointed at it, and add one scenario in `e2e-tests/tests/aiSettings.spec.js` that selects "Decision model", picks a listed model and sees the decision settings. Run `scripts/run-tests.sh --e2e` once to confirm every route is covered.
- [ ] 4.4 Manual (agent):
  1. Start `scripts/run-local.sh --port <free port> --fresh-videos` without `YARRTUBE_OPENROUTER_API_KEY`. Open `/ai` with the Playwright MCP browser and assert no "Decision model" option is shown.
  2. Restart with a real key (never echo it). Assert "Decision model" is offered; selecting it without a model and saving shows `Pick a decision model`; pick a listed model (no hard-coded default) plus a threshold and assert the `PATCH` carries only the changed fields.
  3. Seed a channel with one downloaded, subtitled video through the HTTP API, let its categorization run on the decision engine, and check the logs for the OpenRouter call (tokens, cost, duration) and a stored verdict with a stored probability and empty reason.
  4. Change the threshold in `/ai` and assert the stored verdict/membership flips at once from the stored probability with no new OpenRouter call.
  5. Stop the server and delete `yarrtube.sqlite3` and the fresh videos dir.
- [ ] 4.5 Manual (human): read a few decision verdicts on your own library and judge them; check the OpenRouter spend against the per-video estimate in `doc/AI.md`.
