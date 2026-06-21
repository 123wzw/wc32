export interface GameConfigFile {
  path: string
  name: string
  type: 'config' | 'save' | 'other'
  size?: number
  modifiedAt?: number
}

export interface Game {
  id: string
  name: string
  icon?: string
  installPath: string
  executablePath?: string
  configFiles: GameConfigFile[]
  lastSynced?: number
}

export interface ConfigVersion {
  versionId: string
  gameId: string
  timestamp: number
  action: string
  label: string
  fileCount: number
  totalSize: number
  archivePath: string
}

export interface LaunchSyncResult {
  success: boolean
  message: string
  filesRestored: number
}

export interface LaunchGameResult {
  success: boolean
  message: string
  preSync?: LaunchSyncResult
}

export interface User {
  username: string
  token: string
}

export interface SyncRecord {
  id: string
  gameId: string
  gameName: string
  action: 'upload' | 'download'
  timestamp: number
  status: 'success' | 'failed' | 'pending'
  message?: string
}

export interface ServerConfig {
  url: string
}

export interface ReadFileResult {
  content: string
  encoding: string
}

export type ConflictType = 'LocalModified' | 'RemoteModified' | 'BothModified' | 'NoConflict'

export interface ConflictInfo {
  path: string
  localHash: string
  remoteHash: string
  baseHash?: string
  conflictType: ConflictType
}

export interface ConflictCheckResult {
  hasConflicts: boolean
  conflicts: ConflictInfo[]
  safeFiles: string[]
}
