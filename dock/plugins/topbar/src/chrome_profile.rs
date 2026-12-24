//! Chrome may supply neither a badged window icon nor a relaunch resource.
//! Keep profiles separate and use Chrome's own locally generated taskbar icons.
use super::*;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum Profile {
    Default,
    Number(u32),
}

fn parse(name: &str) -> Option<Profile> {
    if name == "default" { return Some(Profile::Default); }
    let n = name.strip_prefix("profile")?.trim_start();
    if !n.bytes().all(|b| b.is_ascii_digit()) { return None; }
    n.parse().ok().map(Profile::Number)
}

fn profile(id: &str) -> Option<Profile> {
    let (prefix, name) = id.strip_prefix("chrome.")?.split_once(".userdata.")?;
    if prefix.is_empty() || !prefix.bytes().all(|b| b.is_ascii_alphanumeric()) { return None; }
    parse(name)
}

fn pick(pins: &[Pin], mine: &[usize], id: &str, wanted: Profile) -> Option<usize> {
    let mut generic = None;
    let mut explicit = None;
    for &i in mine {
        let p = &pins[i];
        if p.aumid == id { return Some(i); }
        if !p.aumid.is_empty() && p.aumid != "chrome" { continue; }
        let args = p.args.trim().to_ascii_lowercase();
        if args.is_empty() && wanted == Profile::Default {
            generic.get_or_insert(i);
        } else if args.strip_prefix("--profile-directory=").and_then(|s| parse(s.trim_matches('"'))) == Some(wanted) {
            explicit.get_or_insert(i);
        }
    }
    explicit.or(generic)
}

// None delegates non-profile windows (especially PWAs) to WinRust.
pub(super) fn resolve(pins: &[Pin], mine: &[usize], exe: &str, id: &str) -> Option<(Option<usize>, HICON)> {
    if !exe.ends_with(r"\chrome.exe") { return None; }
    let wanted = profile(id)?;
    let pin = pick(pins, mine, id, wanted);
    let icon = EXE_ICONS.with_borrow_mut(|icons| *icons.entry(format!("chrome-profile:{wanted:?}")).or_insert_with(|| {
        let Some(root) = std::env::var_os("LOCALAPPDATA") else { return null_mut() };
        let dir = match wanted {
            Profile::Default => "Default".into(),
            Profile::Number(n) => format!("Profile {n}"),
        };
        let file = PathBuf::from(root).join("Google/Chrome/User Data").join(dir).join("Google Profile.ico");
        unsafe { LoadImageW(null_mut(), wide(&file.to_string_lossy()).as_ptr(), IMAGE_ICON, icon_px(), icon_px(), LR_LOADFROMFILE) as HICON }
    }));
    Some((pin, icon))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pin(id: &str, args: &str) -> Pin {
        Pin { lnk: vec![], target: String::new(), args: args.into(), aumid: id.into(), icon: null_mut(), file_manager: false }
    }
    #[test]
    fn default_only_reuses_generic_pin() {
        let pins = [pin("chrome", "")];
        assert_eq!(pick(&pins, &[0], "chrome.abc.userdata.default", Profile::Default), Some(0));
        assert_eq!(pick(&pins, &[0], "chrome.abc.userdata.profile12", Profile::Number(12)), None);
    }
    #[test]
    fn explicit_shortcut_then_exact_id_take_priority() {
        let id = "chrome.abc.userdata.profile12";
        let pins = [pin("", ""), pin("chrome", "--profile-directory=\"Profile 12\""), pin(id, ""), pin("", "--profile-directory=Default")];
        assert_eq!(pick(&pins, &[0,1], id, Profile::Number(12)), Some(1));
        assert_eq!(pick(&pins, &[0,1,2], id, Profile::Number(12)), Some(2));
        assert_eq!(pick(&pins, &[0,3], "chrome.abc.userdata.default", Profile::Default), Some(3));
    }
    #[test]
    fn accepts_only_chrome_profile_ids() {
        assert_eq!(profile("chrome.abc123.userdata.default"), Some(Profile::Default));
        assert_eq!(profile("chrome.xyz.userdata.profile12"), Some(Profile::Number(12)));
        for id in ["msedge.abc.userdata.default", "chrome._crx_xyz", "chrome._crx_x.userdata.default", "chrome.x.userdata.profile../x", "chrome.abc.userdata.profile12.app"] {
            assert_eq!(profile(id), None);
        }
    }
}
