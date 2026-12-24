//! topbar: pinned apps: load, pin, unpin, drop a file on the bar.
//! (split out of main.rs; shares its items through `super::*`).

use super::*;

/// Taskbar pins the user removed from our bar: Windows still lists them in `FavoritesResolve`, they must not come back.
pub(super) fn unpinned_file() -> PathBuf {
    appdata_file(r"topbar-taskband\unpinned.txt")
}

pub(super) fn key_line(k: &(String, String)) -> String {
    format!("{}|{}", k.0, k.1)
}

/// Windows keeps every taskbar pin, in order, as serialized shortcuts in `Taskband\FavoritesResolve` (also those with no
/// .lnk in the TaskBar folder: Steam, Chrome app shortcuts, #93). Each one is written out as a .lnk of our own, named by
/// target and arguments so the name stays the same between runs. Returns (key = target + args, file) in the taskbar's order.
pub(super) unsafe fn taskband_links() -> Vec<((String, String), PathBuf)> {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW};
    let mut n = 0u32;
    let (key, val) = (wide(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Taskband"), wide("FavoritesResolve"));
    if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), val.as_ptr(), RRF_RT_REG_BINARY, null_mut(), null_mut(), &mut n) != 0 || n == 0 {
        return vec![];
    }
    let mut blob = vec![0u8; n as usize];
    if RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), val.as_ptr(), RRF_RT_REG_BINARY, null_mut(), blob.as_mut_ptr().cast(), &mut n) != 0 {
        return vec![];
    }
    // every entry starts with the ShellLink header (size 0x4C + the shell link CLSID)
    const HEAD: [u8; 20] = [0x4C, 0, 0, 0, 0x01, 0x14, 0x02, 0, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46];
    let starts: Vec<usize> = (0..blob.len().saturating_sub(HEAD.len())).filter(|&i| blob[i..i + HEAD.len()] == HEAD).collect();
    let dir = appdata_file("topbar-taskband");
    let _ = std::fs::create_dir_all(&dir);
    // copies from an earlier run: a pin removed in Windows since must not linger
    std::fs::read_dir(&dir).into_iter().flatten().flatten().filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk"))).for_each(|e| {
        let _ = std::fs::remove_file(e.path());
    });
    let tmp = dir.join("tmp.lnk");
    let gone: Vec<String> = std::fs::read_to_string(unpinned_file()).unwrap_or_default().lines().map(str::to_string).collect();
    let mut out = vec![];
    for (k, &a) in starts.iter().enumerate() {
        let b = starts.get(k + 1).copied().unwrap_or(blob.len());
        if std::fs::write(&tmp, &blob[a..b]).is_err() {
            continue;
        }
        let key = pin_key(&wide(&tmp.to_string_lossy()));
        if key.0.is_empty() || gone.contains(&key_line(&key)) {
            continue;
        }
        // most entries point at a .lnk (the pin's own in the TaskBar folder, or one in ImplicitAppShortcuts for a browser
        // profile): that file is the pin; one whose file is gone (File Explorer replaced by rust-explorer) is no pin at all.
        // The unpinned list holds the resolved key (unpin() reads it from that same file), so it is checked after resolving.
        if key.0.ends_with(".lnk") {
            let real = PathBuf::from(&key.0);
            // A stale shell entry is not permission to recreate a shortcut in the user's profile.
            if !real.is_file() { continue; }
            let rk = pin_key(&wide(&real.to_string_lossy()));
            if !rk.0.is_empty() && !gone.contains(&key_line(&rk)) {
                out.push((rk, real));
            }
            continue;
        }
        // a readable, stable file name: the exe's name (or the app id's) plus a hash of the whole key
        let base = key.0.strip_prefix("aumid:").unwrap_or_else(|| std::path::Path::new(&key.0).file_stem().and_then(|s| s.to_str()).unwrap_or(""));
        let stem: String = base.chars().map(|c| if c.is_alphanumeric() || "._-".contains(c) { c } else { '_' }).take(40).collect();
        let h = key_line(&key).bytes().fold(5381u32, |h, c| h.wrapping_mul(33) ^ c as u32);
        let file = dir.join(format!("{stem}-{h:08x}.lnk"));
        if std::fs::copy(&tmp, &file).is_ok() {
            out.push((key, file));
        }
    }
    let _ = std::fs::remove_file(tmp);
    out
}

