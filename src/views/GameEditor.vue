<template>
  <Layout>
    <div class="game-editor-page">
      <div class="page-header">
        <div class="header-left">
          <el-button text @click="goBack">
            <el-icon><ArrowLeft /></el-icon>
            返回
          </el-button>
          <h1>{{ game?.name || '游戏详情' }}</h1>
        </div>
        <div class="header-right">
          <el-button
            type="success"
            :disabled="!game?.executablePath"
            @click="handleRunGame"
            :title="game?.executablePath ? '启动游戏（自动同步）' : '请先设置启动路径'"
          >
            <el-icon><VideoPlay /></el-icon>
            运行游戏
          </el-button>
          <el-button @click="showSettingsDialog = true">
            <el-icon><Setting /></el-icon>
            游戏设置
          </el-button>
          <el-button type="primary" :disabled="!syncStore.user" @click="showUploadDialog = true">
            <el-icon><Upload /></el-icon>
            上传云端
          </el-button>
          <el-button :disabled="!syncStore.user" @click="showDownloadDialog = true">
            <el-icon><Download /></el-icon>
            从云端拉取
          </el-button>
        </div>
      </div>

      <div class="editor-container">
        <aside class="file-sidebar">
          <div class="sidebar-header">
            <h3>配置文件</h3>
            <el-button size="small" @click="scanFiles">
              <el-icon><Refresh /></el-icon>
              刷新
            </el-button>
          </div>
          <div class="file-list">
            <div
              v-for="file in game?.configFiles || []"
              :key="file.path"
              class="file-item"
              :class="{ active: selectedFile?.path === file.path }"
              @click="selectFile(file)"
            >
              <span class="file-icon">{{ getFileIcon(file.name) }}</span>
              <div class="file-info">
                <span class="file-name">{{ file.name }}</span>
                <span class="file-type">{{ file.type }}</span>
              </div>
            </div>
          </div>
        </aside>

        <main class="editor-main">
          <div v-if="selectedFile" class="editor-header">
            <span class="file-title">{{ selectedFile.name }}</span>
            <span class="file-path">{{ selectedFile.path }}</span>
            <el-tag v-if="currentEncoding" size="small" type="info" class="encoding-tag">
              {{ currentEncoding }}
            </el-tag>
            <div class="editor-actions">
              <el-button size="small" @click="reloadFile">
                <el-icon><Refresh /></el-icon>
                重新加载
              </el-button>
              <el-button size="small" type="primary" @click="saveFile" :loading="saving">
                <el-icon><Check /></el-icon>
                保存
              </el-button>
            </div>
          </div>
          <div v-else class="no-file-selected">
            <div class="no-file-icon">📄</div>
            <p>选择左侧文件进行编辑</p>
          </div>
          <div v-if="selectedFile" class="editor-content">
            <textarea
              ref="editorRef"
              v-model="fileContent"
              class="code-editor"
              spellcheck="false"
            ></textarea>
          </div>
        </main>
      </div>
    </div>

    <el-dialog v-model="showUploadDialog" title="上传配置到云端" width="400px">
      <el-form label-width="100px">
        <el-form-item label="加密密钥">
          <el-input v-model="uploadKey" type="password" show-password placeholder="用于加密配置文件" />
        </el-form-item>
        <p class="tip">配置文件将使用此密钥加密后上传，请妥善保管密钥</p>
      </el-form>
      <template #footer>
        <el-button @click="showUploadDialog = false">取消</el-button>
        <el-button type="primary" @click="startUploadCheck" :loading="uploading">上传</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="showDownloadDialog" title="从云端拉取配置" width="400px">
      <el-form label-width="100px">
        <el-form-item label="解密密钥">
          <el-input v-model="downloadKey" type="password" show-password placeholder="用于解密配置文件" />
        </el-form-item>
        <p class="tip">将覆盖本地配置文件，请确保已备份</p>
      </el-form>
      <template #footer>
        <el-button @click="showDownloadDialog = false">取消</el-button>
        <el-button type="primary" @click="startDownloadCheck" :loading="downloading">拉取</el-button>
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

    <el-dialog v-model="showSettingsDialog" title="游戏设置" width="560px">
      <el-form :model="settingsForm" label-width="100px">
        <el-form-item label="游戏名称">
          <el-input v-model="settingsForm.name" placeholder="游戏显示名称" />
        </el-form-item>
        <el-form-item label="安装目录">
          <div class="path-input">
            <el-input v-model="settingsForm.installPath" placeholder="游戏安装根目录" />
            <el-button @click="async () => { const s = await open({directory:true, multiple:false}); if (s && typeof s==='string') settingsForm.installPath = s }">浏览</el-button>
          </div>
        </el-form-item>
        <el-form-item label="启动程序">
          <div class="path-input">
            <el-input v-model="settingsForm.executablePath" placeholder="选择 .exe 或 .app 可执行文件（推荐填写）" />
            <el-button @click="selectExeForSettings">浏览</el-button>
          </div>
          <div class="form-tip">
            设置启动路径后，点击"运行游戏"将自动：启动前<b>拉取云端配置</b> → 启动游戏 → 退出后<b>自动上传存档</b>
          </div>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showSettingsDialog = false">取消</el-button>
        <el-button @click="rescanFiles">重新扫描文件</el-button>
        <el-button type="primary" @click="saveGameSettings">保存</el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="showRunKeyDialog" :title="`启动 ${game?.name || '游戏'} - 输入同步密钥`" width="420px">
      <p class="hint-text">
        已登录云端账号，将在启动前<b>自动拉取最新配置</b>，游戏退出后<b>自动上传到云端</b>。<br />
        请输入配置同步密钥：
      </p>
      <el-input
        v-model="runEncryptionKey"
        type="password"
        show-password
        placeholder="加密/解密密钥"
        @keyup.enter="runGameDirect(false)"
      />
      <template #footer>
        <el-button @click="showRunKeyDialog = false">取消</el-button>
        <el-button type="warning" @click="() => runGameDirect(true)">跳过同步直接启动</el-button>
        <el-button type="primary" @click="() => runGameDirect(false)">启动并同步</el-button>
      </template>
    </el-dialog>
  </Layout>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useGameStore } from '../stores/game'
