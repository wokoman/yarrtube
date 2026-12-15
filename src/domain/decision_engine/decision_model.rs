/// A decision model as its provider lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionModel {
    /// The model id the provider gives, e.g. `nace-ai/drex-max-v2`.
    pub name: String,
    pub display_name: String,
    pub context_window: Option<u32>,
}

/// The decision models a provider offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionServer {
    pub models: Vec<DecisionModel>,
}
