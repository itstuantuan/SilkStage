//! Primary menu strip. Shares the Dock message loop and its flyouts.
use super::*;
use windows_sys::Win32::System::Diagnostics::ToolHelp::*;
use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;

thread_local! {
    static WIN:Cell<HWND>=const{Cell::new(null_mut())};
    static HOT:Cell<i32>=const{Cell::new(-1)};
    static ENABLED:Cell<bool>=Cell::new(!appdata_file("silk-top-off.txt").exists());
    static TIP_ACTIVE:Cell<bool>=const{Cell::new(false)};
    static COVERED:Cell<bool>=const{Cell::new(false)};
}
pub(super) fn enabled()->bool { ENABLED.get() && dock_glass::selected() }
pub(super) unsafe fn reload(){
    ENABLED.set(!appdata_file("silk-top-off.txt").exists());
    settings::relook(true);
}
pub(super) unsafe fn toggle(){
    let f=appdata_file("silk-top-off.txt");
    if ENABLED.get(){if std::fs::write(f,"1").is_err(){return}}
    else if std::fs::remove_file(f).is_err(){return}
    ENABLED.set(!ENABLED.get());
    settings::relook(true);
}

pub(super) fn stage_on()->bool {
    let Ok(me)=std::env::current_exe() else{return false};
    let target=me.with_file_name("StageManagerForWindows.exe").to_string_lossy().to_lowercase();
    unsafe {
        let snap=CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS,0);
        if snap==INVALID_HANDLE_VALUE{return false}
        let mut e:PROCESSENTRY32W=zeroed();
        e.dwSize=size_of::<PROCESSENTRY32W>() as u32;
        let mut more=Process32FirstW(snap,&mut e);
        let mut found=false;
        while more!=0 {
            let end=e.szExeFile.iter().position(|&c|c==0).unwrap_or(e.szExeFile.len());
            if String::from_utf16_lossy(&e.szExeFile[..end]).eq_ignore_ascii_case("StageManagerForWindows.exe"){
                let p=OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION,0,e.th32ProcessID);
                if !p.is_null(){
                    let mut buf=[0u16;1024];let mut n=buf.len() as u32;
                    found=QueryFullProcessImageNameW(p,0,buf.as_mut_ptr(),&mut n)!=0 &&
                        String::from_utf16_lossy(&buf[..n as usize]).to_lowercase()==target;
                    CloseHandle(p);
                    if found {break}
                }
            }
            more=Process32NextW(snap,&mut e);
        }
        CloseHandle(snap);found
    }
}
pub(super) fn stage(on:bool){
    control(if on {"--stage-on"} else {"--stage-off"});
}
fn control(arg:&str){
    if let Ok(me)=std::env::current_exe(){
        if std::process::Command::new(me.with_file_name("DesktopControl.exe")).arg(arg).spawn().is_err(){
            unsafe{MessageBoxW(null_mut(),wide("无法启动桌面控制组件").as_ptr(),wide("SilkStage").as_ptr(),MB_ICONWARNING);}
        }
    }
}

