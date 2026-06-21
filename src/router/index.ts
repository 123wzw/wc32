import { createRouter, createWebHashHistory } from 'vue-router'
import GameList from '../views/GameList.vue'
import GameEditor from '../views/GameEditor.vue'
import SyncCenter from '../views/SyncCenter.vue'
import Settings from '../views/Settings.vue'

const routes = [
  { path: '/', redirect: '/games' },
  { path: '/games', component: GameList, name: 'games' },
  { path: '/games/:id', component: GameEditor, name: 'game-editor' },
  { path: '/sync', component: SyncCenter, name: 'sync' },
  { path: '/settings', component: Settings, name: 'settings' },
]

const router = createRouter({
  history: createWebHashHistory(),
  routes,
})

export default router
