# 游戏配置管家

基于 Tauri + Vue3 + Rust 构建的跨平台游戏配置管理工具，支持云端加密同步。

## 功能特性

- 🎮 本地游戏配置文件管理
- ✏️ 内置配置文件编辑器
- 🔒 AES-256-GCM 加密保护
- ☁️ 云端同步（自建 Go 服务器）
- 🖥️ 跨平台支持（Windows / macOS）

## 项目结构

```
.
├── src/                    # Vue3 前端源代码
│   ├── components/         # 通用组件
│   ├── views/              # 页面视图
│   ├── stores/             # Pinia 状态管理
│   ├── router/             # 路由配置
│   └── types/              # TypeScript 类型定义
├── src-tauri/              # Tauri Rust 后端
│   ├── src/
│   │   ├── main.rs         # 主程序入口
│   │   ├── models.rs       # 数据模型
│   │   ├── crypto.rs       # 加密模块
│   │   ├── game_manager.rs # 游戏管理
│   │   ├── config_archive.rs  # 配置归档
│   │   ├── sync_client.rs  # 同步客户端
│   │   └── settings.rs     # 设置管理
│   └── tauri.conf.json     # Tauri 配置
└── server/                 # Go 文件服务器
    ├── main.go             # 服务入口
    ├── auth.go             # 用户认证
    ├── storage.go          # 文件存储
    ├── handlers_auth.go    # 认证接口
    └── handlers_config.go  # 配置接口
```

## 快速开始

### 前置要求

- Node.js 18+
- Rust 1.70+
- Go 1.21+
- Tauri 开发环境

### 前端应用开发

```bash
# 安装依赖
npm install

# 开发模式运行
npm run tauri dev

# 构建生产版本
npm run tauri build
```

### 文件服务器

```bash
cd server

# 安装依赖
go mod download

# 运行服务器
go run .

# 或构建
go build -o game-config-server
```

### 环境变量

服务器支持以下环境变量：

- `SERVER_ADDR`: 监听地址，默认 `:8080`
- `JWT_SECRET`: JWT 密钥，默认 `game-config-sync-secret-key`
- `UPLOAD_DIR`: 上传文件目录，默认 `./data`

## 安全说明

- 配置文件使用 AES-256-GCM 算法加密
- 加密密钥由用户设置，不上传服务器
- 服务器仅存储加密后的配置文件
- 建议使用强密码作为加密密钥

## API 接口

### 认证

- `POST /api/auth/register` - 用户注册
- `POST /api/auth/login` - 用户登录

### 配置管理（需要 Bearer Token）

- `GET /api/configs` - 列出所有配置
- `GET /api/configs/:gameId` - 获取游戏配置
- `PUT /api/configs/:gameId` - 上传游戏配置
- `DELETE /api/configs/:gameId` - 删除游戏配置
