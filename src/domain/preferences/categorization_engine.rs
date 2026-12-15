use crate::domain::shared::ValidationError;

/// Where categorization calls go: the saved chat provider or a decision model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CategorizationEngine {
    #[default]
    Chat,
    Decisions,
}

impl CategorizationEngine {
    /// `Categorization engine must be "chat" or "decisions" (got "<value>")`
    pub fn new(value: &str) -> Result<Self, ValidationError> {
        match value {
            "chat" => Ok(Self::Chat),
            "decisions" => Ok(Self::Decisions),
            _ => Err(ValidationError(format!(
                "Categorization engine must be \"chat\" or \"decisions\" (got \"{value}\")"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::Decisions => "decisions",
        }
    }
}