/// Pinned apps (the .lnk files Windows keeps for the taskbar) with their icons and target exe.
pub(super) unsafe fn load_pins() {
    let Some(appdata) = std::env::var_os("APPDATA") else { return };
    let replacement = i18n::replacement_file_manager();
    file_manager::INSTALLED.set(replacement.clone());
    PINS.with_borrow_mut(|pins| pins.drain(..).for_each(|p| { DestroyIcon(p.icon); }));
    let dir = PathBuf::from(appdata).join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar");
    let mut files: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))).collect();
    files.sort();
    let removed = std::fs::read_to_string(unpinned_file()).unwrap_or_default();
    files.sort_by_key(|f| std::cmp::Reverse(lnk_uses(f))); // most used first (stable: ties stay alphabetical)
    // the Windows taskbar's own order (#90) and the pins that have no file in the folder (#93)
    let fav = taskband_links();
    let key_of = |f: &PathBuf| pin_key(&wide(&f.to_string_lossy()));
    let mut keys: Vec<_> = files.iter().map(key_of).collect();
    // Explicit pins made by this Dock live separately from Windows' pins.
    let mut own: Vec<_> = std::fs::read_dir(pin_dir()).into_iter().flatten().flatten()
        .map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))).collect();
    own.sort();
    for f in own {
        let k = key_of(&f);
        if !k.0.is_empty() && !keys.contains(&k) {
            keys.push(k);
            files.push(f);
        }
    }
    for (k, f) in &fav {
        if !keys.contains(k) {
            keys.push(k.clone());
            files.push(f.clone());
        }
    }
    let at: HashMap<PathBuf, usize> = files.iter().cloned().zip(&keys).map(|(f, k)| (f, fav.iter().position(|(fk, _)| fk == k).unwrap_or(usize::MAX))).collect();
    // Explorer's TaskBar directory bypasses the FavoritesResolve filter. Filter the union.
    let mut files: Vec<_> = files.into_iter().zip(keys).filter_map(|(f, k)| (!pin_removed(&removed, &k)).then_some(f)).collect();
    files.sort_by_key(|f| at[f]); // stable: pins the taskbar does not list keep the most-used order, after the listed ones
    // an order the user set (Move left / right) wins; pins not in it keep the order above, after the listed ones
    let order: Vec<String> = std::fs::read_to_string(pin_order_file()).unwrap_or_default().lines().map(|l| l.to_lowercase()).collect();
    files.sort_by_key(|f| order.iter().position(|n| *n == f.file_name().unwrap_or_default().to_string_lossy().to_lowercase()).unwrap_or(usize::MAX));
    let suppressed = removed.lines().any(|s| s == file_manager::UNPINNED);
    PINS.set(load_pin_files(files, replacement.as_deref(), suppressed));
    // topbar-taskband\pins.log: one line per pin, problems marked, so a blank icon or a dead pin shows up without looking at the bar
    let log: String = PINS.with_borrow(|p| p.iter().map(|x| format!("{}{} | {} {}\n", if x.icon.is_null() { "NO-ICON " } else { "" }, if !x.target.is_empty() && !std::path::Path::new(&x.target).exists() { "MISSING-TARGET" } else { "ok" }, x.target, x.args)).collect());
    let _ = std::fs::write(appdata_file(r"topbar-taskband\pins.log"), log);
    // once: a File Explorer pin for a new install, unless the user's original pin already fills that slot
    let marker = appdata_file("topbar-explorer-pin.txt");
    if let Some(rx) = i18n::file_manager().filter(|_| !marker.exists()) {
        if !suppressed && !PINS.with_borrow(|pins| pins.iter().any(|p| p.file_manager)) {
            pin_exe(&rx.to_string_lossy(), "");
        }
        let _ = std::fs::write(marker, "1");
    }
}

