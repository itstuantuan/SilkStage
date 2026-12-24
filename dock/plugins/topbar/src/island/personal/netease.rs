//! Fallback for the Windows NetEase client without an SMTC session.
//! Only read the latest playback row, and only for a matching player window.
use super::*;
use std::ffi::{CString, c_char, c_void};
use windows::{
    Win32::Media::Audio::{AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2},
    core::Interface,
};

#[link(name = "winsqlite3",kind="raw-dylib")]
unsafe extern "C" {
    fn sqlite3_open_v2(
        path: *const c_char,
        db: *mut *mut c_void,
        flags: i32,
        vfs: *const c_char,
    ) -> i32;
    fn sqlite3_close(db: *mut c_void) -> i32;
    fn sqlite3_exec(
        db: *mut c_void,
        sql: *const c_char,
        callback: unsafe extern "C" fn(*mut c_void, i32, *mut *mut c_char, *mut *mut c_char) -> i32,
        data: *mut c_void,
        err: *mut *mut c_char,
    ) -> i32;
}
unsafe extern "C" fn row(
    data: *mut c_void,
    n: i32,
    values: *mut *mut c_char,
    _: *mut *mut c_char,
) -> i32 {
    if n == 2 && !(*values).is_null() && !(*values.add(1)).is_null() {
        let stamp = std::ffi::CStr::from_ptr(*values)
            .to_str()
            .ok()
            .and_then(|v| v.parse::<u64>().ok());
        let json = std::ffi::CStr::from_ptr(*values.add(1)).to_bytes();
        if let (Some(start), Ok(v)) = (stamp, serde_json::from_slice::<serde_json::Value>(json)) {
            *data.cast::<Option<(u64, serde_json::Value)>>() = Some((start, v));
        }
    }
    0
}
fn latest() -> Option<(u64, serde_json::Value)> {
    let path = PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join(r"NetEase\CloudMusic\Library\webdb.dat");
    let path = CString::new(path.to_str()?).ok()?;
    let mut out: Option<(u64, serde_json::Value)> = None;
    unsafe {
        let mut db = null_mut();
        if sqlite3_open_v2(path.as_ptr(), &mut db, 1, std::ptr::null()) == 0 {
            sqlite3_exec(
                db,
                c"SELECT max(playtime),jsonStr FROM historyTracks".as_ptr(),
                row,
                (&raw mut out).cast(),
                null_mut(),
            );
        }
        if !db.is_null() {
            sqlite3_close(db);
        }
    }
    out
}
unsafe fn active(path: &str) -> Option<bool> {
    let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let dev = en.GetDefaultAudioEndpoint(eRender, eConsole).ok()?;
    let mgr: IAudioSessionManager2 = dev.Activate(CLSCTX_ALL, None).ok()?;
    let list = mgr.GetSessionEnumerator().ok()?;
    for i in 0..list.GetCount().ok()? {
        let Ok(s) = list.GetSession(i) else { continue };
        if s.GetState().ok() != Some(AudioSessionStateActive) {
            continue;
        }
        let Ok(pid) = s
            .cast::<IAudioSessionControl2>()
            .and_then(|v| v.GetProcessId())
        else {
            continue;
        };
        let p = OpenProcess(0x1000, 0, pid);
        if p.is_null() {
            continue;
        }
        let mut buf = [0u16; 1024];
        let mut len = 1024;
        let ok = QueryFullProcessImageNameW(p, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(p);
        if ok != 0 && String::from_utf16_lossy(&buf[..len as usize]).to_lowercase() == path {
            return Some(true);
        }
    }
    Some(false)
}
pub fn snapshot() -> Option<(String, String, Track, bool)> {
    static LAST: std::sync::Mutex<Option<(u64, Track, bool)>> = std::sync::Mutex::new(None);
    let mut last = LAST.lock().ok()?;
    let (caption, playing) = unsafe {
        let h = FindWindowW(wide("OrpheusBrowserHost").as_ptr(), std::ptr::null());
        if h.is_null() {
            return None;
        }
        let path = exe_of(h);
        if Source::identify(&path) != Source::Netease {
            return None;
        }
        let mut b = [0u16; 1024];
        let n = GetWindowTextW(h, b.as_mut_ptr(), 1024);
        (
            String::from_utf16_lossy(&b[..n.max(0) as usize]),
            active(&path)?,
        )
    };
    let (start, v) = latest()?;
    let title = v["name"].as_str()?;
    let artist = v["artists"]
        .as_array()?
        .iter()
        .filter_map(|x| x["name"].as_str())
        .collect::<Vec<_>>()
        .join("/");
    if title.is_empty() || artist.is_empty() || !caption.starts_with(&format!("{title} - ")) {
        return None;
    }
    let total = v["duration"].as_u64()?;
    let utc = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as u64;
    let key = key_of((start, title, &artist));
    let previous = last.as_ref().filter(|(k, _, _)| *k == key)
        .map(|(_, t, was)| (t, *was));
    let track = timeline(previous, playing, utc.saturating_sub(start), total, now());
    *last = Some((key, track.clone(), playing));
    Some((title.to_owned(), artist, track, playing))
}

// A paused client may predate the Dock process. Its caption still identifies
// the player, but wall-clock age cannot recover a paused or repeated song.
// A zero total suppresses both the progress bar and timed lyrics.
fn timeline(previous: Option<(&Track, bool)>, playing: bool, age: u64, total: u64, tick: u64) -> Track {
    let (position, total) = match previous {
        Some((t, was)) => (t.position(was), t.total),
        None if playing && age < total => (age, total),
        None => (0, 0),
    };
    Track { source: Source::Netease, position, total, tick, stale: false }
}

#[test]
fn island_player_restarts_without_a_reliable_clock() {
    for (playing, age) in [(false, 700), (true, 676000)] {
        let t = timeline(None, playing, age, 313000, 0);
        assert_eq!((t.source, t.stale, t.total), (Source::Netease, false, 0));
        let resumed = timeline(Some((&t, false)), true, age + 100, 0, 0);
        assert_eq!(resumed.total, 0);
    }
    let fresh = timeline(None, true, 1200, 313000, 0);
    assert_eq!((fresh.total, fresh.position), (313000, 1200));
    let paused = timeline(Some((&fresh, false)), false, 700000, 313000, 0);
    assert_eq!((paused.total, paused.position), (313000, 1200));
}

#[test]
#[ignore]
fn live_snapshot() {
    unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
            None,
            windows::Win32::System::Com::COINIT_MULTITHREADED,
        );
    }
    let (_, _, t, p) = snapshot().expect("no matching active NetEase window");
    eprintln!("playing={p}, position={}, duration={}", t.position, t.total);
    assert!(p && t.position < t.total);
}
