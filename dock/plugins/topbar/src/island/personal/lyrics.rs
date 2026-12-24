//! Only QQ Music and NetEase sessions may request remote lyrics. All I/O stays off the window thread.
use super::Media;
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Instant,
};

type Lines = Vec<(u64, String)>;
struct Entry {
    key: u64,
    lines: Lines,
    checked: Instant,
    loading: bool,
}
static ACTIVE: Mutex<Option<Entry>> = Mutex::new(None);

fn stamp(t: &str) -> Option<u64> {
    let (m, s) = t.split_once(':')?;
    let (s, ms) = s.split_once('.').unwrap_or((s, "0"));
    let sec = s.parse::<u64>().ok()?;
    let min = m.parse::<u64>().ok()?;
    if min > 1440 || sec >= 60 || ms.len() > 3 || ms.is_empty() {
        return None;
    }
    Some((min * 60 + sec) * 1000 + ms.parse::<u64>().ok()? * 10u64.pow(3 - ms.len() as u32))
}
fn parse(lrc: &str) -> Lines {
    let mut out = vec![];
    let mut offset = 0i64;
    for line in lrc.trim_start_matches('\u{feff}').lines().take(6000) {
        let mut rest = line.trim();
        let mut stamps = Vec::new();
        while let Some((tag, tail)) = rest.strip_prefix('[').and_then(|s| s.split_once(']')) {
            if let Some(v) = tag.strip_prefix("offset:") {
                offset = v.trim().parse::<i64>().unwrap_or(0).clamp(-60000, 60000);
            }
            if let Some(ms) = stamp(tag) {
                stamps.push(ms)
            }
            rest = tail;
        }
        let text: String = rest.trim().chars().take(220).collect();
        for t in stamps.into_iter().take(8) {
            out.push((t, text.clone()));
        }
    }
    for (t, _) in &mut out {
        *t = t.saturating_add_signed(-offset);
    }
    out.sort_by_key(|x| x.0);
    out.dedup_by_key(|x| x.0);
    out
}
#[derive(Debug, PartialEq)]
pub(super) struct Cue {
    pub text: String,
    pub age: u64,
    pub span: u64,
}
fn at(lines: &Lines, ms: u64) -> Option<Cue> {
    let i = lines.partition_point(|v| v.0 <= ms).checked_sub(1)?;
    let (t, line) = &lines[i];
    (!line.is_empty() && ms - *t < 16000).then(|| Cue {
        text: line.clone(),
        age: ms - *t,
        span: lines.get(i + 1).map_or(5500, |next| next.0 - *t).min(16000),
    })
}
fn safe(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_control() && !r#"\/:*?"<>|"#.contains(*c))
        .take(90)
        .collect()
}
fn local(file: &Path) -> Option<Lines> {
    let mut buf = String::new();
    std::fs::File::open(file)
        .ok()?
        .take(512 * 1024)
        .read_to_string(&mut buf)
        .ok()?;
    let l = parse(&buf);
    (!l.is_empty()).then_some(l)
}
fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
fn matches_artist(a: &str, b: &str) -> bool {
    let norm = |v: &str| {
        v.replace(" & ", ",")
            .replace("/", ",")
            .split(",")
            .map(|s| s.trim().to_lowercase())
            .collect::<Vec<_>>()
    };
    norm(a) == norm(b)
        || (a.trim() == "许嵩"
            && matches!(
                b.trim().to_ascii_lowercase().as_str(),
                "vae xu" | "xu, song" | "xu, vae" | "vae" | "song xu"
            ))
}
fn fetch(artist: &str, title: &str, seconds: f64) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let url = format!(
        "https://lrclib.net/api/search?artist_name={}&track_name={}",
        encode(if artist.trim() == "许嵩" {
            "Vae Xu"
        } else {
            artist.split("/").next().unwrap_or(artist)
        }),
        encode(title)
    );
    let res = std::process::Command::new(r"C:\Windows\System32\curl.exe")
        .args([
            "-q",
            "--fail",
            "--silent",
            "--max-time",
            "9",
            "--max-filesize",
            "2097152",
            "-A",
            "WinRustPersonalIsland/1.0",
            &url,
        ])
        .creation_flags(0x08000000)
        .output()
        .ok()?;
    if !res.status.success() {
        return None;
    }
    let data: serde_json::Value = serde_json::from_slice(&res.stdout).ok()?;
    data.as_array()?
        .iter()
        .filter_map(|v| {
            let d = (v["duration"].as_f64()? - seconds).abs();
            let l = v["syncedLyrics"].as_str()?;
            (d <= 3.0
                && matches_artist(artist, v["artistName"].as_str()?)
                && v["trackName"]
                    .as_str()?
                    .trim()
                    .eq_ignore_ascii_case(title.trim())
                && !l.is_empty())
            .then_some((d, l))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|x| x.1.to_string())
}
fn load(artist: &str, title: &str, duration: u64, online: bool) -> Lines {
    let Some(base) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) else {
        return vec![];
    };
    let root = base.join("YoloDesktop").join(r"WinRust\Island");
    let name = format!("{} - {}.lrc", safe(artist), safe(title));
    let cache = root.join("Cache").join(format!(
        "{}-{}s.lrc",
        name.trim_end_matches(".lrc"),
        duration / 1000
    ));
    let mut dirs = vec![root.join("Lyrics")];
    if let Ok(paths) = std::fs::read_to_string(root.join("folders.txt")) {
        dirs.extend(
            paths
                .lines()
                .map(str::trim)
                .filter(|s| s.as_bytes().get(1) == Some(&b':') && !s.starts_with('\\'))
                .take(12)
                .map(PathBuf::from),
        );
    }
    for dir in dirs {
        for file in [&name, &format!("{} - {}.lrc", safe(title), safe(artist))] {
            if let Some(l) = local(&dir.join(file)) {
                return l;
            }
        }
    }
    if let Some(l) = local(&cache) {
        return l;
    }
    if !online
        || duration == 0
        || artist.is_empty()
        || title.is_empty()
        || artist.len() + title.len() > 512
    {
        return vec![];
    }
    let Some(raw) = fetch(artist, title, duration as f64 / 1000.0) else {
        return vec![];
    };
    let l = parse(&raw);
    if !l.is_empty() {
        let _ = std::fs::create_dir_all(root.join("Cache"));
        if let Ok(mut f) = std::fs::File::create_new(cache) {
            let _ = f.write_all(raw.as_bytes());
        }
    }
    l
}

