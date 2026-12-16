use super::CategorizationCall;
use crate::domain::category::Category;
use crate::domain::decision_engine::{
    DecisionCriteria, DecisionQuestion, DecisionRequest, DecisionState,
};
use crate::domain::llm_server::{LlmChat, MIN_CHAT_TIMEOUT};
use crate::domain::preferences::ContextLength;
use crate::domain::video::{Video, VideoChapter};
use crate::domain::video_metadata::VideoMetadata;
use crate::domain::video_summary::SummaryText;
use crate::domain::video_tags::tagging_question::{DESCRIPTION_CHARS, YOUTUBE_TAGS};
use std::collections::BTreeSet;
use std::time::Duration;

/// Room for one category's thinking and answer: about the 12,288 measured for 9
/// in `evals/categories`.
pub const OUTPUT_TOKENS_PER_CATEGORY: u32 = 1365;
/// The least a call gets, whatever it asks: stops runaway thinking loops
/// without cutting a single category short.
pub const MIN_OUTPUT_TOKENS: u32 = 3072;

/// The slowest a server is expected to write, thinking included: a call
/// gets as long as its output cap takes at this rate (the MacBook Air does
/// about 11).
const SLOWEST_TOKENS_PER_SECOND: u32 = 5;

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

impl CategorizationSubject {
    /// The video lines a decision request carries as its state.
    pub fn state_text(&self) -> String {
        match self {
            Self::Summary(summary) => format!("Summary: {}", summary.as_str()),
            Self::Details(details) => format!(
                "Description: {}\nGenre: {}\nYouTube tags: {}\n\
                 No summary: this video has no subtitles, so there is no summary. Answer \
                 \"belongs\" false when these details aren't enough to tell.",
                details.description,
                details.genre,
                match details.tags.is_empty() {
                    true => "(none)".to_string(),
                    false => details.tags.join(", "),
                },
            ),
        }
    }
}

impl VideoDetails {
    /// The metadata's stored description (at most 500 characters), genre
    /// and first 15 YouTube tags; `None` when it has neither a description
    /// nor YouTube tags — genre alone doesn't count.
    pub fn of(metadata: Option<&VideoMetadata>) -> Option<Self> {
        let metadata = metadata?;
        let description: String = metadata.plot.chars().take(DESCRIPTION_CHARS).collect();
        let tags: Vec<String> = metadata.tags.iter().take(YOUTUBE_TAGS).cloned().collect();
        if description.is_empty() && tags.is_empty() {
            return None;
        }
        Some(Self {
            description,
            genre: metadata.genre.clone().unwrap_or_default(),
            tags,
        })
    }
}

/// What the model is asked about a video and some categories, in one call
/// — see the `video-categorization` capability.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorizationQuestion {
    title: String,
    source_name: String,
    minutes: i64,
    chapters: Vec<VideoChapter>,
    subject: CategorizationSubject,
    categories: Vec<Category>,
}

impl CategorizationQuestion {
    pub fn new(
        video: &Video,
        source_name: &str,
        subject: &CategorizationSubject,
        categories: &[Category],
    ) -> Self {
        Self {
            title: video.title.clone(),
            source_name: source_name.to_string(),
            minutes: video.download.duration_seconds().unwrap_or(0) / 60,
            chapters: video.chapters.found.clone().unwrap_or_default(),
            subject: subject.clone(),
            categories: categories.to_vec(),
        }
    }

    /// The video's details, every category and what to answer.
    pub fn user_message(&self) -> String {
        format!(
            "Title: {}\nChannel: {}\nDuration: {} minutes\nChapters:\n{}\n{}\n\n\
             Categories:\n\n{}\n\n\
             Answer in JSON with one entry per category, keyed by its name: \"reason\", one \
             sentence on what the video covers and how it fits that category, then \"belongs\", \
             true or false.",
            self.title,
            self.source_name,
            self.minutes,
            self.chapter_list(),
            self.subject.state_text(),
            self.category_list(),
        )
    }

    /// The request for this question as `call` sends it, deterministic and
    /// bound to the answer's schema.
    pub fn chat(&self, call: &CategorizationCall, thinking: bool) -> LlmChat {
        LlmChat {
            model: call.model.clone(),
            system: call.prompt.as_str().to_string(),
            user: self.user_message(),
            context_length: call.context_length.value(),
            temperature: call.temperature,
            thinking,
            effort: call.effort,
            max_output_tokens: self.max_output_tokens(call.context_length),
            format: Some(self.answer_schema()),
            timeout: self.timeout(call.context_length),
        }
    }

    /// 1,365 per category, at least 3,072, at most `context_length`.
    pub fn max_output_tokens(&self, context_length: ContextLength) -> u32 {
        let asked = u32::try_from(self.categories.len()).unwrap_or(u32::MAX);
        OUTPUT_TOKENS_PER_CATEGORY
            .saturating_mul(asked)
            .max(MIN_OUTPUT_TOKENS)
            .min(context_length.value())
    }

