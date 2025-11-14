import { writable } from 'svelte/store';

// Helper function to create a store that persists to localStorage
function persistentStore(key, initialValue) {
  // Check if we're in the browser (not SSR)
  const isBrowser = typeof window !== 'undefined';

  // Get the stored value or use the initial value
  const stored = isBrowser ? localStorage.getItem(key) : null;
  const initial = stored !== null ? JSON.parse(stored) : initialValue;

  // Create the writable store
  const store = writable(initial);

  // Subscribe to changes and save to localStorage
  if (isBrowser) {
    store.subscribe(value => {
      localStorage.setItem(key, JSON.stringify(value));
    });
  }

  return store;
}

export const models = writable([]);
export const currentModel = persistentStore('currentModel', '');
export const conversationHistory = writable([]);
export const isGenerating = writable(false);
export const statusMessage = writable('Ready');
export const thinkingMode = persistentStore('thinkingMode', false);
export const webSearchEnabled = persistentStore('webSearchEnabled', false);
