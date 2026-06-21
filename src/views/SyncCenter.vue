<template>
  <Layout>
    <div class="sync-page">
      <div class="page-header">
        <h1>云端同步</h1>
      </div>

      <div v-if="!syncStore.user" class="login-section">
        <div class="login-card">
          <div class="login-icon">☁️</div>
          <h2>登录云端账号</h2>
          <p class="subtitle">同步你的游戏配置到云端</p>

          <el-tabs v-model="activeTab" class="login-tabs">
            <el-tab-pane label="登录" name="login">
              <el-form :model="loginForm" label-width="80px">
                <el-form-item label="用户名">
                  <el-input v-model="loginForm.username" placeholder="请输入用户名" />
                </el-form-item>
                <el-form-item label="密码">
                  <el-input v-model="loginForm.password" type="password" placeholder="请输入密码" show-password />
                </el-form-item>
                <el-button type="primary" class="submit-btn" @click="handleLogin" :loading="loggingIn">
                  登录
                </el-button>
              </el-form>
            </el-tab-pane>
            <el-tab-pane label="注册" name="register">
              <el-form :model="registerForm" label-width="80px">
                <el-form-item label="用户名">
                  <el-input v-model="registerForm.username" placeholder="请输入用户名" />
                </el-form-item>
                <el-form-item label="密码">
                  <el-input v-model="registerForm.password" type="password" placeholder="请输入密码" show-password />
                </el-form-item>
                <el-form-item label="确认密码">
                  <el-input v-model="registerForm.confirmPassword" type="password" placeholder="请确认密码" show-password />
                </el-form-item>
                <el-button type="primary" class="submit-btn" @click="handleRegister" :loading="registering">
                  注册
                </el-button>
              </el-form>
            </el-tab-pane>
          </el-tabs>
        </div>
      </div>

      <div v-else class="sync-content">
        <div class="user-card">
          <div class="user-avatar">{{ syncStore.user.username[0].toUpperCase() }}</div>
          <div class="user-info">
            <h3>{{ syncStore.user.username }}</h3>
            <p>已连接到 {{ syncStore.serverUrl }}</p>
          </div>
          <el-button type="danger" plain @click="syncStore.logout()">退出登录</el-button>
        </div>

        <div class="sync-section">
          <h2>同步游戏列表</h2>
          <div class="game-sync-list">
            <div
              v-for="game in gameStore.games"
              :key="game.id"
              class="game-sync-item"
            >
              <div class="game-info">
                <span class="game-icon">🎮</span>
                <div class="game-meta-block">
                  <span class="game-name">{{ game.name }}</span>
                  <span v-if="game.executablePath" class="game-exe-label">已配置自动同步启动</span>
                </div>
              </div>
              <div class="game-status">
                <span v-if="game.lastSynced" class="sync-time">
                  上次同步: {{ formatDate(game.lastSynced) }}
                </span>
                <span v-else class="not-synced">未同步</span>
              </div>
              <div class="sync-actions">
                <el-button size="small" @click="handleDownload(game.id)">
                  <el-icon><Download /></el-icon>
                  拉取
                </el-button>
                <el-button size="small" type="primary" @click="handleUpload(game.id)">
                  <el-icon><Upload /></el-icon>
                  上传
                </el-button>
              </div>
            </div>

            <div v-if="gameStore.games.length === 0" class="empty-games">
              还没有添加游戏，先去添加游戏吧
            </div>
          </div>
        </div>

        <div class="history-section">
          <h2>版本历史</h2>
          <div class="history-header">
            <el-select v-model="versionFilterGame" placeholder="按游戏筛选" clearable size="small" style="width: 200px;">
              <el-option
                v-for="g in gameStore.games"
                :key="g.id"
                :label="g.name"
                :value="g.id"
              />
            </el-select>
            <el-button size="small" @click="refreshVersions">
              <el-icon><Refresh /></el-icon>
              刷新
            </el-button>
          </div>
          <div class="history-list">
            <div
              v-for="ver in filteredVersions"
              :key="ver.versionId"
              class="version-item"
            >
              <div class="version-icon">
                {{ ver.action.includes('upload') || ver.action === 'auto_upload' ? '⬆️' : '⬇️' }}
              </div>
              <div class="version-info">
                <span class="version-label">{{ ver.label }}</span>
                <div class="version-meta">
                  <span class="version-game">{{ getGameName(ver.gameId) }}</span>
                  <span class="version-count">{{ ver.fileCount }} 个文件</span>
                  <span class="version-size">{{ formatSize(ver.totalSize) }}</span>
                </div>
                <span class="version-time">{{ formatFullDate(ver.timestamp) }}</span>
              </div>
              <div class="version-actions">
                <el-button size="small" type="primary" plain @click="handleRestore(ver)">
                  恢复此版本
                </el-button>
                <el-button size="small" type="danger" plain @click="handleDeleteVersion(ver)">
                  删除
                </el-button>
              </div>
            </div>

            <div v-if="filteredVersions.length === 0" class="empty-history">
              <div class="empty-icon">📚</div>
              <p>暂无版本记录</p>
              <p class="hint">成功上传或拉取配置后会自动保存版本快照</p>
            </div>
          </div>
        </div>

        <div class="history-section">
          <h2>同步历史</h2>
          <div class="history-list">
            <div
              v-for="record in syncStore.syncRecords.slice(0, 10)"
              :key="record.id"
              class="history-item"
            >
              <span class="history-icon">
                {{ record.action === 'upload' ? '⬆️' : '⬇️' }}
              </span>
              <span class="history-game">{{ record.gameId }}</span>
              <span class="history-action">{{ record.action === 'upload' ? '上传' : '下载' }}</span>
              <span class="history-time">{{ formatFullDate(record.timestamp) }}</span>
              <el-tag :type="record.status === 'success' ? 'success' : 'danger'" size="small">
                {{ record.status === 'success' ? '成功' : '失败' }}
              </el-tag>
            </div>

            <div v-if="syncStore.syncRecords.length === 0" class="empty-history">
              暂无同步记录
            </div>
          </div>
        </div>
      </div>

      <el-dialog v-model="showKeyDialog" title="输入密钥" width="400px">
        <el-form label-width="80px">
          <el-form-item label="密钥">
            <el-input v-model="encryptKey" type="password" show-password placeholder="加密/解密密钥" />
          </el-form-item>
        </el-form>
        <p class="tip">
          {{ currentAction === 'upload' ? '配置将使用此密钥加密后上传' : '将使用此密钥解密云端配置' }}
        </p>
        <template #footer>
          <el-button @click="showKeyDialog = false">取消</el-button>
          <el-button type="primary" @click="startSyncWithCheck" :loading="syncStore.isSyncing">
            确认
          </el-button>
        </template>
      </el-dialog>

      <el-dialog v-model="showConflictDialog" title="⚠️ 检测到同步冲突" width="560px">
        <div class="conflict-content">
          <p class="conflict-desc">
            {{ currentAction === 'upload' ? '上传前检测到云端版本已被其他设备修改：' : '拉取前检测到本地文件已被修改：' }}
          </p>
          <div class="conflict-list">
            <div
              v-for="conflict in currentConflicts"
              :key="conflict.path"
              class="conflict-item"
            >
              <span class="conflict-file">{{ conflict.path }}</span>
              <el-tag :type="getConflictTagType(conflict.conflictType)" size="small">
                {{ getConflictLabel(conflict.conflictType) }}
              </el-tag>
            </div>
          </div>
          <p class="conflict-tip">请选择如何处理这些冲突：</p>
        </div>
        <template #footer>
          <el-button @click="cancelConflict">取消操作</el-button>
          <el-button type="warning" @click="keepLocalVersion">
            {{ currentAction === 'upload' ? '保留本地，强制上传覆盖' : '保留本地版本，取消拉取' }}
          </el-button>
          <el-button type="primary" @click="useRemoteVersion">
            {{ currentAction === 'upload' ? '使用云端版本，取消上传' : '使用云端版本，强制覆盖本地' }}
          </el-button>
        </template>
      </el-dialog>

      <el-dialog v-model="showRestoreDialog" title="恢复历史版本" width="460px">
        <div v-if="restoreVersion" class="restore-content">
          <p>将恢复以下版本的配置快照：</p>
          <div class="restore-info">
            <p><b>版本：</b>{{ restoreVersion.label }}</p>
            <p><b>时间：</b>{{ formatFullDate(restoreVersion.timestamp) }}</p>
            <p><b>包含文件：</b>{{ restoreVersion.fileCount }} 个（{{ formatSize(restoreVersion.totalSize) }}）</p>
          </div>
          <el-alert
            type="warning"
            :closable="false"
            title="此操作将覆盖当前本地配置文件，建议先上传一份当前配置"
            style="margin-top: 16px;"
          />
          <el-form style="margin-top: 16px;" label-width="80px">
            <el-form-item label="解密密钥">
              <el-input v-model="restoreKey" type="password" show-password placeholder="输入加密密钥解密快照" />
            </el-form-item>
          </el-form>
        </div>
        <template #footer>
          <el-button @click="showRestoreDialog = false">取消</el-button>
          <el-button type="primary" @click="confirmRestore" :loading="restoring">确认恢复</el-button>
        </template>
      </el-dialog>
    </div>
  </Layout>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, computed } from 'vue'
