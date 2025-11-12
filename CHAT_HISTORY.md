# Chat History Feature

## Overview

The application now sends the entire conversation history to Ollama with each request, allowing the AI model to maintain context across multiple messages in a conversation.

## Key Changes

### Backend Changes

**1. Data Structure Updates**

Added `Message` struct for representing chat messages:
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Message {
    role: String,     // "user" or "assistant"
    content: String,  // Message content
}
```

Updated `ChatRequest` to use messages array:
```rust
struct ChatRequest {
    model: String,
    messages: Vec<Message>,  // Changed from single prompt
    stream: bool,
    enable_thinking: bool,
}
```

Updated `OllamaRequest` for the chat API:
```rust
struct OllamaRequest {
    model: String,
    messages: Vec<Message>,  // Full conversation history
    stream: bool,
    options: Option<OllamaOptions>,
}
```

Updated `OllamaResponse` to match chat API format:
```rust
struct OllamaResponse {
    model: String,
    message: Option<OllamaMessage>,  // Changed from response field
    done: bool,
}

struct OllamaMessage {
    role: String,
    content: String,
}
```

**2. API Endpoint Change**

- Changed from `/api/generate` to `/api/chat`
- The chat endpoint supports conversation history

**3. Response Streaming**

Updated streaming logic to extract content from the `message.content` field instead of the `response` field.

### Frontend Changes

**1. Conversation State Management**

Added conversation history tracking:
```javascript
let conversationHistory = [];
```

**2. Message Tracking**

When sending a message:
1. Add user message to UI and history
2. Send full conversation history to backend
3. Receive assistant response
4. Add assistant response to history

**3. Model Switching**

When user switches models, conversation history is cleared to start fresh.

## API Format

### Request Format

**Old (single prompt):**
```json
{
  "model": "llama2",
  "prompt": "Hello",
  "stream": true
}
```

**New (conversation history):**
```json
{
  "model": "llama2",
  "messages": [
    {"role": "user", "content": "Hello"},
    {"role": "assistant", "content": "Hi there!"},
    {"role": "user", "content": "How are you?"}
  ],
  "stream": true,
  "enable_thinking": false
}
```

### Response Format

**Old (generate API):**
```json
{"model": "llama2", "response": "I'm doing well", "done": false}
```

**New (chat API):**
```json
{
  "model": "llama2",
  "message": {
    "role": "assistant",
    "content": "I'm doing well"
  },
  "done": false
}
```

## Benefits

1. **Context Awareness**: AI remembers previous messages in the conversation
2. **Natural Dialogue**: Enables back-and-forth conversations
3. **Better Responses**: AI can reference earlier parts of the conversation
4. **Follow-up Questions**: Users can ask clarifying questions
5. **Multi-turn Reasoning**: Complex queries can be broken down across multiple messages

## Implementation Details

### Message Flow

1. **User Input**
   - User types message
   - Message added to UI
   - Message appended to `conversationHistory` array

2. **API Request**
   - Entire `conversationHistory` sent to backend
   - Backend forwards to Ollama's `/api/chat` endpoint

3. **Streaming Response**
   - Backend streams response chunks
   - Frontend accumulates full response
   - Full response added to `conversationHistory`

4. **Context Preservation**
   - All subsequent messages include full history
   - AI has access to entire conversation

### History Management

**Clearing History:**
- Switching models clears history
- Ensures conversations don't mix between models
- UI messages are also cleared

**Future Enhancements:**
- Add "Clear Chat" button
- Export conversation history
- Save/load conversations
- Limit history to last N messages for performance
- Context window management

## Testing

All 20 tests pass, including:

- Message serialization/deserialization tests
- Chat request with conversation history
- Response parsing with message format
- End-to-end conversation flow
- Thinking mode with chat history

## Example Conversation

```
User: What is the capital of France?
AI: The capital of France is Paris.

User: How many people live there?  [AI has context - knows "there" = Paris]
AI: Paris has approximately 2.2 million people in the city proper...

User: What's the most famous landmark?  [AI knows we're talking about Paris]
AI: The most famous landmark in Paris is the Eiffel Tower...
```

Without chat history, the AI wouldn't know what "there" or "the most famous landmark" refers to.

## Migration Notes

- Old single-prompt format is no longer supported
- All requests must include `messages` array
- Responses now use `message.content` instead of `response`
- Endpoint changed from `/api/generate` to `/api/chat`
- Tests updated to reflect new format

## Performance Considerations

- Longer conversations = larger requests
- May need to implement context window limits
- Consider summarization for very long conversations
- Monitor token usage with extended histories
