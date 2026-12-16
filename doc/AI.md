# AI

AI is optional and off by default. With it on, yarrtube can:

- **Summarize videos**: a short summary on the video's page, in place of the
  YouTube description. A video is summarized from its subtitles once it's
  downloaded, so a video without subtitles gets no summary.
- **Categorize videos**: add each video to the categories it fits, from any
  channel or playlist. A video is judged from its summary, so this needs
  summaries on too, and only against categories with an **AI prompt**
  describing the videos they should hold. Videos without subtitles can be
  judged from their details instead when **Categorize videos without
  subtitles** is turned on. See
  [Categories](CATEGORIES.md#let-ai-fill-them).
- **Tag videos**: give each video a mood and up to 3 topics, for the home's
  mood rows and ranking. See [Tagging](#tagging).

## Setup

Pick a provider:

- **Ollama**: runs on your own machine. Free and private, but slow on small
  hardware.
- **Anthropic**: runs on Anthropic's servers, billed to your API key. Fast,
  and better answers, but each video costs a little.
- **OpenAI-compatible**: any server with an OpenAI-compatible API, such as
  OpenRouter, vLLM, LM Studio or LiteLLM. Works with or without an API key.

### Ollama

1. Install [Ollama](https://ollama.com) on a machine yarrtube can reach.
2. Pull a model, e.g. `ollama pull qwen3:4b` (the model yarrtube's settings
   start with).
3. In **Settings → AI**, set the **Ollama URL**, e.g.
   `http://192.168.1.10:11434`.

### Anthropic

Set `YARRTUBE_ANTHROPIC_API_KEY` (see [Installation](INSTALLATION.md)). The
key is never stored, returned or logged.

### OpenAI-compatible

Set `YARRTUBE_OPENAI_API_URL` to the server's base URL including `/v1`, e.g.
`https://openrouter.ai/api/v1` or `http://192.168.1.10:1234/v1`, and set
`YARRTUBE_OPENAI_API_KEY` when the server needs one (see
[Installation](INSTALLATION.md)). Neither is stored, returned or logged.
There is no default model: pick one in **Settings → AI → Test connection**
for each feature that is on.

The input budget uses the model's context window as the server lists it,
capped at 131072 tokens. When the server lists none, the cap is used, as with
Anthropic; a model with a smaller real window refuses an oversized call as too
long, and a summary is retried once with a smaller input.

Requests map like this:

- **Provider unavailable**: no URL, no saved model, a model the server no
  longer lists, a connection failure, or HTTP 401/402/403/404. The step waits
  and retries in 6 hours without spending an attempt.
- **Refused by the server or model**: HTTP 4xx other than
  401/402/403/404/408/429 (including an unsupported `json_schema` response
  format), a refusal,
  `content_filter` or an empty answer. Exceeding the context length, or HTTP
  413, is refused as too long. The attempt fails under the normal retry
  schedule.
- **Server fault**: HTTP 408/429/5xx or an `error` in a 200 response. A
  later sync tries again.

### OpenRouter decision models

Categorization can ask OpenRouter's Decisions API instead of the selected chat
provider (summaries and tagging keep using the chat provider). Set
`YARRTUBE_OPENROUTER_API_KEY` (see [Installation](INSTALLATION.md)); the key is
never stored, returned or logged.

In **Settings → AI → Categorization**, choose **Decision model**, pick a model
from OpenRouter's list, and set **Threshold** (0.55 by default). There is no
default model; the eval's pick is `typesafe/jev-1.14` in
[evals/categories/decisions.md](../evals/categories/decisions.md). A video is
put in a category when the model's probability is at or above the threshold.
Changing the threshold re-scores the stored decision verdicts immediately from
their stored probabilities, with no API call.

Decision calls send the video's state (title, channel, duration, chapters and
summary) and one `noul` question per category, built from the category's AI
prompt. They take no temperature, thinking, effort or context-length setting.
Each call costs about $0.0064 per 58 categorizations (`typesafe/jev-1.14`,
December 2026), and a decision verdict stores its probability with no reason.

Errors map to the task's retry state as follows: an unreachable OpenRouter, a
rejected key, an unknown model or an exhausted budget makes categorization wait
6 hours without spending an attempt. A server fault (a 429 that isn't a spend
limit, or a 5xx) counts as a failed attempt. A rejected call (another 400, a
timeout, a dropped connection or a malformed answer) falls back to one call per
category; a single rejected call counts as a failed attempt, and after 11 failed
attempts the video is marked failed for that category.

### Turn it on

1. In **Settings → AI**, turn on **AI features** and pick the provider.
   **Test connection** checks it answers.
2. Turn on **Summaries** and/or **Categorization**, each with its own model.
   Under **Categorization**, pick **Chat model** (the selected provider) or
   **Decision model** (OpenRouter; see above). You can tune the prompts and
   other parameters in the advanced settings. **Tagging** is on already and
   needs neither.
3. On each channel or playlist (add or edit dialog), tick **Summarize
   videos** and/or **Categorize videos**.
4. For categorization, give each category an **AI prompt**: open the
   category's page and press **Edit category** (or **Edit settings** in its
   sidebar **⋮** menu). A category without one never gets AI videos.
5. Optional: turn on **Categorize videos without subtitles** in the
   **Categorization** card. It is off by default, so only videos with a
   summary are categorized. With it on, a video whose subtitles won't arrive
   — `Unavailable` (YouTube has none, a week after upload) or `Failed` (the
   subtitle fetches gave up) — is judged from its details instead, as long
   as it has a YouTube description or YouTube tags. The model gets the
   title, channel, length, chapters, description, genre and up to 15
   YouTube tags, and is told there is no summary. A video with neither a
   description nor tags is skipped, and a video already judged keeps its
   categories if a summary arrives later.

<p align="center">
  <img src="ai_settings.jpeg" alt="The AI settings page" width="800"/>
</p>

A good prompt says what belongs and what doesn't:

<p align="center">
  <img src="category_dialog.jpeg" alt="A category's AI prompt in Edit category" width="800"/>
</p>

Everything runs in the background: look for _Summarizing …_,
_Categorizing …_ and _Tagging …_ in the Tasks page (**AI** tab).

## Tagging

One small call per video asks two things:

- **Mood**, one of `listen` (works with audio only), `focus` (needs your
  attention), `light` (casual) or `unsure`, which tags no mood.
- **Topics**, up to 3 short subjects (e.g. `world-championship`). Topics
  already in use are reused. They are never shown: they only rank videos.

The model is given the video's title, channel, duration, chapters,
description, genre, YouTube tags and summary (if it has one), the channel's
moods so far and the topics in use. The
[prompt](../prompts/tagging/v1.md) is not editable.

**Settings → AI → Tagging** turns it off (`tagging_enabled`) and picks the
model (`tagging_model`, `anthropic_tagging_model` or `openai_tagging_model`),
Ollama's context length (`tagging_context_length`, 8192 by default) or
Anthropic's or the OpenAI-compatible server's effort
(`anthropic_tagging_effort`, `openai_tagging_effort`).

A video is tagged once it is downloaded, if its source shows on the home and
it is unwatched or published in the past 90 days. When tagging becomes
available (AI or tagging turned on) and on every start, the videos still to
tag are queued at once; the log says how many:

```
tag backfill eligible=412 queued=400 already_tagged=12 skipped=0
```

What the home does with the tags: [Home](HOME.md#mood-rows).

## What to expect

From my own tests:

- **Ollama** with `qwen3` on a spare MacBook Air M2: summarizing and
  categorizing a 10–12 minute video took about 5 minutes, with some wrong
  categories.
- **Anthropic** with Haiku 5.5: a few seconds per video, and much more
  accurate. Summarizing and categorizing 400 videos cost under $2
  (November 2026).
- **Tagging**: about 1,500 input and 50 output tokens per video, one call per
  video, so tagging a library of N videos the first time costs N calls.

## Troubleshooting

- **No Anthropic option in Settings → AI**: yarrtube isn't reading
  `YARRTUBE_ANTHROPIC_API_KEY`. Check it's set on the container and restart
  it.
- **No OpenAI-compatible option in Settings → AI**: yarrtube isn't reading
  `YARRTUBE_OPENAI_API_URL`. Check it's set on the container and restart it.
- **No Decision model option in Settings → AI**: yarrtube isn't reading
  `YARRTUBE_OPENROUTER_API_KEY`. Check it's set on the container and restart
  it.
- **No summary**: check the video has subtitles, that its channel or
  playlist has **Summarize videos** ticked, and use **Test connection**.
- **Ollama errors**: check the **Ollama URL** is reachable from yarrtube and
  the model is pulled (`ollama list`).
- Still stuck? Look for failed _Summarizing …_ or _Categorizing …_ tasks in
  the Tasks page and for errors in the log.