fn px(n:i32)->i32{unsafe{(n*GetDpiForSystem() as i32+48)/96}}
pub(super) unsafe fn status()->&'static str{
    if WIN.get().is_null(){"off"}else if COVERED.get(){"fullscreen"}else if PINNED.get(){"pinned"}
    else if IsWindowVisible(WIN.get())!=0{"visible"}else{"hidden"}
}
pub(super) fn reserved()->bool{enabled() && PINNED.get() && !WIN.get().is_null()}
pub(super) unsafe fn reserve_for(m:[i32;4])->i32{
    if reserved() && roam::bounds()==m{px(30)}else{0}
}
pub(super) unsafe fn moved(bar:HWND){
    let h=WIN.get();
    if h.is_null(){return}
    reset_slide(h);
    if PINNED.get(){crate::placement::place(bar);}else{place();}
}
pub(super) unsafe fn place()->i32{
    if !enabled(){close();return 0}
    let mut h=WIN.get();
    if h.is_null(){
        let hi=GetModuleHandleW(null());
        let c=wide("SilkStageTopMenu");
        RegisterClassW(&WNDCLASSW{lpfnWndProc:Some(proc),hInstance:hi,hCursor:LoadCursorW(null_mut(),IDC_ARROW),lpszClassName:c.as_ptr(),..zeroed()});
        h=CreateWindowExW(WS_EX_TOOLWINDOW|WS_EX_NOACTIVATE|WS_EX_TOPMOST|WS_EX_LAYERED,c.as_ptr(),c.as_ptr(),WS_POPUP,0,0,0,0,null_mut(),null_mut(),hi,null());
        if h.is_null(){return 0}
        WIN.set(h);
        let square=1i32;
        DwmSetWindowAttribute(h,33,&square as *const i32 as _,4);
    }
    let height=px(30);
    let visible=!COVERED.get() && (PINNED.get() || PROGRESS.get()>0.);
    let [left,top,right,_]=roam::bounds();
    SetWindowPos(h,HWND_TOPMOST,left,top,right-left,height,SWP_NOACTIVATE|if visible{SWP_SHOWWINDOW}else{SWP_HIDEWINDOW});
    if visible{InvalidateRect(h,null(),0);}
    if PINNED.get() && left==0 && top==0{height}else{0}
}
thread_local! {
    static PINNED:Cell<bool>=Cell::new(appdata_file("silk-top-pinned.txt").exists());
    static PROGRESS:Cell<f32>=const{Cell::new(0.)};
    static OPENING:Cell<bool>=const{Cell::new(false)};
    static LAST_FRAME:Cell<u64>=const{Cell::new(0)};
    static LEAVE_AT:Cell<u64>=const{Cell::new(0)};
}
const SLIDE:usize=18;
unsafe fn reset_slide(h:HWND){
    KillTimer(h,SLIDE);
    OPENING.set(false);PROGRESS.set(0.);LEAVE_AT.set(0);
    HOT.set(-1);clear_tip(h);
}
unsafe fn toggle_pin(){
    let path=appdata_file("silk-top-pinned.txt");
    if PINNED.get(){
        if std::fs::remove_file(path).is_err(){return}
    }else if std::fs::write(path,"1").is_err(){return}
    PINNED.set(!PINNED.get());
    reset_slide(WIN.get());
    settings::relook(true);
}
fn near_top(p:POINT,[left,top,right,_]:[i32;4],depth:i32)->bool{
    p.x>=left && p.x<right && p.y>=top && p.y<top+depth
}
// Share the Dock's existing pointer poll. Only run animation frames while moving.
pub(super) unsafe fn edge_tick(){
    let h=WIN.get();
    if h.is_null() || COVERED.get() || PINNED.get(){return}
    let mut p=POINT::default();
    if GetCursorPos(&mut p)==0{return}
    let monitor=roam::bounds();
    let now=now_ms();
    if OPENING.get(){
        if near_top(p,monitor,px(34)) || fly::any_open(){
            LEAVE_AT.set(0);return
        }
        if LEAVE_AT.get()==0{LEAVE_AT.set(now+180);return}
        if now<LEAVE_AT.get(){return}
        clear_tip(h);HOT.set(-1);
    }else if !near_top(p,monitor,if PROGRESS.get()>0.{px(30)}else{px(2)}) ||
        GetAsyncKeyState(VK_LBUTTON as i32)<0 || GetAsyncKeyState(VK_RBUTTON as i32)<0{return}
    OPENING.set(!OPENING.get());LEAVE_AT.set(0);
    LAST_FRAME.set(now.saturating_sub(12));
    let mut animate=1i32;
    SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION,0,(&mut animate as *mut i32).cast(),0);
    if animate==0 || SetTimer(h,SLIDE,12,None)==0{LAST_FRAME.set(0);}
    slide(h);
}
unsafe fn slide(h:HWND){
    if PINNED.get() || COVERED.get(){KillTimer(h,SLIDE);return}
    let now=now_ms();
    let dt=now.saturating_sub(LAST_FRAME.replace(now)) as f32;
    let t=(PROGRESS.get()+if OPENING.get(){dt/135.}else{-dt/115.}).clamp(0.,1.);
    PROGRESS.set(t);
    if t==0. || t==1.{KillTimer(h,SLIDE);}
    if t==0.{ShowWindow(h,SW_HIDE);return}
    InvalidateRect(h,null(),0);
    if IsWindowVisible(h)==0{
        UpdateWindow(h);
        SetWindowPos(h,HWND_TOPMOST,0,0,0,0,SWP_NOSIZE|SWP_NOMOVE|SWP_NOACTIVATE|SWP_SHOWWINDOW);
    }
}
pub(super) unsafe fn cover(fs:bool){
    let h=WIN.get();
    if COVERED.replace(fs)!=fs && !h.is_null(){
        reset_slide(h);
        ShowWindow(h,if fs || !PINNED.get(){SW_HIDE}else{SW_SHOWNOACTIVATE});
        if !fs{refresh();}
    }
}
pub(super) unsafe fn close(){
    let h=WIN.replace(null_mut());
    if !h.is_null(){reset_slide(h);DestroyWindow(h);}
    DISPLAYED.set(Vec::new());
}
pub(super) unsafe fn refresh(){
    let h=WIN.get();
    if !h.is_null()&&!COVERED.get() && IsWindowVisible(h)!=0{InvalidateRect(h,null(),0);}
}
#[test]
fn only_target_top_edge_triggers(){
    assert!(near_top(POINT{x:-33,y:-399},[-1440,-400,0,800],2));
    assert!(!near_top(POINT{x:12,y:0},[-1440,-400,0,800],2));
    for (x,y,expected) in [(0,0,true),(1919,1,true),(1920,0,false),(-1,0,false),(100,-1,false),(100,2,false)]{
        assert_eq!(near_top(POINT{x,y},[0,0,1920,1080],2),expected);
    }
}
const TRAY_START:i32=6;
thread_local! {
    static SHOW_TRAY:Cell<bool>=Cell::new(!appdata_file("silk-top-tray-off.txt").exists());
    static PAGE:Cell<usize>=const{Cell::new(0)};
    static DISPLAYED:RefCell<Vec<TraySlot>>=const{RefCell::new(Vec::new())};
}
#[derive(Clone)]
struct TraySlot{
    rect:RECT,
    alert:bool,
    shortcut:Option<HWND>,
    owner:Option<(HWND,u32,[u8;16])>,
}
fn capacity(w:i32)->usize{
    ((w-px(395))/px(29).max(1)).max(0) as usize
}
fn page_range(total:usize,cap:usize,page:usize)->(std::ops::Range<usize>,bool){
    if total<=cap{return (0..total,false)}
    if cap<2{return (0..0,false)}
    let size=cap-1;
    let start=(page%total.div_ceil(size))*size;
    (start..(start+size).min(total),true)
}
thread_local! {
    static APP_PREFS:RefCell<HashMap<String,bool>>=RefCell::new(
        std::fs::read_to_string(appdata_file("silk-top-apps.txt")).unwrap_or_default()
            .lines().filter_map(|line|line.split_once('='))
            .map(|(value,key)|(key.to_owned(),value=="1")).collect());
}
// The tray already caches the lowercase executable name at registration.
fn application(key:&str)->bool{
    !matches!(key,""|"explorer.exe"|"rundll32.exe"|"svchost.exe"|"shellexperiencehost.exe"|
        "securityhealthsystray.exe"|"monotificationux.exe"|"systemsettings.exe"|"sihost.exe"|
        "ctfmon.exe"|"taskhostw.exe"|"dllhost.exe"|"bthudtask.exe"|"sndvol.exe"|
        "smartscreen.exe"|"deskfold.exe"|"stagemanagerforwindows.exe"|"topbar.exe")
}
fn selected_app(key:&str)->bool{
    application(key) && APP_PREFS.with_borrow(|prefs|prefs.get(key).copied().unwrap_or_else(||
        !matches!(key,"demic-x64.exe"|"demic.exe"|"nvdisplay.container.exe"|"rtkauduservice64.exe"|"icue.exe"|"hipstray.exe")))
}
fn visible_app(t:&TIcon)->bool{
    !t.hidden && (!t.icon.is_null() || !t.paused.is_null()) && selected_app(&t.key)
}
unsafe fn app_menu(x:i32,r:RECT,page:usize){
    let mut keys=TAPPS.with_borrow(|icons|icons.iter()
        .filter(|t|!t.hidden && (!t.icon.is_null() || !t.paused.is_null()) && application(&t.key))
        .map(|t|t.key.clone()).collect::<Vec<_>>());
    if clash_window().is_some() && !TAPPS.with_borrow(|v|v.iter().any(|t|t.key=="flclash.exe")){keys.push("flclash.exe".into());}
    keys.sort();keys.dedup();
    let pages=keys.len().div_ceil(9).max(1);
    let keys:Vec<_>=keys.into_iter().skip(page%pages*9).take(9).collect();
    let mut items:Vec<_>=keys.iter().map(|key|{
        let label=match key.as_str(){
            "weixin.exe"|"wechat.exe"=>"微信","qq.exe"=>"QQ","flclash.exe"=>"FlClash",
            "cloudmusic.exe"=>"网易云音乐","qqmusic.exe"=>"QQ 音乐","chatgpt.exe"=>"ChatGPT",
            "demic-x64.exe"=>"DeMic",name=>name.trim_end_matches(".exe")
        };
        fly::MItem::new(label).on(selected_app(key))
    }).collect();
    if pages>1{items.push(fly::MItem::new(format!("下一页   {}/{}",page%pages+1,pages)).sep());}
    if keys.is_empty(){items.push(fly::MItem::new("暂无常驻应用"));}
    fly::menu(x,None,items,move|i|unsafe{
        let Some(key)=keys.get(i) else{
            if pages>1{app_menu(x,r,page+1);}
            return
        };
        let show=!selected_app(key);
        APP_PREFS.with_borrow_mut(|prefs|{
            let mut updated=prefs.clone();
            updated.insert(key.clone(),show);
            let text=updated.iter().map(|(k,v)|format!("{}={k}\n",*v as u8)).collect::<String>();
            if std::fs::write(appdata_file("silk-top-apps.txt"),text).is_ok(){*prefs=updated;}
        });
        PAGE.set(0);HOT.set(-1);refresh();
    });
    fly::move_menu(x,r,true);
}
#[test]
fn app_filter(){
    for key in ["explorer.exe","rundll32.exe","securityhealthsystray.exe",""]{assert!(!application(key));}
    for key in ["weixin.exe","qq.exe","flclash.exe","cloudmusic.exe","newapp.exe"]{assert!(application(key));}
}
// Some Flutter builds do not re-register after TaskbarCreated. Use the
// verified running window only until a native notification icon arrives.
fn clash_window()->Option<HWND>{
    unsafe{
        let h=FindWindowW(wide("FLUTTER_RUNNER_WIN32_WINDOW").as_ptr(),wide("FlClash").as_ptr());
        (!h.is_null() && exe_of(h).ends_with(r"\flclash.exe")).then_some(h)
    }
}
fn shortcut(icons:&[TIcon])->Option<HWND>{
    if !selected_app("flclash.exe") || icons.iter().any(|t|t.key=="flclash.exe"){return None}
    clash_window()
}
unsafe fn slot_icon(s:&TraySlot)->Option<HICON>{
    if let Some(h)=s.shortcut{
        if IsWindow(h)==0{return None}
        let path=exe_of(h);
        let ic=EXE_ICONS.with_borrow_mut(|m|*m.entry(path.clone()).or_insert_with(||item_icon(&path,icon_px())));
        return (!ic.is_null()).then_some(ic)
    }
    lookup(s,|t|if t.icon.is_null(){t.paused}else{t.icon}).filter(|ic|!ic.is_null())
}
pub(super) unsafe fn activated(h:HWND){
    let pid=tray::window_pid(h);
    if pid==0{return}
    TAPPS.with_borrow_mut(|icons|{
        for t in icons.iter_mut().filter(|t|t.pending && tray::window_pid(t.hwnd)==pid){
            t.pending=false;
        }
    });
    FLASH.with_borrow_mut(|windows|windows.retain(|&w|tray::window_pid(w)!=pid));
}

