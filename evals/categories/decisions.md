# Categorization: decision log

What video categorization uses and why. Newest decision first. How the eval
works: [README.md](README.md).

## In use

Nothing passes the bar yet. The app ships **`qwen3:4b` with thinking**, prompt
[`v2-batch`](../../prompts/categorization/v2-batch.md), temperature 0, one call
per video about all its pending categories (Auto `num_ctx`, 16384 for 9; output
cap 1,365 per category, at least 3072), and one call per category for a video
that call can't answer. See the qwen3:4b, Haiku, OpenAI-compatible and Decisions entries below.

**On Anthropic (`add-anthropic-provider`): `claude-haiku-5-5` at effort
`low`**, same prompt and batching: 8 of 9 categories pass. See the
[2026-11-13 entry](#2026-11-13--anthropic--claude-haiku-5-5-with---batch-effort-low).

**On OpenRouter Decisions (`add-decision-models`): the eval's pick is
`typesafe/jev-1.14` at threshold 0.55**, 9 of 9 categories pass; the app ships
no default model (picked from OpenRouter's list) and defaults the threshold to
0.55. See the [2026-12-15 entry](#2026-12-15--decisions-api--one-noul-question-per-category-14-models).
The same model through Radius (`--provider radius`, eval only) agrees with
OpenRouter on 521 of 522 verdicts at 0.55 and passes 8 of 9 (9 of 9 at 0.60).

## 2026-12-15 · Decisions API · one `noul` question per category, 14 models

OpenRouter's Decisions API (`POST https://openrouter.ai/api/v1/decisions`),
14 models on the same 58 videos and 9 category prompts. One request per video:
`state` is the video details (title, channel, duration, chapters, summary),
`questions` is one `noul` per category keyed by its slug. Per question,
`instructions` carries the category prompt's description and the `v2` rules,
`criteria.true` is the prompt's `Belongs:` line and `criteria.false` its
`Does not belong:` line. A decisions model answers with a probability and no
text, so rows store `p` where chat rows store `reason`; `belongs` is
`p >= --threshold` and `--run <id> --threshold` re-scores the stored
probabilities without calling the model. Cost is the exact `usage.cost` from
OpenRouter. Runs: [`jev-1.14`](results/2026-12-15_1927_prompt-v2_typesafe-jev-1.14_decisions/report.md)
(and the other 13 `*_decisions` directories under `results/`).

Wrong / missed / categories passing. Pass needs at most 1 wrong per category
and no errors; `best` is the lowest total wrong + missed among thresholds
0.05–0.95 that pass the most categories:

| Model | Cost (58 videos) | At 0.50: wrong / missed / pass | Best threshold: wrong / missed / pass |
|---|---|---|---|
| `typesafe/jev-1.14` | $0.0063 | 6 / 9 / 8 | 0.55: 5 / 10 / 9 |
| `openai/gpt-6-luna-decisions` | $0.0196 | 7 / 8 / 8 | 0.90: 3 / 10 / 9 |
| `liquid/d1.3-ultra` | $0.0055 | 11 / 7 / 6 | 0.70: 4 / 11 / 9 |
| `google/gemini-decision-1` | $0.0157 | 11 / 9 / 4 | 0.75: 2 / 13 / 9 |
| `microsoft/microsoft-decision-1.1` | $0.0058 | 13 / 5 / 4 | 0.85: 5 / 14 / 9 |
| `heygen/heygen-decision-1` | $0.0603 | 61 / 3 / 2 | 0.95: 3 / 20 / 9 |
| `perplexity/pplx-decider-v1.3:free` | $0 | 76 / 6 / 4 | 0.90: 4 / 21 / 9 |
| `nace-ai/drex-max-v2` | $0.0081 | 7 / 7 / 8 | 0.95: 3 / 22 / 9 |
| `upstage/solar-decide-flash` | $0.0207 | 28 / 8 / 4 | 0.90: 2 / 23 / 9 |
| `perplexity/pplx-decider-flash-v1.3:free` | $0 | 70 / 10 / 2 | 0.80: 6 / 24 / 9 |
| `cloudflare/clef-2` | $0.0376 | 50 / 4 / 2 | 0.85: 4 / 26 / 9 |
| `cloudflare/clef-flash` | $0.0057 | 36 / 7 / 3 | 0.85: 3 / 30 / 9 |
| `scaledown/classify-1` | $0.0144 | 26 / 9 / 2 | 0.75: 1 / 33 / 9 |
| `antdigital/lingdt-decision-fast-1.0:free` | $0 | 26 / 19 / 6 | 0.95: 13 / 22 / 7 |

Per category at each model's best threshold, next to Haiku low (`--batch`).
Wrong / missed / errors; pass needs at most 1 wrong:

| Category | Labeled | Haiku low | Pass | jev 0.55 | Pass | Luna 0.90 | Pass |
|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 0 / 1 / 0 | yes | 0 / 1 / 0 | yes | 0 / 1 / 0 | yes |
| Sicilian | 7 | 0 / 0 / 0 | yes | 0 / 0 / 0 | yes | 0 / 0 / 0 | yes |
| Chess gameplays | 13 | 1 / 0 / 0 | yes | 0 / 2 / 0 | yes | 0 / 0 / 0 | yes |
| Science News | 9 | 1 / 0 / 0 | yes | 1 / 0 / 0 | yes | 1 / 0 / 0 | yes |
| AI news | 10 | 2 / 3 / 0 | no | 1 / 4 / 0 | yes | 1 / 4 / 0 | yes |
| Tech | 4 | 0 / 2 / 0 | yes | 0 / 2 / 0 | yes | 0 / 2 / 0 | yes |
| Politics and Economy News | 4 | 0 / 0 / 0 | yes | 1 / 0 / 0 | yes | 0 / 1 / 0 | yes |
| Food for thought | 9 | 1 / 2 / 0 | yes | 1 / 1 / 0 | yes | 0 / 2 / 0 | yes |
| Coding tutorials | 5 | 1 / 0 / 0 | yes | 1 / 0 / 0 | yes | 1 / 0 / 0 | yes |
| **Total** | | **6 / 8 / 0** | **8** | **5 / 10 / 0** | **9** | **3 / 10 / 0** | **9** |

| | Calls | Input tokens | Output tokens | Cost (58 videos) |
|---|---|---|---|---|
| jev-1.14 | 58 | 149,792 | 9,976 | $0.0063 |
| gpt-6-luna-decisions | 58 | 195,882 | 0 | $0.0196 |
| drex-max-v2 | 58 | 134,682 | 19,790 | $0.0081 |
| Haiku low (`--batch`, for reference) | 58 | 174,394 | ~28,000 | $0.031 |

- **Recommendation: `typesafe/jev-1.14` at threshold 0.55.** It is the only
  model whose passing threshold is near 0.5, and it passes all 9 categories:
  5 wrong and 10 missed against Haiku low's 6 wrong, 8 missed and 8 passes,
  for a fifth of the cost ($0.0063 vs $0.031) and 0.2 s per video against 2.8 s. Every
  category answered; no fallback calls to pay for. At its own default 0.50 it
  fails Food for thought (2 wrong) on one run and passes only 7 with 7 wrong
  on another: 0.55 passes all 9 on both.
- **Probabilities are not calibrated to 0.5 for this question.** Every other
  model, `clef`, `pplx-decider` and friends included, passes all 9 only at
  0.70–0.95, trading wrong answers for misses: at 0.5 most say yes to far too
  many unrelated videos (up to 76 wrong), and at 0.9 they miss 21–33 of the
  53 positives. A configurable threshold (or per-model/per-category) is
  needed if other models are offered; 0.5 as the only default only works for
  jev, and even then 0.55 passes the bar.
- The next best at default 0.50: `openai/gpt-6-luna-decisions` (8 passes,
  7 wrong / 8 missed; $0.0196), `nace-ai/drex-max-v2` (8 passes, 7 / 7,
  $0.0081; 9 passes only at 0.95 with 22 missed) and `liquid/d1.3-ultra`
  (6 passes, 11 / 7; 9 passes at 0.70 with 4 wrong / 11 missed, $0.0055).
- Other runs are in the 0.5–3.5 cent range; the three free models are the
  weakest and the dearest models (`heygen`, $0.0603; `clef-2`, $0.0376) are
  not better. A rerun of jev at 0.5 differed slightly (6 vs 7 wrong): treat
  one run as one sample.
- AI news is again the hardest category: every topper misses 4 of its 10
  (Haiku 3); the category prompts are the next thing to tune, not the model.
- `POST /api/v1/decisions` is the live route and returns `answers` keyed by
  question slug, each `{type: "noul", noul: p, confidence}` or
  `{type: "refusal"}`. The docs' API reference still shows
  `/api/alpha/decisions`, same body. Decisions models return no text, so
  there is no `reason` to show in the UI: `p` is the only signal to store.
- `GET /api/v1/models?output_modalities=decisions` listed 48 models on
  2026-12-15: from $0 (6 free entries, aliases included: the two Perplexity
  deciders, `antdigital/lingdt-decision-fast-1.0` and `respan/span-01-lite`) to $0.00000024 per input token
  (`cloudflare/clef-2`), plus `parallel/decisions-fast` at $0.001 per
  request. 34 went untested, among them `baseten/bison-1` and `liquid`'s
  aliases: `liquid/d1.3-ultra` and `microsoft` had earlier 429s at a 58-call
  burst; the eval now retries 429 three times, 20 s apart. Total OpenRouter
  spend across all 14 runs: about $0.20.

### Radius decision models (same day)

`POST https://radius.pi.dev/v1/decision`, two models, same 58 videos and
category prompts. Radius's shape differs from OpenRouter's: the body is
`{"model": "jev", "context": {"state": {...}, "questions": {slug: {"type":
"bool", "instructions": ..., "criteria": {"true": ..., "false": ...}}}}}`;
`state` is a JSON object, `bool` questions **require** both `criteria` strings
(no optional criteria like OpenRouter's `noul`), and answers come as
`answers[slug] = {type: "bool", probability}` with `usage.input`,
`usage.output`, `usage.cost.total`. Runs:
[`jev`](results/2026-12-15_1937_prompt-v2_jev_decisions/report.md),
[`gpt-6-luna-decisions`](results/2026-12-15_1937_prompt-v2_gpt-6-luna-decisions_decisions/report.md).

| Model | Cost (58 videos) | At 0.50: wrong / missed / pass | At 0.55: wrong / missed / pass | Best threshold |
|---|---|---|---|---|
| `jev` | $0.0064 | 6 / 9 / 8 | 6 / 10 / 8 | 0.60: 5 / 12 / 9 |
| `gpt-6-luna-decisions` | $0.0196 | 7 / 8 / 7 | 7 / 8 / 7 | 0.90: 3 / 11 / 9 |

- **Radius's `jev` is OpenRouter's `typesafe/jev-1.14` within sampling
  noise.** At 0.55 the two backends agree on 521 of 522 verdicts; mean
  |Δp| 0.005, median 0.000, max 0.130. The one flip is Coding tutorials
  `iL3D57bncE8` (OpenRouter 0.49 → no, Radius 0.59 → yes), which turns
  Coding tutorials from 1 wrong into 2 wrong and the sample from 9/9 to 8/9
  categories passing at 0.55; at 0.60 Radius's jev passes all 9. Treat the
  flip like the earlier jev rerun at 0.50 (6 vs 7 wrong): it is one sample
  at a near-boundary video, not a backend difference. `gpt-6-luna-decisions`
  is also the same model across backends (520 of 522 verdicts agree at
  0.55, mean |Δp| 0.006, one AI news video 0.47 vs 0.88), 7/9 at 0.55 and
  9/9 only at 0.90 (3 wrong / 11 missed), as on OpenRouter.
- Radius API notes for an adapter: the token the eval uses is the pi CLI's
  OAuth login (`~/.pi/agent/auth.json["radius"]["access"]`, may expire);
  `GET /v1/models` lists chat models only, while `GET /v1/model-pricing`
  lists the seven decision models with `type: "classifier"` (`jev`,
  `clef`, `clef-flash`, `gemini-decision-1`, `gpt-6-luna-decisions`,
  `microsoft-decision-1.1`, `pplx-decider-flash`) — that is the list a model
  picker can use. `/v1/decision` errors: 400 invalid request, 401 missing
  auth, 404 unknown decision model, 499 client aborted, 502 upstream model
  failed, 503 model not configured. Billing is per input token; total new
  spend for the two Radius runs: about $0.026.

## 2026-12-15 · OpenAI-compatible · deepseek-v4.1-flash, with and without a summary

Runs, the shipped setup (`--batch`, prompt `v2-batch`, output cap scaled to the
categories, the schema as strict structured output), through `--provider
openai` against oddin-llm (`https://llm.oddin.gg/v1`):
[`with a summary`](results/2026-12-15_1941_prompt-v2-batch_deepseek-v4.1-flash_openai_batch/report.md)
(58 videos, the 2 without a summary skipped) and
[`--no-summary`](results/2026-12-15_1937_prompt-v2-batch_deepseek-v4.1-flash_openai_batch_no-summary/report.md)
(60 videos). This run measured the case the app now skips, not eligible
videos: `videos.json` holds no description, genre or tags, so the message
carried only the title, channel, length and chapters. A real eligible video
also sends its stored description, genre and YouTube tags, which this run
didn't measure; those need adding to `videos.json`.

Wrong / missed / errors on the same 58 videos. Pass needs at most 1 wrong and
no errors:

| Category | Labeled | With summary | Pass | No summary | Pass |
|---|---|---|---|---|---|
| Jobava London | 5 | 0 / 1 / 0 | yes | 0 / 2 / 0 | yes |
| Sicilian | 7 | 0 / 0 / 0 | yes | 0 / 0 / 0 | yes |
| Chess gameplays | 13 | 0 / 0 / 0 | yes | 0 / 0 / 0 | yes |
| Science News | 9 | 1 / 0 / 0 | yes | 1 / 1 / 0 | yes |
| AI news | 10 | 1 / 4 / 0 | yes | 2 / 4 / 0 | no |
| Tech | 4 | 0 / 2 / 0 | yes | 0 / 1 / 0 | yes |
| Politics and Economy News | 4 | 1 / 0 / 0 | yes | 1 / 0 / 0 | yes |
| Food for thought | 9 | 1 / 1 / 0 | yes | 1 / 2 / 0 | yes |
| Coding tutorials | 5 | 2 / 0 / 0 | no | 3 / 1 / 0 | no |
| **Total** | | **6 / 8 / 0** | **8** | **8 / 11 / 0** | **7** |

| | Calls | Input tokens | Output tokens | Output tokens per video | Time per video |
|---|---|---|---|---|---|
| With summary | 58 | 98,620 | 33,633 | 580 | 3.5 s |
| No summary | 60 | 97,130 | 45,172 | 753 | 4.0 s |

- **Decision: the no-summary path is worth shipping, as an opt-in
  (`categorize-without-summary`), skipping a video with neither a description
  nor YouTube tags.** On title, channel, length and chapters alone the model
  makes 2 more wrong and 3 more missed answers and passes 7 of 9 categories
  instead of 8 (AI news and Coding tutorials fail). The misses come from titles that don't
  name the opening or the tool (three Jobava London games, `/wayfinder`, "De
  20 minutos a 1 segundo"), the wrongs are the same kind the with-summary run
  makes. On the 2 videos without a summary in `videos.json` it answered Chess
  gameplays right and missed Jobava London. With description and YouTube tags,
  which this run couldn't give it, it should do at least as well; measuring
  that needs those fields in `videos.json`.
- Cost: oddin-llm's `deepseek-v4.1-flash`, no Anthropic spend. Reasoning
  tokens are included in the reported output tokens.

## 2026-11-13 · Anthropic · claude-haiku-5-5 with `--batch`, effort low

Runs, the shipped setup (`--batch`, prompt `v2-batch`, output cap scaled to
the categories, the schema as structured output, adaptive thinking):
[`effort low`](results/2026-11-13_1016_prompt-v2-batch_claude-haiku-5-5_effort-low_batch/report.md),
[`effort medium`](results/2026-11-13_1019_prompt-v2-batch_claude-haiku-5-5_effort-medium_batch/report.md),
compared with the [`qwen3:4b` batch run](results/2026-11-09_1903_prompt-v2-batch_qwen3-4b_think-on_batch/report.md).
Same 58 videos (2 still have no summary).

Wrong / missed / errors. Pass needs at most 1 wrong and no errors:

| Category | Labeled | qwen3:4b batch | Pass | Haiku low | Pass | Haiku medium | Pass |
|---|---|---|---|---|---|---|---|
| Jobava London | 5 | 0 / 1 / 1 | no | 0 / 1 / 0 | yes | 0 / 1 / 0 | yes |
| Sicilian | 7 | 0 / 0 / 1 | no | 0 / 0 / 0 | yes | 0 / 0 / 0 | yes |
| Chess gameplays | 13 | 1 / 0 / 1 | no | 1 / 0 / 0 | yes | 1 / 0 / 0 | yes |
| Science News | 9 | 1 / 1 / 1 | no | 1 / 0 / 0 | yes | 1 / 0 / 0 | yes |
| AI news | 10 | 1 / 3 / 1 | no | 2 / 3 / 0 | no | 2 / 3 / 0 | no |
| Tech | 4 | 0 / 2 / 1 | no | 0 / 2 / 0 | yes | 0 / 2 / 0 | yes |
| Politics and Economy News | 4 | 2 / 1 / 1 | no | 0 / 0 / 0 | yes | 0 / 0 / 0 | yes |
| Food for thought | 9 | 2 / 2 / 1 | no | 1 / 2 / 0 | yes | 2 / 1 / 0 | no |
| Coding tutorials | 5 | 1 / 1 / 1 | no | 1 / 0 / 0 | yes | 3 / 0 / 0 | no |
| **Total** | | **8 / 11 / 9** | **0** | **6 / 8 / 0** | **8** | **9 / 7 / 0** | **6** |

| | Calls | Output tokens per video | Time per video | Cost (58 videos) |
|---|---|---|---|---|
| Haiku low | 58 | 482 | 2.8 s | $0.031 |
| Haiku medium | 58 | 594 | 3.3 s | $0.035 |

- **Decision: Haiku at effort `low`** for Anthropic categorization. 8 of 9
  categories pass (qwen3:4b: 0), no errors and no fallback: every call
  answered all 9 categories. `medium` wrote 23% more tokens for 3 more wrong
  answers and 2 fewer passes. `add-anthropic-provider` assumed `medium`.
- AI news is the one failure, as with qwen: 2 wrong, 3 missed, the same
  videos at both efforts. A category prompt to tune, not a model limit.
- Cost: 174,394 input tokens per run, about $0.0005 per video for 9
  categories.
- Every object in the schema needs `additionalProperties: false` for
  Anthropic's structured outputs (a 400 otherwise); the eval adds it, and the
  app's adapter must too.

## 2026-11-10 · batch shipped with its fallback · single calls on `v2-batch` unmeasured

The app now asks as recommended below: one call per video, and for a video
whose call is rejected (output cap, refusal, timeout) or leaves categories
without a usable answer, one call per such category, in the same run.
`--batch` does the same (rows marked `fallback`, report section "Fallbacks"),
with the app's Auto `num_ctx` and per-call cap.

**Gap: a single-category call with prompt `v2-batch` has never been measured.**
The app uses `v2-batch` for every call, fallback ones included, so there is
one prompt to edit; every per-category number so far is from `v2`. The two
differ only in wording for one category vs several. The check planned for this
change, the fallback on *1 in a Billion Checkmate?* (whose 9 categories `v2`
got right one at a time), was stopped: Ollama was shared and ran at 4 tokens/s.
It concerns about 1 video in 58. To close it: run `--batch` on an idle machine
and read the fallback rows of that video, or, for a real measure, a run one
call per category with `--prompt v2-batch` (not wired up: `--prompt` changes
the system prompt, the user message stays v2's).

The new `--batch` code was checked on synthetic rows (Auto `num_ctx`, caps,
"Fallbacks" and speed sections), not yet in a run against Ollama.

## 2026-11-09 · batch vs one call per category · batch, with a fallback

Runs, both on the tuned prompts, `qwen3:4b` digest `359d7dd4bcda`, on a
MacBook Pro: [`per category`](results/2026-11-09_1958_prompt-v2_qwen3-4b_think-on/report.md)
(prompt `v2`, `num_ctx` 4096, cap 3072),
[`batch`](results/2026-11-09_1903_prompt-v2-batch_qwen3-4b_think-on_batch/report.md)
(prompt `v2-batch`, `num_ctx` 16384, cap 12288). 58 videos: the same 2 still
have no summary.

Wrong / missed / errors. Pass needs at most 1 wrong and no errors:

| Category | Labeled | Per category | Pass | Batch | Pass |
|---|---|---|---|---|---|
| Jobava London | 5 | 0 / 1 / 2 | no | 0 / 1 / 1 | no |
| Sicilian | 7 | 0 / 0 / 6 | no | 0 / 0 / 1 | no |
| Chess gameplays | 13 | 1 / 0 / 0 | yes | 1 / 0 / 1 | no |
| Science News | 9 | 1 / 1 / 2 | no | 1 / 1 / 1 | no |
| AI news | 10 | 1 / 4 / 0 | yes | 1 / 3 / 1 | no |
| Tech | 4 | 1 / 1 / 2 | no | 0 / 2 / 1 | no |
| Politics and Economy News | 4 | 3 / 0 / 1 | no | 2 / 1 / 1 | no |
| Food for thought | 9 | 4 / 1 / 1 | no | 2 / 2 / 1 | no |
| Coding tutorials | 5 | 1 / 0 / 1 | no | 1 / 1 / 1 | no |
| **Total** | | **12 / 8 / 15** | **2** | **8 / 11 / 9** | **0** |

| | Calls | Output tokens per video | Min per video on the Air (11 tokens/s) |
|---|---|---|---|
| Per category | 522 | 10,706 | 16.2 |
| Batch | 58 | 3,580 | 5.4 |

- **Batch is 3× cheaper**: a third of the output tokens per video. Seconds on
  the Pro (64-74 tokens/s) don't carry over; the Air estimate is from tokens.
- **No bleed**: batch made no wrong answer that one call per category didn't. The
  8 wrong it made are all shared, so they come from the prompts or labels.
  Missed answers where batch reasons with another category's rule: none. The
  *$18K/Month App* miss quotes Tech's own "AI tools" exclusion.
- **No drop on later categories**: wrong plus missed by position, per category
  vs batch: 1/1, 0/0, 1/1, 2/2, 5/4, 2/2, 3/3, 5/4, 1/2. Food for thought and
  Politics, near the end, do better in batch.
- **Wrong only per category (4)**, by cause: exclusions ignored when the
  category is asked alone. *Mariana Trench nuke* and *Komarov* in Food for
  thought (science is excluded), *SpaceX shows off the ship for the Moon* in
  Politics (the "one segment" rule again), *FAANG mock interviews* in Tech.
  Batch rejected each one quoting the exclusion.
- **Missed only in batch (4) vs per category (1)**: *FAANG mock interviews* for
  Coding tutorials ("not a step-by-step tutorial"), *Contra el colapso* for Food
  for thought (read as current events), *The world's most extreme places* for
  Politics, *$18K/Month App* for Tech. Per category missed *How to Test Your
  Code* for AI news. Borderline cases each way, no pattern.
- **Errors are all the output cap, but fail differently**: per category, 15
  calls hit 3072, 8 of them chess videos asked about Jobava London or Sicilian.
  Batch hit 12288 once, on *1 in a Billion Checkmate?* (six openings in one
  stream), which loses all 9 categories of that video. Its next largest call was
  8,217 tokens (*Alapin Sicilian*), median 3,331. Both runs fail every category
  that had an error: without errors, both would pass 7 of 9, failing Politics
  and Food for thought.
- **Shared misses**: the Jobava London miss on *This rare opening...* is in both:
  the summary never names the opening, as in the first runs.

Recommendation: **batch**, falling back to one call per category for a video
whose batch call hits the cap. Batch is as good or better and a third of the
cost; chunks of a few categories would only limit what a cap hit loses, and the
fallback does that without paying for every video. What batch gives up from
the 2026-11-06 design: editing one category re-runs all 58 calls instead of
58 single-category ones, about 3× the tokens of that one category. Next: the
fallback in the eval, then Politics and Food for thought, which fail in both.

## 2026-11-07 · prompts tuned, not measured yet

Applied the changes the runs below pointed to: science explainers belong in
Science News and not Food for thought (the labels were right), tighter Politics
and Food for thought, smaller edits to Chess gameplays, Coding tutorials and AI
news, `MAX_OUTPUT` 3072, and Sicilian ticked for *1 in a Billion Checkmate?*. No
run has used them. The new cap rules out `--reuse`, so the next run is all calls.

## 2026-11-07 · first full runs · thinking leads, nothing passes

Runs: [`thinking off`](results/2026-11-06_1248_prompt-v2_qwen3-4b_think-off/report.md),
[`thinking on`](results/2026-11-06_1249_prompt-v2_qwen3-4b_think-on/report.md).
Partial: 522 of 540 calls. YouTube answered 429 for the subtitles of
`04wD8bKJZfw` (Jobava London) and `X0OperXCJMY` (London System near-miss), so
they have no summary yet; `--run` adds them. 7 of the 8 new summaries used
subtitles fetched by hand, the same `en` track `--summarize` keeps.

Wrong / missed / errors, on 58 videos. Pass needs at most 1 wrong and no errors:

| Category | Labeled | Thinking off | Pass | Thinking on | Pass |
|---|---|---|---|---|---|
| Jobava London | 5 | 4 / 0 / 0 | no | 0 / 0 / 7 | no |
| Sicilian | 6 | 4 / 0 / 0 | no | 1 / 0 / 8 | no |
| Chess gameplays | 13 | 4 / 0 / 2 | no | 3 / 0 / 2 | no |
| Science News | 9 | 0 / 7 / 0 | yes | 0 / 7 / 2 | no |
| AI news | 10 | 3 / 3 / 0 | no | 1 / 2 / 5 | no |
| Tech | 4 | 7 / 1 / 0 | no | 0 / 1 / 4 | no |
| Politics and Economy News | 4 | 5 / 0 / 0 | no | 5 / 0 / 2 | no |
| Food for thought | 9 | 38 / 0 / 0 | no | 17 / 0 / 6 | no |
| Coding tutorials | 5 | 3 / 1 / 0 | no | 2 / 0 / 1 | no |
| **Total** | | **68 / 12 / 2** | **1** | **29 / 10 / 37** | **0** |

| | Avg per call | 522 calls | Output tokens per call |
|---|---|---|---|
| Thinking off | 9.8 s | 1.4 h | 82 |
| Thinking on | 99.9 s | 14.5 h | 1,119 |

Notes in `labels.md` (all of them counted as doubtful): 15 of the 68 wrong and 3
of the 12 missed with thinking off, 6 of the 29 and 3 of the 10 with thinking on.
Without them thinking on has 23 wrong: Food for thought 16, Politics 3, one each
in Sicilian, Chess gameplays, AI news and Coding tutorials.

- **Thinking leads**: under half the wrong answers. Thinking off ignores
  exclusions: 13 chess videos went to Food for thought and 7 AI videos to Tech,
  all answered correctly with thinking.
- **Thinking off's opening recall is partly luck**: it said yes on 8 of 18 chess
  videos for Jobava London and 9 of 18 for Sicilian, calling Jobava "a variation
  of the Sicilian". One of its Jobava hits has a summary that never names the
  opening.
- **Thinking's 37 errors are the output cap**: 35 ran out of the 2048 tokens
  before answering. They are spread over all categories, so it's the cap, not one
  prompt. Input stays under 710 tokens, so a higher cap fits in `num_ctx` 4096.
- **`think: false` works here**: 82 tokens per call, against the "ignores it"
  gotcha in the summaries log. Its 2 errors are move lists looping in `reason`.
- **One Sicilian game in a stream gets caught**: both cases, each with a chapter
  naming the opening. Thin evidence. One of them, *1 in a Billion Checkmate?*
  (chapter "Grand Prix Attack vs Sicilian"), is labeled no, so it counts as wrong
  and the label looks like the mistake.
- **Broad categories catch too much**: Food for thought said yes 47 times with
  thinking off and 26 with it on, for 9 labeled. Politics also takes essays and
  videos that only touch on policy.
- **Speed**: a timing check of 10 calls underestimated: thinking fell from about
  24 to 11 tokens/s and stayed there. Heat fits, not confirmed. At 15 min per video
  with thinking, against 5 for a summary, the backlog cost needs a decision.

Thinking on's 39 wrong and missed, by cause:

| Cause | Count | Examples |
|---|---|---|
| Category prompt vs labels: science explainers | 15 | Prompts send them to Food for thought and exclude them from Science News; labels say the opposite |
| Category prompt: Food for thought too broad | 9 | "how technology works" takes tools and system design |
| Category prompt: Politics too broad | 4 | Essays on capitalism, aviation rules behind a skyscraper |
| Category prompt: chess game vs lesson | 3 | Coaching sessions, a Karpov game used as an example |
| Category prompt: AI, Tech and Coding boundaries | 5 | Running a model as a coding tutorial, *The AI bubble* |
| System prompt: "one segment" | 1 | A satellite incident in a space news show counted as Politics |
| Summary missing the information | 1 | Wayfinder's summary never says it's for AI agents |
| Label to review | 1 | *1 in a Billion Checkmate?* for Sicilian |

Thinking off adds a cause: the model ignoring the prompt's exclusions. A summary
also lost the opening in *This rare opening...*: it never names the Jobava, and
thinking hit the cap there, so it isn't in the table. The known risk is real but
rare: chapters and titles name the opening in the other cases.

Next: decide on the science labels, then tune the category prompts on a new run
with `--reuse`, with a higher output cap. Then the last check on fresh videos.

## 2026-11-06 · design, before any run

- **One call per video + category**, not all categories in one call: a video
  can fit none or several, editing one category re-runs only that category,
  and rules can't bleed between categories. Unmeasured: the eval times it.
- **Summaries are required**, and chapters are sent with them. Summaries can
  get details wrong but rarely the subject. Known risk: a stream with many
  openings may lose the one the category needs.
- **A real part of the video is enough**: one Sicilian game in a stream counts,
  a passing mention doesn't. The risk is broad categories catching too much.
- **The pass bar is at most 1 wrong video per category**, set before any run.
  Report counts, not percentages: with 5 matches one miss is already 20%.
- **Golden set**: 30 random videos with summaries in prod, 20 hand-picked for
  Jobava, Sicilian and near-misses, plus the 10 summary cases. Prod summaries
  exist only for recent channel videos, so the random part reflects those.
- **Starting settings**: temperature 0, `num_ctx` 4096, thinking compared on
  and off.
