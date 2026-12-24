//! Local-only island profile. Host seam: session snapshot, size policy and paint pass.
use super::*;
use crate::quick::Media;
use std::sync::OnceLock;
mod glass;
mod lyrics;
mod motion;
pub(crate) mod netease;
mod player;

pub struct Prefs {
    pub enabled: bool,
    pub online: bool,
    pub lyrics: bool,
    pub hover_only: bool,
    pub glass: bool,
}
pub fn prefs() -> &'static Prefs {
    static CONFIG: OnceLock<Prefs> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let file = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join("YoloDesktop").join(r"WinRust\Island\profile.ini");
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let on = |key: &str| {
            text.lines()
                .any(|s| s.trim().split_once('=') == Some((key, "1")))
        };
        Prefs {
            enabled: on("enabled"),
            online: on("lrclib"),
            lyrics: on("lyrics"),
            hover_only: on("hover_only"),
            glass: on("glass"),
        }
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Source {
    Qq,
    Netease,
    #[default]
    Other,
}
impl Source {
    pub fn identify(id: &str) -> Self {
        let lower = id.to_ascii_lowercase();
        let name = lower.rsplit(['\\', '/']).next().unwrap_or("");
        match name {
            "qqmusic.exe" | "qqmusic" | "tencent.qqmusic" => Self::Qq,
            "cloudmusic.exe" | "netease.cloudmusic" | "cloudmusic" | "neteasecloudmusic" => {
                Self::Netease
            }
            _ if lower.starts_with("netease.cloudmusic_") && lower.contains('!') => Self::Netease,
            _ if lower.starts_with("tencent.qqmusic_") && lower.contains('!') => Self::Qq,
            _ => Self::Other,
        }
    }
}
#[derive(Clone, Default)]
pub struct Track {
    pub source: Source,
    pub total: u64,
    pub position: u64,
    pub tick: u64,
    pub stale: bool,
}
impl Track {
    pub fn read(
        s: &windows::Media::Control::GlobalSystemMediaTransportControlsSession,
        playing: bool,
    ) -> Self {
        if !prefs().enabled {
            return Self::default();
        }
        let source = s
            .SourceAppUserModelId()
            .map(|id| Source::identify(&id.to_string()))
            .unwrap_or_default();
        let mut t = Self {
            source,
            ..Default::default()
        };
        if let Ok(line) = s.GetTimelineProperties() {
            let raw = line
                .Position()
                .map_or(0, |v| v.Duration.max(0) as u64 / 10000);
            t.total = line
                .EndTime()
                .map_or(0, |v| v.Duration.max(0) as u64 / 10000);
            let age = line
                .LastUpdatedTime()
                .ok()
                .filter(|v| v.UniversalTime > 0)
                .map_or(0, |last| {
                    let utc = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis() as u64
                        + 11644473600000;
                    utc.saturating_sub(last.UniversalTime as u64 / 10000)
                });
            t.stale = !playing && source == Source::Other && age > 30000;
            t.position = Self::estimate(raw, age, t.total, playing);
            t.tick = now();
        }
        t
    }
    fn estimate(raw: u64, age: u64, total: u64, playing: bool) -> u64 {
        if playing && age <= total.saturating_sub(raw).saturating_add(1500) {
            raw.saturating_add(age).min(total)
        } else {
            raw.min(total)
        }
    }
    fn position(&self, playing: bool) -> u64 {
        self.position
            .saturating_add(if playing && self.tick > 0 {
                now().saturating_sub(self.tick)
            } else {
                0
            })
            .min(self.total)
    }
}
// Exclusive games and presentations still own the screen. Maximized desktop apps
// and borderless windows use the compact profile, including Codex in F11.
pub unsafe fn context() -> (bool, bool) {
    thread_local! {static LAST:Cell<(u64,bool,bool)>=const{Cell::new((0,false,false))};}
    let (at, hide, focus) = LAST.get();
    if now().saturating_sub(at) < 180 {
        return (hide, focus);
    }
    let mut state = 0;
    windows_sys::Win32::UI::Shell::SHQueryUserNotificationState(&mut state);
    let fg = GetForegroundWindow();
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    let mut rect: RECT = zeroed();
    let foreground = !fg.is_null()
        && fg != GetShellWindow()
        && IsIconic(fg) == 0
        && GetMonitorInfoW(MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST), &mut info) != 0
        && info.dwFlags & 1 != 0
        && GetWindowRect(fg, &mut rect) != 0;
    let m = info.rcMonitor;
    let focus = foreground
        && (IsZoomed(fg) != 0
            || (rect.left <= m.left
                && rect.top <= m.top
                && rect.right >= m.right
                && rect.bottom >= m.bottom));
    let hide = matches!(state, 3 | 4);
    LAST.set((now(), hide, focus));
    (hide, focus)
}

pub fn size(normal: Size, focus: bool, hover: bool, always_hover: bool) -> Size {
    if focus || always_hover {
        if hover { Size::Expanded } else { Size::Compact }
    } else {
        normal
    }
}
pub use glass::surface;
pub(super) use player::paint;
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn player_ids_and_long_running_clock() {
        assert_eq!(
            Source::identify(r"C:\NetEase\CloudMusic\cloudmusic.exe"),
            Source::Netease
        );
        assert_eq!(Source::identify("QQMusic.exe"), Source::Qq);
        assert_eq!(
            Source::identify("Microsoft.AutoGenerated.{xyz}"),
            Source::Other
        );
        assert_eq!(Source::identify("web.cloudmusic.exe"), Source::Other);
        assert_eq!(Track::estimate(1000, 65000, 200000, true), 66000);
        assert_eq!(Track::estimate(1000, 65000, 200000, false), 1000);
        assert_eq!(Track::estimate(35000, 99999999, 180000, true), 35000);
    }
    #[test]
    fn fullscreen_is_hover_only_even_when_pinned_or_idle() {
        for s in [Size::Expanded, Size::Slim, Size::Compact] {
            assert_eq!(size(s, true, false, false), Size::Compact);
            assert_eq!(size(s, true, true, false), Size::Expanded);
            assert_eq!(size(s, false, false, false), s);
            assert_eq!(size(s, false, false, true), Size::Compact);
        }
    }
}
fn dib(c: u32) -> u32 {
    (c & 255) << 16 | (c & 0xff00) | (c >> 16 & 255)
}