fn available_apps(icons:&[TIcon])->Vec<TraySlot>{
    let mut apps:Vec<_>=icons.iter().filter(|t|visible_app(t)).map(|t|TraySlot{
        rect:RECT::default(),owner:Some((t.hwnd,t.uid,t.guid)),shortcut:None,alert:t.pending
    }).collect();
    if let Some(h)=shortcut(icons){
        apps.push(TraySlot{rect:RECT::default(),owner:None,shortcut:Some(h),alert:false});
    }
    // Match a flashing window to its own process, never to another account by name.
    FLASH.with_borrow(|windows|unsafe{
        for &w in windows{
            let pid=tray::window_pid(w);
            if pid==0{continue}
            if let Some(app)=apps.iter_mut().find(|a|{
                a.owner.map(|v|v.0).or(a.shortcut).is_some_and(|hw|tray::window_pid(hw)==pid)
            }){
                app.alert=true;
                continue
            }
            // Apps without tray icons get a temporary entry until activated.
            let path=exe_of(w);
            let key=path.rsplit('\\').next().unwrap_or_default();
            if selected_app(key) && !icons.iter().any(|t|tray::window_pid(t.hwnd)==pid){
                apps.push(TraySlot{rect:RECT::default(),owner:None,shortcut:Some(w),alert:true});
            }
        }
    });
    apps
}
fn slots(w:i32,h:i32)->Vec<TraySlot>{
    if !SHOW_TRAY.get(){return Vec::new()}
    let available=TAPPS.with_borrow(|icons|available_apps(icons));
    let (range,more)=page_range(available.len(),capacity(w),PAGE.get());
    let mut result=available[range.clone()].to_vec();
    if more{
        let alert=available.iter().enumerate().any(|(i,a)|!range.contains(&i)&&a.alert);
        result.push(TraySlot{rect:RECT::default(),owner:None,shortcut:None,alert});
    }
    let left=w-px(148)-result.len() as i32*px(29);
    for (i,slot) in result.iter_mut().enumerate(){
        let x=left+i as i32*px(29);
        slot.rect=RECT{left:x,top:0,right:x+px(29),bottom:h};
    }
    result
}
fn lookup<T>(s:&TraySlot,f:impl FnOnce(&TIcon)->T)->Option<T>{
    let owner=s.owner?;
    TAPPS.with_borrow(|icons|icons.iter().find(|t|(t.hwnd,t.uid,t.guid)==owner&&!t.hidden).map(f))
}
fn slot(hit:i32)->Option<TraySlot>{
    DISPLAYED.with_borrow(|v|v.get((hit-TRAY_START) as usize).cloned())
}
pub(super) unsafe fn tray_rect(index:usize)->Option<RECT>{
    if WIN.get().is_null()||IsWindowVisible(WIN.get())==0{return None}
    let key=TAPPS.with_borrow(|v|v.get(index).map(|t|(t.hwnd,t.uid,t.guid)))?;
    let mut r=DISPLAYED.with_borrow(|v|v.iter().find(|s|s.owner==Some(key)).map(|s|s.rect))?;
    let [x,y,_,_]=roam::bounds();
    r.left+=x;r.right+=x;r.top+=y;r.bottom+=y;
    Some(r)
}
fn next_page(back:bool){
    let mut r=RECT::default();
    unsafe{GetClientRect(WIN.get(),&mut r);}
    let cap=capacity(r.right);
    let count=TAPPS.with_borrow(|icons|available_apps(icons).len());
    if cap<2||count<=cap{return}
    let pages=count.div_ceil(cap-1);
    PAGE.set((PAGE.get()%pages+if back{pages-1}else{1})%pages);
    HOT.set(-1);
    unsafe{clear_tip(WIN.get());refresh();}
}
unsafe fn toggle_tray(){
    let path=appdata_file("silk-top-tray-off.txt");
    if SHOW_TRAY.get(){if std::fs::write(path,"1").is_err(){return}}
    else if std::fs::remove_file(path).is_err(){return}
    SHOW_TRAY.set(!SHOW_TRAY.get());
    PAGE.set(0);
    refresh();
}
#[test]
fn tray_pages_reach_every_icon(){
    for cap in 2..32{
        for total in 0..96{
            let mut seen=Vec::new();
            for p in 0..=total{
                let (range,more)=page_range(total,cap,p);
                assert!(range.len()+more as usize<=cap);
                seen.extend(range);
                if seen.len()==total{break}
            }
            assert_eq!(seen,(0..total).collect::<Vec<_>>());
        }
    }
}

