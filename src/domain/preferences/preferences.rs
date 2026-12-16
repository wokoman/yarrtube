use super::{
    AiProvider, AnthropicSettings, CategorizationEngine, CategorizationSettings, OpenAiSettings,
    OpenRouterSettings, PlexPlaylistSettings, PreferencesChange, ProviderAvailability,
    SummarySettings, TaggingSettings, Theme,
};
use crate::domain::llm_server::{LlmConnection, OllamaUrl};
use crate::domain::shared::ValidationError;

/// The user's daemon-wide preferences.
#[derive(Debug, Clone, PartialEq)]
pub struct Preferences {
    pub categories_enabled: bool,
    pub home_show_continue_watching: bool,
    pub home_show_categories: bool,
    pub home_show_quick_watches: bool,
    pub home_show_latest: bool,
    pub home_show_new_for_you: bool,
    pub home_show_moods: bool,
    pub theme: Theme,
    pub ai_enabled: bool,
    pub ai_provider: AiProvider,
    pub ollama_url: Option<OllamaUrl>,
    pub summaries: SummarySettings,
    pub categorization: CategorizationSettings,
    pub categorization_engine: CategorizationEngine,
    pub openrouter: OpenRouterSettings,
    pub anthropic: AnthropicSettings,
    pub openai: OpenAiSettings,
    pub tagging: TaggingSettings,
    pub plex_playlists: PlexPlaylistSettings,
}

impl Default for Preferences {
    /// Every display preference on, in the light theme, with AI off.
    fn default() -> Self {
        Self {
            categories_enabled: true,
            home_show_continue_watching: true,
            home_show_categories: true,
            home_show_quick_watches: true,
            home_show_latest: true,
            home_show_new_for_you: true,
            home_show_moods: true,
            theme: Theme::default(),
            ai_enabled: false,
            ai_provider: AiProvider::default(),
            ollama_url: None,
            summaries: SummarySettings::default(),
            categorization: CategorizationSettings::default(),
            categorization_engine: CategorizationEngine::default(),
            openrouter: OpenRouterSettings::default(),
            anthropic: AnthropicSettings::default(),
            openai: OpenAiSettings::default(),
            tagging: TaggingSettings::default(),
            plex_playlists: PlexPlaylistSettings::default(),
        }
    }
}

impl Preferences {
    /// Category sections on home need categories on as well.
    pub fn shows_home_categories(&self) -> bool {
        self.categories_enabled && self.home_show_categories
    }

    /// Whether sources can have their videos summarized: AI and summaries on.
    pub fn summaries_available(&self) -> bool {
        self.ai_enabled && self.summaries.enabled
    }

    /// Whether sources can have their videos categorized: summaries
    /// available (a video is judged from its summary), categories and
    /// categorization on.
    pub fn categorization_available(&self) -> bool {
        self.summaries_available() && self.categories_enabled && self.categorization.enabled
    }

    /// Whether videos are tagged: AI and tagging on.
    pub fn tagging_available(&self) -> bool {
        self.ai_enabled && self.tagging.enabled
    }

    /// Whether the home has mood rows.
    pub fn shows_home_moods(&self) -> bool {
        self.tagging_available() && self.home_show_moods
    }

    /// Where AI calls go: `None` only for Ollama without a URL.
    pub fn connection(&self) -> Option<LlmConnection> {
        match self.ai_provider {
            AiProvider::Ollama => self.ollama_url.clone().map(LlmConnection::Ollama),
            AiProvider::Anthropic => Some(LlmConnection::Anthropic),
            AiProvider::OpenAi => Some(LlmConnection::OpenAi),
        }
    }

    /// Whether `other` generates summaries differently: another provider,
    /// server or other settings, not merely summaries turned on or off.
    pub fn changes_summaries(&self, other: &Self) -> bool {
        let settings = SummarySettings {
            enabled: other.summaries.enabled,
            ..self.summaries.clone()
        };
        self.ai_provider != other.ai_provider
            || self.ollama_url != other.ollama_url
            || settings != other.summaries
            || self.anthropic.summaries_model != other.anthropic.summaries_model
            || self.anthropic.summaries_effort != other.anthropic.summaries_effort
            || self.openai.summaries_model != other.openai.summaries_model
            || self.openai.summaries_effort != other.openai.summaries_effort
    }

