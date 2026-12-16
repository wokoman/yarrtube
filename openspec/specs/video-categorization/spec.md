# video-categorization Specification

## Purpose

Decides, with the AI, which categories with an AI prompt each stored video fits, asking the model at most once per video and category, so reconcile passes don't repeat hours of evaluation.

## Requirements

### Requirement: Verdicts
Each stored video copy SHALL have at most one verdict per category: `yes`, `no` or `failed` (formerly `unavailable`: the AI gave up on the pair), recorded with who decided it (`ai` for now), when, and for an AI verdict the model and its answer: the model's one-sentence reason with the chat engine, or the probability it decided on (0 to 1, stored in the verdict's `probability`) with the decision engine; a decision verdict's `reason` stays empty. A pair with a verdict SHALL NOT be evaluated again unless that verdict is removed.

#### Scenario: Answer stored
- **WHEN** the model answers that a video of "@GothamChess" doesn't fit "Sicilian"
- **THEN** the video has a `no` verdict for "Sicilian" decided by `ai`, with the model and the reason, and no probability

#### Scenario: Decision verdict stored
- **WHEN** the decision engine answers 0.97 for a video and "Tech"
- **THEN** the video has a `yes` verdict for "Tech" decided by `ai`, with the decision model, probability `0.97` and no reason

#### Scenario: No second evaluation
- **WHEN** a video has a `no` verdict for "Sicilian" and its channel's reconcile pass runs again
- **THEN** the model is not asked about that video and "Sicilian"

#### Scenario: Stored verdicts upgraded
- **WHEN** the system starts on a database with `unavailable` verdicts
- **THEN** they are `failed` verdicts

### Requirement: Pending Pairs
A category SHALL be pending for a stored video when the category has an AI prompt, the video's playlist or channel is not a member of it, and the video has no verdict for it.

#### Scenario: Category given by the source
- **WHEN** "@GothamChess" is a member of "Chess", which has an AI prompt, and a video of it has no verdict for "Chess"
- **THEN** "Chess" is not pending for that video

#### Scenario: Category without a prompt
- **WHEN** the category "Funny" has no AI prompt
- **THEN** "Funny" is pending for no video

#### Scenario: Source leaves a category
- **WHEN** "@GothamChess" is removed from "Chess", which has an AI prompt, and a video of it has no verdict for "Chess"
- **THEN** "Chess" is pending for that video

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

### Requirement: Categorization Run
A categorization SHALL re-check, when it runs, the conditions for scheduling it and do nothing if they no longer hold. When no category is pending for the video at that moment, it SHALL neither check the provider nor call the model, and SHALL mark the video's categorization Done with no failed attempts. Otherwise it SHALL ask about every category pending at that moment in one call with the chat engine, or one decision request with the decisions engine, and store each verdict of that answer as soon as it is read. A verdict SHALL NOT be stored for a category deleted, or a video removed, while it was being evaluated or while its verdict was being stored.

#### Scenario: Category deleted before the run
- **WHEN** a categorization is scheduled while "Sicilian" is pending, and "Sicilian" is deleted before it runs
- **THEN** the model is not asked about "Sicilian"

#### Scenario: Nothing pending when it runs
- **WHEN** a categorization is scheduled while only "Sicilian" is pending for a video whose categorization is Retrying, and the user sets a verdict for "Sicilian" before it runs
- **THEN** neither the provider nor the decision engine is asked anything, and the video's categorization is Done with no failed attempts

#### Scenario: Nothing pending while Ollama is down
- **WHEN** a categorization runs with no category pending for the video and nothing answers at the Ollama URL
- **THEN** the video's categorization is Done and the categorization is not re-queued

#### Scenario: Category deleted during its call
- **WHEN** "Sicilian" is deleted while the model is being asked about it for a video
- **THEN** no verdict for "Sicilian" is stored and the video doesn't belong to it

#### Scenario: Video removed during its call
- **WHEN** a video drops out of its channel's recent uploads while the model is being asked about "Sicilian" for it
- **THEN** no verdict for that video is stored

#### Scenario: Video removed while its verdict is stored
- **WHEN** a video is removed while its verdict for "Sicilian" is being stored
- **THEN** no verdict and no category membership of that video remain

