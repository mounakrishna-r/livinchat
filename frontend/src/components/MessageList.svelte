<script lang="ts">
  import type { ChatMessage } from '../types'
  
  export let messages: ChatMessage[] = []
  export let currentUserId: string = ''

  let container: HTMLDivElement
  
  $: if (container) {
    setTimeout(() => {
      container.scrollTop = container.scrollHeight
    }, 0)
  }
</script>

<div 
  bind:this={container}
  class="flex-1 overflow-y-auto p-4 space-y-4 bg-gray-50"
>
  {#if messages.length === 0}
    <div class="h-full flex items-center justify-center">
      <div class="text-center text-gray-400">
        <p class="text-lg font-medium">No messages yet</p>
        <p class="text-sm">Start typing to begin the conversation</p>
      </div>
    </div>
  {:else}
    {#each messages as msg (msg.id)}
      <div class="flex {msg.user_id === currentUserId ? 'justify-end' : 'justify-start'}">
        <div class={`max-w-xs px-4 py-3 rounded-lg shadow-sm ${
          msg.user_id === currentUserId
            ? 'bg-blue-500 text-white rounded-br-none'
            : 'bg-white text-gray-900 border border-gray-200 rounded-bl-none'
        }`}>
          <p class="text-xs font-semibold {msg.user_id === currentUserId ? 'text-blue-100' : 'text-gray-500'} mb-1">
            {msg.username}
          </p>
          <p class="text-sm break-words whitespace-pre-wrap">{msg.content}</p>
          <p class="text-xs {msg.user_id === currentUserId ? 'text-blue-100' : 'text-gray-400'} mt-1">
            {new Date(msg.timestamp).toLocaleTimeString()}
          </p>
        </div>
      </div>
    {/each}
  {/if}
</div>
