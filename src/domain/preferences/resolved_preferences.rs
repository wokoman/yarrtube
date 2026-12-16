use super::{ContextLength, Preferences, ProviderAvailability};
use crate::domain::category::Category;

/// The preferences as read, with what the categorization context length is
/// now: Auto depends on the categories, not only on what was saved.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedPreferences {
    pub preferences: Preferences,
    pub categorization_context_length: ContextLength,
    /// Which providers the environment configures: an Anthropic key, an
    /// OpenAI-compatible URL, an OpenRouter key.
    pub available: ProviderAvailability,
}

impl ResolvedPreferences {
    /// `preferences` with the categorization context length Auto sizes from
    /// the categories with an AI prompt among `categories`, read alongside
    /// which providers are available.
    pub fn new(
        preferences: Preferences,
        categories: &[Category],
        available: ProviderAvailability,
    ) -> Self {
        let prompted = categories
            .iter()
            .filter(|category| category.ai_prompt.is_some())
            .count();
        Self {
            categorization_context_length: preferences
                .categorization
                .effective_context_length(prompted),
            preferences,
            available,
        }
    }
}
