use super::CategorizationCall;
use crate::domain::category::Category;
use crate::domain::llm_server::{LlmChat, MIN_CHAT_TIMEOUT};
use crate::domain::preferences::ContextLength;
use crate::domain::video::{Video, VideoChapter};
use crate::domain::video_metadata::VideoMetadata;
use crate::domain::video_summary::SummaryText;
use crate::domain::video_tags::tagging_question::{DESCRIPTION_CHARS, YOUTUBE_TAGS};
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
        let subject = match &self.subject {
            CategorizationSubject::Summary(summary) => format!("Summary: {}\n", summary.as_str()),
            CategorizationSubject::Details(details) => format!(
                "Description: {}\nGenre: {}\nYouTube tags: {}\n\
                 No summary: this video has no subtitles, so there is no summary. Answer \
                 \"belongs\" false when these details aren't enough to tell.\n",
                details.description,
                details.genre,
                Self::listed(&details.tags),
            ),
        };
        format!(
            "Title: {}\nChannel: {}\nDuration: {} minutes\nChapters:\n{}\n{subject}\n\
             Categories:\n\n{}\n\n\
             Answer in JSON with one entry per category, keyed by its name: \"reason\", one \
             sentence on what the video covers and how it fits that category, then \"belongs\", \
             true or false.",
            self.title,
            self.source_name,
            self.minutes,
            self.chapter_list(),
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

    /// `items` separated by commas, or `(none)`.
    fn listed(items: &[String]) -> String {
        match items.is_empty() {
            true => "(none)".to_string(),
            false => items.join(", "),
        }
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
