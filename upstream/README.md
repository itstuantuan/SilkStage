<div align="center">

# YOLO Desktop

**把窗口放到左侧，把音乐放到顶部，把常用应用留在手边。**

Windows 11 x64 · 中文界面 · 当前用户安装 · 可单独选择组件

[**国内下载 EXE**](https://gitee.com/santangai_0/yolo-desktop/releases/download/latest/YOLO-Desktop.exe)　[**GitHub 下载 EXE**](https://github.com/cyancity/yolo-desktop/releases/latest/download/YOLO-Desktop.exe)

[安装](#install) · [操作演示](#demo) · [Agent 安装](#agent) · [还原与卸载](#restore) · [源码构建](#build)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
  <img src="docs/images/hero-light.png" width="900" alt="上方灵动岛展开后显示歌名、同步歌词和进度，下方悬浮底栏显示应用、托盘、CPU 和时钟">
</picture>

</div>

想在编辑器、终端和浏览器之间切换，可以用左侧的台前调度。想保留 Windows 任务栏，可以在安装时只选台前调度和桌面抽屉。各组件可以独立退出，原桌面文件保留在原处。

<a id="install"></a>
## 三步开始

1. **下载**　选择 [Gitee 国内发行版](https://gitee.com/santangai_0/yolo-desktop/releases/latest) 或 [GitHub Releases](https://github.com/cyancity/yolo-desktop/releases/latest)。下载附件 `YOLO-Desktop.exe`，无需下载源码或安装开发环境。请核对两站版本号，镜像可能稍晚更新。
2. **安装**　双击安装包，选择组件，点「安装」。已有 WinRust 底栏、Stage Manager 或 DeskFold 时，先退出对应程序并关闭其自启，或在安装器里取消勾选冲突组件。无需主动以管理员身份运行。
3. **体验**　选中的桌面组件会自动启动。打开两个普通窗口，从屏幕左侧切换。播放音乐后悬停顶部胶囊。开始菜单的 **YOLO Desktop** 文件夹提供启动、退出、检查更新和独立的 Rust 任务管理器。

安装包使用项目签名清单验证更新，首次下载的 EXE 没有 Windows Authenticode 签名。可在发行页下载同版本的 `SHA256SUMS.txt`，在下载目录运行下列命令核对哈希。校验不一致请停止安装。

```powershell
Get-FileHash .\YOLO-Desktop.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

<a id="demo"></a>
## 操作演示

| 想做什么 | 怎么操作 |
| --- | --- |
| 切换或收起窗口 | 点左侧台前调度预览。单击桌面空白处移开焦点，双击收起窗口。 |
| 重新打开台前调度 | 开始菜单搜索「台前调度」，也可在 YOLO Desktop 文件夹里打开。已运行时会打开设置。 |
| 调整窗口大小 | 同时启用台前调度与 DeskFold。普通窗口按 Ctrl + Alt + 滚轮等比缩放，中键配合同样的修饰键复原。默认宽度为工作区的 65%，滑杆可调到 45%～90%。最大化和全屏窗口跳过缩放。 |
| 直播时保留多窗 | 右键蓝色文件夹，选择「直播多窗 · 暂停自动居中」。 |
| 打开 Windows 面板 | 左键扬声器打开快速设置，右键打开音量混合器，中键进入蓝牙设置。点时钟打开通知和日历。 |
| 唤回悬浮底栏 | 窗口最大化或遮住底栏时，鼠标离开约两秒后底栏自动收起。移到屏幕底边即可唤回。F11 全屏时按 Windows 键唤回。`Win+左右` 保持 Windows 原生行为。`Ctrl+Win+左右` 继续切换虚拟桌面，全屏应用使用自身的 F11 或菜单退出。 |
| 调整胶囊玻璃 | 右键底栏分隔线旁的空白处，选择「关闭胶囊折射」或「开启胶囊折射」。用「Oxid 设置」调节两种布局共用的色调和清晰度。GPU 不可用时自动使用半透明背景。 |
| 体验官方 Oxid 布局 | 默认跟随系统配色时，右键底栏空白处选「切换到 Oxid 液态玻璃」，再选「切回悬浮胶囊」即可还原。Oxid 布局仍在测试中。 |
| 区分 Chrome 配置 | 默认配置复用通用固定入口，其他配置分别显示。头像图标从 Chrome 本地读取，缺少时沿用原图标。 |
| 管理托盘 | 右键底栏上箭头选择常用图标。未运行的应用不会占位。找不到蓝色文件夹时先点上箭头。 |
| 打开歌词 | 网易云音乐或 QQ 音乐播放时，悬停顶部胶囊。同步体验取决于播放器提供的进度和本地歌词。 |
| 使用任务管理器 | 开始菜单 → YOLO Desktop → Rust 任务管理器。安装器保留 Windows 原生任务管理器快捷键。 |

### 一个文件夹，四组快捷方式

点蓝色文件夹，再悬停「开发」「工作流」「创作」或「日常」。右键可以调节窗口宽度、切换玻璃效果、打开回收站或选择是否隐藏已分组的快捷方式。首次安装会默认隐藏已分组的快捷方式，退出时恢复。每组最多显示九项，未收纳的快捷方式留在桌面。

<table>
<tr>
<td width="50%" valign="top">
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/drawer-dark.png">
  <img src="docs/images/drawer-light.png" width="440" alt="展开开发分组，查看快捷方式和内存、磁盘状态">
</picture>
</td>
<td width="50%" valign="top">
<img src="docs/images/drawer.gif" width="440" alt="悬停开发分组后快捷方式向左展开再收起的动效">
</td>
</tr>
</table>

[深色底栏与灵动岛](docs/images/hero-dark.png) · [深色抽屉](docs/images/drawer-dark.png) · [浅色底栏与灵动岛](docs/images/hero-light.png) · [浅色抽屉](docs/images/drawer-light.png)

演示图使用隔离环境中的组件绘制代码，歌曲、歌词和状态数值为示例。为方便阅读，首图将屏幕顶部和底部放在一起展示。应用图标取决于本机安装情况。

<a id="agent"></a>
## 给 Agent 和命令行用户

可把这段话交给 Agent。

> 请阅读 YOLO Desktop 的 README，确认是 Windows 11 x64，检查同类组件是否已在运行。从官方仓库下载同版本安装包和签名清单，先验签再打开安装器。GitHub 访问困难时使用 Gitee。保留我的个人配置，遇到冲突先说明。完成后报告版本、自启状态和还原方法。

下列操作需要 Windows PowerShell 5.1 或 PowerShell 7。普通用户直接下载 EXE 即可。已有可信源码目录时跳过克隆，在仓库根目录执行脚本。没有 Git 时也可下载并解压仓库源码。

```powershell
git clone https://gitee.com/santangai_0/yolo-desktop.git
Set-Location yolo-desktop
# 只校验，暂不安装
.\Install.ps1 -Source Gitee -VerifyOnly
# 验签通过后打开组件选择界面
.\Install.ps1 -Source Gitee
```

- GitHub 用户可从 [主仓库](https://github.com/cyancity/yolo-desktop) 克隆，使用 `-Source GitHub`。省略来源时优先 GitHub，下载失败时尝试 Gitee。
- 离线机器请把同一版本的 `YOLO-Desktop.exe` 和 `update.txt` 放入同一目录，保留可信源码目录下的 `launcher/public.xml`。运行 `.\Install.ps1 -PackageDirectory 'D:\Downloads\YOLO'`，把路径换成本地目录。
- 用户明确要求无人值守时，可加 `-Silent`。首次使用默认组件，升级沿用已选项目。脚本拒绝降级。若组织策略限制脚本执行，请使用组织允许的安装方式。
- 脚本从签名清单校验版本与 SHA-256。校验失败时不要继续。安装后可按下列方式核对已装版本和当前用户自启项。

```powershell
Get-Content "$env:LOCALAPPDATA\YoloDesktop\app\version.txt"
Get-ItemPropertyValue 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' YoloDesktop -ErrorAction SilentlyContinue
```

## 更新与隐私

- 勾选「接收 YOLO Desktop 更新提醒」后，启动时及运行期间每 30 分钟检查正式版。也可从开始菜单「检查更新」。确认更新后会重启所选组件。GitHub 网络不可用时，正式通道会尝试 Gitee。也可以从 Gitee 下载新版覆盖安装。
- GitHub 是上游主仓库，Gitee 镜像提供国内下载。请使用 YOLO Desktop 发行包升级，避免直接用 WinRust 或 Stage Manager 的独立安装程序覆盖。
- 配置在 `%LOCALAPPDATA%\YoloDesktop`，任务管理器设置在 `%APPDATA%\YoloDesktop\rtaskmgr`。程序会读取本机窗口、桌面快捷方式和媒体会话。网易云兼容逻辑可能读取本地最近播放记录。
- 将本地同步歌词放到 `%LOCALAPPDATA%\YoloDesktop\WinRust\Island\Lyrics`，以「歌手 - 歌名.lrc」命名。在线查询默认关闭。首次安装可以勾选「允许向 LRCLIB 发送歌名和歌手查询歌词」。如需启用，退出桌面组件，在同级的 `profile.ini` 中设置 `lrclib=1` 后重新启动。本地歌词缺失时会把歌名和歌手发送给 LRCLIB，结果缓存在本机。设回 `0` 可关闭。
- 公开包与维护者试用的安装包及桌面默认值一致，不含维护者的账号、快捷方式文件、歌词缓存、签名私钥、耳机驱动或开发机配置。

<a id="restore"></a>
## 退出、还原与卸载

- **暂时退出**　开始菜单 → YOLO Desktop →「退出并恢复桌面」。底栏退出后恢复原任务栏，抽屉退出后恢复它隐藏的快捷方式。「启动 YOLO Desktop」可重新启用。
- **更改组件或自启**　重新运行安装器，调整勾选项。
- **一键卸载**　开始菜单 → YOLO Desktop →「一键卸载 YOLO Desktop」将直接执行卸载，无二次确认。也可用 Windows 设置 → 应用 → 已安装的应用 → YOLO Desktop → 卸载。建议先关掉独立任务管理器。卸载会保留偏好和本地歌词。
- **底栏异常退出**　若原生任务栏没有恢复，先确认 YOLO 底栏已退出，按 Win + R 输入 `"%LOCALAPPDATA%\YoloDesktop\app\topbar.exe" --restore`。

<a id="build"></a>
## 从源码构建

仅开发者需要。Windows x64，PowerShell 7.3+，Git、Rust stable MSVC、Visual Studio C++ Build Tools、Windows SDK、Go 1.27.3、.NET Framework 4.8 和 NSIS 3。构建会拉取上游源码和依赖，需能访问相应服务。

```powershell
.\Build.ps1 -CheckOnly
.\Build.ps1 -Maker 'C:\Program Files (x86)\NSIS\makensis.exe'
```

安装包生成在 `dist\YOLO-Desktop.exe`。更多细节见 [维护说明](MAINTAINING.md)、[补丁清单](patches/series.txt) 和 [第三方许可](licenses)。

由 cyancity 独立维护，基于 [WinRust 开发分支（v0.8.5 之后）](https://github.com/Lemxy/WinRust/tree/70c5360e770ff2616b840f557eab0f437c14b1c4)、[Stage Manager for Windows 0.2.23](https://github.com/e1roy/stage-manager-for-windows)，包含独立开发的 DeskFold。新增代码采用 [MIT 许可证](LICENSE)。[反馈问题](https://github.com/cyancity/yolo-desktop/issues)