#### Scenario: Prompt added before the run
- **WHEN** a categorization is scheduled and "Tech" gets an AI prompt before it runs
- **THEN** the model is asked about "Tech" too

#### Scenario: All pending categories in one call
- **WHEN** "Sicilian", "Tech" and "AI news" are pending for a video and its categorization runs
- **THEN** the model is called once, about the three, and a verdict is stored for each

#### Scenario: One category's prompt edited during the call
- **WHEN** "Tech"'s AI prompt is edited while the model is being asked about "Sicilian" and "Tech" for a video
- **THEN** the verdict for "Sicilian" is stored, none for "Tech", and "Tech" stays pending

### Requirement: What The Model Is Asked
With the chat engine, each call SHALL send the saved categorization prompt (or the shipped one) as the system message. For a video with a summary, the user message SHALL hold the video's title, channel or playlist name, length in whole minutes, chapters (each as `<start> <title>`, or `(none)`) and summary. For a video with no summary (see "Categorizing Without A Summary"), the user message SHALL hold the title, channel or playlist name, length, chapters, description, genre and YouTube tags, and SHALL NOT hold a summary. Either message SHALL then hold every category asked about, each as its name and AI prompt, and SHALL ask for a JSON answer with one entry per category, keyed by its name, each a one-sentence `reason` then a boolean `belongs`.

#### Scenario: Request sent
- **WHEN** a video titled "Crushing the Sicilian" with chapter "0:00 Intro" is evaluated for "Sicilian" and "Tech"
- **THEN** the user message holds the title, the channel name, the length, `0:00 Intro`, the summary, "Sicilian" and "Tech" with their AI prompts, and asks for `reason` and `belongs` for each, keyed by name

#### Scenario: One category
- **WHEN** a video is evaluated for "Sicilian" only
- **THEN** the user message lists "Sicilian" alone, in the same shape

#### Scenario: No summary
- **WHEN** a video with no summary is evaluated for "Sicilian"
- **THEN** the user message holds the title, the channel name, the length, the chapters, the description, the genre and the YouTube tags, and no summary

### Requirement: Categorization Request Settings
With the chat engine and the Ollama provider, each request SHALL use the saved categorization model, temperature 0, the categorization context length (see `preferences`), the answer's JSON schema with every category asked about required, and an output cap of 1,365 tokens per category asked, at least 3,072 and at most the context length. Thinking SHALL be requested when Ollama lists it among the model's capabilities. Every request SHALL tell Ollama neither to truncate the prompt nor to shift the context.

#### Scenario: Thinking model
- **WHEN** the categorization model is `qwen3:4b`, Ollama lists `thinking` among its capabilities, the context length is Auto with 9 categories with an AI prompt, and 9 are asked about
- **THEN** the request asks for thinking, temperature 0, context 16384, at most 12285 output tokens and the JSON schema with the 9 categories

#### Scenario: One category
- **WHEN** one category is asked about
- **THEN** the request allows at most 3072 output tokens

#### Scenario: Cap above the context length
- **WHEN** the context length is overridden to `8192` and 9 categories are asked about
- **THEN** the request allows at most 8192 output tokens

### Requirement: Answer Read
Everything up to and including the last `</think>` SHALL be dropped from the answer. The answer SHALL be usable for a category when what is left holds a JSON object whose entry under that category's name holds a boolean `belongs`; `belongs` `true` SHALL be stored as `yes` and `false` as `no`, with its `reason`. Categories with a usable entry SHALL be stored even when other categories of the same answer aren't usable.

#### Scenario: Thinking leaked into the answer
- **WHEN** the model answers `<think>…</think>{"Sicilian": {"reason": "A Sicilian game.", "belongs": true}}` about "Sicilian"
- **THEN** the verdict is `yes` with reason "A Sicilian game."

#### Scenario: One entry unusable
- **WHEN** the model answers about "Sicilian" and "Tech" with a usable "Sicilian" entry and a "Tech" entry without `belongs`
- **THEN** the verdict for "Sicilian" is stored and "Tech" has no usable answer

