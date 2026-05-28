# CodePrep 架构文档

> 版本：0.1.0  
> 最后更新：2026-05-28  
> 目标读者：新接手项目的开发者

---

## 目录

1. [项目概览](#1-项目概览)
2. [技术栈](#2-技术栈)
3. [目录结构](#3-目录结构)
4. [架构总览](#4-架构总览)
5. [前端：路由与页面](#5-前端路由与页面)
6. [前端：状态管理](#6-前端状态管理)
7. [前端：Tauri IPC 桥接](#7-前端tauri-ipc-桥接)
8. [后端：入口与插件注册](#8-后端入口与插件注册)
9. [后端：Commands 层（IPC 命令）](#9-后端commands-层ipc-命令)
10. [后端：Services 层（业务逻辑）](#10-后端services-层业务逻辑)
11. [后端：Models 层（数据类型）](#11-后端models-层数据类型)
12. [数据库设计（8 张表）](#12-数据库设计8-张表)
13. [包管理器集成](#13-包管理器集成)
14. [搜索机制](#14-搜索机制)
15. [安装与卸载流程](#15-安装与卸载流程)
16. [gsudo 提权机制](#16-gsudo-提权机制)
17. [环境变量编辑器](#17-环境变量编辑器)
18. [预设系统](#18-预设系统)
19. [镜像源配置](#19-镜像源配置)
20. [资源嵌入](#20-资源嵌入)
21. [完整功能清单](#21-完整功能清单)
22. [开发指南](#22-开发指南)
23. [维护指南](#23-维护指南)

---

## 1. 项目概览

CodePrep 是一个 Windows 开发者环境一键部署工具。用户可通过图形界面搜索、安装、卸载、升级开发工具和运行时，也可以选择预设方案批量部署完整开发环境。

**核心价值：** 重装系统后，只需一个工具就能恢复完整的开发环境，无需逐个手动下载安装。

**目标用户：** Windows 开发者，特别是需要频繁重置环境或配置新机器的用户。

---

## 2. 技术栈

| 层 | 技术 | 版本 | 说明 |
|---|---|---|---|
| 桌面框架 | Tauri v2 | 2.x | Rust 驱动的原生桌面框架 |
| 前端框架 | Svelte 5 | ^5.55 | 编译时框架，响应式 `$state`/`$props` |
| 构建工具 | Vite 6 | ^6.4 | 前端打包 |
| 后端语言 | Rust | 1.95+ | 系统级逻辑、注册表操作 |
| 数据库 | SQLite (rusqlite) | 0.31 | 本地缓存 + 设置存储 |
| 连接池 | r2d2 + r2d2_sqlite | 0.8 / 0.24 | 多线程并发访问 |
| 包管理器 | Chocolatey / winget | — | 主/辅包管理器 |
| 提权工具 | gsudo | — | 嵌入式，免安装 |
| 目标架构 | x86_64-pc-windows-gnu | — | MinGW-w64 (w64devkit) |

**前端依赖（npm）：**

| 包 | 用途 |
|---|---|
| `@tauri-apps/api` ^2.11 | Tauri IPC invoke / listen |
| `@tauri-apps/plugin-dialog` ^2.7 | 原生文件对话框 |
| `@tauri-apps/plugin-notification` ^2.3 | 系统通知 |
| `@tauri-apps/plugin-shell` ^2.3 | 打开外部链接 |
| `chart.js` ^4.5 + `svelte-chartjs` ^4.0 | 统计图表 |

**后端依赖（Cargo.toml）：**

| 包 | 用途 |
|---|---|
| `tauri` 2.x | 桌面框架（tray-icon feature） |
| `rusqlite` (bundled) | SQLite 数据库 |
| `r2d2` + `r2d2_sqlite` | 连接池 |
| `winreg` 0.52 | Windows 注册表读/写 |
| `reqwest` 0.12 (json) | HTTP 请求（winget 源） |
| `windows-sys` 0.59 | Win32 API（广播环境变更） |
| `semver` 1.0 | 版本排序 |
| `sysinfo` 0.31 | 磁盘统计 |
| `walkdir` 2 | 目录遍历 |
| `chrono` 0.4 | 时间处理 |
| `dirs-next` 2.0 | 数据目录路径 |

---

## 3. 目录结构

```
CodePrep/
├── src/                          # Svelte 前端
│   ├── App.svelte                # 根组件：路由分发 + 事件监听
│   ├── main.js                   # 入口
│   ├── assets/styles/
│   │   ├── global.css            # CSS 变量、主题（light/dark）、全局样式
│   │   ├── components.css        # 通用组件样式（.card, .btn, .badge 等）
│   │   └── layout.css            # 布局样式（.layout, .sidebar, .main, .content）
│   ├── components/               # 可复用 UI 组件
│   │   ├── ChocoSettings.svelte  # Chocolatey 源配置子组件
│   │   ├── ComponentInfo.svelte  # 关于各组件版本信息的对话框
│   │   ├── LogPanel.svelte       # 安装日志实时面板
│   │   ├── PackageCard.svelte    # 包卡片（彩色头像 + 名称 + 标签 + 安装按钮）
│   │   ├── SearchBox.svelte      # 搜索输入框（未使用）
│   │   ├── Sidebar.svelte        # 侧边导航栏 + 搜索
│   │   ├── StatusBar.svelte      # 底部状态栏
│   │   └── Toast.svelte          # Toast 通知容器
│   ├── lib/
│   │   ├── api.js                # Tauri IPC 桥接（所有 invoke 和 listen）
│   │   └── stores/
│   │       ├── installQueue.js   # 安装队列 + 日志 + 刷新信号
│   │       ├── packages.js       # 搜索结果、已安装列表、预设
│   │       ├── theme.js          # 亮/暗主题切换 + localStorage 持久化
│   │       └── toast.js          # Toast 通知管理
│   └── pages/                    # 页面组件（每个对应一个路由）
│       ├── Discover.svelte       # 发现页（搜索结果显示 + 预设展示 + 分类筛选）
│       ├── EnvEditor.svelte      # 环境变量编辑器
│       ├── Home.svelte           # 首页
│       ├── Installed.svelte      # 已安装软件列表
│       ├── PackageDetail.svelte  # 包详情（版本选择 + 安装/卸载）
│       ├── PresetDetail.svelte   # 预设方案详情（包列表 + 批量安装）
│       ├── Presets.svelte        # 预设方案列表
│       ├── Settings.svelte       # 设置页
│       ├── SetupWizard.svelte    # 首次运行向导（安装 Chocolatey + 配置源）
│       └── Statistics.svelte     # 统计（磁盘使用、分类分布、月度趋势）
│
├── presets/                      # 预设方案 JSON（编译时嵌入）
│   ├── packages_index.json       # 374 个精选包的索引库
│   ├── lightweight.json          # 「极致轻量套装」
│   ├── frontend-dev.json         # 「前端开发套装」
│   ├── deep-learning.json        # 「深度学习环境」
│   └── python-beginner.json      # 「Python 入门套装」
│
├── src-tauri/                    # Rust 后端
│   ├── Cargo.toml                # Rust 依赖配置
│   ├── tauri.conf.json           # Tauri 窗口/打包/标识符配置
│   ├── resources/
│   │   ├── gsudo.exe             # gsudo 提权工具二进制（include_bytes!）
│   │   ├── install.ps1           # Chocolatey 官方安装脚本（include_str!）
│   │   └── installer.nsh         # NSIS 安装器钩子
│   └── src/
│       ├── main.rs               # 程序入口（fn main → codeprep_lib::run()）
│       ├── lib.rs                # Tauri 应用初始化、插件注册、Setup Hook
│       ├── commands/
│   │   └── mod.rs            # 28 个 IPC 命令实现 + 辅助函数
│       ├── models/
│       │   └── mod.rs            # 所有数据结构和枚举（30+ 类型）
│       └── services/
│           ├── mod.rs            # AppState 定义 + 模块声明
│           ├── database.rs       # 数据库初始化 / 迁移 / 查询操作（593 行）
│           ├── package_manager.rs # PackageManager trait 定义
│           ├── chocolatey.rs     # ChocolateyBackend 实现（195 行）
│           ├── winget.rs         # WinGetBackend 实现（286 行）
│           └── choco_utils.rs    # gsudo 初始化 + choco 子进程管理（242 行）
│
├── package.json                  # npm 依赖 + 构建脚本
├── vite.config.js                # Vite 配置（Svelte + 端口 1420）
└── svelte.config.js              # Svelte 配置（vitePreprocess）
```

---

## 4. 架构总览

### 分层架构

```
┌───────────────────────────────────────────────────┐
│                   Svelte 前端                       │
│  App.svelte (路由) → Pages → Components            │
│  stores/ (响应式状态) ←→ api.js (IPC 桥接)          │
└──────────────────────┬────────────────────────────┘
                       │ Tauri IPC (invoke / listen)
                       │ JSON 序列化 (serde)
┌──────────────────────┴────────────────────────────┐
│                Rust 后端 (src-tauri)                 │
│  lib.rs (Setup Hook)                               │
│  commands/mod.rs (IPC 命令处理)                     │
│  services/ (业务逻辑层)                             │
│  models/ (数据类型层)                               │
│  ┌──────────────┐  ┌──────────────┐               │
│  │  Chocolatey  │  │  WinGet      │               │
│  │  (主)        │  │  (辅)        │               │
│  └──────┬───────┘  └──────┬───────┘               │
│         │                 │                         │
│  ┌──────┴─────────────────┴───────┐                │
│  │  SQLite (rusqlite + r2d2)      │                │
│  └────────────────────────────────┘                │
└───────────────────────────────────────────────────┘
```

### 数据流

```
用户操作 → Svelte Page → api.js (invoke)
         → Rust Command (async)
         → Service Layer (AppState → PackageManager / Database)
         → Chocolatey/WinGet CLI 或 SQLite
         → 结果返回 → Command 序列化 → Frontend stores → UI 更新
```

### 事件流（实时日志）

```
Install 请求 → Rust Command → spawn_blocking
  → BufReader 逐行读取 stdout/stderr
  → 每行通过 mpsc channel 发送
  → 主线程通过 app_handle.emit("install-log", line) 广播
  → 前端 listen("install-log") → addLog() → LogPanel 实时更新
```

---

## 5. 前端：路由与页面

前端通过 `App.svelte` 中的 `currentRoute`（`$state`）实现手动路由，无第三方路由库。

### 路由表

```js
// App.svelte — navigate(route, params)
// currentRoute 决定渲染哪个页面组件

'home'              → Home.svelte              # 首页
'discover'          → Discover.svelte          # 发现/搜索/预设展示
'presets'           → Presets.svelte           # 预设方案列表
'preset-detail'     → PresetDetail.svelte      # 预设详情 + 批量安装
'installed'         → Installed.svelte         # 已安装列表
'env-editor'        → EnvEditor.svelte         # 环境变量编辑
'settings'          → Settings.svelte          # 设置
'package-detail'    → PackageDetail.svelte     # 包详情
默认（else）        → Home.svelte
```

### 路由跳转

```js
// 定义在 App.svelte
function navigate(route, params = {}) {
  if (params.query) searchQuery.set(params.query);
  currentRoute = route;
  routeParams = params;
}

// 使用示例（任意子组件通过 props 接收 navigate）
navigate('package-detail', { name: 'git', source: 'chocolatey' });
navigate('preset-detail', { id: 'lightweight' });
```

### 页面功能说明

| 页面 | 功能 |
|---|---|
| **Home** | 欢迎页，显示快捷入口和系统状态摘要 |
| **Discover** | 默认展示预设方案列表；搜索时展示搜索结果；支持分类筛选和分页 |
| **Presets** | 4 个预设方案的卡片列表，点击「查看详情」跳转到 `preset-detail` |
| **PresetDetail** | 预设方案的包列表（复选框 + 安装状态），支持一键全部安装/安装选中/进度提示/汇总 Toast |
| **Installed** | 已通过 CodePrep 安装的软件列表 |
| **PackageDetail** | 包详情（描述、版本选择、安装命令预览），支持安装/卸载 |
| **EnvEditor** | 环境变量查看/编辑/新增/删除，支持用户变量和系统变量 |
| **Settings** | Chocolatey 源配置、数据统计、关于信息 |
| **SetupWizard** | 首次引导：检测/安装 Chocolatey → 配置镜像源 → 完成 |
| **Statistics** | 图表展示：磁盘分区、分类分布、安装趋势、清理建议 |

---

## 6. 前端：状态管理

使用 Svelte 5 的 `writable` / `derived` store（`svelte/store`）。

### stores/packages.js — 搜索和包数据

```js
export const searchQuery = writable('');     // 搜索关键字
export const searchResults = writable([]);   // 搜索结果数组
export const searchTotal = writable(0);       // 结果总数
export const searchPage = writable(1);        // 当前页码
export const isSearching = writable(false);   // 搜索中标志
export const installedPackages = writable([]);// 已安装列表
export const currentPackage = writable(null); // 当前查看的包详情
export const presets = writable([]);          // 预设方案列表
```

### stores/installQueue.js — 安装队列和日志

```js
export const installQueue = writable([]);     // 安装任务队列
export const installLog = writable([]);       // 安装日志 [{line, timestamp}]
export const isInstalling = writable(false);  // 正在安装标志（全局禁用）
export const currentProgress = writable(0);   // 进度
export const refreshCounter = writable(0);    // 刷新计数器（自增触发 UI 更新）
export const completedCount = derived(...);   // 已完成数（派生）
```

### stores/theme.js — 主题

```js
export const theme = writable('light');       // 'light' | 'dark'
// 自动读写 localStorage，初始化时检测系统偏好
```

### stores/toast.js — 通知

```js
export const toasts = writable([]);           // [{id, message, type, duration}]
export function addToast(message, type, duration=3000);
export function removeToast(id);
// type: 'success' | 'error' | 'warning' | 'info'
```

---

## 7. 前端：Tauri IPC 桥接

所有前后端通信集中在 `src/lib/api.js`，使用 `@tauri-apps/api/core` 的 `invoke` 和 `listen`。

### 调用模式

```js
// invoke：调用 Rust 命令，返回 Promise
export const getSettings = () => invoke('get_settings');
export const installPackage = (name, source, version) =>
  invoke('install_package', { packageName: name, source, version });

// listen：监听 Rust 端 emit 的事件
export const onInstallLog = (callback) => listen('install-log', callback);
// callback 收到 { payload: { line: string } }
```

### 事件列表（Rust → Frontend）

| 事件名 | 触发时机 | payload |
|---|---|---|
| `install-log` | 安装/卸载/升级过程中每行输出 | `{ line: string }` |
| `install-complete` | 安装/卸载/升级完成 | `{ line: string }` |
| `sync-complete` | 缓存同步完成 | `{ line: string }` |

### 前端绑定流程（App.svelte onMount）

```js
// 在 App.svelte 的 onMount 中注册事件监听
onMount(async () => {
  const unlistenLog = await onInstallLog((event) => {
    addLog(event.payload.line);
  });
  const unlistenComplete = await onInstallComplete((event) => {
    isInstalling.set(false);
    addToast(event.payload.line, 'success');
  });
  // 返回清理函数
  return () => { unlistenLog(); unlistenComplete(); };
});
```

---

## 8. 后端：入口与插件注册

### 入口点（main.rs → lib.rs）

```
main.rs
  └── codeprep_lib::run()
        └── lib.rs
              ├── 初始化数据库 (DatabaseService::init_db)
              ├── 创建 AppState（DB + ChocolateyBackend + WinGetBackend）
              ├── 注册 Tauri 插件（shell, dialog, notification, log）
              ├── 注册 28 个 IPC 命令
              ├── Setup Hook：首次启动时导入 packages_index.json
              └── 启动 Tauri 主循环
```

### lib.rs 关键代码

```rust
// src-tauri/src/lib.rs

pub fn run() {
    let app_dir = get_app_dir();  // {data_local_dir}/codeprep
    let pool = init_db(&app_dir).expect("数据库初始化失败");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .manage(AppState::new(DatabaseService::new(pool)))
        .setup(|app| {
            let state = app.state::<AppState>();
            // 首次启动导入包索引（通过 settings 表缓存检查避免重复导入）
            if state.db.get_setting("index_imported")
                .ok().flatten() != Some("true".into())
            {
                let index_json = include_str!("../../presets/packages_index.json");
                let entries: Vec<PackageIndexEntry> = serde_json::from_str(index_json)?;
                let _ = state.db.import_package_index(&entries);
                let _ = state.db.set_setting("index_imported", "true");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_manager_status,
            search_packages,
            get_package_detail,
            install_package,
            uninstall_package,
            upgrade_package,
            get_installed_packages,
            export_installed_list,
            import_installed_list,
            sync_package_cache,
            read_env_vars,
            apply_env_changes,
            get_env_backups,
            get_presets,
            get_preset_detail,
            get_settings,
            update_setting,
            check_chocolatey,
            install_chocolatey,
            configure_mirror,
            import_package_index,
            get_package_index,
            fetch_package_versions,
            set_choco_source,
            get_choco_source,
            get_app_version,
            get_disk_stats,
            open_log_file,
        ])
        .run(tauri::generate_context!())
        .expect("运行 CodePrep 时出错");
}

fn get_app_dir() -> PathBuf {
    let base = dirs_next::data_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("codeprep")
}
// Windows 路径示例: C:\Users\<user>\AppData\Roaming\codeprep
```

### AppState

```rust
// src-tauri/src/services/mod.rs
pub struct AppState {
    pub db: DatabaseService,                   // 数据库服务（r2d2 自身线程安全，无需 Mutex）
    pub chocolatey: Box<dyn PackageManager>,   // Chocolatey 后端
    pub winget: Box<dyn PackageManager>,       // WinGet 后端
}

impl AppState {
    pub fn get_manager(&self, source: &str) -> Result<&dyn PackageManager, String> {
        match source {
            "chocolatey" | "choco" => Ok(&*self.chocolatey),
            "winget" => Ok(&*self.winget),
            _ => Err(format!("未知包管理器: {}", source)),
        }
    }
}
```

---

## 9. 后端：Commands 层（IPC 命令）

所有 `#[tauri::command]` 集中在 `src-tauri/src/commands/mod.rs`（~1219 行）。

### 命令分类

| 分类 | 命令数 | 命令列表 |
|---|---|---|
| 系统状态 | 3 | `get_manager_status`, `check_chocolatey`, `get_app_version` |
| 包搜索/详情 | 4 | `search_packages`, `get_package_detail`, `get_package_index`, `fetch_package_versions` |
| 包安装/卸载/升级 | 3 | `install_package`, `uninstall_package`, `upgrade_package` |
| 已安装管理 | 3 | `get_installed_packages`, `export_installed_list`, `import_installed_list` |
| 缓存同步 | 1 | `sync_package_cache` |
| 预设方案 | 2 | `get_presets`, `get_preset_detail` |
| 环境变量 | 3 | `read_env_vars`, `apply_env_changes`, `get_env_backups` |
| 设置 | 2 | `get_settings`, `update_setting` |
| Chocolatey 安装 | 1 | `install_chocolatey` |
| 镜像源 | 3 | `configure_mirror`, `set_choco_source`, `get_choco_source` |
| 索引导入 | 1 | `import_package_index` |
| 统计 | 1 | `get_disk_stats` |
| 调试 | 1 | `open_log_file` |

### 命令签名示例

```rust
// 搜索包（支持本地/远程、分类、分页）
#[tauri::command]
pub async fn search_packages(
    query: String,
    source: Option<String>,
    category: Option<String>,
    page: Option<u32>,
    page_size: Option<u32>,
    local_only: Option<bool>,
    state: State<'_, AppState>,
) -> Result<SearchResult, String>

// 安装包（流式输出日志）
#[tauri::command]
pub async fn install_package(
    package_name: String,
    source: String,
    version: Option<String>,
    app_handle: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String>
```

### 重要辅助函数

| 函数 | 用途 |
|---|---|
| `choco_exe_exists()` | 快速检查 `choco.exe` 文件是否存在（毫秒级） |
| `read_cache(db)` / `write_cache(db, ...)` | 读写 choco 已安装状态缓存到 DB settings 表 |
| `apply_user_env_changes(changes)` | 直接 winreg 写 HKCU |
| `apply_system_env_changes(changes)` | 通过 gsudo + reg.exe 写 HKLM |
| `run_embedded_script(app_handle, label)` | 通过 gsudo 执行嵌入的 install.ps1 安装 Chocolatey |
| `verify_choco()` | 运行 `choco --version` 验证安装 |
| `open_log_file()` | 用 Notepad 打开 `%TEMP%\codeprep_choco.log` |
| `emit_log(app_handle, line, level)` | 发送日志事件到前端 |

---

## 10. 后端：Services 层（业务逻辑）

### PackageManager Trait

```rust
// src-tauri/src/services/package_manager.rs
pub trait PackageManager: Send + Sync {
    fn name(&self) -> &'static str;                              // "Chocolatey" / "WinGet"
    async fn check_available(&self) -> Result<bool, String>;     // 检查 CLI 是否存在
    async fn get_version(&self) -> Result<String, String>;       // 获取版本号
    async fn search_all(&self) -> Result<Vec<RawPackage>, String>;// 搜索全部
    async fn search(&self, query: &str) -> Result<Vec<RawPackage>, String>;  // 关键词搜索
    async fn list_installed(&self) -> Result<Vec<RawInstalledPackage>, String>;// 列出已安装
    async fn install(&self, name: &str, tx: Sender<String>) -> Result<(), String>;// 安装（流式）
    async fn uninstall(&self, name: &str, tx: Sender<String>) -> Result<(), String>;// 卸载（流式）
    async fn upgrade(&self, name: &str, tx: Sender<String>) -> Result<(), String>;// 升级（流式）
    async fn get_package_info(&self, name: &str) -> Result<PackageInfo, String>;// 包信息
    async fn list_versions(&self, name: &str) -> Result<Vec<String>, String>;// 版本列表
}
```

### ChocolateyBackend (chocolatey.rs)

- 所有命令通过 `choco_utils.rs` 中的 `run_choco` / `run_choco_stream` 执行
- 自动区分需要提权的命令（install/uninstall/upgrade/source）和不需要的命令（list/search/info）
- 提权命令通过 gsudo 执行，非提权命令直接执行

### WinGetBackend (winget.rs)

- 直接使用 `tokio::process::Command` 执行 `winget.exe`
- 安装/卸载/升级使用 `run_winget_stream`（tokio AsyncBufReadExt 逐行读取）
- 搜索使用 `winget search --query <q> --limit 20`
- WinGet 命令不需要提权（因为安装器本身会弹出 UAC）

### choco_utils.rs — gsudo、子进程管理、日志

```
init_gsudo()
  └── 创建 C:\ProgramData\codeprep\bin\
  └── 首次提取 gsudo.exe（从嵌入的二进制）

run_choco(args) → Result<Output, String>
  ├── 判断是否需要 admin（args[0] in [install,uninstall,upgrade,source]）
  ├── 如需 admin → gsudo_choco_cmd() + CREATE_NO_WINDOW
  ├── 否则 → choco_cmd() + CREATE_NO_WINDOW
  └── spawn_blocking + wait_with_output

run_choco_stream(args, tx) → Result<(), String>
  └── 同上，但通过 2 个线程（stdout + stderr）逐行读取 BufReader
  └── 每行通过 mpsc::Sender 发送

ts() → String
  └── 返回本地时间字符串 "YYYY-MM-DD HH:MM:SS"
  └── 通过 Windows epoch 自算（无 chrono 依赖）

append_log(line) → Result<(), String>
  └── 写入 %TEMP%\codeprep_choco.log
  └── 读取现有日志 → 新行前置（最新在最前）→ 全部写回
```

---

## 11. 后端：Models 层（数据类型）

所有共享数据结构定义在 `src-tauri/src/models/mod.rs`。使用 `serde` 实现 JSON 序列化/反序列化。

### 核心类型

| 类型 | 字段 | 用途 |
|---|---|---|
| `Package` | id, name, version, description, tags, category, source, installed, installed_version | 搜索结果项 |
| `PackageDetail` | 继承 Package 所有字段 + install_command | 详情页数据 |
| `SearchResult` | packages: Vec\<Package\>, total, page, page_size | 分页搜索结果 |
| `InstalledPackage` | id, package_name, source, installed_version, install_date | 已安装列表项 |
| `Preset` | id, name, description, icon, target_users, estimated_time_minutes, estimated_disk_gb, packages, post_install_hints | 预设方案 |
| `PresetPackage` | name, source, version, required | 预设中的包定义 |
| `EnvChange` | action (EnvAction), name, value | 环境变量变更请求 |
| `EnvAction` (enum) | Add, Modify, Delete（serde lowercase） | 操作类型 |
| `EnvScope` (enum) | User, System（serde lowercase） | 作用域 |
| `ManagerStatus` | chocolatey, winget, gsudo 各自的状态信息 | 系统状态 |
| `DiskStats` | total_installed, total_disk_usage, categories, partitions, ... | 统计 |
| `SyncResult` | imported, updated, failed, errors | 缓存同步结果 |

### 枚举的 serde 重命名

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EnvAction {
    Add,
    Modify,
    Delete,
}
// JSON 中表示为 "add" / "modify" / "delete"（小写）
```

---

## 12. 数据库设计（8 张表）

数据库文件路径：`{APPDATA}/codeprep/codeprep.db`

### 表结构

#### 1. `packages_cache` — 包索引缓存

```sql
CREATE TABLE IF NOT EXISTS packages_cache (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    version         TEXT NOT NULL,
    description     TEXT DEFAULT '',
    tags            TEXT DEFAULT '',
    category        TEXT DEFAULT '',
    source          TEXT NOT NULL CHECK(source IN ('chocolatey', 'winget')),
    download_count  INTEGER DEFAULT 0,
    icon_url        TEXT DEFAULT '',
    home_url        TEXT DEFAULT '',
    license_info    TEXT DEFAULT '',
    sort_order      INTEGER DEFAULT 0,
    last_updated    TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE INDEX idx_packages_name ON packages_cache(name);
CREATE INDEX idx_packages_source ON packages_cache(source);
CREATE INDEX idx_packages_category ON packages_cache(category);
```

#### 2. `packages_fts` — 全文搜索（FTS5）

```sql
CREATE VIRTUAL TABLE IF NOT EXISTS packages_fts USING fts5(
    name, description, tags,
    content=packages_cache,
    content_rowid=rowid
);
-- 3 个触发器保持 FTS 与 packages_cache 同步（INSERT/DELETE/UPDATE）
```

#### 3. `installed_packages` — 已安装记录

```sql
CREATE TABLE IF NOT EXISTS installed_packages (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    package_name      TEXT NOT NULL,
    source            TEXT NOT NULL CHECK(source IN ('chocolatey', 'winget')),
    installed_version TEXT NOT NULL,
    install_date      TEXT NOT NULL DEFAULT (datetime('now')),
    install_path      TEXT DEFAULT '',
    disk_usage_bytes  INTEGER DEFAULT 0,
    last_updated      TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE(package_name, source)
);
```

#### 4. `install_history` — 安装历史

```sql
CREATE TABLE IF NOT EXISTS install_history (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    package_name TEXT NOT NULL,
    action       TEXT NOT NULL CHECK(action IN ('install', 'uninstall', 'update', 'upgrade')),
    version      TEXT NOT NULL,
    source       TEXT NOT NULL DEFAULT 'chocolatey',
    timestamp    TEXT NOT NULL DEFAULT (datetime('now')),
    success      INTEGER NOT NULL DEFAULT 1,
    log_output   TEXT DEFAULT ''
);
```

#### 5. `disk_snapshot` — 磁盘快照

```sql
CREATE TABLE IF NOT EXISTS disk_snapshot (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    path         TEXT NOT NULL UNIQUE,
    total_bytes  INTEGER NOT NULL,
    scan_time    TEXT NOT NULL DEFAULT (datetime('now'))
);
```

#### 6. `settings` — 键值设置

```sql
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
-- 已知 key: setup_done, choco_installed, choco_version, mirror_mode, mirror_url, index_imported
```

#### 7. `package_versions` — 缓存版本列表

```sql
CREATE TABLE IF NOT EXISTS package_versions (
    package_name TEXT NOT NULL,
    source       TEXT NOT NULL CHECK(source IN ('chocolatey', 'winget')),
    version      TEXT NOT NULL,
    UNIQUE(package_name, source, version)
);
CREATE INDEX idx_pkg_versions ON package_versions(package_name, source);
```

#### 8. `env_backups` — 环境变量备份

```sql
CREATE TABLE IF NOT EXISTS env_backups (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    scope       TEXT NOT NULL CHECK(scope IN ('user', 'system')),
    description TEXT DEFAULT '',
    data        TEXT NOT NULL
);
```

### 数据库连接管理

```rust
pub type DbPool = Pool<SqliteConnectionManager>;

// 初始化连接池（最大 4 连接）
let pool = Pool::builder()
    .max_size(4)
    .build(manager)
    .map_err(|e| format!("创建连接池失败: {}", e))?;

// DatabaseService 封装
pub struct DatabaseService {
    pool: DbPool,
}

impl DatabaseService {
    pub fn get_conn(&self) -> DbConn {
        self.pool.get().expect("获取数据库连接失败")
    }
}
```

---

## 13. 包管理器集成

### 双管理器架构

| 属性 | Chocolatey | WinGet |
|---|---|---|
| 地位 | **主**包管理器 | 辅助包管理器 |
| CLI | `choco.exe` | `winget.exe` |
| 包数量 | ~374 个精选（索引库） | 部分不在 choco 上的包 |
| 提权 | install/uninstall/upgrade/source 需 admin（gsudo） | 无需提权（安装器自弹 UAC） |
| 搜索 | `choco search <q> --limit-output --page-size 50` | `winget search --query <q> --limit=20` |
| 安装 | `choco install <pkg> -y` | `winget install --id <pkg> --silent` |
| 卸载 | `choco uninstall <pkg> -y` | `winget uninstall --id <pkg> --silent` |
| 版本列表 | `choco search <pkg> --limit-output --exact` | `winget show --id <pkg> --versions` |
| 高级操作 | 源配置、镜像、缓存 | 有限 |

### 包来源选择逻辑

在 `packages_index.json` 中每个包指定 `source: "chocolatey"` 或 `source: "winget"`。选择原则：

- **首选 Chocolatey**：如果包在 Chocolatey 上有且稳定，使用 Chocolatey
- **仅 WinGet**：以下 13 个包只在 WinGet 上（已通过 `choco find` 逐一验证）
  - `cursor`, `crossplane`, `aider`, `continue`, `amazon-q`, `copilot`, `epic-games`
  - `microsoft-windows-terminal`, `excalidraw`, `wsl2`, `usbipd`, `devcom`, `railway-cli`

### 安装数据流

```
install_package 命令
  → AppState.get_manager(source) → ChocolateyBackend / WinGetBackend
  → backend.install(name, log_tx) 
    → run_choco_stream / run_winget_stream
      → 逐行读取 stdout/stderr
      → mpsc channel → emit("install-log")
  → 更新 installed_packages 表
  → 更新 install_history 表
  → emit("install-complete")
```

---

## 14. 搜索机制

### AND-of-ORs 算法

```
搜索 "python dev"：
  token1 = "python", token2 = "dev"
  → SELECT ... WHERE (name LIKE '%python%' OR description LIKE '%python%' OR tags LIKE '%python%')
    AND (name LIKE '%dev%' OR description LIKE '%dev%' OR tags LIKE '%dev%')
```

### 短 Token 优化

对于 `len(token) ≤ 3` 的查询词，使用前缀匹配而非包含匹配，避免过宽匹配：

```rust
if token.len() <= 3 {
    format!("{col} LIKE '{}%'", escaped)  // 前缀：匹配 "py" 开头的
} else {
    format!("{col} LIKE '%{}%'", escaped) // 包含：匹配任何包含 "python" 的
}
```

### SQL 级相关性排序

排序在 SQL 层完成（分页前），确保最相关结果出现在第 1 页：

```sql
ORDER BY
  CASE WHEN LOWER(pc.name) = 'token'      THEN 0   -- 精确匹配
       WHEN LOWER(pc.name) LIKE 'token%'  THEN 1   -- 前缀匹配
       WHEN LOWER(pc.name) LIKE '%token%' THEN 2   -- 包含匹配
       ELSE 3 END,                                  -- 仅 tags/desc
  pc.name
```

该 ORDER BY 同时应用于 AND 路径和 OR fallback 路径，确保一致的相关性排序。

### 两步搜索（前端）

1. **本地搜索**（即时）：调用 `searchPackagesLocal(pageSize=60)` → SQL 相关性排序 → 立即显示
2. **远程合并**（后台）：调用 `searchPackages(pageSize=60, local_only=false)` → 本地结果 + choco/winget 远程结果合并
   - `remote_limit = 15.saturating_sub(local_total)` — 本地结果≥15 时不追加远程
3. **分类切换**：`selectCategory()` 清空 `searchQuery`，返回预置浏览模式

---

## 15. 安装与卸载流程

### 实时日志流

```
Rust 端：
  install_package 命令
  → 创建 mpsc::channel
  → spawn_blocking {
      BufReader 逐行读 stdout → tx.send(line)
      BufReader 逐行读 stderr → tx.send("ERROR: " + line)
    }
  → rx 收到每行 → app_handle.emit("install-log", { line })
  → 完成后 → app_handle.emit("install-complete", { line })

前端端：
  App.svelte onInstallLog → addLog(line) → installLog store
  LogPanel.svelte $effect → 自动滚动到底部
  安装中显示脉冲进度条（CSS 动画）
```

### Chocolatey 流式安装（choco_utils.rs）

```rust
pub async fn run_choco_stream(args: &[&str], log_tx: Sender<String>) -> Result<(), String> {
    let admin = needs_admin(args.first());
    if admin { init_gsudo(); }

    tokio::task::spawn_blocking(move || {
        let mut cmd = if admin { gsudo_choco_cmd() } else { choco_cmd() };
        cmd.args(&args_owned);
        let mut child = cmd.spawn()?;
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();

        // 2 个线程分别读取 stdout 和 stderr
        let stdout_handle = std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                let _ = log_tx.blocking_send(line);
            }
        });
        let stderr_handle = std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines() {
                let _ = tx_err.blocking_send(format!("ERROR: {}", line));
            }
        });
        stdout_handle.join();
        stderr_handle.join();
        // ...
    })
}
```

### WinGet 流式安装（winget.rs）

使用 tokio 的 `AsyncBufReadExt` 实现异步逐行读取：

```rust
async fn run_winget_stream(args: &[&str], log_tx: Sender<String>) -> Result<(), String> {
    let mut child = tokio::process::Command::new("winget")
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().unwrap();
    let reader = BufReader::new(stdout);
    let mut lines = reader.lines();

    // 使用 tokio::select! 同时读取 stdout 和等待进程退出
    loop {
        tokio::select! {
            line = lines.next_line() => {
                match line {
                    Ok(Some(l)) => { let _ = log_tx.send(l).await; }
                    Ok(None) => break,
                    Err(_) => break,
                }
            }
        }
    }
}
```

### PackageDetail 组件的本地安装状态

`PackageDetail.svelte` 使用局部 `installing` state（不是全局 `$isInstalling`），使每个包的按钮文字独立显示「安装中...」：

```js
let installing = $state(false);  // 局部状态

async function handleInstall() {
    installing = true;
    try {
        await installPackage(pkg.name, pkg.source);
        addToast('安装成功', 'success');
    } catch (e) {
        addToast(`安装失败: ${e}`, 'error');
    } finally {
        installing = false;
    }
}
```

### App.svelte 全局安装处理

```js
async function handleInstall(pkg) {
  isInstalling.set(true);
  showLog = true;
  addLog(`开始安装 ${pkg.name}...`);
  try {
    await installPackage(pkg.name, pkg.source, pkg.version);
    searchResults.update(list => list.map(p =>
      p.name === pkg.name && p.source === pkg.source
        ? { ...p, installed: true, installed_version: p.version }
        : p
    ));
    refreshCounter.update(n => n + 1);
    addToast(`${pkg.name} 安装成功`, 'success');
  } catch (e) {
    addToast(`安装失败: ${e}`, 'error');
  } finally {
    isInstalling.set(false);
  }
}
```

---

## 16. gsudo 提权机制

### 为什么需要 gsudo

Chocolatey 的 `install`、`uninstall`、`upgrade`、`source` 命令需要管理员权限。WinGet 不需要（安装器自己弹 UAC）。直接以非管理员身份运行会失败。

### gsudo 生命周期

```
应用启动 → 首次需要提权时：
  init_gsudo()
    → 创建 C:\ProgramData\codeprep\bin\ 目录
    → 释放嵌入的 gsudo.exe（约 300KB）
    → 用 OnceLock 确保只初始化一次

每次提权命令：
  gsudo_choco_cmd()
    → Command::new("C:\ProgramData\codeprep\bin\gsudo.exe")
    → args: [choco.exe, install, git, -y]
    → creation_flags(CREATE_NO_WINDOW)  // 不显示黑窗口
    → 弹出 Windows UAC 对话框
```

### gsudo_choco_cmd 实现

```rust
fn gsudo_choco_cmd() -> std::process::Command {
    // 定位 choco.exe
    let base = env::var("ChocolateyInstall")
        .unwrap_or_else(|_| r"C:\ProgramData\chocolatey".to_string());
    let exe = format!(r"{}\bin\choco.exe", base);

    let mut cmd = std::process::Command::new(GSUDO_PATH);  // gsudo.exe
    cmd.arg(&exe);  // gsudo choco.exe ...
    cmd.stdin(Stdio::piped());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());
    cmd.creation_flags(CREATE_NO_WINDOW);  // 0x08000000
    cmd
}
```

### CREATE_NO_WINDOW

`0x08000000` 标志防止 gsudo 启动时闪现控制台窗口。UAC 对话框（Windows 系统安全提示）仍然会出现，但不会有额外的黑框。

### 系统环境变量提权

当编辑**系统环境变量**（HKLM）时，当前进程没有写入权限。`apply_system_env_changes` 通过临时 .bat 文件 + gsudo 执行 `reg.exe`：

```rust
async fn apply_system_env_changes(changes: &[EnvChange]) -> Result<(), String> {
    let temp_dir = std::env::temp_dir().join("codeprep_env");
    std::fs::create_dir_all(&temp_dir).map_err(|e| ...)?;
    let bat_path = temp_dir.join("setenv.bat");

    let mut bat_content = String::new();
    for change in changes {
        match change.action {
            EnvAction::Add | EnvAction::Modify => {
                // 使用 "" 转义引号（cmd.exe 约定）
                let val = change.value.replace("\"", "\"\"");
                bat_content.push_str(&format!(
                    "reg add \"HKLM\\...\\Environment\" /v \"{}\" /d \"{}\" /f\n",
                    change.name, val
                ));
            }
            EnvAction::Delete => {
                bat_content.push_str(&format!(
                    "reg delete \"HKLM\\...\\Environment\" /v \"{}\" /f\n",
                    change.name
                ));
            }
        }
    }
    std::fs::write(&bat_path, bat_content).map_err(|e| ...)?;

    // gsudo cmd /c <bat_path>
    let mut cmd = std::process::Command::new(gsudo);
    cmd.arg("cmd").arg("/c").arg(bat_path.to_str().unwrap());
    cmd.creation_flags(CREATE_NO_WINDOW);
    // 执行后清理临时文件
    let _ = std::fs::remove_dir_all(&temp_dir);
    // ...
}
```

---

## 17. 环境变量编辑器

### 页面（EnvEditor.svelte）

| 功能 | 实现 |
|---|---|
| 切换作用域 | 系统变量（HKLM）/ 用户变量（HKCU）标签切换 |
| 读取 | `readEnvVars(scope)` → winreg 遍历注册表 |
| 编辑 | 弹窗编辑值（分号分隔的多行） |
| 新增 | 弹窗输入变量名 + 变量值，`action: 'add'` |
| 删除 | 确认后删除整个变量，`action: 'delete'` |

### Rust 端实现

```rust
#[tauri::command]
pub async fn read_env_vars(scope: EnvScope) -> Result<Vec<EnvVar>, String> {
    let key = match scope {
        EnvScope::User => hkcu.open_subkey_with_flags("Environment", KEY_READ),
        EnvScope::System => hklm.open_subkey_with_flags(
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment", KEY_READ
        ),
    };
    // 枚举所有值 → 过滤掉非字符串/系统内部值 → 返回 Vec<EnvVar>
}

#[tauri::command]
pub async fn apply_env_changes(changes: Vec<EnvChange>, scope: EnvScope) -> Result<(), String> {
    match scope {
        EnvScope::User => apply_user_env_changes(&changes),    // 直接 winreg
        EnvScope::System => apply_system_env_changes(&changes).await, // gsudo reg.exe
    }
    // 广播 WM_SETTINGCHANGE 通知系统刷新环境变量
}
```

### 广播环境变更

```rust
// 修改完成后通知 Windows 系统重新加载环境变量
unsafe {
    let env: Vec<u16> = "Environment\0".encode_utf16().collect();
    SendMessageTimeoutW(
        HWND_BROADCAST, WM_SETTINGCHANGE,
        0, env.as_ptr() as isize,
        SMTO_ABORTIFHUNG, 5000, null_mut(),
    );
}
```

---

## 18. 预设系统

### 预设生命周期

```
创作期：
  开发者编写 JSON（presets/{id}.json）→ 放在 presets/ 目录

编译期：
  Rust 编译器通过 include_str!() 嵌入 JSON 到二进制

运行期：
  前端请求 → get_preset_detail(preset_id) → Rust 反序列化 JSON → 返回 Preset 对象
  → 前端 PresetDetail.svelte 渲染包列表
  → 用户勾选 → 逐包调用 install_package
```

### JSON 结构

```json
{
  "id": "frontend-dev",
  "name": "🌐 前端开发套装",
  "description": "Node.js + Git + VS Code + Chrome + Postman，适合前端开发者",
  "icon": "🌐",
  "target_users": "前端开发者",
  "estimated_time_minutes": 20,
  "estimated_disk_gb": 3,
  "packages": [
    { "name": "nodejs", "source": "chocolatey", "version": "latest", "required": false },
    { "name": "git", "source": "chocolatey", "version": "latest", "required": false }
  ],
  "post_install_hints": [
    "运行 'node --version && npm --version' 验证 Node.js 安装"
  ]
}
```

### Rust 侧解析

```rust
#[tauri::command]
pub async fn get_preset_detail(preset_id: String) -> Result<Preset, String> {
    let content = match preset_id.as_str() {
        "lightweight" => include_str!("../../../presets/lightweight.json"),
        "frontend-dev" => include_str!("../../../presets/frontend-dev.json"),
        "deep-learning" => include_str!("../../../presets/deep-learning.json"),
        "python-beginner" => include_str!("../../../presets/python-beginner.json"),
        _ => return Err(format!("预设方案 '{}' 不存在", preset_id)),
    };
    serde_json::from_str(content).map_err(|e| format!("解析预设文件失败: {}", e))
}
```

> 注意：新增预设需要在 `get_preset_detail` 和 `get_presets` 的 match 中添加新分支，并重新编译。

### PresetDetail 批量安装逻辑（含进度 + 汇总）

```js
let installProgress = $state({ current: 0, total: 0, name: '' });
let installResults = $state({ success: 0, failed: 0, errors: [] });

async function startInstall(all) {
  const target = all
    ? preset.packages.filter(p => !isInstalledPkg(p))
    : preset.packages.filter(p => checked.has(key) && !isInstalledPkg(p));

  installing = true;
  installProgress = { current: 0, total: target.length, name: '' };
  installResults = { success: 0, failed: 0, errors: [] };

  for (const pkg of target) {
    installProgress = { current: installProgress.current + 1,
      total: target.length, name: pkg.name };
    try {
      await onInstall({ name: pkg.name, source: pkg.source, version: ... });
      installResults.success++;
    } catch (e) {
      installResults.failed++;
      installResults.errors.push(`${pkg.name}: ${e}`);
    }
  }

  // 汇总 Toast
  let msg = `安装完成：${installResults.success} 成功`;
  if (installResults.failed > 0) msg += `，${installResults.failed} 失败`;
  addToast(msg, installResults.failed > 0 ? 'warning' : 'success');
  installing = false;
}
```

模板中同步显示 `installProgress`（当前/总数 + 包名），完成后展示 `post_install_hints`。

---

## 19. 镜像源配置

### 命令流程

```rust
// 设置镜像源
#[tauri::command]
pub async fn set_choco_source(mode: String, mirror_url: Option<String>, state: State<'_, AppState>) {
    // mode: "official" | "custom"
    // 如果 mode == "custom"，mirror_url 为镜像地址

    // 检查当前源是否已是指定值，避免重复切换（先读 DB 缓存）
    if let Some(current) = read_choco_cache(db) {
        if current == (mode, &mirror_url) {
            return Ok(());  // 早返回，避免执行 choco source 命令
        }
    }

    // 通过 gsudo 执行 choco source 命令
    // 官方源：choco source disable --name="custom"; choco source enable --name=" chocolatey.lic"
    // 自定义源：choco source add --name="custom" --source=<url> --priority=1
    // 写入 DB 缓存
}
```

### 镜像源选择

| 选项 | 命令 |
|---|---|
| 官方源（默认） | 启用 `chocolatey.lic`，禁用自定义源 |
| 自定义源 | `choco source add --name="custom" --source=<url> --priority=1` |

---

## 20. 资源嵌入

| 资源 | 路径 | 嵌入方式 | 运行时路径 |
|---|---|---|---|
| gsudo.exe | `resources/gsudo.exe` | `include_bytes!` | `C:\ProgramData\codeprep\bin\gsudo.exe` |
| install.ps1 | `resources/install.ps1` | `include_str!` | 直接执行（脚本内容） |
| 预设 JSON | `presets/*.json` | `include_str!` | 无（反序列化为结构体） |
| packages_index.json | `presets/packages_index.json` | `include_str!` | 首次启动导入 DB |

### gsudo 嵌入详情

```rust
// choco_utils.rs
const GSUDO_EXE: &[u8] = include_bytes!("../../resources/gsudo.exe");
const GSUDO_PATH: &str = r"C:\ProgramData\codeprep\bin\gsudo.exe";

static GSUDO_EXTRACTED: OnceLock<()> = OnceLock::new();

pub fn init_gsudo() {
    GSUDO_EXTRACTED.get_or_init(|| {
        let _ = std::fs::create_dir_all(r"C:\ProgramData\codeprep\bin");
        if !std::path::Path::new(GSUDO_PATH).exists() {
            let _ = std::fs::write(GSUDO_PATH, GSUDO_EXE);
        }
    });
}
```

---

## 21. 完整功能清单

### 核心功能

| # | 功能 | 页面/命令 | 说明 |
|---|---|---|---|
| 1 | 包搜索 | Sidebar / Discover | 本地 FTS5 + 远程 choco/winget 合并 |
| 2 | 包详情 | PackageDetail | 描述、版本选择、安装/卸载 |
| 3 | 包安装 | PackageDetail / PresetDetail / Discover | 实时日志流 + 进度条 |
| 4 | 包卸载 | PackageDetail | 确认后卸载 |
| 5 | 包升级 | Installed | 升级到最新版 |
| 6 | 预设批量安装 | PresetDetail | 按包列表依次安装 |
| 7 | Chocolatey 安装引导 | SetupWizard | 首次运行向导 |
| 8 | 镜像源配置 | SetupWizard / Settings | 官方/自定义源切换 |
| 9 | 环境变量编辑 | EnvEditor | 用户/系统变量 CRUD |
| 10 | 缓存同步 | Settings | 手动刷新包索引 |
| 11 | 已安装管理 | Installed | 查看/导出/导入已安装列表 |
| 12 | 统计看板 | Statistics | 磁盘使用/分类/趋势图表 |
| 13 | 亮暗主题切换 | Sidebar | 自动识别 + 手动切换 |
| 14 | 调试日志查看 | StatusBar | 📋 日志按钮，notepad 打开 %TEMP%\codeprep_choco.log |

### 基础设施

| # | 功能 | 组件 | 说明 |
|---|---|---|---|
| 15 | 首次引导 | SetupWizard | 检测 choco → 安装 → 配源 |
| 16 | 安装日志 | LogPanel | 实时面板，可清空/关闭 |
| 17 | Toast 通知 | Toast | 成功/失败/警告提示 |
| 18 | 状态栏 | StatusBar | 底部系统状态 + 📋 日志 + 🔄 同步 |
| 19 | 侧边导航 | Sidebar | 6 个菜单项 + 搜索 |
| 20 | 彩色包头像 | PackageCard | 名称首字母 + HSL 哈希色 |
| 21 | 分页 | Discover | 搜索结果分页（prev/next, pageSize=60） |

---

## 22. 开发指南

### 环境要求

| 工具 | 版本 | 获取方式 |
|---|---|---|
| Rust | 1.95+ | `rustup install stable` |
| Node.js | 24.16+ | 官网或 nvm |
| MinGW-w64 | GCC 16.1.0 | w64devkit（用于 x86_64-pc-windows-gnu 目标） |
| Tauri CLI | ^2.11 | `cargo install tauri-cli` 或 `npm create tauri-app` |

### 构建命令

```bash
# 开发模式（热更新）
npm run tauri dev

# 生产构建（打包为安装程序）
npm run tauri build
# 输出：src-tauri/target/release/bundle/msi/ 和 nsis/
```

### 常用单步命令

```bash
# 前端独立预览
npm run dev          # Vite 开发服务器 (http://localhost:1420)

# Rust 编译检查
cd src-tauri && cargo check

# 前端构建检查
npm run build        # 输出到 dist/

# 运行调试（需要安装 Tauri CLI）
npx tauri dev
```

### 调试技巧

- **Rust 端日志**：使用 `log::info!()` / `log::error!()`，在 `tauri.conf.json` 中配置日志级别
- **前端调试**：Tauri 窗口支持 DevTools（右键 → 检查）
- **数据库查看**：`sqlite3 "%APPDATA%\codeprep\codeprep.db"`
- **Chocolatey 日志**：`C:\ProgramData\chocolatey\logs\chocolatey.log`
- **CodePrep 日志**：`%TEMP%\codeprep_choco.log`（`YYYY-MM-DD HH:MM:SS` 本地时间，最新在最前）

---

## 23. 维护指南

### 新增包索引

编辑 `presets/packages_index.json`：

```json
{
  "name": "包名",
  "source": "chocolatey",           // 或 "winget"
  "description": "描述文字",
  "category": "分类名称",           // 如 "编辑器/IDE", "编程语言/工具"
  "tags": "标签1,标签2,标签3"       // 逗号分隔，用于搜索匹配
}
```

- 按推荐度排序（最推荐的在文件顶部，`sort_order` 由 JSON 位置自动分配）
- 分类保持已有的命名风格，不要随意新建近似分类
- 新增后重新编译（`npx tauri build` 或 `cargo check` 触发 DB 导入）

### 新增预设方案

**步骤 1：** 在 `presets/` 目录下创建 JSON 文件，如 `my-preset.json`

**步骤 2：** 在 `src-tauri/src/commands/mod.rs` 的两个函数中添加新分支：

```rust
// get_presets() — 在数组末尾添加
"my-preset" => presets.push(serde_json::from_str(
    include_str!("../../../presets/my-preset.json")
)?),

// get_preset_detail() — 在 match 中添加
"my-preset" => include_str!("../../../presets/my-preset.json"),
```

**步骤 3：** 重新编译

### 更新 gsudo

替换 `src-tauri/resources/gsudo.exe` 为新版本二进制，重新编译即可。

### 更新 install.ps1

替换 `src-tauri/resources/install.ps1` 为 Chocolatey 官方最新安装脚本。

### 恢复初始测试状态

在已安装 Chocolatey 的环境下恢复到首次使用状态：

```powershell
# 1. 关闭 CodePrep
Stop-Process -Name codeprep -Force

# 2. 删除数据库（重置 index_imported、setup_done 和缓存）
Remove-Item "$env:APPDATA\codeprep\codeprep.db" -Force

# 3. 删除 Chocolatey（弹 UAC 确认）
Start-Process powershell -Verb RunAs -ArgumentList '-NoProfile -Command
  "Remove-Item ''C:\ProgramData\chocolatey'' -Recurse -Force; Start-Sleep 2"'

# 4. 删除 gsudo
Remove-Item "C:\ProgramData\codeprep" -Recurse -Force

# 5. 重启 CodePrep → 出现 SetupWizard
```

### 常见问题排查

| 问题 | 可能原因 | 解决 |
|---|---|---|
| 安装失败：拒绝访问 | 未以管理员运行 | 确认 gsudo 正常弹出 UAC |
| 搜索无结果 | FTS5 索引为空 | 进设置 → 同步缓存 |
| 系统变量编辑失败 | 当前无提权权限 | 使用 gsudo reg.exe 方案（已自动处理） |
| 预设点「查看详情」跳回首页 | `preset-detail` 路由未注册 | 检查 App.svelte 路由分支 |
| gsudo UAC 弹窗闪烁 | 无 | 这是正常的 Windows 安全提示 |
| `localhost` 拒绝连接 | 直接运行了 `cargo build` | 应使用 `npx tauri dev` 或 `npx tauri build` |
| 前端修改不生效 | 未启动 Vite 开发服务器 | `npm run tauri dev` 或 `npm run dev` |
| 数据库损坏 | 意外断电/崩溃 | 删除 `%APPDATA%\codeprep\codeprep.db` 重建 |

### 代码规范

- **Rust**：使用 `rustfmt` 格式化，遵循 Tauri 官方模式
- **Svelte**: 使用 Svelte 5 的 `$state` / `$props` / `$effect`（非 Svelte 4 的 `let:` / `export let`）
- **CSS**: 使用 CSS 变量（`var(--accent)` 等），支持亮暗主题
- **注释**: 不添加注释（除非必要），用代码自解释
- **IPC 命名**: Rust 命令用小写蛇形（`search_packages`），JS 桥接用 camelCase（`searchPackages`）

### 构建输出

```
npx tauri build 产出：
  src-tauri/target/release/codeprep.exe          # 主程序
  src-tauri/target/release/bundle/msi/           # MSI 安装包
  src-tauri/target/release/bundle/nsis/          # NSIS 安装包

前端产物：
  dist/                                          # Vite 构建输出
  dist/index.html
  dist/assets/index-{hash}.css
  dist/assets/index-{hash}.js
```

> **开发注意**：修改 Rust 代码后需要重新编译（`cargo check` 仅检查，需 `cargo build` 或 `npx tauri dev` 生效）。修改前端代码后 Vite 热更新自动生效。
