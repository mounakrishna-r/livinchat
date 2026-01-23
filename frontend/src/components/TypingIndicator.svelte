<script lang="ts">
  import type { TypingState } from '../types'
  
  export let typing: TypingState | null = null

  $: cursorOffset = typing ? typing.cursor_position * 0.55 : 0
</script>

{#if typing && typing.content.length > 0}
  <div class="px-4 pb-3 animate-fade-in">
    <div class="flex items-start gap-2 max-w-[75%]">
      <div class="flex flex-col items-start">
        <span class="text-xs font-medium text-gray-600 mb-1 px-3">{typing.username}</span>
        <div class="px-4 py-2.5 bg-white rounded-2xl rounded-tl-sm shadow-md border border-purple-200">
          <div class="flex items-center gap-2 mb-1">
            <div class="flex gap-1">
              <div class="w-1.5 h-1.5 bg-purple-500 rounded-full animate-bounce" style="animation-delay: 0ms"></div>
              <div class="w-1.5 h-1.5 bg-purple-500 rounded-full animate-bounce" style="animation-delay: 150ms"></div>
              <div class="w-1.5 h-1.5 bg-purple-500 rounded-full animate-bounce" style="animation-delay: 300ms"></div>
            </div>
            <span class="text-xs text-purple-600 font-medium">typing...</span>
          </div>
          
          <div class="relative font-mono text-sm text-gray-700 leading-relaxed bg-purple-50 px-2 py-1 rounded border border-purple-100">
            {typing.content}<span class="animate-pulse text-purple-600 font-bold">|</span>
          </div>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  @keyframes fade-in {
    from {
      opacity: 0;
      transform: translateY(10px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  :global(.animate-fade-in) {
    animation: fade-in 0.2s ease-out;
  }
</style>
