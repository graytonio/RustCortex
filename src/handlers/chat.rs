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

/// Helper to execute tool calls
async fn handle_tool_calls(
    tool_calls: &[crate::ollama::ToolCall],
) -> Vec<crate::ollama::Message> {
    let mut tool_results = Vec::new();

    for tool_call in tool_calls {
        let result = crate::tools::execute_tool_call(tool_call).await;
        tool_results.push(result);
    }

    tool_results
}

pub async fn chat_handler(
    State(state): State<Arc<AppState>>,
    Json(request): Json<ChatRequest>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, (StatusCode, String)> {
    // Convert frontend request to Ollama format
    let ollama_messages = request.to_ollama_messages();
    let ollama_options = request.to_ollama_options();
    let ollama_tools = request.to_ollama_tools();
    let model = request.model.clone();
    let ollama_client = state.ollama_client.clone();

    // Create a channel to communicate between the tool execution loop and the stream
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel::<String>();

    // Spawn a task to handle the potentially multi-turn conversation with tool calls
    tokio::spawn(async move {
        let mut current_messages = ollama_messages;
        let max_iterations = 5; // Prevent infinite loops

        for iteration in 0..max_iterations {
            tracing::debug!("Chat iteration {}", iteration);

            // Make request to Ollama
            let stream_result = ollama_client
                .generate_chat_answer(
                    model.clone(),
                    current_messages.clone(),
                    ollama_options.clone(),
                    ollama_tools.clone(),
                )
                .await;

            let stream = match stream_result {
                Ok(s) => s,
                Err(e) => {
                    tracing::error!("Failed to get stream: {}", e);
                    break;
                }
            };

            // Stream the response incrementally and collect tool calls
            let (collected_content, tool_calls_opt, done) =
                stream_and_collect_response(stream, &tx).await;

            tracing::debug!("Collected content: {:?}", collected_content);
            tracing::debug!("Tool calls: {:?}", tool_calls_opt);
            tracing::debug!("Done: {}", done);

            // Check if there are tool calls to handle
            if let Some(tool_calls) = tool_calls_opt {
                if !tool_calls.is_empty() {
                    tracing::info!("Handling {} tool call(s)", tool_calls.len());
                    tracing::debug!("Tool calls details: {:?}", tool_calls);

                    // Send status message to user
                    let _ = tx.send("\n\n[Searching the web...]".to_string());

                    // Add the assistant's message with tool calls to history
                    current_messages.push(crate::ollama::Message {
                        role: "assistant".to_string(),
                        content: collected_content,
                        tool_calls: Some(tool_calls.clone())
                    });

                    // Execute tools and get results
                    let tool_results = handle_tool_calls(&tool_calls).await;
                    tracing::debug!("Tool results count: {}", tool_results.len());
                    tracing::debug!("Tool results: {:?}", tool_results);

                    // Add tool results to messages
                    current_messages.extend(tool_results);
                    tracing::debug!("Updated message count: {}", current_messages.len());

                    // Continue loop to get final answer with tool results
                    tracing::info!("Continuing to iteration {} to process tool results", iteration + 1);
                    continue;
                }
            }

            // No more tool calls, we're done
            if done {
                tracing::debug!("Conversation complete after iteration {}", iteration);
                break;
            }

            // If we got here without tool calls and without being done, something's wrong
            tracing::warn!("Iteration {} completed without tool calls and without done=true", iteration);
        }
    });

    // Convert the receiver into a stream
    let event_stream = stream::unfold(rx, |mut rx| async move {
        match rx.recv().await {
            Some(content) => {
                // Escape newlines for SSE transmission
                let escaped_content = content
                    .replace("\\", "\\\\")
                    .replace("\n", "\\n")
                    .replace("\r", "\\r");
                let event = Event::default().data(escaped_content);
                Some((Ok(event), rx))
            }
            None => None,
        }
    });

    Ok(Sse::new(event_stream).keep_alive(
        axum::response::sse::KeepAlive::new()
            .interval(Duration::from_secs(1))
            .text("keep-alive"),
    ))
}

/// Streams the response incrementally while collecting tool calls
/// Returns (content, tool_calls, done)
async fn stream_and_collect_response(
    stream: impl Stream<Item = reqwest::Result<axum::body::Bytes>>,
    tx: &tokio::sync::mpsc::UnboundedSender<String>,
) -> (String, Option<Vec<crate::ollama::ToolCall>>, bool) {
    use futures::StreamExt;

    let mut content = String::new();
    let mut tool_calls: Option<Vec<crate::ollama::ToolCall>> = None;
    let mut done = false;
    let mut buffer = Vec::new();

    let mut stream = Box::pin(stream);

    loop {
        // Try to find a newline in the buffer
        if let Some(newline_pos) = buffer.iter().position(|&b| b == b'\n') {
            // Extract the line bytes (everything before the newline)
            let line_bytes = &buffer[..newline_pos];

            // Convert to string and process
            if !line_bytes.is_empty() {
                match String::from_utf8(line_bytes.to_vec()) {
                    Ok(line) => {
                        tracing::debug!("Raw line from Ollama: {}", line);

                        match serde_json::from_str::<OllamaResponse>(&line) {
                            Ok(ollama_resp) => {
                                if let Some(msg) = &ollama_resp.message {
                                    // Stream content immediately to client
                                    if !msg.content.is_empty() {
                                        let _ = tx.send(msg.content.clone());
                                    }

                                    // Also collect for tool call handling
                                    content.push_str(&msg.content);

                                    // Check for tool calls
                                    if let Some(calls) = &msg.tool_calls {
                                        if tool_calls.is_some() {
                                            tracing::warn!("Replacing existing tool calls! Old: {:?}, New: {:?}", tool_calls, calls);
                                        }
                                        tracing::debug!("Found tool calls in message: {:?}", calls);
                                        tool_calls = Some(calls.clone());
                                    }
                                } else {
                                    tracing::debug!("Message field is None in response");
                                }

                                done = ollama_resp.done;

                                if done {
                                    tracing::debug!("Stream done. Returning content: '{}', tool_calls: {:?}", content, tool_calls);
                                    return (content, tool_calls, done);
                                }
                            }
                            Err(e) => {
                                tracing::error!("Failed to parse Ollama response: {}. Line: {}", e, line);
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!("Invalid UTF-8 in line: {}", e);
                    }
                }
            }

            // Remove the processed line and the newline from the buffer
            buffer.drain(..=newline_pos);
            continue;
        }

        // No complete line, read more data
        match stream.next().await {
            Some(Ok(chunk)) => {
                tracing::debug!("Received chunk of {} bytes from Ollama", chunk.len());
                buffer.extend_from_slice(&chunk);
            }
            Some(Err(e)) => {
                tracing::error!("Error reading stream: {:?}", e);
                break;
            }
            None => {
                // Process final buffer
                if !buffer.is_empty() {
                    let buffer_str = String::from_utf8_lossy(&buffer);
                    tracing::debug!("Processing final buffer: {}", buffer_str);
                    match serde_json::from_str::<OllamaResponse>(&buffer_str) {
                        Ok(ollama_resp) => {
                            if let Some(msg) = ollama_resp.message {
                                if !msg.content.is_empty() {
                                    let _ = tx.send(msg.content.clone());
                                }
                                content.push_str(&msg.content);
                                if let Some(calls) = msg.tool_calls {
                                    tracing::debug!("Found tool calls in final buffer: {:?}", calls);
                                    tool_calls = Some(calls);
                                }
                            }
                            done = ollama_resp.done;
                        }
                        Err(e) => {
                            tracing::error!("Failed to parse final buffer: {}. Buffer: {}", e, buffer_str);
                        }
                    }
                }
                tracing::debug!("Stream ended. Final state - content: '{}', tool_calls: {:?}, done: {}", content, tool_calls, done);
                break;
            }
        }
    }

    (content, tool_calls, done)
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
                tool_calls: None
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
                tool_calls: None
            }],
            stream: true,
            options: crate::ollama::OllamaOptions {
                enable_thinking: Some(true),
                context_length: Some(4096),
            },
            tools: None,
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
                tool_calls: None
            }],
            stream: true,
            options: crate::ollama::OllamaOptions {
                enable_thinking: None,
                context_length: None,
            },
            tools: None,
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
            enable_web_search: false,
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

        // Read the SSE stream to ensure the spawned task completes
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
        assert!(response_text.contains("Hello"), "Should contain 'Hello'");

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
            enable_web_search: false,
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

        // Handler now returns OK with SSE stream even if Ollama fails
        // The error occurs in the spawned task
        assert_eq!(response.status(), StatusCode::OK);

        // Read the stream - should be empty or close quickly due to error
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

        // Stream should be empty or only contain keep-alive messages
        let response_text = String::from_utf8_lossy(&collected_data);
        // Should not contain actual content from a successful response
        assert!(!response_text.contains("Hello"), "Should not contain successful response");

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
            enable_web_search: false,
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

        // Streaming architecture sends chunks individually
        // Verify that all words are present (they may be in separate data: lines)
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
            enable_web_search: false,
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

        // Read the stream to trigger the HTTP request in the spawned task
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
        assert!(response_text.contains("thinking"), "Should contain thinking response: {}", response_text);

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
            enable_web_search: false,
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

        // Read the stream to trigger the HTTP request in the spawned task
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
        assert!(response_text.contains("Normal response"), "Should contain normal response: {}", response_text);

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
            enable_web_search: false,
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