    /// The output cap at 5 tokens a second, at least 30 minutes.
    pub fn timeout(&self, context_length: ContextLength) -> Duration {
        let at_slowest = self.max_output_tokens(context_length) / SLOWEST_TOKENS_PER_SECOND;
        Duration::from_secs(at_slowest.into()).max(MIN_CHAT_TIMEOUT)
    }

    /// Each category with its usable answer, if any: the entry under its
    /// name in the JSON object after the last `</think>`.
    pub fn answers(&self, content: &str) -> Vec<(&Category, Option<CategorizationAnswer>)> {
        self.categories
            .iter()
            .map(|category| {
                let answer = CategorizationAnswer::parse(content, category.name.as_str());
                (category, answer)
            })
            .collect()
    }

    /// State plus one `noul` question per category: rules from `call.prompt`
    /// (after a standalone `Rules:` line, else the whole prompt) + description
    /// in `instructions`, `Belongs:` / `Does not belong:` lines in `criteria`.
    pub fn decision_request(&self, call: &CategorizationCall) -> DecisionRequest {
        let prompt = call.prompt.as_str();
        let (rules, has_rules_heading) =
            rules_section(prompt).map_or_else(|| (prompt.trim(), false), |rules| (rules, true));
        let mut used_keys: BTreeSet<String> = BTreeSet::new();
        let questions = self
            .categories
            .iter()
            .map(|category| {
                let key = unique_key(&slug(category.name.as_str()), &mut used_keys);
                let question = decision_question(
                    category.name.as_str(),
                    category
                        .ai_prompt
                        .as_ref()
                        .map_or("", |prompt| prompt.as_str()),
                    rules,
                    has_rules_heading,
                );
                DecisionQuestion { key, ..question }
            })
            .collect();
        DecisionRequest {
            model: call.model.clone(),
            state: DecisionState {
                title: self.title.clone(),
                channel: self.source_name.clone(),
                minutes: self.minutes,
                chapters: self.chapters.clone(),
                subject: self.subject.clone(),
            },
            questions,
        }
    }

    /// The answer's JSON schema, sent as Ollama's `format`: a
    /// `CategorizationAnswer` under each category's name, all required.
    fn answer_schema(&self) -> serde_json::Value {
        let entry = serde_json::json!({
            "type": "object",
            "properties": {
                "reason": {"type": "string"},
                "belongs": {"type": "boolean"},
            },
            "required": ["reason", "belongs"],
        });
        let names = self
            .categories
            .iter()
            .map(|category| category.name.as_str())
            .collect::<Vec<_>>();
        serde_json::json!({
            "type": "object",
            "properties": names
                .iter()
                .map(|name| (name.to_string(), entry.clone()))
                .collect::<serde_json::Map<_, _>>(),
            "required": names,
        })
    }

