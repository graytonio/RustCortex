# Personal AI Interface

A modern, Rust-based web UI for interacting with AI models hosted by Ollama.

## Features

- Clean, responsive chat interface
- Real-time streaming responses
- Full conversation history support
- Markdown rendering with syntax highlighting
- Model selection dropdown
- Support for multiple Ollama models
- Thinking mode toggle for enhanced reasoning
- Modern gradient UI design
- Server-Sent Events (SSE) for streaming

## Prerequisites

- Rust (1.70 or later)
- Ollama installed and running
- Ollama models downloaded (e.g., `ollama pull llama2`, `ollama pull mistral`)

## Installation

1. Make sure Ollama is running:
```bash
ollama serve
```

2. Download some models if you haven't already:
```bash
ollama pull llama2
ollama pull mistral
```

3. Build and run the application:
```bash
cargo run --release
```

4. Open your browser and navigate to:
```
http://localhost:3000
```

## Configuration

By default, the application connects to Ollama at `http://localhost:11434`. You can change this by setting the `OLLAMA_URL` environment variable:

```bash
OLLAMA_URL=http://your-ollama-server:11434 cargo run --release
```

## Usage

1. Select a model from the dropdown menu in the header
2. (Optional) Enable "Thinking Mode" toggle to see the AI's reasoning process
3. Type your message in the input box
4. Press Enter to send (Shift+Enter for new lines)
5. Watch the AI response stream in real-time
6. Click the refresh button (↻) to reload available models

### Thinking Mode

When enabled, thinking mode allows compatible models to show their reasoning process before providing an answer. This can help you understand how the AI arrives at its conclusions and can improve response quality for complex questions.

## API Endpoints

- `GET /api/models` - List available Ollama models
- `POST /api/chat` - Send a chat message and receive streaming response
- `GET /health` - Health check endpoint

## Architecture

- **Backend**: Axum web framework with async Rust
- **Frontend**: Vanilla JavaScript with Server-Sent Events
- **Communication**: REST API + SSE for streaming
- **AI Provider**: Ollama

### Newline Handling

Since SSE uses newlines as message delimiters, the application uses an escape/unescape mechanism:
- Backend escapes newlines (`\n` → `\\n`) before sending
- Frontend unescapes them (`\\n` → `\n`) after receiving

This ensures proper markdown rendering with paragraphs, headers, and code blocks.

## Development

To run in development mode with debug logging:

```bash
RUST_LOG=debug cargo run
```

### Debug Logging

The application includes detailed debug logging for the communication between the server and Ollama. This is helpful for troubleshooting and understanding the data flow.

To enable debug logging, set the `RUST_LOG` environment variable:

```bash
# Show all debug logs
RUST_LOG=debug cargo run

# Show only logs from this application
RUST_LOG=personal_ai_interface=debug cargo run

# Show trace-level logs for maximum detail
RUST_LOG=trace cargo run
```

When debug logging is enabled, you'll see:

- **Outgoing requests to Ollama**: Full JSON payload including model, messages, and options
- **Incoming chunks from Ollama**: Size of each data chunk received
- **Raw lines from Ollama**: Each JSON line before parsing
- **Parsed content**: The extracted message content from each response
- **Parse errors**: Any errors encountered while parsing Ollama responses
- **Stream lifecycle**: When the stream starts and ends

Example debug output:
```
DEBUG personal_ai_interface: Sending request to Ollama: {
  "model": "llama2",
  "messages": [
    {
      "role": "user",
      "content": "Hello"
    }
  ],
  "stream": true,
  "options": {
    "enable_thinking": false
  }
}
DEBUG personal_ai_interface: Received chunk of 156 bytes from Ollama
DEBUG personal_ai_interface: Raw line from Ollama: {"model":"llama2","message":{"role":"assistant","content":"Hello"},"done":false}
DEBUG personal_ai_interface: Parsed content: "Hello"
DEBUG personal_ai_interface: Stream ended
```

### Frontend Debug Logging

The frontend JavaScript also includes comprehensive debug logging. To enable it, edit `static/app.js`:

```javascript
// At the top of the file
const DEBUG = true;  // Enable debug logging
```

When enabled, detailed logs appear in the browser console (F12 → Console tab) showing:
- API requests and responses
- SSE stream processing
- Markdown rendering
- UI events and state changes

**Example frontend debug output:**
```
[2025-01-11T10:30:10.200Z] [API] Sending chat request to /api/chat
[2025-01-11T10:30:10.250Z] [SSE] Starting SSE stream
[2025-01-11T10:30:10.300Z] [SSE] Received chunk #1 (256 bytes)
[2025-01-11T10:30:10.305Z] [SSE] Parsed data event #1 {data: "Hello", dataLength: 5}
[2025-01-11T10:30:10.310Z] [RENDER] Rendering markdown {fullResponseLength: 5}
```

For more detailed debugging information, see [DEBUGGING.md](DEBUGGING.md).

## Testing

The project includes comprehensive test coverage for both backend and frontend.

### Backend Tests (Rust)

Run the backend tests with:

```bash
cargo test
```

This runs 21 tests covering:
- Request/response serialization
- Chat handler with thinking mode
- Model loading
- Space and newline preservation
- Error handling
- Ollama API integration

### Frontend Tests (JavaScript)

First, install the npm dependencies (only needed once):

```bash
npm install
```

Run the frontend tests with:

```bash
npm test
```

Or run tests in watch mode during development:

```bash
npm run test:watch
```

Generate coverage reports:

```bash
npm run test:coverage
```

The frontend test suite includes 24 tests covering:
- DOM element rendering
- Message display (user and assistant)
- Markdown parsing
- SSE stream processing
- Model selection
- Thinking mode toggle
- Input handling
- Error display
- Conversation history management

### Running All Tests

To run both backend and frontend tests:

```bash
cargo test && npm test
```

## Project Structure

```
.
├── Cargo.toml              # Rust dependencies
├── package.json            # Node.js dependencies for testing
├── src/
│   └── main.rs             # Backend server code (with tests)
├── static/
│   ├── index.html          # Frontend HTML
│   ├── style.css           # Styling
│   └── app.js              # Frontend JavaScript
├── tests/
│   ├── setup.js            # Jest test setup
│   └── app.test.js         # Frontend tests
├── README.md               # This file
├── DEBUGGING.md            # Debugging guide
├── MARKDOWN.md             # Markdown rendering documentation
└── NEWLINE_ESCAPING.md     # SSE newline escaping implementation
```

## License

MIT