import { useGameStore } from '../stores/game'
import { useSyncStore } from '../stores/sync'
import Layout from '../components/Layout.vue'
import { Upload, Download, Refresh } from '@element-plus/icons-vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import type { ConflictInfo, ConflictType, ConfigVersion } from '../types'

const gameStore = useGameStore()
const syncStore = useSyncStore()

const activeTab = ref('login')
const loggingIn = ref(false)
const registering = ref(false)

const loginForm = reactive({
  username: '',
  password: '',
})

const registerForm = reactive({
  username: '',
  password: '',
  confirmPassword: '',
})

const showKeyDialog = ref(false)
const showConflictDialog = ref(false)
const showRestoreDialog = ref(false)
const encryptKey = ref('')
const currentAction = ref<'upload' | 'download'>('upload')
const currentGameId = ref('')
const currentConflicts = ref<ConflictInfo[]>([])

const versionFilterGame = ref<string | undefined>(undefined)
const allVersions = ref<ConfigVersion[]>([])
const restoreVersion = ref<ConfigVersion | null>(null)
const restoreKey = ref('')
const restoring = ref(false)

const filteredVersions = computed(() => {
  if (!versionFilterGame.value) return allVersions.value
  return allVersions.value.filter(v => v.gameId === versionFilterGame.value)
})

