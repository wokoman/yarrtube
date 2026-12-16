#!/usr/bin/env python3
"""Categorization eval: ask a model about every video + category, score against labels.

    python3 -I evals/categories/eval.py --check
    python3 -I evals/categories/eval.py --summarize
    python3 -I evals/categories/eval.py --model qwen3:4b --limit 10     # time a few calls
    python3 -I evals/categories/eval.py --model qwen3:4b --think
    python3 -I evals/categories/eval.py --model qwen3:4b --think --batch  # one call per video, as the app asks
    python3 -I evals/categories/eval.py --provider anthropic --model claude-haiku-5-5 --batch --effort low
    python3 -I evals/categories/eval.py --provider openrouter --model typesafe/jev-1.14
    python3 -I evals/categories/eval.py --provider radius --model jev
    python3 -I evals/categories/eval.py --run <run-id>                  # resume / re-score

Inputs: videos.json, labels.md (filled by hand), category-prompts.md and
prompts/categorization/<version>.md. Verdicts are cached in
results/<run-id>/verdicts.jsonl, so an interrupted run resumes. Needs Ollama
(OLLAMA_URL, default http://localhost:11434), YARRTUBE_ANTHROPIC_API_KEY
with --provider anthropic, YARRTUBE_OPENROUTER_API_KEY (or the pi CLI's
~/.pi/agent/auth.json) with --provider openrouter for the Decisions API, or
YARRTUBE_RADIUS_API_KEY (or ~/.pi/agent/auth.json) with --provider radius
for Radius's decision models. Docs: evals/categories/README.md.
"""
import argparse, datetime, glob, hashlib, importlib.util, json, os, re, shutil, socket, subprocess, sys, tempfile, time, urllib.error, urllib.request

ROOT = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(ROOT))
VIDEOS = os.path.join(ROOT, "videos.json")
LABELS = os.path.join(ROOT, "labels.md")
NONE = "None"  # the tick box for a video in no category
CATEGORY_PROMPTS = os.path.join(ROOT, "category-prompts.md")
SUBTITLES = os.path.join(ROOT, "subtitles")
PROMPT_VERSION = "v2"  # prompts/categorization/<version>.md
SUMMARY_MODEL = "qwen3:4b"  # the summaries eval's model in use: matches the summaries from prod
NUM_CTX = 4096
TEMPERATURE = 0.0
MAX_OUTPUT = 3072  # stops runaway thinking loops
BATCH_PROMPT_VERSION = "v2-batch"  # --batch's system prompt: v2 asks about one category
# --batch mirrors the app (src/domain/preferences/context_length.rs and
# src/domain/video_category/categorization_question.rs): Auto num_ctx from the
# number of categories, an output cap scaled to the categories in each call.
AUTO_TOKENS_PER_CATEGORY = 1820  # 16384 for 9
AUTO_MIN_NUM_CTX, AUTO_STEP, MAX_NUM_CTX = 4096, 1024, 131072
OUTPUT_TOKENS_PER_CATEGORY = 1365  # 12285 for 9
MIN_OUTPUT = 3072
BATCH_USER = """Title: {title}
Channel: {channel}
Duration: {minutes} minutes
Chapters:
{chapter_list}
Summary: {summary}

Categories:

{category_list}

Answer in JSON with one entry per category, keyed by its name: "reason", one sentence on what the video \
covers and how it fits that category, then "belongs", true or false."""
# --no-summary mirrors the app's message for a video that will never have a
# summary: the details tagging uses (description, genre, YouTube tags) instead
# of the summary, and the note telling the model there is none. The app stores
# the description cut to 500 characters and sends the first 15 tags.
PLOT_CHARS = 500
YOUTUBE_TAGS = 15
BATCH_USER_NO_SUMMARY = """Title: {title}
Channel: {channel}
Duration: {minutes} minutes
Chapters:
{chapter_list}
Description: {description}
Genre: {genre}
YouTube tags: {youtube_tags}
No summary: this video has no subtitles, so there is no summary. Answer \
"belongs" false when these details aren't enough to tell.

Categories:

{category_list}

Answer in JSON with one entry per category, keyed by its name: "reason", one sentence on what the video \
covers and how it fits that category, then "belongs", true or false."""
MAX_WRONG_PER_CATEGORY = 1  # the pass bar, see decisions.md
PROVIDERS = ("ollama", "anthropic", "openai")
OPENROUTER_URL = "https://openrouter.ai/api/v1/decisions"
OPENROUTER_KEY = "YARRTUBE_OPENROUTER_API_KEY"
RADIUS_URL = "https://radius.pi.dev/v1/decision"
RADIUS_KEY = "YARRTUBE_RADIUS_API_KEY"
DECISION_PROVIDERS = ("openrouter", "radius")  # both answer noul / bool probabilities
DECISION_THRESHOLD = 0.5  # belongs when the noul probability is at least this


