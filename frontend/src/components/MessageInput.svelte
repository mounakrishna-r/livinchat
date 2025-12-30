<script lang="ts">
  import { createEventDispatcher } from 'svelte'
  
  const dispatch = createEventDispatcher()
  
  let input = ''
  let textarea: HTMLTextAreaElement
  
  function handleInput() {
    dispatch('typing', {
      content: input,
      cursorPosition: textarea?.selectionStart || 0
    })
  }
  
  function handleSend() {
    if (input.trim()) {
      dispatch('send', input.trim())
      input = ''
    }
  }
  
  function handleKeyDown(e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      handleSend()
    }
  }
</script>

<div class="p-4 border-t border-gray-200 bg-white">
  <div class="flex gap-3">
    <textarea
      bind:this={textarea}
      bind:value={input}
      on:input={handleInput}
      on:keydown={handleKeyDown}
      placeholder="Type your message... (Shift+Enter for newline)"
      class="flex-1 p-3 border border-gray-300 rounded-lg resize-none focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
      rows="3"
    />
    <button
      on:click={handleSend}
      disabled={!input.trim()}
      class="px-6 py-3 bg-blue-500 text-white rounded-lg font-medium hover:bg-blue-600 disabled:bg-gray-300 disabled:cursor-not-allowed transition-colors self-end"
    >
      Send
    </button>
  </div>
  
  {#if input.length > 0}
    <p class="text-xs text-gray-500 mt-2">{input.length} characters</p>
  {/if}
</div>
