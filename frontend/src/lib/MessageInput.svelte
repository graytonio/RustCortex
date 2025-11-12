<script>
  import { isGenerating } from './stores.js';
  import { createEventDispatcher } from 'svelte';

  export let promptValue = '';

  const dispatch = createEventDispatcher();

  function handleSubmit() {
    if (promptValue.trim() && !$isGenerating) {
      dispatch('send', { message: promptValue });
      promptValue = '';
    }
  }

  function handleKeydown(event) {
    if (event.key === 'Enter' && !event.shiftKey) {
      event.preventDefault();
      handleSubmit();
    }
  }
</script>

<div class="p-5 bg-white border-t border-gray-200 flex gap-3">
  <textarea
    bind:value={promptValue}
    on:keydown={handleKeydown}
    disabled={$isGenerating}
    placeholder="Type your message here... (Shift+Enter for new line)"
    class="flex-1 px-4 py-3 border-2 border-gray-200 rounded-xl font-inherit text-sm resize-none outline-none transition-colors focus:border-purple-600 disabled:bg-gray-100 disabled:cursor-not-allowed"
    rows="1"
  ></textarea>

  <button
    on:click={handleSubmit}
    disabled={$isGenerating || !promptValue.trim()}
    class="px-6 py-3 bg-gradient-to-r from-purple-600 to-purple-800 text-white rounded-xl font-semibold cursor-pointer transition-all hover:-translate-y-0.5 hover:shadow-lg hover:shadow-purple-400/40 active:translate-y-0 disabled:opacity-60 disabled:cursor-not-allowed disabled:transform-none disabled:shadow-none"
  >
    Send
  </button>
</div>
