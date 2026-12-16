use std::fmt;

/// OpenRouter can't be reached, has no key, rejects the key, is out of
/// credit, doesn't know the model or has no such model: wait, no attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecisionEngineUnavailable;

impl fmt::Display for DecisionEngineUnavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the decision engine is unavailable")
    }
}

impl std::error::Error for DecisionEngineUnavailable {}

/// The call was refused, dropped mid-request, timed out or answered
/// nonsense: handled as a rejected call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecisionCallRejected;

impl fmt::Display for DecisionCallRejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the decision call was rejected")
    }
}

impl std::error::Error for DecisionCallRejected {}

/// Why the decision models couldn't be listed for the settings page.
#[derive(Debug)]
pub enum ReadDecisionServerError {
    /// 404 `OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY`
    NotConfigured,
    /// 502 `Could not reach OpenRouter: <reason>`
    Unreachable { source: anyhow::Error },
}

impl fmt::Display for ReadDecisionServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured => write!(
                f,
                "OpenRouter isn't configured: set YARRTUBE_OPENROUTER_API_KEY"
            ),
            Self::Unreachable { source } => write!(f, "Could not reach OpenRouter: {source:#}"),
        }
    }
}

impl std::error::Error for ReadDecisionServerError {}
