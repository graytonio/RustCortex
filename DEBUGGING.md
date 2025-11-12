# Debugging Guide

This guide covers debugging techniques and tools for the Personal AI Interface.

## Important: Newline Escaping for SSE

**Critical Implementation Detail**: Server-Sent Events (SSE) uses newlines (`\n`) as message delimiters in the protocol. This means actual newlines in the content would break the SSE stream and prevent proper parsing.

### How It Works

To preserve newlines in AI responses (essential for markdown formatting), the application uses an escape/unescape mechanism:

**Backend (Rust)** - Escapes newlines before sending via SSE:
- `\` → `\\` (backslashes must be escaped first!)
- `\n` → `\\n` (converts to literal string "backslash-n")
- `\r` → `\\r` (converts to literal string "backslash-r")

**Frontend (JavaScript)** - Unescapes after receiving from SSE:
- `\\n` → `\n` (converts back to actual newline)
- `\\r` → `\r` (converts back to actual carriage return)
- `\\` → `\` (backslashes must be unescaped last!)

### Why This Matters for Debugging

When viewing debug logs:
- **Backend logs** will show `"Escaped content: "Hello\\n\\nWorld"`
- **Frontend logs** will show `"Unescaped data: "Hello\n\nWorld"`
- If you see `\\n` in the browser console *after* unescaping, the frontend unescaping is broken
- If you see raw newlines in backend SSE output, escaping is missing and SSE will break

This mechanism ensures markdown with multiple paragraphs, headers, lists, and code blocks renders correctly.

## Debug Logging

The application includes comprehensive debug logging for communication between the server and Ollama.

### Enabling Debug Logs

Set the `RUST_LOG` environment variable when running the application:

```bash
# Show all debug logs
RUST_LOG=debug cargo run

# Show only logs from this application (recommended)
RUST_LOG=personal_ai_interface=debug cargo run

# Show trace-level logs for maximum verbosity
RUST_LOG=trace cargo run

# In production (release build)
RUST_LOG=debug ./target/release/personal-ai-interface
```

### What Gets Logged

When debug logging is enabled, the following information is captured:

#### 1. Outgoing Requests to Ollama

Every request sent to Ollama is logged with full details:

```
DEBUG personal_ai_interface: Sending request to Ollama: {
  "model": "llama2",
  "messages": [
    {
      "role": "user",
      "content": "Explain quantum computing"
    },
    {
      "role": "assistant",
      "content": "Quantum computing is..."
    },
    {
      "role": "user",
      "content": "Tell me more"
    }
  ],
  "stream": true,
  "options": {
    "enable_thinking": false
  }
}
```

This shows:
- The model being used
- The complete conversation history
- Stream setting (always true)
- Whether thinking mode is enabled

#### 2. Incoming Data Chunks

Each chunk of data received from Ollama:

```
DEBUG personal_ai_interface: Received chunk of 256 bytes from Ollama
DEBUG personal_ai_interface: Received chunk of 189 bytes from Ollama
```

This helps identify:
- Network performance
- Buffering issues
- When data stops flowing

#### 3. Raw JSON Lines from Ollama

Each complete line received from Ollama before parsing:

```
DEBUG personal_ai_interface: Raw line from Ollama: {"model":"llama2","message":{"role":"assistant","content":"Quantum"},"done":false}
DEBUG personal_ai_interface: Raw line from Ollama: {"model":"llama2","message":{"role":"assistant","content":" computing"},"done":false}
DEBUG personal_ai_interface: Raw line from Ollama: {"model":"llama2","message":{"role":"assistant","content":" uses"},"done":false}
```

This is crucial for debugging:
- Message format issues
- Encoding problems
- Newline preservation
- Special character handling

#### 4. Parsed Content

The extracted content after successful parsing:

```
DEBUG personal_ai_interface: Parsed content: "Quantum"
DEBUG personal_ai_interface: Parsed content: " computing"
DEBUG personal_ai_interface: Parsed content: " uses"
DEBUG personal_ai_interface: Parsed content: "\n\n"
DEBUG personal_ai_interface: Parsed content: "Here are the key concepts:"
```

