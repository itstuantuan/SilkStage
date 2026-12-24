use super::*;

fn scroll(age: u64, span: u64) -> f32 {
    let hold = (span / 6).min(480);
    glass::smooth(age.saturating_sub(hold) as f32 / span.saturating_sub(hold * 2).max(1) as f32)
}
pub(super) unsafe fn label(
    dc: HDC,
    s: &str,
    mut r: RECT,
    ink: u32,
    dim: u32,
    cue: Option<&lyrics::Cue>,
    phase: f32,
) {
    let a = wide(s);
    let flags = DT_SINGLELINE | DT_NOPREFIX;
    let mut bounds: RECT = zeroed();
    DrawTextW(dc, a.as_ptr(), -1, &mut bounds, flags | DT_CALCRECT);
    let excess = bounds.right - (r.right - r.left);
    let saved = SaveDC(dc);
    if saved == 0 {
        return;
    }
    IntersectClipRect(dc, r.left, r.top, r.right, r.bottom);
    let reveal = cue.map_or(1., |c| glass::smooth(c.age as f32 / 230.));
    let shift = ((1. - reveal) * sc(7) as f32).round() as i32;
    r.top += shift;
    r.bottom += shift;
    if excess > 0 {
        let span = 1600 + excess as u64 * 1000 / sc(38).max(1) as u64;
        let progress = cue.map_or_else(
            || {
                let t = (phase * 1000.) as u64 % (2 * span);
                scroll(t.min(2 * span - t), span)
            },
            |c| scroll(c.age, c.span),
        );
        r.left -= (excess as f32 * progress).round() as i32;
        r.right = r.left + bounds.right + 2;
    }
    SetTextColor(dc, mix(dim, ink, reveal));
    DrawTextW(
        dc,
        a.as_ptr(),
        -1,
        &mut r,
        flags | DT_VCENTER | if excess > 0 { DT_LEFT } else { DT_CENTER },
    );
    RestoreDC(dc, saved);
}
// These are playback indicators, independent of microphone and output samples.
fn pattern(t: f32, k: f32) -> f32 {
    let beat = std::f32::consts::TAU * (t % 24.) / 24.;
    let values = [
        0.50 + 0.32 * (beat * 25. - k * 1.35).sin() + 0.16 * (beat * 43. + k * 0.9).sin(),
        0.22 + 0.70 * (0.5 + 0.5 * (beat * 20. - (k - 2.).abs() * 1.12).cos()).powi(2),
        0.48 + 0.28 * (beat * (18. + k * 2.) + k * 1.63).sin() + 0.18 * (beat * 35. - k).cos(),
        0.15 + 0.79 * (0.5 + 0.5 * (beat * 14. + k * 1.22).cos()).powi(3),
    ];
    let stage = (t % 24.) / 6.;
    let i = stage as usize % 4;
    let f = glass::smooth((stage.fract() - 0.74) / 0.26);
    values[i] * (1. - f) + values[(i + 1) % 4] * f
}
fn jewel(t: f32, k: f32, light: bool) -> u32 {
    let colors = if light {
        [
            rgb(13, 107, 196),
            rgb(78, 81, 196),
            rgb(144, 68, 171),
            rgb(194, 64, 120),
            rgb(176, 91, 46),
            rgb(16, 128, 123),
        ]
    } else {
        [
            rgb(100, 194, 255),
            rgb(158, 159, 255),
            rgb(201, 153, 248),
            rgb(253, 148, 191),
            rgb(245, 190, 128),
            rgb(92, 217, 197),
        ]
    };
    let phase = ((t % 12.) * 0.5 + k * 0.48) % 6.;
    let i = phase as usize;
    mix(colors[i], colors[(i + 1) % 6], glass::smooth(phase.fract()))
}
#[test]
fn playback_loops_and_varies() {
    for k in 0..5 {
        let k = k as f32;
        assert_eq!(jewel(0., k, true), jewel(12., k, true));
        assert!((pattern(23.999, k) - pattern(0., k)).abs() < 0.03);
        for t in 0..240 {
            assert!((0.0..=1.0).contains(&pattern(t as f32 / 10., k)));
        }
    }
}
pub(super) unsafe fn wave(dc: HDC, x: i32, y: i32, t: f32, c: u32, playing: bool) {
    // Accelerate the visualizer only. Lyrics and marquee use real time.
    let t = t * 1.5;
    let unit = sc(20) as f32 / 20.;
    let light = style().light();
    for i in 0..5 {
        if !playing && i != 1 && i != 3 {
            continue;
        }
        let k = i as f32;
        let a = pattern(t, k);
        let c = if playing { jewel(t, k, light) } else { c };
        let h = unit
            * if playing {
                3. + a * (15. - (k - 2.).abs() * 3.)
            } else {
                11.
            };
        let w = unit * if playing { 2.35 } else { 2.9 };
        gp_rounded(
            dc,
            x as f32 + (2. + 4. * k) * unit - w / 2.,
            y as f32 - h / 2.,
            w,
            h,
            w,
            false,
            0xff000000 | dib(c),
        );
    }
}
#[test]
fn scrolling_holds_both_edges_and_stays_bounded() {
    assert_eq!(scroll(100, 4000), 0.);
    assert_eq!(scroll(2000, 4000), 0.5);
    assert_eq!(scroll(3800, 4000), 1.);
    assert_eq!(scroll(1, 1), 1.);
}