pub(super) unsafe fn load_pin_files(files: Vec<PathBuf>, replacement: Option<&std::path::Path>, mut manager_seen: bool) -> Vec<Pin> {
    let mut pins = Vec::new();
    for f in files {
        let lnk = wide(&f.to_string_lossy());
        let target = lnk_target(&lnk);
        let args = lnk_args(&lnk);
        let aumid = lnk_aumid(&lnk).to_lowercase();
        if let Some(rx) = replacement.filter(|rx| file_manager::is_alias(Some(&lnk), &target, &args, &aumid, rx)) {
            if !manager_seen {
                let target = rx.to_string_lossy().into_owned();
                let icon = lnk_icon(&wide(&target), &target);
                pins.push(Pin { lnk, target: target.to_lowercase(), args, aumid, icon, file_manager: true });
                manager_seen = true;
            }
        } else {
            let target = fix_msix_pin(&lnk, &target).unwrap_or(target);
            let icon = lnk_icon(&lnk, &target);
            pins.push(Pin { lnk, target, args, aumid, icon, file_manager: false });
        }
    }
    pins
}

/// The exe the File Explorer pin stands for (lower-case): its icon location, "%windir%\explorer.exe".
pub(super) fn file_explorer_exe() -> String {
    expand_env(r"%windir%\explorer.exe").to_lowercase()
}

/// Keep the original pin matching for standalone installs that do not replace the Windows shell.
pub(super) fn as_pinned_exe(exe: &str, explorer: &str, explorer_pinned: bool) -> String {
    if explorer_pinned && exe.ends_with(r"\rust-explorer\rust-explorer.exe") { explorer.to_string() } else { exe.to_string() }
}

