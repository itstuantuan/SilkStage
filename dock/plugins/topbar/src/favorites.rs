//! Favorites share the native tray registrations and stay outside the palette.
use super::*;
pub(super) const FIRST: i32 = -850;
pub(super) const LAST: i32 = FIRST + 5;
pub(super) const VERIFY: usize = 0x59d2;
fn pitch() -> i32 {
    sc(28)
}

fn selected(icons: &[TIcon], list: &str, limit: usize) -> Vec<usize> {
    let mut out = Vec::new();
    for group in list.lines().take(limit) {
        if let Some(i) = group.split('|').find_map(|key| {
            icons.iter().position(|t| {
                !t.hidden
                    && !t.key.is_empty()
                    && t.key != "deskfold.exe"
                    && t.key.eq_ignore_ascii_case(key.trim())
            })
        }) {
            if !out.contains(&i) {
                out.push(i);
            }
        }
    }
    out
}
pub(super) fn indices() -> Vec<usize> {
    if !menubar::on() {
        return Vec::new();
    }
    static LIST: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let list = LIST.get_or_init(|| {
        std::fs::read_to_string(appdata_file("topbar-favorites.txt")).unwrap_or_default()
    });
    let limit = unsafe { GetSystemMetrics(SM_CXSCREEN) / 5 / pitch().max(1) }.clamp(0, 6) as usize;
    TAPPS.with_borrow(|t| selected(t, list, limit))
}
pub(super) fn width() -> i32 {
    indices().len() as i32 * pitch()
}
fn start(l: &Layout) -> i32 {
    l.apps.0 + menubar::folder_width()
}
pub(super) fn hit(l: &Layout, x: i32) -> i32 {
    if x >= l.apps.1 {
        NONE
    } else if x >= l.apps.1 - menubar::button_width() {
        POCKET
    } else if x < start(l) {
        DRAWER
    } else {
        FIRST + (x - start(l)) / pitch().max(1)
    }
}
pub(super) fn center(l: &Layout, key: i32) -> i32 {
    start(l) + (key - FIRST) * pitch() + pitch() / 2
}
pub(super) fn tip(key: i32) -> String {
    indices()
        .get((key - FIRST) as usize)
        .and_then(|&i| TAPPS.with_borrow(|t| t.get(i).map(|v| v.tip.clone())))
        .unwrap_or_default()
}
pub(super) unsafe fn paint(dc: HDC, l: &Layout, mid: i32, hot: i32) {
    for (slot, i) in indices().into_iter().enumerate() {
        let key = FIRST + slot as i32;
        let cx = center(l, key);
        let size = sc(17);
        glow(
            dc,
            key,
            hot == key,
            icon_highlight(cx, mid, sc(13)),
            pal().bg,
            pal().hover,
            sc(7),
        );
        TAPPS.with_borrow(|t| {
            if let Some(icon) = t.get(i).filter(|v| !v.icon.is_null()) {
                icon_contrast::draw(dc, cx - size / 2, mid - size / 2, icon.icon, size);
            }
        });
    }
}
pub(super) unsafe fn click(key: i32, left: bool) {
    let item = indices()
        .get((key - FIRST) as usize)
        .and_then(|&i| TAPPS.with_borrow(|t| t.get(i).map(|v| (v.hwnd, v.uid, v.cb, v.ver))));
    if let Some(t) = item {
        tray_click(t, left)
    }
}

