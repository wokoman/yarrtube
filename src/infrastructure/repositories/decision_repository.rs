use crate::domain::decision_engine::{DecisionReply, DecisionRequest, DecisionServer};

/// Port to the decision models categorization uses.
pub trait DecisionRepository: Send + Sync {
    /// The decision models the provider offers, in its order.
    fn find(&self) -> anyhow::Result<DecisionServer>;
    /// Asks the model about every question in `request`.
    fn decide(&self, request: &DecisionRequest) -> anyhow::Result<DecisionReply>;
}

/// A decision provider with fixed models, for tests.
#[cfg(test)]
pub struct FakeDecisionRepository {
    server: DecisionServer,
}

#[cfg(test)]
impl FakeDecisionRepository {
    pub fn new(models: Vec<crate::domain::decision_engine::DecisionModel>) -> Self {
        Self {
            server: DecisionServer { models },
        }
    }
}

#[cfg(test)]
impl DecisionRepository for FakeDecisionRepository {
    fn find(&self) -> anyhow::Result<DecisionServer> {
        Ok(self.server.clone())
    }

    fn decide(&self, _request: &DecisionRequest) -> anyhow::Result<DecisionReply> {
        anyhow::bail!("no decision reply was set up")
    }
}
