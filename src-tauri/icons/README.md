# Tauri Icons

Tauri 应用图标文件。

## 生成图标

使用以下命令生成应用图标（需要先准备一张 1024x1024 的 PNG 图标）：

```bash
npm run tauri icon path/to/icon.png
```

或使用 cargo 命令：

```bash
cargo tauri icon path/to/icon.png
```

## 图标格式

- icon.ico - Windows 图标
- icon.icns - macOS 图标
- 32x32.png - Linux 图标
- 128x128.png - 备用图标
- 128x128@2x.png - 高分辨率备用

目前使用的是占位图标，发布前请替换为实际图标。
