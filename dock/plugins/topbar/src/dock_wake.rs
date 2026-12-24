//! Follow the display of an explicit Dock selection only. Alt+Tab, tray
//! menus, hover and background activations keep their native behaviour.
use super::*;

pub(super) const TIMER:usize=0x59d1;

#[derive(Clone,Copy)]
enum Target { Window(HWND,u32), Launch(usize) }

#[derive(Clone,Copy)]
struct Request { target:Target, display:HMONITOR, until:u64, tries:u8 }

thread_local! {
    static PENDING:Cell<Option<Request>>=const {Cell::new(None)};
}

pub(super) unsafe fn clicked_display()->HMONITOR {
    let mut p=POINT{x:0,y:0};
    if GetCursorPos(&mut p)!=0 { MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) }
    else { MonitorFromWindow(BAR.load(Relaxed) as HWND,MONITOR_DEFAULTTOPRIMARY) }
}

fn should_minimize(active:bool, iconic:bool, here:bool)->bool{
    active && !iconic && here
}

pub(super) unsafe fn click(w:HWND) {
    let display=clicked_display();
    if should_minimize(GetForegroundWindow()==w, IsIconic(w)!=0, MonitorFromWindow(w,MONITOR_DEFAULTTONULL)==display) {
        cancel();
        note_minimize(w);
        ShowWindow(w,SW_MINIMIZE);
    } else { select(w,display); }
}

unsafe fn pid(w:HWND)->u32 {
    let mut id=0;
    GetWindowThreadProcessId(w,&mut id);
    id
}

pub(super) unsafe fn cancel() {
    if PENDING.take().is_some() {KillTimer(BAR.load(Relaxed) as HWND,TIMER);}
}

unsafe fn watch(target:Target,display:HMONITOR,ms:u64){
    PENDING.set(Some(Request{target,display,until:GetTickCount64()+ms,tries:0}));
    SetTimer(BAR.load(Relaxed) as HWND,TIMER,105,None);
}

pub(super) unsafe fn launch(pin:usize){
    watch(Target::Launch(pin),clicked_display(),5000);
}

pub(super) unsafe fn select(w:HWND,display:HMONITOR){
    let id=pid(w);
    if id==0 {return}
    let live=MonitorFromWindow(w,MONITOR_DEFAULTTONULL);
    // A live window belongs to its current monitor. Do not drag it to the
    // monitor where a duplicated pin happened to be clicked. Only a newly
    // launched or fully parked window uses the click location.
    let display = if !live.is_null() { live } else { display };
    // Let Stage return a parked window and let Windows restore a minimized
    // one first. Moving a parking spot would lose the saved normal bounds.
    if !live.is_null() && live!=display && IsIconic(w)==0 {
        relocate(w,display);
    }
    watch(Target::Window(w,id),display,950);
    bring(w);
}

// An activation can complete asynchronously, or Stage can restore the old
// home after Windows reports foreground. Never move a new foreground app.
pub(super) unsafe fn verify(){
    let Some(mut req)=PENDING.get() else{return};
    let now=GetTickCount64();
    if now>=req.until {cancel();return}
    let fg=GetForegroundWindow();
    let w=match req.target {
        Target::Window(w,id)=>{
            if pid(w)!=id {cancel();return}
            if fg!=w && GetAncestor(fg,GA_ROOTOWNER)!=w {return}
            w
        }
        Target::Launch(index)=>{
            if fg.is_null() || !BTNS.with_borrow(|buttons|buttons.iter().any(|b|b.pin==Some(index) && b.wins.contains(&fg))) {return}
            req.target=Target::Window(fg,pid(fg));
            req.until=now+950;
            PENDING.set(Some(req));
            fg
        }
    };
    if IsIconic(w)!=0 || IsWindowVisible(w)==0 || GetAsyncKeyState(VK_LBUTTON as i32)<0 {return}
    let live=MonitorFromWindow(w,MONITOR_DEFAULTTONULL);
    if live==req.display {return}
    if live.is_null() && req.until-now>610 {return}
    if req.tries>=2 {cancel();return}
    req.tries+=1;
    PENDING.set(Some(req));
    relocate(w,req.display);
}

fn centered(r:RECT,work:RECT)->RECT{
    let width=(r.right-r.left).clamp(1,(work.right-work.left).max(1));
    let height=(r.bottom-r.top).clamp(1,(work.bottom-work.top).max(1));
    let left=work.left+(work.right-work.left-width)/2;
    let top=work.top+(work.bottom-work.top-height)/2;
    RECT{left,top,right:left+width,bottom:top+height}
}

unsafe fn relocate(w:HWND,display:HMONITOR) {
    let mut mi:MONITORINFO=zeroed();
    mi.cbSize=size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(display,&mut mi)==0 || IsIconic(w)!=0 {return}
    let maximized=IsZoomed(w)!=0;
    let mut r:RECT=zeroed();
    if GetWindowRect(w,&mut r)==0 || r.right<=r.left || r.bottom<=r.top {return}
    if maximized {
        let mut wp:WINDOWPLACEMENT=zeroed();
        wp.length=size_of::<WINDOWPLACEMENT>() as u32;
        if GetWindowPlacement(w,&mut wp)==0 {return}
        r=wp.rcNormalPosition;
        ShowWindow(w,SW_RESTORE);
    }
    let dst=centered(r,mi.rcWork);
    SetWindowPos(w,null_mut(),dst.left,dst.top,dst.right-dst.left,dst.bottom-dst.top,
        SWP_NOZORDER|SWP_NOACTIVATE|SWP_NOOWNERZORDER);
    if maximized {ShowWindow(w,SW_MAXIMIZE);}
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn active_elsewhere_must_not_minimize(){
        assert!(!should_minimize(true,false,false));
        assert!(!should_minimize(true,true,true));
        assert!(!should_minimize(false,false,true));
        assert!(should_minimize(true,false,true));
    }
    #[test]
    fn parked_secondary_to_main(){
        let r=centered(RECT{left:7840,top:259,right:10336,bottom:1900},RECT{left:0,top:0,right:3840,bottom:2160});
        assert_eq!((r.left,r.top,r.right,r.bottom),(672,259,3168,1900));
    }
    #[test]
    fn negative_origin_and_smaller_screen(){
        let r=centered(RECT{left:0,top:0,right:2496,bottom:600},RECT{left:-1600,top:-100,right:0,bottom:900});
        assert_eq!((r.left,r.top,r.right,r.bottom),(-1600,100,0,700));
    }
}
