# Design

## Review

- Opt-in `categorization_without_summary`, default off, not on for everyone (decided with the user); flipping it resets and re-queues nothing, so it is ignored by `changes_categorization` like `categorization_enabled`.
- A video without a summary qualifies only while its subtitles are settled and not Done (`Unavailable` or `Failed`), not `Pending`/`Retrying` (a summary may still arrive), and only with a non-empty stored YouTube description (at most 500 characters) or YouTube tags; with neither it is skipped, not judged from title and chapters alone, because the 2026-12-15 eval showed that makes more wrong yeses. Genre alone doesn't count.
- Sources still need both `summaries_enabled` and `categorization_enabled` (`owner.categorizes()`); no source-side change.
- The "no summary" instruction lives in the code-built user message, not a new system prompt version; the shipped `v2-batch` already says "If the details aren't enough to tell, the answer is no", and saved prompts keep working.
- Verdicts made without a summary stand if subtitles and a summary arrive later; removing a verdict re-asks it.
- New/changed names: `CategorizationSubject`, `VideoDetails` (`of`, `None` when there's nothing to judge from), `CategorizationSettings.without_summary`, `Subtitles::wont_be_fetched`, `VideoCategorizer` takes `VideoMetadataRepository`, `VideoReconciler::categorization_wanted` reads it too, DTO field `categorization_without_summary`.
- SQLite schema or migration changes: none; preferences JSON gains `categorization_without_summary` (missing reads as `false`).
- Out of scope: sources with `summaries_enabled` false, re-asking verdicts when a summary arrives, a new prompt version.
- Risks and assumptions: `VideoMetadata` is stored for downloaded videos during reconcile, so a video whose metadata is missing or failed to store is skipped until it is stored; `evals/categories/videos.json` has no description or YouTube tags, so its 2026-12-15 `--no-summary` run measured the skipped case (title and chapters only), not what an eligible video is sent.
- Check: the ## Test Plan test names are the behaviour contract; review those and the final /audit-change result, not the prose below.

## Diagrams

Colours: green = new, yellow = changed, red = removed, plain = unchanged.

```mermaid
---
title: Categorizing without a summary — types
---
classDiagram
  classDef new fill:#d4f5d4,stroke:#2e7d32
  classDef changed fill:#fff1c2,stroke:#b58900

  class CategorizationSettings {
    enabled bool
    without_summary bool
  }
  class CategorizationSubject {
    <<enum>>
    Summary(SummaryText)
    Details(VideoDetails)
  }
  class VideoDetails {
    description String
    genre String
    tags Vec~String~
    of(metadata Option~VideoMetadata~)$ Option~VideoDetails~
  }
  class Subtitles {
    wont_be_fetched() bool
  }
  class CategorizationQuestion {
    new(video, source_name, subject, categories)$
    user_message() String
  }
  class VideoCategorizer {
    new(.., video_metadata_repository, ..)
    subject(video, preferences) CategorizationSubject
  }
  class VideoReconciler {
    categorization_wanted(video, owner) bool
  }
  class Preferences {
    changes_categorization(other) bool
  }
  class CategorizationJob {
    subject CategorizationSubject
  }
  class SummaryText
  class VideoMetadata
  class Category

  Preferences *-- CategorizationSettings
  CategorizationQuestion --> CategorizationSubject
  CategorizationSubject --> SummaryText
  CategorizationSubject --> VideoDetails
  VideoDetails ..> VideoMetadata : reads
  VideoCategorizer --> CategorizationQuestion
  VideoCategorizer --> CategorizationJob
  CategorizationJob --> CategorizationSubject
  VideoCategorizer ..> VideoMetadata : reads
  VideoCategorizer ..> Subtitles : wont_be_fetched
  VideoCategorizer ..> CategorizationSettings
  VideoReconciler ..> Subtitles : wont_be_fetched
  VideoReconciler ..> CategorizationSettings
  VideoReconciler ..> VideoMetadata : reads
  VideoReconciler ..> VideoDetails : of
  CategorizationQuestion ..> Category

  class CategorizationSettings:::changed
  class CategorizationSubject:::new
  class VideoDetails:::new
  class Subtitles:::changed
  class CategorizationQuestion:::changed
  class VideoCategorizer:::changed
  class VideoReconciler:::changed
  class Preferences:::changed
  class CategorizationJob:::changed
```

```mermaid
---
title: Sync decides whether a video without a summary is categorized
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant R as VideoReconciler
    participant C as VideoCategorizer
  end
  box Unchanged
    participant T as sync_video task
    participant P as Preferences
    participant V as Video
    participant M as VideoMetadataRepository
    participant Q as TaskRepository
  end
  T->>R: schedule_steps(video, owner)
  R->>P: preferences()
  P-->>R: Preferences{categorization.without_summary}
  alt summary Done
    R->>R: summary Done, wants categorization
  else without_summary on and subtitles Unavailable or Failed
    R->>V: subtitles.wont_be_fetched()
    V-->>R: true
    R->>M: find(video.id)
    M-->>R: Option<VideoMetadata>
    alt VideoDetails::of(metadata) is None
      R-->>T: no description or tags, no Categorize
    end
  else otherwise
    R-->>T: categorization_wanted = false, no Categorize
  end
  R->>C: pending(video, owner)
  C-->>R: Vec<Category> (non-empty)
  opt categorization_wanted and is_categorization_due(now)
    R->>Q: schedule(Task::CategorizeVideo{video_id})
  end
```

```mermaid
---
title: Categorization run picks the subject and asks the model
---
sequenceDiagram
  box rgb(255,241,194) Changed
    participant VC as VideoCategorizer
    participant Q as CategorizationQuestion
  end
  box rgb(212,245,212) New
    participant VD as VideoDetails
  end
  box Unchanged
    participant T as categorize_video task
    participant SR as VideoSummaryRepository
    participant MR as VideoMetadataRepository
    participant LS as LlmServerRepository
  end
  T->>VC: categorize(video)
  alt summary.status == Done
    VC->>SR: find(video.id)
    SR-->>VC: SummaryText
    VC->>VC: subject = Summary(text)
  else without_summary on and subtitles.wont_be_fetched()
    VC->>MR: find(video.id)
    MR-->>VC: Option<VideoMetadata>
    VC->>VD: of(metadata)
    VD-->>VC: Option<VideoDetails>
    alt None
      VC-->>T: Skip::NotWanted("the video has no description or tags"), Settled
    else Some(details)
      VC->>VC: subject = Details(details)
    end
  else otherwise
    VC-->>T: Skip::NotWanted("the video has no summary"), Settled
  end
  VC->>Q: new(video, source_name, &subject, categories)
  VC->>LS: chat(connection, &question.chat(call, thinks))
  alt summary Done (unchanged shape)
    Q-->>LS: Title, Channel, Duration, Chapters, Summary, Categories, JSON ask
  else Details
    Q-->>LS: Title, Channel, Duration, Chapters, Description, Genre, YouTube tags, no-summary note, Categories, JSON ask
  end
  LS-->>VC: LlmReply -> verdicts stored as today
```

## Types & Signatures

```rust
// src/domain/preferences/categorization_settings.rs
pub struct CategorizationSettings {
    pub enabled: bool,
    /// Categorize a video that will never have a summary from its details.
    /// Opt-in; false by default.
    pub without_summary: bool,
    // ..existing fields
}

// src/domain/preferences/preferences_change.rs
pub struct PreferencesChange {
    // ..existing fields
    pub categorization_without_summary: Option<bool>,
}

// src/domain/preferences/preferences.rs
impl Preferences {
    /// `categorization_without_summary` is ignored like `enabled`: it
    /// changes which videos are asked, not how a call is made.
    pub fn changes_categorization(&self, other: &Self) -> bool;
}
```

```rust
// src/domain/video/subtitles.rs
impl Subtitles {
    /// Settled without a file: Unavailable (YouTube has none) or Failed
    /// (the retries gave up). Pending and Retrying may still deliver.
    pub fn wont_be_fetched(&self) -> bool;
}
```

```rust
// src/domain/video_category/categorization_question.rs
/// What the question tells the model about the video: its summary, or —
/// a video that will never have one — its details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CategorizationSubject {
    Summary(SummaryText),
    Details(VideoDetails),
}

/// The fields a video without a summary is judged from: the stored
/// description (at most 500 characters), its genre and its first 15
/// YouTube tags — the same fields tagging uses. Built only by `of`, so it
/// always has a description or YouTube tags to judge from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoDetails {
    description: String,
    genre: String,
    tags: Vec<String>,
}

impl VideoDetails {
    /// `None` when the metadata has neither a description nor YouTube tags;
    /// genre alone doesn't count.
    pub fn of(metadata: Option<&VideoMetadata>) -> Option<Self>;
}

impl CategorizationQuestion {
    pub fn new(
        video: &Video,
        source_name: &str,
        subject: &CategorizationSubject,
        categories: &[Category],
    ) -> Self;
    /// The unchanged message for a summary; otherwise the details, a
    /// "No summary" line, and no `Summary:` line.
    pub fn user_message(&self) -> String;
}
```

```rust
// src/domain/services/video_categorizer.rs (private)
struct CategorizationJob {
    preferences: Preferences,
    connection: LlmConnection,
    call: CategorizationCall,
    thinking: bool,
    owner: VideoOwner,
    subject: CategorizationSubject,
    pending: Vec<Category>,
}

impl VideoCategorizer {
    pub fn new(
        // ..existing parameters..
        video_summary_repository: Arc<dyn VideoSummaryRepository>,
        video_metadata_repository: Arc<dyn VideoMetadataRepository>,
        // ..existing parameters..
    ) -> Self;

    /// Summary when the summary is Done; Details when the opt-in is on,
    /// the subtitles will never arrive and the metadata has a description
    /// or YouTube tags; else NotWanted.
    fn subject(
        &self,
        video: &Video,
        preferences: &Preferences,
    ) -> Result<CategorizationSubject, Skip>;
}

// src/domain/services/video_reconciler.rs (private)
impl VideoReconciler {
    /// Summarized, or without a summary under the opt-in with a description
    /// or YouTube tags.
    fn categorization_wanted(&self, video: &Video, owner: &VideoOwner) -> anyhow::Result<bool>;
}
```

```rust
// src/application/http/preferences/dto.rs
pub struct UpdatePreferencesRequest {
    // ..existing fields
    pub categorization_without_summary: Option<bool>,
}

pub struct PreferencesResponse {
    // ..existing fields
    pub categorization_without_summary: bool,
}
```

## Call Stack

Sync decides:

1. `sync_video` task → `VideoReconciler::schedule_steps(video, summaries_wanted, categorization_wanted, tagging_wanted)` → `categorization_wanted(video, owner)`:
   - `owner.categorizes()` (else `false`), then `preferences()` → `Preferences`; `preferences.categorization_available()`
   - `video.summary.status == Done` **or** (`preferences.categorization.without_summary` **and** `video.subtitles.wont_be_fetched()` **and** `video_metadata_repository.find(video.id)` → `VideoDetails::of(metadata)` is `Some`)
   - `video_categorizer.pending(video, owner)` → non-empty `Vec<Category>`
2. `VideoSyncPlan::for_video(video, summaries_wanted, categorization_wanted, tagging_wanted, now)` → `Categorize` when `categorization_wanted && video.is_categorization_due(now)`
3. `TaskRepository::schedule(Task::CategorizeVideo { video_id }, now)`

Categorization run:

1. `categorize_video` task → `VideoCategorizer::categorize(video)`
2. `prepare(video)`:
   - `preferences_repository.find()` → `Preferences`; `categorization_available()` else `Skip::NotWanted`
   - `connection()`; `video_owner_finder.find(video)` → `owner.categorizes()` else `Skip::NotWanted` (before any summary or metadata read)
   - `subject(video, &preferences)`:
     - `summary.status == Done` → `video_summary_repository.find(video.id)` → `CategorizationSubject::Summary(text)` (error when missing, as today)
     - `preferences.categorization.without_summary && video.subtitles.wont_be_fetched()` → `video_metadata_repository.find(video.id)` → `VideoDetails::of(metadata)` → `Skip::NotWanted("the video has no description or tags")` when `None`, else `CategorizationSubject::Details(details)`
     - else `Skip::NotWanted("the video has no summary")`
   - `pending(video, owner)` empty → `Skip::NothingPending` → `finish`
   - `unchecked_call(&preferences)` → `CategorizationCall`; `check_server(&job)` → `LlmModel`; `checked(job, &model)`
3. `ask_each(video, &job)` → `ask(video, job, categories, Call::First, Thinking::AsAsked)`:
   - `CategorizationQuestion::new(video, &job.owner.source_name, &job.subject, categories)`
   - `question.chat(&job.call, thinks)` → `LlmChat`; `llm_server_repository.chat(&job.connection, &chat)` → `LlmReply`
   - verdicts stored, fallback and retry-without-thinking as today; `settle`/`finish` mark the video Done or Failed as today

Preferences update:

1. `PATCH /api/preferences` → `UpdatePreferencesRequest.categorization_without_summary: Option<bool>` → `PreferencesChange` → `Preferences::apply` → stored JSON key `categorization_without_summary` → `changes_categorization` (unchanged verdicts, no reset).

## Test Plan

Behaviour tests:

1. `it_should_default_categorization_without_summary_to_false` — `GET /api/preferences` on a fresh database answers `categorization_without_summary` `false`.
2. `it_should_save_categorization_without_summary` — `PATCH /api/preferences` with only `categorization_without_summary` `true` answers 200 with `true` and every other preference unchanged.
3. `it_should_keep_failed_verdicts_when_categorization_without_summary_changes` — a `failed` verdict and a Failed categorization survive turning the opt-in on; nothing is re-queued.
4. `it_should_categorize_a_video_without_subtitles_from_its_details` — subtitles `Unavailable`, no summary, opt-in on, metadata with plot, genre and tags: one call whose user message holds `Description:`, `Genre:`, `YouTube tags:` and the no-summary note and no `Summary:`; the verdict is stored and the categorization Done.
5. `it_should_skip_a_video_without_subtitles_that_has_no_description_or_tags` — subtitles `Unavailable`, no summary, opt-in on, no stored metadata (and again with only a genre): the model is not asked, no verdict is stored and the categorization is unchanged.
6. `it_should_judge_a_video_with_a_summary_from_its_summary_even_with_the_opt_in_on` — Done summary and opt-in on: the user message holds `Summary:` and no `Description:`, `Genre:` or `YouTube tags:`.
7. `it_should_skip_a_video_without_subtitles_when_the_opt_in_is_off` — subtitles `Unavailable`, opt-in off: the model is not asked, no verdict, categorization unchanged.
8. `it_should_skip_a_video_whose_subtitles_are_still_pending` — subtitles `Pending` or `Retrying`, opt-in on: not asked, no verdict.
9. `it_should_categorize_from_the_details_when_the_subtitle_retries_gave_up` — subtitles `Failed`, opt-in on: asked from the details.
10. `it_should_schedule_a_categorization_for_a_video_without_subtitles_when_the_opt_in_is_on` — sync of an `Unavailable`-subtitles video with a description, a pending category and the opt-in on schedules `CategorizeVideo`.
11. `it_should_not_schedule_a_categorization_for_a_video_without_subtitles_when_the_opt_in_is_off` — same video, opt-in off: no `CategorizeVideo` scheduled.
12. `it_should_not_schedule_a_categorization_while_subtitles_are_still_pending` — `Pending` subtitles, opt-in on: `FetchSubtitles` scheduled when due, never `CategorizeVideo`.
13. `it_should_not_schedule_a_categorization_for_a_video_without_subtitles_that_has_no_description_or_tags` — `Unavailable` subtitles, opt-in on, a pending category and no metadata (or metadata with only a genre): nothing scheduled.
14. `it_should_not_schedule_a_categorization_for_a_video_without_subtitles_when_the_source_has_summaries_off` — channel with `summaries_enabled` `false` and `categorization_enabled` `true`, subtitles `Unavailable`, opt-in on: nothing scheduled.
15. Web: `it hides the categorizing without subtitles switch while categorization is off` — the switch shows only while summaries and categorization are on, is disabled while AI features are off, and is off on a fresh install; the Anthropic categorization settings test also sees it.
16. Web: `it saves only categorization_without_summary when the switch is turned on` — turning it on names "Categorize videos without subtitles" in the save bar and sends a `PATCH /api/preferences` with only that field.

Infrastructure tests, `SqlitePreferencesRepository`:

1. `it_should_round_trip_categorization_without_summary` — saving `true` reads back `true`.
2. `it_should_read_preferences_without_categorization_without_summary_as_false` — a stored JSON document without the key reads `false` and keeps its other values.