import { useSyncStore } from '../stores/sync'
import Layout from '../components/Layout.vue'
import { ArrowLeft, Upload, Download, Refresh, Check, VideoPlay, Setting } from '@element-plus/icons-vue'
import { ElMessage } from 'element-plus'
import { open } from '@tauri-apps/api/dialog'
import { listen } from '@tauri-apps/api/event'
import type { GameConfigFile, ConflictInfo, ConflictType, Game } from '../types'

const route = useRoute()
const router = useRouter()
const gameStore = useGameStore()
const syncStore = useSyncStore()

const selectedFile = ref<GameConfigFile | null>(null)
const fileContent = ref('')
const currentEncoding = ref('')
const saving = ref(false)
const uploading = ref(false)
const downloading = ref(false)
const showUploadDialog = ref(false)
const showDownloadDialog = ref(false)
const uploadKey = ref('')
const downloadKey = ref('')
const editorRef = ref<HTMLTextAreaElement | null>(null)

const showConflictDialog = ref(false)
const currentAction = ref<'upload' | 'download'>('upload')
const currentConflicts = ref<ConflictInfo[]>([])
const pendingKey = ref('')

const showSettingsDialog = ref(false)
const showRunKeyDialog = ref(false)
const settingsForm = reactive({
  name: '',
  installPath: '',
  executablePath: '',
})
const runEncryptionKey = ref('')

const game = computed(() => gameStore.selectedGame)

onMounted(() => {
  const gameId = route.params.id as string
  if (gameId) {
    gameStore.selectGame(gameId)
    gameStore.loadGames()
  }

  listen('game-exited', (event) => {
    const payload: any = event.payload
    if (game.value && payload.gameId === game.value.id) {
      ElMessage.info(`${payload.gameName} 已退出${payload.exitCode != null ? `（退出码：${payload.exitCode}）` : ''}`)
    }
  })

  listen('auto-sync-finished', (event) => {
    const payload: any = event.payload
    if (game.value && payload.gameId === game.value.id) {
      if (payload.success) {
        ElMessage.success(payload.message || '自动同步完成')
      } else {
        ElMessage.warning(payload.message || '自动同步失败，请手动操作')
      }
      gameStore.loadGames()
    }
  })
})

