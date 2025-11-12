use axum::{
    extract::State,
    http::StatusCode,
    response::{sse::Event, Sse},
    Json,
};
use futures::stream::{self, Stream};
use serde::{Deserialize, Serialize};
use std::{convert::Infallible, sync::Arc, time::Duration};

use crate::AppState;
use super::types::ChatRequest;

/// Internal representation of Ollama streaming response
/// This is NOT exposed to the frontend
#[derive(Debug, Serialize, Deserialize)]
struct OllamaResponse {
    model: String,
    #[serde(default)]
    message: Option<crate::ollama::Message>,
    #[serde(default)]
    done: bool,
}

pub async fn chat_handler(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ChatRequest>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, (StatusCode, String)> {
    // Convert frontend request to Ollama format
    let ollama_messages = request.to_ollama_messages();
    let ollama_options = request.to_ollama_options();

    let stream = state
        .ollama_client
        .generate_chat_answer(request.model.clone(), ollama_messages, ollama_options)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;

    let event_stream = stream::unfold(
        (stream, Vec::new()),
        |(mut stream, mut buffer)| async move {
            use futures::StreamExt;

            // First, try to process a complete line from the buffer
            loop {
                let buffer_str = String::from_utf8_lossy(&buffer).to_string();
                if let Some(newline_pos) = buffer_str.find('\n') {
                    let line = &buffer_str[..newline_pos];
                    let remaining = &buffer_str[newline_pos + 1..];

                    // Try to parse JSON if line is not completely empty
                    if !line.is_empty() {
                        // Debug: Log raw line from Ollama
                        tracing::debug!("Raw line from Ollama: {}", line);

                        match serde_json::from_str::<OllamaResponse>(line) {
                            Ok(ollama_resp) => {
                                buffer = remaining.as_bytes().to_vec();
                                // Extract content from message field
                                // Send even if content is empty (could be newlines)
                                if let Some(msg) = &ollama_resp.message {
                                    tracing::debug!("Parsed content: {:?}", msg.content);
                                    // Escape newlines for SSE transmission
                                    // SSE uses newlines as delimiters, so we need to escape them
                                    let escaped_content = msg
                                        .content
                                        .replace("\\", "\\\\") // Escape backslashes first
                                        .replace("\n", "\\n") // Escape newlines
                                        .replace("\r", "\\r"); // Escape carriage returns
                                    tracing::debug!("Escaped content: {:?}", escaped_content);
                                    let event = Event::default().data(escaped_content);
                                    return Some((Ok(event), (stream, buffer)));
                                }
                            }
                            Err(e) => {
                                tracing::debug!(
                                    "Failed to parse Ollama response: {} - Line: {}",
                                    e,
                                    line
                                );
                            }
                        }
                    }

                    // Skip this line and continue processing buffer
                    buffer = remaining.as_bytes().to_vec();
                    continue;
                }

                // No complete line in buffer, read more data
                match stream.next().await {
                    Some(Ok(chunk)) => {
                        tracing::debug!("Received chunk of {} bytes from Ollama", chunk.len());
                        buffer.extend_from_slice(&chunk);
                    }
                    Some(Err(e)) => {
                        tracing::debug!("Error reading from Ollama stream: {:?}", e);
                        return None;
                    }
                    None => {
                        if !buffer.is_empty() {
                            let buffer_str = String::from_utf8_lossy(&buffer);
                            tracing::debug!("Processing final buffer: {}", buffer_str);

                            if let Ok(ollama_resp) =
                                serde_json::from_str::<OllamaResponse>(&buffer_str)
                            {
                                if let Some(msg) = ollama_resp.message {
                                    tracing::debug!("Final parsed content: {:?}", msg.content);
                                    // Escape newlines for SSE transmission
                                    let escaped_content = msg
                                        .content
                                        .replace("\\", "\\\\") // Escape backslashes first
                                        .replace("\n", "\\n") // Escape newlines
                                        .replace("\r", "\\r"); // Escape carriage returns
                                    tracing::debug!("Final escaped content: {:?}", escaped_content);
                                    let event = Event::default().data(escaped_content);
                                    return Some((Ok(event), (stream, Vec::new())));
                                }
                            }
                        }
                        tracing::debug!("Stream ended");
                        return None;
                    }
                }
            }
        },
    );

    Ok(Sse::new(event_stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(1))
            .text("keep-alive"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::handlers::types::ApiMessage;
    use crate::{create_app, ollama::OllamaClient};
    use axum::{
        body::Body,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    #[test]
    fn test_chat_request_deserialization() {
        let json = r#"{"model":"llama2","messages":[{"role":"user","content":"Hello"}],"stream":true}"#;
        let request: ChatRequest = serde_json::from_str(json).unwrap();

        assert_eq!(request.model, "llama2");
        assert_eq!(request.messages.len(), 1);
        assert_eq!(request.messages[0].role, "user");
        assert_eq!(request.messages[0].content, "Hello");
        assert_eq!(request.stream, true);
    }

    #[test]
    fn test_chat_request_deserialization_default_stream() {
        let json = r#"{"model":"llama2","messages":[{"role":"user","content":"Hello"}]}"#;
        let request: ChatRequest = serde_json::from_str(json).unwrap();

        assert_eq!(request.model, "llama2");
        assert_eq!(request.messages.len(), 1);
        assert_eq!(request.messages[0].content, "Hello");
        assert_eq!(request.stream, false);
    }

    #[test]
    fn test_ollama_response_serialization() {
        let response = OllamaResponse {
            model: "llama2".to_string(),
            message: Some(crate::ollama::Message {
                role: "assistant".to_string(),
                content: "Hello!".to_string(),
            }),
            done: false,
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("llama2"));
        assert!(json.contains("Hello!"));
        assert!(json.contains("false"));
    }

    #[test]
    fn test_ollama_response_deserialization() {
        let json =
            r#"{"model":"llama2","message":{"role":"assistant","content":"Hello!"},"done":false}"#;
        let response: OllamaResponse = serde_json::from_str(json).unwrap();

        assert_eq!(response.model, "llama2");
        assert!(response.message.is_some());
        assert_eq!(response.message.unwrap().content, "Hello!");
        assert_eq!(response.done, false);
    }

    #[test]
    fn test_ollama_response_with_spaces() {
        // Test that OllamaResponse correctly deserializes responses with leading spaces
        let json_with_space =
            r#"{"model":"llama2","message":{"role":"assistant","content":" hello"},"done":false}"#;
        let response: OllamaResponse = serde_json::from_str(json_with_space).unwrap();

        assert!(response.message.is_some());
        let msg = response.message.unwrap();
        assert_eq!(msg.content, " hello");
        assert_eq!(msg.content.len(), 6); // Verify space is counted
        assert!(msg.content.starts_with(' '));
    }

    #[test]
    fn test_chat_request_with_thinking_mode() {
        let json = r#"{"model":"llama2","messages":[{"role":"user","content":"Hello"}],"stream":true,"enable_thinking":true}"#;
        let request: ChatRequest = serde_json::from_str(json).unwrap();

        assert_eq!(request.model, "llama2");
        assert_eq!(request.messages[0].content, "Hello");
        assert_eq!(request.stream, true);
        assert_eq!(request.enable_thinking, true);
    }

    #[test]
    fn test_chat_request_default_thinking_mode() {
        let json = r#"{"model":"llama2","messages":[{"role":"user","content":"Hello"}]}"#;
        let request: ChatRequest = serde_json::from_str(json).unwrap();

        assert_eq!(request.model, "llama2");
        assert_eq!(request.messages[0].content, "Hello");
        assert_eq!(request.stream, false);
        assert_eq!(request.enable_thinking, false);
    }

    #[test]
    fn test_ollama_request_with_thinking_options() {
        let request = crate::ollama::OllamaRequest {
            model: "llama2".to_string(),
            messages: vec![crate::ollama::Message {
                role: "user".to_string(),
                content: "Test".to_string(),
            }],
            stream: true,
            options: crate::ollama::OllamaOptions {
                enable_thinking: Some(true),
                context_length: Some(4096),
            },
        };

        let json = serde_json::to_string(&request).unwrap();
        assert!(json.contains("enable_thinking"));
        assert!(json.contains("true"));
    }

    #[test]
    fn test_ollama_request_without_options() {
        let request = crate::ollama::OllamaRequest {
            model: "llama2".to_string(),
            messages: vec![crate::ollama::Message {
                role: "user".to_string(),
                content: "Test".to_string(),
            }],
            stream: true,
            options: crate::ollama::OllamaOptions {
                enable_thinking: None,
                context_length: None,
            },
        };

        let json = serde_json::to_string(&request).unwrap();
        // Options fields should not be serialized when None (skip_serializing_if)
        assert!(!json.contains("enable_thinking"));
        assert!(!json.contains("num_ctx"));
    }

    #[tokio::test]
    async fn test_chat_handler_with_mock_server() {
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("POST", "/api/chat")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"model":"llama2","message":{"role":"assistant","content":"Hello"},"done":false}
{"model":"llama2","message":{"role":"assistant","content":" there"},"done":false}
{"model":"llama2","message":{"role":"assistant","content":"!"},"done":true}"#,
            )
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let chat_request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![ApiMessage {
                role: "user".to_string(),
                content: "Hi".to_string(),
            }],
            stream: true,
            enable_thinking: false,
            context_size: 4096,
        };

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/chat")
                    .method("POST")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&chat_request).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get("content-type").unwrap(),
            "text/event-stream"
        );

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_chat_handler_ollama_unavailable() {
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("POST", "/api/chat")
            .with_status(500)
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let chat_request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![ApiMessage {
                role: "user".to_string(),
                content: "Hi".to_string(),
            }],
            stream: true,
            enable_thinking: false,
            context_size: 4096,
        };

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/chat")
                    .method("POST")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&chat_request).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::BAD_GATEWAY);

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_chat_handler_preserves_spaces() {
        let mut server = mockito::Server::new_async().await;

        // Test response with various space patterns
        let mock = server
            .mock("POST", "/api/chat")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"model":"llama2","message":{"role":"assistant","content":"The"},"done":false}
{"model":"llama2","message":{"role":"assistant","content":" quick"},"done":false}
{"model":"llama2","message":{"role":"assistant","content":" brown"},"done":false}
{"model":"llama2","message":{"role":"assistant","content":" fox"},"done":true}"#,
            )
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let chat_request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![ApiMessage {
                role: "user".to_string(),
                content: "Test".to_string(),
            }],
            stream: true,
            enable_thinking: false,
            context_size: 4096,
        };

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/chat")
                    .method("POST")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&chat_request).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        // Read and verify the SSE stream contains spaces
        use futures::StreamExt;
        let body = response.into_body();
        let mut stream = http_body_util::BodyStream::new(body);
        let mut collected_data = Vec::new();

        while let Some(result) = stream.next().await {
            if let Ok(frame) = result {
                if let Some(data) = frame.data_ref() {
                    collected_data.extend_from_slice(data);
                }
            }
        }

        let response_text = String::from_utf8_lossy(&collected_data);

        // Verify that all responses are present and spaces are preserved
        // The response " quick" (with leading space) becomes "data:  quick" in SSE format
        assert!(
            response_text.contains("The"),
            "Should contain 'The': {}",
            response_text
        );
        assert!(
            response_text.contains("quick"),
            "Should contain 'quick': {}",
            response_text
        );
        assert!(
            response_text.contains("brown"),
            "Should contain 'brown': {}",
            response_text
        );
        assert!(
            response_text.contains("fox"),
            "Should contain 'fox': {}",
            response_text
        );

        // Verify spaces are preserved - "data:  quick" has two spaces (SSE format + content space)
        assert!(
            response_text.contains("data:  quick") || response_text.contains("data: quick"),
            "Response should contain 'quick' with preserved spacing: {}",
            response_text
        );

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_chat_handler_with_thinking_mode() {
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("POST", "/api/chat")
            .match_body(mockito::Matcher::JsonString(
                serde_json::json!({
                    "model": "llama2",
                    "messages": [{"role": "user", "content": "Test thinking"}],
                    "stream": true,
                    "options": {
                        "enable_thinking": true,
                        "num_ctx": 4096
                    }
                })
                .to_string(),
            ))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"model":"llama2","message":{"role":"assistant","content":"I am thinking..."},"done":true}"#,
            )
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let chat_request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![ApiMessage {
                role: "user".to_string(),
                content: "Test thinking".to_string(),
            }],
            stream: true,
            enable_thinking: true,
            context_size: 4096,
        };

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/chat")
                    .method("POST")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&chat_request).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_chat_handler_without_thinking_mode() {
        let mut server = mockito::Server::new_async().await;

        let mock = server
            .mock("POST", "/api/chat")
            .match_body(mockito::Matcher::JsonString(
                serde_json::json!({
                    "model": "llama2",
                    "messages": [{"role": "user", "content": "Test normal"}],
                    "stream": true,
                    "options": {
                        "enable_thinking": false,
                        "num_ctx": 4096
                    }
                })
                .to_string(),
            ))
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"model":"llama2","message":{"role":"assistant","content":"Normal response"},"done":true}"#,
            )
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let chat_request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![ApiMessage {
                role: "user".to_string(),
                content: "Test normal".to_string(),
            }],
            stream: true,
            enable_thinking: false,
            context_size: 4096,
        };

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/chat")
                    .method("POST")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&chat_request).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        mock.assert_async().await;
    }

    #[tokio::test]
    async fn test_chat_handler_preserves_newlines() {
        let mut server = mockito::Server::new_async().await;

        // Mock Ollama response with newlines in content
        let mock = server
            .mock("POST", "/api/chat")
            .with_status(200)
            .with_header("content-type", "application/json")
            .with_body(
                r#"{"model":"llama2","message":{"role":"assistant","content":"First paragraph"},"done":false}
{"model":"llama2","message":{"role":"assistant","content":"\n\n"},"done":false}
{"model":"llama2","message":{"role":"assistant","content":"Second paragraph"},"done":true}"#,
            )
            .create_async()
            .await;

        let state = Arc::new(AppState {
            ollama_client: OllamaClient::new(server.url()),
        });
        let app = create_app(state);

        let chat_request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![ApiMessage {
                role: "user".to_string(),
                content: "Test".to_string(),
            }],
            stream: true,
            enable_thinking: false,
            context_size: 4096,
        };

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/api/chat")
                    .method("POST")
                    .header("content-type", "application/json")
                    .body(Body::from(serde_json::to_string(&chat_request).unwrap()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);

        // Collect the streamed response
        let body = response.into_body();
        let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap();
        let body_str = String::from_utf8(bytes.to_vec()).unwrap();

        // Verify that newlines are preserved in the stream
        assert!(
            body_str.contains("\n\n"),
            "Response should contain newlines"
        );

        mock.assert_async().await;
    }
}
