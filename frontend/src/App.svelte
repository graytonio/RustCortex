<script>
  import { onMount } from 'svelte';
  import Header from './lib/Header.svelte';
  import ChatMessage from './lib/ChatMessage.svelte';
  import MessageInput from './lib/MessageInput.svelte';
  import { conversationHistory, isGenerating, statusMessage, currentModel, thinkingMode, webSearchEnabled } from './lib/stores.js';
  import { streamChat } from './lib/api.js';
  import { marked } from 'marked';
  import 'highlight.js/styles/github-dark.css';

  let messagesContainer;
  let promptValue = '';

  function scrollToBottom() {
    if (messagesContainer) {
      messagesContainer.scrollTop = messagesContainer.scrollHeight;
    }
  }

  $: if ($conversationHistory.length > 0) {
    setTimeout(scrollToBottom, 0);
  }

  async function handleSendMessage(event) {
    const { message } = event.detail;

    if (!$currentModel) {
      alert('Please select a model first');
      return;
    }

    // Add user message
    $conversationHistory = [
      ...$conversationHistory,
      { role: 'user', content: message },
    ];

    // Add empty assistant message that will be streamed
    const assistantMessageIndex = $conversationHistory.length;
    $conversationHistory = [
      ...$conversationHistory,
      { role: 'assistant', content: '', streaming: true },
    ];

    $isGenerating = true;
    $statusMessage = 'Generating response...';

    let fullResponse = '';

    try {
      for await (const chunk of streamChat(
        $currentModel,
        $conversationHistory.slice(0, -1), // Don't include the empty assistant message
        $thinkingMode,
        $webSearchEnabled
      )) {
        fullResponse += chunk;

        // Update the assistant message
        $conversationHistory[assistantMessageIndex] = {
          role: 'assistant',
          content: fullResponse,
          streaming: true,
        };

        scrollToBottom();
      }

      // Mark as complete
      $conversationHistory[assistantMessageIndex] = {
        role: 'assistant',
        content: fullResponse,
        streaming: false,
      };
    } catch (error) {
      console.error('Error:', error);
      $conversationHistory = [
        ...$conversationHistory,
        {
          role: 'error',
          content: `Error: ${error.message}`,
        },
      ];
    } finally {
      $isGenerating = false;
      $statusMessage = 'Ready';
    }
  }
</script>

<div class="min-h-screen flex flex-col bg-gradient-to-br from-purple-100 to-blue-100">
  <div class="w-full max-w-[1600px] h-[90vh] bg-white rounded-2xl shadow-2xl flex flex-col overflow-hidden m-auto my-5">
    <Header />

    <!-- Messages Container -->
    <div
      bind:this={messagesContainer}
      class="flex-1 overflow-y-auto p-5 bg-gray-50"
    >
      <div class="flex flex-col gap-4">
        {#each $conversationHistory as message, i (i)}
          <ChatMessage
            role={message.role}
            content={message.content}
            streaming={message.streaming || false}
          />
        {/each}
      </div>
    </div>

    <!-- Input Area -->
    <MessageInput
      bind:promptValue
      on:send={handleSendMessage}
    />

    <!-- Status Bar -->
    <div class="px-5 py-2 bg-gray-50 border-t border-gray-200 text-xs text-gray-600">
      {$statusMessage}
    </div>
  </div>
</div>

<style>
  /* Custom scrollbar */
  :global(.overflow-y-auto::-webkit-scrollbar) {
    width: 8px;
  }

  :global(.overflow-y-auto::-webkit-scrollbar-track) {
    background: #f1f1f1;
  }

  :global(.overflow-y-auto::-webkit-scrollbar-thumb) {
    background: #cbd5e0;
    border-radius: 4px;
  }

  :global(.overflow-y-auto::-webkit-scrollbar-thumb:hover) {
    background: #a0aec0;
  }
</style>
