Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "x64.nsh"
!include "Sections.nsh"
!define APP "YOLO Desktop"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\YoloDesktop"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"
!define MENU "$SMPROGRAMS\YOLO Desktop"
Name "${APP} ${VER}"
OutFile "${OUT}\YOLO-Desktop.exe"
InstallDir "$LOCALAPPDATA\YoloDesktop\app"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
ShowInstDetails nevershow
AutoCloseWindow true
BrandingText "YOLO Desktop   /   cyancity"
VIProductVersion "${VER}.0"
VIAddVersionKey "ProductName" "YOLO Desktop"
VIAddVersionKey "FileDescription" "YOLO Desktop for Windows x64"
VIAddVersionKey "FileVersion" "${VER}"
VIAddVersionKey "LegalCopyright" "MIT · YOLO Desktop contributors"
!define MUI_COMPONENTSPAGE_TEXT_TOP "桌面抽屉运行时会隐藏已分组的快捷方式，退出即恢复。已有同类程序请先退出并关闭其自启。"
!define MUI_COMPONENTSPAGE_TEXT_COMPLIST "安装后立即运行所选桌面组件"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
Var Flags
Section -Prepare
 SetShellVarContext current
 StrCpy $INSTDIR "$LOCALAPPDATA\YoloDesktop\app"
 InitPluginsDir
 SetOutPath "$PLUGINSDIR"
 File "${BIN}\DesktopControl.exe"
 IfFileExists "$INSTDIR\DesktopControl.exe" 0 probe
 ExecWait '"$INSTDIR\DesktopControl.exe" --stop' $0
 StrCmp $0 0 probe
 Abort "请退出 YOLO Desktop 后重试"
 probe:
 ExecWait '"$PLUGINSDIR\DesktopControl.exe" --probe $Flags' $0
 StrCmp $0 0 ok
 MessageBox MB_ICONEXCLAMATION|MB_OK "检测到已运行的底栏、台前调度或 DeskFold。请先退出原组件，或取消勾选对应项目。" /SD IDOK
 Abort
 ok:
 SetOutPath "$INSTDIR"
 File "${BIN}\DesktopControl.exe"
 File "${BIN}\version.txt"
 Delete "$INSTDIR\part0.on"
 Delete "$INSTDIR\part1.on"
 Delete "$INSTDIR\part2.on"
 Delete "$INSTDIR\updates.on"
 Delete "${MENU}\Rust 任务管理器.lnk"
 Delete "${MENU}\台前调度.lnk"
 DeleteRegValue HKCU "${RUNKEY}" "YoloDesktop"
 SetOutPath "$INSTDIR\licenses"
 File "LICENSE"
 File "licenses\*.txt"
 SetOverwrite off
 !include "defaults.nsh"
 SetOverwrite on
 CreateDirectory "$LOCALAPPDATA\YoloDesktop\WinRust\Island\Lyrics"
 CreateDirectory "${MENU}"
 SetOutPath "$INSTDIR"
SectionEnd
!macro Flag name
 FileOpen $1 "$INSTDIR\${name}.on" w
 FileClose $1
!macroend
Section "WinRust  /  悬浮底栏、灵动岛" Bar
 File "${BIN}\topbar.exe"
 File "${BIN}\oxid-settings.exe"
 !insertmacro Flag part0
SectionEnd
Section "台前调度  /  左侧窗口切换" Stage
 File "${BIN}\StageManagerForWindows.exe"
 !insertmacro Flag part1
 CreateShortcut "${MENU}\台前调度.lnk" "$INSTDIR\DesktopControl.exe" "--stage" "$INSTDIR\StageManagerForWindows.exe"
SectionEnd
Section "DeskFold  /  桌面抽屉和缩放" Drawer
 File "${BIN}\DeskFold.exe"
 !insertmacro Flag part2
SectionEnd
Section "Rust 任务管理器  /  独立入口" Task
 File "${BIN}\rtaskmgr-win32.exe"
 SetOutPath "$APPDATA\YoloDesktop\rtaskmgr"
 SetOverwrite off
 File "config\rtaskmgr\settings.ini"
 SetOverwrite on
 SetOutPath "$INSTDIR"
 CreateShortcut "${MENU}\Rust 任务管理器.lnk" "$INSTDIR\rtaskmgr-win32.exe"
SectionEnd
Section "登录时启动所选桌面组件" Login
 WriteRegStr HKCU "${RUNKEY}" "YoloDesktop" '"$INSTDIR\DesktopControl.exe" --start'
SectionEnd
Section "接收 YOLO Desktop 更新提醒" Updates
 !insertmacro Flag updates
SectionEnd
Section /o "允许向 LRCLIB 发送歌名和歌手查询歌词" Lyrics
 SetOutPath "$LOCALAPPDATA\YoloDesktop\WinRust\Island"
 SetOverwrite off
 File /oname=profile.ini "${BIN}\lyrics-opt-in.ini"
 SetOverwrite on
 SetOutPath "$INSTDIR"
SectionEnd
Section -Finish
 SetOutPath "$LOCALAPPDATA\YoloDesktop\WinRust\Island"
 SetOverwrite off
 File "config\WinRust\Island\profile.ini"
 SetOverwrite on
 SetOutPath "$INSTDIR"
 CreateShortcut "${MENU}\启动 YOLO Desktop.lnk" "$INSTDIR\DesktopControl.exe" "--start"
 CreateShortcut "${MENU}\退出并恢复桌面.lnk" "$INSTDIR\DesktopControl.exe" "--stop"
 CreateShortcut "${MENU}\检查更新.lnk" "$INSTDIR\DesktopControl.exe" "--check"
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "${MENU}\一键卸载 YOLO Desktop.lnk" "$INSTDIR\Uninstall.exe" "/S"
 WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
 WriteRegStr HKCU "${KEY}" "DisplayName" "${APP}"
 WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VER}"
 WriteRegStr HKCU "${KEY}" "Publisher" "cyancity"
 WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 WriteRegStr HKCU "${KEY}" "Components" "$Flags"
 ExecWait '"$INSTDIR\DesktopControl.exe" --start' $0
 StrCmp $0 0 done
 DeleteRegValue HKCU "${RUNKEY}" "YoloDesktop"
 Abort "启动失败，已取消登录自启"
 done:
