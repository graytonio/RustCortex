// Debug mode - set to true to enable console logging
const DEBUG = false;

// Debug logging helper
function debugLog(category, message, data = null) {
    if (!DEBUG) return;
    const timestamp = new Date().toISOString();
    const prefix = `[${timestamp}] [${category}]`;
    if (data) {
        console.log(prefix, message, data);
    } else {
        console.log(prefix, message);
    }
}

// State management
let currentModel = '';
let isGenerating = false;
let conversationHistory = [];

// DOM elements
const messagesContainer = document.getElementById('messages');
const promptInput = document.getElementById('prompt-input');
const sendButton = document.getElementById('send-button');
const modelSelect = document.getElementById('model-select');
const refreshModelsButton = document.getElementById('refresh-models');
const statusBar = document.getElementById('status');
const thinkingModeToggle = document.getElementById('thinking-mode');

// Initialize
document.addEventListener('DOMContentLoaded', () => {
    debugLog('INIT', 'Application initializing');

    // Configure marked.js for markdown rendering
    const markedOptions = {
        highlight: function(code, lang) {
            if (lang && hljs.getLanguage(lang)) {
                try {
                    return hljs.highlight(code, { language: lang }).value;
                } catch (err) {}
            }
            return hljs.highlightAuto(code).value;
        },
        breaks: true,        // Convert \n to <br>
        gfm: true,          // GitHub Flavored Markdown
        headerIds: false,   // Don't add IDs to headers
        mangle: false       // Don't mangle email addresses
    };
    marked.setOptions(markedOptions);
    debugLog('INIT', 'Configured marked.js', markedOptions);

    // Ensure thinking mode starts as unchecked
    thinkingModeToggle.checked = false;
    debugLog('INIT', 'Thinking mode disabled by default');

    loadModels();
    setupEventListeners();
    debugLog('INIT', 'Application initialized');
});

function setupEventListeners() {
    sendButton.addEventListener('click', sendMessage);
    refreshModelsButton.addEventListener('click', loadModels);

    promptInput.addEventListener('keydown', (e) => {
        if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            sendMessage();
        }
    });

    modelSelect.addEventListener('change', (e) => {
        const previousModel = currentModel;
        currentModel = e.target.value;
        debugLog('CONFIG', 'Model changed', {
            from: previousModel,
            to: currentModel
        });

        // Clear conversation history when switching models
        const previousHistoryLength = conversationHistory.length;
        conversationHistory = [];
        // Clear message display
        messagesContainer.innerHTML = '';
        debugLog('STATE', 'Cleared conversation history and messages', {
            previousHistoryLength
        });

        updateStatus(`Selected model: ${currentModel}`);
    });
}

async function loadModels() {
    try {
        debugLog('API', 'Fetching models from /api/models');
        updateStatus('Loading models...');
        const response = await fetch('/api/models');

        if (!response.ok) {
            debugLog('API', 'Failed to fetch models', { status: response.status });
            throw new Error('Failed to fetch models');
        }

        const data = await response.json();
        debugLog('API', 'Received models response', data);

        modelSelect.innerHTML = '';

        if (data.models && data.models.length > 0) {
            data.models.forEach(model => {
                const option = document.createElement('option');
                option.value = model.name;
                option.textContent = model.name;
                modelSelect.appendChild(option);
            });

            currentModel = data.models[0].name;
            updateStatus(`Loaded ${data.models.length} models`);
        } else {
            modelSelect.innerHTML = '<option value="">No models available</option>';
            updateStatus('No models found');
        }
    } catch (error) {
        console.error('Error loading models:', error);
        modelSelect.innerHTML = '<option value="">Error loading models</option>';
        showError('Failed to load models. Is Ollama running?');
        updateStatus('Error loading models');
    }
}

async function sendMessage() {
    if (isGenerating) return;

    const prompt = promptInput.value.trim();
    if (!prompt) return;

    if (!currentModel) {
        showError('Please select a model first');
        return;
    }

    debugLog('UI', 'Sending message', { prompt, model: currentModel });

    // Add user message to UI and history
    addMessage('user', prompt);
    conversationHistory.push({
        role: 'user',
        content: prompt
    });
    promptInput.value = '';

    debugLog('STATE', 'Updated conversation history', {
        messageCount: conversationHistory.length,
        history: conversationHistory
    });

    // Disable input while generating
    isGenerating = true;
    sendButton.disabled = true;
    promptInput.disabled = true;
    updateStatus('Generating response...');

    try {
        const enableThinking = thinkingModeToggle.checked;
        debugLog('CONFIG', 'Starting stream', {
            model: currentModel,
            thinkingMode: enableThinking,
            messageCount: conversationHistory.length
        });
        const assistantResponse = await streamResponse(currentModel, conversationHistory, enableThinking);

        // Add assistant response to history
        conversationHistory.push({
            role: 'assistant',
            content: assistantResponse
        });
        debugLog('STATE', 'Added assistant response to history', {
            responseLength: assistantResponse.length,
            totalMessages: conversationHistory.length
        });
    } catch (error) {
        console.error('Error:', error);
        showError(`Error: ${error.message}`);
    } finally {
        isGenerating = false;
        sendButton.disabled = false;
        promptInput.disabled = false;
        updateStatus('Ready');
        promptInput.focus();
    }
}