This shows:
- What content is being extracted
- Whether spaces/newlines are preserved
- Token-by-token streaming

#### 5. Parsing Errors

Any errors encountered while parsing responses:

```
DEBUG personal_ai_interface: Failed to parse Ollama response: EOF while parsing a value at line 1 column 45 - Line: {"model":"llama2","message":{"role":"assista
```

This helps identify:
- Incomplete JSON
- Malformed responses
- Network interruptions

#### 6. Stream Lifecycle

When the stream ends:

```
DEBUG personal_ai_interface: Stream ended
```

Or if there's a final buffer to process:

```
DEBUG personal_ai_interface: Processing final buffer: {"model":"llama2","done":true}
DEBUG personal_ai_interface: Stream ended
```

## Common Debugging Scenarios

### Problem: Words Running Together

**Symptom**: AI responses display without spaces

**Debug approach**:
```bash
RUST_LOG=personal_ai_interface=debug cargo run
```

Look for:
- Check "Raw line from Ollama" - are spaces present?
- Check "Parsed content" - are spaces being extracted?

### Problem: Missing Line Breaks

**Symptom**: Headers and lists appear on the same line

**Debug approach (Backend)**:
```bash
RUST_LOG=personal_ai_interface=debug cargo run
```

Look for:
- Lines with `Parsed content: "\n\n"` or `Parsed content: "\n"`
- If these are missing, Ollama isn't sending newlines

**Debug approach (Frontend)**:

Set `DEBUG = true` in `static/app.js` and check browser console for:
```
[SSE] Parsed data event #X {data: "\n\n", dataLength: 2, containsNewline: true}
```

- If backend shows newlines but frontend doesn't, check SSE parsing in `app.js`
- If frontend receives newlines but they don't render, check markdown configuration

### Problem: Slow Response

**Symptom**: AI takes a long time to respond

**Debug approach**:
```bash
RUST_LOG=debug cargo run
```

Look for:
- Time between "Sending request to Ollama" and first "Received chunk"
- Size of chunks - very small chunks (<50 bytes) indicate slow generation
- Long gaps between "Received chunk" messages

### Problem: Connection Issues

**Symptom**: "Failed to communicate with Ollama" errors

**Debug approach**:
```bash
RUST_LOG=debug cargo run
```

Look for:
- "Sending request to Ollama" followed by error
- Check Ollama is running: `curl http://localhost:11434/api/tags`

### Problem: Thinking Mode Not Working

**Symptom**: Thinking mode toggle doesn't affect responses

**Debug approach**:
```bash
RUST_LOG=personal_ai_interface=debug cargo run
```

Look in the request JSON for:
```json
"options": {
  "enable_thinking": true
}
```

If it's always `false`, check frontend is sending the parameter correctly.

## Frontend Debugging

The frontend includes comprehensive debug logging that can be enabled/disabled via the `DEBUG` constant.

### Enabling Frontend Debug Logs

Edit `static/app.js` and set the DEBUG flag:

```javascript
// At the top of app.js
const DEBUG = true;  // Enable debug logging
const DEBUG = false; // Disable debug logging (production)
```

When enabled, detailed logs will appear in the browser console (F12 → Console tab).

### Frontend Debug Log Categories

#### 1. **INIT** - Application Initialization

Logs application startup and configuration:

```
[2025-01-11T10:30:00.123Z] [INIT] Application initializing
[2025-01-11T10:30:00.125Z] [INIT] Configured marked.js {breaks: true, gfm: true, ...}
[2025-01-11T10:30:00.126Z] [INIT] Thinking mode disabled by default
[2025-01-11T10:30:00.130Z] [INIT] Application initialized
```

#### 2. **API** - HTTP Requests and Responses

Logs all API calls to the backend:

```
[2025-01-11T10:30:01.000Z] [API] Fetching models from /api/models
[2025-01-11T10:30:01.150Z] [API] Received models response {models: [{name: "llama2"}, ...]}
[2025-01-11T10:30:10.000Z] [API] Sending chat request to /api/chat {model: "llama2", messages: [...], ...}
```