### Requirement: Ollama Unavailable For Categorization
Before asking, the categorization SHALL check the provider and its models. When the provider is unavailable, on that check or on any call of the run (the fallback included), the categorization SHALL stop with a logged warning, storing nothing more, leave its status and failed attempts unchanged, write no `failed` verdict, and re-queue it 6 hours later (see "Waiting For Ollama" in `video-retries`), without failing the task. Verdicts stored earlier in the run SHALL be kept. With Ollama, unavailable is when it can't be connected to or the saved categorization model isn't installed on it; with Anthropic, when no key is set, the saved Anthropic categorization model isn't listed, or a call finds Anthropic unavailable (see `llm-connection`); with an OpenAI-compatible server, when no URL is set, no categorization model is saved, the saved model isn't listed, or a call finds the server unavailable (see `llm-connection`); with the decisions engine, when no OpenRouter key is set, no decision model is saved, the saved decision model isn't among OpenRouter's decision models, or a decision call finds OpenRouter unavailable (see `llm-connection`).

#### Scenario: Ollama down
- **WHEN** Ollama can't be connected to when a categorization runs
- **THEN** no verdict is stored, the categorization keeps its status and failed attempts, it is re-queued 6 hours later, and the categories stay pending

#### Scenario: Ollama down on the eleventh attempt
- **WHEN** Ollama can't be connected to when a categorization with 10 consecutive failed attempts runs and "Tech" is pending
- **THEN** the categorization is Retrying with 10 failed attempts, "Tech" has no verdict and stays pending, and it is re-queued 6 hours later

#### Scenario: Model not installed
- **WHEN** a categorization runs with thinking off and the saved categorization model isn't among those Ollama lists
- **THEN** Ollama is not asked, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Ollama goes down during the fallback
- **WHEN** the call about "Sicilian" and "Tech" answers usably for "Sicilian" only, and Ollama can't be connected to for the call about "Tech" alone
- **THEN** "Sicilian"'s verdict is kept, "Tech" stays pending with no verdict, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Connection dropped after it was accepted
- **WHEN** Ollama accepts the connection for a categorization call and then drops it without answering
- **THEN** the categorization is Retrying with one more failed attempt, as for a server fault

#### Scenario: Anthropic key revoked
- **WHEN** the provider is Anthropic and the categorization call is answered 401
- **THEN** no verdict is stored, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Anthropic model retired
- **WHEN** the provider is Anthropic and the saved Anthropic categorization model isn't among those Anthropic lists
- **THEN** Anthropic is not asked, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: OpenAI-compatible server out of credit
- **WHEN** the provider is OpenAI-compatible and the categorization call is answered 402
- **THEN** no verdict is stored, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: OpenRouter key revoked
- **WHEN** the engine is decisions and the decision call is answered 401
- **THEN** no verdict is stored, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: Decision model retired
- **WHEN** the engine is decisions and the saved decision model isn't among OpenRouter's decision models
- **THEN** OpenRouter is not asked, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: No decision model saved
- **WHEN** the engine is decisions and `openrouter_categorization_model` is `null`
- **THEN** OpenRouter is not asked, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

#### Scenario: OpenRouter down
- **WHEN** the engine is decisions and OpenRouter can't be connected to when the categorization runs
- **THEN** no verdict is stored, the categorization keeps its status and failed attempts, and it is re-queued 6 hours later

### Requirement: Failed Verdicts Reset
Saving a change to the AI provider, the Ollama URL or to any categorization setting that changes how the model is called (the Ollama model, context length, temperature and thinking, the Anthropic categorization model and effort, the OpenAI-compatible categorization model and effort, the engine, the OpenRouter decision model and threshold, and the prompt) SHALL delete every `failed` verdict; turning categorization or `categorization_without_summary` on or off is not such a change. Saving a different AI prompt for a category SHALL delete that category's `failed` verdicts. The categorization of every video that had a deleted `failed` verdict SHALL be Pending; other videos' categorization SHALL be unchanged. Saving the same values SHALL change nothing. A threshold change also re-scores stored decision verdicts immediately (see "Decision Verdicts"). A categorization that started before such a change SHALL NOT store `failed` verdicts after it; when that leaves a category pending, its categorization SHALL be Pending with no failed attempts instead of Failed.

#### Scenario: New model
- **WHEN** a video has an `failed` verdict for "Tech" and the categorization model is changed
- **THEN** "Tech" is pending for the video again

