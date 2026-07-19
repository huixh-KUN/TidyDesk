# TidyDesk

一款基于 **Tauri 2 + React 19 + TypeScript + SQLite** 的桌面快速启动器，类 uTools/Wox 风格。

![Tauri](https://img.shields.io/badge/Tauri-2.x-ffc131) ![React](https://img.shields.io/badge/React-19-61dafb) ![TypeScript](https://img.shields.io/badge/TypeScript-5.8-3178c6)

## 特性

- **全局快捷键呼出** — 默认 `Ctrl+Space`，支持自定义录制
- **应用/文件快速搜索** — 索引开始菜单、桌面、自定义目录，拼音/缩写模糊匹配
- **内联计算器** — 输入数学表达式即时求值（如 `(12+34)*5`）
- **系统命令** — 关机、重启、锁屏、休眠、打开终端/文件夹等
- **网页搜索** — 内置百度、必应、Google、GitHub、Stack Overflow 等多引擎
- **剪贴板历史** — 后台监控复制内容，支持文本/图片/文件，可搜索历史
- **插件系统** — 支持 Action（后台执行）和 UI（内嵌页面）两种插件
- **固定指令** — 常用项目可固定到列表顶部，支持拖拽排序
- **本地快捷方式** — 手动添加文件/文件夹快捷方式
- **开机自启动**
- **深色/浅色主题 + 强调色自定义**
- **系统托盘** — 托盘菜单快捷操作
- **窗口位置记忆** — 自动记住窗口位置，失焦自动隐藏

## 截图

（暂无）

## 开发

### 前置要求

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://www.rust-lang.org/) (latest stable)
- [Tauri 2 CLI](https://v2.tauri.app/)

### 启动开发模式

```bash
npm install
npm run tauri dev
```

前端开发服务器运行在 `http://localhost:1420`。

### 构建

```bash
npm run tauri build
```

## 技术栈

| 层 | 技术 |
|---|---|
| 前端框架 | React 19 + TypeScript |
| 构建工具 | Vite 7 |
| 样式 | Tailwind CSS 4 |
| 桌面框架 | Tauri 2 (Rust) |
| 数据库 | SQLite (rusqlite) |
| 图标 | Lucide React |
| 虚拟列表 | TanStack React Virtual |
| 剪贴板 | arboard |
| 拼音匹配 | rust-pinyin |
| 文件监控 | notify (Rust) |

## 项目结构

```
TidyDesk/
├── src/                    # 前端 (React)
│   ├── App.tsx             # 主应用逻辑
│   ├── main.tsx            # 入口
│   ├── components/
│   │   ├── SearchBar.tsx   # 搜索输入框
│   │   ├── ResultList.tsx  # 结果列表
│   │   ├── ResultItem.tsx  # 单条结果项
│   │   ├── Settings.tsx    # 设置面板（8 个标签页）
│   │   ├── ClipboardManager.tsx  # 剪贴板历史
│   │   ├── PluginManager.tsx     # 插件管理
│   │   └── PluginView.tsx        # UI 插件容器
│   ├── hooks/
│   │   └── useSearch.ts   # 搜索逻辑 Hook
│   └── types/
│       ├── webSearch.ts   # 搜索引擎定义
│       └── clipboard.ts   # 剪贴板类型
├── src-tauri/              # 后端 (Rust)
│   ├── src/
│   │   ├── lib.rs          # 应用入口、快捷键、托盘、插件、剪贴板
│   │   ├── main.rs         # 入口
│   │   ├── commands/       # Tauri 命令
│   │   │   ├── search.rs   # 搜索
│   │   │   ├── scan.rs     # 扫描
│   │   │   ├── launch.rs   # 启动
│   │   │   ├── icon.rs     # 图标提取
│   │   │   ├── settings.rs # 设置
│   │   │   ├── clipboard.rs# 剪贴板
│   │   │   ├── pinned.rs   # 固定指令
│   │   │   ├── shortcuts.rs# 本地快捷方式
│   │   │   ├── system.rs   # 系统命令
│   │   │   └── refresh.rs  # 刷新
│   │   ├── scanner/        # 文件扫描
│   │   ├── search/         # 搜索引擎
│   │   ├── clipboard/      # 剪贴板监控
│   │   ├── plugin.rs       # 插件管理
│   │   └── db.rs           # 数据库
│   ├── Cargo.toml
│   └── tauri.conf.json
├── public/
├── dist/
└── package.json
```

## 快捷键

| 操作 | 快捷键 |
|---|---|
| 呼出/隐藏 | `Ctrl+Space` (可自定义) |
| 选择下/上一项 | `↑` `↓` |
| 确认/启动 | `Enter` |
| 清空搜索/关闭 | `Escape` |
| 固定/取消固定 | 右键点击结果项 |

## 插件

TidyDesk 支持两种插件类型：

1. **Action 插件** — 后台执行操作（如打开 URL、运行脚本），结果显示在搜索结果中
2. **UI 插件** — 以内嵌页面形式展示完整界面，支持前后端交互

插件放在数据目录下的 `plugins/` 文件夹中。

## 许可

MIT
