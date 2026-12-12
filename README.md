# Infinex · GPUI 原生版

Infinex 是面向 Windows 的桌面工作台。此分支使用 Rust 和 GPUI 实现窗口管理、启动项、剪贴板、快捷操作、工具和便签。桌面界面不依赖 WebView，当前不包含桌宠和 Live2D。

## 功能

- 管理已拾取窗口和记忆的启动项，支持分组、拖动排序及一键启动。
- 使用贴边胶囊或图标条快速访问窗口和工具，支持悬停展开、图标放大和多列布局。
- 管理剪贴板历史、常用片段、快捷动作和便签，使用扫码等工具。
- 设置主题色、不透明度、玻璃材质和动态特效。AI 专属主题支持自定义图片、裁切和水印，Gemini 主题提供元素周期表。
- 可选开启局域网互传，让局域网设备通过浏览器访问分享页面。

## 使用

运行 `infinex-gpui.exe`。点击胶囊或图标条顶部的星轨展开面板，右键托盘图标可以重置停靠位置、重新加载配置或退出。`Ctrl+1` 至 `Ctrl+5` 切换模块，`Esc` 关闭浮层、返回或收起面板。

程序使用 `%APPDATA%\Infinex\config.json`，与旧版共享配置和单实例锁。正式模式会写入设置、便签、启动项和快捷动作，并接管已收纳窗口的任务栏图标。退出时恢复这些窗口，异常退出时由守护进程尝试恢复。启用“开机自启”会将共享的启动项指向当前程序。

局域网互传需手动开启，可访问服务地址的设备能够查看最近内容，请在信任的网络中使用。

## 构建与打包

需要 Windows、Rust 工具链管理器 rustup、Visual Studio C++ 构建工具和 Windows SDK。仓库中的 `rust-toolchain.toml` 固定工具链版本，首次构建需要下载依赖。

```powershell
# 编译发布版
cargo build --release --locked

# 运行发布模式测试、界面自检并打包
.\build-gpui.ps1 -Test
```

可执行文件位于 `target\release\infinex-gpui.exe`。打包脚本将程序、README 和许可证放入 `dist\Infinex-GPUI-Native.zip`。不带 `-Test` 运行脚本会构建并打包，`-PackageTag` 可为包名添加标识。

## 预览和诊断

```powershell
.\target\release\infinex-gpui.exe --preview
```

预览模式载入外观、启动项和窗口信息，隐藏现有便签、快捷脚本和常用片段，并停用配置保存、剪贴板监听、任务栏接管和实际启动操作。按 `Alt+F4` 退出。

`--check-ui` 使用隐藏的原生窗口检查页面、形态切换及视口尺寸。`--bench-effects` 比较隐藏窗口在不同绘制频率下的进程 CPU 时间。`--measure` 运行约 36 秒的只读收起测试。隐藏窗口测量结果不能代表正常交互时的帧率、GPU 功耗或实际资源占用。

## 项目结构

- `src/` 包含 GPUI 界面、Windows 集成及服务代码，`src/design.rs` 包含主题和图标参数。
- `assets/` 和 `icons/` 包含编译时嵌入的主题图片和程序图标。
- `build-gpui.ps1` 构建、测试并打包原生程序。

本分支基于 `main`，保留 GPUI 原生实现。原有 WebUI 实现位于 `main` 分支。

## 许可证

[MIT](LICENSE)
