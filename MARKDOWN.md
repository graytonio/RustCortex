# Markdown Rendering

## Overview

The application now supports full markdown rendering for AI assistant messages, including code syntax highlighting. This allows the AI to provide rich, formatted responses with code examples, lists, tables, and more.

## Features

### Supported Markdown Elements

1. **Headers** - All levels (H1-H6)
2. **Bold and Italic** - Using `**bold**` and `*italic*`
3. **Code Blocks** - With syntax highlighting for 180+ languages
4. **Inline Code** - Using backticks
5. **Lists** - Both ordered and unordered
6. **Links** - Clickable hyperlinks
7. **Blockquotes** - For emphasis or citations
8. **Tables** - Formatted data tables
9. **Horizontal Rules** - Visual separators

### Syntax Highlighting

Code blocks automatically detect the language and apply appropriate syntax highlighting using Highlight.js. Supported languages include:

- JavaScript/TypeScript
- Python
- Rust
- Java
- C/C++
- Go
- HTML/CSS
- SQL
- Bash/Shell
- And 170+ more languages

## Implementation

### Libraries Used

**Marked.js** (v11.0+)
- Fast markdown parser
- GitHub Flavored Markdown (GFM) support
- Line breaks support

**Highlight.js** (v11.9.0)
- Automatic language detection
- 180+ language syntaxes
- GitHub Dark theme

### Configuration

```javascript
marked.setOptions({
    highlight: function(code, lang) {
        if (lang && hljs.getLanguage(lang)) {
            return hljs.highlight(code, { language: lang }).value;
        }
        return hljs.highlightAuto(code).value;
    },
    breaks: true,  // Convert line breaks to <br>
    gfm: true      // Enable GitHub Flavored Markdown
});
```

### Rendering Logic

**User Messages**: Plain text (no markdown rendering for security)
**Assistant Messages**: Full markdown rendering with syntax highlighting

The markdown is re-rendered on every streaming update, so formatted content appears progressively as the AI responds.

## Examples

### Code Example

When the AI sends:
````
Here's a Python example:

```python
def fibonacci(n):
    if n <= 1:
        return n
    return fibonacci(n-1) + fibonacci(n-2)

print(fibonacci(10))
```
````

It renders as a syntax-highlighted code block with proper indentation.

### Lists

```markdown
Here are the steps:

1. First step
2. Second step
   - Sub-item A
   - Sub-item B
3. Third step
```

Renders as properly formatted nested lists.

### Tables

```markdown
| Language | Type       | Speed |
|----------|------------|-------|
| Rust     | Compiled   | Fast  |
| Python   | Interpreted| Slow  |
| Go       | Compiled   | Fast  |
```

Renders as a formatted table with headers and borders.

### Emphasis

```markdown
**Important**: This is *very* important information.

> "The best way to predict the future is to invent it."
> - Alan Kay
```

Renders with bold, italic, and blockquote styling.

## Styling

### Code Blocks

- Dark theme background (`#1e1e1e`)
- Syntax-highlighted text
- Horizontal scrolling for long lines
- Rounded corners
- Proper padding

### Inline Code

- Light background with subtle contrast
- Monospace font (Consolas, Monaco, Courier New)
- Rounded corners
- Appropriate padding

### Other Elements

- Headers: Bold with appropriate sizing
- Links: Purple color matching app theme
- Blockquotes: Left border with italic text
- Tables: Bordered cells with header styling
- Lists: Proper indentation and spacing

## Security

**XSS Protection**: Only assistant messages render markdown. User messages use `textContent` instead of `innerHTML` to prevent XSS attacks.

**Sanitization**: Marked.js escapes HTML by default, preventing malicious scripts.

## Performance

### Streaming Considerations

- Markdown is re-parsed on every streaming chunk
- Syntax highlighting runs on each update
- May impact performance with very large responses

### Optimizations

- Only assistant messages are parsed
- Highlight.js caches language definitions
- Markdown parser is optimized for speed

## Browser Compatibility

- Modern browsers (Chrome, Firefox, Safari, Edge)
- ES6+ JavaScript support required
- CSS Grid and Flexbox support needed

## Dependencies

### CDN Links

```html
<!-- Highlight.js CSS -->
<link rel="stylesheet" href="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/styles/github-dark.min.css">

<!-- Marked.js -->
<script src="https://cdn.jsdelivr.net/npm/marked/marked.min.js"></script>

<!-- Highlight.js -->
<script src="https://cdnjs.cloudflare.com/ajax/libs/highlight.js/11.9.0/highlight.min.js"></script>
```

## Future Enhancements

Potential improvements:

1. **Copy Code Button** - Add button to copy code blocks
2. **Math Rendering** - Support LaTeX/MathJax for equations
3. **Mermaid Diagrams** - Render flowcharts and diagrams
4. **Custom Themes** - Toggle between light/dark code themes
5. **Lazy Rendering** - Only parse markdown when streaming completes
6. **Sanitization Config** - Allow certain HTML tags if needed
7. **Export as Markdown** - Save conversation as .md file

## Troubleshooting

**Code not highlighting**:
- Check browser console for JavaScript errors
- Verify Highlight.js loaded correctly
- Ensure language is supported

**Markdown not rendering**:
- Check that Marked.js loaded from CDN
- Verify message role is "assistant"
- Check browser console for errors

**Styling issues**:
- Hard refresh to clear CSS cache (Ctrl+Shift+R)
- Check that custom CSS loaded after libraries
- Verify CSS selectors match HTML structure

## Testing

To test markdown rendering:

1. Ask AI: "Show me a Python hello world example"
2. Ask AI: "Create a table comparing programming languages"
3. Ask AI: "Explain REST APIs with examples and code"
4. Ask AI: "List the top 5 tips for learning Rust"

All responses should render with proper formatting, syntax highlighting, and styling.