watch(showSettingsDialog, (openVal) => {
  if (openVal && game.value) {
    settingsForm.name = game.value.name
    settingsForm.installPath = game.value.installPath
    settingsForm.executablePath = game.value.executablePath || ''
  }
})

watch(() => route.params.id, (newId) => {
  if (newId) {
    gameStore.selectGame(newId as string)
    selectedFile.value = null
    fileContent.value = ''
    currentEncoding.value = ''
  }
})

function goBack() {
  router.push('/games')
}

function getFileIcon(name: string): string {
  const ext = name.split('.').pop()?.toLowerCase()
  if (['ini', 'cfg', 'conf'].includes(ext || '')) return '⚙️'
  if (['json'].includes(ext || '')) return '📋'
  if (['xml'].includes(ext || '')) return '📄'
  if (['sav', 'save', 'dat'].includes(ext || '')) return '💾'
  return '📄'
}

async function selectFile(file: GameConfigFile) {
  selectedFile.value = file
  await loadFileContent(file.path)
}

async function loadFileContent(filePath: string) {
  const gameId = route.params.id as string
  try {
    const result = await gameStore.readFile(gameId, filePath)
    fileContent.value = result.content
    currentEncoding.value = result.encoding
  } catch (e) {
    ElMessage.error('读取文件失败')
    console.error(e)
  }
}

async function saveFile() {
  if (!selectedFile.value) return
  const gameId = route.params.id as string
  saving.value = true
  try {
    await gameStore.writeFile(gameId, selectedFile.value.path, fileContent.value)
    ElMessage.success(`保存成功（${currentEncoding.value} 编码）`)
  } catch (e) {
    ElMessage.error('保存失败')
    console.error(e)
  } finally {
    saving.value = false
  }
}

async function reloadFile() {
  if (selectedFile.value) {
    await loadFileContent(selectedFile.value.path)
    ElMessage.success('已重新加载')
  }
}

async function scanFiles() {
  const gameId = route.params.id as string
  if (!game.value) return
  try {
    const files = await gameStore.scanGameFiles(game.value.installPath)
    if (game.value) {
      const updatedGame = { ...game.value, configFiles: files }
      await gameStore.updateGame(updatedGame)
      ElMessage.success(`扫描完成，找到 ${files.length} 个文件`)
    }
  } catch (e) {
    ElMessage.error('扫描失败')
    console.error(e)
  }
}

async function startUploadCheck() {
  if (!uploadKey.value) {
    ElMessage.warning('请输入加密密钥')
    return
  }
  const gameId = route.params.id as string
  uploading.value = true
  try {
    const checkResult = await syncStore.checkUploadConflicts(gameId, uploadKey.value)
    uploading.value = false

    if (checkResult && checkResult.hasConflicts) {
      currentAction.value = 'upload'
      currentConflicts.value = checkResult.conflicts
      pendingKey.value = uploadKey.value
      showUploadDialog.value = false
      showConflictDialog.value = true
    } else {
      await doUpload()
    }
  } catch (e) {
    uploading.value = false
    ElMessage.error('检测冲突失败，直接尝试上传')
    await doUpload()
  }
}

async function startDownloadCheck() {
  if (!downloadKey.value) {
    ElMessage.warning('请输入解密密钥')
    return
  }
  const gameId = route.params.id as string
  downloading.value = true
  try {
    const checkResult = await syncStore.checkDownloadConflicts(gameId, downloadKey.value)
    downloading.value = false

    if (checkResult && checkResult.hasConflicts) {
      currentAction.value = 'download'
      currentConflicts.value = checkResult.conflicts
      pendingKey.value = downloadKey.value
      showDownloadDialog.value = false
      showConflictDialog.value = true
    } else {
      await doDownload()
    }
  } catch (e) {
    downloading.value = false
    ElMessage.error('检测冲突失败，直接尝试拉取')
    await doDownload()
  }
}

