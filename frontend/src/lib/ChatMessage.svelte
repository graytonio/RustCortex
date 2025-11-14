<script>
  import { marked } from 'marked';
  import hljs from 'highlight.js';
  import { onMount } from 'svelte';

  export let role;
  export let content;
  export let streaming = false;

  let messageContent;

  // Configure marked for markdown rendering
  marked.setOptions({
    highlight: function (code, lang) {
      if (lang && hljs.getLanguage(lang)) {
        try {
          return hljs.highlight(code, { language: lang }).value;
        } catch (err) {}
      }
      return hljs.highlightAuto(code).value;
    },
    breaks: true,
    gfm: true,
    headerIds: false,
    mangle: false,
  });

  $: renderedContent = role === 'assistant' ? marked.parse(content) : content;

  onMount(() => {
    if (messageContent && role === 'assistant') {
      messageContent.querySelectorAll('pre code').forEach((block) => {
        hljs.highlightElement(block);
      });
    }
  });

  $: if (messageContent && role === 'assistant') {
    messageContent.querySelectorAll('pre code').forEach((block) => {
      hljs.highlightElement(block);
    });
  }
</script>

<div class="flex gap-3 {role === 'user' ? 'flex-row-reverse self-end' : 'self-start'} max-w-[80%] animate-slideIn">
  <!-- Avatar -->
  <div class="w-9 h-9 rounded-full flex items-center justify-center font-semibold text-sm flex-shrink-0 {role === 'user' ? 'bg-gradient-to-br from-purple-600 to-purple-800 text-white' : 'bg-gray-200 text-gray-700'}">
    {role === 'user' ? 'U' : 'AI'}
  </div>

  <!-- Message Content -->
  <div
    bind:this={messageContent}
    class="message-content px-4 py-3 rounded-xl leading-relaxed {role === 'user'
      ? 'bg-gradient-to-br from-purple-600 to-purple-800 text-white rounded-br-sm'
      : 'bg-white text-gray-800 rounded-bl-sm shadow-md'} {streaming ? 'streaming' : ''}"
  >
    {#if role === 'assistant'}
      {@html renderedContent}
    {:else}
      {content}
    {/if}
  </div>
</div>

<style>
  :global(.streaming::after) {
    content: '▋';
    animation: blink 1s infinite;
    margin-left: 2px;
  }

  @keyframes blink {
    0%, 49% { opacity: 1; }
    50%, 100% { opacity: 0; }
  }

  @keyframes slideIn {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .animate-slideIn {
    animation: slideIn 0.3s ease-out;
  }

  /* Markdown Styling */
  :global(.message-content h1),
  :global(.message-content h2),
  :global(.message-content h3),
  :global(.message-content h4),
  :global(.message-content h5),
  :global(.message-content h6) {
    margin-top: 20px;
    margin-bottom: 12px;
    font-weight: 600;
    line-height: 1.3;
  }

  :global(.message-content h1:first-child),
  :global(.message-content h2:first-child),
  :global(.message-content h3:first-child) {
    margin-top: 0;
  }

  :global(.message-content h1) { font-size: 1.5em; }
  :global(.message-content h2) { font-size: 1.3em; }
  :global(.message-content h3) { font-size: 1.1em; }

  :global(.message-content p) {
    margin: 12px 0;
    line-height: 1.6;
  }

  :global(.message-content p:first-child) {
    margin-top: 0;
  }

  :global(.message-content p:last-child) {
    margin-bottom: 0;
  }

  :global(.message-content > *:not(:last-child)) {
    margin-bottom: 16px;
  }

  :global(.message-content ul),
  :global(.message-content ol) {
    margin: 12px 0;
    padding-left: 24px;
  }

  :global(.message-content li) {
    margin: 6px 0;
    line-height: 1.6;
  }

  :global(.message-content code) {
    background: rgba(0, 0, 0, 0.06);
    padding: 3px 6px;
    border-radius: 4px;
    font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
    font-size: 0.88em;
    color: #374151;
  }

  :global(.message-content pre) {
    background: #1e1e1e;
    padding: 16px;
    border-radius: 8px;
    overflow-x: auto;
    margin: 16px 0;
    line-height: 1.5;
  }

  :global(.message-content pre code) {
    background: transparent;
    padding: 0;
    color: #d4d4d4;
    font-size: 0.9em;
  }

  :global(.message-content blockquote) {
    border-left: 4px solid #667eea;
    padding-left: 16px;
    padding-top: 4px;
    padding-bottom: 4px;
    margin: 16px 0;
    color: #666;
    font-style: italic;
    background: rgba(102, 126, 234, 0.05);
    border-radius: 0 4px 4px 0;
  }

  :global(.message-content a) {
    color: #667eea;
    text-decoration: none;
  }

  :global(.message-content a:hover) {
    text-decoration: underline;
  }

  :global(.message-content table) {
    border-collapse: collapse;
    width: 100%;
    margin: 16px 0;
    border: 2px solid #e0e0e0;
    overflow: hidden;
    border-radius: 6px;
  }

  :global(.message-content thead) {
    background: #f8f9fa;
  }

  :global(.message-content th),
  :global(.message-content td) {
    border: 1px solid #e0e0e0;
    padding: 10px 12px;
    text-align: left;
  }

  :global(.message-content th) {
    background: #f5f5f5;
    font-weight: 600;
    color: #374151;
  }

  :global(.message-content tbody tr:nth-child(even)) {
    background: #fafafa;
  }

  :global(.message-content tbody tr:hover) {
    background: #f3f4f6;
  }

  :global(.message-content hr) {
    border: none;
    border-top: 1px solid #e0e0e0;
    margin: 16px 0;
  }

  :global(.message-content strong) {
    font-weight: 600;
    color: #1f2937;
  }

  :global(.message-content em) {
    font-style: italic;
  }

  /* Add spacing between different block elements */
  :global(.message-content h1 + p),
  :global(.message-content h2 + p),
  :global(.message-content h3 + p) {
    margin-top: 8px;
  }

  :global(.message-content img) {
    max-width: 100%;
    height: auto;
    border-radius: 6px;
    margin: 12px 0;
  }

  /* Better list styling */
  :global(.message-content ul) {
    list-style-type: disc;
  }

  :global(.message-content ol) {
    list-style-type: decimal;
  }

  :global(.message-content li ul),
  :global(.message-content li ol) {
    margin-top: 6px;
    margin-bottom: 6px;
  }
</style>