#### Scenario: Generation setting changed
- **WHEN** a video's categorization is Failed with a `failed` verdict for "Tech" and the categorization context length, temperature or thinking is changed
- **THEN** "Tech" is pending for the video again and its categorization is Pending

#### Scenario: Categorization turned off
- **WHEN** a video has an `failed` verdict for "Tech" and categorization is turned off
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

#### Scenario: Engine switched
- **WHEN** a video has a `failed` verdict for "Tech" and `categorization_engine` is changed between `"chat"` and `"decisions"`
- **THEN** "Tech" is pending for the video again and its categorization is Pending

#### Scenario: Decision threshold changed
- **WHEN** a video has a `failed` verdict for "Tech" and `openrouter_categorization_threshold` is changed
- **THEN** "Tech" is pending for the video again

#### Scenario: Decision model changed
- **WHEN** a video has a `failed` verdict for "Tech" and `openrouter_categorization_model` is changed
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

### Requirement: Categorization Logged
Each call SHALL be logged at info level with the video, the categories asked, whether it is a fallback call, whether it thought, whether it is the call without thinking after a limit stop, the input and output tokens and the duration. Each stored verdict SHALL be logged at info level with the video, the category, the verdict and the reason or, with the decisions engine, the probability. A rejected call about several categories SHALL be logged at warning level with the reason and that it falls back. Skips SHALL be logged with their reason at info level, and rejected categories of a call about one category at error level with the reason.

#### Scenario: Verdict logged
- **WHEN** the model answers for a video about "Sicilian" and "Tech"
- **THEN** an info line names the video, both categories, the tokens and the duration, and an info line per category names the video, the category, the verdict and the reason

#### Scenario: Call without thinking logged
- **WHEN** the call about "Tech" with thinking stops at the output limit and "Tech" is asked again without thinking
- **THEN** the first call's info line says it thought and is not a retry without thinking, and the second's says it didn't think and is one

#### Scenario: Fallback logged
- **WHEN** the call about 9 categories for a video, without thinking, stops at the output limit
- **THEN** a warning names the video, the output limit and that each category is asked on its own

#### Scenario: Decision verdict logged
- **WHEN** the decision engine answers 0.97 for a video and "Tech"
- **THEN** an info line names the video, "Tech", the verdict `yes` and the probability `0.97`

#### Scenario: Given up logged
- **WHEN** "Tech" gets a `failed` verdict after its call without thinking stops at the output limit
- **THEN** an error line names the video, "Tech" and that it hit the output limit with and without thinking

### Requirement: Verdicts Deleted With Their Video
Removing a stored video copy SHALL delete all its verdicts, in the same step that deletes its transcript, summary and categories: when it drops out of its channel's recent uploads or its playlist, and when its channel or playlist is deleted.

#### Scenario: Video rotated out of a channel
- **WHEN** a video of "@GothamChess" with an AI `yes` for "Sicilian" is no longer among the channel's recent uploads and the channel reconciles
- **THEN** the video and every verdict of it are deleted

#### Scenario: Playlist deleted
- **WHEN** a playlist whose videos have verdicts is deleted
- **THEN** none of those verdicts remains

### Requirement: Categorization Status
Every video SHALL record a categorization status from the `video-retries` vocabulary: Pending (a run is wanted and none succeeded since the categories last changed), Retrying, Done (the last run left nothing rejected and the video holds no `failed` verdict) or Failed, with its consecutive failed attempts. A run that leaves nothing to retry while the video holds a `failed` verdict SHALL make it Failed. Adding or re-running a category for the video, giving a category its first AI prompt, deleting its AI verdicts, or a `failed` verdict being reset SHALL make it Pending again, whether or not categorization is on for its playlist or channel. Making it Pending SHALL delete its remaining `failed` verdicts, so the next run asks those categories again.

#### Scenario: Run leaves nothing rejected
- **WHEN** a categorization stores a verdict for every pending category
- **THEN** the video's categorization is Done with no failed attempts

#### Scenario: Run after a category was given up
- **WHEN** a video's categorization is Retrying with a `failed` verdict for "Tech", and its next run answers "Food", the only category pending
- **THEN** its categorization is Failed

