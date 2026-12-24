//! Keep transport bound to the session on the frame that was presented.
//! No new session lookup on click and no generic shell media messages.
use super::*;
use crate::island::personal::Source;
use windows::Media::Control::GlobalSystemMediaTransportControlsSession as Session;

fn allowed(source: Source, verified: &str) -> bool {
    match source {
        Source::Netease => verified.lines().any(|s| s.trim() == "netease"),
        Source::Qq => verified.lines().any(|s| s.trim() == "qqmusic"),
        Source::Other => false,
    }
}

fn verified(source: Source) -> bool {
    static PROFILE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    allowed(
        source,
        PROFILE.get_or_init(|| {
            std::fs::read_to_string(appdata_file("topbar-verified-players.txt")).unwrap_or_default()
        }),
    )
}

#[derive(Clone)]
struct Binding {
    player: Session,
    source: Source,
    playing: bool,
}

thread_local! {
    static FRAME:RefCell<Option<Binding>>=const { RefCell::new(None) };
}

fn usable(source: Source, actual: Source, session: bool, verified: bool) -> bool {
    source != Source::Other && source == actual && session && verified
}

pub(super) fn supports(m: &quick::Media) -> bool {
    usable(
        m.track.source,
        Source::identify(&m.app_id),
        m.session.is_some(),
        verified(m.track.source),
    )
}

pub(super) fn present(m: Option<&quick::Media>) {
    FRAME.replace(m.filter(|m| supports(m)).and_then(|m| {
        Some(Binding {
            player: m.session.clone()?,
            source: m.track.source,
            playing: m.playing,
        })
    }));
}

pub(super) fn available() -> bool {
    FRAME.with_borrow(Option::is_some)
}

pub(super) fn press(i: usize) {
    if let Some(target) = FRAME.with_borrow(Clone::clone) {
        send(target, i);
    }
}

fn send(target: Binding, i: usize) {
    std::thread::spawn(move || {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_MULTITHREADED,
            );
        }
        let Binding {
            player,
            source,
            playing,
        } = target;
        if !player
            .SourceAppUserModelId()
            .is_ok_and(|s| Source::identify(&s.to_string()) == source)
        {
            return;
        }
        let _ = match i {
            0 => player.TrySkipPreviousAsync().and_then(|v| v.join()),
            1 if playing => player.TryPauseAsync().and_then(|v| v.join()),
            1 => player.TryPlayAsync().and_then(|v| v.join()),
            2 => player.TrySkipNextAsync().and_then(|v| v.join()),
            _ => return,
        };
        std::thread::sleep(std::time::Duration::from_millis(350));
        crate::island::poll_media();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_control_video_or_unverified_client() {
        use Source::*;
        assert!(!allowed(Other, "netease\nqqmusic"));
        assert!(!allowed(Qq, "netease"));
        assert!(allowed(Netease, "netease"));
        assert!(!usable(Netease, Other, true, true));
        assert!(!usable(Netease, Netease, false, true));
        assert!(!usable(Netease, Netease, true, false));
        assert!(usable(Netease, Netease, true, true));
        assert!(!usable(Other, Other, true, true));
        present(None);
        assert!(!available());
    }
}
