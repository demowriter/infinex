# Infinex

Windows desktop dock and productivity hub: an edge-snapping bar that captures taskbar windows, keeps clipboard history and notes, and can detach a Live2D desktop pet. Built with Tauri 2, Rust, Win32, and a zero-SDK WebGL2 Live2D runtime.

轻量级 Windows 桌面贴边流体玻璃工作台与效率中枢（基于 Tauri v2 + Rust + Win32 API + Vanilla HTML/CSS/JS）。

## 主要特性

- **窗口拾取与任务栏接管**：点选或批量拾取桌面窗口，通过 Win32 `ITaskbarList` 从原生任务栏隐藏并收纳到 Infinex，支持多开窗口独立浮窗切换、置顶、最小化、关闭与应用窗口位置/尺寸记忆恢复。
- **贴边形态与多屏停靠**：支持贴边细胶囊 / 极简纯图标条 / 展开面板三种形态，支持左右边缘切换、跨显示器停靠记忆、悬停自动展开与单实例唤醒。
- **剪贴板历史 & 常用片段**：自动监听本地剪贴板文本/图片历史，支持一键收藏常用片段、搜索筛选与快速回填。
- **便签与快捷工具看板**：内置便签、网页/目录/PowerShell 快捷卡片与单行多按钮工具集；支持 `status_url` 实时探测运行状态并单按钮切换 `▶ 启动 / ■ 停止`。
- **开发微工具箱**：内置 JSON 格式化/压缩/转义、时间戳转换、Base64/URL 编解码、UUID/强密码生成、二维码生成与局域网桥接等工具。
- **桌面宠物与外置 Live2D 立绘**：
  - 支持在线交互式宠物页面与一键脱离为独立透明置顶桌宠窗口。
  - 内置零 SDK 纯 WebGL2 Live2D 引擎，支持 2.5D 肢体动作（挥手、欢呼、走路、跑步、点头、摇头、歪头、害羞）、鼠标跟随、物理晃动、一键脱离桌面展示与离页自动释放 GPU 资源。
  - **100% 外部热加载架构**：程序不内置角色资源，所有 Live2D 角色包统一从 `%APPDATA%\Infinex\live2d_models\<角色ID>\`（`character.json` + `rig.json` + `parts/*.png`）读取，修改或新增角色后点击界面 `↻` 即时生效，无需重新编译。

## 目录结构

```text
infinex/
├── frontend/          # 纯原生 HTML/CSS/JS 前端（主面板、多开浮窗、右键菜单、桌宠、Live2D 独立窗）
└── src-tauri/         # Rust 后端、Win32 窗口/任务栏/剪贴板/音频封装与配置管理
```

## 构建与运行

前置要求：Windows 10/11、Rust 工具链（`cargo`）、Microsoft Edge WebView2 Runtime。

```powershell
cd src-tauri
cargo test
cargo build --release
```

- 编译产物：`src-tauri/target/release/infinex.exe`
- 配置文件：`%APPDATA%\Infinex\config.json`
- Live2D 角色目录：`%APPDATA%\Infinex\live2d_models\`
- Live2D 动作参数覆盖：`%APPDATA%\Infinex\live2d_motions.json`

## 下载与发布

安装包发布在 [GitHub Releases](https://github.com/demowriter/infinex/releases)。`Cargo.toml` 和 `src-tauri/tauri.conf.json` 里的版本已经是 `0.1.0` 时，打上附注标签 `v0.1.0` 并推送即可。

推送 `v*` 标签后，`.github/workflows/release.yml` 会在 `windows-latest` 上执行 `tauri build --bundles nsis,msi`，并把安装包挂到对应 Release：

- `Infinex_<version>_x64-setup.exe`：NSIS 安装程序
- `Infinex_<version>_x64_en-US.msi`：MSI 安装程序

本地打 Windows 安装包：

```powershell
npm install -g @tauri-apps/cli@2
tauri build --bundles nsis,msi
```

安装包目录：`src-tauri/target/release/bundle/`。

## License

[MIT](./LICENSE)
