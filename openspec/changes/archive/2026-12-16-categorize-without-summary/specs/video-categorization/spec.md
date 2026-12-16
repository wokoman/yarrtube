## MODIFIED Requirements

### Requirement: When A Video Is Categorized
A video's sync SHALL schedule its categorization only when AI, summaries, categories and categorization are on in the preferences, the video's playlist or channel has both `summaries_enabled` and `categorization_enabled` `true`, at least one category is pending for it and its categorization is Pending, Done, or Retrying and due (see `video-retries`), and either the video's summary is Done or `categorization_without_summary` is on, the video's subtitles are settled without a file — `Unavailable` or `Failed` — and the video has a non-empty description or YouTube tags (see "Categorizing Without A Summary"). A categorization already pending or running for the video SHALL NOT be scheduled again. Otherwise the sync SHALL schedule nothing for categorization. Storing a video's summary SHALL sync the video right away (see "Summary Stored" in `video-summaries`), so a newly summarized video is categorized without waiting for its source's next reconcile pass. A categorization that runs while these no longer hold SHALL be skipped without asking the model.

#### Scenario: Video with a summary and pending categories
- **WHEN** a video of a channel with summaries and categorization enabled has a Done summary and "Sicilian" is pending for it, and its sync runs
- **THEN** a categorization of that video is scheduled

#### Scenario: Video without a summary
- **WHEN** a video of a channel with categorization enabled has a Pending summary and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Video without subtitles and the opt-in on
- **WHEN** AI and categorization are on, `categorization_without_summary` is on, a video of a channel with summaries and categorization enabled has no summary, its subtitles are `Unavailable`, it has a description, and "Sicilian" is pending for it, and its sync runs
- **THEN** a categorization of that video is scheduled

#### Scenario: Video without subtitles or details
- **WHEN** `categorization_without_summary` is on, a video has no summary, its subtitles are `Unavailable`, it has neither a description nor YouTube tags, and a category is pending for it, and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Video without subtitles and the opt-in off
- **WHEN** `categorization_without_summary` is off, a video has no summary, its subtitles are `Unavailable` and "Sicilian" is pending for it, and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Video whose subtitles are still being fetched
- **WHEN** `categorization_without_summary` is on, a video has no summary, its subtitles are `Pending` or `Retrying` and a category is pending for it, and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Source with summaries off and the opt-in on
- **WHEN** `categorization_without_summary` is on, a video of a playlist with `summaries_enabled` `false` and `categorization_enabled` `true` has no summary, its subtitles are `Unavailable` and a category is pending for it, and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Nothing pending
- **WHEN** a video has a verdict for every category with an AI prompt and its sync runs
- **THEN** no categorization is scheduled and the model is not asked anything

#### Scenario: Source with categorization off
- **WHEN** a video of a playlist with `categorization_enabled` `false` has a Done summary and pending categories, and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Source with summaries off
- **WHEN** a video of a playlist with `categorization_enabled` `true` and `summaries_enabled` `false` has a Done summary and pending categories, and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Summaries off in the preferences
- **WHEN** AI, categories and categorization are on but summaries are off, and a video of a channel with summaries and categorization enabled has a Done summary and pending categories, and its sync runs
- **THEN** no categorization is scheduled

#### Scenario: Summaries turned off before a queued categorization runs
- **WHEN** a video's categorization is queued and summaries are turned off in the preferences before it runs
- **THEN** the run is skipped and the model is not asked

#### Scenario: Summary generated after the video's sync
- **WHEN** a new video's summary is stored after its sync ran, and "Sicilian" is pending for it
- **THEN** the video is synced again right away and that sync schedules its categorization

#### Scenario: Categorization failed recently
- **WHEN** a video with pending categories whose categorization is Retrying, having failed once 3 minutes ago, is synced with no categorization pending
- **THEN** no categorization is scheduled

