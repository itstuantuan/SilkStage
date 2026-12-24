# WinRust 上游同步与 YOLO 插件边界

## 结论

以后不再把整套个人定制补丁叠在 WinRust 最新源码上。稳定的公共修复进入 WinRust 上游，个人体验放进 `plugins/yolo-layer` 和用户目录配置。同步时只重放一个很小的桥接层，个人功能不参与 rebase。

上游 `main` 已提供 WinRust Mods。它们由 Rhai 脚本组成，可以注册全局热键、窗口事件、定时任务、搜索命令和状态小组件。小组件通过 `%LOCALAPPDATA%\WinRust\widgets.txt` 与 topbar 通信。这足以承载 CPU、时间、托盘常驻清单、开发者快捷操作等低风险偏好。

音乐歌词、播放器白名单、Chrome profile 映射、液态玻璃强度、动画速度、显示器偏好和个人布局继续由 YOLO Layer 管理。它们不会改写上游安装目录，也不会把个人路径提交到公共仓库。

## 三层结构

### 1. WinRust 上游

这里放所有用户都受益的修复和性能改进，例如 Unicode 搜索结果崩溃、全屏打开开始菜单时恢复底栏、任务管理器实时跟随系统主题、媒体会话选择、托盘图标重建、淡色图标对比度、CPU 历史图、布局间距和卡住的 Win 键恢复。

这些改动之前提交的 PR 已进入 `HuhDept/WinRust` 的 `main`，后续不再保留同功能的本地补丁。

### 2. 桥接层

桥接层只补上游没有的稳定扩展点，目标是少于一个小文件的改动。接口只传结构化状态和明确命令，不把个人 UI 逻辑塞进 `topbar` 的窗口和绘制代码。

建议接口保持四类事件：`media.changed`、`tray.changed`、`window.changed` 和 `appearance.changed`。命令只允许由能力声明支持的操作，例如 `pause`、`next`、`previous`。没有目标播放器的媒体会话时不发送通用键，避免误控制背景视频。

### 3. YOLO Layer

个人配置位于 `%LOCALAPPDATA%\YoloDesktop\WinRust`，可删除或禁用。层失效时，WinRust 仍保持可用。

当前属于这一层的内容包括本地 LRC、LRCLIB 缓存和网易云 / QQ 音乐名单，托盘常驻图标、Chrome 多 profile 标签与头像，液态玻璃、透明度、间距和动画速度，CPU、音量、时间的个人排版，只在主屏显示台前调度和按点击屏唤醒的偏好，以及 DeskFold 抽屉和快捷方式分组。

## 同步流程

```powershell
# 查看最新上游与公共补丁状态，不改源码
.\Sync-Upstream.ps1 -Profile CoreOnly

# 只检查个人补丁，迁移时不默认应用
.\Sync-Upstream.ps1 -Profile PersonalOnly
```

输出报告会把每个补丁标为 `already-upstream`、`applied` 或 `conflict`。只有 `core` 中的冲突才进入人工移植或上游 PR。`personal` 冲突不再阻塞 WinRust 更新。

完整构建分成两步，先构建干净的上游和桥接层，再安装 YOLO Layer 和默认配置。发布包中的默认配置不包含账号、窗口记录、歌词缓存和本机显示器编号。

## PR 规则

一个 PR 只做一件公共事情，附上自动化测试和 Windows 端复现步骤。涉及个人偏好、个人路径、个人播放器名单或本机布局的内容不提上游 PR。

已有 PR 的状态以远端 `main` 为准。PR 页面显示 `closed` 不代表丢失，很多 PR 是 squash-merge 到 `dev` 后再进入 `main`。同步脚本会用 commit ancestor 检查，避免重复提交。

## 回退

升级前保留当前安装目录的版本备份。桥接层和 YOLO Layer 可单独禁用。上游 shell 回退到上一个已验收版本时，个人配置目录不动，重新启用后继续使用。
