<script lang="ts">
  import type { TypingState } from '../types'
  
  export let typing: TypingState | null = null

  $: cursorOffset = typing ? typing.cursor_position * 0.55 : 0
</script>

{#if typing && typing.content.length > 0}
  <div class="p-4 bg-gradient-to-r from-purple-50 to-blue-50 border border-purple-200 rounded-lg shadow-sm animate-pulse-soft">
    <div class="flex items-center gap-2 mb-2">
      <div class="w-2 h-2 bg-green-500 rounded-full animate-pulse"></div>
      <span class="text-sm font-medium text-gray-700">{typing.username} is typing...</span>
    </div>
    
    <div class="relative p-3 bg-white rounded border border-purple-100 font-mono text-sm leading-relaxed">
      {typing.content}
      <span 
        class="absolute animate-cursor-blink text-purple-600 font-bold"
        style="left: {cursorOffset}ch"
      >
        |
      </span>
    </div>
  </div>
{/if}

<style>
  :global(.animate-cursor-blink) {
    animation: cursor-blink 1s step-start infinite;
  }

  @keyframes cursor-blink {
    50% {
      opacity: 0;
    }
  }
</style>