### Requirement: What The Model Is Asked
Each call SHALL send the saved categorization prompt (or the shipped one) as the system message. For a video with a summary, the user message SHALL hold the video's title, channel or playlist name, length in whole minutes, chapters (each as `<start> <title>`, or `(none)`) and summary. For a video with no summary (see "Categorizing Without A Summary"), the user message SHALL hold the title, channel or playlist name, length, chapters, description, genre and YouTube tags, and SHALL NOT hold a summary. Either message SHALL then hold every category asked about, each as its name and AI prompt, and SHALL ask for a JSON answer with one entry per category, keyed by its name, each a one-sentence `reason` then a boolean `belongs`.

#### Scenario: Request sent
- **WHEN** a video titled "Crushing the Sicilian" with chapter "0:00 Intro" is evaluated for "Sicilian" and "Tech"
- **THEN** the user message holds the title, the channel name, the length, `0:00 Intro`, the summary, "Sicilian" and "Tech" with their AI prompts, and asks for `reason` and `belongs` for each, keyed by name

#### Scenario: One category
- **WHEN** a video is evaluated for "Sicilian" only
- **THEN** the user message lists "Sicilian" alone, in the same shape

#### Scenario: No summary
- **WHEN** a video with no summary is evaluated for "Sicilian"
- **THEN** the user message holds the title, the channel name, the length, the chapters, the description, the genre and the YouTube tags, and no summary

### Requirement: Failed Verdicts Reset
Saving a change to the AI provider, the Ollama URL or to any categorization setting that changes how the model is called (the Ollama model, context length, temperature and thinking, the Anthropic categorization model and effort, the OpenAI-compatible categorization model and effort, and the prompt) SHALL delete every `failed` verdict; turning categorization or `categorization_without_summary` on or off is not such a change. Saving a different AI prompt for a category SHALL delete that category's `failed` verdicts. The categorization of every video that had a deleted `failed` verdict SHALL be Pending; other videos' categorization SHALL be unchanged. Saving the same values SHALL change nothing. A categorization that started before such a change SHALL NOT store `failed` verdicts after it; when that leaves a category pending, its categorization SHALL be Pending with no failed attempts instead of Failed.

#### Scenario: New model
- **WHEN** a video has an `failed` verdict for "Tech" and the categorization model is changed
- **THEN** "Tech" is pending for the video again

#### Scenario: Generation setting changed
- **WHEN** a video's categorization is Failed with a `failed` verdict for "Tech" and the categorization context length, temperature or thinking is changed
- **THEN** "Tech" is pending for the video again and its categorization is Pending

#### Scenario: Categorization turned off
- **WHEN** a video has a `failed` verdict for "Tech" and categorization is turned off
- **THEN** its `failed` verdict is kept

#### Scenario: Without summary turned on
- **WHEN** a video's categorization is Failed with a `failed` verdict for "Tech" and `categorization_without_summary` is turned on
- **THEN** its `failed` verdict is kept and its categorization stays Failed

#### Scenario: Another category's failure kept
- **WHEN** a video's categorization is Failed with a `failed` verdict for "Chess" and "Tech"'s AI prompt is changed
- **THEN** its categorization is still Failed and its "Chess" verdict is kept

#### Scenario: Model changed during a last attempt
- **WHEN** the categorization model is changed while a video's last attempt is running and "Tech" is rejected
- **THEN** "Tech" is pending for the video again and its categorization is Pending with no failed attempts

#### Scenario: Temperature changed during a last attempt
- **WHEN** the categorization temperature is changed while a video's last attempt is running and "Tech" is rejected
- **THEN** "Tech" is pending for the video again and its categorization is Pending with no failed attempts

#### Scenario: Category prompt changed during a last attempt
- **WHEN** "Tech"'s AI prompt is edited while a video's last attempt is running and "Tech" is rejected
- **THEN** "Tech" is pending for the video again and its categorization is Pending with no failed attempts

#### Scenario: Provider switched
- **WHEN** a video has a `failed` verdict for "Tech" and the provider is changed from Ollama to Anthropic
- **THEN** "Tech" is pending for the video again and its categorization is Pending

#### Scenario: Anthropic effort changed
- **WHEN** a video has a `failed` verdict for "Tech" and `anthropic_categorization_effort` is changed
- **THEN** "Tech" is pending for the video again

