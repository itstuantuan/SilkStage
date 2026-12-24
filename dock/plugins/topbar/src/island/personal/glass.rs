use std::cell::RefCell;

// Frosted tint and a curved reflection at the lip. No desktop sampling or capture.
pub fn surface(px: &mut [u32], w: i32, h: i32, radius: f32, dark: bool) {
    type Layer = ((i32, i32, u32, bool), Vec<u32>);
    thread_local! {static LAYER: RefCell<Option<Layer>>=const{RefCell::new(None)};}
    let key = (w, h, radius.to_bits(), dark);
    if LAYER.with_borrow(|layer| {
        if let Some((_, saved)) = layer.as_ref().filter(|(k, _)| *k == key) {
            px.copy_from_slice(saved);
            true
        } else {
            false
        }
    }) {
        return;
    }
    let (fw, fh) = (w as f32, h as f32);
    let r = radius * 0.5;
    let base = if dark {
        [25.0, 30.0, 43.0]
    } else {
        [237.0, 245.0, 255.0]
    };
    for (y, row) in px.chunks_exact_mut(w as usize).enumerate() {
        let v = (y as f32 + 0.5) / fh;
        let iy = (y as f32 + 0.5 - fh * 0.5).abs() - (fh * 0.5 - r);
        for (x, p) in row.iter_mut().enumerate() {
            let u = (x as f32 + 0.5) / fw;
            let ix = (x as f32 + 0.5 - fw * 0.5).abs() - (fw * 0.5 - r);
            let edge = r - if ix > 0. && iy > 0. {
                (ix * ix + iy * iy).sqrt()
            } else {
                ix.max(iy)
            };
            let rim = (1.0 - edge / 2.1).clamp(0., 1.);
            let shine = (1.0 - (u + v * 0.26 - 0.21).abs() * 2.8).max(0.);
            let glow = (1.0 - v).powi(4) * (0.32 + 0.68 * shine) + 0.13 * shine;
            let lift = if dark {
                glow * 36.0 + rim * (88.0 - 56.0 * v)
            } else {
                glow * 21.0 + rim * (42.0 - 77.0 * v)
            };
            let tone =
                |i: usize| (base[i] + lift - ((u - 0.5).abs() * v * 10.0)).clamp(0., 255.) as u32;
            *p = (tone(0) << 16) | (tone(1) << 8) | tone(2);
        }
    }
    LAYER.set(Some((key, px.to_vec())));
}
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn blend(bg: u32, fg: u32, t: f32) -> u32 {
    let weight = (255. * t) as u32;
    let c = |s: u32| {
        ((((bg >> s) & 255) * (255 - weight) + ((fg >> s) & 255) * weight + 127) / 255) << s
    };
    c(0) | c(8) | c(16)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossfade_limits() {
        assert_eq!(blend(0x123456, 0xfafafa, smooth(-1.)), 0x123456);
        assert_eq!(blend(0x123456, 0xfafafa, smooth(2.)), 0xfafafa);
    }
}