const LABELS:[&str;6]=["SilkStage 菜单","桌面启动台","台前调度","设置","日历","关于本机"];
fn cells(w:i32,h:i32)->[RECT;6] {
    let r=|a,b| RECT{left:px(a),right:px(b),top:0,bottom:h};
    [r(59,96),r(96,133),r(133,170),r(170,207),RECT{left:w-px(144),right:w-px(16),top:0,bottom:h},r(16,52)]
}
// The same marks are used in the strip and in its dropdowns.
pub(crate) unsafe fn symbol(dc:HDC,id:usize,c:RECT,ink:u32,unit:i32){
    let x=(c.left+c.right)/2;
    let y=(c.top+c.bottom)/2;
    let u=|n:i32| (n as f32*unit as f32/20.).round() as i32;
    let tile=|a,b,w,h,d,color|fill(dc,RECT{left:x+u(a),top:y+u(b),right:x+u(a+w),bottom:y+u(b+h)},color,u(d));
    match id {
        100=>{
            let tint=mix(pal().accent,if style().light(){0}else{0xffffff},if style().light(){0.05}else{0.32});
            tile(-10,-9,20,18,9,tint);
            tile(-6,-5,4,10,3,pal().bg);
            tile(0,-5,6,4,3,pal().bg);
            tile(0,1,6,4,3,pal().bg);
        }
        80=>for j in -1..=1{for i in -1..=1{tile(i*6-2,j*6-2,4,4,3,ink);}},
        84=>{
            for j in -1..=1{tile(-9,j*6-2,4,4,2,ink);}
            tile(-3,-8,12,16,5,ink);
            tile(-1,-6,8,12,3,pal().bg);
        }
        5=>{
            for (cy,k) in [(-4,-3),(4,3)]{
                tile(-9,cy-1,18,2,2,ink);
                tile(k-3,cy-3,6,6,6,ink);
                tile(k-1,cy-1,2,2,2,pal().bg);
            }
        }
        _=>{
            let s=match id{
                85=>"\u{E8A1}",81=>"\u{E70E}",82=>"\u{EA8F}",83=>"\u{E718}",
                52=>"\u{E706}",53=>"\u{E7F4}",51=>"\u{E8AB}",50=>"\u{E771}",
                0=>"\u{E713}",1=>"\u{E790}",2=>"\u{E9D9}",3=>"\u{E74D}",
                4=>"\u{E7F1}",99=>"\u{E74D}",6=>"\u{E711}",_=>return,
            };
            let font=CreateFontW(-unit,0,0,0,400,0,0,0,1,0,0,5,0,wide(winrust_common::style::icon_face()).as_ptr());
            let old=SelectObject(dc,font);
            text(dc,s,c,ink,DT_CENTER);
            SelectObject(dc,old);DeleteObject(font);
        }
    }
}
fn clear_tip(h:HWND){
    unsafe{
        KillTimer(h,17);
        if TIP_ACTIVE.replace(false){hide_tip(h);}
    }
}
pub(super) fn tip_up()->bool{TIP_ACTIVE.get()}
unsafe fn render(dc:HDC,bits:*mut u32,w:i32,h:i32,light:bool,hot:i32,tray:&[TraySlot]){
    let bg=if light{rgb(250,251,255)}else{rgb(28,31,41)};
    let ink=if light{rgb(36,43,63)}else{rgb(239,241,249)};
    let accent=if light{rgb(71,82,204)}else{rgb(169,181,255)};
    let line=mix(bg,ink,0.19);
    let subtle=mix(bg,ink,0.74);
    let all=RECT{left:0,top:0,right:w,bottom:h};
    fill(dc,all,bg,0);
    SetBkMode(dc,TRANSPARENT as i32);
    let font=|size,weight|CreateFontW(-px(size),0,0,0,weight,0,0,0,1,0,0,5,0,wide("Segoe UI").as_ptr());
    let regular=font(13,400);
    let bold=font(15,600);
    let old=SelectObject(dc,regular);
    let mid=h/2;
    let tile=|x:i32,y:i32,a:i32,b:i32,d:i32,col|fill(dc,RECT{left:x,top:y,right:x+px(a),bottom:y+px(b)},col,px(d));
    for (i,c) in cells(w,h).into_iter().enumerate(){
        let x=(c.left+c.right)/2;
        let active=hot==i as i32;
        let surface=if active{mix(bg,accent,if light{0.13}else{0.18})}else{bg};
        if active{fill(dc,RECT{left:c.left+px(1),right:c.right-px(1),top:mid-px(13),bottom:mid+px(13)},surface,px(6));}
        let fg=if active{accent}else{ink};
        match i{
            0=>{
                // Three staggered panes echo the parked windows.
                for (j,offset) in [2,-2,0].iter().enumerate(){
                    tile(x+px(j as i32*6-8),mid+px(*offset-6),4,12,4,[accent,mix(accent,ink,0.38),accent][j]);
                }
            }
            1=>for a in [-1,1]{for b in [-1,1]{
                tile(x+px(a*4-3),mid+px(b*4-3),6,6,4,fg);
            }},
            2=>{
                for j in [-1,0,1]{tile(x-px(8),mid+px(j*5-2),3,4,2,fg);}
                tile(x-px(3),mid-px(7),11,14,5,fg);
                tile(x-px(1),mid-px(5),7,10,2,surface);
            }
            3=>for (dy,dx) in [(-4,-3),(4,3)]{
                tile(x-px(8),mid+px(dy-1),16,2,2,fg);
                tile(x+px(dx-3),mid+px(dy-3),6,6,6,fg);
                tile(x+px(dx-1),mid+px(dy-1),2,2,2,surface);
            },
            5=>{
                // Four square panes with a consistent physical gap at fractional DPI.
                let blue=if light{rgb(0,103,192)}else{rgb(81,171,255)};
                let size=px(7);
                let gap=px(2);
                for left in [x-size-gap/2,x+gap-gap/2]{
                    for top in [mid-size-gap/2,mid+gap-gap/2]{
                        fill(dc,RECT{left,top,right:left+size,bottom:top+size},if active{mix(blue,ink,0.22)}else{blue},0);
                    }
                }
            }
            _=>{
                let t=clock::display_now();
                let date=format!("{:02} / {:02}",t.wMonth,t.wDay);
                let time=format!("{:02}:{:02}",t.wHour,t.wMinute);
                let split=x+px(1);
                menu_text(dc,&date,RECT{left:c.left,right:split,..c},subtle,DT_CENTER);
                tile(split,mid-px(6),1,12,1,line);
                SelectObject(dc,bold);
                menu_text(dc,&time,RECT{left:split,right:c.right,..c},fg,DT_CENTER);
            }
        }
    }
    let extra=tray.len() as i32*px(29);
    if extra>0{tile(w-px(146),mid-px(7),1,14,1,line);}
    for (i,s) in tray.iter().enumerate(){
        let x=(s.rect.left+s.rect.right)/2;
        if hot==i as i32+TRAY_START{
            tile(x-px(13),mid-px(13),26,26,6,mix(bg,accent,0.16));
        }
        if s.owner.is_none() && s.shortcut.is_none(){
            for dx in [-5,0,5]{tile(x+px(dx)-px(1),mid-px(1),3,3,3,ink);}
        }else if let Some(icon)=slot_icon(s){
            let size=px(18);
            icon_contrast::draw(dc,x-size/2,mid-size/2,icon,size);
        }
        if s.alert{
            tile(x+px(3),mid-px(12),10,10,10,bg);
            tile(x+px(4),mid-px(11),8,8,8,rgb(255,55,68));
        }
    }
    tile(px(55),mid-px(7),1,14,1,line);
    SelectObject(dc,old);DeleteObject(regular);DeleteObject(bold);
    GdiFlush();
    let data=std::slice::from_raw_parts_mut(bits,(w*h) as usize);
    // Premultiply the translucent background once. Keep glyphs and icons sharp.
    let base=((bg&255)<<16)|(bg&0xff00)|((bg>>16)&255);
    let alpha=if light{235u32}else{229};
    let ch=|shift:u32| (((base>>shift)&255)*alpha+127)/255;
    let glass=(alpha<<24)|(ch(16)<<16)|(ch(8)<<8)|ch(0);
    for p in data.iter_mut(){
        *p=if *p&0xffffff==base{glass}else{*p|0xff000000};
    }
    data[(h as usize-1)*w as usize..].fill(if light{0xffd7d9df}else{0xff41434a});
}
unsafe fn paint(h:HWND){
    let mut ps:PAINTSTRUCT=zeroed();let out=BeginPaint(h,&mut ps);
    let mut r:RECT=zeroed();GetClientRect(h,&mut r);
    if r.right>=px(377)&&r.bottom>0{
        let dc=CreateCompatibleDC(out);
        let (bmp,bits)=mac::dib(out,r.right,r.bottom);
        if !dc.is_null()&&!bits.is_null(){
            let prev=SelectObject(dc,bmp);
            let tray=slots(r.right,r.bottom);
            render(dc,bits,r.right,r.bottom,style().light(),HOT.get(),&tray);
            // Slide inside the original surface, never into a monitor above it.
            if !PINNED.get() && PROGRESS.get()<1.{
                let offset=(r.bottom as f32*(1.-PROGRESS.get()).powi(3)).round() as usize*r.right as usize;
                let pixels=std::slice::from_raw_parts_mut(bits,(r.right*r.bottom) as usize);
                let keep=pixels.len()-offset;
                pixels.copy_within(offset..,0);
                pixels[keep..].fill(0);
            }
            DISPLAYED.set(tray);
            let size=SIZE{cx:r.right,cy:r.bottom};
            let from=POINT{x:0,y:0};
            let blend=BLENDFUNCTION{BlendOp:AC_SRC_OVER as u8,BlendFlags:0,SourceConstantAlpha:255,AlphaFormat:AC_SRC_ALPHA as u8};
            UpdateLayeredWindow(h,null_mut(),null(),&size,dc,&from,0,&blend,ULW_ALPHA);
            SelectObject(dc,prev);
        }
        DeleteObject(bmp);DeleteDC(dc);
    }
    EndPaint(h,&ps);
}
unsafe fn open_at(h:HWND,index:i32,x:i32){
    let mut r:RECT=zeroed();GetWindowRect(h,&mut r);
    match index{
        0=>{fly::context_menu(x);fly::move_menu(x,r,true);}
        1=>silk::launch(),
        2=>{
            let on=stage_on();
            let mut actions=vec![fly::MItem::new(if on{"关闭台前调度"}else{"开启台前调度"}).symbol(84)];
            if on {actions.push(fly::MItem::new("调度设置").symbol(5));}
            fly::menu(x,None,actions,move|i|if i==0{stage(!on)}else{control("--stage")});
            fly::move_menu(x,r,true);
        }
        3=>{
            fly::menu(x,None,vec![fly::MItem::new("Dock 设置").symbol(5),fly::MItem::new("Windows 设置").symbol(0),fly::MItem::new(if SHOW_TRAY.get(){"隐藏常驻图标"}else{"显示常驻图标"}).symbol(85),fly::MItem::new("选择常驻应用").symbol(80),fly::MItem::new(if PINNED.get(){"移到顶部时显示"}else{"始终显示顶部菜单栏"}).symbol(85),fly::MItem::new("隐藏顶部菜单栏").symbol(85).sep()],move|i|unsafe{
                match i {0=>settings::bar_settings(),1=>open(&wide("ms-settings:")),2=>toggle_tray(),3=>app_menu(x,r,0),4=>toggle_pin(),_=>toggle()}
            });
            fly::move_menu(x,r,true);
        }
        5=>{
            // Use the Windows registration directly, independent of the optional rust-settings panel.
            let rc=ShellExecuteW(h,wide("open").as_ptr(),wide("ms-settings:about").as_ptr(),null(),null(),SW_SHOWNORMAL);
            if rc as usize<=32{MessageBoxW(h,wide("无法打开 Windows 设置中的“关于”页面。").as_ptr(),wide("关于本机").as_ptr(),MB_ICONWARNING);}
        }
        4=>{fly::toggle_click(fly::Kind::Cal);fly::move_to_bar(fly::Kind::Cal,r,true);}
        _=>{}
    }
}
unsafe extern "system" fn proc(h:HWND,m:u32,w:WPARAM,l:LPARAM)->LRESULT{
    match m{
        WM_PAINT=>paint(h),
        WM_ERASEBKGND=>return 1,
        WM_MOUSELEAVE=>{clear_tip(h);HOT.set(-1);refresh();}
        WM_TIMER if w==SLIDE=>slide(h),
        WM_TIMER if w==17=>{
            KillTimer(h,17);
            let i=HOT.get() as usize;
            if HOT.get()>=0 && !fly::any_open() && IsWindowVisible(h)!=0 {
                let mut r:RECT=zeroed();GetClientRect(h,&mut r);
                let (c,label)=if let Some(s)=slot(HOT.get()){
                    let text=if let Some(target)=s.shortcut{let path=exe_of(target);format!("{} · 打开主窗口",path.rsplit('\\').next().unwrap_or_default().trim_end_matches(".exe"))}else{lookup(&s,|t|if t.tip.is_empty(){t.key.clone()}else{t.tip.clone()}).unwrap_or_else(||"下一页常驻图标 · 滚轮翻页".into())};
                    (s.rect,text)
                }else if i<LABELS.len(){(cells(r.right,r.bottom)[i],LABELS[i].to_string())}else{return 0};
                TIP_ACTIVE.set(true);
                if !show_tip(label,roam::bounds()[0]+(c.left+c.right)/2){TIP_ACTIVE.set(false);}
            }
        }
        WM_MOUSEWHEEL=>{if HOT.get()>=TRAY_START{next_page((w>>16) as i16>0);}}
        WM_MOUSEMOVE|WM_LBUTTONUP|WM_RBUTTONUP=>{
            let x=l as i16 as i32;
            let mut r:RECT=zeroed();GetClientRect(h,&mut r);
            let hit=DISPLAYED.with_borrow(|v|v.iter().position(|s|x>=s.rect.left&&x<s.rect.right))
                .map(|i|TRAY_START+i as i32).unwrap_or_else(||cells(r.right,r.bottom).iter().position(|b|x>=b.left&&x<b.right).map_or(-1,|i|i as i32));
            if m==WM_MOUSEMOVE{
                if HOT.replace(hit)!=hit{
                    clear_tip(h);if hit>=0{SetTimer(h,17,380,None);}
                    let mut tr=TRACKMOUSEEVENT{cbSize:size_of::<TRACKMOUSEEVENT>() as u32,dwFlags:TME_LEAVE,hwndTrack:h,dwHoverTime:0};
                    TrackMouseEvent(&mut tr);refresh();
                }
            }else{
                clear_tip(h);
                GetWindowRect(h,&mut r);
                let x=x+r.left;
                if let Some(s)=slot(hit){
                    if let Some(target)=s.shortcut{if IsWindow(target)!=0{if m==WM_LBUTTONUP{if clash_window()==Some(target){ShowWindowAsync(target,SW_SHOW);force_fg_restore(target);}else{bring(target);}}else{app_menu(x,r,0);}}}
                    else if s.owner.is_none() && s.shortcut.is_none(){next_page(m==WM_RBUTTONUP);}
                    else if let Some(app)=lookup(&s,|t|(t.hwnd,t.uid,t.cb,t.ver)){tray_click(app,m==WM_LBUTTONUP);}
                }else{open_at(h,if m==WM_RBUTTONUP{0}else{hit},x);}
            }
        }
        WM_CLOSE=>toggle(),
        _=>return DefWindowProcW(h,m,w,l)
    }
    0
}


