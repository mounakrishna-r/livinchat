<script lang="ts">
  import { nanoid } from 'nanoid'
  
  let roomId = ''
  let username = ''
  let isCreating = false
  let currentRoom: string | null = null
  let currentUserId: string | null = null
  let currentUsername: string | null = null
  
  export let onRoomCreated: (roomId: string, userId: string, username: string) => void = () => {}
  
  async function createRoom() {
    isCreating = true
    try {
      const serverUrl = import.meta.env.VITE_SERVER_URL || 'http://localhost:3001'
      const response = await fetch(`${serverUrl}/api/rooms`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' }
      })
      
      const data = await response.json()
      currentRoom = data.room_id
      currentUserId = nanoid()
      currentUsername = username || 'Anonymous'
      onRoomCreated(currentRoom, currentUserId, currentUsername)
    } catch (error) {
      console.error('Failed to create room:', error)
    }
    isCreating = false
  }
  
  async function joinRoom() {
    if (!roomId.trim()) return
    
    try {
      const serverUrl = import.meta.env.VITE_SERVER_URL || 'http://localhost:3001'
      const response = await fetch(`${serverUrl}/api/rooms/${roomId}`)
      const data = await response.json()
      
      if (data.exists) {
        currentRoom = roomId
        currentUserId = nanoid()
        currentUsername = username || 'Anonymous'
        onRoomCreated(currentRoom, currentUserId, currentUsername)
      } else {
        alert('Room not found!')
      }
    } catch (error) {
      console.error('Failed to join room:', error)
      alert('Error joining room')
    }
  }
</script>

<div class="min-h-screen bg-gradient-to-br from-blue-50 via-purple-50 to-pink-50 flex items-center justify-center p-4">
  <div class="bg-white rounded-2xl shadow-2xl p-8 w-full max-w-md">
    <div class="text-center mb-8">
      <h1 class="text-4xl font-bold bg-gradient-to-r from-blue-600 to-purple-600 bg-clip-text text-transparent mb-2">
        LivinChat
      </h1>
      <p class="text-gray-600 text-sm">See what they're typing in real-time</p>
    </div>
    
    {#if !currentRoom}
      <div class="space-y-6">
        <div>
          <label for="username" class="block text-sm font-medium text-gray-700 mb-2">Your Name</label>
          <input
            type="text"
            id="username"
            bind:value={username}
            placeholder="Enter your name"
            class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent"
          />
        </div>
        
        <button
          on:click={createRoom}
          disabled={isCreating}
          class="w-full bg-gradient-to-r from-blue-500 to-purple-500 text-white font-semibold py-3 rounded-lg hover:from-blue-600 hover:to-purple-600 disabled:opacity-50 transition-all"
        >
          {isCreating ? 'Creating...' : '✨ Create New Room'}
        </button>
        
        <div class="relative">
          <div class="absolute inset-0 flex items-center">
            <div class="w-full border-t border-gray-200"></div>
          </div>
          <div class="relative flex justify-center text-sm">
            <span class="px-2 bg-white text-gray-500">or join existing</span>
          </div>
        </div>
        
        <div class="space-y-3">
          <input
            type="text"
            bind:value={roomId}
            placeholder="Enter room code (e.g., X7k9mP2q)"
            class="w-full px-4 py-2 border border-gray-300 rounded-lg focus:outline-none focus:ring-2 focus:ring-purple-500 focus:border-transparent font-mono text-center"
          />
          <button
            on:click={joinRoom}
            disabled={!roomId.trim()}
            class="w-full bg-gray-900 text-white font-semibold py-3 rounded-lg hover:bg-gray-800 disabled:bg-gray-300 disabled:cursor-not-allowed transition-all"
          >
            🚪 Join Room
          </button>
        </div>
      </div>
    {:else}
      <div class="bg-blue-50 border border-blue-200 rounded-lg p-4 text-center">
        <p class="text-sm text-gray-600 mb-2">Room Code:</p>
        <p class="text-2xl font-mono font-bold text-blue-600">{currentRoom}</p>
        <p class="text-xs text-gray-500 mt-3">Share this code with your friend!</p>
      </div>
    {/if}
  </div>
</div>
