use super::*;

// The capsule keeps its own layout, hit testing, tray and shadow. Only its material
// is shared with Oxid. Never swap a user's saved theme for a GPU setting.
thread_local! {
    static ENABLED: Cell<bool> = Cell::new(std::fs::read_to_string(appdata_file("capsule-glass.txt"))
        .is_ok_and(|s| s.trim() == "1"));
}

pub(super) fn selected() -> bool { style() == Style::Dock && dock() }

pub(super) fn enabled() -> bool { selected() && ENABLED.get() && i18n::style::glass_cfg().liquid }

pub(super) fn toggle() {
    let next = !ENABLED.get();
    if std::fs::write(appdata_file("capsule-glass.txt"), if next { "1" } else { "0" }).is_ok() {
        ENABLED.set(next);
        let hwnd = BAR.load(Relaxed) as HWND;
        liquid::forget(hwnd);
        unsafe { InvalidateRect(hwnd, null(), 0); }
    }
}

// Only the inset body refracts. Drawing the glass out to the window boundary
// would put the bright rim in the transparent shadow, outside the visible pill.
pub(super) fn shape(w: i32, h: i32, pad: i32, margin: i32) -> [f32; 5] {
    let x = (margin + pad) as f32;
    let h = (h - pad * 2).max(1) as f32;
    [x, x, (w - pad * 2).max(1) as f32, h, h * 0.5]
}

#[test]
fn refracting_surface_tracks_shadow_inset() {
    for (w,h,pad,margin) in [(460,64,8,28), (930,96,12,42), (1440,128,16,56)] {
        let [x,y,width,height,r] = shape(w,h,pad,margin);
        assert_eq!(x + width, (margin+w-pad) as f32);
        assert_eq!(y + height, (margin+h-pad) as f32);
        assert_eq!(height, r * 2.);
        assert!(inside(pad,h/2,w,h,pad));
        assert!(!inside(pad-1,h/2,w,h,pad));
    }
}

// Cached with the background. Keep glyphs and application icons above the film.
pub(super) unsafe fn surface(dc: HDC, rect: RECT) {
    let h = rect.bottom;
    let base = pal().bg;
    for y in 0..h {
        let t = ((y - shadow_pad()) as f32 / (h - 2 * shadow_pad()).max(1) as f32).clamp(0., 1.);
        let body = mix(base, pal().accent, 0.028 + 0.035 * t);
        let tone = match y {
            0 => mix(base, 0xffffff, 0.69),
            _ if y == h - 1 => mix(base, 0, 0.23),
            _ => mix(
                body,
                0xffffff,
                0.115 * (1.0 - 2.0 * t).max(0.0).powi(2) + 0.06 * t.powi(8),
            ),
        };
        fill(
            dc,
            RECT {
                top: y,
                bottom: y + 1,
                ..rect
            },
            tone,
            0,
        );
    }
}

// Signed distance to the capsule edge in device pixels.
fn distance(x: f32, y: f32, w: f32, h: f32, pad: f32) -> f32 {
    let half = h * 0.5;
    let dx = (half - x.min(w - x)).max(0.);
    let dy = y - half;
    (dx * dx + dy * dy).sqrt() - (half - pad)
}

pub(super) fn inside(x: i32, y: i32, w: i32, h: i32, pad: i32) -> bool {
    distance(
        x as f32 + 0.5,
        y as f32 + 0.5,
        w as f32,
        h as f32,
        pad as f32,
    ) <= 0.
}

// Only the perimeter needs shading. Use a single lookup per horizontal span.
fn edge(c: u32, d: f32, lower: bool, pad: f32) -> u32 {
    if d < -2.0 {
        return c;
    }
    let cover = (0.5 - d).clamp(0., 1.);
    let fade = (1. - d.max(0.) / pad.max(1.)).clamp(0., 1.);
    let shadow = if lower { 68. } else { 26. } * fade * fade;
    let mut b = c.to_le_bytes();
    let shine = (1.6 + d).clamp(0., 1.) * if lower { 0.30 } else { 0.78 };
    let a = b[3] as f32;
    for ch in &mut b[..3] {
        *ch = ((*ch as f32 * (1. - shine) + a * shine) * cover) as u8;
    }
    b[3] = (a * cover + shadow * (1. - cover)) as u8;
    u32::from_le_bytes(b)
}

