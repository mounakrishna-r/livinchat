export interface ChatMessage {
  id: string
  user_id: string
  username: string
  content: string
  timestamp: number
}

export interface TypingState {
  user_id: string
  username: string
  content: string
  cursor_position: number
}

export interface User {
  id: string
  username: string
  online: boolean
}

export interface Room {
  id: string
  users: User[]
  messages: ChatMessage[]
}
