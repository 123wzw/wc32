<template>
  <Layout>
    <div class="settings-page">
      <div class="page-header">
        <h1>设置</h1>
      </div>

      <div class="settings-content">
        <div class="settings-section">
          <h2>服务器设置</h2>
          <el-card class="setting-card">
            <el-form label-width="120px">
              <el-form-item label="服务器地址">
                <el-input v-model="serverUrl" placeholder="http://localhost:8080" />
              </el-form-item>
              <el-form-item label="">
                <el-button type="primary" @click="saveServerSetting">保存设置</el-button>
              </el-form-item>
            </el-form>
          </el-card>
        </div>

        <div class="settings-section">
          <h2>关于</h2>
          <el-card class="setting-card">
            <div class="about-info">
              <div class="about-icon">🎮</div>
              <div class="about-text">
                <h3>游戏配置管家</h3>
                <p class="version">版本 0.1.0</p>
                <p class="description">
                  管理你的单机游戏配置文件，支持云端加密同步。<br>
                  基于 Tauri + Vue3 + Rust 构建
                </p>
              </div>
            </div>
          </el-card>
        </div>

        <div class="settings-section">
          <h2>数据管理</h2>
          <el-card class="setting-card">
            <p class="setting-desc">游戏配置数据存储在本地</p>
            <el-button type="warning" @click="showDataPath">查看数据目录</el-button>
          </el-card>
        </div>
      </div>
    </div>
  </Layout>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useSyncStore } from '../stores/sync'
import Layout from '../components/Layout.vue'
import { ElMessage } from 'element-plus'
import { invoke } from '@tauri-apps/api/tauri'

const syncStore = useSyncStore()
const serverUrl = ref(syncStore.serverUrl)

onMounted(() => {
  loadSettings()
})

async function loadSettings() {
  try {
    const settings = await invoke<string>('get_settings')
    if (settings) {
      const parsed = JSON.parse(settings)
      if (parsed.serverUrl) {
        serverUrl.value = parsed.serverUrl
        syncStore.setServerUrl(parsed.serverUrl)
      }
    }
  } catch (e) {
    console.error('Failed to load settings:', e)
  }
}

async function saveServerSetting() {
  try {
    await invoke('save_settings', { settings: JSON.stringify({ serverUrl: serverUrl.value }) })
    syncStore.setServerUrl(serverUrl.value)
    ElMessage.success('设置已保存')
  } catch (e) {
    ElMessage.error('保存失败')
    console.error(e)
  }
}

async function showDataPath() {
  try {
    const path = await invoke<string>('get_data_dir')
    ElMessage.info(`数据目录: ${path}`)
  } catch (e) {
    console.error(e)
  }
}
</script>

<style scoped>
.settings-page {
  padding: 24px;
}

.page-header h1 {
  font-size: 24px;
  color: #1e293b;
  margin: 0 0 24px 0;
}

.settings-content {
  max-width: 600px;
}

.settings-section {
  margin-bottom: 24px;
}

.settings-section h2 {
  font-size: 16px;
  color: #475569;
  margin: 0 0 12px 0;
}

.setting-card {
  border-radius: 12px;
}

.setting-desc {
  color: #64748b;
  margin: 0 0 16px 0;
  font-size: 14px;
}

.about-info {
  display: flex;
  gap: 20px;
  align-items: flex-start;
}

.about-icon {
  font-size: 48px;
}

.about-text h3 {
  font-size: 18px;
  color: #1e293b;
  margin: 0 0 4px 0;
}

.version {
  color: #94a3b8;
  font-size: 13px;
  margin: 0 0 12px 0;
}

.description {
  color: #64748b;
  font-size: 14px;
  line-height: 1.6;
  margin: 0;
}
</style>
