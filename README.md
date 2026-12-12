<div align="center">

<img src="src-tauri/icons/icon.png" width="80" alt="Infinex Icon" />

# Infinex

**Windows 10 / 11 贴边流体玻璃工作台与效率中枢**  
集 **任务栏窗口接管**、**贴边三形态停靠**、**剪贴板历史**、**快捷动作与开发微工具箱**、**应用音频 / 媒体控制** 以及 **零 SDK WebGL2 Live2D 桌宠** 于一体。

<p>
  <img src="https://img.shields.io/badge/Version-v0.1.0-2563EB?style=flat-square" alt="Version v0.1.0" />
  <img src="https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011%20x64-18181B?style=flat-square" alt="Windows 10 / 11 x64" />
  <img src="https://img.shields.io/badge/Stack-Tauri%20v2%20%2B%20Rust%20%2B%20Win32-0EA5E9?style=flat-square" alt="Tech Stack" />
  <img src="https://img.shields.io/badge/Live2D-Zero--SDK%20WebGL2-8B5CF6?style=flat-square" alt="Zero-SDK WebGL2 Live2D" />
  <img src="https://img.shields.io/badge/License-MIT-10B981?style=flat-square" alt="MIT License" />
</p>

<p>
  <a href="#快速开始">快速开始</a> ·
  <a href="#核心特性">核心特性</a> ·
  <a href="#工作台模块一览">工作台模块</a> ·
  <a href="#外置-live2d-热加载指南">Live2D 指南</a> ·
  <a href="#目录结构">目录结构</a> ·
  <a href="#从源码构建与发布">构建与发布</a> ·
  <a href="#开源许可">开源许可</a>
</p>

</div>

---

## 快速开始

