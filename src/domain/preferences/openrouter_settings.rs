use super::{CategorizationModel, Threshold};

/// How categorization calls OpenRouter's decision models. No model is
/// defaulted: the user picks one from OpenRouter's list.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OpenRouterSettings {
    pub categorization_model: Option<CategorizationModel>,
    pub categorization_threshold: Threshold,
}
