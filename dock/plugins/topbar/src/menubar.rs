//! The Dock owns one non-activating tray palette. It never reserves desktop space.
use super::*;

thread_local! {
 static STRIP: Cell<HWND> = const {Cell::new(null_mut())};
 static OVER: Cell<i32> = const {Cell::new(NONE)};
 static TIP_UP: Cell<bool> = const {Cell::new(false)};
 static OPEN_AT: Cell<u64> = const {Cell::new(0)};
}
pub(super) fn window() -> HWND {
    STRIP.get()
}
pub(super) fn on() -> bool {
    !window().is_null() && dock_glass::selected()
}
pub(super) fn showing_tip() -> bool {
    TIP_UP.get()
}
pub(super) unsafe fn visible() -> bool {
    on() && IsWindowVisible(window()) != 0
}
unsafe fn bounds() -> RECT {
    let mut r=RECT::default();
    GetWindowRect(window(), &mut r);
    r
}
pub(super) unsafe fn contains(x:i32,y:i32)->bool {
    let r=bounds();
    x>=r.left && x<r.right && y>=r.top && y<r.bottom
}
pub(super) unsafe fn above(h:i32) -> i32 {
    (bounds().top-sc(7)-h).max(sc(4))
}
pub(super) fn time_width() -> i32 {
    sc(56)
}

fn slots(width: i32, reserved: i32, island: i32, pitch: i32) -> usize {
    ((width / 2 - reserved - island) / pitch.max(1)).clamp(0, 85) as usize
}
pub(super) fn capacity() -> usize {
    // Preserve access via overflow when the island expands or space runs low.
    let sw = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let other = sc(14 + 24 + 32 * power_keys().len() as i32)
        + sys_w()
        + widgets::width()
        + ime_width()
        + time_width();
    slots(sw, other, sc(195), sc(24))
}
pub(super) fn drawer() -> Option<usize> {
    TAPPS.with_borrow(|t| t.iter().position(|i| !i.hidden && i.key == "deskfold.exe"))
}
pub(super) fn folder_width() -> i32 {
    if drawer().is_some() {
        icon_px() + sc(6)
    } else {
        0
    }
}
pub(super) fn button_width() -> i32 { icon_px()+sc(6) }
pub(super) fn drawer_width() -> i32 { folder_width()+favorites::width()+button_width() }
pub(super) unsafe fn drawer_click(left: bool) {
    let t = drawer()
        .and_then(|ix| TAPPS.with_borrow(|v| v.get(ix).map(|i| (i.hwnd, i.uid, i.cb, i.ver))));
    if let Some(t) = t {
        tray_click(t, left)
    }
}
// Keep hover neutral and show an open palette through reversed contrast.
unsafe fn draw_more(dc:HDC,cx:i32,mid:i32,active:bool,hover:f32) {
    let light=style().light();
    let paper=rgb(248,249,251);
    let graphite=rgb(42,45,51);
    let (ink,negative)=if light {(graphite,paper)} else {(paper,graphite)};
    let circle=|x:i32,r:i32|RECT{left:x-r,top:mid-r,right:x+r,bottom:mid+r};
    let r=sc(13);
    if active {
        fill(dc,circle(cx,r),ink,r*2);
    } else if hover>0.01 {
        fill(dc,circle(cx,r),mix(pal().bg,ink,0.105*hover),r*2);
    }
    let dot=sc(2).max(1);
    for x in [cx-sc(6),cx,cx+sc(6)] {
        fill(dc,circle(x,dot),if active {negative} else {ink},dot*2);
    }
}

pub(super) fn inset()->i32 {sc(5)}
pub(super) unsafe fn draw_drawer(dc: HDC, l: &Layout, mid: i32, hot: i32) {

    let x = l.apps.0 - sc(6);
    fill(
        dc,
        RECT {
            left: x,
            right: x + sc(1),
            top: mid - sc(11),
            bottom: mid + sc(11),
        },
        mix(pal().bg, pal().text, 0.36),
        0,
    );
    favorites::paint(dc,l,mid,hot);
    let cx = l.apps.1 - button_width()/2;
    draw_more(dc,cx,mid,visible(),ease(hv(POCKET, hot == POCKET)));
    let Some(ix)=drawer() else {return};
    let cx=l.apps.0+folder_width()/2;
    let r = icon_highlight(cx, mid, sc(16));
    glow(dc, DRAWER, hot == DRAWER, r, pal().bg, pal().hover, sc(8));
    TAPPS.with_borrow(|t| {
        let size = icon_px().min(sc(28));
        if !t[ix].icon.is_null() {
            icon_contrast::draw(dc, cx - size / 2, mid - size / 2, t[ix].icon, size);
        }
    });
}

