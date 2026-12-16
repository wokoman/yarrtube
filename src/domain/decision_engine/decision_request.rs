use crate::domain::video::VideoChapter;
use crate::domain::video_category::CategorizationSubject;

/// One decision call: the model, the video's state and one question per
/// category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionRequest {
    pub model: String,
    pub state: DecisionState,
    pub questions: Vec<DecisionQuestion>,
}

/// The video details a decision call reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionState {
    pub title: String,
    pub channel: String,
    pub minutes: i64,
    pub chapters: Vec<VideoChapter>,
    pub subject: CategorizationSubject,
}

/// One `noul` question: the category slug, the ask and its criteria.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionQuestion {
    /// Category slug: 1-64 lowercase ASCII letters, digits and `_`, unique
    /// in the request.
    pub key: String,
    pub instructions: String,
    /// The category prompt's `Belongs:` and `Does not belong:` lines, when
    /// it has both.
    pub criteria: Option<DecisionCriteria>,
}

/// What belonging and not belonging to a category mean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionCriteria {
    pub belongs: String,
    pub does_not_belong: String,
}