    /// Whether `other` categorizes differently: another provider, server or
    /// other settings (model, context length as saved, temperature, thinking,
    /// effective prompt, provider model and effort), not merely
    /// categorization turned on or off.
    pub fn changes_categorization(&self, other: &Self) -> bool {
        let calls = |settings: &CategorizationSettings| CategorizationSettings {
            enabled: false,
            without_summary: false,
            prompt: Some(settings.effective_prompt()),
            ..settings.clone()
        };
        self.ai_provider != other.ai_provider
            || self.ollama_url != other.ollama_url
            || calls(&self.categorization) != calls(&other.categorization)
            || self.categorization_engine != other.categorization_engine
            || self.openrouter != other.openrouter
            || self.anthropic.categorization_model != other.anthropic.categorization_model
            || self.anthropic.categorization_effort != other.anthropic.categorization_effort
            || self.openai.categorization_model != other.openai.categorization_model
            || self.openai.categorization_effort != other.openai.categorization_effort
    }

    /// Whether `other` tags differently: another provider, server, model,
    /// context length or effort, not merely tagging turned on or off.
    pub fn changes_tagging(&self, other: &Self) -> bool {
        self.ai_provider != other.ai_provider
            || self.ollama_url != other.ollama_url
            || self.tagging.model != other.tagging.model
            || self.tagging.context_length != other.tagging.context_length
            || self.anthropic.tagging_model != other.anthropic.tagging_model
            || self.anthropic.tagging_effort != other.anthropic.tagging_effort
            || self.openai.tagging_model != other.openai.tagging_model
            || self.openai.tagging_effort != other.openai.tagging_effort
    }

    /// Whether `other` lists category playlists in Plex differently.
    pub fn changes_plex_playlists(&self, other: &Self) -> bool {
        self.plex_playlists != other.plex_playlists
    }

