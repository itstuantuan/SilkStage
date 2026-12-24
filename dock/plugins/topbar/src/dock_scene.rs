//! Dock geometry and background invalidation on the primary display.
use super::*;
use windows_sys::Win32::UI::HiDpi::*;

pub(super) const EARLY: usize = 45;
pub(super) const SETTLED: usize = 46;
pub(super) const RESCALE: usize = 47;
thread_local! {
    static QUEUED: Cell<bool> = const {Cell::new(false)};
    static LAST: Cell<u64> = const {Cell::new(0)};
    static UNDER: Cell<[isize; 5]> = const {Cell::new([0; 5])};
}

pub(super) unsafe fn native_pixels() {
    // Before COM, any helper window, and the shortcut/icon caches.
    if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

fn factor(dpi:u32)->Option<f32>{
    (72..=768).contains(&dpi).then_some(dpi as f32/96.)
}

pub(super) unsafe fn primary_scale() -> f32 {
    let mut x = 0;
    let mut y = 0;
    let [left,top,_,_]=roam::bounds();
    let primary = MonitorFromPoint(POINT{x:left,y:top},MONITOR_DEFAULTTOPRIMARY);
    GetDpiForMonitor(primary,MDT_EFFECTIVE_DPI,&mut x,&mut y);
    factor(x).unwrap_or_else(|| factor(GetDpiForSystem()).unwrap_or(1.))
}

pub(super) unsafe fn rescale(bar: HWND) {
    KillTimer(bar,RESCALE);
    let scale=primary_scale();
    if SCALE.replace(scale) == scale {return}
    menubar::visibility(true);
    liquid::forget(bar);
    reload_icons();
    relook(true);
    island::wake();
}

fn early_delay(now:u64,last:u64)->u32 {
    105u64.saturating_sub(now.saturating_sub(last)).max(32) as u32
}

// Keep the leading update during bursts. The trailing update samples after the
// compositor and Stage Manager have finished moving the old window away.
pub(super) unsafe fn changed(bar:HWND) {
    if bar.is_null() || !dock_glass::enabled() || IsWindowVisible(bar)==0 {return}
    if !QUEUED.get() {
        QUEUED.set(SetTimer(bar,EARLY,early_delay(now_ms(),LAST.get()),None)!=0);
    }
    SetTimer(bar,SETTLED,290,None);
}

pub(super) unsafe fn refresh(bar:HWND,timer:usize) {
    KillTimer(bar,timer);
    if timer==EARLY {QUEUED.set(false);}
    if !dock_glass::enabled() || IsWindowVisible(bar)==0 || bar_off()!=0 || FULLSCREEN.load(Relaxed) {return}
    LAST.set(now_ms());
    if let Some(ids)=under_windows(bar) {UNDER.set(ids);}
    liquid::refresh(bar);
    InvalidateRect(bar,null(),0);
    liquid::note(if timer==EARLY {"dock-early"} else {"dock-settled"});
}

// Stage Manager also moves *background* windows without a focus change.
// Check window identities just outside the Dock on the existing visibility tick.
// No pixel readback, global location hook or new idle timer.
pub(super) unsafe fn check_under(bar:HWND) {
    if !dock_glass::enabled() || IsWindowVisible(bar)==0 || bar_off()!=0 || FULLSCREEN.load(Relaxed) || menubar::visible() || fly::any_open() {return}
    if let Some(sample)=under_windows(bar) {
        if UNDER.replace(sample)!=sample {changed(bar);}
    }
}

unsafe fn under_windows(bar: HWND)->Option<[isize;5]> {
    let mut r=RECT::default();
    if GetWindowRect(bar,&mut r)==0 {return None}
    let y=if at_top(){r.bottom+1}else{r.top-1};
    let mut sample=[0isize;5];
    for (i,k) in sample.iter_mut().enumerate() {
        let x=r.left+(r.right-r.left)*(2*i as i32+1)/10;
        let h=WindowFromPoint(POINT{x,y});
        *k=GetAncestor(h,GA_ROOT) as isize;
    }
    Some(sample)
}

pub(super) fn keep_ink(from:&mut [u32],last:&[u32],old:&[u32],frame:&[u32],glass:&[u32]){
    for i in 0..frame.len() {
        if old[i]!=last[i] || glass[i]!=frame[i] {
            from[i]=frame[i];
        }
    }
}

#[test]
fn icons_do_not_trail_the_backdrop() {
    let mut from=[1,2,3,4];
    keep_ink(&mut from,&[1,2,3,4],&[1,0,0,4],&[5,6,7,8],&[5,6,0,0]);
    assert_eq!(from,[1,6,7,8]);
}

#[test]
fn display_scales_and_burst_delay() {
    assert_eq!(factor(144),Some(1.5));
    assert_eq!(factor(96),Some(1.0));
    assert_eq!(factor(0),None);
    assert_eq!(early_delay(1500,500),32);
    assert_eq!(early_delay(1510,1500),95);
}