pub(super) fn current(m: &Media) -> Option<Cue> {
    let t = &m.track;
    if t.source == super::Source::Other || t.total == 0 || m.title.is_empty() {
        return None;
    }
    let key = crate::key_of((&m.title, &m.artist, t.total / 1000));
    let mut slot = ACTIVE.lock().ok()?;
    if let Some(e) = slot.as_ref().filter(|e| e.key == key) {
        if e.loading || !e.lines.is_empty() || e.checked.elapsed().as_secs() < 300 {
            return at(&e.lines, t.position(m.playing));
        }
    }
    *slot = Some(Entry {
        key,
        lines: vec![],
        checked: Instant::now(),
        loading: true,
    });
    let (artist, title, duration) = (m.artist.clone(), m.title.clone(), t.total);
    std::thread::spawn(move || {
        let lines = load(&artist, &title, duration, super::prefs().online);
        if let Ok(mut g) = ACTIVE.lock()
            && let Some(entry) = g.as_mut().filter(|e| e.key == key)
        {
            entry.lines = lines;
            entry.loading = false;
        }
    });
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timestamps_and_seeking() {
        let lines = parse(
            "[offset:100]\n[00:01.2][00:03.000]one\n[00:02.04]two\n[00:04.0]\n[99:99]invalid",
        );
        assert_eq!(at(&lines, 1099), None);
        assert_eq!(
            at(&lines, 1100).as_ref().map(|v| v.text.as_str()),
            Some("one")
        );
        assert_eq!(
            at(&lines, 2900).as_ref().map(|v| v.text.as_str()),
            Some("one")
        );
        assert_eq!(
            at(&lines, 1940).as_ref().map(|v| v.text.as_str()),
            Some("two")
        );
        assert_eq!(at(&lines, 4000), None);
        assert_eq!(stamp("8888888888888888888:00"), None);
    }
    #[test]
    fn artist_aliases_do_not_relax_other_matches() {
        assert!(matches_artist("许嵩", "Vae Xu"));
        assert!(matches_artist("许嵩", "Xu, Song"));
        assert!(!matches_artist("许嵩", "Various Artists"));
        assert!(!matches_artist("Other", "Vae Xu"));
    }
    #[test]
    fn local_paths_do_not_accept_separators() {
        assert_eq!(safe("a/b:c\\d"), "abcd");
    }
}
