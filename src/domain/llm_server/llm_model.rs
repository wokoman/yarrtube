/// A model an LLM provider offers: installed on Ollama, or listed by
/// Anthropic or an OpenAI-compatible server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmModel {
    pub name: String,
    /// Anthropic's name for people, e.g. `Claude Haiku 5.5`.
    pub display_name: Option<String>,
    /// Ollama only.
    pub size_bytes: Option<u64>,
    /// Whether the model can reason before answering (Ollama's `thinking`
    /// capability); the server rejects `think` for models without it. Always
    /// `false` for hosted providers.
    pub thinking: bool,
    /// The most input tokens the model takes (Anthropic's `max_input_tokens`,
    /// or an OpenAI-compatible server's listed context window).
    pub context_window: Option<u32>,
}

impl LlmModel {
    /// A saved model before its provider lists it: only its name is known.
    pub fn unlisted(name: &str) -> Self {
        Self {
            name: name.to_string(),
            display_name: None,
            size_bytes: None,
            thinking: false,
            context_window: None,
        }
    }
}