/// `...\app-1.0.9001\discord.exe` without the version folder: Squirrel apps (Discord, Slack...) move on every update.
pub(super) fn unversioned(exe: &str) -> String {
    exe.split('\\').filter(|p| !p.strip_prefix("app-").is_some_and(|v| v.starts_with(|c: char| c.is_ascii_digit()))).collect::<Vec<_>>().join(r"\")
}

/// A window of `exe` (with AppUserModelID `id`) belongs to a pin of another exe (#198): the same AppUserModelID, a pin of
/// Squirrel's launcher (`Update.exe --processStart App.exe`) or of an older version folder. All lower-case but `args`.
pub(super) fn pin_of_other_exe(target: &str, args: &str, aumid: &str, exe: &str, id: &str) -> bool {
    if !aumid.is_empty() && aumid == id {
        return true;
    }
    let args = args.to_lowercase();
    if let (Some(dir), Some(at)) = (target.strip_suffix(r"\update.exe"), args.find("--processstart")) {
        let name = args[at + "--processstart".len()..].trim_start_matches(['=', ' ', '"']).split(['"', ' ']).next().unwrap_or("");
        return !name.is_empty() && exe.strip_prefix(dir).is_some_and(|r| r.starts_with('\\') && r.rsplit('\\').next() == Some(name));
    }
    !exe.is_empty() && unversioned(target) == unversioned(exe)
}

pub(super) fn pin_dir() -> PathBuf {
    // Older builds stored transient links here under a mirror of the Explorer path.
    // Never import those stale command lines as user-selected pins.
    appdata_file(r"topbar-taskband\local")
}

fn pin_removed(text: &str, key: &(String, String)) -> bool {
    let line = key_line(key);
    !key.0.is_empty() && text.lines().any(|s| s == line)
}

fn record_unpin(text: &str, key: &(String, String)) -> String {
    let line = key_line(key);
    let mut result: String = text.lines().filter(|s| *s != line).map(|s| format!("{s}\n")).collect();
    result.push_str(&line);
    result.push('\n');
    result
}

#[cfg(test)]
mod pin_restore {
    use super::*;
    #[test]
    fn stale_link_and_duplicate_records_stay_hidden() {
        let k = (r"c:\programs\gone.exe".to_owned(), String::new());
        let t = record_unpin("keep|\r\n", &k);
        let twice = record_unpin(&format!("{t}{}\n", key_line(&k)), &k);
        assert_eq!(t, twice);
        assert!(pin_removed(&twice, &k));
        assert!(twice.starts_with("keep|\n"));
    }
    #[test]
    fn removing_one_profile_does_not_hide_another() {
        let k = ("browser.exe".to_owned(), "profile a".to_owned());
        let text = record_unpin("", &k);
        assert!(!pin_removed(&text, &(k.0.clone(), "profile b".into())));
        assert!(pin_removed(&text, &k));
        assert!(!pin_removed("", &k));
    }
}

pub(super) fn set_manager_unpinned(unpin: bool) -> bool {
    let file = unpinned_file();
    let text = std::fs::read_to_string(&file).unwrap_or_default();
    if text.lines().any(|l| l == file_manager::UNPINNED) == unpin {
        return false;
    }
    let mut text: String = text.lines().filter(|l| *l != file_manager::UNPINNED).map(|l| format!("{l}\n")).collect();
    if unpin { text.push_str(file_manager::UNPINNED); text.push('\n'); }
    std::fs::create_dir_all(appdata_file("topbar-taskband")).is_ok() && std::fs::write(file, text).is_ok()
}

pub(super) unsafe fn unpin(i: usize) {
    let Some(p) = PINS.with_borrow_mut(|p| (i < p.len()).then(|| p.remove(i))) else { return };
    if p.file_manager {
        // Leave the original shortcuts usable in Windows and if replacement is disabled.
        if set_manager_unpinned(true) { DestroyIcon(p.icon); }
        else { PINS.with_borrow_mut(|pins| pins.insert(i, p)); }
        return;
    }
    let n = p.lnk.iter().position(|&c| c == 0).unwrap_or(p.lnk.len());
    let key = pin_key(&p.lnk);
    let path = PathBuf::from(String::from_utf16_lossy(&p.lnk[..n]));
    let owned = path.parent() == Some(pin_dir().as_path());
    let saved = if key.0.is_empty() {
        owned
    } else {
        let old = std::fs::read_to_string(unpinned_file()).unwrap_or_default();
        std::fs::create_dir_all(appdata_file("topbar-taskband")).is_ok()
            && std::fs::write(unpinned_file(), record_unpin(&old, &key)).is_ok()
    };
    if !saved {
        PINS.with_borrow_mut(|pins| pins.insert(i, p));
        return;
    }
    if owned { let _ = std::fs::remove_file(path); }
    save_pin_order();
    DestroyIcon(p.icon);
}

/// Arguments of a shortcut ("" if none).
pub(super) unsafe fn lnk_args(lnk: &[u16]) -> String {
    (|| -> Option<String> {
        let sl: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        sl.cast::<IPersistFile>().ok()?.Load(PCWSTR(lnk.as_ptr()), STGM(0)).ok()?;
        let mut b = [0u16; 2048];
        sl.GetArguments(&mut b).ok()?;
        Some(wstr_of(&b))
    })()
    .unwrap_or_default()
}

/// What a running process was started with, minus the exe (e.g. `--profile-directory="Profile 2"`).
pub(super) fn proc_args(pid: u32) -> String {
    if pid == 0 {
        return String::new();
    }
    // the PEB first (microseconds); WMI only for a process that cannot be opened for reading
    let cl = winrust_common::proc::cmdline(pid).or_else(|| wmi::string(r"root\cimv2", &format!("SELECT CommandLine FROM Win32_Process WHERE ProcessId={pid}"), "CommandLine"));
    let cl = cl.map(|c| c.trim().to_string()).unwrap_or_default();
    let rest = match cl.strip_prefix('"') {
        Some(r) => r.split_once('"').map_or("", |x| x.1),
        None => cl.split_once(' ').map_or("", |x| x.1),
    };
    rest.trim().to_string()
}

/// Pins an app: a shortcut to its exe (with `args`) in the folder where Windows keeps taskbar pins.
/// A dropped .lnk is copied as it is, so its arguments (browser profile) and icon stay. Already pinned (same target and
/// arguments) = nothing.
pub(super) unsafe fn pin_exe(path: &str, args: &str) {
    let mut is_lnk = path.to_lowercase().ends_with(".lnk");
    // targets are compared with exe_of(), which is lower-case
    let mut exe = if is_lnk { lnk_target(&wide(path)) } else { path.to_lowercase() };
    let args = if is_lnk { lnk_args(&wide(path)) } else { args.to_string() };
    let manager = file_manager::replacement().filter(|rx| {
        let lnk = is_lnk.then(|| wide(path));
        let aumid = lnk.as_deref().map_or_else(String::new, |lnk| lnk_aumid(lnk));
        file_manager::is_alias(lnk.as_deref(), &exe, &args, &aumid, rx)
    });
    if let Some(rx) = &manager {
        if set_manager_unpinned(false) { load_pins(); }
        if PINS.with_borrow(|p| p.iter().any(|p| p.file_manager)) { return; }
        exe = rx.to_string_lossy().to_lowercase();
        is_lnk = false;
    }
    let exe = exe.as_str();
    if exe.is_empty() || PINS.with_borrow(|p| p.iter().any(|p| p.target == exe && p.args == args)) {
        return;
    }
    let stem = std::path::Path::new(if is_lnk { path } else { exe }).file_stem().unwrap_or_default().to_string_lossy().to_string();
    let name: String = stem.chars().enumerate().map(|(i, c)| if i == 0 { c.to_ascii_uppercase() } else { c }).collect();
    let _ = std::fs::create_dir_all(pin_dir());
    // a free name: two pins of one exe with different arguments (two browser profiles) must not overwrite each other
    let Some(file) = (1..).map(|n| pin_dir().join(if n == 1 { format!("{name}.lnk") } else { format!("{name} ({n}).lnk") })).find(|p| !p.exists()) else { return };
    let lnk = wide(&file.to_string_lossy());
    let ok = if is_lnk && std::fs::copy(path, &file).is_ok() {
        Some(())
    } else {
        (|| -> Option<()> {
            let sl: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
            sl.SetPath(PCWSTR(wide(exe).as_ptr())).ok()?;
            if !args.is_empty() {
                sl.SetArguments(PCWSTR(wide(&args).as_ptr())).ok()?;
            }
            sl.cast::<IPersistFile>().ok()?.Save(PCWSTR(lnk.as_ptr()), true).ok()
        })()
    };
    if ok.is_some() {
        // pinned again: no longer on the unpinned list
        let line = key_line(&pin_key(&lnk));
        if let Ok(t) = std::fs::read_to_string(unpinned_file()) {
            let _ = std::fs::write(unpinned_file(), t.lines().filter(|l| *l != line).map(|l| format!("{l}\n")).collect::<String>());
        }
        let icon = lnk_icon(&lnk, exe);
        PINS.with_borrow_mut(|p| p.push(Pin { lnk, target: exe.to_string(), args, aumid: String::new(), icon, file_manager: manager.is_some() }));
        save_pin_order();
    }
}

/// Files dropped on the bar: on the Start button they are added to Start (the panel opens and the new row pulses),
/// anywhere else they are pinned to the bar.
pub(super) unsafe fn on_drop(hwnd: HWND, hd: HDROP) {
    let mut pt: POINT = zeroed();
    DragQueryPoint(hd, &mut pt);
    let n = DragQueryFileW(hd, u32::MAX, null_mut(), 0);
    let files: Vec<String> = (0..n)
        .map(|i| {
            let len = DragQueryFileW(hd, i, null_mut(), 0) as usize;
            let mut b = vec![0u16; len + 1];
            DragQueryFileW(hd, i, b.as_mut_ptr(), b.len() as u32);
            String::from_utf16_lossy(&b[..len])
        })
        .collect();
    DragFinish(hd);
    let h = hit(hwnd, pt.x, pt.y);
    press(if h == NONE { 0 } else { h });
    if h == 0 {
        let added: Vec<&String> = files.iter().filter(|f| fly::start_pin(f)).collect();
        let name = |p: &str| std::path::Path::new(p).file_stem().unwrap_or_default().to_string_lossy().to_string();
        if !fly::is_open(fly::Kind::Start) {
            fly::toggle(fly::Kind::Start);
        }
        fly::note(&match added.len() {
            0 => "Already in Start".to_string(),
            1 => format!("Added to Start: {}", name(added[0])),
            n => format!("Added {n} items to Start"),
        });
    } else {
        files.iter().for_each(|f| pin_exe(f, ""));
        refresh_buttons();
    }
    InvalidateRect(hwnd, null(), 0);
}