async function doUpload() {
  const gameId = route.params.id as string
  uploading.value = true
  try {
    const success = await syncStore.uploadGameConfig(gameId, uploadKey.value || pendingKey.value)
    if (success) {
      ElMessage.success('上传成功')
      showUploadDialog.value = false
      showConflictDialog.value = false
      uploadKey.value = ''
      pendingKey.value = ''
    } else {
      ElMessage.error('上传失败')
    }
  } catch (e) {
    ElMessage.error('上传失败')
  } finally {
    uploading.value = false
  }
}

async function doDownload() {
  const gameId = route.params.id as string
  downloading.value = true
  try {
    const success = await syncStore.downloadGameConfig(gameId, downloadKey.value || pendingKey.value)
    if (success) {
      ElMessage.success('拉取成功')
      showDownloadDialog.value = false
      showConflictDialog.value = false
      downloadKey.value = ''
      pendingKey.value = ''
      if (selectedFile.value) {
        await loadFileContent(selectedFile.value.path)
      }
    } else {
      ElMessage.error('拉取失败')
    }
  } catch (e) {
    ElMessage.error('拉取失败')
  } finally {
    downloading.value = false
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
  pendingKey.value = ''
  currentConflicts.value = []
}

async function keepLocalVersion() {
  if (currentAction.value === 'upload') {
    const gameId = route.params.id as string
    uploading.value = true
    showConflictDialog.value = false
    try {
      const success = await syncStore.forceUploadGameConfig(gameId, pendingKey.value)
      if (success) {
        ElMessage.success('已强制上传，覆盖云端版本')
        uploadKey.value = ''
        pendingKey.value = ''
      } else {
        ElMessage.error('上传失败')
      }
    } catch (e) {
      ElMessage.error('上传失败')
    } finally {
      uploading.value = false
    }
  } else {
    ElMessage.info('已保留本地版本，取消拉取')
    showConflictDialog.value = false
    downloadKey.value = ''
    pendingKey.value = ''
  }
}

async function useRemoteVersion() {
  if (currentAction.value === 'upload') {
    ElMessage.info('已取消上传，使用云端版本')
    showConflictDialog.value = false
    uploadKey.value = ''
    pendingKey.value = ''
  } else {
    const gameId = route.params.id as string
    downloading.value = true
    showConflictDialog.value = false
    try {
      const success = await syncStore.forceDownloadGameConfig(gameId, pendingKey.value)
      if (success) {
        ElMessage.success('已强制拉取，覆盖本地版本')
        downloadKey.value = ''
        pendingKey.value = ''
        if (selectedFile.value) {
          await loadFileContent(selectedFile.value.path)
        }
      } else {
        ElMessage.error('拉取失败')
      }
    } catch (e) {
      ElMessage.error('拉取失败')
    } finally {
      downloading.value = false
    }
  }
}

function handleRunGame() {
  if (!game.value) return
  if (!game.value.executablePath) {
    ElMessage.warning('请先在游戏设置中配置启动路径')
    showSettingsDialog.value = true
    return
  }
  if (syncStore.user) {
    runEncryptionKey.value = ''
    showRunKeyDialog.value = true
  } else {
    runGameDirect(false)
  }
}

async function runGameDirect(skip: boolean) {
  if (!game.value) return
  try {
    const result = await gameStore.launchGame(game.value.id, skip ? undefined : runEncryptionKey.value)
    ElMessage.success(result.message)
    if (result.preSync) {
      if (result.preSync.success) {
        ElMessage.success(result.preSync.message)
      } else {
        ElMessage.warning(result.preSync.message)
      }
    }
    showRunKeyDialog.value = false
    runEncryptionKey.value = ''
  } catch (e) {
    ElMessage.error(String(e))
  }
}

async function selectExeForSettings() {
  try {
    const selected = await open({
      multiple: false,
      filters: (window as any).process?.platform === 'darwin'
        ? [{ name: 'Applications', extensions: ['app', 'dmg'] }]
        : [{ name: 'Executables', extensions: ['exe', 'bat', 'cmd', 'lnk'] }],
    } as any)
    if (selected && typeof selected === 'string') {
      settingsForm.executablePath = selected
    }
  } catch (e) {
    console.error(e)
  }
}

async function saveGameSettings() {
  if (!game.value || !settingsForm.name || !settingsForm.installPath) {
    ElMessage.warning('游戏名称和安装目录不能为空')
    return
  }
  try {
    const updated: Game = {
      ...game.value,
      name: settingsForm.name,
      installPath: settingsForm.installPath,
      executablePath: settingsForm.executablePath || undefined,
    }
    await gameStore.updateGame(updated)
    ElMessage.success('游戏设置已保存')
    showSettingsDialog.value = false
    await gameStore.loadGames()
    gameStore.selectGame(updated.id)
  } catch (e) {
    ElMessage.error(String(e))
  }
}

async function rescanFiles() {
  if (!settingsForm.installPath) return
  try {
    const files = await gameStore.scanGameFiles(settingsForm.installPath)
    if (game.value) {
      const updated: Game = {
        ...game.value,
        name: settingsForm.name,
        installPath: settingsForm.installPath,
        executablePath: settingsForm.executablePath || undefined,
        configFiles: files,
      }
      await gameStore.updateGame(updated)
      ElMessage.success(`扫描完成，共找到 ${files.length} 个配置文件`)
      await gameStore.loadGames()
      gameStore.selectGame(updated.id)
    }
  } catch (e) {
    ElMessage.error('扫描失败')
  }
}
</script>

<style scoped>
.game-editor-page {
  display: flex;
  flex-direction: column;
  height: 100vh;
}

.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  background: white;
  border-bottom: 1px solid #e2e8f0;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.header-left h1 {
  font-size: 20px;
  color: #1e293b;
  margin: 0;
}

