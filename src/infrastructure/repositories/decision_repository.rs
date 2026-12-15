use crate::domain::decision_engine::{DecisionReply, DecisionRequest, DecisionServer};

/// Port to the decision models categorization uses.
pub trait DecisionRepository: Send + Sync {
    /// The decision models the provider offers, in its order.
    fn find(&self) -> anyhow::Result<DecisionServer>;
    /// Asks the model about every question in `request`.
    fn decide(&self, request: &DecisionRequest) -> anyhow::Result<DecisionReply>;
}

/// A decision provider answering with fixed models and replies, recording
/// what was asked.
#[cfg(test)]
pub struct FakeDecisionRepository {
    server: Option<DecisionServer>,
    unreachable: bool,
    replies: std::sync::Mutex<std::collections::VecDeque<anyhow::Result<DecisionReply>>>,
    requests: std::sync::Mutex<Vec<DecisionRequest>>,
    finds: std::sync::Mutex<usize>,
}

#[cfg(test)]
impl FakeDecisionRepository {
    pub fn new(models: Vec<crate::domain::decision_engine::DecisionModel>) -> Self {
        Self::with(Some(DecisionServer { models }))
    }

    /// Nothing can connect: `find` fails tagged `DecisionEngineUnavailable`.
    pub fn unreachable() -> Self {
        Self {
            unreachable: true,
            ..Self::with(None)
        }
    }

    /// The server answers, but with a plain failure.
    pub fn failing() -> Self {
        Self::with(None)
    }

    pub fn with_replies(self, replies: Vec<anyhow::Result<DecisionReply>>) -> Self {
        self.replies
            .lock()
            .unwrap()
            .extend(replies);
        self
    }

    pub fn requests(&self) -> Vec<DecisionRequest> {
        self.requests.lock().unwrap().clone()
    }

    pub fn find_calls(&self) -> usize {
        *self.finds.lock().unwrap()
    }

    fn with(server: Option<DecisionServer>) -> Self {
        Self {
            server,
            unreachable: false,
            replies: std::sync::Mutex::default(),
            requests: std::sync::Mutex::default(),
            finds: std::sync::Mutex::default(),
        }
    }
}

#[cfg(test)]
impl DecisionRepository for FakeDecisionRepository {
    fn find(&self) -> anyhow::Result<DecisionServer> {
        *self.finds.lock().unwrap() += 1;
        match (&self.server, self.unreachable) {
            (Some(server), _) => Ok(server.clone()),
            (None, true) => Err(anyhow::anyhow!("connection refused")
                .context(crate::domain::decision_engine::DecisionEngineUnavailable)),
            (None, false) => Err(anyhow::anyhow!("connection refused")),
        }
    }

    fn decide(&self, request: &DecisionRequest) -> anyhow::Result<DecisionReply> {
        self.requests.lock().unwrap().push(request.clone());
        self.replies
            .lock()
            .unwrap()
            .pop_front()
            .unwrap_or_else(|| Err(anyhow::anyhow!("no decision reply was set up")))
    }
}

/// An OpenRouter call failing because the engine is unavailable.
#[cfg(test)]
pub fn unavailable_error() -> anyhow::Error {
    anyhow::anyhow!("OpenRouter rejected the key")
        .context(crate::domain::decision_engine::DecisionEngineUnavailable)
}

/// An OpenRouter call rejected with a 400 or unusable answer.
#[cfg(test)]
pub fn rejected_error() -> anyhow::Error {
    anyhow::anyhow!("OpenRouter rejected the call")
        .context(crate::domain::decision_engine::DecisionCallRejected)
}