pub(super) fn ends(px: &mut [u32], w: usize, h: usize, pad: usize) {
    if h < 2 || w < h || px.len() != w * h || h <= 2 * pad {
        return;
    }
    let cap = h.div_ceil(2);
    for (y, row) in px.chunks_exact_mut(w).enumerate() {
        let lower = y >= h / 2;
        let dist = |x: usize| {
            distance(
                x as f32 + 0.5,
                y as f32 + 0.5,
                w as f32,
                h as f32,
                pad as f32,
            )
        };
        let d = dist(cap);
        if d >= -2. && w > 2 * cap {
            let middle = &mut row[cap..w - cap];
            if d >= 0.5 {
                middle.fill(edge(0, d, lower, pad as f32));
            } else {
                for p in middle {
                    *p = edge(*p, d, lower, pad as f32);
                }
            }
        }
        for x in 0..cap {
            let d = dist(x);
            if d < -2. {
                break;
            }
            for i in [x, w - 1 - x] {
                row[i] = edge(row[i], d, lower, pad as f32);
            }
        }
    }
}

#[test]
fn shadow_is_soft_and_does_not_accept_clicks() {
    let mut px = vec![0xaa888888; 180 * 64];
    ends(&mut px, 180, 64, 8);
    assert!(!inside(90, 60, 180, 64, 8));
    assert!(inside(90, 32, 180, 64, 8));
    assert_eq!(px[0], 0);
    assert!(px[60 * 180 + 90] >> 24 > 0);
    assert!(px[57 * 180 + 90] >> 24 > px[60 * 180 + 90] >> 24);
}
#[test]
fn capsule_keeps_the_center_and_clears_the_corners() {
    let mut px = vec![0xa0808080; 120 * 41];
    ends(&mut px, 120, 41, 8);
    assert_eq!(px[0], 0);
    for (y, row) in px.chunks_exact(120).enumerate() {
        // The inner area is untouched; outer rows belong to the soft shadow and rim.
        if (10..31).contains(&y) {
            assert_eq!(row[60], 0xa0808080);
        } else if y < 8 || y >= 33 {
            assert!(row[60] >> 24 < 0xa0);
        }
        assert!(row.iter().eq(row.iter().rev()));
        for p in row {
            let b = p.to_le_bytes();
            assert!(b[0] <= b[3]);
        }
    }
}

thread_local! {
    static CONTENT: Cell<i32> = const { Cell::new(0) };
}

pub(super) fn width(screen: i32) -> i32 {
    CONTENT.get().clamp(1, screen.max(1))
}

fn fit(screen: i32, fixed: i32, slots: i32, pitch: i32, gap: i32) -> i32 {
    (fixed + slots.max(1) * (pitch + gap) - gap).min(screen)
}

// Measure outside the animation and mouse paths. layout() accounts for the
// current tray selection, widgets, language, power, battery and clock.
pub(super) unsafe fn measure() -> bool {
    if !dock() || mac_dock() {
        CONTENT.set(0);
        return false;
    }
    let [left,_,right,_]=roam::bounds();
    let screen = right-left;
    let l = layout(screen);
    let right = screen - l.apps.0;
    let gear = if opt(Opt::NoGear) == 0 {
        sc(GEAR_X.1 + 6)
    } else {
        0
    };
    let n = primary_n() as i32 + l.lead;
    let pitch = icon_px() + 2 * sc(8);
    let fixed = right + gear + sc(18) + shadow_pad() + tray_gap();
    let mut w = fit(screen, fixed, n, pitch, l.gap);
    if show_labels() {
        let extra: i32 = l.btn_w.iter().map(|&bw| (bw - pitch).max(0)).sum();
        w = (w + extra).min(screen);
    }
    CONTENT.replace(w) != w
}

#[test]
fn dock_grows_one_slot_at_a_time() {
    assert_eq!(fit(2560, 360, 14, 40, 4), 972);
    assert_eq!(fit(2560, 360, 15, 40, 4), 1016);
    assert_eq!(fit(900, 360, 15, 40, 4), 900);
    assert_eq!(fit(2560, 384, 14, 40, 4), 996);
}