### 1. 下载与安装
- 前往 **[GitHub Releases](https://github.com/demowriter/infinex/releases)** 下载最新 Windows x64 安装包：
  - **`Infinex_<version>_x64-setup.exe`**：NSIS 安装程序（推荐日常安装）。
  - **`Infinex_<version>_x64_en-US.msi`**：MSI 安装程序。
- 或按[从源码构建与发布](#从源码构建与发布)本地编译 `infinex.exe`。

> [!NOTE]
> 安装包暂未进行商业代码签名，首次运行时 Windows SmartScreen 可能提示“未知发布者”，点击 **「更多信息 → 仍要运行」** 即可。若系统缺少 Microsoft Edge WebView2 Runtime，安装程序会自动引导安装。

### 2. 三种贴边形态与日常操作
- **贴边细胶囊**：静默贴附于屏幕左 / 右边缘，悬停或点击即可展开工作台，支持上下拖拽与跨显示器停靠记忆。
- **极简纯图标条**：侧边常驻已收纳窗口与应用图标（支持拖动边缘在 1 / 2 / 3 列间切换与高度调节），可配置底部快捷按钮。
- **完整展开工作台**：按 `Ctrl + 1` ~ `Ctrl + 7` 瞬切 7 大效率模块，按 `Esc` 一键收起；顶栏支持**钉住面板**、**左右边缘切换**、**明暗双主题**、**标准磨砂 / Windows 11 液态玻璃材质**及自定义主题色 / AI 专属主题皮肤。
- 支持**单实例唤醒**与开机自启设置，再次启动程序会自动唤回当前停靠实例。

---

## 核心特性

* **原生窗口拾取与任务栏接管：** 点选或批量拾取任意桌面窗口，通过 Win32 `ITaskbarList` 将其从系统原生任务栏隐藏并统一收纳至 Infinex；支持多开窗口独立浮窗预览、快速切换、置顶、最小化、关闭，以及按工作区分组保存 / 一键恢复窗口位置与尺寸布局。
* **多屏贴边停靠与玻璃材质：** 提供贴边细胶囊、极简纯图标条、展开工作台三种停靠形态；基于 Win32 DWM 实时驱动标准磨砂与液态玻璃效果，可自由调节透明度、明暗模式、主题强调色及内置 AI 专属主题集合。
* **剪贴板历史与常用片段：** 实时监听本地文本与图片剪贴板历史，支持缩略图预览、关键词搜索筛选、一键收藏常用片段与快捷回填。
* **快捷入口与服务状态看板：** 支持添加网页、本地目录、可执行程序与 PowerShell 脚本卡片及单行多按钮工具组；支持配置 `status_url` 实时探测本地服务运行状态，实现单按钮切换 `▶ 启动 / ■ 停止`。
* **开发者微工具箱与局域网桥接：** 内置 JSON 格式化 / 压缩 / 转义、时间戳转换、Base64 / URL 编解码、UUID / 强密码生成、二维码生成与识别（`rqrr`），以及免装客户端的局域网互传桥接服务。
* **系统媒体控制与分应用音量调节：** 基于 Windows Audio Session 与 Global System Media Transport Controls，实时调节单个应用音量 / 静音并控制正在播放的媒体切歌与暂停。
* **便签与轻量待办：** 随时记录碎片灵感与日常待办，本地持久化即时保存。
* **桌面萌物与零 SDK WebGL2 Live2D 立绘：**
  - 内置交互式桌宠页面与一键脱离为独立透明置顶桌面窗口。
  - 内置纯前端零 SDK WebGL2 Live2D 引擎，支持 2.5D 肢体动作（挥手、欢呼、走路、跑步、点头、摇头、歪头、害羞）、鼠标视线跟随、物理晃动、脱离桌面展示与离页自动释放 GPU 资源。
  - **100% 外部热加载架构**：程序本体不打包角色资源，所有角色包均从本机目录热读取，修改后点击 `↻` 即时生效。

---

## 工作台模块一览

| 模块 | 快捷键 | 核心功能 | 亮点能力 |
| :--- | :---: | :--- | :--- |
| **窗口与场景台** | `Ctrl + 1` | 窗口拾取、任务栏收纳、已记忆启动项 | 多开独立浮窗、工作区批量启动、窗口布局记忆与一键恢复 |
| **剪贴板与片段** | `Ctrl + 2` | 文本 / 图片剪贴板历史监听与收藏 | 本地图片缩略图缓存、关键字检索、高频片段常驻回填 |
| **快捷动作看板** | `Ctrl + 3` | 网址、目录、程序与 PowerShell 快捷卡片 | `status_url` 服务探活、单按钮 `▶ 启动 / ■ 停止` |
| **开发微工具箱** | `Ctrl + 4` | JSON、时间戳、编解码、UUID / 密码、二维码 | 内置局域网互传桥接（手机扫码即可与电脑互传文本/文件） |
| **便签与待办** | `Ctrl + 5` | 轻量便签与待办清单 | 贴边即写即存、自动持久化至本机配置 |
| **桌面萌物** | `Ctrl + 6` | 互动桌面宠物 | 支持一键脱离为独立透明置顶桌宠窗口 |
| **Live2D 立绘** | `Ctrl + 7` | 零 SDK WebGL2 2.5D 角色立绘互动 | 外置角色包热加载、多套肢体动作、脱离桌面置顶展示 |

---

## 外置 Live2D 热加载指南

Infinex 不在程序内硬编码任何角色模型，所有 Live2D 角色统一从本机 `%APPDATA%\Infinex\live2d_models\` 目录读取，便于自由扩展或二次创作：

```text
%APPDATA%\Infinex\
├── config.json                     # 主配置文件（停靠位置、主题、记忆项、片段与便签等）
├── live2d_motions.json             # Live2D 动作参数覆盖配置（可选）
└── live2d_models\
    └── <角色ID>\
        ├── character.json          # 角色基础信息与立绘元数据
        ├── rig.json                # 骨骼与部件绑定参数
        └── parts\                  # 分层部件贴图（*.png）
```

新增或编辑角色文件后，在 **「立绘」** 标签页点击 **`↻`** 按钮即可立即热重载，无需重启或重新编译程序。

---

## 目录结构

```text
infinex/
├── .github/workflows/
│   └── release.yml                 # 推送 v* 标签自动构建 NSIS / MSI 并发布 GitHub Release
├── frontend/                       # 纯原生 HTML / CSS / JS 前端（无重型构建链）
│   ├── index.html                  # 主工作台、贴边胶囊与极简图标条
│   ├── styles.css                  # 明暗磨砂 / 液态玻璃视觉体系与主题变量
│   ├── app.js / workbench.js       # 窗口收纳、剪贴板、快捷动作、微工具箱与交互逻辑
│   ├── flyout.html / flyout.js     # 多开应用独立窗口切换浮窗
│   ├── ctxmenu.html / ctxmenu.js   # 自定义磨砂右键菜单窗口
│   ├── pet.html / pet.js           # 独立透明置顶桌宠窗口
│   ├── live2d.html / live2d_*.js   # 零 SDK WebGL2 Live2D 渲染与骨骼动作引擎
│   └── assets/                     # AI 专属主题背景立绘资源
└── src-tauri/                      # Rust 后端与 Win32 系统级集成
    ├── Cargo.toml / tauri.conf.json
    ├── icons/                      # 应用图标资源
    └── src/
        ├── lib.rs / main.rs        # Tauri v2 生命周期、多窗口管理与命令入口
        ├── win32.rs                # 窗口拾取、ITaskbarList 接管、DWM 玻璃材质、剪贴板与单实例
        ├── audio.rs                # 分应用音量控制与系统媒体播放控制
        ├── lan_bridge.rs           # 局域网互传桥接服务
        └── config.rs               # 本地配置加载、归一化与持久化
```

---

## 从源码构建与发布

### 环境要求
- **操作系统：** Windows 10 / 11（64 位）
- **Rust 工具链：** 稳定版 Rust / `cargo`
- **运行时：** Microsoft Edge WebView2 Runtime（Windows 11 默认内置）
- **打包工具（可选）：** Node.js + `@tauri-apps/cli@2`（仅生成 NSIS / MSI 安装包时需要）

### 本地编译与测试
```powershell
cd src-tauri
cargo test
cargo build --release
```
编译产物输出至 `src-tauri/target/release/infinex.exe`。

### 构建 Windows 安装包
```powershell
npm install -g @tauri-apps/cli@2
tauri build --bundles nsis,msi
```
安装包输出至 `src-tauri/target/release/bundle/`（包含 `nsis/*-setup.exe` 与 `msi/*.msi`）。

### 自动发布（GitHub Actions）
同步更新 `src-tauri/Cargo.toml` 与 `src-tauri/tauri.conf.json` 中的版本号后，推送对应 `v*` 标签即可触发 `.github/workflows/release.yml` 自动完成构建并发布至 GitHub Releases：

```powershell
git tag -a v0.1.0 -m "Release v0.1.0"
git push origin v0.1.0
```

---

## 开源许可

本项目采用 **[MIT License](./LICENSE)** 开源许可协议。
