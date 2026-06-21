import { defineStore } from 'pinia'
import { ref } from 'vue'
import type { User, SyncRecord, ConflictCheckResult, ConfigVersion } from '../types'
import { invoke } from '@tauri-apps/api/tauri'

export const useSyncStore = defineStore('sync', () => {
  const user = ref<User | null>(null)
  const syncRecords = ref<SyncRecord[]>([])
  const isSyncing = ref(false)
  const serverUrl = ref('http://localhost:8080')

  async function login(username: string, password: string): Promise<boolean> {
    try {
      const data = await invoke<string>('login', { username, password, serverUrl: serverUrl.value })
      user.value = JSON.parse(data)
      return true
    } catch (e) {
      console.error('Login failed:', e)
      return false
    }
  }

  async function register(username: string, password: string): Promise<boolean> {
    try {
      await invoke('register', { username, password, serverUrl: serverUrl.value })
      return true
    } catch (e) {
      console.error('Register failed:', e)
      return false
    }
  }

  function logout() {
    user.value = null
  }

  function addRecord(gameId: string, action: 'upload' | 'download'): SyncRecord {
    const record: SyncRecord = {
      id: Date.now().toString(),
      gameId,
      gameName: '',
      action,
      timestamp: Date.now(),
      status: 'pending',
    }
    syncRecords.value.unshift(record)
    return record
  }

  async function uploadGameConfig(gameId: string, encryptionKey: string): Promise<boolean> {
    if (!user.value) return false
    isSyncing.value = true
    const record = addRecord(gameId, 'upload')
    try {
      await invoke('upload_game_config', {
        gameId,
        token: user.value.token,
        encryptionKey,
        serverUrl: serverUrl.value,
      })
      record.status = 'success'
      return true
    } catch (e) {
      console.error('Upload failed:', e)
      record.status = 'failed'
      record.message = String(e)
      return false
    } finally {
      isSyncing.value = false
    }
  }

  async function downloadGameConfig(gameId: string, encryptionKey: string): Promise<boolean> {
    if (!user.value) return false
    isSyncing.value = true
    const record = addRecord(gameId, 'download')
    try {
      await invoke('download_game_config', {
        gameId,
        token: user.value.token,
        encryptionKey,
        serverUrl: serverUrl.value,
      })
      record.status = 'success'
      return true
    } catch (e) {
      console.error('Download failed:', e)
      record.status = 'failed'
      record.message = String(e)
      return false
    } finally {
      isSyncing.value = false
    }
  }

  async function checkUploadConflicts(gameId: string, encryptionKey: string): Promise<ConflictCheckResult | null> {
    if (!user.value) return null
    try {
      const data = await invoke<string>('check_upload_conflicts', {
        gameId,
        token: user.value.token,
        encryptionKey,
        serverUrl: serverUrl.value,
      })
      return JSON.parse(data) as ConflictCheckResult
    } catch (e) {
      console.error('Check upload conflicts failed:', e)
      return null
    }
  }

  async function checkDownloadConflicts(gameId: string, encryptionKey: string): Promise<ConflictCheckResult | null> {
    if (!user.value) return null
    try {
      const data = await invoke<string>('check_download_conflicts', {
        gameId,
        token: user.value.token,
        encryptionKey,
        serverUrl: serverUrl.value,
      })
      return JSON.parse(data) as ConflictCheckResult
    } catch (e) {
      console.error('Check download conflicts failed:', e)
      return null
    }
  }

  async function forceUploadGameConfig(gameId: string, encryptionKey: string): Promise<boolean> {
    if (!user.value) return false
    isSyncing.value = true
    const record = addRecord(gameId, 'upload')
    try {
      await invoke('force_upload_game_config', {
        gameId,
        token: user.value.token,
        encryptionKey,
        serverUrl: serverUrl.value,
      })
      record.status = 'success'
      return true
    } catch (e) {
      console.error('Force upload failed:', e)
      record.status = 'failed'
      record.message = String(e)
      return false
    } finally {
      isSyncing.value = false
    }
  }

  async function forceDownloadGameConfig(gameId: string, encryptionKey: string): Promise<boolean> {
    if (!user.value) return false
    isSyncing.value = true
    const record = addRecord(gameId, 'download')
    try {
      await invoke('force_download_game_config', {
        gameId,
        token: user.value.token,
        encryptionKey,
        serverUrl: serverUrl.value,
      })
      record.status = 'success'
      return true
    } catch (e) {
      console.error('Force download failed:', e)
      record.status = 'failed'
      record.message = String(e)
      return false
    } finally {
      isSyncing.value = false
    }
  }

  async function listRemoteConfigs(): Promise<string[]> {
    if (!user.value) return []
    try {
      const data = await invoke<string>('list_remote_configs', {
        token: user.value.token,
        serverUrl: serverUrl.value,
      })
      return JSON.parse(data)
    } catch (e) {
      console.error('List remote configs failed:', e)
      return []
    }
  }

  function setServerUrl(url: string) {
    serverUrl.value = url
  }

  async function listConfigVersions(gameId?: string): Promise<ConfigVersion[]> {
    try {
      const data = await invoke<string>('list_config_versions', { gameId: gameId || null })
      return JSON.parse(data)
    } catch (e) {
      console.error('List config versions failed:', e)
      return []
    }
  }

  async function restoreConfigVersion(gameId: string, versionId: string, encryptionKey: string): Promise<boolean> {
    try {
      await invoke('restore_config_version', { gameId, versionId, encryptionKey })
      return true
    } catch (e) {
      console.error('Restore config version failed:', e)
      return false
    }
  }

  async function deleteConfigVersion(versionId: string): Promise<boolean> {
    try {
      await invoke('delete_config_version', { versionId })
      return true
    } catch (e) {
      console.error('Delete config version failed:', e)
      return false
    }
  }

  return {
    user,
    syncRecords,
    isSyncing,
    serverUrl,
    login,
    register,
    logout,
    uploadGameConfig,
    downloadGameConfig,
    checkUploadConflicts,
    checkDownloadConflicts,
    forceUploadGameConfig,
    forceDownloadGameConfig,
    listRemoteConfigs,
    setServerUrl,
    listConfigVersions,
    restoreConfigVersion,
    deleteConfigVersion,
  }
})
