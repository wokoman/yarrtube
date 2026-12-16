use super::{CategorizationModel, SummaryModel, TaggingModel};
use crate::domain::llm_server::Effort;

/// How each AI feature calls the OpenAI-compatible server. No default model:
/// ids depend on the server. The prompts are shared with Ollama.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpenAiSettings {
    pub summaries_model: Option<SummaryModel>,
    pub summaries_effort: Effort,
    pub categorization_model: Option<CategorizationModel>,
    pub categorization_effort: Effort,
    pub tagging_model: Option<TaggingModel>,
    pub tagging_effort: Effort,
}
