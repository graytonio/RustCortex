# Newline Escaping Implementation

## Problem

Server-Sent Events (SSE) uses newlines (`\n`) as the protocol delimiter to separate individual events. When AI responses contain actual newlines (which they do for markdown formatting with multiple paragraphs, headers, lists, etc.), these newlines would be interpreted as SSE event boundaries, breaking the stream and causing parsing errors.

## Example of the Problem

Without escaping, if Ollama sends:
```
Hello

World
```

The SSE stream would look like:
```
data: Hello

data: World
```

The empty line between "Hello" and "World" would be interpreted as an SSE event boundary, causing the client to think the first event ended prematurely.

## Solution

Escape newlines before sending them through SSE, then unescape them on the client side.

### Backend Implementation (Rust)

Location: `src/main.rs`, lines 227-231 and 267-271

```rust
// Escape newlines for SSE transmission
let escaped_content = msg.content
    .replace("\\", "\\\\")  // Escape backslashes first
    .replace("\n", "\\n")   // Escape newlines
    .replace("\r", "\\r");  // Escape carriage returns
```

**Order is critical**: Backslashes must be escaped first! Otherwise:
- Original: `\n`
- After escape newlines: `\\n` (correct)
- After escape backslashes: `\\\\n` (wrong!)

Correct order:
- Original: `\n`
- After escape backslashes: `\n` (unchanged, no backslashes to escape)
- After escape newlines: `\\n` (correct)

### Frontend Implementation (JavaScript)

Location: `static/app.js`, lines 274-277

```javascript
// Unescape the content (server escaped newlines for SSE transmission)
const unescapedData = data
    .replace(/\\n/g, '\n')   // Unescape newlines
    .replace(/\\r/g, '\r')   // Unescape carriage returns
    .replace(/\\\\/g, '\\'); // Unescape backslashes (must be last)
```

**Order is critical**: Backslashes must be unescaped last! Otherwise:
- Received: `\\n`
- After unescape backslashes: `\n` (wrong! this is already a newline)
- After unescape newlines: `\n` (no change, already a newline)

Correct order:
- Received: `\\n`
- After unescape newlines: `\n` (correct! converted to actual newline)
- After unescape backslashes: `\n` (no change, no double-backslashes to unescape)

## Testing

### Backend Tests

The existing test `test_chat_handler_preserves_newlines` verifies that newlines are properly escaped in the SSE stream.

### Frontend Tests

Tests in `tests/app.test.js`:
- `should unescape newlines from SSE content` - Tests basic newline unescaping
- `should unescape backslashes correctly` - Tests that backslash escaping order is correct

## Debug Logging

When debugging with `RUST_LOG=debug` and `DEBUG=true`:

**Backend logs:**
```
DEBUG Parsed content: "Hello\n\nWorld"
DEBUG Escaped content: "Hello\\n\\nWorld"
```

**Frontend logs:**
```
[SSE] Parsed data event #1 (escaped) {data: "Hello\\n\\nWorld", containsEscapedNewline: true}
[SSE] Unescaped data event #1 {data: "Hello\n\nWorld", containsNewline: true}
```

## Edge Cases Handled

1. **Multiple consecutive newlines**: `\n\n\n` → `\\n\\n\\n` → `\n\n\n` ✓
2. **Backslashes before newlines**: `\n` → `\\n` → `\n` ✓
3. **Double backslashes**: `\\` → `\\\\` → `\\` ✓
4. **Windows line endings**: `\r\n` → `\\r\\n` → `\r\n` ✓
5. **Empty strings**: `""` → `""` → `""` ✓

## Alternative Solutions Considered

### 1. Base64 Encoding
**Pros**: No escaping needed, handles all characters
**Cons**: 33% size overhead, harder to debug (can't read logs)

### 2. URL Encoding
**Pros**: Standard, well-tested
**Cons**: More overhead than simple escaping, harder to read in logs

### 3. JSON Encoding
**Pros**: Standard, handles all escape sequences
**Cons**: Requires JSON parsing overhead, adds quotes around strings

**Decision**: Simple string replacement was chosen for:
- Minimal overhead (only escapes what's needed)
- Easy to debug (can see content in logs)
- Simple to understand and maintain
- No additional dependencies

## Troubleshooting

### Symptom: Headers and lists run together on same line

**Cause**: Newlines are being lost somewhere in the pipeline

**Debug steps**:
1. Check backend logs for `"Escaped content:"` - should show `\\n`
2. Check frontend logs for `"Unescaped data:"` - should show actual newlines
3. If backend shows `\n` instead of `\\n`, escaping is broken
4. If frontend shows `\\n` after unescaping, unescaping is broken

### Symptom: Backslashes appearing in output

**Cause**: Unescaping order is wrong or missing

**Debug steps**:
1. Check if you see `\\n` in the rendered output
2. Verify unescape order: newlines first, then backslashes
3. Check browser console for escaped vs unescaped logs

### Symptom: SSE stream breaking/disconnecting

**Cause**: Newlines not being escaped on backend

**Debug steps**:
1. Check browser Network tab for SSE connection errors
2. Look for raw `\n` in backend SSE output (should be `\\n`)
3. Verify escaping is happening before `Event::default().data()`

## Future Improvements

If performance becomes an issue with very large responses:
1. Benchmark escape/unescape overhead
2. Consider using a rope data structure for efficient string building
3. Consider streaming escape/unescape (process chunks without building full string)

Current implementation is simple and efficient enough for typical AI responses.
