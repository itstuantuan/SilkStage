//! One bottom capsule, moved between physical monitors without activation.
use super::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState,VK_LBUTTON,VK_RBUTTON};

thread_local! {
    static TARGET: Cell<Option<[i32;4]>> = const { Cell::new(None) };
    static EDGE: Cell<Option<([i32;4],u64)>> = const { Cell::new(None) };
    static PIN: Cell<bool> = Cell::new(appdata_file("silk-fixed-dock.txt").exists());
    static MULTI: Cell<bool> = Cell::new(unsafe { GetSystemMetrics(SM_CMONITORS)>1 });
}

pub(super) fn single() -> bool { dock_glass::selected() && !second::enabled() }
pub(super) fn pinned() -> bool { PIN.get() }

pub(super) unsafe fn toggle() {
    let file=appdata_file("silk-fixed-dock.txt");
    let pin=!pinned();
    if pin { if std::fs::write(file,"1").is_err(){return} }
    else if std::fs::remove_file(file).is_err(){return}
    PIN.set(pin);
    let bar=BAR.load(Relaxed) as HWND;
    reset();
    if pin {second::restore_work_areas();}
    dock_scene::rescale(bar);
    settings::relook(true);
}

pub(super) fn reset(){
    MULTI.set(unsafe{GetSystemMetrics(SM_CMONITORS)>1});
    EDGE.set(None);
    TARGET.set(None);
}

pub(super) unsafe fn bounds()->[i32;4] {
    if dock_glass::selected() {
        if let Some(rect)=TARGET.get(){return rect}
    }
    [0,0,GetSystemMetrics(SM_CXSCREEN),GetSystemMetrics(SM_CYSCREEN)]
}

fn edge(p:POINT,r:[i32;4])->bool {
    p.x>=r[0] && p.x<r[2] && p.y>=r[3]-2 && p.y<r[3]
}

pub(super) unsafe fn tick(bar:HWND) {
    if !MULTI.get() || pinned() || !dock_glass::selected() {return}
    let mut p=POINT{x:0,y:0};
    if GetCursorPos(&mut p)==0 || GetAsyncKeyState(VK_LBUTTON as i32)<0 || GetAsyncKeyState(VK_RBUTTON as i32)<0 || fly::any_open() {
        EDGE.set(None);return
    }
    let current=bounds();
    if p.x>=current[0] && p.x<current[2] && p.y>=current[1] && p.y<current[3] {EDGE.set(None);return}
    let mon=MonitorFromPoint(p,MONITOR_DEFAULTTONULL);
    let mut info:MONITORINFO=zeroed();
    info.cbSize=size_of::<MONITORINFO>() as u32;
    if mon.is_null() || GetMonitorInfoW(mon,&mut info)==0 {EDGE.set(None);return}
    let m=info.rcMonitor;
    let r=[m.left,m.top,m.right,m.bottom];
    let upper=top_menu::enabled() && p.y>=r[1] && p.y<r[1]+2;
    if !upper && !edge(p,r){EDGE.set(None);return}
    let now=now_ms();
    if !matches!(EDGE.get(),Some((prev,_)) if prev==r){EDGE.set(Some((r,now)));return}
    if now.saturating_sub(EDGE.get().unwrap().1)<65 || !single() || second::hidden_at_point(mon) || fullscreen_monitors(bar).contains(&r){return}
    EDGE.set(None);
    thumbs::hide_preview();
    hide_tip(bar);
    silk::pointer(bar,None);
    TARGET.set(Some(r));
    diagnostics::record(&format!("move from={current:?} to={r:?} upper={upper}"));
    DESK_T.set(now);
    liquid::forget(bar);
    dock_scene::rescale(bar);
    dock_glass::measure();
    let (x,w)=bar_x_w();
    SetWindowPos(bar,HWND_TOPMOST,x,bar_y(),w,bar_h(),SWP_NOACTIVATE);
    top_menu::moved(bar);
    fs_update(bar);
    InvalidateRect(bar,null(),0);
}

#[test]
fn edge_works_on_offset_and_portrait_monitors(){
    let r=[-1080,-480,0,1440];
    assert!(edge(POINT{x:-333,y:1439},r));
    assert!(!edge(POINT{x:0,y:1439},r));
    assert!(!edge(POINT{x:-333,y:1436},r));
    assert!(edge(POINT{x:3000,y:1438},[2560,0,5120,1440]));
}

