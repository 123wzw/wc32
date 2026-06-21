<template>
  <Layout>
    <div class="game-list-page">
      <div class="page-header">
        <h1>我的游戏</h1>
        <el-button type="primary" @click="showAddDialog = true">
          <el-icon><Plus /></el-icon>
          添加游戏
        </el-button>
      </div>

      <div class="game-grid">
        <div
          v-for="game in gameStore.games"
          :key="game.id"
          class="game-card"
          @click="goToGame(game.id)"
        >
          <div class="game-icon">{{ getGameIcon(game.name) }}</div>
          <div class="game-info">
            <h3 class="game-name">{{ game.name }}</h3>
            <p class="game-path" :title="game.installPath">{{ game.installPath }}</p>
            <p v-if="game.executablePath" class="game-exe" :title="game.executablePath">
              ▶ {{ game.executablePath.split(/[\\/]/).pop() }}
            </p>
            <div class="game-meta">
              <span class="file-count">{{ game.configFiles.length }} 个文件</span>
              <span v-if="game.lastSynced" class="sync-time">
                同步于 {{ formatDate(game.lastSynced) }}
              </span>
            </div>
          </div>
          <div class="game-actions" @click.stop>
            <el-button
              size="small"
              type="success"
              :disabled="!game.executablePath"
              @click="handleRunGame(game)"
              :title="game.executablePath ? '启动游戏（自动同步）' : '请先在游戏详情中设置启动路径'"
            >
              <el-icon><VideoPlay /></el-icon>
              运行
            </el-button>
            <el-button size="small" type="danger" plain @click="deleteGame(game.id)">
              删除
            </el-button>
          </div>
        </div>

        <div v-if="gameStore.games.length === 0" class="empty-state">
          <div class="empty-icon">🎮</div>
          <p>还没有添加任何游戏</p>
          <p class="hint">点击上方"添加游戏"按钮开始</p>
        </div>
      </div>
    </div>

    <el-dialog v-model="showAddDialog" title="添加游戏" width="500px">
      <el-form :model="addForm" label-width="100px">
        <el-form-item label="游戏名称">
          <el-input v-model="addForm.name" placeholder="请输入游戏名称" />
        </el-form-item>
        <el-form-item label="安装目录">
          <div class="path-input">
            <el-input v-model="addForm.installPath" placeholder="选择游戏安装目录" />
            <el-button @click="selectDirectory">浏览</el-button>
          </div>
        </el-form-item>
        <el-form-item label="启动程序">
          <div class="path-input">
            <el-input v-model="addForm.executablePath" placeholder="选择 .exe / .app 启动程序（可选）" />
            <el-button @click="selectExecutable">浏览</el-button>
          </div>
          <div class="form-tip">配置后可一键启动游戏，启动前自动拉取配置，退出后自动上传</div>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="showAddDialog = false">取消</el-button>
        <el-button type="primary" @click="handleAddGame" :loading="scanning">
          {{ scanning ? '扫描中...' : '添加' }}
        </el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="showRunKeyDialog" :title="`启动 ${currentGame?.name} - 输入同步密钥`" width="420px">
      <p class="hint-text">
        已登录云端，启动游戏前将<b>自动拉取最新配置</b>，退出后<b>自动上传存档</b>。<br />
        请输入同步密钥：
      </p>
      <el-input
        v-model="runEncryptionKey"
        type="password"
        show-password
        placeholder="加密/解密密钥"
        @keyup.enter="confirmRunGame"
      />
      <template #footer>
        <el-button @click="showRunKeyDialog = false">取消</el-button>
        <el-button type="warning" @click="runGameWithoutSync">跳过同步直接启动</el-button>
        <el-button type="primary" @click="confirmRunGame">启动并同步</el-button>
      </template>
    </el-dialog>
  </Layout>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useGameStore } from '../stores/game'
import { useSyncStore } from '../stores/sync'
import Layout from '../components/Layout.vue'
import { Plus, VideoPlay } from '@element-plus/icons-vue'
import { open } from '@tauri-apps/api/dialog'
import { ElMessage, ElMessageBox } from 'element-plus'
import type { GameConfigFile, Game } from '../types'
import { listen } from '@tauri-apps/api/event'

const router = useRouter()
const gameStore = useGameStore()
const syncStore = useSyncStore()
const showAddDialog = ref(false)
const showRunKeyDialog = ref(false)
const scanning = ref(false)
const currentGame = ref<Game | null>(null)
const runEncryptionKey = ref('')

const addForm = reactive({
  name: '',
  installPath: '',
  executablePath: '',
})

onMounted(() => {
  gameStore.loadGames()

  listen('game-exited', (event) => {
    const payload: any = event.payload
    ElMessage.info(`${payload.gameName} 已退出${payload.exitCode != null ? `（退出码：${payload.exitCode}）` : ''}`)
  })

  listen('auto-sync-finished', (event) => {
    const payload: any = event.payload
    if (payload.success) {
      ElMessage.success(payload.message || '自动同步完成')
    } else {
      ElMessage.warning(payload.message || '自动同步失败，请手动操作')
    }
  })
})

function getGameIcon(name: string): string {
  const icons = ['🎮', '🕹️', '🎯', '🏆', '⚔️', '🛡️', '🗡️', '🏰']
  let hash = 0
  for (let i = 0; i < name.length; i++) {
    hash = name.charCodeAt(i + ((hash << 5) - hash))
  }
  return icons[Math.abs(hash) % icons.length]
}

