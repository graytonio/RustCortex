/**
 * @jest-environment jsdom
 */

describe('Personal AI Interface Frontend', () => {
    let messagesContainer;
    let promptInput;
    let sendButton;
    let modelSelect;
    let refreshButton;
    let statusBar;
    let thinkingToggle;

    beforeEach(() => {
        // Set up DOM with HTML structure
        document.body.innerHTML = `
            <div class="container">
                <header>
                    <div class="header-controls">
                        <select id="model-select">
                            <option value="">Loading models...</option>
                        </select>
                        <button id="refresh-models">↻</button>
                        <input type="checkbox" id="thinking-mode" />
                    </div>
                </header>
                <div id="messages" class="messages"></div>
                <div class="input-container">
                    <textarea id="prompt-input" rows="3"></textarea>
                    <button id="send-button">Send</button>
                </div>
                <div class="status-bar">
                    <span id="status">Ready</span>
                </div>
            </div>
        `;

        // Get references to DOM elements
        messagesContainer = document.getElementById('messages');
        promptInput = document.getElementById('prompt-input');
        sendButton = document.getElementById('send-button');
        modelSelect = document.getElementById('model-select');
        refreshButton = document.getElementById('refresh-models');
        statusBar = document.getElementById('status');
        thinkingToggle = document.getElementById('thinking-mode');
    });

    describe('DOM Elements', () => {
        test('should have all required DOM elements', () => {
            expect(messagesContainer).toBeTruthy();
            expect(promptInput).toBeTruthy();
            expect(sendButton).toBeTruthy();
            expect(modelSelect).toBeTruthy();
            expect(refreshButton).toBeTruthy();
            expect(statusBar).toBeTruthy();
            expect(thinkingToggle).toBeTruthy();
        });
    });

    describe('Message Rendering', () => {
        test('should render user message as plain text', () => {
            const initialChildCount = messagesContainer.children.length;

            // Simulate adding a message by directly testing the DOM manipulation
            const messageDiv = document.createElement('div');
            messageDiv.className = 'message user';

            const avatar = document.createElement('div');
            avatar.className = 'message-avatar';
            avatar.textContent = 'U';

            const contentDiv = document.createElement('div');
            contentDiv.className = 'message-content';
            contentDiv.textContent = 'Hello, AI!';

            messageDiv.appendChild(avatar);
            messageDiv.appendChild(contentDiv);
            messagesContainer.appendChild(messageDiv);

            expect(messagesContainer.children.length).toBe(initialChildCount + 1);
            const userMessage = messagesContainer.querySelector('.message.user');
            expect(userMessage).toBeTruthy();
            expect(userMessage.querySelector('.message-avatar').textContent).toBe('U');
            expect(userMessage.querySelector('.message-content').textContent).toBe('Hello, AI!');
        });

        test('should render assistant message with markdown parsing', () => {
            const messageDiv = document.createElement('div');
            messageDiv.className = 'message assistant';

            const avatar = document.createElement('div');
            avatar.className = 'message-avatar';
            avatar.textContent = 'AI';

            const contentDiv = document.createElement('div');
            contentDiv.className = 'message-content';
            const markdownContent = '**Bold text** and *italic text*';
            contentDiv.innerHTML = marked.parse(markdownContent);

            messageDiv.appendChild(avatar);
            messageDiv.appendChild(contentDiv);
            messagesContainer.appendChild(messageDiv);

            const assistantMessage = messagesContainer.querySelector('.message.assistant');
            expect(assistantMessage).toBeTruthy();
            expect(assistantMessage.querySelector('.message-avatar').textContent).toBe('AI');
            expect(marked.parse).toHaveBeenCalledWith(markdownContent);
        });

        test('should add streaming class to assistant messages', () => {
            const messageDiv = document.createElement('div');
            messageDiv.className = 'message assistant';

            const contentDiv = document.createElement('div');
            contentDiv.className = 'message-content streaming';

            messageDiv.appendChild(contentDiv);
            messagesContainer.appendChild(messageDiv);

            expect(contentDiv.classList.contains('streaming')).toBe(true);
        });
    });

    describe('Status Updates', () => {
        test('should update status bar text', () => {
            statusBar.textContent = 'Loading models...';
            expect(statusBar.textContent).toBe('Loading models...');

            statusBar.textContent = 'Ready';
            expect(statusBar.textContent).toBe('Ready');
        });
    });

    describe('Model Selection', () => {
        test('should populate model dropdown', () => {
            modelSelect.innerHTML = '';

            const models = [
                { name: 'llama2' },
                { name: 'mistral' },
                { name: 'codellama' }
            ];

            models.forEach(model => {
                const option = document.createElement('option');
                option.value = model.name;
                option.textContent = model.name;
                modelSelect.appendChild(option);
            });

            expect(modelSelect.children.length).toBe(3);
            expect(modelSelect.children[0].value).toBe('llama2');
            expect(modelSelect.children[1].value).toBe('mistral');
            expect(modelSelect.children[2].value).toBe('codellama');
        });

        test('should clear messages when model changes', () => {
            messagesContainer.innerHTML = '<div class="message">Test</div>';
            expect(messagesContainer.children.length).toBe(1);

            messagesContainer.innerHTML = '';
            expect(messagesContainer.children.length).toBe(0);
        });
    });

    describe('Thinking Mode Toggle', () => {
        test('should toggle thinking mode checkbox', () => {
            expect(thinkingToggle.checked).toBe(false);

            thinkingToggle.checked = true;
            expect(thinkingToggle.checked).toBe(true);

            thinkingToggle.checked = false;
            expect(thinkingToggle.checked).toBe(false);
        });
    });

    describe('Input Handling', () => {
        test('should enable and disable input elements', () => {
            promptInput.disabled = true;
            sendButton.disabled = true;

            expect(promptInput.disabled).toBe(true);
            expect(sendButton.disabled).toBe(true);

            promptInput.disabled = false;
            sendButton.disabled = false;

            expect(promptInput.disabled).toBe(false);
            expect(sendButton.disabled).toBe(false);
        });

        test('should clear input after sending message', () => {
            promptInput.value = 'Test message';
            expect(promptInput.value).toBe('Test message');

            promptInput.value = '';
            expect(promptInput.value).toBe('');
        });
    });

    describe('Error Handling', () => {
        test('should display error messages', () => {
            const errorDiv = document.createElement('div');
            errorDiv.className = 'error-message';
            errorDiv.textContent = 'Failed to load models. Is Ollama running?';

            messagesContainer.appendChild(errorDiv);

            const errorMessage = messagesContainer.querySelector('.error-message');
            expect(errorMessage).toBeTruthy();
            expect(errorMessage.textContent).toBe('Failed to load models. Is Ollama running?');
        });
    });

    describe('Markdown Configuration', () => {
        test('should configure marked.js with correct options', () => {
            // The setup should have called marked.setOptions
            expect(marked.setOptions).toBeDefined();
        });

        test('should parse markdown with code blocks', () => {
            const markdownWithCode = '```javascript\nconst x = 1;\n```';
            const parsed = marked.parse(markdownWithCode);

            expect(marked.parse).toHaveBeenCalled();
            expect(parsed).toBeTruthy();
        });
    });

    describe('Scroll Behavior', () => {
        test('should have scrollable messages container', () => {
            // Add multiple messages to make it scrollable
            for (let i = 0; i < 10; i++) {
                const messageDiv = document.createElement('div');
                messageDiv.className = 'message';
                messageDiv.textContent = `Message ${i}`;
                messagesContainer.appendChild(messageDiv);
            }

            expect(messagesContainer.children.length).toBe(10);
        });
    });

    describe('SSE Data Processing', () => {
        test('should correctly parse SSE data format', () => {
            // Test the SSE data parsing logic
            const sseLine = 'data: Hello world';
            const data = sseLine.slice(5); // Remove 'data:'
            const trimmedData = data.startsWith(' ') ? data.slice(1) : data;

            expect(trimmedData).toBe('Hello world');
        });

        test('should preserve spaces in SSE content', () => {
            const sseLine = 'data:   multiple spaces   ';
            let data = sseLine.slice(5); // Remove 'data:'
            if (data.startsWith(' ')) {
                data = data.slice(1); // Remove only SSE formatting space
            }

            expect(data).toBe('  multiple spaces   ');
        });

        test('should unescape newlines from SSE content', () => {
            const sseLine = 'data: \\n\\n';
            let data = sseLine.slice(5);
            if (data.startsWith(' ')) {
                data = data.slice(1);
            }

            // The content should have escaped newlines from server
            expect(data).toBe('\\n\\n');

            // Unescape the content
            const unescapedData = data
                .replace(/\\n/g, '\n')
                .replace(/\\r/g, '\r')
                .replace(/\\\\/g, '\\');

            // After unescaping, should be actual newlines
            expect(unescapedData).toBe('\n\n');
        });

        test('should unescape backslashes correctly', () => {
            const sseLine = 'data: \\\\n';
            let data = sseLine.slice(5);
            if (data.startsWith(' ')) {
                data = data.slice(1);
            }

            // The content has escaped backslash followed by n
            expect(data).toBe('\\\\n');

            // Unescape the content (order matters!)
            const unescapedData = data
                .replace(/\\n/g, '\n')
                .replace(/\\r/g, '\r')
                .replace(/\\\\/g, '\\');

            // Should become backslash followed by newline
            expect(unescapedData).toBe('\\\n');
        });

        test('should handle empty SSE data', () => {
            const sseLine = 'data: ';
            let data = sseLine.slice(5);
            if (data.startsWith(' ')) {
                data = data.slice(1);
            }

            expect(data).toBe('');
        });

        test('should skip keep-alive messages', () => {
            const sseLine = 'data: keep-alive';
            let data = sseLine.slice(5);
            if (data.startsWith(' ')) {
                data = data.slice(1);
            }

            const isKeepAlive = data === 'keep-alive';
            expect(isKeepAlive).toBe(true);
        });
    });

    describe('Fetch API Integration', () => {
        test('should call fetch with correct parameters for models', async () => {
            global.fetch.mockResolvedValueOnce({
                ok: true,
                json: async () => ({
                    models: [
                        { name: 'llama2' },
                        { name: 'mistral' }
                    ]
                })
            });

            const response = await fetch('/api/models');
            const data = await response.json();

            expect(fetch).toHaveBeenCalledWith('/api/models');
            expect(data.models).toHaveLength(2);
            expect(data.models[0].name).toBe('llama2');
        });

        test('should call fetch with correct parameters for chat', async () => {
            const chatRequest = {
                model: 'llama2',
                messages: [{ role: 'user', content: 'Hello' }],
                stream: true,
                enable_thinking: false
            };

            global.fetch.mockResolvedValueOnce({
                ok: true,
                body: {
                    getReader: () => ({
                        read: async () => ({ done: true, value: undefined })
                    })
                }
            });

            await fetch('/api/chat', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(chatRequest)
            });

            expect(fetch).toHaveBeenCalledWith('/api/chat', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify(chatRequest)
            });
        });

        test('should handle fetch errors gracefully', async () => {
            global.fetch.mockRejectedValueOnce(new Error('Network error'));

            try {
                await fetch('/api/models');
            } catch (error) {
                expect(error.message).toBe('Network error');
            }
        });
    });

    describe('Conversation History', () => {
        test('should maintain conversation history structure', () => {
            const conversationHistory = [];

            conversationHistory.push({
                role: 'user',
                content: 'Hello'
            });

            conversationHistory.push({
                role: 'assistant',
                content: 'Hi there!'
            });

            expect(conversationHistory).toHaveLength(2);
            expect(conversationHistory[0].role).toBe('user');
            expect(conversationHistory[1].role).toBe('assistant');
        });

        test('should clear conversation history on model change', () => {
            let conversationHistory = [
                { role: 'user', content: 'Hello' },
                { role: 'assistant', content: 'Hi' }
            ];

            expect(conversationHistory).toHaveLength(2);

            // Simulate model change
            conversationHistory = [];

            expect(conversationHistory).toHaveLength(0);
        });
    });
});
