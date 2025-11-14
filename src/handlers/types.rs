use serde::{Deserialize, Serialize};
use serde_json::json;

/// Message format for frontend API
/// Represents a single message in the conversation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApiMessage {
    pub role: String,
    pub content: String,
}

/// Request from frontend to start a chat conversation
#[derive(Debug, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ApiMessage>,
    #[serde(default)]
    pub stream: bool,
    #[serde(default)]
    pub enable_thinking: bool,
    #[serde(default = "default_context_size")]
    pub context_size: i32,
    #[serde(default)]
    pub enable_web_search: bool,
}

fn default_context_size() -> i32 {
    4096
}

/// Model information returned to frontend
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ApiModel {
    pub name: String,
    pub modified_at: String,
    pub size: u64,
}

/// Response containing list of available models
#[derive(Debug, Serialize, Deserialize)]
pub struct ModelsResponse {
    pub models: Vec<ApiModel>,
}

// Conversion implementations
impl From<crate::ollama::Message> for ApiMessage {
    fn from(msg: crate::ollama::Message) -> Self {
        ApiMessage {
            role: msg.role,
            content: msg.content,
        }
    }
}

impl From<ApiMessage> for crate::ollama::Message {
    fn from(msg: ApiMessage) -> Self {
        crate::ollama::Message {
            role: msg.role,
            content: msg.content,
            tool_calls: None
        }
    }
}

impl From<crate::ollama::Model> for ApiModel {
    fn from(model: crate::ollama::Model) -> Self {
        ApiModel {
            name: model.name,
            modified_at: model.modified_at,
            size: model.size,
        }
    }
}

impl ChatRequest {
    /// Convert frontend chat request to Ollama request options
    pub fn to_ollama_options(&self) -> crate::ollama::OllamaOptions {
        crate::ollama::OllamaOptions {
            enable_thinking: Some(self.enable_thinking),
            context_length: Some(self.context_size),
        }
    }

    /// Convert frontend messages to Ollama messages
    pub fn to_ollama_messages(&self) -> Vec<crate::ollama::Message> {
        self.messages
            .iter()
            .map(|msg| crate::ollama::Message {
                role: msg.role.clone(),
                content: msg.content.clone(),
                tool_calls: None
            })
            .collect()
    }

    /// Build tools array if web search is enabled
    pub fn to_ollama_tools(&self) -> Option<Vec<crate::ollama::Tool>> {
        if !self.enable_web_search {
            return None;
        }

        Some(vec![crate::ollama::Tool {
            tool_type: "function".to_string(),
            function: crate::ollama::ToolFunction {
                name: "web_search".to_string(),
                description: "Search the web for current information. Use this when you need up-to-date information, facts, or data that may not be in your training data.".to_string(),
                parameters: json!({
                    "type": "object",
                    "required": ["query"],
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "The search query to look up on the web"
                        }
                    }
                }),
            },
        }])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_api_message_to_ollama_message() {
        let api_msg = ApiMessage {
            role: "user".to_string(),
            content: "Hello".to_string(),
        };

        let ollama_msg: crate::ollama::Message = api_msg.clone().into();
        assert_eq!(ollama_msg.role, "user");
        assert_eq!(ollama_msg.content, "Hello");
    }

    #[test]
    fn test_ollama_message_to_api_message() {
        let ollama_msg = crate::ollama::Message {
            role: "assistant".to_string(),
            content: "Hi there".to_string(),
            tool_calls: None
        };

        let api_msg: ApiMessage = ollama_msg.into();
        assert_eq!(api_msg.role, "assistant");
        assert_eq!(api_msg.content, "Hi there");
    }

    #[test]
    fn test_ollama_model_to_api_model() {
        let ollama_model = crate::ollama::Model {
            name: "llama2".to_string(),
            modified_at: "2024-01-01T00:00:00Z".to_string(),
            size: 1234567890,
        };

        let api_model: ApiModel = ollama_model.into();
        assert_eq!(api_model.name, "llama2");
        assert_eq!(api_model.modified_at, "2024-01-01T00:00:00Z");
        assert_eq!(api_model.size, 1234567890);
    }

    #[test]
    fn test_chat_request_to_ollama_options() {
        let request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![],
            stream: true,
            enable_thinking: true,
            context_size: 8192,
            enable_web_search: false,
        };

        let options = request.to_ollama_options();
        assert_eq!(options.enable_thinking, Some(true));
        assert_eq!(options.context_length, Some(8192));
    }

    #[test]
    fn test_chat_request_to_ollama_messages() {
        let request = ChatRequest {
            model: "llama2".to_string(),
            messages: vec![
                ApiMessage {
                    role: "user".to_string(),
                    content: "Hello".to_string(),
                },
                ApiMessage {
                    role: "assistant".to_string(),
                    content: "Hi".to_string(),
                },
            ],
            stream: true,
            enable_thinking: false,
            context_size: 4096,
            enable_web_search: false,
        };

        let ollama_messages = request.to_ollama_messages();
        assert_eq!(ollama_messages.len(), 2);
        assert_eq!(ollama_messages[0].role, "user");
        assert_eq!(ollama_messages[0].content, "Hello");
        assert_eq!(ollama_messages[1].role, "assistant");
        assert_eq!(ollama_messages[1].content, "Hi");
    }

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
    fn test_chat_request_default_values() {
        let json = r#"{"model":"llama2","messages":[]}"#;
        let request: ChatRequest = serde_json::from_str(json).unwrap();

        assert_eq!(request.stream, false);
        assert_eq!(request.enable_thinking, false);
        assert_eq!(request.context_size, 4096);
    }

    #[test]
    fn test_models_response_serialization() {
        let response = ModelsResponse {
            models: vec![
                ApiModel {
                    name: "llama2".to_string(),
                    modified_at: "2024-01-01T00:00:00Z".to_string(),
                    size: 1234567890,
                },
                ApiModel {
                    name: "mistral".to_string(),
                    modified_at: "2024-01-02T00:00:00Z".to_string(),
                    size: 9876543210,
                },
            ],
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("llama2"));
        assert!(json.contains("mistral"));
    }
}