function formatDate(timestamp: number): string {
  const date = new Date(timestamp * 1000)
  return date.toLocaleDateString()
}

function goToGame(gameId: string) {
  router.push(`/games/${gameId}`)
}

async function selectDirectory() {
  try {
    const selected = await open({
      directory: true,
      multiple: false,
    })
    if (selected && typeof selected === 'string') {
      addForm.installPath = selected
    }
  } catch (e) {
    console.error('Failed to select directory:', e)
  }
}

async function selectExecutable() {
  try {
    const selected = await open({
      multiple: false,
      filters: process.platform === 'darwin'
        ? [{ name: 'Applications', extensions: ['app', 'dmg'] }]
        : [{ name: 'Executables', extensions: ['exe', 'bat', 'cmd', 'lnk'] }],
    } as any)
    if (selected && typeof selected === 'string') {
      addForm.executablePath = selected
    }
  } catch (e) {
    console.error('Failed to select executable:', e)
  }
}

async function handleAddGame() {
  if (!addForm.name || !addForm.installPath) {
    ElMessage.warning('请填写游戏名称和安装目录')
    return
  }

  scanning.value = true
  try {
    const files: GameConfigFile[] = await gameStore.scanGameFiles(addForm.installPath)

    await gameStore.addGame({
      name: addForm.name,
      installPath: addForm.installPath,
      executablePath: addForm.executablePath || undefined,
      configFiles: files,
    })

    ElMessage.success('游戏添加成功')
    showAddDialog.value = false
    addForm.name = ''
    addForm.installPath = ''
    addForm.executablePath = ''
  } catch (e) {
    ElMessage.error('添加游戏失败')
    console.error(e)
  } finally {
    scanning.value = false
  }
}

async function deleteGame(gameId: string) {
  try {
    await ElMessageBox.confirm(
      '确定要删除这个游戏吗？配置文件不会被删除。',
      '删除确认',
      {
        type: 'warning',
      }
    )
    await gameStore.removeGame(gameId)
    ElMessage.success('删除成功')
  } catch {
  }
}

function handleRunGame(game: Game) {
  if (!game.executablePath) {
    ElMessage.warning('请先在游戏详情中设置启动路径')
    return
  }
  currentGame.value = game
  if (syncStore.user) {
    runEncryptionKey.value = ''
    showRunKeyDialog.value = true
  } else {
    runGameWithoutSync()
  }
}

async function runGameWithoutSync() {
  if (!currentGame.value) return
  try {
    const result = await gameStore.launchGame(currentGame.value.id)
    ElMessage.success(result.message)
    showRunKeyDialog.value = false
    currentGame.value = null
  } catch (e) {
    ElMessage.error(String(e))
  }
}

async function confirmRunGame() {
  if (!currentGame.value) return
  if (!runEncryptionKey.value) {
    ElMessage.warning('请输入密钥')
    return
  }
  try {
    const result = await gameStore.launchGame(currentGame.value.id, runEncryptionKey.value)
    ElMessage.success(result.message)
    if (result.preSync) {
      if (result.preSync.success) {
        ElMessage.success(result.preSync.message)
      } else {
        ElMessage.warning(result.preSync.message)
      }
    }
    showRunKeyDialog.value = false
    currentGame.value = null
    runEncryptionKey.value = ''
  } catch (e) {
    ElMessage.error(String(e))
  }
}
</script>

<style scoped>
.game-list-page {
  padding: 24px;
}

.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
}

.page-header h1 {
  font-size: 24px;
  color: #1e293b;
}

.game-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(380px, 1fr));
  gap: 16px;
}

.game-card {
  background: white;
  border-radius: 12px;
  padding: 20px;
  display: flex;
  gap: 16px;
  cursor: pointer;
  transition: all 0.2s;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  position: relative;
}

.game-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.1);
}

.game-icon {
  font-size: 40px;
  width: 56px;
  height: 56px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #eef2ff, #fdf4ff);
  border-radius: 12px;
  flex-shrink: 0;
}

.game-info {
  flex: 1;
  min-width: 0;
}

.game-name {
  font-size: 16px;
  color: #1e293b;
  margin: 0 0 6px 0;
  font-weight: 600;
}

.game-path {
  font-size: 12px;
  color: #64748b;
  margin: 0 0 4px 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.game-exe {
  font-size: 12px;
  color: #10b981;
  margin: 0 0 8px 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.game-meta {
  display: flex;
  gap: 12px;
  font-size: 11px;
}

.file-count {
  color: #3b82f6;
  background: #eff6ff;
  padding: 2px 8px;
  border-radius: 4px;
}

.sync-time {
  color: #94a3b8;
}

.game-actions {
  display: flex;
  flex-direction: column;
  gap: 6px;
  justify-content: center;
}

.empty-state {
  grid-column: 1 / -1;
  text-align: center;
  padding: 80px 0;
}

.empty-icon {
  font-size: 64px;
  margin-bottom: 16px;
  opacity: 0.5;
}

.empty-state p {
  color: #64748b;
  margin: 4px 0;
}

.hint {
  font-size: 13px;
  opacity: 0.7;
}

.path-input {
  display: flex;
  gap: 8px;
  width: 100%;
}

.path-input > :first-child {
  flex: 1;
}

.form-tip {
  font-size: 12px;
  color: #94a3b8;
  margin-top: 4px;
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
