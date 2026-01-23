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
  class="flex-1 overflow-y-auto p-4 space-y-3"
  style="background: linear-gradient(to bottom, #f8fafc 0%, #e0e7ff 100%);"
>
  {#if messages.length === 0}
    <div class="h-full flex items-center justify-center">
      <div class="text-center">
        <div class="mb-4 text-6xl">💬</div>
        <p class="text-lg font-semibold text-gray-600">No messages yet</p>
        <p class="text-sm text-gray-400 mt-1">Start typing to begin the conversation</p>
      </div>
    </div>
  {:else}
    {#each messages as msg (msg.id)}
      <div class="flex {msg.user_id === currentUserId ? 'justify-end' : 'justify-start'} mb-1">
        <div class="flex flex-col {msg.user_id === currentUserId ? 'items-end' : 'items-start'} max-w-[75%]">
          {#if msg.user_id !== currentUserId}
            <span class="text-xs font-medium text-gray-600 mb-1 px-3">{msg.username}</span>
          {/if}
          <div class={`px-4 py-2.5 rounded-2xl shadow-md ${
            msg.user_id === currentUserId
              ? 'bg-gradient-to-br from-blue-500 to-purple-600 text-white rounded-tr-sm'
              : 'bg-white text-gray-800 rounded-tl-sm border border-gray-100'
          }`}>
            <p class="text-[15px] leading-relaxed break-words whitespace-pre-wrap">{msg.content}</p>
          </div>
          <span class="text-[10px] text-gray-500 mt-1 px-3">
            {new Date(msg.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
          </span>
        </div>
      </div>
    {/each}
  {/if}
</div>