def auto_num_ctx(categories):
    """The app's Auto context length for `categories` categories with a prompt."""
    needed = -(-AUTO_TOKENS_PER_CATEGORY * categories // AUTO_STEP) * AUTO_STEP
    return min(max(needed, AUTO_MIN_NUM_CTX), MAX_NUM_CTX)


def max_output_for(categories, num_ctx):
    """The app's output cap for a call about `categories` categories."""
    return min(max(OUTPUT_TOKENS_PER_CATEGORY * categories, MIN_OUTPUT), num_ctx)


def load_summaries_eval():
    """The summaries eval, for its summarizer and helpers; -I keeps it off sys.path."""
    spec = importlib.util.spec_from_file_location("summaries_eval", os.path.join(ROOT, "..", "summaries", "eval.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


summaries_eval = load_summaries_eval()
OLLAMA, fill, jsonl, append = (summaries_eval.OLLAMA, summaries_eval.fill, summaries_eval.jsonl, summaries_eval.append)


def sha(text):
    return hashlib.sha1(text.encode()).hexdigest()[:10]


# --- inputs ------------------------------------------------------------------

def load_videos():
    return json.load(open(VIDEOS, encoding="utf-8"))


def save_videos(videos):
    tmp = VIDEOS + ".tmp"
    with open(tmp, "w", encoding="utf-8") as f:
        json.dump(videos, f, ensure_ascii=False, indent=2)
    os.replace(tmp, VIDEOS)


def load_category_prompts(path):
    """category-prompts.md: the user message and schema, then one '## name' per category."""
    text = open(path, encoding="utf-8").read()
    parts = re.split(r"^## (.+)$", text, flags=re.M)
    sections = {name.strip(): re.findall(r"```\w*\n(.*?)\n```", body, re.S) for name, body in zip(parts[1::2], parts[2::2])}
    user, schema = sections.pop("User message draft")
    return {"user": user, "schema": json.loads(schema), "categories": {name: blocks[0] for name, blocks in sections.items()}}


def load_labels(categories, videos):
    """id -> set of categories, or None while the video isn't labeled yet."""
    if not os.path.exists(LABELS):
        sys.exit(f"missing {LABELS}")
    text = open(LABELS, encoding="utf-8").read()
    labels = {}
    for section in re.split(r"^## ", text, flags=re.M)[1:]:
        video = re.search(r"youtu\.be/([\w-]+)", section)
        boxes = re.search(r"^\[[ xX]\] .*$", section, re.M)
        if not video or not boxes:
            sys.exit(f"labels.md: no link or tick boxes under: {section.splitlines()[0]}")
        ticks = {name.strip(): mark != " " for mark, name in re.findall(r"\[([ xX])\] ([^\[\]]+?)(?= · |$)", boxes.group(0))}
        if set(ticks) != set(categories) | {NONE}:
            sys.exit(f"labels.md, {video.group(1)}: boxes don't match the categories")
        chosen = {name for name, ticked in ticks.items() if ticked and name != NONE}
        if ticks[NONE] and chosen:
            sys.exit(f"labels.md, {video.group(1)}: None ticked along with {sorted(chosen)}")
        labels[video.group(1)] = chosen if chosen or ticks[NONE] else None
    ids = {v["id"] for v in videos}
    if ids != set(labels):
        sys.exit(f"labels.md and videos.json differ: {sorted(ids ^ set(labels))}")
    return labels


def check():
    videos = load_videos()
    prompts = load_category_prompts(CATEGORY_PROMPTS)
    labels = load_labels(prompts["categories"], videos)
    pending = [v for v in videos if not v.get("summary")]
    blank = [v for v in videos if labels[v["id"]] is None]
    print(f"{len(videos)} videos, {len(prompts['categories'])} categories: {', '.join(prompts['categories'])}")
    print(f"{len(pending)} videos without a summary (run --summarize)")
    print(f"{len(blank)} videos not labeled yet")
    for v in blank:
        print(f"  {v['id']}  {v['title']}")
    for category in prompts["categories"]:
        print(f"{sum(category in (l or ()) for l in labels.values()):3} labeled {category}")


# --- missing summaries -------------------------------------------------------

def fetch_subtitles(video):
    """YouTube's captions for the video, kept locally (gitignored, see evals/.gitignore)."""
    path = os.path.join(SUBTITLES, f"{video['id']}.srt")
    if os.path.exists(path):
        return path
    os.makedirs(SUBTITLES, exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp:
        subprocess.run(["yt-dlp", "--write-subs", "--write-auto-subs", "--sub-langs", f"{video['language']}.*",
                        "--convert-subs", "srt", "--skip-download", "-o", os.path.join(tmp, "subtitles"),
                        f"https://www.youtube.com/watch?v={video['id']}"], check=True)
        found = sorted(glob.glob(os.path.join(tmp, "*.srt")), key=len)
        if not found:
            sys.exit(f"{video['id']}: yt-dlp wrote no {video['language']} subtitles")
        shutil.move(found[0], path)
    return path


def summarize_missing(model):
    """Writes the summaries prod doesn't have into videos.json, with the prompt in use."""
    videos = load_videos()
    prompt = summaries_eval.load_prompt(summaries_eval.PROMPT_VERSION)
    for video in [v for v in videos if not v.get("summary")]:
        case = {"title": video["title"], "lang": video["language"], "duration_s": video["duration_seconds"],
                "chapters": video["chapters"]}
        lines = summaries_eval.read_srt(fetch_subtitles(video))
        video["summary"], calls = summaries_eval.summarize(model, case, lines, prompt)
        video["summary_by"] = f"{model}, summaries prompt {summaries_eval.PROMPT_VERSION}"
        save_videos(videos)
        print(f"summarized {video['id']} {sum(c['s'] for c in calls):6.0f}s  {video['title'][:60]}", flush=True)


# --- asking the model --------------------------------------------------------

def user_message(template, video, name, category_prompt):
    chapters = "\n".join(f"{summaries_eval.clock(c['start_seconds'])} {c['title']}" for c in video["chapters"])
    return fill(template, title=video["title"], channel=video["channel"], minutes=video["duration_seconds"] // 60,
                chapter_list=chapters or "(none)", summary=video["summary"], name=name, category_prompt=category_prompt)


def batch_user_message(video, categories, no_summary=False):
    """--batch: the video once, then every category asked about, by name."""
    chapters = "\n".join(f"{summaries_eval.clock(c['start_seconds'])} {c['title']}" for c in video["chapters"])
    listed = "\n\n".join(f"### {name}\n{prompt}" for name, prompt in categories.items())
    if no_summary:
        tags = ", ".join((video.get("tags") or [])[:YOUTUBE_TAGS]) or "(none)"
        return fill(BATCH_USER_NO_SUMMARY, title=video["title"], channel=video["channel"],
                    minutes=video["duration_seconds"] // 60, chapter_list=chapters or "(none)",
                    description=(video.get("description") or "")[:PLOT_CHARS],
                    genre=video.get("genre") or "", youtube_tags=tags, category_list=listed)
    return fill(BATCH_USER, title=video["title"], channel=video["channel"], minutes=video["duration_seconds"] // 60,
                chapter_list=chapters or "(none)", summary=video["summary"], category_list=listed)


def video_details(video):
    """The video's title, channel, duration, chapters and summary: the state a decisions call reads."""
    chapters = "\n".join(f"{summaries_eval.clock(c['start_seconds'])} {c['title']}" for c in video["chapters"])
    return (f"Title: {video['title']}\nChannel: {video['channel']}\n"
            f"Duration: {video['duration_seconds'] // 60} minutes\nChapters:\n{chapters or '(none)'}\n"
            f"Summary: {video['summary']}")


def slug(name):
    """A category name as a question key: 1-64 ASCII letters, digits and underscores."""
    return re.sub(r"[^a-z0-9]+", "_", name.lower()).strip("_")


def decision_question(system, name, prompt):
    """A category prompt as a noul question: the description and shared rules
    ask; the Belongs / Does not belong lines are the true / false criteria."""
    description, rest = prompt.split("\nBelongs:", 1)
    belongs, does_not = rest.split("\nDoes not belong:", 1)
    rules = system.split("Rules:", 1)[1].strip()
    return {"type": "noul",
            "instructions": f'Does this YouTube video belong in the category "{name}"?\n\n{description.strip()}\n\nRules:\n{rules}',
            "criteria": {"true": belongs.strip(), "false": does_not.strip()}}


def pi_auth(provider):
    """The pi CLI's login token for `provider` from ~/.pi/agent/auth.json, or None."""
    try:
        return json.load(open(os.path.expanduser("~/.pi/agent/auth.json"), encoding="utf-8"))[provider]["access"]
    except (OSError, ValueError, KeyError, TypeError):
        return None


def openrouter_key():
    """The OpenRouter key: env first, else the pi CLI's own login; never printed."""
    key = os.environ.get(OPENROUTER_KEY) or os.environ.get("OPENROUTER_API_KEY") or pi_auth("openrouter")
    if not key:
        sys.exit(f"--provider openrouter needs {OPENROUTER_KEY} set")
    return key


def radius_key():
    """The Radius token: env first, else the pi CLI's own OAuth login; never printed."""
    key = os.environ.get(RADIUS_KEY) or os.environ.get("RADIUS_API_KEY") or pi_auth("radius")
    if not key:
        sys.exit(f"--provider radius needs {RADIUS_KEY} set")
    return key


def batch_schema(names):
    """--batch: one {reason, belongs} object per category, all required."""
    one = {"type": "object", "properties": {"reason": {"type": "string"}, "belongs": {"type": "boolean"}},
           "required": ["reason", "belongs"]}
    return {"type": "object", "properties": {name: one for name in names}, "required": list(names)}


def verdict_of(answer):
    if not isinstance(answer, dict) or not isinstance(answer.get("belongs"), bool):
        return None
    return {"belongs": answer["belongs"], "reason": str(answer.get("reason", ""))}


def json_object(text):
    try:
        return json.loads(text[text.index("{"):text.rindex("}") + 1])
    except ValueError:
        return None


def parse_verdict(text):
    """The model's verdict, or None when the answer isn't the agreed JSON."""
    return verdict_of(json_object(text))


def parse_batch(text, names):
    """--batch: category -> verdict, or None when the answer isn't usable for it."""
    answer = json_object(text)
    answer = answer if isinstance(answer, dict) else {}
    return {name: verdict_of(answer.get(name)) for name in names}


def chat(meta, schema, system, user, max_output):
    """One call: (stats, answer text) or (stats with `error`, None). A server
    that can't be reached stops the run, so resuming retries those calls."""
    if meta.get("provider") == "anthropic":
        text, row = summaries_eval.anthropic_chat(meta["model"], system, user, schema, meta["effort"], max_output, 1800)
        return row, text
    if meta.get("provider") == "openai":
        text, row = summaries_eval.openai_chat(meta["model"], system, user, schema, max_output, 1800)
        return row, text
    body = {"model": meta["model"], "stream": False, "truncate": False, "shift": False, "think": meta["think"],
            "format": schema, "options": {"num_ctx": meta["num_ctx"], "temperature": meta["temperature"],
                                          "num_predict": max_output},
            "messages": [{"role": "system", "content": system}, {"role": "user", "content": user}]}
    request = urllib.request.Request(f"{OLLAMA}/api/chat", json.dumps(body).encode(), {"Content-Type": "application/json"})
    started = time.time()
    try:
        reply = json.load(urllib.request.urlopen(request, timeout=1800))
    except urllib.error.HTTPError as e:
        if e.code != 400:
            raise
        return {"error": e.read().decode(errors="replace")[:300], "s": round(time.time() - started, 1)}, None
    except (TimeoutError, socket.timeout):
        return {"error": "timed out", "s": round(time.time() - started, 1)}, None
    except urllib.error.URLError as e:
        sys.exit(f"can't reach Ollama at {OLLAMA}: {e.reason}. Nothing lost: resume with --run.")
    row = {"s": round(time.time() - started, 1), "in": reply.get("prompt_eval_count"), "out": reply.get("eval_count")}
    text = reply["message"]["content"].split("</think>")[-1].strip()  # qwen3 thinks even when told not to
    if reply.get("done_reason") == "length":
        return {**row, "error": f"hit the {max_output}-token output limit"}, None
    return row, text


def ask(meta, schema, system, user):
    """One call about one category; an answer the app couldn't use is a row with `error`."""
    row, text = chat(meta, schema, system, user, meta["max_output"])
    if text is None:
        return row
    verdict = parse_verdict(text)
    return {**row, **verdict} if verdict else {**row, "error": f"unusable answer: {text[:300]}"}


def parse_decision(reply, name):
    """One category's noul answer as a probability, or None when it wasn't answered."""
    answer = (reply.get("answers") or {}).get(slug(name))
    if isinstance(answer, dict) and answer.get("type") == "noul" and isinstance(answer.get("noul"), (int, float)):
        return float(answer["noul"])
    return None


def decisions_call(meta, system, video, categories):
    """One decision request per video, to the run's provider adapter."""
    if provider(meta) == "radius":
        return radius_call(meta, system, video, categories)
    return openrouter_call(meta, system, video, categories)


def radius_call(meta, system, video, categories):
    """Radius's decision endpoint: state is an object, questions take type `bool`
    with required criteria, and each answer is its probability of true."""
    questions = {slug(name): decision_question(system, name, prompt) for name, prompt in categories.items()}
    state = {"title": video["title"], "channel": video["channel"],
             "duration_minutes": video["duration_seconds"] // 60,
             "chapters": [f"{summaries_eval.clock(c['start_seconds'])} {c['title']}" for c in video["chapters"]],
             "summary": video["summary"]}
    body = {"model": meta["model"], "context": {"state": state,
            "questions": {key: {"type": "bool", "instructions": q["instructions"], "criteria": q["criteria"]}
                          for key, q in questions.items()}}}
    request = urllib.request.Request(RADIUS_URL, json.dumps(body).encode(), {
        "Authorization": f"Bearer {radius_key()}", "Content-Type": "application/json"})
    started = time.time()
    stats = {"call": f"{video['id']}@{started:.3f}"}
    try:
        reply = json.load(urllib.request.urlopen(request, timeout=1800))
        stats["s"] = round(time.time() - started, 1)
    except urllib.error.HTTPError as e:
        raw = e.read().decode(errors="replace")
        try:
            error = json.loads(raw)["error"]
            message = error.get("message", raw) if isinstance(error, dict) else error
        except (ValueError, KeyError, TypeError):
            message = raw[:300]
        stop = "Nothing lost: resume with --run."
        if e.code == 401:
            sys.exit(f"Radius rejected {RADIUS_KEY} (401: {message}). {stop}")
        if e.code == 404:
            sys.exit(f"Radius has no decision model {meta['model']} ({message}). {stop}")
        if e.code == 400:
            return {name: {**stats, "s": round(time.time() - started, 1), "error": str(message)[:300]}
                    for name in categories}
        raise  # 429, 5xx: as the OpenRouter path does
    except (TimeoutError, socket.timeout):
        return {name: {**stats, "s": round(time.time() - started, 1), "error": "timed out"} for name in categories}
    except urllib.error.URLError as e:
        sys.exit(f"can't reach Radius at {RADIUS_URL}: {e.reason}. Nothing lost: resume with --run.")
    usage = reply.get("usage") or {}
    cost = usage.get("cost") or {}
    stats = {**stats, "in": usage.get("input"), "out": usage.get("output"),
             "cost": cost.get("total") if isinstance(cost, dict) else cost}
    rows = {}
    for name in categories:
        answer = (reply.get("answers") or {}).get(slug(name))
        p = float(answer["probability"]) if isinstance(answer, dict) and answer.get("type") == "bool" \
            and isinstance(answer.get("probability"), (int, float)) else None
        rows[name] = ({**stats, "p": p, "belongs": p >= meta["threshold"]} if p is not None else
                      {**stats, "error": f"no bool answer: {answer!r}"})
    return rows


def openrouter_call(meta, system, video, categories, retries=3):
    """The Decisions API: one request per video, one noul question per category;
    one row per category carrying the call's stats, cost and probability."""
    body = {"model": meta["model"], "state": video_details(video),
            "questions": {slug(name): decision_question(system, name, prompt) for name, prompt in categories.items()}}
    request = urllib.request.Request(OPENROUTER_URL, json.dumps(body).encode(), {
        "Authorization": f"Bearer {openrouter_key()}", "Content-Type": "application/json"})
    started = time.time()
    stats = {"call": f"{video['id']}@{started:.3f}"}
    try:
        reply = json.load(urllib.request.urlopen(request, timeout=1800))
        stats["s"] = round(time.time() - started, 1)
    except urllib.error.HTTPError as e:
        raw = e.read().decode(errors="replace")
        try:
            message = json.loads(raw)["error"]["message"]
        except (ValueError, KeyError, TypeError):
            message = raw[:300]
        stop = "Nothing lost: resume with --run."
        if e.code in (401, 403):
            sys.exit(f"OpenRouter rejected {OPENROUTER_KEY} ({e.code}: {message}). {stop}")
        if e.code in (402, 404):
            sys.exit(f"OpenRouter: {message} ({e.code}). {stop}")
        if e.code == 400:
            return {name: {**stats, "s": round(time.time() - started, 1), "error": message[:300]} for name in categories}
        if e.code == 429 and retries:  # per-minute provider limits: wait and retry
            time.sleep(20)
            return openrouter_call(meta, system, video, categories, retries - 1)
        raise  # 429 out of retries, 5xx: as the Ollama path does
    except (TimeoutError, socket.timeout):
        return {name: {**stats, "s": round(time.time() - started, 1), "error": "timed out"} for name in categories}
    except urllib.error.URLError as e:
        sys.exit(f"can't reach OpenRouter at {OPENROUTER_URL}: {e.reason}. Nothing lost: resume with --run.")
    usage = reply.get("usage") or {}
    stats = {**stats, "in": usage.get("input_tokens"), "out": usage.get("output_tokens"),
             "cost": usage.get("cost"), "resolved": reply.get("model")}
    rows = {}
    for name in categories:
        p = parse_decision(reply, name)
        rows[name] = ({**stats, "p": p, "belongs": p >= meta["threshold"]} if p is not None else
                      {**stats, "error": f"no noul answer: {(reply.get('answers') or {}).get(slug(name))!r}"})
    return rows


def ask_batch(meta, system, video, categories):
    """--batch: one call about every category in `categories`; one row per
    category, each carrying the whole call's stats and its id."""
    max_output = meta["max_output"] or max_output_for(len(categories), meta["num_ctx"])
    row, text = chat(meta, batch_schema(list(categories)), system,
                     batch_user_message(video, categories, meta.get("no_summary")), max_output)
    row = {**row, "call": f"{video['id']}@{time.time():.3f}"}
    if text is None:
        return {name: row for name in categories}
    verdicts = parse_batch(text, categories)
    return {name: {**row, **verdict} if verdict else {**row, "error": f"unusable answer: {text[:300]}"}
            for name, verdict in verdicts.items()}


def fall_back(meta, system, video, pending, rows):
    """--batch, as the app does: when a call about several categories left
    some without an answer, each of them asked alone. Their rows, marked
    `fallback` and carrying the failed call's stats as `batch_call`."""
    failed = [name for name, row in rows.items() if "error" in row]
    if len(pending) < 2 or not failed:
        return {}
    fallen = {}
    for name in failed:
        row = ask_batch(meta, system, video, {name: pending[name]})[name]
        batch_call = {k: rows[name][k] for k in ("call", "s", "in", "out", "error") if k in rows[name]}
        fallen[name] = {**row, "fallback": True, "batch_call": batch_call}
        print(f"{row['s']:6.1f}s {row.get('out') or 0:6} tok  alone: {name}"
              + (f" ({row['error']})" if "error" in row else ""), flush=True)
    return fallen


def run_decisions(out, meta, system, prompts, videos, limit, reused):
    """--provider openrouter: one Decisions call per video about every pending category."""
    path = os.path.join(out, "verdicts.jsonl")
    done = {(r["video"], r["category"]) for r in jsonl(path)}
    calls = 0
    for video in videos:
        if not video.get("summary"):
            continue
        pending = {name: p for name, p in prompts["categories"].items() if (video["id"], name) not in done}
        if not pending:
            continue
        for name in list(pending):
            key = (video["id"], name, sha(pending[name]))
            if key in reused:
                append(path, reused[key])
                del pending[name]
        if not pending:
            continue
        if limit is not None and calls >= limit:
            return
        rows = decisions_call(meta, system, video, pending)
        first = next(iter(rows.values()))
        print(f"{first['s']:6.1f}s {first.get('in') or 0:6} tok  {video['title'][:50]}", flush=True)
        for name, row in rows.items():
            append(path, {"video": video["id"], "category": name, "prompt_sha": sha(pending[name]), **row})
        calls += 1
        print("         " + " ".join(
            f"{name}={r['p']:.2f}" if "p" in r else f"{name}=ERR" for name, r in rows.items()), flush=True)


def reusable_rows(run_id, meta):
    """The answers of an earlier run with the same settings, keyed for this one."""
    source = os.path.join(ROOT, "results", run_id)
    if not os.path.exists(os.path.join(source, "run.json")):
        sys.exit(f"--reuse: no run {run_id}")
    settings = json.load(open(os.path.join(source, "run.json")))
    keys = ["model", "think", "temperature", "num_ctx", "max_output", "system_sha", "batch", "fallback"]
    keys += ["effort"] if meta.get("provider") == "anthropic" else []  # effort means nothing to Ollama
    keys += ["threshold"] if provider(meta) in DECISION_PROVIDERS else []
    if any(settings.get(k) != meta.get(k) for k in keys) or provider(settings) != provider(meta):
        sys.exit(f"--reuse: {run_id} has other settings")
    if settings.get("no_summary", False) != meta.get("no_summary", False):  # runs from before the flag have it off
        sys.exit(f"--reuse: {run_id} has other settings")
    return {(r["video"], r["category"], r["prompt_sha"]): r for r in jsonl(os.path.join(source, "verdicts.jsonl"))
            if "error" not in r}


def provider(meta):
    return meta.get("provider", "ollama")  # runs from before --provider ran on Ollama


def run_calls(out, meta, prompts, videos, limit, reuse):
    system = open(system_path(meta["prompt_version"]), encoding="utf-8").read().strip()
    path = os.path.join(out, "verdicts.jsonl")
    done = {(r["video"], r["category"]) for r in jsonl(path)}
    reused = reusable_rows(reuse, meta) if reuse else {}
    calls = 0
    if provider(meta) in DECISION_PROVIDERS:
        return run_decisions(out, meta, system, prompts, videos, limit, reused)
    for video in videos:
        if not video.get("summary") and not meta.get("no_summary"):
            continue
        if meta.get("batch"):
            pending = {name: p for name, p in prompts["categories"].items() if (video["id"], name) not in done}
            if not pending:
                continue
            if limit is not None and calls >= limit:
                return
            rows = ask_batch(meta, system, video, pending)
            first = next(iter(rows.values()))
            print(f"{first['s']:6.1f}s {first.get('out') or 0:6} tok  {video['title'][:50]}", flush=True)
            rows = {**rows, **fall_back(meta, system, video, pending, rows)}
            for name, row in rows.items():
                append(path, {"video": video["id"], "category": name, "prompt_sha": sha(pending[name]), **row})
            calls += 1
            answers = " ".join(f"{name}={'ERR' if 'error' in r else 'yes' if r['belongs'] else 'no'}"
                               + ("*" if r.get("fallback") else "") for name, r in rows.items())
            print(f"         {answers}", flush=True)
            continue
        for name, category_prompt in prompts["categories"].items():
            if (video["id"], name) in done:
                continue
            key = (video["id"], name, sha(category_prompt))
            if key in reused:
                append(path, reused[key])
                continue
            if limit is not None and calls >= limit:
                return
            row = ask(meta, prompts["schema"], system, user_message(prompts["user"], video, name, category_prompt))
            append(path, {"video": video["id"], "category": name, "prompt_sha": key[2], **row})
            calls += 1
            answer = "ERROR" if "error" in row else "yes" if row["belongs"] else "no"
            print(f"{row['s']:6.1f}s {answer:5} {name:26} {video['title'][:50]}", flush=True)


def system_path(version):
    return os.path.join(REPO, "prompts", "categorization", f"{version}.md")


# --- report ------------------------------------------------------------------

def percent(part, whole):
    return f"{part}/{whole}" if whole else "-"


def render(run_id, meta, prompts, videos, labels, rows):
    by_id = {v["id"]: v for v in videos}
    categories = list(prompts["categories"])
    labeled = {i for i, l in labels.items() if l is not None}
    if provider(meta) in DECISION_PROVIDERS:
        resolved = sorted({r["resolved"] for r in rows if r.get("resolved")})
        backend = "OpenRouter Decisions" if provider(meta) == "openrouter" else "Radius decision models"
        model = (f"model `{meta['model']}` on {backend}"
                 + (f" (served as `{resolved[0]}`)" if resolved else "")
                 + f", probability per category, belongs at >= {meta['threshold']}")
        settings = f"{model}, prompt {meta['prompt_version']}, one call per video, one question per category"
    else:
        model = (f"model `{meta['model']}` on Anthropic, effort {meta['effort']}, adaptive thinking"
                 if provider(meta) == "anthropic" else
                 f"model `{meta['model']}` on an OpenAI-compatible server"
                 if provider(meta) == "openai" else
                 f"model `{meta['model']}` on Ollama, thinking {'on' if meta['think'] else 'off'}, "
                 f"temperature {meta['temperature']}, num_ctx {meta['num_ctx']}")
        settings = (f"{model}, prompt {meta['prompt_version']}, "
                    f"max output {meta['max_output'] or 'scaled to the categories asked'}, "
                    + ("one call per video (--batch)" if meta.get("batch") else "one call per video + category")
                    + (", each category left without an answer asked alone" if meta.get("fallback") else "")
                    + (", no summary (title, chapters and the no-summary note)" if meta.get("no_summary") else ""))
    out = [f"# Categorization eval: {run_id}", "", settings, ""]
    total = len(videos) * len(categories)
    out += [f"{len(rows)} of {total} calls done."]
    skipped = [v for v in videos if not v.get("summary")] if not meta.get("no_summary") else []
    if skipped:
        out += [f"{len(skipped)} videos have no summary and weren't asked about: run `--summarize`."]
    if not labeled:
        out += ["", "**labels.md is empty: nothing is scored yet.**"]
    elif len(labeled) < len(videos):
        out += [f"Scored on the {len(labeled)} labeled videos of {len(videos)}."]
    out += ["", "| category | labeled | found | missed | wrong | precision | recall | errors | pass |",
            "|---|---|---|---|---|---|---|---|---|"]
    wrong, missed, errors = [], [], []
    for category in categories:
        found = miss = bad = 0
        answered = [r for r in rows if r["category"] == category]
        failed = [r for r in answered if "error" in r]
        for r in answered:
            if "error" in r:
                errors.append(r)
                continue
            if r["video"] not in labeled:
                continue
            expected = category in labels[r["video"]]
            yes = said_yes(r, meta)
            found += expected and yes
            if yes and not expected:
                bad += 1
                wrong.append(r)
            if expected and not yes:
                miss += 1
                missed.append(r)
        positives = sum(category in (labels[r["video"]] or ()) for r in answered)
        passed = "yes" if bad <= MAX_WRONG_PER_CATEGORY and not failed else "no"
        out.append(f"| {category} | {positives} | {found} | {miss} | {bad} | {percent(found, found + bad)} | "
                   f"{percent(found, found + miss)} | {len(failed)} | {passed} |")

    def line(r):
        video = by_id[r["video"]]
        detail = r.get("reason") or r.get("error") or (f"p={r['p']:.2f}" if "p" in r else "")
        return f"- **{r['category']}** · {video['title']} ({video['channel']}, {video['selection']}): {detail}"

    if labeled:
        out += ["", "## Wrong: said yes, labeled no", ""] + [line(r) for r in wrong]
        out += ["", "## Missed: said no, labeled yes", ""] + [line(r) for r in missed]
    if errors:
        out += ["", "## Errors: no usable answer", ""] + [line(r) for r in errors]
    out += fallbacks(rows)
    out += thresholds(meta, prompts, labels, rows)
    out += speed(meta, rows, len(categories))
    out += ["", "## Tokens", "", usage_line(meta, rows)]
    return "\n".join(out) + "\n"


def said_yes(r, meta):
    """The row's answer under the run's threshold: decisions rows derive it from `p`."""
    return r["p"] >= meta["threshold"] if "p" in r else r["belongs"]


def thresholds(meta, prompts, labels, rows):
    """Decisions rows only: wrong and missed at each probability threshold, and the best one."""
    if not any("p" in r for r in rows):
        return []
    categories = list(prompts["categories"])
    labeled = {i for i, l in labels.items() if l is not None}
    candidates = [round(0.05 * i, 2) for i in range(1, 20)]  # 0.05 .. 0.95
    table, best = [], None
    for t in candidates:
        wrong = missed = passes = 0
        for category in categories:
            bad = miss = 0
            failed = any(r["category"] == category and "error" in r for r in rows)
            for r in rows:
                if r["category"] != category or "p" not in r or r["video"] not in labeled:
                    continue
                expected = category in labels[r["video"]]
                yes = r["p"] >= t
                bad += yes and not expected
                miss += expected and not yes
            wrong += bad
            missed += miss
            passes += bad <= MAX_WRONG_PER_CATEGORY and not failed
        table.append(f"| {t:.2f} | {wrong} | {missed} | {passes} / {len(categories)} |")
        # most categories passing, then fewest wrong + missed, then fewest missed, then closest to 0.5
        score = (passes, -(wrong + missed), -missed, -wrong, -abs(t - DECISION_THRESHOLD))
        if best is None or score > best[0]:
            best = (score, t, wrong, missed, passes)
    _, bt, bw, bm, bp = best
    return ["", "## Thresholds", "",
            f"At {meta['threshold']:.2f}: the scores above. Best by categories passing, then fewest wrong + missed: "
            f"**{bt:.2f}** ({bw} wrong, {bm} missed, {bp} of {len(categories)} categories pass).",
            "", "| threshold | wrong | missed | categories passing |", "|---|---|---|---|"] + table


def usage_line(meta, rows):
    """One line on the run's tokens and cost; Decisions models report the exact charge."""
    calls = list(distinct_calls(rows).values())
    if provider(meta) in DECISION_PROVIDERS:
        return (f"{meta['model']}: {len(calls)} calls, {sum(c.get('in') or 0 for c in calls):,} input + "
                f"{sum(c.get('out') or 0 for c in calls):,} output tokens, "
                f"${sum(c.get('cost') or 0 for c in calls):.4f} charged")
    return summaries_eval.usage_line(meta["model"], calls)


def fallbacks(rows):
    """--batch: the videos whose call fell back, and what that cost."""
    fallen = [r for r in rows if r.get("fallback")]
    if not fallen:
        return []
    failed_calls = {(r["video"], r["batch_call"]["call"]): r["batch_call"] for r in fallen}
    videos = sorted({r["video"] for r in fallen})
    return ["", "## Fallbacks", "",
            f"{len(videos)} video{'' if len(videos) == 1 else 's'} fell back: {len(fallen)} calls about one category, "
            f"{sum(r.get('out') or 0 for r in fallen)} output tokens, after "
            f"{sum(c.get('out') or 0 for c in failed_calls.values())} output tokens spent on the calls that failed "
            f"({', '.join(sorted({c.get('error', '') for c in failed_calls.values()}))})."]


def distinct_calls(rows):
    """(video, call) -> stats, each model call once: a --batch call's rows share its stats."""
    calls = {}
    for r in rows:
        calls[(r["video"], r.get("call") or r["category"])] = r
        if "batch_call" in r:  # the call that fell back, counted once
            calls[(r["video"], r["batch_call"]["call"])] = r["batch_call"]
    return calls


def speed(meta, rows, categories):
    """Time and output tokens per video, comparable between --batch and not.
    Output tokens don't depend on the hardware: they are what to compare
    across machines (time = tokens / the machine's tokens per second)."""
    calls = distinct_calls(rows)
    per_video = {}
    for (video, _), r in calls.items():
        seconds, tokens = per_video.get(video, (0.0, 0))
        per_video[video] = (seconds + r.get("s", 0), tokens + (r.get("out") or 0))
    complete = [v for v in per_video if sum(r["video"] == v for r in rows) == categories]
    if not complete:
        return []
    seconds = sum(per_video[v][0] for v in complete) / len(complete)
    tokens = sum(per_video[v][1] for v in complete) / len(complete)
    out_tokens = sum(per_video[v][1] for v in complete)
    out_seconds = sum(per_video[v][0] for v in complete)
    rate = out_tokens / out_seconds if out_seconds else 0
    return ["", "## Speed", "",
            f"On the {len(complete)} videos asked about every category: {seconds:.1f}s and {tokens:.0f} output tokens "
            f"per video on average ({rate:.1f} tokens/s here, input included), {len(calls)} calls in all."] + (
        [f"At 11 tokens/s (the MacBook Air with thinking) that is about {tokens / 11 / 60:.1f} min per video."]
        if provider(meta) == "ollama" else [])


# --- run ---------------------------------------------------------------------

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--check", action="store_true", help="validate the inputs, show labeling progress and exit")
    ap.add_argument("--summarize", action="store_true", help="generate the missing summaries and exit (needs yt-dlp)")
    ap.add_argument("--model", help="model to evaluate, for a new run")
    ap.add_argument("--think", action="store_true", help="request thinking, for a new run")
    ap.add_argument("--batch", action="store_true", help="one call per video about every category, for a new run")
    ap.add_argument("--prompt", help=f"prompts/categorization/<version>.md, for a new run "
                                     f"(default {PROMPT_VERSION}, {BATCH_PROMPT_VERSION} with --batch)")
    ap.add_argument("--num-ctx", type=int, help=f"context length, for a new run (default {NUM_CTX}; "
                                                "with --batch, the app's Auto for the categories)")
    ap.add_argument("--max-output", type=int, help=f"output token cap, for a new run (default {MAX_OUTPUT}; "
                                                   "with --batch, scaled to the categories in each call)")
    ap.add_argument("--temperature", type=float, default=TEMPERATURE, help="for a new run (Ollama only)")
    ap.add_argument("--provider", choices=PROVIDERS + DECISION_PROVIDERS,
                    help="who runs the model, for a new run (default ollama); openrouter and radius use decision models")
    ap.add_argument("--no-summary", action="store_true",
                    help="ask about videos without a summary as the app does for a video with no subtitles, "
                         "with --batch: description, genre, YouTube tags and the no-summary note instead of the summary")
    ap.add_argument("--effort", choices=summaries_eval.EFFORTS,
                    help="output_config.effort with --provider anthropic, for a new run (default medium)")
    ap.add_argument("--threshold", type=float,
                    help=f"probability at or above which belongs, with --provider openrouter or radius (default {DECISION_THRESHOLD})")
    ap.add_argument("--run", help="existing run id to resume / re-score")
    ap.add_argument("--reuse", help="run id whose answers are copied when settings and category prompt match")
    ap.add_argument("--limit", type=int, help="stop after this many model calls")
    a = ap.parse_args()
    if a.check:
        return check()
    if a.summarize:
        return summarize_missing(a.model or SUMMARY_MODEL)
    if not a.run and not a.model:
        sys.exit("give --model for a new run, or --run to resume one")
    if a.no_summary and not a.batch:
        sys.exit("--no-summary needs --batch: only the batch user message has the no-summary shape")

    a.prompt = a.prompt or (BATCH_PROMPT_VERSION if a.batch else PROMPT_VERSION)
    categories = len(load_category_prompts(CATEGORY_PROMPTS)["categories"])
    a.num_ctx = a.num_ctx or (auto_num_ctx(categories) if a.batch else NUM_CTX)
    a.max_output = a.max_output or (None if a.batch else MAX_OUTPUT)
    if a.max_output and a.max_output > a.num_ctx:
        sys.exit("--max-output can't be over --num-ctx")
    anthropic = a.provider == "anthropic"
    decisions = a.provider in DECISION_PROVIDERS
    if anthropic and (a.think or a.temperature != TEMPERATURE):
        sys.exit("--think and --temperature are Ollama only: Anthropic uses adaptive thinking and its own sampling")
    if a.provider == "openai" and (a.think or a.temperature != TEMPERATURE):
        sys.exit("--think and --temperature are Ollama only: the OpenAI-compatible call sends neither")
    if decisions and (a.think or a.temperature != TEMPERATURE or a.batch):
        sys.exit("--think, --temperature and --batch don't apply to decision models: they take no sampling and one request per video")
    if a.threshold is not None and a.provider and not decisions:
        sys.exit("--threshold is for --provider openrouter or radius")
    think = (f"effort-{a.effort or 'medium'}" if anthropic else
             "openai" if a.provider == "openai" else
             "think-on" if a.think else "think-off")
    if decisions:
        think = "decisions"
    run_id = a.run or (datetime.datetime.now().strftime("%Y-%m-%d_%H%M") +
                       f"_prompt-{a.prompt}_{a.model.replace(':', '-').replace('/', '-')}_{think}" + ("_batch" if a.batch else "")
                       + ("_no-summary" if a.no_summary else ""))
    out = os.path.join(ROOT, "results", run_id)
    meta_path = os.path.join(out, "run.json")
    snapshot = os.path.join(out, "category-prompts.md")
    if not os.path.exists(meta_path):  # a run keeps the category prompts it started with
        if a.run:
            sys.exit(f"no run {a.run}")
        if not os.path.exists(system_path(a.prompt)):
            sys.exit(f"no prompt {system_path(a.prompt)}")
        os.makedirs(out)
        shutil.copy(CATEGORY_PROMPTS, snapshot)
        system = open(system_path(a.prompt), encoding="utf-8").read().strip()
        json.dump({"model": a.model, "think": a.think, "prompt_version": a.prompt, "system_sha": sha(system),
                   "num_ctx": a.num_ctx, "temperature": None if anthropic else a.temperature,
                   "max_output": a.max_output, "batch": a.batch, "fallback": a.batch,
                   "provider": a.provider or "ollama", "effort": a.effort or "medium",
                   "no_summary": a.no_summary,
                   "threshold": (a.threshold if a.threshold is not None else DECISION_THRESHOLD) if decisions else None},
                  open(meta_path, "w"), indent=2)
    meta = json.load(open(meta_path))
    meta["provider"] = provider(meta)
    for flag in ("provider", "effort"):  # a resumed run keeps its own
        if a.run and getattr(a, flag) and getattr(a, flag) != meta.get(flag):
            sys.exit(f"run {run_id} uses {flag} {meta.get(flag)}, not {getattr(a, flag)}")
    if a.run and a.no_summary and not meta.get("no_summary"):  # a resumed run keeps its own mode, like provider
        sys.exit(f"run {run_id} asks with the summary, not with --no-summary")
    if meta["provider"] == "anthropic":
        summaries_eval.anthropic_key()
    if meta["provider"] == "openrouter":
        openrouter_key()
    if meta["provider"] == "radius":
        radius_key()
    if meta["provider"] in DECISION_PROVIDERS and a.threshold is not None and a.threshold != meta["threshold"]:
        meta["threshold"] = a.threshold  # re-score at a new threshold, no calls
        json.dump(meta, open(meta_path, "w"), indent=2)
    prompts = load_category_prompts(snapshot)
    videos = load_videos()
    labels = load_labels(prompts["categories"], videos)

    run_calls(out, meta, prompts, videos, a.limit, a.reuse)

    report = render(run_id, meta, prompts, videos, labels, jsonl(os.path.join(out, "verdicts.jsonl")))
    open(os.path.join(out, "report.md"), "w", encoding="utf-8").write(report)
    print("\n" + report + f"\nResults in {out}")


if __name__ == "__main__":
    main()
