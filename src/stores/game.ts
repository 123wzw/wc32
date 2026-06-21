import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import type { Game, GameConfigFile, ReadFileResult, LaunchGameResult } from '../types'
import { invoke } from '@tauri-apps/api/tauri'
import { useSyncStore } from './sync'

export const useGameStore = defineStore('game', () => {
  const games = ref<Game[]>([])
  const selectedGameId = ref<string | null>(null)

  const selectedGame = computed(() => 
    games.value.find(g => g.id === selectedGameId.value) || null
  )

  async function loadGames() {
    try {
      const data = await invoke<string>('load_games')
      games.value = JSON.parse(data)
    } catch (e) {
      console.error('Failed to load games:', e)
    }
  }

  async function addGame(game: Omit<Game, 'id'>) {
    try {
      const data = await invoke<string>('add_game', { game: JSON.stringify(game) })
      const newGame: Game = JSON.parse(data)
      games.value.push(newGame)
      return newGame
    } catch (e) {
      console.error('Failed to add game:', e)
      throw e
    }
  }

  async function removeGame(gameId: string) {
    try {
      await invoke('remove_game', { gameId })
      games.value = games.value.filter(g => g.id !== gameId)
      if (selectedGameId.value === gameId) {
        selectedGameId.value = null
      }
    } catch (e) {
      console.error('Failed to remove game:', e)
      throw e
    }
  }

  async function updateGame(game: Game) {
    try {
      const data = await invoke<string>('update_game', { game: JSON.stringify(game) })
      const updatedGame: Game = JSON.parse(data)
      const idx = games.value.findIndex(g => g.id === updatedGame.id)
      if (idx !== -1) {
        games.value[idx] = updatedGame
      }
      return updatedGame
    } catch (e) {
      console.error('Failed to update game:', e)
      throw e
    }
  }

  async function readFile(gameId: string, filePath: string): Promise<ReadFileResult> {
    const data = await invoke<string>('read_file', { gameId, filePath })
    return JSON.parse(data) as ReadFileResult
  }

  async function writeFile(gameId: string, filePath: string, content: string): Promise<void> {
    return invoke<void>('write_file', { gameId, filePath, content })
  }

  async function getFileEncoding(gameId: string, filePath: string): Promise<string> {
    return invoke<string>('get_file_encoding', { gameId, filePath })
  }

  async function scanGameFiles(installPath: string): Promise<GameConfigFile[]> {
    try {
      const data = await invoke<string>('scan_game_files', { installPath })
      return JSON.parse(data)
    } catch (e) {
      console.error('Failed to scan game files:', e)
      throw e
    }
  }

  function selectGame(gameId: string) {
    selectedGameId.value = gameId
  }

  async function launchGame(gameId: string, encryptionKey?: string): Promise<LaunchGameResult> {
    const syncStore = useSyncStore()
    const serverUrl = syncStore.serverUrl
    const token = syncStore.user?.token
    const data = await invoke<string>('launch_game', {
      gameId,
      serverUrl: serverUrl || null,
      token: token || null,
      encryptionKey: encryptionKey || null,
    })
    return JSON.parse(data) as LaunchGameResult
  }

  return {
    games,
    selectedGameId,
    selectedGame,
    loadGames,
    addGame,
    removeGame,
    updateGame,
    readFile,
    writeFile,
    getFileEncoding,
    scanGameFiles,
    selectGame,
    launchGame,
  }
})
