const API_BASE = import.meta.env.PROD ? '' : 'http://localhost:3000';

export async function fetchModels() {
  const response = await fetch(`${API_BASE}/api/models`);
  if (!response.ok) {
    throw new Error('Failed to fetch models');
  }
  const data = await response.json();
  return data.models;
}

export async function* streamChat(model, messages, enableThinking, enableWebSearch = false, contextSize = 4096) {
  const response = await fetch(`${API_BASE}/api/chat`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: JSON.stringify({
      model,
      messages,
      stream: true,
      enable_thinking: enableThinking,
      enable_web_search: enableWebSearch,
      context_size: contextSize,
    }),
  });

  if (!response.ok) {
    throw new Error(`HTTP error! status: ${response.status}`);
  }

  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = '';

  while (true) {
    const { done, value } = await reader.read();

    if (done) break;

    buffer += decoder.decode(value, { stream: true });
    const lines = buffer.split('\n');
    buffer = lines.pop() || '';

    for (const line of lines) {
      if (line.startsWith('data:')) {
        let data = line.slice(5);
        if (data.startsWith(' ')) {
          data = data.slice(1);
        }

        if (data === 'keep-alive') {
          continue;
        }

        // Unescape the content
        const unescapedData = data
          .replace(/\\n/g, '\n')
          .replace(/\\r/g, '\r')
          .replace(/\\\\/g, '\\');

        yield unescapedData;
      }
    }
  }
}
