# Thinking Mode Feature

## Overview

Thinking mode is a feature that allows AI models to show their reasoning process before providing an answer. When enabled, compatible models will display their thought process, helping users understand how the AI arrives at its conclusions.

## How to Use

1. Open the web interface at `http://localhost:3000`
2. Look for the "Thinking Mode" toggle in the header (next to the model selector)
3. Click the toggle to enable/disable thinking mode
4. The toggle will turn green when enabled
5. Send your message - the AI will show its reasoning if the model supports it

## UI Components

### Toggle Switch
- **Location**: Header, right side next to model selector
- **States**:
  - OFF (default): Gray background, slider on left
  - ON: Green background, slider on right
- **Visual**: Animated toggle slider with smooth transitions

## Technical Implementation

### Frontend (static/)

**HTML** (`index.html`):
```html
<div class="thinking-toggle">
    <label class="toggle-label">
        <input type="checkbox" id="thinking-mode" />
        <span class="toggle-slider"></span>
        <span class="toggle-text">Thinking Mode</span>
    </label>
</div>
```

**CSS** (`style.css`):
- Custom toggle switch with animations
- Green color (#4CAF50) when enabled
- Smooth slider transition (0.3s)

**JavaScript** (`app.js`):
```javascript
// Get toggle state
const enableThinking = thinkingModeToggle.checked;

// Include in API request
await streamResponse(currentModel, prompt, enableThinking);
```

### Backend (src/main.rs)

**Data Structures**:
```rust
// ChatRequest includes enable_thinking field
#[derive(Debug, Serialize, Deserialize)]
struct ChatRequest {
    model: String,
    prompt: String,
    stream: bool,
    enable_thinking: bool,  // New field
}

// OllamaOptions for passing to Ollama API
#[derive(Debug, Serialize, Deserialize)]
struct OllamaOptions {
    enable_thinking: Option<bool>,
}

// OllamaRequest includes optional options
#[derive(Debug, Serialize, Deserialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
    options: Option<OllamaOptions>,  // New field
}
```

**Request Flow**:
1. Frontend sends POST to `/api/chat` with `enable_thinking: true/false`
2. Backend receives ChatRequest and extracts `enable_thinking`
3. If enabled, creates `OllamaOptions` with `enable_thinking: Some(true)`
4. Sends request to Ollama with options included
5. Ollama responds with thinking process (if supported by model)
6. Backend streams response back to frontend via SSE

## API Changes

### POST /api/chat

**Request Body**:
```json
{
  "model": "llama2",
  "prompt": "Explain quantum computing",
  "stream": true,
  "enable_thinking": true
}
```

**Ollama Request** (when thinking mode enabled):
```json
{
  "model": "llama2",
  "prompt": "Explain quantum computing",
  "stream": true,
  "options": {
    "enable_thinking": true
  }
}
```

**Ollama Request** (when thinking mode disabled):
```json
{
  "model": "llama2",
  "prompt": "Explain quantum computing",
  "stream": true
}
```
Note: The `options` field is omitted entirely when thinking mode is disabled (using `skip_serializing_if`).

## Tests

### Unit Tests (4 tests)

1. **test_chat_request_with_thinking_mode**
   - Verifies ChatRequest deserializes with `enable_thinking: true`

2. **test_chat_request_default_thinking_mode**
   - Verifies default value is `false` when field is omitted

3. **test_ollama_request_with_thinking_options**
   - Verifies OllamaRequest serializes options correctly

4. **test_ollama_request_without_options**
   - Verifies options field is omitted when `None`

### Integration Tests (2 tests)

1. **test_chat_handler_with_thinking_mode**
   - Mocks Ollama server
   - Verifies request body includes `options.enable_thinking: true`
   - Confirms handler sends correct format to Ollama

2. **test_chat_handler_without_thinking_mode**
   - Mocks Ollama server
   - Verifies request body excludes `options` field
   - Confirms normal operation without thinking mode

All tests pass successfully:
```bash
cargo test | grep thinking
test tests::test_chat_request_default_thinking_mode ... ok
test tests::test_chat_request_with_thinking_mode ... ok
test tests::test_ollama_request_with_thinking_options ... ok
test tests::test_ollama_request_without_options ... ok
test tests::test_chat_handler_with_thinking_mode ... ok
test tests::test_chat_handler_without_thinking_mode ... ok
```

## Model Compatibility

Not all Ollama models support thinking mode. The feature is designed to gracefully handle models that don't support it:

- **Compatible models**: Will show thinking process when enabled
- **Incompatible models**: Will respond normally, ignoring the option
- **No errors**: The API won't fail if a model doesn't support thinking

## Benefits

1. **Transparency**: See how the AI reasons through problems
2. **Learning**: Understand the AI's thought process
3. **Quality**: Can lead to more thoughtful, detailed responses
4. **Debugging**: Helps identify where AI reasoning may go wrong
5. **Educational**: Great for teaching critical thinking

## Future Enhancements

Potential improvements for thinking mode:

1. **Visual Differentiation**: Display thinking process in a different color/style
2. **Collapsible Thinking**: Allow hiding/showing the reasoning section
3. **Thinking Depth**: Add slider to control how much thinking to show
4. **Model Detection**: Auto-detect which models support thinking mode
5. **Per-Model Settings**: Remember thinking mode preference per model
6. **Thinking Analytics**: Track how thinking mode affects response quality

## Troubleshooting

**Toggle doesn't change color**:
- Check browser console for JavaScript errors
- Verify CSS is loaded correctly

**Thinking mode not working**:
- Ensure your Ollama version supports the feature
- Check that the model you're using is compatible
- Verify the request payload in browser dev tools

**Tests failing**:
```bash
cargo test thinking
```
Should show all 6 thinking-related tests passing.
