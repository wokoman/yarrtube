use super::LlmConnection;
use std::fmt;

#[derive(Debug)]
pub enum ReadLlmServerError {
    /// A provider was asked for without what it needs: Anthropic without a
    /// key, the OpenAI-compatible server without a URL.
    NotConfigured(LlmConnection),
    Unreachable {
        connection: LlmConnection,
        source: anyhow::Error,
    },
}

impl fmt::Display for ReadLlmServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotConfigured(LlmConnection::Anthropic) => write!(
                f,
                "Anthropic isn't configured: set YARRTUBE_ANTHROPIC_API_KEY"
            ),
            Self::NotConfigured(LlmConnection::OpenAi) => write!(
                f,
                "The OpenAI-compatible server isn't configured: set YARRTUBE_OPENAI_API_URL"
            ),
            Self::NotConfigured(LlmConnection::Ollama(_)) => write!(f, "Ollama isn't configured"),
            Self::Unreachable {
                connection: LlmConnection::Ollama(url),
                source,
            } => write!(f, "Could not reach Ollama at {url}: {source:#}"),
            Self::Unreachable {
                connection: LlmConnection::Anthropic,
                source,
            } => write!(f, "Could not reach Anthropic: {source:#}"),
            Self::Unreachable {
                connection: LlmConnection::OpenAi,
                source,
            } => write!(
                f,
                "Could not reach the OpenAI-compatible server: {source:#}"
            ),
        }
    }
}

impl std::error::Error for ReadLlmServerError {}

/// The LLM provider is unavailable (Ollama or the OpenAI-compatible server
/// can't be connected to; Anthropic has no key, rejects it or is out of
/// credit):
/// raised inside `anyhow` by the adapter, checked with `is::<_>()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LlmServerUnreachable;

impl fmt::Display for LlmServerUnreachable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "the LLM provider is unavailable")
    }
}

impl std::error::Error for LlmServerUnreachable {}
