use crate::domain::decision_engine::{DecisionServer, ReadDecisionServerError};
use crate::infrastructure::repositories::decision_repository::DecisionRepository;
use std::sync::Arc;

/// Checks the decision provider and lists its models.
#[derive(Clone)]
pub struct DecisionModelSearcher {
    repository: Arc<dyn DecisionRepository>,
    openrouter_available: bool,
}

impl DecisionModelSearcher {
    pub fn new(repository: Arc<dyn DecisionRepository>, openrouter_available: bool) -> Self {
        Self {
            repository,
            openrouter_available,
        }
    }
}

pub trait DecisionModelSearcherApi: Send + Sync {
    /// OpenRouter's decision models in the order it lists them.
    /// `NotConfigured` without a key, `Unreachable` when it doesn't answer.
    fn openrouter(&self) -> Result<DecisionServer, ReadDecisionServerError>;
}

impl DecisionModelSearcherApi for DecisionModelSearcher {
    fn openrouter(&self) -> Result<DecisionServer, ReadDecisionServerError> {
        if !self.openrouter_available {
            return Err(ReadDecisionServerError::NotConfigured);
        }
        self.repository
            .find()
            .map_err(|source| ReadDecisionServerError::Unreachable { source })
    }
}
