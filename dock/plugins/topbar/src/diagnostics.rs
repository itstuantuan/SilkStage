// Local, bounded diagnostics. Never log command lines, tray text or window titles.
use super::*;
use std::io::Write;
use std::sync::atomic::{AtomicU64,Ordering};

static LAST:AtomicU64=AtomicU64::new(0);

pub(super) fn record(event:&str){
    let Some(root)=std::env::var_os("LOCALAPPDATA") else{return};
    let dir=std::path::PathBuf::from(root).join("SilkStage");
    let _=std::fs::create_dir_all(&dir);
    let path=dir.join("dock-runtime.log");
    if std::fs::metadata(&path).is_ok_and(|m|m.len()>262144){
        let _=std::fs::rename(&path,dir.join("dock-runtime.previous.log"));
    }
    if let Ok(mut f)=std::fs::OpenOptions::new().create(true).append(true).open(path){
        let mut t=SYSTEMTIME::default();
        unsafe{GetLocalTime(&mut t)};
        let line=format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:03} pid={} {}\r\n",
            t.wYear,t.wMonth,t.wDay,t.wHour,t.wMinute,t.wSecond,t.wMilliseconds,std::process::id(),event);
        let _=f.write_all(line.as_bytes());
    }
}

pub(super) fn start(){
    std::panic::set_hook(Box::new(|info|{
        let loc=info.location().map(|l|format!("{}:{}:{}",l.file().rsplit(['/', '\\']).next().unwrap_or("?"),l.line(),l.column())).unwrap_or_default();
        let message=info.payload().downcast_ref::<&str>().copied()
            .or_else(||info.payload().downcast_ref::<String>().map(String::as_str)).unwrap_or("");
        let kind=["already borrowed","already mutably borrowed","index out of bounds","overflow","unwrap","assertion failed"]
            .into_iter().find(|s|message.contains(s)).unwrap_or("other");
        record(&format!("panic at={loc} kind={kind} thread={:?}",std::thread::current().id()));
    }));
    record("start");
}

pub(super) unsafe fn heartbeat(h:HWND){
    let now=now_ms();
    let prev=LAST.load(Ordering::Relaxed);
    if prev!=0 && now.saturating_sub(prev)<60_000{return}
    LAST.store(now,Ordering::Relaxed);
    record(&format!("alive interval_ms={} monitors={} target={:?} dock_visible={} top={}",
        if prev==0{0}else{now.saturating_sub(prev)},GetSystemMetrics(SM_CMONITORS),
        roam::bounds(),IsWindowVisible(h),top_menu::status()));
}