onMounted(() => {
  gameStore.loadGames().then(() => refreshVersions())
})

async function refreshVersions() {
  allVersions.value = await syncStore.listConfigVersions()
}

function getGameName(gameId: string): string {
  const g = gameStore.games.find(x => x.id === gameId)
  return g?.name || '未知游戏'
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`
}

async function handleLogin() {
  if (!loginForm.username || !loginForm.password) {
    ElMessage.warning('请填写用户名和密码')
    return
  }
  loggingIn.value = true
  try {
    const success = await syncStore.login(loginForm.username, loginForm.password)
    if (success) {
      ElMessage.success('登录成功')
    } else {
      ElMessage.error('登录失败，请检查用户名和密码')
    }
  } catch (e) {
    ElMessage.error('登录失败')
  } finally {
    loggingIn.value = false
  }
}

async function handleRegister() {
  if (!registerForm.username || !registerForm.password) {
    ElMessage.warning('请填写用户名和密码')
    return
  }
  if (registerForm.password !== registerForm.confirmPassword) {
    ElMessage.warning('两次输入的密码不一致')
    return
  }
  registering.value = true
  try {
    const success = await syncStore.register(registerForm.username, registerForm.password)
    if (success) {
      ElMessage.success('注册成功，请登录')
      activeTab.value = 'login'
      loginForm.username = registerForm.username
    } else {
      ElMessage.error('注册失败，用户名可能已存在')
    }
  } catch (e) {
    ElMessage.error('注册失败')
  } finally {
    registering.value = false
  }
}

function handleUpload(gameId: string) {
  currentAction.value = 'upload'
  currentGameId.value = gameId
  encryptKey.value = ''
  showKeyDialog.value = true
}

function handleDownload(gameId: string) {
  currentAction.value = 'download'
  currentGameId.value = gameId
  encryptKey.value = ''
  showKeyDialog.value = true
}

async function startSyncWithCheck() {
  if (!encryptKey.value) {
    ElMessage.warning('请输入密钥')
    return
  }

  showKeyDialog.value = false

  try {
    if (currentAction.value === 'upload') {
      const checkResult = await syncStore.checkUploadConflicts(currentGameId.value, encryptKey.value)
      if (checkResult && checkResult.hasConflicts) {
        currentConflicts.value = checkResult.conflicts
        showConflictDialog.value = true
      } else {
        await doUpload()
      }
    } else {
      const checkResult = await syncStore.checkDownloadConflicts(currentGameId.value, encryptKey.value)
      if (checkResult && checkResult.hasConflicts) {
        currentConflicts.value = checkResult.conflicts
        showConflictDialog.value = true
      } else {
        await doDownload()
      }
    }
  } catch (e) {
    ElMessage.error('检测冲突失败，直接尝试同步')
    if (currentAction.value === 'upload') {
      await doUpload()
    } else {
      await doDownload()
    }
  }
}

async function doUpload() {
  const success = await syncStore.uploadGameConfig(currentGameId.value, encryptKey.value)
  if (success) {
    ElMessage.success('上传成功，已自动保存版本快照')
    await refreshVersions()
  } else {
    ElMessage.error('上传失败')
  }
}

async function doDownload() {
  const success = await syncStore.downloadGameConfig(currentGameId.value, encryptKey.value)
  if (success) {
    ElMessage.success('拉取成功，已自动保存版本快照')
    await refreshVersions()
  } else {
    ElMessage.error('拉取失败')
  }
}

function getConflictLabel(type: ConflictType): string {
  switch (type) {
    case 'LocalModified': return '本地已修改'
    case 'RemoteModified': return '云端已修改'
    case 'BothModified': return '两边都已修改'
    default: return '无冲突'
  }
}

function getConflictTagType(type: ConflictType): 'success' | 'warning' | 'danger' | 'info' {
  switch (type) {
    case 'BothModified': return 'danger'
    case 'LocalModified':
    case 'RemoteModified': return 'warning'
    default: return 'info'
  }
}

function cancelConflict() {
  showConflictDialog.value = false
  currentConflicts.value = []
  encryptKey.value = ''
}

async function keepLocalVersion() {
  if (currentAction.value === 'upload') {
    showConflictDialog.value = false
    const success = await syncStore.forceUploadGameConfig(currentGameId.value, encryptKey.value)
    if (success) {
      ElMessage.success('已强制上传，覆盖云端版本（已保存版本快照）')
      await refreshVersions()
    } else {
      ElMessage.error('上传失败')
    }
  } else {
    ElMessage.info('已保留本地版本，取消拉取')
    showConflictDialog.value = false
  }
  encryptKey.value = ''
  currentConflicts.value = []
}

async function useRemoteVersion() {
  if (currentAction.value === 'upload') {
    ElMessage.info('已取消上传，使用云端版本')
    showConflictDialog.value = false
  } else {
    showConflictDialog.value = false
    const success = await syncStore.forceDownloadGameConfig(currentGameId.value, encryptKey.value)
    if (success) {
      ElMessage.success('已强制拉取，覆盖本地版本（已保存版本快照）')
      await refreshVersions()
    } else {
      ElMessage.error('拉取失败')
    }
  }
  encryptKey.value = ''
  currentConflicts.value = []
}

function handleRestore(ver: ConfigVersion) {
  restoreVersion.value = ver
  restoreKey.value = ''
  showRestoreDialog.value = true
}

async function confirmRestore() {
  if (!restoreVersion.value) return
  if (!restoreKey.value) {
    ElMessage.warning('请输入解密密钥')
    return
  }
  restoring.value = true
  try {
    const success = await syncStore.restoreConfigVersion(
      restoreVersion.value.gameId,
      restoreVersion.value.versionId,
      restoreKey.value
    )
    if (success) {
      ElMessage.success(`已恢复到 ${restoreVersion.value.label}`)
      showRestoreDialog.value = false
      restoreVersion.value = null
      restoreKey.value = ''
    } else {
      ElMessage.error('恢复失败，可能是密钥错误或文件损坏')
    }
  } catch (e) {
    ElMessage.error('恢复失败：' + String(e))
  } finally {
    restoring.value = false
  }
}

async function handleDeleteVersion(ver: ConfigVersion) {
  try {
    await ElMessageBox.confirm(
      `确定删除版本快照 "${ver.label}" 吗？此操作不可撤销。`,
      '删除确认',
      { type: 'warning' }
    )
    const ok = await syncStore.deleteConfigVersion(ver.versionId)
    if (ok) {
      ElMessage.success('已删除')
      await refreshVersions()
    } else {
      ElMessage.error('删除失败')
    }
  } catch {
  }
}

function formatDate(timestamp: number): string {
  const date = new Date(timestamp * 1000)
  return date.toLocaleDateString()
}

function formatFullDate(timestamp: number): string {
  const t = timestamp < 1e12 ? timestamp * 1000 : timestamp
  const date = new Date(t)
  return date.toLocaleString()
}
</script>

<style scoped>
.sync-page {
  padding: 24px;
}

.page-header h1 {
  font-size: 24px;
  color: #1e293b;
  margin: 0 0 24px 0;
}

.login-section {
  display: flex;
  justify-content: center;
  align-items: center;
  padding: 40px 0;
}

.login-card {
  background: white;
  border-radius: 16px;
  padding: 40px;
  width: 400px;
  box-shadow: 0 4px 20px rgba(0, 0, 0, 0.08);
  text-align: center;
}

.login-icon {
  font-size: 64px;
  margin-bottom: 16px;
}

.login-card h2 {
  font-size: 24px;
  color: #1e293b;
  margin: 0 0 8px 0;
}

.subtitle {
  color: #94a3b8;
  margin-bottom: 24px;
}

.login-tabs {
  text-align: left;
}

.submit-btn {
  width: 100%;
  margin-top: 16px;
}

.sync-content {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.user-card {
  background: white;
  border-radius: 12px;
  padding: 20px 24px;
  display: flex;
  align-items: center;
  gap: 16px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}

.user-avatar {
  width: 48px;
  height: 48px;
  background: linear-gradient(135deg, #3b82f6, #8b5cf6);
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
  font-size: 20px;
  font-weight: 600;
}

.user-info {
  flex: 1;
}

.user-info h3 {
  font-size: 16px;
  color: #1e293b;
  margin: 0 0 4px 0;
}

.user-info p {
  font-size: 13px;
  color: #94a3b8;
  margin: 0;
}

.sync-section, .history-section {
  background: white;
  border-radius: 12px;
  padding: 20px 24px;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}

.sync-section h2, .history-section h2 {
  font-size: 16px;
  color: #1e293b;
  margin: 0 0 16px 0;
}

.game-sync-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.game-sync-item {
  display: flex;
  align-items: center;
  padding: 12px 16px;
  background: #f8fafc;
  border-radius: 8px;
}

.game-info {
  display: flex;
  align-items: center;
  gap: 12px;
  flex: 1;
}

.game-icon {
  font-size: 24px;
}

.game-meta-block {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.game-name {
  font-size: 14px;
  font-weight: 500;
  color: #1e293b;
}

.game-exe-label {
  font-size: 11px;
  color: #10b981;
  background: #ecfdf5;
  padding: 1px 6px;
  border-radius: 4px;
  align-self: flex-start;
}

.game-status {
  margin-right: 16px;
}

.sync-time {
  font-size: 12px;
  color: #64748b;
}

.not-synced {
  font-size: 12px;
  color: #f59e0b;
}

.sync-actions {
  display: flex;
  gap: 8px;
}

.empty-games {
  text-align: center;
  padding: 40px 0;
  color: #94a3b8;
}

.history-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.history-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.history-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 16px;
  background: #f8fafc;
  border-radius: 8px;
  font-size: 13px;
}

.history-icon {
  font-size: 16px;
}

.history-game {
  flex: 1;
  font-weight: 500;
  color: #1e293b;
}

.history-action {
  color: #64748b;
}

.history-time {
  color: #94a3b8;
  font-size: 12px;
}

.version-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  background: #f8fafc;
  border-radius: 8px;
  transition: background 0.15s;
}
.version-item:hover { background: #f1f5f9; }

.version-icon { font-size: 20px; }

.version-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.version-label {
  font-size: 14px;
  font-weight: 500;
  color: #1e293b;
}

.version-meta {
  display: flex;
  gap: 12px;
  font-size: 11px;
  color: #64748b;
}

.version-game, .version-count, .version-size {
  background: #e2e8f0;
  padding: 1px 6px;
  border-radius: 3px;
}

.version-time {
  font-size: 11px;
  color: #94a3b8;
}

.version-actions {
  display: flex;
  gap: 6px;
}

.empty-history {
  text-align: center;
  padding: 40px 0;
  color: #94a3b8;
  font-size: 14px;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.empty-icon { font-size: 40px; margin-bottom: 8px; opacity: 0.5; }
.hint { font-size: 12px; opacity: 0.8; }

.tip {
  font-size: 12px;
  color: #94a3b8;
  margin: 0;
}

.conflict-content {
  padding: 8px 0;
}

.conflict-desc {
  font-size: 14px;
  color: #1e293b;
  margin: 0 0 16px 0;
}

.conflict-list {
  max-height: 240px;
  overflow-y: auto;
  border: 1px solid #e2e8f0;
  border-radius: 8px;
  padding: 8px;
  margin-bottom: 16px;
}

.conflict-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  border-radius: 6px;
}

.conflict-item:hover {
  background: #f8fafc;
}

.conflict-file {
  font-size: 13px;
  color: #334155;
  font-family: monospace;
}

.conflict-tip {
  font-size: 13px;
  color: #64748b;
  margin: 0;
}

.restore-content {
  padding: 8px 0;
}
.restore-info {
  background: #f8fafc;
  padding: 12px 16px;
  border-radius: 8px;
  font-size: 13px;
  color: #334155;
  line-height: 2;
  margin: 12px 0;
}
.restore-info p { margin: 0; }
</style>
