use super::*;

unsafe fn badge(dc: HDC, m: &Media, x: i32, y: i32, d: i32, _fonts: &Fonts, accent: u32) {
    let (key, file) = match m.track.source {
        Source::Qq => (
            "qqmusic.exe",
            r"C:\Program Files (x86)\Tencent\QQMusic\QQMusic.exe",
        ),
        Source::Netease => (
            "cloudmusic.exe",
            r"C:\Program Files\NetEase\CloudMusic\cloudmusic.exe",
        ),
        _ => ("", ""),
    };
    if !key.is_empty() {
        thread_local! {static ICONS:Cell<[Option<HICON>;2]>=const{Cell::new([None,None])};}
        let i = (m.track.source == Source::Qq) as usize;
        let mut icons = ICONS.get();
        let icon = *icons[i].get_or_insert_with(|| item_icon(file, sc(36)));
        ICONS.set(icons);
        if !icon.is_null() && DrawIconEx(dc, x, y, icon, d, d, 0, null_mut(), DI_NORMAL) != 0 {
            return;
        }
        if TAPPS.with_borrow(|apps| {
            apps.iter()
                .find(|a| a.key.eq_ignore_ascii_case(key) && !a.icon.is_null())
                .is_some_and(|a| DrawIconEx(dc, x, y, a.icon, d, d, 0, null_mut(), DI_NORMAL) != 0)
        }) {
            return;
        }
    }
    for (f, c) in [
        (1., accent),
        (0.77, pal().bg),
        (0.37, accent),
        (0.13, pal().bg),
    ] {
        let size = d as f32 * f;
        let pad = (d as f32 - size) / 2.;
        gp_rounded(
            dc,
            x as f32 + pad,
            y as f32 + pad,
            size,
            size,
            size,
            false,
            0xff000000 | dib(c),
        );
    }
}

fn mmss(ms: u64) -> String {
    format!("{}:{:02}", ms / 60000, ms / 1000 % 60)
}