fn qt_tray(exe: &str, cls: &str) -> bool {
    exe.rsplit('\\')
        .next()
        .is_some_and(|name| name.eq_ignore_ascii_case("telegram.exe"))
        && cls.starts_with("Qt")
        && cls.ends_with("TrayIconMessageWindowClass")
}
unsafe fn class(w: HWND) -> String {
    let mut buf = [0u16; 128];
    let n = GetClassNameW(w, buf.as_mut_ptr(), 128);
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}
unsafe fn process(w: HWND) -> u32 {
    let mut pid = 0;
    GetWindowThreadProcessId(w, &mut pid);
    pid
}
unsafe fn cloak(w: HWND) -> u32 {
    let mut c = 0u32;
    DwmGetWindowAttribute(w, 14, (&mut c as *mut u32).cast(), 4);
    c
}
struct Search {
    pid: u32,
    window: HWND,
}
unsafe extern "system" fn each(w: HWND, param: LPARAM) -> i32 {
    let search = &mut *(param as *mut Search);
    if process(w) == search.pid
        && GetWindow(w, GW_OWNER).is_null()
        && GetWindowLongW(w, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION
        && GetWindowLongW(w, GWL_EXSTYLE) as u32 & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0
        && class(w).ends_with("QWindowIcon")
        && GetWindowTextLengthW(w) > 0
    {
        search.window = w;
        return 0;
    }
    1
}

#[derive(Copy, Clone)]
struct Pending {
    owner: HWND,
    main: HWND,
    pid: u32,
    screen: HMONITOR,
    prior: HWND,
    tries: u8,
}
thread_local! {
    static CHECK:Cell<Option<Pending>>=const{Cell::new(None)};
}
pub(super) unsafe fn telegram(owner: HWND, left: bool) -> bool {
    if !qt_tray(&exe_of(owner), &class(owner)) {
        return false;
    }
    if !left {
        return true;
    }
    let pid = process(owner);
    let mut search = Search {
        pid,
        window: null_mut(),
    };
    EnumWindows(Some(each), (&mut search as *mut Search) as isize);
    let main = search.window;
    let prior = GetForegroundWindow();
    if pid != 0 && !main.is_null() && (prior != main || cloak(main) != 0 || IsIconic(main) != 0) {
        CHECK.set(Some(Pending {
            owner,
            main,
            pid,
            screen: dock_wake::clicked_display(),
            prior,
            tries: 0,
        }));
        SetTimer(BAR.load(Relaxed) as HWND, VERIFY, 150, None);
    }
    true
}
pub(super) unsafe fn verify() {
    let bar = BAR.load(Relaxed) as HWND;
    KillTimer(bar, VERIFY);
    let Some(mut p) = CHECK.take() else { return };
    if process(p.owner) != p.pid || process(p.main) != p.pid {
        return;
    }
    let fg = GetForegroundWindow();
    if fg != p.prior && process(fg) != p.pid && fg != bar && fg != menubar::window() {
        return;
    }
    // Never uncloak a window ourselves. Let Qt finish its own restore.
    if cloak(p.main) != 0 || IsWindowVisible(p.main) == 0 {
        if p.tries < 4 {
            p.tries += 1;
            CHECK.set(Some(p));
            SetTimer(bar, VERIFY, 150, None);
        }
        return;
    }
    dock_wake::select(p.main, p.screen);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn order_dedupe_and_hidden() {
        let icon = |key: &str, hidden| TIcon { pending:false, paused: null_mut(),
            hwnd: null_mut(),
            uid: 1,
            guid: [0; 16],
            icon: null_mut(),
            cb: 0,
            ver: 0,
            hidden,
            tip: String::new(),
            key: key.into(),
        };
        let t = [
            icon("weixin.exe", false),
            icon("gameviewer.exe", false),
            icon("busy magpie.exe", true),
            icon("magpie-windows-amd64.exe", false),
        ];
        assert_eq!(
            selected(
                &t,
                "gameviewer.exe\nbusy magpie.exe|magpie-windows-amd64.exe\nwechat.exe|weixin.exe\nweixin.exe",
                6
            ),
            vec![1, 3, 0]
        );
    }
    #[test]
    fn only_telegram_qt_callback() {
        assert!(qt_tray(
            r"C:\Apps\Telegram.exe",
            "Qt6121TrayIconMessageWindowClass"
        ));
        assert!(!qt_tray("other.exe", "Qt6121TrayIconMessageWindowClass"));
        assert!(!qt_tray("telegram.exe", "Qt6121QWindowIcon"));
    }
}
