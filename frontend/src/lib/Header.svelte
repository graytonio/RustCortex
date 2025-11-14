<script>
  import { models, currentModel, thinkingMode, webSearchEnabled, conversationHistory, statusMessage } from './stores.js';
  import { fetchModels } from './api.js';
  import { onMount } from 'svelte';

  async function refreshModels() {
    try {
      const modelList = await fetchModels();
      $models = modelList;

      if (modelList.length > 0) {
        // Check if the saved model still exists
        const savedModelExists = $currentModel && modelList.some(m => m.name === $currentModel);

        if (savedModelExists) {
          // Model is valid, restore it
          $statusMessage = `Restored settings: ${$currentModel}`;
          setTimeout(() => {
            if ($statusMessage.startsWith('Restored')) {
              $statusMessage = 'Ready';
            }
          }, 3000);
        } else {
          // Saved model doesn't exist, use first available
          $currentModel = modelList[0].name;
          $statusMessage = 'Ready';
        }
      }
    } catch (error) {
      console.error('Error loading models:', error);
      $statusMessage = 'Error loading models';
    }
  }

  function handleModelChange() {
    // Clear conversation history when switching models
    $conversationHistory = [];
    $statusMessage = `Switched to ${$currentModel}`;
    setTimeout(() => {
      if ($statusMessage.startsWith('Switched')) {
        $statusMessage = 'Ready';
      }
    }, 2000);
  }

  // Load models on mount
  onMount(() => {
    refreshModels();
  });
</script>

<header class="bg-gradient-to-r from-purple-600 to-purple-800 text-white p-5 flex justify-between items-center">
  <h1 class="text-2xl font-semibold">Personal AI Interface</h1>

  <div class="flex items-center gap-5">
    <!-- Model Selector -->
    <div class="flex items-center gap-3">
      <label for="model-select" class="text-sm font-medium">Model:</label>
      <select
        id="model-select"
        bind:value={$currentModel}
        on:change={handleModelChange}
        class="px-3 py-2 rounded-lg bg-white/20 text-white text-sm cursor-pointer outline-none border-none"
      >
        {#each $models as model}
          <option value={model.name} class="bg-purple-700 text-white">
            {model.name}
          </option>
        {/each}
      </select>

      <button
        on:click={refreshModels}
        class="w-8 h-8 rounded-full bg-white/20 hover:bg-white/30 transition-colors flex items-center justify-center"
        title="Refresh models"
      >
        ↻
      </button>
    </div>

    <!-- Thinking Mode Toggle -->
    <div class="flex items-center gap-3">
      <span class="text-sm font-medium">Thinking Mode:</span>
      <label class="relative inline-flex items-center cursor-pointer">
        <input
          type="checkbox"
          bind:checked={$thinkingMode}
          class="sr-only peer"
        />
        <div class="w-11 h-6 bg-white/20 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-green-600"></div>
      </label>
    </div>

    <!-- Web Search Toggle -->
    <div class="flex items-center gap-3">
      <span class="text-sm font-medium">Web Search:</span>
      <label class="relative inline-flex items-center cursor-pointer">
        <input
          type="checkbox"
          bind:checked={$webSearchEnabled}
          class="sr-only peer"
        />
        <div class="w-11 h-6 bg-white/20 peer-focus:outline-none rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-blue-600"></div>
      </label>
    </div>
  </div>
</header>
