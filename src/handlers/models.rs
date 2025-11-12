use axum::{extract::State, http::StatusCode, Json};
use std::sync::Arc;

use crate::AppState;
use super::types::{ApiModel, ModelsResponse};

pub async fn list_models(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ModelsResponse>, (StatusCode, String)> {
    let ollama_models = state
        .ollama_client
        .list_models()
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;

    // Convert Ollama models to API models
    let api_models: Vec<ApiModel> = ollama_models
        .into_iter()
        .map(|model| model.into())
        .collect();

    Ok(Json(ModelsResponse { models: api_models }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{create_app, ollama::OllamaClient};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[test]
    fn test_models_response_serialization() {
        let response = ModelsResponse {
            models: vec![
                ApiModel {
                    name: "llama2:latest".to_string(),
                    modified_at: "2024-01-01T00:00:00Z".to_string(),
                    size: 1234567890,
                },
                ApiModel {
                    name: "mistral:latest".to_string(),
                    modified_at: "2024-01-02T00:00:00Z".to_string(),
                    size: 9876543210,
                },
            ],
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("llama2:latest"));
        assert!(json.contains("mistral:latest"));
    }

    #[tokio::test]
    async fn test_list_models_with_mock_server() {
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("GET", "/api/tags")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{
                "models": [
                    {
                        "name": "llama2:latest",
                        "modified_at": "2024-01-01T00:00:00Z",
                        "size": 1234567890
                    },
                    {
                        "name": "mistral:latest",
                        "modified_at": "2024-01-01T00:00:00Z",
                        "size": 9876543210
                    }
                ]
            }"#,
            )
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/models")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        let body = response.into_body().collect().await.unwrap().to_bytes();
        let models_response: ModelsResponse = serde_json::from_slice(&body).unwrap();

        assert_eq!(models_response.models.len(), 2);
        assert_eq!(models_response.models[0].name, "llama2:latest");
        assert_eq!(models_response.models[1].name, "mistral:latest");

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_list_models_ollama_unavailable() {
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("GET", "/api/tags")
            .with_status(500)
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/models")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);

        mock.assert_async().await;
    }
}