    /// Each category as `### <name>` then its AI prompt.
    fn category_list(&self) -> String {
        self.categories
            .iter()
            .map(|category| {
                format!(
                    "### {}\n{}",
                    category.name.as_str(),
                    category
                        .ai_prompt
                        .as_ref()
                        .map_or("", |prompt| prompt.as_str())
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n")
    }

    /// One chapter per line, or `(none)`.
    fn chapter_list(&self) -> String {
        match self.chapters.is_empty() {
            true => "(none)".to_string(),
            false => self
                .chapters
                .iter()
                .map(VideoChapter::listed)
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

/// What follows a standalone `Rules:` line, trimmed; `None` without one.
fn rules_section(prompt: &str) -> Option<&str> {
    let mut rest = prompt;
    loop {
        let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
        if line.trim() == "Rules:" {
            return Some(after.trim());
        }
        if after.is_empty() {
            return None;
        }
        rest = after;
    }
}

/// A category prompt as a `noul` question: the description and shared rules
/// ask, the Belongs / Does not belong lines as the true / false criteria.
fn decision_question(
    name: &str,
    prompt: &str,
    rules: &str,
    has_rules_heading: bool,
) -> DecisionQuestion {
    let ask = format!("Does this YouTube video belong in the category \"{name}\"?");
    let rules_block = match has_rules_heading {
        true => format!("Rules:\n{rules}"),
        false => rules.to_string(),
    };
    let (criteria, details) = match belongs_criteria(prompt) {
        Some((description, belongs, does_not_belong)) => (
            Some(DecisionCriteria {
                belongs: belongs.to_string(),
                does_not_belong: does_not_belong.to_string(),
            }),
            match description.is_empty() {
                true => rules_block,
                false => format!("{description}\n\n{rules_block}"),
            },
        ),
        None => (None, format!("{rules_block}\n\n{prompt}")),
    };
    DecisionQuestion {
        key: String::new(),
        instructions: match details.is_empty() {
            true => ask,
            false => format!("{ask}\n\n{details}"),
        },
        criteria,
    }
}

/// The description before `Belongs:` and the `Belongs:` / `Does not belong:`
/// texts, when the prompt has both lines non-empty.
fn belongs_criteria(prompt: &str) -> Option<(&str, &str, &str)> {
    let (description, after_belongs) = match prompt.split_once("\nBelongs:") {
        Some((description, rest)) => (description.trim(), rest),
        None => ("", prompt.strip_prefix("Belongs:")?),
    };
    let (belongs, does_not_belong) = after_belongs.split_once("\nDoes not belong:")?;
    let belongs = belongs.trim();
    let does_not_belong = does_not_belong.trim();
    (!belongs.is_empty() && !does_not_belong.is_empty()).then_some((
        description,
        belongs,
        does_not_belong,
    ))
}

/// A category name as a question key: lowercase ASCII letters and digits
/// joined by underscores, at most 64 characters.
fn slug(name: &str) -> String {
    let mut slug = String::new();
    let mut separator = false;
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
            separator = false;
        } else if !slug.is_empty() && !separator {
            slug.push('_');
            separator = true;
        }
    }
    while slug.ends_with('_') {
        slug.pop();
    }
    if slug.is_empty() {
        slug.push_str("category");
    }
    slug.truncate(64);
    slug
}

/// `key`, suffixed `_2`, `_3`… when a previous question already took it.
fn unique_key(key: &str, used: &mut BTreeSet<String>) -> String {
    let base = key.to_string();
    if used.insert(base.clone()) {
        return base;
    }
    let mut n = 2u64;
    loop {
        let candidate = with_suffix(key, &format!("_{n}"));
        if used.insert(candidate.clone()) {
            return candidate;
        }
        n += 1;
    }
}

fn with_suffix(key: &str, suffix: &str) -> String {
    let keep = 64usize.saturating_sub(suffix.len());
    let prefix: String = key.chars().take(keep).collect();
    let prefix = prefix.trim_end_matches('_');
    format!("{prefix}{suffix}")
}

/// The model's usable answer to a `CategorizationQuestion`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategorizationAnswer {
    pub belongs: bool,
    pub reason: String,
}

impl CategorizationAnswer {
    /// After the last `</think>`, the entry under `name` of the JSON
    /// object, with a boolean `belongs`; `None` otherwise.
    pub fn parse(content: &str, name: &str) -> Option<Self> {
        let answer = content
            .rsplit_once("</think>")
            .map_or(content, |(_, after)| after);
        let object = answer.get(answer.find('{')?..=answer.rfind('}')?)?;
        let answer: serde_json::Value = serde_json::from_str(object).ok()?;
        let entry = answer.get(name)?;
        Some(Self {
            belongs: entry.get("belongs")?.as_bool()?,
            reason: entry
                .get("reason")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default()
                .to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_parse_a_json_answer() {
        assert_eq!(
            sicilian(r#"{"Sicilian": {"reason": "A Sicilian game.", "belongs": true}}"#),
            Some(sicilian_answer(true))
        );
    }

    #[test]
    fn it_should_parse_the_answer_after_the_last_leaked_thinking() {
        assert_eq!(
            sicilian(
                r#"<think>{"Sicilian": {"belongs": true}}</think><think>Hmm.</think>{"Sicilian": {"reason": "A Sicilian game.", "belongs": false}}"#
            ),
            Some(sicilian_answer(false))
        );
    }

    #[test]
    fn it_should_parse_a_json_answer_surrounded_by_prose() {
        assert_eq!(
            sicilian(
                r#"Here it is: {"Sicilian": {"reason": "A Sicilian game.", "belongs": true}} Hope it helps."#
            ),
            Some(sicilian_answer(true))
        );
    }

    #[test]
    fn it_should_not_parse_an_answer_without_a_json_object() {
        assert_eq!(sicilian("It belongs."), None);
    }

    #[test]
    fn it_should_not_parse_an_answer_whose_json_object_is_only_in_the_thinking() {
        assert_eq!(
            sicilian(r#"<think>{"Sicilian": {"belongs": true}}</think>It belongs."#),
            None
        );
    }

    #[test]
    fn it_should_not_parse_an_answer_with_invalid_json() {
        assert_eq!(
            sicilian(r#"{"Sicilian": {"reason": "A Sicilian game.", "belongs": tru}}"#),
            None
        );
    }

    #[test]
    fn it_should_not_parse_an_answer_without_belongs() {
        assert_eq!(
            sicilian(r#"{"Sicilian": {"reason": "A Sicilian game."}}"#),
            None
        );
    }

    #[test]
    fn it_should_not_parse_an_answer_whose_belongs_is_not_a_boolean() {
        assert_eq!(
            sicilian(r#"{"Sicilian": {"reason": "A Sicilian game.", "belongs": "true"}}"#),
            None
        );
    }

    #[test]
    fn it_should_not_parse_an_answer_without_the_categorys_entry() {
        assert_eq!(
            sicilian(r#"{"Tech": {"reason": "A Sicilian game.", "belongs": true}}"#),
            None
        );
    }

    /// The answer for "Sicilian" in `content`.
    fn sicilian(content: &str) -> Option<CategorizationAnswer> {
        CategorizationAnswer::parse(content, "Sicilian")
    }

    fn sicilian_answer(belongs: bool) -> CategorizationAnswer {
        CategorizationAnswer {
            belongs,
            reason: "A Sicilian game.".to_string(),
        }
    }
}
