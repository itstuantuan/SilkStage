<div align="center">

# SilkStage

**Windows 上的台前调度、悬浮 Dock 和多屏菜单栏**

在侧边切换窗口组，把鼠标移到另一块屏幕的上沿或底边，Dock 和菜单栏就会跟过去。

<a href="https://github.com/itstuantuan/SilkStage/releases/download/v0.1.1/SilkStage-v0.1.1-windows-x64.zip"><img src="docs/download.svg" width="295" alt="直接下载 SilkStage v0.1.1 Windows x64 便携版"></a>

**v0.1.1** · Windows x64 便携版 · [发布说明](https://github.com/itstuantuan/SilkStage/releases/tag/v0.1.1) · [SHA-256 校验文件](https://github.com/itstuantuan/SilkStage/releases/download/v0.1.1/SHA256SUMS.txt)

[快速上手](#start) · [常用操作](#controls) · [源码构建](#build) · [恢复桌面](#restore) · [进阶指南](docs/guide.zh-CN.md)

</div>

## 功能演示

**台前调度**　单击侧边预览，在出行清单与照片之间切换。按住 <kbd>Shift</kbd> 再单击，可以让两个窗口同台显示。

![单击侧边卡片，照片窗口展开，清单窗口收回侧边](docs/stage.gif)

| 双屏联动 | 启动台搜索 |
| :--- | :--- |
| ![指针移到副屏上沿，Dock 和顶部菜单一起切换](docs/dual.gif) | ![从九宫格打开启动台，输入海报，筛选桌面项目](docs/launch.gif) |
| 鼠标移到副屏上沿，Dock 跟过来，菜单自动展开。 | 点击九宫格，输入「海报」就能找到「海报设计」。 |

以上动图使用示例窗口演示操作。实际界面会随主题、屏幕缩放和版本变化。

SilkStage 是一套受 macOS 启发的 Windows 桌面工具。你可以只开启台前调度，保留熟悉的 Windows 任务栏，也可以启用悬浮 Dock、顶部菜单栏和桌面启动台。控制台在应用设置后退出，需要调整时再打开即可。

> **兼容性**　已在 Windows 11 x64 双屏环境测试。Windows 10 建议使用 22H2 x64 和 .NET Framework 4.8，尚未完成真机验证。程序目前未签名。

<a id="start"></a>
## 快速上手

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/panel-dark.png">
  <img src="docs/panel-light.png" width="754" alt="SilkStage 桌面控制台，展示台前调度、桌面抽屉、悬浮 Dock 和顶部菜单栏的独立开关">
</picture>

1. **准备程序。** [直接下载 Windows x64 便携版](https://github.com/itstuantuan/SilkStage/releases/download/v0.1.1/SilkStage-v0.1.1-windows-x64.zip)，完整解压到当前用户可写的目录，保持 `SilkStage.exe` 和 `app` 文件夹在同一级。如果从 GitHub 下载的是源码，请先[构建项目](#build)。
2. **选择组件。** 运行 `SilkStage.exe`。首次构建默认只开启「台前调度」。想使用图中的布局，再勾选「悬浮 Dock」「Dock 常驻」和「顶部菜单栏」。
3. **点击「应用并启动」。** 想设置窗口分组、排除应用或选择调度显示器，重新打开控制台，点击「调度设置」。

启用 Dock 后，SilkStage 会暂时隐藏系统任务栏。请先退出其他目录中运行的 YOLO Desktop、WinRust 底栏、Stage Manager 或 DeskFold，避免同时接管桌面。

<a id="controls"></a>
## 常用操作

| 想做什么 | 怎么操作 |
| --- | --- |
| 切换窗口或应用组 | 单击屏幕侧边的预览卡片 |
| 让两个应用同台显示 | 按住 <kbd>Shift</kbd> 单击另一张卡片，或把卡片拖到桌面 |
| 临时关闭台前调度 | 右键 Dock 空白处，选择「关闭台前调度」。Dock 会继续运行 |
| 搜索桌面文件、文件夹和快捷方式 | 单击九宫格，或在 Dock 运行时按 <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>空格</kbd>。输入关键词后按 <kbd>Enter</kbd> 打开，按 <kbd>Esc</kbd> 收起 |
| 打开原来的开始菜单 | 按住 <kbd>Shift</kbd> 单击九宫格 |
| 让顶部菜单常驻 | 鼠标移到屏幕最上沿，点击滑杆图标，选择「始终显示顶部菜单栏」 |
| 选择顶部显示的应用 | 点击顶部滑杆图标 →「选择常驻应用」。图标过多时用滚轮翻页 |
| 查看本机信息 | 点击顶部左侧的 Windows 标志，打开系统「关于」页面 |

### 双屏怎么切换？

默认只显示一份 Dock。鼠标在另一块屏幕底边短暂停留，Dock 就会移过去。顶部菜单默认自动隐藏，**把鼠标移到目标屏幕的上沿，可以同时切换 Dock 并展开菜单**。移开鼠标后，菜单收起，最大化窗口可以用满顶部空间。

拖动窗口、打开菜单或目标屏幕处于全屏状态时，自动切换会暂停。想让副屏一直留空，右键 Dock 选择「将 Dock 固定在主屏」。

### Dock 上的短线和圆点代表什么？

| 标记 | 含义 |
| --- | --- |
| 蓝色短线 | 当前应用。切换窗口时，短线会轻微伸缩 |
| 底部橙点 | 后台应用请求关注 |
| 右上角红点 | 同一次提醒的角标。应用自带角标或数字时优先显示它 |

从 v0.1.1 起，默认悬浮 Dock 不再给每个后台应用加灰点。鼠标移入时，图标与高亮底板一起上浮，按下时同步回落。

顶部菜单和 Dock 都会响应窗口闪烁、托盘气泡和部分托盘图标闪烁。托盘提醒按进程匹配 Dock 窗口。没有托盘图标的应用请求窗口闪烁时，也能临时出现在顶部。点击并激活对应应用后，红点清除。

红点不表示未读数量。提醒功能不读取聊天正文，也不会强制展开顶部菜单。仅发送 Windows 通知中心横幅的应用可能不会触发红点。

<a id="restore"></a>
## 退出与恢复桌面

在控制台点击 **「退出并恢复桌面」**。如果 Dock 意外退出后系统任务栏没有回来，在 `SilkStage.exe` 所在目录运行：

~~~powershell
.\SilkStage.exe --stop
~~~

移除程序前，先取消「登录 Windows 时启动」并点击「应用并启动」，再退出并删除程序目录。不要在组件运行时移动目录。

遇到闪退时，请记录发生时间、Windows 版本、显示器数量和触发步骤。可对照 `%LOCALAPPDATA%\SilkStage` 中的 `dock.log` 和 `dock-runtime.log`，查看[诊断日志说明](docs/guide.zh-CN.md#诊断日志)。

<a id="build"></a>
## 从源码构建

在 **Windows x64** 上准备以下工具。

| 组件 | 构建依赖 |
| --- | --- |
| [台前调度](engine/stage_mgr_go) | Go 1.27.3，版本见 [go.mod](engine/stage_mgr_go/go.mod) |
| [Dock 与顶部菜单](dock/plugins/topbar) | Rust stable MSVC、Visual Studio C++ x64 构建工具、Windows SDK |
| [桌面启动台](src/Launch.cpp) | LLVM-MinGW，确保 `g++` 和 `windres` 可从命令行调用 |
| [控制台与组件管理](src) | .NET Framework 4.8、Windows PowerShell、支持 NSIS 的 7-Zip |

首次构建需要 [YOLO Desktop 0.2.10](https://github.com/cyancity/yolo-desktop/releases/tag/v0.2.10) 中的 Oxid 设置、任务管理器和默认配置。在仓库根目录运行以下命令。构建脚本会先核对下载文件的 SHA-256，再解包提取组件。

~~~powershell
Invoke-WebRequest -Uri "https://github.com/cyancity/yolo-desktop/releases/download/v0.2.10/YOLO-Desktop.exe" -OutFile .\yolo.exe
.\Build.ps1
.\dist\SilkStage.exe
~~~

[构建脚本](Build.ps1) 会运行 Go 测试、`go vet`、Dock 启动检查和控制台离屏渲染测试。分发时请保留整个 `dist` 目录及其中的许可证。重新构建前，请先退出该目录中的运行组件。

更多细节见 [进阶指南](docs/guide.zh-CN.md)，包括轻量动画、内存缓存、灵动岛、桌面抽屉、配置位置和隔离测试。

## 致谢与许可

SilkStage 基于以下项目开发。仓库包含修改后的源码快照，各组件保留原始署名与许可。

| 项目 | 源码基线 | 许可 |
| --- | --- | --- |
| [YOLO Desktop](https://github.com/cyancity/yolo-desktop) | [420eef9](https://github.com/cyancity/yolo-desktop/commit/420eef9e8dd3dbad220594dc69d1c5e898c50da1) | [MIT](upstream/LICENSE) |
| [Stage Manager for Windows](https://github.com/e1roy/stage-manager-for-windows) | [e24e80c](https://github.com/e1roy/stage-manager-for-windows/commit/e24e80ca597dbb317bcf3b5387da81a68fe802ab) | [MIT](engine/LICENSE) |
| [WinRust](https://github.com/Lemxy/WinRust) | [70c5360](https://github.com/Lemxy/WinRust/commit/70c5360e770ff2616b840f557eab0f437c14b1c4) | [MIT](dock/LICENSE-MIT) 或 [Apache-2.0](dock/LICENSE-APACHE) |

其他依赖的许可见 [upstream/licenses](upstream/licenses)。