#### Scenario: OpenAI-compatible effort changed
- **WHEN** a video has a `failed` verdict for "Tech" and `openai_categorization_effort` is changed
- **THEN** "Tech" is pending for the video again

### Requirement: Settings Changes Keep Verdicts
Editing or clearing a category's AI prompt, turning a source's categorization off, and turning categorization, AI or `categorization_without_summary` off SHALL keep every `yes` and `no` verdict, so the videos keep their categories and nothing is evaluated again.

#### Scenario: Prompt edited
- **WHEN** "Sicilian"'s AI prompt is edited
- **THEN** no video is evaluated again for "Sicilian" and every video with a `yes` verdict still belongs to it

#### Scenario: Source categorization turned off
- **WHEN** "@GothamChess" has a video with a `yes` verdict for "Sicilian" and its categorization is turned off
- **THEN** the video still belongs to "Sicilian" and no new video of it is evaluated

#### Scenario: Opt-in turned off
- **WHEN** a video without subtitles has a `yes` verdict for "Sicilian" and `categorization_without_summary` is turned off
- **THEN** the video still belongs to "Sicilian" and the model is not asked about it again

## ADDED Requirements

### Requirement: Categorizing Without A Summary
A video with no summary SHALL be categorized from its details only when `categorization_without_summary` is on, its subtitles are settled without a file — `Unavailable` (a conclusive miss, see `late-video-data`) or `Failed` (the subtitle retries gave up) — and it has a non-empty description (`VideoMetadata.plot`) or YouTube tags (`VideoMetadata.tags`). A video with neither SHALL be skipped: the model is not asked, no verdict is stored and its categorization is unchanged; a genre alone SHALL NOT make it eligible. A video whose subtitles are `Pending` or `Retrying` SHALL NOT be categorized without a summary, and neither SHALL a video whose summary is Done. The details SHALL be the video's stored description (`VideoMetadata.plot`, at most 500 characters), genre (`VideoMetadata.genre`) and YouTube tags (the first 15 of `VideoMetadata.tags`), the same fields tagging uses. The user message SHALL omit the summary and SHALL say the video has no subtitles, so there is no summary, and to answer `belongs` false when the details aren't enough. The system message SHALL be the saved categorization prompt (or the shipped one), as for a video with a summary. Verdicts written for a video with no summary SHALL stand when a summary is generated for it later.

#### Scenario: Video without subtitles categorized from its details
- **WHEN** `categorization_without_summary` is on, a video has no summary, its subtitles are `Unavailable`, it has a description, a genre and YouTube tags, and "Sicilian" is pending for it
- **THEN** the model is asked once about "Sicilian", the user message holds the description, the genre, the YouTube tags and the note that there is no summary, the system message is the categorization prompt, and the verdict is stored

#### Scenario: Subtitle retries gave up
- **WHEN** `categorization_without_summary` is on, a video has no summary, its subtitles are `Failed` and a category is pending for it
- **THEN** the model is asked from the video's details

#### Scenario: No description or tags
- **WHEN** `categorization_without_summary` is on, a video with no summary and `Unavailable` subtitles has no stored metadata, or metadata with only a genre, and a category is pending for it
- **THEN** the model is not asked, no verdict is stored and the video's categorization is unchanged

#### Scenario: Subtitles still pending
- **WHEN** `categorization_without_summary` is on, a video has no summary, its subtitles are `Pending` or `Retrying` and a category is pending for it
- **THEN** the model is not asked, no verdict is stored and the video's categorization is unchanged

#### Scenario: Opt-in off
- **WHEN** `categorization_without_summary` is off, a video has no summary, its subtitles are `Unavailable` and a category is pending for it
- **THEN** the model is not asked and no verdict is stored

#### Scenario: Video with a summary
- **WHEN** `categorization_without_summary` is on and a video has a Done summary and pending categories
- **THEN** the user message holds the summary and no description, genre or YouTube tags, as before

#### Scenario: Summary arrives after a verdict
- **WHEN** a video was categorized without a summary and later gets subtitles and a Done summary
- **THEN** its verdicts stay and the model is not asked about those categories again