#[cfg(test)]
#[test]
fn icon_strip_renders_offscreen(){
    unsafe{
        let (mut token,mut input):(usize,GdiplusStartupInput)=zeroed();
        input.GdiplusVersion=1;
        assert_eq!(GdiplusStartup(&mut token,&input,null_mut()),0);
        let dc=CreateCompatibleDC(null_mut());
        let ids=[100,80,84,5,85,81,82,83,52,53,51,50,0,1,2,3,4,99,6];
        let w=ids.len() as i32*36;
        let (bmp,bits)=mac::dib(dc,w,36);
        let old=SelectObject(dc,bmp);
        SetBkMode(dc,TRANSPARENT as i32);
        fill(dc,RECT{left:0,top:0,right:w,bottom:36},pal().bg,0);
        for (i,id) in ids.iter().enumerate(){
            let x=i as i32*36;
            symbol(dc,*id,RECT{left:x,top:0,right:x+36,bottom:36},pal().text,if i<4{20}else{16});
        }
        GdiFlush();
        let data=std::slice::from_raw_parts(bits,(w*36) as usize);
        for i in 0..ids.len(){
            assert!(data.chunks_exact(w as usize).any(|row|row[i*36..i*36+36].iter().any(|v|v&0xffffff!=data[0]&0xffffff)),"missing icon {}",ids[i]);
        }
        if let Some(path)=std::env::var_os("SILK_ICON_PREVIEW"){
            std::fs::write(path,std::slice::from_raw_parts(bits as *const u8,data.len()*4)).unwrap();
        }
        SelectObject(dc,old);DeleteObject(bmp);DeleteDC(dc);
        for light in [true,false]{
            let (w,h)=(px(460),px(30));
            let dc=CreateCompatibleDC(null_mut());
            let (bmp,bits)=mac::dib(dc,w,h);
            let old=SelectObject(dc,bmp);
            render(dc,bits,w,h,light,-1,&[]);
            let pixels=std::slice::from_raw_parts(bits,(w*h) as usize);
            for row in pixels.chunks_exact(w as usize){
                assert!(row.iter().all(|p|p>>24>=220));
                for &p in row {assert!((p&255)<=p>>24 && ((p>>8)&255)<=p>>24 && ((p>>16)&255)<=p>>24);}
            }
            let about=cells(w,h)[5];
            assert_eq!(LABELS[5],"关于本机");
            let sample=|dx:i32,dy:i32|pixels[((h/2+px(dy))*w+(about.left+about.right)/2+px(dx)) as usize];
            for dx in [-4,4]{for dy in [-4,4]{assert_ne!(sample(dx,dy),sample(0,0));}}
            for cell in cells(w,h){
                let pos=(h/2*w+(cell.left+cell.right)/2) as usize;
                assert!(pixels[pos]>>24>200);
            }
            if let Some(dir)=std::env::var_os("SILK_CAPS_PREVIEW"){
                let path=std::path::PathBuf::from(dir).join(format!("caps-{light}-{w}-{h}.bgra"));
                std::fs::write(path,std::slice::from_raw_parts(bits as *const u8,pixels.len()*4)).unwrap();
            }
            SelectObject(dc,old);DeleteObject(bmp);DeleteDC(dc);
        }
        windows_sys::Win32::Graphics::GdiPlus::GdiplusShutdown(token);
    }
}
