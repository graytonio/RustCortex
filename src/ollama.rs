use axum::{body::Bytes};
use futures::Stream;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enable_thinking: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none", rename = "num_ctx")]
    pub context_length: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub function: ToolCallFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallFunction {
    pub name: String,
    pub arguments: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolFunction {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OllamaRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub stream: bool,
    pub options: OllamaOptions,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<Tool>>,
}



#[derive(Debug, Serialize, Deserialize)]
struct ModelsResponse {
    models: Vec<Model>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Model {
    pub name: String,
    pub modified_at: String,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct OllamaClient {
    base_url: String,
    http_client: reqwest::Client,
}

impl OllamaClient {
    pub fn new(base_url: String) -> Self {
        OllamaClient { base_url: base_url, http_client: reqwest::Client::new() }
    }

    pub async fn list_models(
        &self,
    ) -> Result<Vec<Model>, String> {
        let url = format!("{}/api/tags", self.base_url);

        let response = self.http_client
            .get(&url)
            .send()
            .await
            .map_err(|e| e.to_string())?;
    
        if !response.status().is_success() {
            return Err("Failed to fetch models from Ollama".to_string())
        }

        let models = response
            .json::<ModelsResponse>()
            .await
            .map_err(|e| e.to_string())?;

        Ok(models.models)
    }

    pub async fn generate_chat_answer(
        &self,
        model: String,
        messages: Vec<Message>,
        options: OllamaOptions,
        tools: Option<Vec<Tool>>,
    ) -> Result<impl Stream<Item = reqwest::Result<Bytes>>, String> {
        let url = format!("{}/api/chat", self.base_url);

        let payload = OllamaRequest {
            model: model,
            messages: messages,
            stream: true,
            options: options,
            tools: tools,
        };

        let response = self.http_client
            .post(&url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            tracing::error!("API Request Failed: {:?}", response.bytes().await);
            return Err("Failed to generate new chat message".to_string())
        }

        Ok(response.bytes_stream())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_deserialization() {
        let json = r#"{
            "name": "mistral:latest",
            "modified_at": "2024-01-01T00:00:00Z",
            "size": 9876543210
        }"#;

        let model: Model = serde_json::from_str(json).unwrap();

        assert_eq!(model.name, "mistral:latest");
        assert_eq!(model.modified_at, "2024-01-01T00:00:00Z");
        assert_eq!(model.size, 9876543210);
    }

    #[test]
    fn test_message_serialization() {
        let message = Message {
            role: "user".to_string(),
            content: "Hello".to_string(),
            tool_calls: None,
        };

        let json = serde_json::to_string(&message).unwrap();
        assert!(json.contains("user"));
        assert!(json.contains("Hello"));
    }

    #[test]
    fn test_ollama_options_serialization_with_values() {
        let options = OllamaOptions {
            enable_thinking: Some(true),
            context_length: Some(4096),
        };

        let json = serde_json::to_string(&options).unwrap();
        assert!(json.contains("enable_thinking"));
        assert!(json.contains("num_ctx"));
    }

    #[test]
    fn test_ollama_options_serialization_without_values() {
        let options = OllamaOptions {
            enable_thinking: None,
            context_length: None,
        };

        let json = serde_json::to_string(&options).unwrap();
        // Fields should be omitted when None
        assert!(!json.contains("enable_thinking"));
        assert!(!json.contains("num_ctx"));
    }

    #[test]
    fn test_ollama_client_can_be_cloned() {
        let client = OllamaClient::new("http://localhost:11434".to_string());
        let cloned = client.clone();

        // Just verify cloning works without panicking
        drop(cloned);
    }
}
