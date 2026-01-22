<script lang="ts">
  import { onMount } from 'svelte'
  import { nanoid } from 'nanoid'
  import type { TypingState, ChatMessage, User } from '../types'
  import TypingIndicator from './TypingIndicator.svelte'
  import MessageList from './MessageList.svelte'
  import MessageInput from './MessageInput.svelte'
  
  export let roomId: string = ''
  export let userId: string = ''
  export let username: string = ''
  
  let messages: ChatMessage[] = []
  let otherUser: User | null = null
  let otherUserTyping: TypingState | null = null
  let ws: WebSocket | null = null
  let connected = false
  
  async function connectToRoom() {
    const serverUrl = import.meta.env.VITE_SERVER_URL || 'https://livinchat-backend-608089659631.australia-southeast1.run.app'
    const wsUrl = `${serverUrl.replace('http', 'ws')}/ws/${roomId}/${userId}`
    
    ws = new WebSocket(wsUrl)
    
    ws.onopen = () => {
      connected = true
      ws?.send(JSON.stringify({
        type: 'join',
        username
      }))
    }
    
    ws.onmessage = (event) => {
      const msg = JSON.parse(event.data)
      
      switch (msg.type) {
        case 'user_joined':
          otherUser = {
            id: msg.user_id,
            username: msg.username,
            online: true
          }
          break
          
        case 'user_typing':
          otherUserTyping = {
            user_id: msg.user_id,
            username: msg.username,
            content: msg.content,
            cursor_position: msg.cursor_position
          }
          break
          
        case 'user_stopped_typing':
          otherUserTyping = null
          break
          
        case 'new_message':
          messages = [...messages, {
            id: msg.id,
            user_id: msg.user_id,
            username: msg.username,
            content: msg.content,
            timestamp: msg.timestamp
          }]
          otherUserTyping = null
          break
          
        case 'user_left':
          otherUser = null
          break
      }
    }
    
    ws.onerror = (error) => {
      console.error('WebSocket error:', error)
      connected = false
    }
    
    ws.onclose = () => {
      connected = false
    }
  }
  
  function handleTyping(event: CustomEvent) {
    const { content, cursorPosition } = event.detail
    
    if (ws && connected) {
      ws.send(JSON.stringify({
        type: 'typing',
        content,
        cursor_position: cursorPosition
      }))
    }
  }
  
  function handleSendMessage(event: CustomEvent) {
    const content = event.detail
    
    if (ws && connected) {
      ws.send(JSON.stringify({
        type: 'send_message',
        content
      }))
    }
  }
  
  onMount(() => {
    connectToRoom()
  })
</script>

<div class="h-screen flex flex-col bg-white">
  <!-- Header -->
  <div class="px-4 py-3 border-b border-gray-200 flex items-center justify-between bg-white shadow-sm">
    <div class="flex items-center gap-3">
      <div class={`w-3 h-3 ${connected ? 'bg-green-500' : 'bg-red-500'} rounded-full animate-pulse`}></div>
      <div>
        <h1 class="font-bold text-lg text-gray-900">LivinChat</h1>
        <p class="text-xs text-gray-500">Room: <span class="font-mono font-semibold">{roomId}</span></p>
      </div>
    </div>
    
    <div class="text-right">
      <p class="font-medium text-gray-900">{username}</p>
      {#if otherUser}
        <p class="text-sm text-gray-600">{otherUser.username} {otherUser.online ? '🟢' : '🔴'}</p>
      {:else}
        <p class="text-sm text-gray-400">Waiting for other user...</p>
      {/if}
    </div>
  </div>
  
  <!-- Messages -->
  <MessageList {messages} currentUserId={userId} />
  
  <!-- Typing Indicator -->
  {#if otherUserTyping}
    <div class="px-4 pt-2">
      <TypingIndicator typing={otherUserTyping} />
    </div>
  {/if}
  
  <!-- Input -->
  <MessageInput 
    on:typing={handleTyping}
    on:send={handleSendMessage}
  />
</div>