#### Scenario: Nothing left but a given-up category
- **WHEN** a video's categorization is Retrying with a `failed` verdict for "Tech", the user sets "Food", the only other category, by hand, and its queued categorization runs
- **THEN** the model is not asked and its categorization is Failed

#### Scenario: New category after a run
- **WHEN** a video's categorization is Done and a category with an AI prompt is added
- **THEN** its categorization is Pending

#### Scenario: Failed categories asked again
- **WHEN** a video's categorization is Failed with a `failed` verdict for "Chess" and a category "Food" with an AI prompt is added
- **THEN** its categorization is Pending, it has no verdict for "Chess", and its next run asks about "Chess" and "Food"

#### Scenario: Category given a prompt
- **WHEN** a video's categorization is Failed and a category without an AI prompt is given one
- **THEN** its categorization is Pending

### Requirement: Rejected Category Calls
A call SHALL be rejected when Ollama stopped at the output limit, when Ollama refuses the prompt, or when it runs past its timeout: its output cap at 5 tokens a second, at least 30 minutes; with the decisions engine, when OpenRouter answers another 400, a connection is dropped mid-request or runs past its timeout, or the answer isn't the Decisions API's; a category SHALL be rejected when its call is rejected or the answer isn't usable for it (with the decisions engine, its question is answered `refusal`, another type, or missing). A call with thinking that stops at the output limit SHALL be handled as in "Retry Without Thinking". When any other call about several categories leaves any rejected, the categorization SHALL ask about each of them again in its own call, in the same run. A category rejected by its own call SHALL make the categorization Retrying with one more failed attempt once every pending category has been tried, and the categorization SHALL be re-queued under the `video-retries` policy without failing the task; categories already answered keep their verdicts. After the 11th consecutive failed attempt the categorization SHALL be Failed and every category still pending SHALL get a `failed` verdict. A run that leaves nothing rejected SHALL make it Done and clear the failed attempts, unless the video holds a `failed` verdict (see "Categorization Status").

#### Scenario: Batch hits the output limit
- **WHEN** the call about 9 categories for a video, without thinking, stops at the output limit
- **THEN** the model is asked about each of the 9 in its own call, in the same run, and each usable answer is stored

#### Scenario: Batch partly usable
- **WHEN** the call about "Sicilian" and "Tech" answers usably for "Sicilian" only
- **THEN** "Sicilian"'s verdict is stored and "Tech" is asked about in its own call

#### Scenario: Decision question refused
- **WHEN** the decision request about "Sicilian" and "Tech" answers `{"sicilian": {"type": "noul", "noul": 0.91}, "tech": {"type": "refusal"}}`
- **THEN** "Sicilian"'s verdict is stored, and "Tech" is asked in its own decision request

#### Scenario: Decision request about one category rejected
- **WHEN** the decision request about "Tech" alone answers 400 that the model doesn't accept `noul` questions
- **THEN** "Tech" stays pending, the categorization is Retrying with one failed attempt, and it is re-queued 10 minutes later

#### Scenario: Output limit in a category's own call
- **WHEN** the model, without thinking, stops at the output limit in the call about "Food for thought" alone, on the categorization's first attempt
- **THEN** "Food for thought" stays pending, the categorization is Retrying with one failed attempt, and it is re-queued 10 minutes later

#### Scenario: Eleventh failed categorization
- **WHEN** the call about "Food for thought" alone is rejected for a video whose categorization has 10 consecutive failed attempts
- **THEN** the categorization is Failed, the video has a `failed` verdict for "Food for thought" and doesn't belong to it

#### Scenario: Retry resumes
- **WHEN** a categorization answers "Sicilian" then its own call about "Tech" is rejected, and the categorization runs again
- **THEN** it asks only about "Tech"

#### Scenario: Timeout scales with the cap
- **WHEN** a call about 9 categories allows 12285 output tokens
- **THEN** it is rejected only after 2457 seconds without an answer, and a call about one category after 30 minutes

#### Scenario: Ollama down during the fallback
- **WHEN** the call about 9 categories is rejected and Ollama can't be reached for the first of their own calls
- **THEN** the categorization stops as when Ollama is unavailable, and the 9 stay pending