#### 3. **SSE** - Server-Sent Events Stream Processing

Logs detailed information about the SSE stream:

```
[2025-01-11T10:30:10.200Z] [SSE] Starting SSE stream
[2025-01-11T10:30:10.250Z] [SSE] Received chunk #1 (256 bytes)
[2025-01-11T10:30:10.251Z] [SSE] Processing 3 lines from buffer
[2025-01-11T10:30:10.252Z] [SSE] Raw SSE line {line: "data: Hello"}
[2025-01-11T10:30:10.253Z] [SSE] Parsed data event #1 {data: "Hello", dataLength: 5, containsNewline: false}
[2025-01-11T10:30:10.300Z] [SSE] Received chunk #2 (189 bytes)
[2025-01-11T10:30:10.301Z] [SSE] Processing 2 lines from buffer
[2025-01-11T10:30:10.302Z] [SSE] Raw SSE line {line: "data: \n\n"}
[2025-01-11T10:30:10.303Z] [SSE] Parsed data event #2 {data: "\n\n", dataLength: 2, containsNewline: true}
[2025-01-11T10:30:11.000Z] [SSE] Stream ended {totalChunks: 15, totalDataEvents: 45, responseLength: 234}
```

This is critical for debugging:
- Newline preservation issues
- Space handling
- Chunk boundaries
- Stream completion

#### 4. **RENDER** - Markdown Rendering

Logs markdown parsing and rendering:

```
[2025-01-11T10:30:10.254Z] [RENDER] Rendering markdown {fullResponseLength: 5, lastChunk: "Hello"}
[2025-01-11T10:30:10.304Z] [RENDER] Rendering markdown {fullResponseLength: 7, lastChunk: "\n\n"}
[2025-01-11T10:30:11.100Z] [RENDER] Final markdown render {responseLength: 234, response: "Hello\n\n..."}
[2025-01-11T10:30:11.101Z] [RENDER] Rendering assistant message as markdown
```

#### 5. **UI** - User Interface Events

Logs user interactions and UI updates:

```
[2025-01-11T10:30:09.500Z] [UI] Sending message {prompt: "Hello", model: "llama2"}
[2025-01-11T10:30:09.501Z] [UI] Adding user message {role: "user", contentLength: 5, streaming: false, isMarkdown: false}
[2025-01-11T10:30:10.200Z] [UI] Adding assistant message {role: "assistant", contentLength: 0, streaming: true, isMarkdown: true}
[2025-01-11T10:30:11.200Z] [UI] Removing error message
```

#### 6. **STATE** - Application State Changes

Logs state management:

```
[2025-01-11T10:30:09.502Z] [STATE] Updated conversation history {messageCount: 1, history: [{role: "user", ...}]}
[2025-01-11T10:30:11.101Z] [STATE] Added assistant response to history {responseLength: 234, totalMessages: 2}
[2025-01-11T10:30:15.000Z] [STATE] Cleared conversation history and messages {previousHistoryLength: 2}
```

#### 7. **CONFIG** - Configuration Changes

Logs configuration updates:

```
[2025-01-11T10:30:09.600Z] [CONFIG] Starting stream {model: "llama2", thinkingMode: false, messageCount: 1}
[2025-01-11T10:30:15.001Z] [CONFIG] Model changed {from: "llama2", to: "mistral"}
```

#### 8. **ERROR** - Errors and Exceptions

Logs all errors:

```
[2025-01-11T10:31:00.000Z] [ERROR] Displaying error message {message: "Failed to load models. Is Ollama running?"}
[2025-01-11T10:31:05.000Z] [ERROR] Stream error occurred Error: HTTP error! status: 500
```

### Browser Console

Open browser developer tools (F12) and check:

1. **Console tab** (most important):
   - Debug logs (when DEBUG=true)
   - JavaScript errors
   - Network timing

2. **Network tab**:
   - See SSE connection to `/api/chat`
   - View raw SSE data
   - Check request/response headers

3. **Sources tab**:
   - Set breakpoints in `app.js`
   - Step through code execution

## Advanced Debugging

### Using rust-gdb

