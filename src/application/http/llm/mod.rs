pub mod dto;

use super::blocking::run_blocking;
use super::error::ApiError;
use super::validation::required;
use crate::domain::decision_engine::ReadDecisionServerError;
use crate::domain::llm_server::{LlmConnection, OllamaUrl, ReadLlmServerError};
use crate::domain::services::{
    DecisionModelSearcher, DecisionModelSearcherApi, LlmServerSearcher, LlmServerSearcherApi,
};
use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use dto::{AnthropicResponse, OllamaQuery, OllamaResponse, OpenAiResponse, OpenRouterResponse};

const MISSING_OLLAMA_URL: &str = "Ollama URL must be stated (missing)";

pub async fn get_ollama(
    State(llm_server_searcher): State<LlmServerSearcher>,
    Query(query): Query<OllamaQuery>,
) -> Result<Json<OllamaResponse>, ApiError> {
    let url = OllamaUrl::new(required(query.url, MISSING_OLLAMA_URL)?)?;
    let server = run_blocking(move || llm_server_searcher.get(LlmConnection::Ollama(url)))
        .await?
        .map_err(read_llm_server_error)?;
    Ok(Json(OllamaResponse::from(server)))
}

pub async fn get_anthropic(
    State(llm_server_searcher): State<LlmServerSearcher>,
) -> Result<Json<AnthropicResponse>, ApiError> {
    let server = run_blocking(move || llm_server_searcher.get(LlmConnection::Anthropic))
        .await?
        .map_err(read_llm_server_error)?;
    Ok(Json(AnthropicResponse::from(server)))
}

pub async fn get_openai(
    State(llm_server_searcher): State<LlmServerSearcher>,
) -> Result<Json<OpenAiResponse>, ApiError> {
    let server = run_blocking(move || llm_server_searcher.get(LlmConnection::OpenAi))
        .await?
        .map_err(read_llm_server_error)?;
    Ok(Json(OpenAiResponse::from(server)))
}

pub async fn get_openrouter(
    State(decision_model_searcher): State<DecisionModelSearcher>,
) -> Result<Json<OpenRouterResponse>, ApiError> {
    let server = run_blocking(move || decision_model_searcher.openrouter())
        .await?
        .map_err(read_decision_server_error)?;
    Ok(Json(OpenRouterResponse::from(server)))
}

fn read_decision_server_error(error: ReadDecisionServerError) -> ApiError {
    match error {
        e @ ReadDecisionServerError::NotConfigured => ApiError::new(StatusCode::NOT_FOUND, e),
        e @ ReadDecisionServerError::Unreachable { .. } => {
            ApiError::new(StatusCode::BAD_GATEWAY, e)
        }
    }
}

fn read_llm_server_error(error: ReadLlmServerError) -> ApiError {
    match error {
        e @ ReadLlmServerError::NotConfigured(_) => ApiError::new(StatusCode::NOT_FOUND, e),
        e @ ReadLlmServerError::Unreachable { .. } => ApiError::new(StatusCode::BAD_GATEWAY, e),
    }
}

#[cfg(test)]
mod tests;
