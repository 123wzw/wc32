# Game Config Sync Server

游戏配置同步服务器，提供用户认证和配置文件存储功能。

## 快速启动

```bash
cd server
go mod download
go run .
```

服务器默认监听 `:8080` 端口。

## 环境变量

| 变量名 | 默认值 | 说明 |
|--------|--------|------|
| `SERVER_ADDR` | `:8080` | 服务器监听地址 |
| `JWT_SECRET` | `game-config-sync-secret-key` | JWT 签名密钥 |
| `UPLOAD_DIR` | `./data` | 配置文件存储目录 |

## API 接口

### 认证接口

**注册**
```
POST /api/auth/register
Content-Type: application/json

{
  "username": "your-username",
  "password": "your-password"
}
```

**登录**
```
POST /api/auth/login
Content-Type: application/json

{
  "username": "your-username",
  "password": "your-password"
}
```

返回：
```json
{
  "success": true,
  "data": {
    "token": "jwt-token-here",
    "username": "your-username"
  }
}
```

### 配置接口（需认证）

请求头需携带：`Authorization: Bearer <token>`

**列出配置**
```
GET /api/configs
```

**获取配置**
```
GET /api/configs/:gameId
```

**上传配置**
```
PUT /api/configs/:gameId
Content-Type: multipart/form-data

data=<encrypted-config-data>
```

**删除配置**
```
DELETE /api/configs/:gameId
```

## 数据存储

- 用户数据存储在内存中（重启后丢失）
- 配置文件加密后存储在 `UPLOAD_DIR` 目录
- 每个用户独立目录，按游戏 ID 存储

## 注意事项

- 生产环境请务必修改 `JWT_SECRET`
- 建议使用 HTTPS 部署
- 用户数据目前仅存储在内存，生产环境需要接入数据库