/// Draw the compact system area on the lower Dock when the macOS-style menu
/// bar is enabled. The upper bar keeps the full tray, while the Dock exposes
/// the controls people reach for most often at its far right.
pub(super) unsafe fn draw_bottom_system(dc: HDC, l: &Layout, hot: i32, top: i32, bot: i32, bits:*mut u32, cr:RECT) {
    let [f_txt, _, f_glyph, f_bold] = bar_fonts();
    let mid = (top + bot) / 2;
    widgets::paint(dc, l.wid.0, top, bot);

    let tb = RECT { left: l.sys.0, top, right: l.sys.1, bottom: bot };
    let lang_width = sc(lang_slot());
    glow(dc, LANG, hot == LANG, RECT { left: tb.left, top, right: tb.left + lang_width, bottom: bot }, pal().bg, pal().hover, sc(7));
    SelectObject(dc, f_bold);


    let (tg, pg) = (hv(SYS_GRP, matches!(hot, WIFI_I | VOL_I | BAT_I) || fly::is_open(fly::Kind::Quick)), press_t(WIFI_I).max(press_t(VOL_I)).max(press_t(BAT_I)));
    let grp = RECT { left: tb.left + lang_width, top, right: tb.right, bottom: bot };
    if tg > 0.01 || pg > 0.0 {
        fill(dc, grp, mix(mix(pal().bg, pal().hover, tg), pal().accent, 0.5 * pg), sc(7));
    }
    SelectObject(dc, f_glyph);
    let (vol, muted) = VOL.get();
    let vg = if muted || vol == 0 { "\u{E74F}" } else if vol < 34 { "\u{E993}" } else if vol < 67 { "\u{E994}" } else { "\u{E995}" };
    let vx = tb.left + lang_width + sc(wifi_slot());
    text(dc, vg, RECT { left: vx, top, right: vx + sc(volume_slot()), bottom: bot }, if muted { BAD } else { pal().text }, DT_CENTER);

    let cb = RECT { left: l.clock.0, top, right: l.clock.1, bottom: bot };
    glow(dc, CLOCK, hot == CLOCK || fly::is_open(fly::Kind::Cal), cb, pal().bg, pal().hover, sc(7));
    let (tm, dt) = clock_texts();
    GdiFlush();
    let pixels=if bits.is_null(){&mut [][..]}else{std::slice::from_raw_parts_mut(bits,(cr.right*cr.bottom) as usize)};
    SelectObject(dc,f_bold);
    LANG_LABEL.with_borrow(|label| dock_type::draw(dc,pixels,cr.right,0,label,RECT{left:tb.left,top,right:tb.left+lang_width,bottom:bot},pal().text));
    dock_type::draw(dc,pixels,cr.right,1,&tm,RECT{bottom:mid+sc(1),..cb},pal().text);
    SelectObject(dc,f_txt);
    dock_type::draw(dc,pixels,cr.right,2,&dt,RECT{top:mid-sc(1),..cb},mix(pal().dim,pal().text,0.58));
}
pub(super) unsafe fn prepare() {
    if !dock_glass::selected() {
        close();
        return;
    }
    if on() {
        return;
    }
    let hi = GetModuleHandleW(null());
    let cl = wide("yolo_tray_palette");
    RegisterClassW(&WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: hi,
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: cl.as_ptr(),
        ..zeroed()
    });
    let h = CreateWindowExW(
        WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED,
        cl.as_ptr(),
        cl.as_ptr(),
        WS_POPUP,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        hi,
        null(),
    );
    if h.is_null() {
        return;
    }
    STRIP.set(h);
    // Per-pixel alpha supplies both the rim and the shadow, with no second DWM clip.
    let corner = 1i32;
    DwmSetWindowAttribute(h, 33, &corner as *const i32 as _, 4);
}
unsafe fn position() {
    let [left,_,right,_]=roam::bounds();
    let sw=right-left;
    let l=layout_for(sw,true);
    let width=(sw-l.apps.0+sc(12)+inset()).min(sw-sc(8));
    let height=sc(44)+2*inset();
    let bar=BAR.load(Relaxed) as HWND;
    let mut r=RECT::default();
    GetWindowRect(bar,&mut r);
    let x=(r.right-shadow_pad()-width+inset()).clamp(left+sc(4),right-width-sc(4));
    let y=if at_top(){r.bottom+sc(4)}else{r.top-height-sc(4)};
    let b=bounds();
    if (b.left,b.top,b.right-b.left,b.bottom-b.top)!=(x,y,width,height) {
        SetWindowPos(window(),HWND_TOPMOST,x,y,width,height,SWP_NOACTIVATE);
    }
}
unsafe fn dismiss() {
    if !visible(){return}
    let w=window();
    OVER.set(NONE);
    hide_tip(w);
    KillTimer(w,7);
    KillTimer(w,4);
    ShowWindow(w, SW_HIDE);
    if IsWindowVisible(TRAYFLY.get())!=0 { hide_tray_flyout(TRAYFLY.get()); }
    InvalidateRect(BAR.load(Relaxed) as HWND,null(),0);
}
pub(super) unsafe fn toggle() {
    if !on(){return}
    if visible(){dismiss();return}
    position();
    OPEN_AT.set(now_ms());
    ShowWindow(window(),SW_SHOWNOACTIVATE);
    SetTimer(window(),7,24,None);
    refresh();
}
pub(super) unsafe fn close() {
    let w = STRIP.replace(null_mut());
    if !w.is_null() {
        DestroyWindow(w);
    }
    OVER.set(NONE);
}
pub(super) unsafe fn visibility(fs: bool) {
    if fs {dismiss()}
}
pub(super) unsafe fn refresh() {
    if visible() {
        position();
        InvalidateRect(window(), null(), 0);
    }
}
pub(super) unsafe fn chevron_x() -> i32 {
    let r=bounds();
    r.left+layout_for(r.right-r.left, true).apps.0+sc(12)
}
unsafe fn paint_strip(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let wdc = BeginPaint(hwnd, &mut ps);
    let mut r: RECT = zeroed();
    GetClientRect(hwnd, &mut r);
    let (w, h) = (r.right, r.bottom);
    if w <= 0 || h <= 0 {
        EndPaint(hwnd, &ps);
        return;
    }
    let dc = CreateCompatibleDC(wdc);
    let (bitmap,bits) = paint::back_buffer(wdc,w,h,true);
    if bits.is_null() || dc.is_null() {
        if !bitmap.is_null(){DeleteObject(bitmap);}
        if !dc.is_null(){DeleteDC(dc);}
        EndPaint(hwnd,&ps);
        return;
    }
    let old = SelectObject(dc, bitmap);
    SetBkMode(dc, TRANSPARENT as i32);
    let [txt, _, _, bold] = bar_fonts();
    let of = SelectObject(dc, bold);
    let col = pal();
    fill(dc, r, col.bg, 0);
    let bg=paint::background(bits,w,h);
    let l = layout_for(w, true);
    let hot = OVER.get();
    let before = BUSY.replace(false);
    let (top, bot) = (h / 2 - sc(12), h / 2 + sc(12));
    SelectObject(dc, txt);
    paint::status_row(dc, r, &l, hot, top, bot);
    let cb = RECT {
        left: l.clock.0,
        top,
        right: l.clock.1,
        bottom: bot,
    };
    glow(dc, CLOCK, hot == CLOCK, cb, col.bg, col.hover, sc(7));
    let (_, dt) = clock_texts();
    SelectObject(dc, bold);
    text(dc, &dt, cb, col.text, DT_CENTER);
    paint::present(hwnd,wdc,dc,bits,&bg,r,222);
    SelectObject(dc, of);
    SelectObject(dc, old);
    DeleteObject(bitmap);
    DeleteDC(dc);
    EndPaint(hwnd, &ps);
    if BUSY.replace(before) {
        SetTimer(hwnd, 4, 16, None);
    } else {
        KillTimer(hwnd, 4);
    }
}
unsafe fn hit_at(x: i32) -> i32 {
    let r=bounds();
    let l = layout_for(r.right-r.left,true);
    if x >= l.apps.0 && x < l.clock.1 {
        status_hit(&l, x)
    } else {
        NONE
    }
}
unsafe extern "system" fn proc(w: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = (lp & 0xffff) as i16 as i32;
    match msg {
        WM_ERASEBKGND => return 1,
        WM_NCHITTEST => {
            let r=bounds();
            let y=(lp>>16) as i16 as i32;
            return if dock_glass::inside(x-r.left,y-r.top,r.right-r.left,r.bottom-r.top,inset()) {HTCLIENT as isize} else {HTTRANSPARENT as isize};
        }
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        WM_PAINT => paint_strip(w),
        WM_TIMER if wp == 7 => {
            let elapsed=now_ms().saturating_sub(OPEN_AT.get());
            if elapsed < 120 {return 0}
            let (x,y)=cursor();
            let down=|k| GetAsyncKeyState(k as i32)<0;
            let esc=down(VK_ESCAPE);
            let child=IsWindowVisible(TRAYFLY.get())!=0 || fly::any_open() || IsWindowVisible(FindWindowW(wide("#32768").as_ptr(),null()))!=0;
            if esc || (!child && !contains(x,y) && (down(VK_LBUTTON)||down(VK_RBUTTON)||down(VK_MBUTTON))) {
                dismiss();
            }
        }
        WM_TIMER if wp == 4 => {
            KillTimer(w, 4);
            refresh();
        }
        WM_MOUSEMOVE => {
            let mut tr = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: w,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut tr);
            let h = hit_at(x);
            if OVER.replace(h) != h {
                hide_tip(w);
                if h != NONE {
                    SetTimer(w, 2, 390, None);
                }
                refresh();
            }
        }
        WM_MOUSELEAVE => {
            OVER.set(NONE);
            hide_tip(w);
            refresh();
        }
        WM_TIMER if wp == 2 => {
            KillTimer(w, 2);
            let h = OVER.get();
            if h != NONE && !fly::any_open() {
                let (cx, _) = cursor();
                TIP_UP.set(true);
                show_tip(if h == 0 { "开始".into() } else { tip_text(h) }, cx);
                TIP_UP.set(false);
            }
        }
        WM_MOUSEWHEEL => {
            keys(&[if (wp >> 16) as i16 > 0 {
                VK_VOLUME_UP
            } else {
                VK_VOLUME_DOWN
            }]);
        }
        WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN => {
            hide_tip(w);
            thumbs::hide_preview();
            let h = hit_at(x);
            if h != NONE {
                press(h);
                click(h, msg == WM_LBUTTONDOWN, msg == WM_MBUTTONDOWN);
                if h!=TAPP && msg==WM_LBUTTONDOWN && !fly::any_open(){dismiss();}
                if fly::is_open(fly::Kind::Menu) {
                    let mut r = RECT::default();
                    GetWindowRect(w, &mut r);
                    fly::move_menu(r.left+x, r, at_top());
                }
                refresh();
            } else if msg == WM_RBUTTONDOWN {
                bar_settings();
            }
        }
        _ => return DefWindowProcW(w, msg, wp, lp),
    }
    0
}
#[test]
fn tray_capacity_reserves_space_for_controls() {
    for w in [800, 1024, 1280, 1440, 1920, 2560, 3840] {
        let n = slots(w, 276, 195, 24);
        assert!(n == 0 || w / 2 >= 276 + 195 + 24 * n as i32);
    }
}

#[test]
fn palette_edges_have_partial_coverage_at_fractional_dpi() {
    for scale in [1.0,1.25,1.5,1.75,2.0] {
        let pad=(5.0*scale) as usize;
        let w=(356.0*scale) as usize;
        let h=(44.0*scale) as usize+2*pad;
        let mut pixels=vec![0xdeadadad;w*h];
        dock_glass::ends(&mut pixels,w,h,pad);
        assert_eq!(pixels[0],0);
        assert_eq!(pixels[(h/2)*w+w/2],0xdeadadad);
        let mut soft=0;
        for row in pixels.chunks_exact(w) {
            assert!(row.iter().eq(row.iter().rev()));
            soft+=row[..h/2].iter().filter(|&&p| (69..222).contains(&(p>>24))).count();
        }
        assert!(soft>h/3,"hard corner at {scale}");
    }
}
