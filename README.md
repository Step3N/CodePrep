# CodePrep 🛠️

> 换新电脑？重装系统？5 分钟恢复你的完整开发环境。

[![MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust 1.95+](https://img.shields.io/badge/Rust-1.95%2B-orange)]()
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen)]()

📦 安装包仅 **5MB** | 单文件 **19MB**  
⚡ 一杯咖啡的时间，装完所有开发工具  
🎯 预设 Python / 前端 / 深度学习等完整环境  
🔐 开箱即用，无额外依赖  
⚡ 新电脑 → 开工 Coding，最快 3 分钟

---

## 你还在手动装开发环境吗？

新电脑到手，装 Node.js、Python、Git、VS Code、Docker……  
一个接一个下载安装包，配环境变量，半天就过去了。  
更崩溃的是，重装系统后，一切重来。

**CodePrep 让这件事变成 5 分钟的事。**

- 预设方案，一键批量安装全套工具
- 环境变量自动配置，不用手动改
- 所有操作都在图形界面完成，不用记命令

---

## 效果预览

![一键安装](docs/screenshots/preset_detail.png)

![搜索与发现](docs/screenshots/discover.png)

![预设批量安装](docs/screenshots/preset.png)

---

## 为什么选 CodePrep？

| 痛点 | CodePrep 解法 |
|------|---------------|
| 换电脑/重装系统后重新配环境 | 预设方案一键恢复，告别重复劳动 |
| 开发工具分散，安装步骤繁琐 | 300+ 工具统一搜索、安装、升级 |
| 配环境变量总出错 | 图形化配置，系统/用户变量一目了然 |
| 需要先装 Chocolatey/winget 等前置依赖 | 5MB 单文件，内嵌提权，零前置安装 |

### 🆚 手动安装 vs CodePrep

|  | 手动安装 | CodePrep |
|--|---------|----------|
| Node.js + Python + Git + VS Code | 至少 20 分钟 | ☕ 3-5 分钟 |
| 环境变量配置 | 手动查找、输入、易出错 | 🎯 自动完成 |
| 重装系统后恢复 | 从头再来一遍 | 📦 一键恢复 |
| 前置依赖 | 多个安装包、管理员权限 | 0 |

### ✨ 亮点功能

- 🔍 **图形化包管理** — 搜索、安装、卸载、升级，所见即所得
- 📦 **智能预设** — Python 全栈？前端大礼包？CUDA 深度学习？选方案，点安装
- ⚙️ **环境变量编辑器** — 告别 Path 里找不到、改错的痛苦
- 🎨 **亮暗主题** — 照顾你的眼睛
- ☕ **用完即走** — 不驻留后台，不占资源

---

## 快速开始

1. 从 [Releases](https://github.com/step3n/CodePrep/releases) 下载 `CodePrep_Setup.exe`
2. 双击安装（Chocolatey 会在首次使用时自动配置）
3. 选择一个预设方案，或搜索你需要的工具，开始安装

> 📌 无需提前安装任何东西 — gsudo 提权工具已内嵌。

> ⭐ 如果这个工具帮你省了时间，请给个 Star 支持一下！

---

## 从源码构建

### 环境要求

- Rust 1.95+
- Node.js 24.16+
- Tauri CLI 2.x

```bash
# 克隆并构建
git clone https://github.com/step3n/CodePrep.git
cd CodePrep
npm install
cargo tauri build
```

---

## 技术栈

| 前端 | 后端 | 包管理 | 提权 |
|------|------|--------|------|
| Svelte 5 | Rust / Tauri 2 | Chocolatey + winget | gsudo（内嵌） |
| Vite 6 | SQLite (rusqlite) | — | — |

## 许可证

MIT © [step3n](https://github.com/step3n)