.header-right {
  display: flex;
  gap: 8px;
}

.editor-container {
  flex: 1;
  display: flex;
  overflow: hidden;
}

.file-sidebar {
  width: 260px;
  background: white;
  border-right: 1px solid #e2e8f0;
  display: flex;
  flex-direction: column;
}

.sidebar-header {
  padding: 16px;
  border-bottom: 1px solid #e2e8f0;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.sidebar-header h3 {
  font-size: 14px;
  color: #475569;
  margin: 0;
}

.file-list {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}

.file-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 12px;
  border-radius: 8px;
  cursor: pointer;
  transition: background 0.2s;
}

.file-item:hover {
  background: #f1f5f9;
}

.file-item.active {
  background: #eff6ff;
}

.file-icon {
  font-size: 20px;
}

.file-info {
  flex: 1;
  min-width: 0;
}

.file-name {
  display: block;
  font-size: 13px;
  color: #1e293b;
  font-weight: 500;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.file-type {
  font-size: 11px;
  color: #94a3b8;
  text-transform: uppercase;
}

.editor-main {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.editor-header {
  padding: 12px 20px;
  background: #f8fafc;
  border-bottom: 1px solid #e2e8f0;
  display: flex;
  align-items: center;
  gap: 16px;
}

.file-title {
  font-size: 14px;
  font-weight: 600;
  color: #1e293b;
}

.file-path {
  font-size: 12px;
  color: #94a3b8;
}

.encoding-tag {
  margin-left: 0 !important;
}

.editor-actions {
  margin-left: auto;
  display: flex;
  gap: 8px;
}

.editor-content {
  flex: 1;
  overflow: hidden;
}

.code-editor {
  width: 100%;
  height: 100%;
  border: none;
  outline: none;
  padding: 20px;
  font-family: 'Consolas', 'Monaco', 'Courier New', monospace;
  font-size: 14px;
  line-height: 1.6;
  resize: none;
  background: #ffffff;
  color: #1e293b;
}

.no-file-selected {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  color: #94a3b8;
}

.no-file-icon {
  font-size: 64px;
  margin-bottom: 16px;
}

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

.path-input {
  display: flex;
  gap: 8px;
  width: 100%;
}
.path-input > :first-child { flex: 1; }

.form-tip {
  font-size: 12px;
  color: #94a3b8;
  margin-top: 6px;
  line-height: 1.5;
}

.hint-text {
  font-size: 13px;
  line-height: 1.6;
  color: #334155;
  margin: 0 0 16px 0;
  padding: 12px;
  background: #f0f9ff;
  border-radius: 8px;
}
</style>
