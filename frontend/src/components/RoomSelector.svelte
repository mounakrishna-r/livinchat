<script lang="ts">
  import { nanoid } from 'nanoid'
  import { createEventDispatcher } from 'svelte'
  
  const dispatch = createEventDispatcher()
  
  let roomId = ''
  let username = ''
  let isCreating = false
  let currentRoom: string | null = null
  let currentUserId: string | null = null
  let currentUsername: string | null = null
  
  async function createRoom() {
    if (!username.trim()) {
      alert('Please enter your name')
      return
    }
    isCreating = true
    try {
      const serverUrl = import.meta.env.VITE_SERVER_URL || 'https://livinchat-backend-608089659631.australia-southeast1.run.app'
      const response = await fetch(`${serverUrl}/api/rooms`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' }
      })
      
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}`)
      }
      
      const data = await response.json()
      currentRoom = data.room_id
      currentUserId = nanoid()
      currentUsername = username
      dispatch('roomCreated', { roomId: currentRoom, userId: currentUserId, username: currentUsername })
    } catch (error) {
      console.error('Failed to create room:', error)
      alert('Failed to create room. Please try again.')
    }
    isCreating = false
  }
  
  async function joinRoom() {
    if (!roomId.trim()) {
      alert('Please enter a room code')
      return
    }
    if (!username.trim()) {
      alert('Please enter your name')
      return
    }
    
    try {
      const serverUrl = import.meta.env.VITE_SERVER_URL || 'https://livinchat-backend-608089659631.australia-southeast1.run.app'
      const response = await fetch(`${serverUrl}/api/rooms/${roomId}`)
      const data = await response.json()
      
      if (data.exists) {
        currentRoom = roomId
        currentUserId = nanoid()
        currentUsername = username
        dispatch('roomCreated', { roomId: currentRoom, userId: currentUserId, username: currentUsername })
      } else {
        alert('Room not found!')
      }
    } catch (error) {
      console.error('Failed to join room:', error)
      alert('Error joining room')
    }
  }
</script>

<div class="min-h-screen bg-white flex items-center justify-center p-6">
  <!-- Main container -->
  <div class="w-full max-w-2xl mx-auto">
    <!-- Header -->
    <div class="text-center mb-12 flex flex-col items-center">
      <div class="inline-block mb-6">
        <div class="bg-gradient-to-br from-blue-600 to-blue-500 text-white p-6 rounded-full shadow-xl">
          <span class="text-6xl">💬</span>
        </div>
      </div>
      <h1 class="text-7xl font-black text-blue-600 mb-4 tracking-tight">
        LivinChat
      </h1>
      <p class="text-2xl text-gray-700 font-medium">
        Talk to strangers and see what they type in real-time!
      </p>
    </div>
    
    {#if !currentRoom}
      <!-- Main action card -->
      <div class="bg-blue-600 rounded-2xl shadow-2xl p-10 mb-8">
        <div class="space-y-6">
          <div>
            <input
              type="text"
              id="username"
              bind:value={username}
              placeholder="Enter your name"
              class="w-full px-6 py-5 text-xl border-4 border-white rounded-xl focus:outline-none focus:ring-4 focus:ring-blue-300 text-center font-semibold"
            />
          </div>
          
          <button
            on:click={createRoom}
            disabled={isCreating}
            class="w-full bg-orange-500 hover:bg-orange-600 text-white font-black py-6 rounded-xl text-2xl disabled:opacity-50 disabled:cursor-not-allowed transition-all shadow-lg hover:shadow-xl transform hover:scale-105 active:scale-95"
          >
            {isCreating ? 'STARTING...' : 'START CHATTING'}
          </button>
          
          <p class="text-white text-center text-lg font-medium">
            Press the button to create a new chat room
          </p>
        </div>
      </div>
      
      <!-- Or divider -->
      <div class="relative py-8">
        <div class="absolute inset-0 flex items-center">
          <div class="w-full border-t-4 border-gray-300"></div>
        </div>
        <div class="relative flex justify-center">
          <span class="px-6 bg-white text-2xl font-black text-gray-600">OR</span>
        </div>
      </div>
      
      <!-- Join room card -->
      <div class="bg-green-600 rounded-2xl shadow-2xl p-10">
        <div class="space-y-6">
          <h2 class="text-white text-3xl font-black text-center">JOIN A ROOM</h2>
          
          <div>
            <input
              type="text"
              id="roomcode"
              bind:value={roomId}
              placeholder="ENTER ROOM CODE"
              class="w-full px-6 py-5 text-xl border-4 border-white rounded-xl focus:outline-none focus:ring-4 focus:ring-green-300 font-mono text-center font-bold uppercase tracking-widest"
              maxlength="8"
            />
          </div>
          
          <button
            on:click={joinRoom}
            disabled={!roomId.trim()}
            class="w-full bg-yellow-500 hover:bg-yellow-600 text-gray-900 font-black py-6 rounded-xl text-2xl disabled:bg-gray-400 disabled:text-gray-600 disabled:cursor-not-allowed transition-all shadow-lg hover:shadow-xl transform hover:scale-105 active:scale-95"
          >
            JOIN ROOM
          </button>
        </div>
      </div>
    {:else}
      <!-- Room created card -->
      <div class="bg-gradient-to-br from-purple-600 to-pink-600 rounded-2xl shadow-2xl p-12 text-center">
        <div class="space-y-6">
          <div class="text-8xl mb-4">🎉</div>
          <h2 class="text-white text-4xl font-black mb-4">ROOM CREATED!</h2>
          
          <div class="bg-white rounded-xl p-8 shadow-xl">
            <p class="text-gray-600 text-xl font-bold mb-4">SHARE THIS CODE:</p>
            <p class="text-6xl font-black text-purple-600 font-mono tracking-wider select-all mb-6">
              {currentRoom}
            </p>
            <button
              on:click={() => navigator.clipboard.writeText(currentRoom || '')}
              class="bg-blue-600 hover:bg-blue-700 text-white font-black px-8 py-4 rounded-xl text-lg transition-all shadow-lg hover:shadow-xl"
            >
              📋 COPY CODE
            </button>
          </div>
          
          <p class="text-white text-xl font-bold">
            Waiting for your friend to join...
          </p>
        </div>
      </div>
    {/if}
    
    <!-- Footer -->
    <div class="text-center mt-12 text-gray-500 text-sm">
      <p class="font-semibold">See every keystroke in real-time • Character by character</p>
    </div>
  </div>
</div>

<style>
  /* Remove all the fancy animations for a cleaner look */
</style>