### Requirement: Retry Without Thinking
When a call asked with thinking stops at the output limit, its categories SHALL be asked once more, in the same run, in one call without thinking, before any fallback. When that call is about several categories, each it leaves rejected SHALL be asked alone, without thinking. A category rejected by a call without thinking made this way SHALL get a `failed` verdict in that run, instead of waiting for a later attempt.

#### Scenario: Single category answered without thinking
- **WHEN** the call about "Tech" alone, with thinking, stops at the output limit, and the call about "Tech" without thinking answers `no`
- **THEN** the model was asked twice, the second time without thinking, "Tech" has a `no` verdict and the categorization is Done

#### Scenario: Batch answered without thinking
- **WHEN** the call about "AI" and "Tech", with thinking, stops at the output limit, and the call about both without thinking answers both
- **THEN** the model was asked twice, both about "AI" and "Tech", the second time without thinking, and both verdicts are stored

#### Scenario: Batch partly answered without thinking
- **WHEN** the call about "Chess", "Sicilian" and "Tech", with thinking, stops at the output limit, and the call about all three without thinking answers usably for "Chess" and "Sicilian" only
- **THEN** "Tech" is asked alone without thinking, and is never asked alone with thinking

#### Scenario: Fallback call hits the limit
- **WHEN** the call about "Sicilian" and "Tech" with thinking answers usably for "Sicilian" only, and the call about "Tech" alone with thinking stops at the output limit
- **THEN** "Tech" is asked alone once more without thinking

#### Scenario: Rejected again without thinking
- **WHEN** the call about "Tech" alone with thinking stops at the output limit, the call without thinking stops at the output limit too, and the categorization has no failed attempt
- **THEN** "Tech" has a `failed` verdict, the categorization is Failed and nothing is scheduled to ask about it again

#### Scenario: Given up beside a retryable rejection
- **WHEN** in one run "Tech" is rejected by its call without thinking after a limit stop, and "Food" is rejected by its own call with thinking for an unusable answer
- **THEN** "Tech" has a `failed` verdict, "Food" stays pending, and the categorization is Retrying with one more failed attempt

#### Scenario: Settings changed during the call without thinking
- **WHEN** the categorization model is changed while the call about "Tech" without thinking runs, and it is rejected
- **THEN** "Tech" has no verdict and stays pending

#### Scenario: Limit without thinking
- **WHEN** thinking is off in the categorization settings, or the model can't think, and the call about "Tech" alone stops at the output limit
- **THEN** the model is asked once, "Tech" stays pending and the categorization is Retrying with one more failed attempt

### Requirement: Output Limit Logged
A call that stops at the output limit SHALL be logged at warning level with the video, the categories asked, whether it thought, the length of its thinking and of its answer in characters, and the last 300 characters of its thinking. A category given a `failed` verdict after a call without thinking SHALL be logged at error level with the video, the category and why.

#### Scenario: Thinking ran out
- **WHEN** the call about "Tech" with thinking stops at the output limit after 9,000 characters of thinking and no answer
- **THEN** a warning names the video, "Tech", thinking, 9000 thinking characters, 0 answer characters and the thinking's last 300 characters

#### Scenario: Given up logged
- **WHEN** "Tech" gets a `failed` verdict after its call without thinking stops at the output limit
- **THEN** an error line names the video, "Tech" and that it hit the output limit with and without thinking

### Requirement: Categorization Request Settings For Anthropic
With the chat engine and the Anthropic provider, each request SHALL use the saved `anthropic_categorization_model` and `anthropic_categorization_effort`, the answer's JSON schema with every category asked about required, and an output cap of 1,365 tokens per category asked, at least 3,072 (see "Anthropic Request Shape" in `llm-connection`). The Ollama categorization settings, Auto context length included, SHALL NOT be used.

#### Scenario: Nine categories
- **WHEN** the provider is Anthropic with `claude-haiku-5-5` and effort `medium`, and 9 categories are asked about
- **THEN** one request asks `claude-haiku-5-5` with effort `medium`, at most 12285 output tokens and the JSON schema with the 9 categories, and no temperature

### Requirement: No Retry Without Thinking On Anthropic
With the Anthropic or the OpenAI-compatible provider, no call SHALL be asked again without thinking: a call that stops at the output limit SHALL be handled as a call without thinking in "Rejected Category Calls", so "Retry Without Thinking" never applies.

