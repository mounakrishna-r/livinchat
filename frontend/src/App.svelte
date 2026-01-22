<script lang="ts">
  import RoomSelector from './components/RoomSelector.svelte'
  import ChatRoom from './components/ChatRoom.svelte'
  import './app.css'
  
  let activeRoom: string | null = null
  let userId: string | null = null
  let username: string | null = null
  
  function handleRoomCreated(event: CustomEvent | any) {
    const { detail } = event || {}
    if (detail) {
      activeRoom = detail.roomId
      userId = detail.userId
      username = detail.username
    }
  }
  
  function handleRoomSelected(roomId: string, id: string, name: string) {
    activeRoom = roomId
    userId = id
    username = name
  }
</script>

<svelte:head>
  <title>LivinChat - Real-Time Typing Chat</title>
  <meta name="description" content="See what people are typing in real-time, character by character." />
  <meta name="viewport" content="width=device-width, initial-scale=1" />
</svelte:head>

{#if !activeRoom}
  <RoomSelector on:roomCreated={(e) => {
    activeRoom = e.detail.roomId
    userId = e.detail.userId
    username = e.detail.username
  }} />
{:else if activeRoom && userId && username}
  <ChatRoom roomId={activeRoom} userId={userId} username={username} />
{/if}