    /// These preferences with `change` applied, as long as the result is
    /// consistent: AI can't need an Ollama chat call without a URL, a hosted
    /// provider can't be chosen unless it is `available`, and the decisions
    /// engine needs a key and a model when it is selected or categorization
    /// stays on.
    pub fn apply(
        self,
        change: PreferencesChange,
        available: ProviderAvailability,
    ) -> Result<Self, ValidationError> {
        self.ensure_provider_available(&change, available)?;
        self.ensure_openrouter_has_key(&change, available.openrouter)?;
        let decisions_selected =
            change.categorization_engine == Some(CategorizationEngine::Decisions);
        let summaries = SummarySettings {
            enabled: change.summaries_enabled.unwrap_or(self.summaries.enabled),
            model: change.summaries_model.unwrap_or(self.summaries.model),
            context_length: change
                .summaries_context_length
                .unwrap_or(self.summaries.context_length),
            temperature: change
                .summaries_temperature
                .unwrap_or(self.summaries.temperature),
            thinking: change.summaries_thinking.unwrap_or(self.summaries.thinking),
            prompt: change.summaries_prompt.unwrap_or(self.summaries.prompt),
        };
        let categorization = CategorizationSettings {
            enabled: change
                .categorization_enabled
                .unwrap_or(self.categorization.enabled),
            without_summary: change
                .categorization_without_summary
                .unwrap_or(self.categorization.without_summary),
            model: change
                .categorization_model
                .unwrap_or(self.categorization.model),
            context_length: change
                .categorization_context_length
                .unwrap_or(self.categorization.context_length),
            temperature: change
                .categorization_temperature
                .unwrap_or(self.categorization.temperature),
            thinking: change
                .categorization_thinking
                .unwrap_or(self.categorization.thinking),
            prompt: change
                .categorization_prompt
                .unwrap_or(self.categorization.prompt),
        };
        let categorization_engine = change
            .categorization_engine
            .unwrap_or(self.categorization_engine);
        let openrouter = OpenRouterSettings {
            categorization_model: match change.openrouter_categorization_model {
                Some(model) => model,
                None => self.openrouter.categorization_model,
            },
            categorization_threshold: change
                .openrouter_categorization_threshold
                .unwrap_or(self.openrouter.categorization_threshold),
        };
        let tagging = TaggingSettings {
            enabled: change.tagging_enabled.unwrap_or(self.tagging.enabled),
            model: change.tagging_model.unwrap_or(self.tagging.model),
            context_length: change
                .tagging_context_length
                .unwrap_or(self.tagging.context_length),
        };
        let updated = Self {
            categories_enabled: change.categories_enabled.unwrap_or(self.categories_enabled),
            home_show_continue_watching: change
                .home_show_continue_watching
                .unwrap_or(self.home_show_continue_watching),
            home_show_categories: change
                .home_show_categories
                .unwrap_or(self.home_show_categories),
            home_show_quick_watches: change
                .home_show_quick_watches
                .unwrap_or(self.home_show_quick_watches),
            home_show_latest: change.home_show_latest.unwrap_or(self.home_show_latest),
            home_show_new_for_you: change
                .home_show_new_for_you
                .unwrap_or(self.home_show_new_for_you),
            home_show_moods: change.home_show_moods.unwrap_or(self.home_show_moods),
            tagging,
            theme: change.theme.unwrap_or(self.theme),
            ai_enabled: change.ai_enabled.unwrap_or(self.ai_enabled),
            ai_provider: change.ai_provider.unwrap_or(self.ai_provider),
            ollama_url: change.ollama_url.unwrap_or(self.ollama_url),
            summaries,
            categorization,
            categorization_engine,
            openrouter,
            anthropic: AnthropicSettings {
                summaries_model: change
                    .anthropic_summaries_model
                    .unwrap_or(self.anthropic.summaries_model),
                summaries_effort: change
                    .anthropic_summaries_effort
                    .unwrap_or(self.anthropic.summaries_effort),
                categorization_model: change
                    .anthropic_categorization_model
                    .unwrap_or(self.anthropic.categorization_model),
                categorization_effort: change
                    .anthropic_categorization_effort
                    .unwrap_or(self.anthropic.categorization_effort),
                tagging_model: change
                    .anthropic_tagging_model
                    .unwrap_or(self.anthropic.tagging_model),
                tagging_effort: change
                    .anthropic_tagging_effort
                    .unwrap_or(self.anthropic.tagging_effort),
            },
            openai: OpenAiSettings {
                summaries_model: change
                    .openai_summaries_model
                    .or(self.openai.summaries_model),
                summaries_effort: change
                    .openai_summaries_effort
                    .unwrap_or(self.openai.summaries_effort),
                categorization_model: change
                    .openai_categorization_model
                    .or(self.openai.categorization_model),
                categorization_effort: change
                    .openai_categorization_effort
                    .unwrap_or(self.openai.categorization_effort),
                tagging_model: change.openai_tagging_model.or(self.openai.tagging_model),
                tagging_effort: change
                    .openai_tagging_effort
                    .unwrap_or(self.openai.tagging_effort),
            },
            plex_playlists: PlexPlaylistSettings {
                watched: change
                    .plex_playlist_watched
                    .unwrap_or(self.plex_playlists.watched),
                order: change
                    .plex_playlist_order
                    .unwrap_or(self.plex_playlists.order),
            },
        };
        updated.ensure_openai_models()?;
        updated
            .ensure_ai_has_url()?
            .ensure_decisions_have_model(decisions_selected)
    }