#### Scenario: Batch hits the output limit
- **WHEN** the provider is Anthropic and the call about "AI" and "Tech" stops at the output limit
- **THEN** "AI" and "Tech" are each asked in their own call, in the same run, and no call is made without thinking

#### Scenario: Own call hits the output limit
- **WHEN** the provider is Anthropic and the call about "Tech" alone stops at the output limit on the categorization's first attempt
- **THEN** "Tech" stays pending with no `failed` verdict, and the categorization is Retrying with one failed attempt

#### Scenario: OpenAI-compatible batch hits the output limit
- **WHEN** the provider is OpenAI-compatible and the call about "AI" and "Tech" stops at the output limit
- **THEN** "AI" and "Tech" are each asked in their own call, in the same run, and no call is made without thinking

### Requirement: Categorization Request Settings For An OpenAI-Compatible Server
With the OpenAI-compatible provider, each request SHALL use the saved `openai_categorization_model` and `openai_categorization_effort`, the answer's JSON schema with every category asked about required, and an output cap of 1,365 tokens per category asked, at least 3,072 (see "OpenAI-Compatible Request Shape" in `llm-connection`). The Ollama categorization settings, Auto context length included, SHALL NOT be used.

#### Scenario: Nine categories
- **WHEN** the provider is OpenAI-compatible with `deepseek-v4.1-flash` and effort `medium`, and 9 categories are asked about
- **THEN** one request asks `deepseek-v4.1-flash` with `reasoning_effort` `medium`, at most 12285 output tokens and the strict JSON schema with the 9 categories, and no temperature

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

### Requirement: Categorization Engine
The categorization SHALL run on the saved `categorization_engine`: the chat engine (default) calls the saved AI provider (Ollama or Anthropic) as before, and the decisions engine calls OpenRouter's Decisions API. The decisions engine SHALL affect only categorization: summaries and tagging SHALL keep running on `ai_provider`. With the decisions engine, the Ollama and Anthropic categorization settings (model, context length, temperature, thinking, effort, and the JSON schema) SHALL NOT be used.

#### Scenario: Default engine
- **WHEN** no `categorization_engine` has been saved
- **THEN** categorization calls the saved AI provider as before

#### Scenario: Decisions engine leaves other features alone
- **WHEN** `categorization_engine` is `"decisions"` and `ai_provider` is `"anthropic"`
- **THEN** summaries and tagging still call Anthropic, and categorization calls OpenRouter

#### Scenario: Decisions engine ignores the chat provider's model
- **WHEN** `categorization_engine` is `"decisions"`, `openrouter_categorization_model` is `nace-ai/drex-max-v2` and `categorization_model` is `gemma3:4b`
- **THEN** the decision request names `nace-ai/drex-max-v2`, not `gemma3:4b`

### Requirement: What The Decision Engine Is Asked
With the decisions engine, each categorization SHALL make one `POST /api/v1/decisions` request per video: `state` SHALL hold the video's title, channel or playlist name, length in whole minutes, chapters (each as `<start> <title>`, or `(none)`) and summary; `questions` SHALL hold one `noul` question per pending category, keyed by the category's slug (lowercase ASCII letters and digits joined by underscores, at most 64 characters; a repeated slug among the pending categories gets a numeric suffix so every key is unique). Each question's `instructions` SHALL hold the shared rules, taken from the saved categorization prompt after its `Rules:` heading when it has one and as the whole prompt otherwise, and the category's description, and SHALL ask whether the video belongs in the category; when the category's AI prompt has a `Belongs:` line and a `Does not belong:` line, they SHALL be sent as `criteria.true` and `criteria.false`, and otherwise the whole AI prompt SHALL be in `instructions` without criteria. The request SHALL NOT send a system message, temperature, context length, thinking, effort, output cap or JSON schema.

#### Scenario: Request sent
- **WHEN** a video titled "Crushing the Sicilian" with chapter "0:00 Intro" is evaluated for "Sicilian" and "Tech" with the decisions engine
- **THEN** the request's `state` holds the title, the channel name, the length, `0:00 Intro` and the summary, and its `questions` holds `noul` questions keyed `sicilian` and `tech`, each asking whether the video belongs in its category

