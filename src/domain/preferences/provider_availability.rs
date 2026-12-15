/// Which cloud providers the daemon was started with credentials for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProviderAvailability {
    pub anthropic: bool,
    pub openai: bool,
}
