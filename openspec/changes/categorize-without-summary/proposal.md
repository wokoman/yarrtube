# Proposal

## Why

A video without subtitles never gets a summary, and categorization only judges
videos from their summary, so such a video can never join an AI category. For
kids' YouTube that's a big share of the library: toy and monster-truck videos
are often music over footage, with no speech to caption.

Tagging already works without a summary, from the title, channel, chapters,
description and YouTube tags. Categorization can use the same fields for a
video that will never have a summary, while a video with a summary is judged
exactly as today.

## What Changes

- **A new opt-in preference, `categorization_without_summary`, default
  `false`.** While it is off nothing changes: a video without a summary is not
  categorized. Turning it on (or off) resets no verdict and re-queues
  nothing; videos that become eligible are categorized on their next sync.
- **Which videos qualify without a summary.** A video whose subtitles have
  settled without a file — `Unavailable` (a conclusive miss on a video at
  least 7 days old) or `Failed` (the subtitle retries gave up) — and that has
  a YouTube description or YouTube tags (non-empty). With neither it is
  skipped: no call, no verdict, its categorization left as it is, since the
  eval showed title and chapters alone give more wrong yeses; a genre alone
  doesn't count. A video whose subtitles are still `Pending` or `Retrying`
  waits: a summary may still come. The video's source still needs both
  `summaries_enabled` and `categorization_enabled`, and the category must
  still be pending for it.
- **What the model is asked.** For a video with no summary the user message
  keeps the title, channel, length and chapters and adds the description
  (first 1,500 characters), genre and YouTube tags (first 15) — the fields
  tagging uses, cut the same way — and a line saying the video has no
  subtitles, so there is no summary, and to answer false when the details
  aren't enough. The `Summary:` line is omitted. The saved categorization
  prompt (or the shipped `v2-batch`) is the system message, unchanged; it
  already says "If the details aren't enough to tell, the answer is no."
- **Videos with a summary are judged as today**, whatever the opt-in says.
- **Verdicts stand.** If subtitles and a summary arrive later (a manual
  retry), the verdicts already written for the video stay; removing a verdict
  re-asks it.
- **Settings → AI.** The "Categorization" card gets a "Categorize videos
  without subtitles" switch, shown only while categorization is on, with a
  short description; it saves `categorization_without_summary`.
- **Docs.** `doc/AI.md` and `doc/CATEGORIES.md`.
- **Eval.** `evals/categories/eval.py` gains a `--no-summary` user-message
  mode and `--provider openai` for an OpenAI-compatible server. The
  2026-12-15 run on `deepseek-v4.1-flash` (with and without a summary) is in
  `evals/categories/decisions.md`: without a summary 8 wrong / 11 missed
  against 6 wrong / 8 missed on the same 58 videos, 7 of 9 categories
  passing instead of 8. `videos.json` holds no description or YouTube tags,
  so that run measured the message with title and chapters only.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `video-categorization`:
  - "When A Video Is Categorized" also schedules a video with no summary when
    the opt-in is on, its subtitles are settled without a file and it has a
    description or YouTube tags
  - new "Categorizing Without A Summary": the details the question holds, the
    note that there is no summary, and the skip when there are neither
    description nor tags
  - "What The Model Is Asked" holds the no-summary user message
  - "Failed Verdicts Reset" and "Settings Changes Keep Verdicts" leave
    verdicts alone when `categorization_without_summary` changes
- `preferences`:
  - new `categorization_without_summary` boolean, default `false`
  - "Categorization Settings": changing it does not reset failed
    categorizations
- `ai-settings-ui`:
  - "Categorization Section": the "Categorize videos without subtitles"
    switch and its "unsaved changes" name

## Impact

- Rust domain:
  - `domain/preferences`: `CategorizationSettings.without_summary`,
    `PreferencesChange.categorization_without_summary`,
    `Preferences::changes_categorization` ignores it
  - `domain/video`: `Subtitles::wont_be_fetched`
  - `domain/video_category`: `CategorizationSubject`, `VideoDetails` (built
    only by `of`, `None` without a description or YouTube tags),
    `CategorizationQuestion::new` takes the subject
  - `domain/services`: `VideoCategorizer` reads `VideoMetadata` and chooses the
    subject, `VideoReconciler::categorization_wanted` reads it too and opens
    the gate
- Rust infrastructure: the stored preferences JSON gains
  `categorization_without_summary` (missing reads as `false`, no SQL
  migration); `serve.rs` passes the metadata repository to `VideoCategorizer`
  (the reconciler already has it)
- HTTP: preferences DTOs (`GET` and `PATCH /api/preferences`)
- Web: `api/types.ts`, `lib/aiSettingsForm.ts`, `lib/aiChanges.ts`,
  `components/AiSettingsView.tsx`, the fixture builders in
  `web/src/test/helpers.tsx` and their tests
- e2e: none — same `PATCH /api/preferences` route, no new endpoint
- Evals: `evals/categories/eval.py` (`--no-summary`), `videos.json` fields if
  the run needs them, `evals/categories/decisions.md`
- Docs: `doc/AI.md`, `doc/CATEGORIES.md`
- Cost: one model call per pending category only for videos the user opted
  in to categorize without a summary that have a description or YouTube tags

```mermaid
---
title: Categorizing without a summary — modules touched
---
flowchart LR
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900
  classDef removed fill:#f8d4d4,stroke:#c62828,stroke-dasharray:4
  subgraph web[Web]
    UI[AiSettingsView]:::changed
    F[aiSettingsForm + aiChanges]:::changed
  end
  subgraph application[Application]
    HP[http/preferences]:::changed
    T[categorize_video / sync_video tasks]
  end
  subgraph domain[Domain]
    P[Preferences + CategorizationSettings]:::changed
    S[Subtitles::wont_be_fetched]:::new
    Q[CategorizationQuestion + CategorizationSubject + VideoDetails]:::changed
    VC[VideoCategorizer]:::changed
    VR[VideoReconciler]:::changed
  end
  subgraph infrastructure[Infrastructure]
    SP[SqlitePreferencesRepository]:::changed
    M[SqliteVideoMetadataRepository]
    CR[serve.rs composition root]:::changed
  end
  subgraph evals[Evals]
    E[eval.py --no-summary]:::changed
  end
  UI --> F --> HP --> P
  P --> SP
  T --> VR --> VC
  VC --> Q
  VC --> S
  VC --> M
  CR --> VC
  E -. optional run .-> Q
```