#### Scenario: Category prompt with belongs lines
- **WHEN** "Sicilian"'s AI prompt has a `Belongs:` line and a `Does not belong:` line
- **THEN** the `sicilian` question holds the rules and description in `instructions`, `criteria.true` is the `Belongs:` text and `criteria.false` is the `Does not belong:` text

#### Scenario: Category prompt without belongs lines
- **WHEN** "Funny"'s AI prompt is "Videos that make people laugh."
- **THEN** the `funny` question holds the rules, the question and that text in `instructions` and no `criteria`

#### Scenario: Colliding slugs
- **WHEN** "AI News" and "AI news" are both pending for a video
- **THEN** the questions are keyed `ai_news` and `ai_news_2`

#### Scenario: Saved categorization prompt without rules
- **WHEN** the saved categorization prompt is "Answer yes when the video fits." and has no `Rules:` heading
- **THEN** each question's `instructions` holds that prompt

### Requirement: Decision Verdicts
With the decisions engine, a usable answer is a `noul` probability from 0 to 1 for the category's question. A probability at or above `openrouter_categorization_threshold` SHALL be stored as a `yes` verdict, below it as `no`, with the decision model and the unrounded probability in the verdict's `probability` (its `reason` empty). A question answered `refusal`, another type, or missing SHALL be rejected like an unusable chat answer: asked alone in one more request in the same run, then a failed attempt as a rejected category if still rejected. When `openrouter_categorization_threshold` changes, every stored decision verdict (every verdict with a `probability`) SHALL be re-scored at once from its stored probability with no API calls: `yes` when the probability is at or above the new threshold, `no` below, keeping its model, probability and decision time; every video whose verdict changed SHALL move into or out of the category immediately. Chat verdicts and `failed` verdicts are not re-scored.

#### Scenario: At the threshold
- **WHEN** the threshold is `0.55` and the decision engine answers 0.55 for "Tech"
- **THEN** the verdict is `yes` with probability `0.55` and no reason

#### Scenario: Below the threshold
- **WHEN** the threshold is `0.55` and the decision engine answers 0.54 for "Tech"
- **THEN** the verdict is `no` with probability `0.54` and no reason

#### Scenario: Unrounded probability stored
- **WHEN** the decision engine answers 0.9945 for "Tech"
- **THEN** the stored verdict is `yes` with probability `0.9945` and no reason

#### Scenario: Raising the threshold moves a video out
- **WHEN** a video has a `yes` decision verdict with probability `0.60` at threshold `0.55`, and the threshold is changed to `0.70`
- **THEN** its verdict becomes `no` with probability `0.60`, no decision call is made, and the video leaves the category

#### Scenario: Lowering the threshold moves a video in
- **WHEN** a video has a `no` decision verdict with probability `0.60` at threshold `0.70`, and the threshold is changed to `0.55`
- **THEN** its verdict becomes `yes` with probability `0.60`, no decision call is made, and the video joins the category

#### Scenario: Re-scoring leaves chat verdicts alone
- **WHEN** a video has a chat verdict with no probability and the threshold is changed
- **THEN** that verdict is unchanged

### Requirement: No Retry Without Thinking With Decisions
With the decisions engine, no request SHALL be asked again without thinking: there is no thinking setting, and "Retry Without Thinking" SHALL never apply. A rejected decision request SHALL be handled as in "Rejected Category Calls".

#### Scenario: Decision request rejected
- **WHEN** the decision request about "AI" and "Tech" is answered another 400
- **THEN** "AI" and "Tech" are each asked in their own decision request, in the same run, and no other retry is made

### Requirement: Decision Categorization Request Settings
With the decisions engine, each request SHALL use the saved `openrouter_categorization_model` and the bearer key from `YARRTUBE_OPENROUTER_API_KEY`, one request per video (see "OpenRouter Decision Request Shape" in `llm-connection`), and compare each probability against `openrouter_categorization_threshold`. The categorization context length, output cap, temperature, thinking and effort SHALL NOT be used.

#### Scenario: Nine categories
- **WHEN** the engine is decisions with `nace-ai/drex-max-v2` and threshold `0.55`, and 9 categories are asked about
- **THEN** one request asks `nace-ai/drex-max-v2` about 9 `noul` questions, and each probability is compared against `0.55`
