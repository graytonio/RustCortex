use axum::{routing::get, routing::post, Router};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, services::ServeDir, trace::TraceLayer};

pub mod handlers;
pub mod ollama;
pub mod tools;

use crate::ollama::OllamaClient;

#[derive(Clone)]
pub struct AppState {
    pub ollama_client: OllamaClient,
}

pub fn create_app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/chat", post(handlers::chat::chat_handler))
        .route("/api/models", get(handlers::models::list_models))
        .route("/health", get(handlers::health::health_check))
        .nest_service("/", ServeDir::new("dist"))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_clone() {
        let state = AppState {
            ollama_client: OllamaClient::new("http://localhost:11434".to_string()),
        };

        let cloned = state.clone();
        // Just verify that cloning works without panicking
        drop(cloned);
    }
}
