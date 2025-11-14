# Personal AI Interface

A modern web application for interacting with AI models hosted by Ollama, built with Rust (backend) and Svelte + Tailwind CSS (frontend).

## Features

- **Modern UI**: Built with Svelte and Tailwind CSS for a responsive, component-based interface
- **Real-time Streaming**: Server-Sent Events (SSE) for live response streaming
- **Full Conversation History**: Maintains context across the session
- **Markdown Rendering**: Rich text formatting with syntax highlighting (highlight.js)
- **Model Selection**: Easy dropdown to switch between available Ollama models
- **Thinking Mode**: Toggle to see the AI's reasoning process
- **Web Search Tool**: Enable AI models to search the web for current information using DuckDuckGo
- **Persistent Settings**: Automatically remembers your last selected model, thinking mode, and web search preferences
- **Gradient Design**: Beautiful, modern UI with smooth animations

## Tech Stack

### Backend
- **Rust** with Axum web framework
- **Type-safe API** with separated frontend/backend types
- **Modular architecture** with handlers, types, and Ollama client
- **Web Search Integration** with DuckDuckGo (urlencoding for query handling)
- **Tool Calling Support** for Ollama's function calling API

### Frontend
- **Svelte 5** for reactive components
- **Tailwind CSS 4** for styling
- **Vite** for build tooling
- **Marked** for markdown parsing
- **Highlight.js** for code syntax highlighting

## Prerequisites

- **Rust** (1.70 or later)
- **Node.js** (18 or later)
- **Ollama** installed and running
- **Ollama models** downloaded (e.g., `ollama pull llama2`, `ollama pull mistral`)

## Installation

### 1. Start Ollama

```bash
ollama serve
```

### 2. Download Models

```bash
ollama pull llama2
ollama pull mistral
```

### 3. Build Frontend

```bash
cd frontend
npm install
npm run build
cd ..
```

### 4. Run Backend

```bash
cargo run --release
```

### 5. Open Browser

Navigate to: `http://localhost:3000`

## Configuration

By default, the application connects to Ollama at `http://localhost:11434`. You can change this by setting the `OLLAMA_URL` environment variable:

```bash
OLLAMA_URL=http://your-ollama-server:11434 cargo run --release
```

## Usage

1. Select a model from the dropdown menu in the header
2. (Optional) Enable "Thinking Mode" toggle to see the AI's reasoning process
3. (Optional) Enable "Web Search" toggle to allow the AI to search the web for current information
4. Type your message in the input box
5. Press Enter to send (Shift+Enter for new lines)
6. Watch the AI response stream in real-time
7. Click the refresh button (↻) to reload available models

**Note**: Your model selection, thinking mode, and web search preferences are automatically saved and will be restored when you return to the application.

### Thinking Mode

When enabled, thinking mode allows compatible models to show their reasoning process before providing an answer. This can help you understand how the AI arrives at its conclusions and can improve response quality for complex questions.

### Web Search

When enabled, the web search feature provides AI models with the ability to search the internet for current information:
- **Tool Calling**: Uses Ollama's tool/function calling API to allow models to invoke web searches
- **DuckDuckGo Integration**: Searches are performed using DuckDuckGo (no API key required)
- **Automatic Execution**: When the model determines it needs current information, it will automatically search and incorporate the results
- **Multi-turn Conversations**: The system handles multiple tool calls in a single conversation seamlessly
- **Model Compatibility**: Works with Ollama models that support tool calling (e.g., Llama 3.1, Mistral)

**Example use cases**:
- "What's the current weather in New York?"
- "What are the latest news headlines today?"
- "Who won the most recent Super Bowl?"

### Persistent Settings

The application automatically saves your preferences to browser localStorage:
- **Model Selection**: Your last selected model is remembered
- **Thinking Mode**: Your thinking mode toggle state is preserved
- **Web Search**: Your web search toggle state is preserved
- Settings are restored when you reload or revisit the page
- If a saved model is no longer available, the app defaults to the first available model

## API Endpoints

- `GET /api/models` - List available Ollama models
- `POST /api/chat` - Send a chat message and receive streaming response
- `GET /health` - Health check endpoint

## Architecture

### Backend Structure
```
src/
├── main.rs              # Entry point
├── lib.rs               # App configuration & routing
├── ollama.rs            # Ollama client & server types
└── handlers/
    ├── mod.rs           # Module exports
    ├── types.rs         # Frontend API types & conversions
    ├── health.rs        # Health check endpoint
    ├── models.rs        # Model listing endpoint
    └── chat.rs          # Chat streaming endpoint
```

### Frontend Structure
```
frontend/
├── src/
│   ├── App.svelte           # Main application component
│   ├── app.css              # Tailwind directives
│   ├── main.js              # Entry point
│   └── lib/
│       ├── stores.js        # Svelte stores (state management)
│       ├── api.js           # API communication layer
│       ├── Header.svelte    # Header with model selector
│       ├── ChatMessage.svelte  # Individual message component
│       └── MessageInput.svelte # Input area component
├── tailwind.config.js   # Tailwind configuration
├── vite.config.js       # Vite build configuration
└── package.json
```

### Type Separation

The application maintains strict separation between frontend API types and Ollama server types:
- **Frontend Types** (`handlers/types.rs`): `ApiMessage`, `ApiModel`, `ChatRequest`, `ModelsResponse`
- **Ollama Types** (`ollama.rs`): `Message`, `Model`, `OllamaRequest`, `OllamaOptions`
- **Conversion Layer**: Automatic conversion via `From` traits

### SSE Newline Handling

Since SSE uses newlines as message delimiters, the application uses an escape/unescape mechanism:
- Backend escapes newlines (`\n` → `\\n`) before sending
- Frontend unescapes them (`\\n` → `\n`) after receiving

This ensures proper markdown rendering with paragraphs, headers, and code blocks.

## Development

### Backend Development

Run with debug logging:
```bash
RUST_LOG=debug cargo run
```

Run tests:
```bash
cargo test
```

### Frontend Development

For development with hot reload:

1. In one terminal, run the backend:
```bash
cargo run
```

2. In another terminal, run the Vite dev server:
```bash
cd frontend
npm run dev
```

3. Open `http://localhost:5173` (Vite proxies API calls to port 3000)

### Build for Production

```bash
cd frontend && npm run build && cd ..
cargo build --release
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