SectionEnd
!macro pick section id
 ${If} ${SectionIsSelected} ${section}
  StrCpy $Flags "$Flags ${id}"
 ${EndIf}
!macroend
!macro restore section id
 Push $0
 Push $1
 StrCpy $0 "$Flags"
 StrLen $1 $0
 loop${id}:
 IntOp $1 $1 - 1
 IntCmp $1 -1 off${id} off${id} 0
 StrCpy $0 "$Flags" 1 $1
 StrCmp $0 "${id}" end${id} loop${id}
 off${id}:
 !insertmacro UnselectSection ${section}
 end${id}:
 Pop $1
 Pop $0
!macroend
Function .onInit
 ${IfNot} ${RunningX64}
 MessageBox MB_OK "请使用 Windows x64" /SD IDOK
 Abort
 ${EndIf}
 ReadRegStr $Flags HKCU "${KEY}" "Components"
 StrCmp $Flags "" fresh
 !insertmacro restore ${Bar} 0
 !insertmacro restore ${Stage} 1
 !insertmacro restore ${Drawer} 2
 !insertmacro restore ${Task} 3
 !insertmacro restore ${Login} 4
 !insertmacro restore ${Updates} 5
 fresh:
 IfFileExists "$LOCALAPPDATA\YoloDesktop\WinRust\Island\profile.ini" 0 +2
 SectionSetText ${Lyrics} ""
 Call .onSelChange
FunctionEnd
Function .onSelChange
 StrCpy $Flags "parts"
 !insertmacro pick ${Bar} 0
 !insertmacro pick ${Stage} 1
 !insertmacro pick ${Drawer} 2
 !insertmacro pick ${Task} 3
 !insertmacro pick ${Login} 4
 !insertmacro pick ${Updates} 5
FunctionEnd
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
 !insertmacro MUI_DESCRIPTION_TEXT ${Bar} "悬浮胶囊跟随系统浅深色，支持本地歌词。运行时会隐藏原生任务栏。"
 !insertmacro MUI_DESCRIPTION_TEXT ${Stage} "窗口预览与切换动效，双击桌面空白处收起。"
 !insertmacro MUI_DESCRIPTION_TEXT ${Drawer} "已分组的快捷方式会隐藏，右键文件夹可关闭。配合台前调度，可按 Ctrl + Alt + 滚轮调整窗口。"
 !insertmacro MUI_DESCRIPTION_TEXT ${Lyrics} "优先读取本地 LRC。缺失时允许查询 LRCLIB 并在本机缓存结果。不勾选仍可使用本地歌词。"
 !insertmacro MUI_DESCRIPTION_TEXT ${Task} "从开始菜单打开，保留系统任务管理器。"
 !insertmacro MUI_DESCRIPTION_TEXT ${Login} "登录当前 Windows 账户后启动桌面组件。"
 !insertmacro MUI_DESCRIPTION_TEXT ${Updates} "运行期间每 30 分钟向 GitHub 检查一次。点击同意后下载并验证签名。"
!insertmacro MUI_FUNCTION_DESCRIPTION_END
Section "Uninstall"
 SetShellVarContext current
 StrCpy $INSTDIR "$LOCALAPPDATA\YoloDesktop\app"
 ExecWait '"$INSTDIR\DesktopControl.exe" --stop' $0
 StrCmp $0 0 clean
 Abort
 clean:
 DeleteRegValue HKCU "${RUNKEY}" "YoloDesktop"
 DeleteRegKey HKCU "${KEY}"
 Delete "${MENU}\一键卸载 YOLO Desktop.lnk"
 Delete "${MENU}\启动 YOLO Desktop.lnk"
 Delete "${MENU}\退出并恢复桌面.lnk"
 Delete "${MENU}\检查更新.lnk"
 Delete "${MENU}\Rust 任务管理器.lnk"
 Delete "${MENU}\台前调度.lnk"
 RMDir "${MENU}"
 Delete "$LOCALAPPDATA\YoloDesktop\notified.txt"
 Delete "$INSTDIR\topbar.exe"
 Delete "$INSTDIR\oxid-settings.exe"
 Delete "$INSTDIR\StageManagerForWindows.exe"
 Delete "$INSTDIR\DeskFold.exe"
 Delete "$INSTDIR\rtaskmgr-win32.exe"
 Delete "$INSTDIR\DesktopControl.exe"
 Delete "$INSTDIR\version.txt"
 Delete "$INSTDIR\part0.on"
 Delete "$INSTDIR\part1.on"
 Delete "$INSTDIR\part2.on"
 Delete "$INSTDIR\updates.on"
 Delete "$INSTDIR\licenses\LICENSE"
 Delete "$INSTDIR\licenses\Dependencies.txt"
 Delete "$INSTDIR\licenses\Stage-MIT.txt"
 Delete "$INSTDIR\licenses\WinRust-MIT.txt"
 Delete "$INSTDIR\licenses\WinRust-Apache.txt"
 RMDir "$INSTDIR\licenses"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
SectionEnd