    /// Without its credential (an Anthropic key, an OpenAI-compatible URL), a
    /// hosted provider can't be picked, nor AI turned on with it. Other
    /// changes are kept while it stays saved, so a removed credential doesn't
    /// block every save.
    fn ensure_provider_available(
        &self,
        change: &PreferencesChange,
        available: ProviderAvailability,
    ) -> Result<(), ValidationError> {
        let provider = change.ai_provider.unwrap_or(self.ai_provider);
        let starts_using = change.ai_provider.is_some() || change.ai_enabled == Some(true);
        if !starts_using {
            return Ok(());
        }
        match provider {
            AiProvider::Anthropic if !available.anthropic => Err(ValidationError(
                "Set YARRTUBE_ANTHROPIC_API_KEY to use Anthropic".to_string(),
            )),
            AiProvider::OpenAi if !available.openai => Err(ValidationError(
                "Set YARRTUBE_OPENAI_API_URL to use an OpenAI-compatible server".to_string(),
            )),
            AiProvider::Ollama | AiProvider::Anthropic | AiProvider::OpenAi => Ok(()),
        }
    }

    /// With AI on OpenAI-compatible, every feature that can run needs a model:
    /// there is no default, ids depend on the server.
    fn ensure_openai_models(&self) -> Result<(), ValidationError> {
        if !self.ai_enabled || self.ai_provider != AiProvider::OpenAi {
            return Ok(());
        }
        let missing = [
            (
                self.summaries_available() && self.openai.summaries_model.is_none(),
                "summaries",
            ),
            (
                self.categorization_available()
                    && self.categorization_engine == CategorizationEngine::Chat
                    && self.openai.categorization_model.is_none(),
                "categorization",
            ),
            (
                self.tagging_available() && self.openai.tagging_model.is_none(),
                "tagging",
            ),
        ]
        .into_iter()
        .find_map(|(missing, feature)| missing.then_some(feature));
        missing.map_or(Ok(()), |feature| {
            Err(ValidationError(format!(
                "Pick an OpenAI-compatible model for {feature}"
            )))
        })
    }

    /// Without a key, the decisions engine can't be picked.
    fn ensure_openrouter_has_key(
        &self,
        change: &PreferencesChange,
        openrouter_available: bool,
    ) -> Result<(), ValidationError> {
        match (change.categorization_engine, openrouter_available) {
            (Some(CategorizationEngine::Decisions), false) => Err(ValidationError(
                "Set YARRTUBE_OPENROUTER_API_KEY to use decision models".to_string(),
            )),
            _ => Ok(()),
        }
    }

    /// Selecting decisions, turning categorization on with it or leaving it
    /// on needs a decision model picked.
    fn ensure_decisions_have_model(
        self,
        decisions_selected: bool,
    ) -> Result<Self, ValidationError> {
        let decisions = self.categorization_engine == CategorizationEngine::Decisions;
        let needs_model = decisions && (decisions_selected || self.categorization.enabled);
        match (needs_model, self.openrouter.categorization_model.is_none()) {
            (true, true) => Err(ValidationError("Pick a decision model".to_string())),
            _ => Ok(self),
        }
    }

    fn ensure_ai_has_url(self) -> Result<Self, ValidationError> {
        let needs_chat = self.ai_enabled && (self.summaries.enabled || self.tagging.enabled);
        match (needs_chat, self.ai_provider, &self.ollama_url) {
            (true, AiProvider::Ollama, None) => Err(ValidationError(
                "Ollama URL must be set to enable AI".to_string(),
            )),
            _ => Ok(self),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_should_have_summaries_available_only_with_ai_and_summaries_on() {
        let availability = [(false, false), (false, true), (true, false), (true, true)].map(
            |(ai_enabled, summaries_enabled)| {
                preferences(ai_enabled, summaries_enabled).summaries_available()
            },
        );

        assert_eq!(availability, [false, false, false, true]);
    }

    fn preferences(ai_enabled: bool, summaries_enabled: bool) -> Preferences {
        let preferences = Preferences::default();
        Preferences {
            ai_enabled,
            summaries: SummarySettings {
                enabled: summaries_enabled,
                ..preferences.summaries.clone()
            },
            ..preferences
        }
    }
}
