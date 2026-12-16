use crate::domain::llm_server::{LlmConnection, LlmServer, ReadLlmServerError};
use crate::domain::preferences::ProviderAvailability;
use crate::infrastructure::repositories::llm_server_repository::LlmServerRepository;
use std::sync::Arc;

/// Checks an LLM provider and lists its models.
#[derive(Clone)]
pub struct LlmServerSearcher {
    repository: Arc<dyn LlmServerRepository>,
    available: ProviderAvailability,
}

impl LlmServerSearcher {
    pub fn new(repository: Arc<dyn LlmServerRepository>, available: ProviderAvailability) -> Self {
        Self {
            repository,
            available,
        }
    }
}

pub trait LlmServerSearcherApi: Send + Sync {
    /// The provider behind `connection` with its models: Ollama's and the
    /// OpenAI-compatible server's sorted by name, Anthropic's as listed,
    /// newest first. `NotConfigured` for Anthropic without a key or an
    /// OpenAI-compatible server without a URL, `Unreachable` when it doesn't
    /// answer as the provider does.
    fn get(&self, connection: LlmConnection) -> Result<LlmServer, ReadLlmServerError>;
}

impl LlmServerSearcherApi for LlmServerSearcher {
    fn get(&self, connection: LlmConnection) -> Result<LlmServer, ReadLlmServerError> {
        let configured = match connection {
            LlmConnection::Anthropic => self.available.anthropic,
            LlmConnection::OpenAi => self.available.openai,
            LlmConnection::Ollama(_) => true,
        };
        if !configured {
            return Err(ReadLlmServerError::NotConfigured(connection));
        }
        let server = self.repository.find(&connection).map_err(|source| {
            ReadLlmServerError::Unreachable {
                connection: connection.clone(),
                source,
            }
        })?;
        Ok(match connection {
            LlmConnection::Ollama(_) => Self::sorted_by_name(server),
            LlmConnection::Anthropic => server,
            LlmConnection::OpenAi => Self::sorted_by_name(server),
        })
    }
}

impl LlmServerSearcher {
    fn sorted_by_name(server: LlmServer) -> LlmServer {
        let mut models = server.models;
        models.sort_by(|a, b| a.name.cmp(&b.name));
        LlmServer { models, ..server }
    }
}
