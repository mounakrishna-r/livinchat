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

<div class="h-screen flex flex-col bg-gradient-to-br from-slate-50 to-blue-50">
  <!-- Header -->
  <div class="px-6 py-4 bg-gradient-to-r from-blue-600 to-purple-600 text-white shadow-lg">
    <div class="flex items-center justify-between max-w-7xl mx-auto">
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 bg-white/20 rounded-full flex items-center justify-center backdrop-blur-sm">
          <span class="text-xl">💬</span>
        </div>
        <div>
          <h1 class="font-bold text-lg">LivinChat</h1>
          <div class="flex items-center gap-2 text-xs text-white/80">
            <div class={`w-2 h-2 ${connected ? 'bg-green-400' : 'bg-red-400'} rounded-full ${connected ? 'animate-pulse' : ''}`}></div>
            <span class="font-mono font-medium">{roomId}</span>
          </div>
        </div>
      </div>
      
      <div class="text-right">
        <p class="font-semibold text-sm">{username}</p>
        {#if otherUser}
          <div class="flex items-center justify-end gap-1.5 text-xs text-white/90">
            <span>{otherUser.username}</span>
            <span>{otherUser.online ? '🟢' : '⚫'}</span>
          </div>
        {:else}
          <p class="text-xs text-white/70">Waiting for friend...</p>
        {/if}
      </div>
    </div>
  </div>
  
  <!-- Messages -->
  <MessageList {messages} currentUserId={userId} />
  
  <!-- Typing Indicator -->
  {#if otherUserTyping}
    <TypingIndicator typing={otherUserTyping} />
  {/if}
  
  <!-- Input -->
  <MessageInput 
    on:typing={handleTyping}
    on:send={handleSendMessage}
  />
</div>