async function streamResponse(model, messages, enableThinking = false) {
    const assistantMessage = addMessage('assistant', '', true);
    const messageContent = assistantMessage.querySelector('.message-content');

    const requestBody = {
        model: model,
        messages: messages,
        stream: true,
        enable_thinking: enableThinking,
    };

    debugLog('API', 'Sending chat request to /api/chat', requestBody);

    try {
        const response = await fetch('/api/chat', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(requestBody),
        });

        if (!response.ok) {
            debugLog('API', 'Chat request failed', { status: response.status });
            throw new Error(`HTTP error! status: ${response.status}`);
        }

        debugLog('SSE', 'Starting SSE stream');

        const reader = response.body.getReader();
        const decoder = new TextDecoder();
        let buffer = '';
        let fullResponse = '';
        let chunkCount = 0;
        let dataEventCount = 0;

        while (true) {
            const { done, value } = await reader.read();

            if (done) {
                debugLog('SSE', 'Stream ended', {
                    totalChunks: chunkCount,
                    totalDataEvents: dataEventCount,
                    responseLength: fullResponse.length
                });
                break;
            }

            chunkCount++;
            const chunkSize = value.length;
            debugLog('SSE', `Received chunk #${chunkCount} (${chunkSize} bytes)`);

            buffer += decoder.decode(value, { stream: true });
            const lines = buffer.split('\n');
            buffer = lines.pop() || '';

            debugLog('SSE', `Processing ${lines.length} lines from buffer`);

            for (const line of lines) {
                if (line.startsWith('data:')) {
                    // SSE format is "data: content" - slice to skip "data:" and remove only the SSE formatting space
                    let data = line.slice(5); // Get everything after "data"
                    if (data.startsWith(' ')) {
                        data = data.slice(1); // Remove only the SSE formatting space, preserve content spaces
                    }

                    debugLog('SSE', 'Raw SSE line', { line });

                    if (data === 'keep-alive') {
                        debugLog('SSE', 'Received keep-alive');
                        continue;
                    }

                    dataEventCount++;
                    debugLog('SSE', `Parsed data event #${dataEventCount} (escaped)`, {
                        data: data,
                        dataLength: data.length,
                        containsEscapedNewline: data.includes('\\n')
                    });

                    // Unescape the content (server escaped newlines for SSE transmission)
                    const unescapedData = data
                        .replace(/\\n/g, '\n')   // Unescape newlines
                        .replace(/\\r/g, '\r')   // Unescape carriage returns
                        .replace(/\\\\/g, '\\'); // Unescape backslashes (must be last)

                    debugLog('SSE', `Unescaped data event #${dataEventCount}`, {
                        data: unescapedData,
                        dataLength: unescapedData.length,
                        containsNewline: unescapedData.includes('\n')
                    });

                    // Add data even if it's just whitespace/newlines (important for markdown formatting)
                    fullResponse += unescapedData;
                    debugLog('RENDER', 'Rendering markdown', {
                        fullResponseLength: fullResponse.length,
                        lastChunk: unescapedData
                    });

                    // Re-render markdown as content streams in
                    messageContent.innerHTML = marked.parse(fullResponse);
                    // Apply syntax highlighting to code blocks
                    messageContent.querySelectorAll('pre code').forEach((block) => {
                        hljs.highlightElement(block);
                    });
                    scrollToBottom();
                } else if (line.trim() === '') {
                    // Skip empty lines that aren't data lines
                    debugLog('SSE', 'Skipping empty non-data line');
                    continue;
                } else {
                    debugLog('SSE', 'Unrecognized line format', { line });
                }
            }
        }

        // Remove streaming indicator and re-render final markdown
        debugLog('RENDER', 'Final markdown render', {
            responseLength: fullResponse.length,
            response: fullResponse
        });
        messageContent.classList.remove('streaming');
        messageContent.innerHTML = marked.parse(fullResponse);
        messageContent.querySelectorAll('pre code').forEach((block) => {
            hljs.highlightElement(block);
        });

        // Return the full response for adding to history
        return fullResponse;

    } catch (error) {
        debugLog('ERROR', 'Stream error occurred', error);
        messageContent.classList.remove('streaming');
        messageContent.textContent = 'Error: Failed to generate response';
        throw error;
    }
}

function addMessage(role, content, streaming = false) {
    debugLog('UI', `Adding ${role} message`, {
        role,
        contentLength: content.length,
        streaming,
        isMarkdown: role === 'assistant'
    });

    const messageDiv = document.createElement('div');
    messageDiv.className = `message ${role}`;

    const avatar = document.createElement('div');
    avatar.className = 'message-avatar';
    avatar.textContent = role === 'user' ? 'U' : 'AI';

    const contentDiv = document.createElement('div');
    contentDiv.className = 'message-content';
    if (streaming) {
        contentDiv.classList.add('streaming');
    }

    // Render markdown for assistant messages, plain text for user messages
    if (role === 'assistant' && content) {
        debugLog('RENDER', 'Rendering assistant message as markdown');
        contentDiv.innerHTML = marked.parse(content);
        // Apply syntax highlighting to code blocks
        contentDiv.querySelectorAll('pre code').forEach((block) => {
            hljs.highlightElement(block);
        });
    } else {
        debugLog('RENDER', 'Rendering user message as plain text');
        contentDiv.textContent = content;
    }

    messageDiv.appendChild(avatar);
    messageDiv.appendChild(contentDiv);
    messagesContainer.appendChild(messageDiv);

    scrollToBottom();
    return messageDiv;
}

function showError(message) {
    debugLog('ERROR', 'Displaying error message', { message });
    const errorDiv = document.createElement('div');
    errorDiv.className = 'error-message';
    errorDiv.textContent = message;
    messagesContainer.appendChild(errorDiv);
    scrollToBottom();

    setTimeout(() => {
        debugLog('UI', 'Removing error message');
        errorDiv.remove();
    }, 5000);
}

function updateStatus(message) {
    statusBar.textContent = message;
}

function scrollToBottom() {
    messagesContainer.scrollTop = messagesContainer.scrollHeight;
}