// The small and large arrangements fade through the same surface as the spring moves.
// Drawing and hit testing share the host's media_buttons geometry.
pub(in crate::custom_island) unsafe fn paint(
    dc: HDC,
    w: i32,
    h: i32,
    m: &Media,
    fonts: &Fonts,
    phase: f32,
    hot: i32,
    px: &mut [u32],
    surface: &[u32],
) {
    let progress = ((h - sc(36)) as f32 / sc(116) as f32).clamp(0., 1.);
    let large = progress > 0.42;
    let opacity = if large {
        glass::smooth((progress - 0.42) / 0.50)
    } else {
        1. - glass::smooth(progress / 0.42)
    };
    let dark = !style().light();
    let (ink, dim, accent) = if dark {
        (rgb(250, 251, 255), rgb(192, 204, 222), rgb(120, 200, 255))
    } else {
        (rgb(17, 29, 49), rgb(65, 83, 108), rgb(10, 94, 198))
    };
    let track = &m.track;
    let line = if prefs().lyrics {
        lyrics::current(m)
    } else {
        None
    };
    let mid = h / 2;
    let title = if m.title.is_empty() { "♫" } else { &m.title };
    let rect = |x: i32, y: i32, r: i32, b: i32| RECT {
        left: sc(x),
        top: sc(y),
        right: w - sc(r),
        bottom: sc(b),
    };
    if !large {
        badge(dc, m, sc(11), mid - sc(10), sc(20), fonts, accent);
        SelectObject(dc, fonts.semi);
        motion::label(
            dc,
            line.as_ref().map_or(title, |l| l.text.as_str()),
            RECT {
                left: sc(39),
                right: w - sc(99),
                top: 0,
                bottom: h,
            },
            ink,
            dim,
            line.as_ref(),
            phase,
        );
        motion::wave(dc, w - sc(91), mid, phase, accent, m.playing);
        let edge = w - sc(62);
        round_fill(dc, RECT{left:edge,top:mid-sc(7),right:edge+sc(1).max(1),bottom:mid+sc(7)},mix(ink,pal().bg,0.75),1.);
        SelectObject(dc, fonts.small);
        text(dc, &clock_texts().0, RECT{left:edge+sc(3),top:0,right:w-sc(9),bottom:h},ink,DT_CENTER);
    } else {
        let shift = sc(8) - ((1. - progress) * sc(8) as f32) as i32;
        // Balance visible ink, not the empty box formerly occupied by a 40-DIP control.
        let label_only = !crate::music_target::supports(m);
        let top = sc(if label_only { 7 } else { 10 }) + shift;
        let (line_y, rail_y) = if label_only { (75, 101) } else { (70, 86) };
        badge(dc, m, sc(21), top, sc(36), fonts, accent);
        SelectObject(dc, fonts.title);
        text(
            dc,
            title,
            RECT {
                left: sc(68),
                right: w - sc(96),
                top: top - sc(2),
                bottom: top + sc(19),
            },
            ink,
            DT_LEFT,
        );
        SelectObject(dc, fonts.small);
        text(
            dc,
            &m.artist,
            RECT {
                left: sc(68),
                right: w - sc(96),
                top: top + sc(19),
                bottom: top + sc(37),
            },
            dim,
            DT_LEFT,
        );
        if m.playing {
            motion::wave(dc, w - sc(88), top + sc(18), phase, accent, true)
        }
        text(dc,&clock_texts().0,RECT{left:w-sc(65),top,right:w-sc(15),bottom:top+sc(36)},ink,DT_CENTER);
        let pos = track.position(m.playing);
        if let Some(lyric) = line {
            SelectObject(dc, fonts.semi);
            motion::label(
                dc,
                &lyric.text,
                rect(20, line_y - 13, 20, line_y + 13),
                ink,
                dim,
                Some(&lyric),
                phase,
            );
        } else {
            SelectObject(dc, fonts.small);
            let source = if label_only {
                "暂无同步歌词"
            } else {
                match track.source {
                    Source::Qq => "QQ 音乐",
                    Source::Netease => "网易云音乐",
                    _ => "媒体播放",
                }
            };
            text(
                dc,
                source,
                rect(20, line_y - 13, 20, line_y + 13),
                dim,
                DT_CENTER,
            );
        }
        if track.total > 0 {
            let rail = rect(24, rail_y, 24, rail_y + 3);
            round_fill(dc, rail, mix(ink, pal().bg, 0.83), sc(3) as f32);
            let len = ((rail.right - rail.left) as f64 * pos as f64 / track.total as f64) as i32;
            if len > 0 {
                round_fill(
                    dc,
                    RECT {
                        right: rail.left + len,
                        ..rail
                    },
                    accent,
                    sc(3).min(len) as f32,
                )
            }
        }
        if h >= sc(148) {
            let cy = h - sc(if label_only { 22 } else { 38 });
            SelectObject(dc, fonts.small);
            if track.total > 0 {
                text(
                    dc,
                    &mmss(pos),
                    RECT {
                        left: sc(24),
                        top: cy - sc(11),
                        right: w / 2 - sc(76),
                        bottom: cy + sc(11),
                    },
                    dim,
                    DT_LEFT,
                );
                text(
                    dc,
                    &mmss(track.total),
                    RECT {
                        left: w / 2 + sc(76),
                        top: cy - sc(11),
                        right: w - sc(24),
                        bottom: cy + sc(11),
                    },
                    dim,
                    DT_RIGHT,
                );
            }
            if !label_only {
                SelectObject(dc, fonts.glyph);
                for (i, r) in media_buttons(w, h).into_iter().enumerate() {
                    let hovered = hot == i as i32;
                    if i == 1 || hovered {
                        round_fill(
                            dc,
                            r,
                            if i == 1 {
                                mix(ink, accent, if hovered { 0.62 } else { 0. })
                            } else {
                                mix(pal().bg, ink, 0.12)
                            },
                            (r.bottom - r.top) as f32,
                        );
                    }
                    let symbol = match i {
                        0 => "\u{E892}",
                        2 => "\u{E893}",
                        _ if m.playing => "\u{E769}",
                        _ => "\u{E768}",
                    };
                    text(
                        dc,
                        symbol,
                        r,
                        if i == 1 { pal().bg } else { ink },
                        DT_CENTER,
                    );
                }
            }
        }
    }
    GdiFlush();
    if opacity < 1. {
        for (p, &bg) in px.iter_mut().zip(surface) {
            *p = glass::blend(bg, *p, opacity);
        }
    }
}
