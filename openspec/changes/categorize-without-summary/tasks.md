# Tasks

## 1. Walking skeleton

- [x] 1.1 Create every type and signature from design.md's Types & Signatures in the files it names, and wire them end to end. Bodies return trivial values; no `todo!()`. Done when: `cargo build` succeeds and `scripts/run-tests.sh --lint --arch --web --rust` passes with no new tests. The pieces:
  - **Domain.** `CategorizationSettings.without_summary` (default `false`) and `PreferencesChange.categorization_without_summary`; `changes_categorization` ignores it; `Subtitles::wont_be_fetched` (returns `false`); `CategorizationSubject`, `VideoDetails::of` (returns `Default`) and `is_empty` (returns `true`) and `CategorizationQuestion::new` taking the subject; `CategorizationJob.subject`; `VideoCategorizer::new` taking `Arc<dyn VideoMetadataRepository>` and `subject` returning `Err(Skip::NotWanted("the video has no summary"))` for now; `VideoReconciler::categorization_wanted` unchanged.
  - **Infrastructure.** `StoredPreferences.categorization_without_summary` and its `From`/`Into` mapping; `serve.rs` and the test composition helpers (`sync_video_task/tests.rs`, `categorize_video_task/tests.rs`) pass the metadata repository to `VideoCategorizer::new`.
  - **HTTP.** The preferences `UpdatePreferencesRequest`, `PreferencesResponse` fields and their mapping.
  - **Web.** `Preferences`/`PreferencesPatch` in `api/types.ts`, `aiSettingsForm.ts` form field and patch, `aiChanges.ts` name, the fixture builder in `web/src/test/helpers.tsx`; the switch in `AiSettingsView.tsx` is added in 2.16.

## 2. Behaviour (TDD)

- [x] 2.1 `it_should_default_categorization_without_summary_to_false`: `GET /api/preferences` on a fresh database answers `categorization_without_summary` `false`.
- [x] 2.2 `it_should_save_categorization_without_summary`: `PATCH /api/preferences` with only `categorization_without_summary` `true` answers 200 with `true` and every other preference unchanged.
- [x] 2.3 `it_should_keep_failed_verdicts_when_categorization_without_summary_changes`: a `failed` verdict with a Failed categorization is kept and stays Failed when the opt-in is turned on.
- [x] 2.4 `it_should_categorize_a_video_without_subtitles_from_its_details`: subtitles `Unavailable`, no summary, opt-in on, metadata with plot, genre and tags; one call whose user message holds `Description:`, `Genre:`, `YouTube tags:` and the no-summary note and no `Summary:`; verdict stored, categorization Done.
- [x] 2.5 `it_should_skip_a_video_without_subtitles_that_has_no_description_or_tags`: subtitles `Unavailable`, no summary, opt-in on, no stored metadata (and again with only a genre); the model is not asked, no verdict is stored and the categorization is unchanged.
- [x] 2.6 `it_should_judge_a_video_with_a_summary_from_its_summary_even_with_the_opt_in_on`: Done summary and opt-in on; the user message holds `Summary:` and no `Description:`, `Genre:` or `YouTube tags:`.
- [x] 2.7 `it_should_skip_a_video_without_subtitles_when_the_opt_in_is_off`: subtitles `Unavailable`, opt-in off; the model is not asked, no verdict, categorization unchanged.
- [x] 2.8 `it_should_skip_a_video_whose_subtitles_are_still_pending`: subtitles `Pending` or `Retrying`, opt-in on; the model is not asked and no verdict is stored.
- [x] 2.9 `it_should_categorize_from_the_details_when_the_subtitle_retries_gave_up`: subtitles `Failed`, opt-in on; asked from the details.
- [x] 2.10 `it_should_schedule_a_categorization_for_a_video_without_subtitles_when_the_opt_in_is_on`: sync of a video with `Unavailable` subtitles, a description, a pending category and the opt-in on schedules `CategorizeVideo`.
- [x] 2.11 `it_should_not_schedule_a_categorization_for_a_video_without_subtitles_when_the_opt_in_is_off`: the same video with the opt-in off schedules no `CategorizeVideo`.
- [x] 2.12 `it_should_not_schedule_a_categorization_while_subtitles_are_still_pending`: `Pending` subtitles with the opt-in on schedules `FetchSubtitles` when due, never `CategorizeVideo`.
- [ ] 2.13 `it_should_not_schedule_a_categorization_for_a_video_without_subtitles_that_has_no_description_or_tags`: `Unavailable` subtitles, opt-in on, a pending category and no metadata (or metadata with only a genre); nothing scheduled.
- [ ] 2.14 `it_should_not_schedule_a_categorization_for_a_video_without_subtitles_when_the_source_has_summaries_off`: channel with `summaries_enabled` `false` and `categorization_enabled` `true`, subtitles `Unavailable`, opt-in on; nothing scheduled.
- [ ] 2.15 Web: `it hides the categorizing without subtitles switch while categorization is off` (no switch until AI, summaries and categorization are on; off on a fresh install).
- [ ] 2.16 Web: `it saves only categorization_without_summary when the switch is turned on` (the save bar names "Categorize videos without subtitles"; `PATCH /api/preferences` holds only that field).

## 3. Infrastructure adapters (TDD)

`SqlitePreferencesRepository`:

- [ ] 3.1 `it_should_round_trip_categorization_without_summary`
- [ ] 3.2 `it_should_read_preferences_without_categorization_without_summary_as_false`

## 4. Verification

- [ ] 4.1 Docs:
  - `doc/AI.md`: the "Categorize videos without subtitles" opt-in, which videos it covers (subtitles `Unavailable` or `Failed`, and a description or YouTube tags), the skip when there are neither, and the fields the model gets.
  - `doc/CATEGORIES.md`: categorization of a video without a summary - only with a description or YouTube tags - and that it stays off unless the option is turned on.
- [x] 4.2 Evaluations (the user's go given 2026-12-15): `--no-summary` was added to `evals/categories/eval.py`, with `--provider openai` (env `YARRTUBE_OPENAI_API_URL` and `YARRTUBE_OPENAI_API_KEY`) to reach oddin-llm, and run as `deepseek-v4.1-flash` with and without a summary: on the same 58 videos 6 wrong / 8 missed / 0 errors with a summary (8 of 9 categories pass) against 8 wrong / 11 missed / 0 errors without (7 of 9 pass). Recorded in `evals/categories/decisions.md`; `videos.json` holds no description or YouTube tags, so the no-summary run measured the message with title and chapters only, as the entry says.
- [ ] 4.3 Run `scripts/run-tests.sh --lint --arch --web --rust`; every suite passes.
- [ ] 4.4 Run `openspec validate categorize-without-summary` (pending: the CLI is not installed on this machine).
- [ ] 4.5 Manual (agent): start `scripts/run-local.sh --port <free port> --fresh-videos`, open `/settings/ai` with the Playwright MCP browser, turn AI features, Summaries and Categorization on, assert the "Categorize videos without subtitles" switch appears off; turn it on and activate "Save changes"; assert the save bar names it and the `PATCH /api/preferences` body holds only `categorization_without_summary` `true`; reload and assert it is still on. Stop the server and delete `yarrtube.sqlite3` and the fresh videos dir.
- [ ] 4.6 Manual (human): turn the option on against your own library and read a few categorizations of no-subtitle videos (toy and monster-truck ones) for face validity; check the Anthropic Console spend against the extra calls.
