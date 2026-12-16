/// Which providers the environment configures: an Anthropic key, an
/// OpenAI-compatible URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProviderAvailability {
    pub anthropic: bool,
    pub openai: bool,
}
