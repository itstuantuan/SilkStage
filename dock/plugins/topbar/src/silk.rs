//! SilkStage: keep hit rectangles stable while the icons move.
use super::*;
use std::time::Instant;
use std::sync::{OnceLock,atomic::AtomicBool};
const FRAME:u32=WM_APP+181;
const HOTKEY:usize=0x531;
static PENDING:AtomicBool=AtomicBool::new(false);
thread_local! {
    static POINT_X:Cell<Option<i32>>=const{Cell::new(None)};
    static LENS:Cell<(f32,f32,Option<Instant>)>=const{Cell::new((0.,0.,None))};
    static REDUCED:Cell<bool>=const{Cell::new(false)};
}

pub(super) unsafe fn init(h:HWND){
    let mut enabled=1i32;
    SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION,0,(&mut enabled as *mut i32).cast(),0);
    REDUCED.set(enabled==0);
    MENU.with_borrow_mut(|slot|*slot=start_menu(false));
    RegisterHotKey(h,HOTKEY as i32,MOD_CONTROL|MOD_ALT|MOD_NOREPEAT,0x20);
}
pub(super) unsafe fn island(on:bool){
    set_opt(Opt::Island,on as u32);
    // An explicit zero survives reseeding on the next launch.
    if !on{let _=std::fs::write(appdata_file("topbar-island.txt"),"0");}
    island::update();
}
thread_local! {
    static MENU:RefCell<Option<std::process::Child>>=const{RefCell::new(None)};
}
fn start_menu(open:bool)->Option<std::process::Child>{
    let path=std::env::current_exe().ok()?.with_file_name("SilkLaunch.exe");
    let mut cmd=std::process::Command::new(path);
    cmd.arg("--dock").arg(std::process::id().to_string());
    if open{cmd.arg("--show");}
    cmd.spawn().ok()
}
pub(super) unsafe fn launch(){
    thumbs::hide_preview();
    let sent=MENU.with_borrow_mut(|slot|{
        if let Some(child)=slot.as_mut() && matches!(child.try_wait(),Ok(None)){
            let h=FindWindowW(null(),wide("SilkStage · 桌面启动台").as_ptr());
            let mut pid=0;
            if !h.is_null(){GetWindowThreadProcessId(h,&mut pid);}
            if pid==child.id(){
                AllowSetForegroundWindow(pid);
                if PostMessageW(h,WM_APP+183,0,0)!=0{return true;}
            }
            // An immediate click during initialisation queues a single request.
            let flag=appdata_file(&format!("launch-{}.pending",child.id()));
            return std::fs::write(flag,[]).is_ok();
        }
        *slot=start_menu(true);
        slot.is_some()
    });
    if !sent{fly::toggle_click(fly::Kind::Start);}
}
pub(super) unsafe fn handle(hwnd:HWND,msg:u32,wp:usize)->bool{
    if msg==WM_APP+182 {
        match wp {
            0|1=>island(wp==1),
            4=>top_menu::reload(),
            2|3=>{use i18n::style as st;st::set_autohide_mode(if wp==2{st::AutoHide::Off}else{st::AutoHide::Smart});settings::relook(true);}
            _=>{}
        }
        return true;
    }
    if msg==WM_HOTKEY && wp==HOTKEY {launch();return true;}
    if msg==FRAME {
        PENDING.store(false,Relaxed);
        InvalidateRect(hwnd,null(),0);
        return true;
    }
    false
}
// Only schedule while animating. A stalled compositor falls back to timer 4.
pub(super) unsafe fn request(h:HWND){
    use std::sync::mpsc::{sync_channel,SyncSender};
    static TX:OnceLock<Option<SyncSender<isize>>>=OnceLock::new();
    if PENDING.swap(true,Relaxed){return;}
    let tx=TX.get_or_init(||{
        let (tx,rx)=sync_channel::<isize>(1);
        std::thread::Builder::new().name("dock-frame".into()).spawn(move||{
            while let Ok(win)=rx.recv(){
                let start=Instant::now();
                unsafe{windows_sys::Win32::Graphics::Dwm::DwmFlush();}
                if let Some(d)=std::time::Duration::from_micros(4167).checked_sub(start.elapsed()){std::thread::sleep(d);}
                if unsafe{PostMessageW(win as HWND,FRAME,0,0)}==0{PENDING.store(false,Relaxed);}
            }
        }).ok().map(|_|tx)
    });
    if tx.as_ref().is_some_and(|s|s.try_send(h as isize).is_ok()){
        SetTimer(h,4,40,None);
    }else{
        PENDING.store(false,Relaxed);
        SetTimer(h,4,16,None);
    }
}
pub(super) unsafe fn pointer(h:HWND,x:Option<i32>){
    if dock_glass::selected() && !REDUCED.get() && POINT_X.replace(x)!=x {request(h);}
}
pub(super) fn advance(){
    let (mut cx,mut strength,last)=LENS.get();
    let t=Instant::now();
    let dt=last.map_or(0.016,|p|t.duration_since(p).as_secs_f32().min(0.035));
    let target=if let Some(x)=POINT_X.get(){
        let x=x as f32;
        if strength<0.01{cx=x;}
        cx+=(x-cx)*(1.-(-dt*92.).exp());
        if (x-cx).abs()>0.2{BUSY.set(true);}
        1.
    }else{0.};
    strength+=(target-strength)*(1.-(-dt*if target>0.{30.}else{21.}).exp());
    if (target-strength).abs()<0.005{strength=target;}else{BUSY.set(true);}
    LENS.set((cx,strength,Some(t)));
}
pub(super) fn lens(center:i32,width:i32)->f32{
    let (x,strength,_)=LENS.get();
    let u=((center as f32-x)/(width.max(1) as f32*1.65)).clamp(-1.,1.);
    strength*(1.-u*u).powi(2)
}
#[cfg(test)]
mod tests {
 use super::*;
 #[test]fn lens_is_symmetric_and_local(){
    LENS.set((100.,1.,None));
    assert_eq!(lens(100,42),1.);
    assert_eq!(lens(58,42),lens(142,42));
    assert_eq!(lens(184,42),0.);
 }
}