For deep debugging:

```bash
# Build with debug symbols
cargo build

# Run with debugger
rust-gdb ./target/debug/personal-ai-interface
```

### Capturing Network Traffic

Use `tcpdump` or `wireshark` to capture Ollama traffic:

```bash
# Capture traffic on Ollama port
sudo tcpdump -i lo -A 'port 11434'
```

### Testing Ollama Directly

Test Ollama without the UI:

```bash
curl http://localhost:11434/api/chat -d '{
  "model": "llama2",
  "messages": [{"role": "user", "content": "Hello"}],
  "stream": true
}'
```

## Performance Profiling

### Backend Performance

```bash
# Install cargo-flamegraph
cargo install flamegraph

# Generate flamegraph
cargo flamegraph
```

### Frontend Performance

Use browser's Performance tab to profile:
1. Open DevTools (F12)
2. Go to Performance tab
3. Click Record
4. Send a message
5. Stop recording and analyze

## Log File Management

### Redirecting Logs to File

```bash
# Save all logs to file
RUST_LOG=debug cargo run 2>&1 | tee debug.log

# Only save error logs
RUST_LOG=error cargo run 2> error.log
```

### Log Filtering

```bash
# Filter for specific patterns
RUST_LOG=debug cargo run 2>&1 | grep "Parsed content"

# Exclude certain patterns
RUST_LOG=debug cargo run 2>&1 | grep -v "Received chunk"
```

## Troubleshooting Checklist

### Backend
- [ ] Ollama is running (`ollama serve`)
- [ ] Models are downloaded (`ollama list`)
- [ ] Backend debug logging is enabled (`RUST_LOG=debug`)
- [ ] Backend logs show "Sending request to Ollama"
- [ ] Backend logs show "Received chunk" messages
- [ ] Backend logs show "Raw line from Ollama"
- [ ] Backend logs show "Parsed content" messages
- [ ] No "Failed to parse" error messages

### Frontend
- [ ] Frontend debug logging is enabled (`DEBUG = true` in `app.js`)
- [ ] Browser console shows no JavaScript errors
- [ ] Console shows "[INIT] Application initialized"
- [ ] Console shows "[API] Sending chat request"
- [ ] Console shows "[SSE] Starting SSE stream"
- [ ] Console shows "[SSE] Received chunk" messages
- [ ] Console shows "[SSE] Parsed data event" messages
- [ ] Console shows "[RENDER] Rendering markdown"
- [ ] Network tab shows successful SSE connection to `/api/chat`
- [ ] Network tab shows 200 status for `/api/models`

## Combined Backend + Frontend Debugging

For complete end-to-end debugging, enable both backend and frontend logging:

1. **Start backend with debug logging**:
   ```bash
   RUST_LOG=debug cargo run
   ```

2. **Enable frontend debug logging**:
   Edit `static/app.js` and set `DEBUG = true`

3. **Open browser developer tools**:
   Press F12 and go to Console tab

4. **Send a message and watch both logs**:

   You should see a coordinated flow:

   **Browser Console**:
   ```
   [UI] Sending message {prompt: "Hello", model: "llama2"}
   [API] Sending chat request to /api/chat {...}
   [SSE] Starting SSE stream
   [SSE] Received chunk #1 (256 bytes)
   [SSE] Parsed data event #1 {data: "Hello", ...}
   ```

   **Terminal (Backend)**:
   ```
   DEBUG Sending request to Ollama: {...}
   DEBUG Received chunk of 256 bytes from Ollama
   DEBUG Raw line from Ollama: {"model":"llama2",...}
   DEBUG Parsed content: "Hello"
   ```

This combined approach lets you trace exactly how data flows from:
- Ollama → Backend → Frontend → Browser

## Getting Help

If you encounter issues:

1. Enable both backend and frontend debug logging
2. Capture the complete output from both
3. Check browser console for errors
4. Test Ollama directly with curl
5. Open an issue with:
   - Backend debug logs
   - Frontend console output (screenshot or copy-paste)
   - Browser Network tab screenshot
   - Steps to reproduce
   - Expected vs actual behavior
