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

<div class="p-4 bg-white border-t border-gray-200 shadow-lg">
  <div class="flex gap-2 items-end">
    <textarea
      bind:this={textarea}
      bind:value={input}
      on:input={handleInput}
      on:keydown={handleKeyDown}
      placeholder="Type a message..."
      class="flex-1 px-4 py-3 border-2 border-gray-200 rounded-3xl resize-none focus:outline-none focus:border-blue-400 transition-colors text-[15px] max-h-32"
      rows="1"
      style="min-height: 44px;"
    />
    <button
      on:click={handleSend}
      disabled={!input.trim()}
      class="w-11 h-11 flex items-center justify-center bg-gradient-to-br from-blue-500 to-purple-600 text-white rounded-full font-medium hover:shadow-lg disabled:from-gray-300 disabled:to-gray-300 disabled:cursor-not-allowed transition-all transform active:scale-95"
      title="Send message"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 19l9 2-9-18-9 18 9-2zm0 0v-8"/>
      </svg>
    </button>
  </div>
  
  {#if input.length > 0}
    <p class="text-[11px] text-gray-400 mt-2 px-2">{input.length} characters · Press Enter to send</p>
  {/if}
</div>
