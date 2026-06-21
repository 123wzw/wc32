<template>
  <div class="layout">
    <aside class="sidebar">
      <div class="logo">
        <h2>🎮 游戏配置管家</h2>
      </div>
      <nav class="nav-menu">
        <router-link to="/games" class="nav-item">
          <span class="icon">🎯</span>
          <span>我的游戏</span>
        </router-link>
        <router-link to="/sync" class="nav-item">
          <span class="icon">☁️</span>
          <span>云端同步</span>
        </router-link>
        <router-link to="/settings" class="nav-item">
          <span class="icon">⚙️</span>
          <span>设置</span>
        </router-link>
      </nav>
      <div class="user-info" v-if="syncStore.user">
        <span class="username">{{ syncStore.user.username }}</span>
        <el-button size="small" type="danger" plain @click="syncStore.logout()">退出</el-button>
      </div>
    </aside>
    <main class="main-content">
      <slot />
    </main>
  </div>
</template>

<script setup lang="ts">
import { useSyncStore } from '../stores/sync'

const syncStore = useSyncStore()
</script>

<style scoped>
.layout {
  display: flex;
  width: 100%;
  height: 100vh;
}

.sidebar {
  width: 220px;
  background: linear-gradient(180deg, #1e293b 0%, #0f172a 100%);
  color: white;
  display: flex;
  flex-direction: column;
  padding: 20px 0;
}

.logo {
  padding: 0 20px 30px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.1);
}

.logo h2 {
  font-size: 18px;
  font-weight: 600;
}

.nav-menu {
  flex: 1;
  padding: 20px 0;
}

.nav-item {
  display: flex;
  align-items: center;
  padding: 12px 20px;
  color: #94a3b8;
  text-decoration: none;
  transition: all 0.2s;
  gap: 12px;
}

.nav-item:hover {
  background: rgba(255, 255, 255, 0.05);
  color: white;
}

.nav-item.router-link-active {
  background: rgba(59, 130, 246, 0.2);
  color: #3b82f6;
  border-right: 3px solid #3b82f6;
}

.icon {
  font-size: 18px;
}

.user-info {
  padding: 20px;
  border-top: 1px solid rgba(255, 255, 255, 0.1);
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.username {
  font-size: 14px;
  color: #e2e8f0;
}

.main-content {
  flex: 1;
  overflow: auto;
  background: #f1f5f9;
}
</style>
