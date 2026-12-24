
#define NOMINMAX
#include <windows.h>
#include <shellscalingapi.h>
#include <windowsx.h>
#include <commctrl.h>
#include <shlobj.h>
#include <shlwapi.h>
#include <algorithm>
#include <gdiplus.h>
#include <string>
#include <vector>
#include <map>
#include <mutex>
#include <thread>
using namespace std;
constexpr wchar_t title[]=L"SilkStage · 桌面启动台";
constexpr UINT toggle=WM_APP+183, loaded=WM_APP+184;
constexpr int W=724,H=532;
struct Item {wstring name,path; int kind; FILETIME stamp;};
vector<Item> items;
vector<int> view;
wstring desktop,common;
HWND win,edit;
HFONT font,bold;
HBRUSH field;
bool light=false;
COLORREF fieldColor(){return light?RGB(232,237,247):RGB(36,43,61);}
void loadTheme(){
 DWORD value=1,len=sizeof(value);
 RegGetValueW(HKEY_CURRENT_USER,L"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize",L"AppsUseLightTheme",RRF_RT_REG_DWORD,nullptr,&value,&len);
 if(field && light==(value!=0))return;
 light=value!=0;
 if(field)DeleteObject(field);
 field=CreateSolidBrush(fieldColor());
 if(win)InvalidateRect(win,nullptr,TRUE);
 if(edit)InvalidateRect(edit,nullptr,TRUE);
}
double scale=1;
int tab,row,hover=-1,selected=-1,slide;
bool resident,testing,dirty=true;
BOOL motion=TRUE;
int px(int n){return MulDiv(n,int(scale*96),96);}
RECT rect(int x,int y,int w,int h){return {px(x),px(y),px(x+w),px(y+h)};}
wstring folder(int id){
 wchar_t buf[MAX_PATH]={}; SHGetFolderPathW(nullptr,id,nullptr,0,buf);return buf;
}
void scan(const wstring& dir){
 if(dir.empty())return;
 WIN32_FIND_DATAW d;
 HANDLE f=FindFirstFileW((dir+L"\\*").c_str(),&d);
 if(f==INVALID_HANDLE_VALUE)return;
 do{
  wstring n=d.cFileName;
  if(n==L"."||n==L".."||!_wcsicmp(n.c_str(),L"desktop.ini")||!_wcsicmp(n.c_str(),L"Thumbs.db"))continue;
  auto ext=PathFindExtensionW(n.c_str());
  bool link=!_wcsicmp(ext,L".lnk")||!_wcsicmp(ext,L".url")||!_wcsicmp(ext,L".appref-ms");
  int kind=(d.dwFileAttributes&FILE_ATTRIBUTE_DIRECTORY)?2:link?1:3;
  items.push_back({kind==1?n.substr(0,ext-n.c_str()):n,dir+L"\\"+n,kind,d.ftLastWriteTime});
 }while(FindNextFileW(f,&d));
 FindClose(f);
}
// Only the UI thread owns cached icons. Shell extensions run off the input thread.
struct Icon {HICON handle; FILETIME stamp;};
map<wstring,Icon> cache;
struct Request {Item item;unsigned generation;};
unsigned generation;
mutex queueLock;
vector<Request> requests;
HANDLE wake;
void worker(){
 CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
 for(;;){
  WaitForSingleObject(wake,INFINITE);
  for(;;){
   Request r;
   {lock_guard<mutex> lock(queueLock);if(requests.empty())break;r=std::move(requests.back());requests.pop_back();}
   SHFILEINFOW info{};
   SHGetFileInfoW(r.item.path.c_str(),0,&info,sizeof(info),SHGFI_ICON|SHGFI_LARGEICON);
   auto result=new pair<Request,HICON>(std::move(r),info.hIcon);
   if(!PostMessageW(win,loaded,0,(LPARAM)result)){if(info.hIcon)DestroyIcon(info.hIcon);delete result;}
  }
 }
}
void refresh(){
 items.clear();scan(desktop);if(_wcsicmp(desktop.c_str(),common.c_str()))scan(common);
 sort(items.begin(),items.end(),[](auto&a,auto&b){return StrCmpLogicalW(a.name.c_str(),b.name.c_str())<0;});
 for(auto it=cache.begin();it!=cache.end();){
  if(any_of(items.begin(),items.end(),[&](auto&i){return i.path==it->first&&!CompareFileTime(&i.stamp,&it->second.stamp);})){++it;continue;}
  if(it->second.handle)DestroyIcon(it->second.handle);
  it=cache.erase(it);
 }
 dirty=false;
}
void update(){
 hover=-1;
 lock_guard<mutex> lock(queueLock);
 ++generation;requests.clear();
 if(IsWindowVisible(win)){
  for(int j=min(int(view.size()),row*6+24)-1;j>=row*6;--j){
   auto&i=items[view[j]];if(!cache.count(i.path))requests.push_back({i,generation});
  }
  if(!requests.empty())SetEvent(wake);
 }
 InvalidateRect(win,nullptr,FALSE);
}
void filter(){
 wchar_t q[512]={};GetWindowTextW(edit,q,512);view.clear();
 for(int i=0;i<int(items.size());++i)
  if((!tab||items[i].kind==tab)&&(!*q||StrStrIW(items[i].name.c_str(),q)))view.push_back(i);
 row=0;selected=-1;update();
}
int maxRow(){return max(0,(int(view.size())+5)/6-4);}
void dismiss(){
 ShowWindow(win,SW_HIDE);KillTimer(win,1);update();
 if(!resident&&!testing)PostQuitMessage(0);
}
void openItem(wstring path){
 dismiss();
 if((INT_PTR)ShellExecuteW(nullptr,L"open",path.c_str(),nullptr,nullptr,SW_SHOWNORMAL)<=32)
  MessageBoxW(nullptr,path.c_str(),L"无法打开桌面项目",MB_OK|MB_ICONWARNING);
}
int hit(int x,int y){
 if(x>=666&&x<710&&y>=12&&y<60)return 101;
 if(x>=548&&x<707&&y>=482&&y<528)return 102;
 if(y>=73&&y<108&&x>=22&&x<374)return 110+(x-22)/88;
 if(y>=116&&y<476&&x>=20&&x<704){
  int k=(y-116)/90*6+(x-20)/114;
  if(row*6+k<int(view.size()))return k;
 }
 return -1;
}
// Rasterize only the rounded shapes. GDI keeps text and shell icons at native DPI.
bool smoothShapes=false;
void roundedBox(HDC dc,RECT r,int radius,COLORREF color){
 const int w=r.right-r.left,h=r.bottom-r.top;
 const int d=min({radius*2,w,h});
 auto brush=(HBRUSH)GetStockObject(DC_BRUSH);
 SetDCBrushColor(dc,color);
 if(d<2){FillRect(dc,&r,brush);return;}
 if(smoothShapes){
  using namespace Gdiplus;
  Graphics g(dc);
  g.SetSmoothingMode(SmoothingModeAntiAlias);
  g.SetPixelOffsetMode(PixelOffsetModeHalf);
  GraphicsPath p;
  p.AddArc(r.left,r.top,d,d,180,90);
  p.AddArc(r.right-d,r.top,d,d,270,90);
  p.AddArc(r.right-d,r.bottom-d,d,d,0,90);
  p.AddArc(r.left,r.bottom-d,d,d,90,90);
  p.CloseFigure();
  SolidBrush fill(Color(255,GetRValue(color),GetGValue(color),GetBValue(color)));
  if(g.FillPath(&fill,&p)==Ok)return;
 }
 RoundRect(dc,r.left,r.top,r.right,r.bottom,d,d);
}
void paint(HDC out){
 HDC dc=CreateCompatibleDC(out);
 auto bm=CreateCompatibleBitmap(out,px(W),px(H));auto old=SelectObject(dc,bm);
 SelectObject(dc,GetStockObject(NULL_PEN));SelectObject(dc,GetStockObject(DC_BRUSH));
 SetBkMode(dc,TRANSPARENT);
 auto box=[&](int x,int y,int w,int h,int radius,COLORREF c){
  roundedBox(dc,rect(x,y,w,h),px(radius),c);
 };
 auto label=[&](wstring s,int x,int y,int w,int h,COLORREF c,bool center=true,bool big=false){
  SelectObject(dc,big?bold:font);SetTextColor(dc,c);auto r=rect(x,y,w,h);
  DrawTextW(dc,s.c_str(),-1,&r,DT_SINGLELINE|DT_VCENTER|DT_NOPREFIX|DT_END_ELLIPSIS|(center?DT_CENTER:DT_LEFT));
 };
 const COLORREF pale=light?RGB(69,84,110):RGB(182,193,218),white=light?RGB(23,34,55):RGB(246,248,255),panel=fieldColor();
 box(0,0,W,H,0,light?RGB(189,199,217):RGB(73,80,102));box(1,1,W-2,H-2,21,light?RGB(249,251,255):RGB(20,25,39));
 for(int j=0;j<9;j++)box(27+j%3*8,27+j/3*8,6,6,2,light?RGB(42,100,212):RGB(131,161,255));
 label(L"桌面启动台",62,14,180,47,white,false,true);
 box(282,17,371,40,13,panel);label(L"⌕",286,16,36,39,pale,true,true);
 if(hover==101)box(670,18,36,36,16,panel);
 label(L"×",670,16,36,38,white,true,true);
 const wchar_t* tabs[]={L"全部",L"快捷方式",L"文件夹",L"文件"};
 for(int i=0;i<4;i++){
  if(tab==i||hover==110+i)box(22+88*i,74,83,32,11,tab==i?(light?RGB(207,223,254):RGB(60,78,127)):panel);
  label(tabs[i],22+88*i,74,83,32,tab==i?white:pale);
 }
 if(view.empty())label(L"没有匹配的项目",0,244,W,50,pale);
 for(int k=0;k<24&&row*6+k<int(view.size());k++){
  auto&i=items[view[row*6+k]];int x=20+k%6*114,y=116+k/6*90;
  if(k==hover||row*6+k==selected)box(x+3,y+2,108,85,14,light?RGB(222,233,253):RGB(45,54,78));
  auto icon=cache.find(i.path);int top=y+12-(motion&&hover==k?2:0);
  if(icon!=cache.end()&&icon->second.handle)
   DrawIconEx(dc,px(x+41),px(top),icon->second.handle,px(32),px(32),0,nullptr,DI_NORMAL);
  else box(x+43,top+2,28,28,7,RGB(82,104,156));
  label(i.name,x+6,y+49,102,30,white);
 }
 if(maxRow())box(710,120+row*280/maxRow(),4,70,2,RGB(86,98,128));
 box(24,480,676,1,0,panel);
 label(to_wstring(view.size())+L" 个项目",28,483,180,44,pale,false);
 label(L"打开桌面文件夹  ↗",548,483,159,44,hover==102?white:(light?RGB(30,87,182):RGB(171,191,255)));
 BitBlt(out,0,0,px(W),px(H),dc,0,0,SRCCOPY);
 SelectObject(dc,old);DeleteObject(bm);DeleteDC(dc);
}

int leftPos,topPos;
void showMenu(){
 loadTheme();
 POINT pt;GetCursorPos(&pt);auto mon=MonitorFromPoint(pt,MONITOR_DEFAULTTONEAREST);
 MONITORINFO mi{sizeof(mi)};GetMonitorInfoW(mon,&mi);auto a=mi.rcWork;
 UINT dpi=96,dy=96;GetDpiForMonitor(mon,MDT_EFFECTIVE_DPI,&dpi,&dy);
 scale=min({dpi/96.,(a.right-a.left-12)/double(W),(a.bottom-a.top-90)/double(H)});
 SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION,0,&motion,0);
 if(font)DeleteObject(font);if(bold)DeleteObject(bold);
 auto make=[](int size,int weight){return CreateFontW(-px(size),0,0,0,weight,0,0,0,DEFAULT_CHARSET,0,0,CLEARTYPE_QUALITY,0,L"Microsoft YaHei UI");};
 font=make(14,400);bold=make(20,600);
 SendMessageW(edit,WM_SETFONT,(WPARAM)font,FALSE);
 MoveWindow(edit,px(323),px(26),px(316),px(23),FALSE);
 SetWindowRgn(win,CreateRoundRectRgn(0,0,px(W)+1,px(H)+1,px(44),px(44)),FALSE);
 if(dirty)refresh();
 tab=0;SetWindowTextW(edit,L"");filter();
 leftPos=(a.left+a.right-px(W))/2;topPos=a.bottom-px(H+66);
 slide=motion?8:0;
 SetWindowPos(win,HWND_TOPMOST,leftPos,topPos+px(slide),px(W),px(H),SWP_SHOWWINDOW);
 SetForegroundWindow(win);SetFocus(edit);update();UpdateWindow(win);
 if(slide)SetTimer(win,1,15,nullptr);
}
LRESULT CALLBACK key(HWND h,UINT m,WPARAM w,LPARAM l,UINT_PTR,DWORD_PTR){
 if(m==WM_CHAR&&(w==VK_ESCAPE||w==VK_RETURN))return 0;
 if(m==WM_KEYDOWN){
  if(w==VK_ESCAPE){dismiss();return 0;}
  if(!view.empty()){
   if(w==VK_RETURN){openItem(items[view[max(0,selected)]].path);return 0;}
   if(w==VK_DOWN||w==VK_UP||(selected>=0&&(w==VK_LEFT||w==VK_RIGHT))){
    selected=clamp(selected<0?0:selected+(w==VK_DOWN?6:w==VK_UP?-6:w==VK_LEFT?-1:1),-1,int(view.size())-1);
    row=clamp(row, max(0,selected/6-3),selected/6);update();return 0;
   }
  }
 }
 return DefSubclassProc(h,m,w,l);
}
LRESULT CALLBACK proc(HWND h,UINT m,WPARAM w,LPARAM l){
 switch(m){
 case WM_CLOSE:dismiss();return 0;
 case WM_ACTIVATE:if(!testing&&LOWORD(w)==WA_INACTIVE&&IsWindowVisible(h))dismiss();return 0;
 case toggle:if(IsWindowVisible(h))dismiss();else showMenu();return 0;
 case WM_ERASEBKGND:return 1;
 case WM_PAINT:{PAINTSTRUCT p;auto dc=BeginPaint(h,&p);paint(dc);EndPaint(h,&p);return 0;}
 case WM_THEMECHANGED:case WM_SETTINGCHANGE:case WM_SYSCOLORCHANGE:loadTheme();break;
 case WM_CTLCOLOREDIT:SetTextColor((HDC)w,light?RGB(24,34,54):RGB(238,243,255));SetBkColor((HDC)w,fieldColor());return (LRESULT)field;
 case WM_COMMAND:if(HIWORD(w)==EN_CHANGE)filter();return 0;
 case WM_MOUSEWHEEL:row=clamp(row-GET_WHEEL_DELTA_WPARAM(w)/120,0,maxRow());selected=-1;update();return 0;
 case WM_MOUSELEAVE:hover=-1;InvalidateRect(h,nullptr,FALSE);return 0;
 case WM_MOUSEMOVE:case WM_LBUTTONUP:{
  int k=hit(int(GET_X_LPARAM(l)/scale),int(GET_Y_LPARAM(l)/scale));
  if(m==WM_MOUSEMOVE){
   if(hover!=k){hover=k;TRACKMOUSEEVENT t{sizeof(t),TME_LEAVE,h,0};TrackMouseEvent(&t);InvalidateRect(h,nullptr,FALSE);}
   if(k>=0)SetCursor(LoadCursor(nullptr,IDC_HAND));return 0;
  }
  if(k==101)dismiss();
  else if(k==102)openItem(desktop);
  else if(k>=110){tab=k-110;filter();SetFocus(edit);}
  else if(k>=0)openItem(items[view[row*6+k]].path);
  return 0;
 }
 case loaded:{
  auto result=(pair<Request,HICON>*)l;auto&r=result->first;
  if(r.generation==generation){
   if(cache.size()>=120){
    auto it=find_if(cache.begin(),cache.end(),[](auto& entry){
     for(int j=row*6;j<min(int(view.size()),row*6+24);j++)if(items[view[j]].path==entry.first)return false;
     return true;
    });
    if(it!=cache.end()){if(it->second.handle)DestroyIcon(it->second.handle);cache.erase(it);}
   }
   cache.emplace(r.item.path,Icon{result->second,r.item.stamp});InvalidateRect(h,nullptr,FALSE);
  }else if(result->second)DestroyIcon(result->second);
  delete result;return 0;
 }
 case WM_TIMER:
  if(w==1){slide/=2;SetWindowPos(h,nullptr,leftPos,topPos+px(slide),0,0,SWP_NOSIZE|SWP_NOACTIVATE|SWP_NOZORDER);if(!slide)KillTimer(h,1);}
  if(w==2){KillTimer(h,2);refresh();filter();}
  if(w==3){
   static int cycles=0;
   if(cache.empty()&&!view.empty()&&cycles++<8)return 0;
   SetWindowTextW(edit,L"SilkStage_no_match_817238");bool ok=view.empty();SetWindowTextW(edit,L"");
   size_t n=0;for(tab=1;tab<=3;tab++){filter();n+=view.size();}
   tab=0;filter();ok=ok&&n==items.size()&&view.size()==n&&(n==0||!cache.empty());
   for(int j=0;j<10;j++){dismiss();showMenu();}
   ExitProcess(ok?0:7);
  }
  return 0;
 }
 return DefWindowProcW(h,m,w,l);
}
int WINAPI wWinMain(HINSTANCE app,HINSTANCE,PWSTR,int){
 SetProcessDpiAwareness(PROCESS_PER_MONITOR_DPI_AWARE);
 CoInitializeEx(nullptr,COINIT_APARTMENTTHREADED);
 int argc;auto argv=CommandLineToArgvW(GetCommandLineW(),&argc);
 DWORD parent=0;bool show=false;
 for(int i=1;i<argc;i++){
  wstring arg=argv[i];
  if(arg==L"--dock"&&i+1<argc)parent=wcstoul(argv[++i],nullptr,10);
  if(arg==L"--show")show=true;
  if(arg==L"--test"||arg==L"--window-test")testing=true;
 }
 LocalFree(argv);
 vector<HANDLE> handles;
 if(parent){
  auto p=OpenProcess(SYNCHRONIZE,FALSE,parent);if(!p)return 1;
  handles.push_back(p);resident=true;
 }else if(!testing){
  if(auto old=FindWindowW(nullptr,title)){DWORD id;GetWindowThreadProcessId(old,&id);AllowSetForegroundWindow(id);PostMessageW(old,toggle,0,0);return 0;}
 }
 Gdiplus::GdiplusStartupInput startup;
 ULONG_PTR gdip=0;
 smoothShapes=Gdiplus::GdiplusStartup(&gdip,&startup,nullptr)==Gdiplus::Ok;
 WNDCLASSW wc{};wc.hInstance=app;wc.lpfnWndProc=proc;wc.lpszClassName=L"SilkLaunchNative";wc.hCursor=LoadCursor(nullptr,IDC_ARROW);
 RegisterClassW(&wc);
 loadTheme();
 win=CreateWindowExW(WS_EX_TOPMOST|WS_EX_TOOLWINDOW,wc.lpszClassName,testing?L"SilkTest":title,WS_POPUP|WS_CLIPCHILDREN,0,0,W,H,nullptr,nullptr,app,nullptr);
 edit=CreateWindowExW(0,L"EDIT",L"",WS_CHILD|WS_VISIBLE|ES_AUTOHSCROLL,0,0,0,0,win,nullptr,app,nullptr);
 if(!win||!edit)return 2;
 SetWindowSubclass(edit,key,1,0);SendMessageW(edit,EM_SETLIMITTEXT,511,0);
 SendMessageW(edit,EM_SETCUEBANNER,TRUE,(LPARAM)L"搜索桌面项目");
 desktop=folder(CSIDL_DESKTOPDIRECTORY);common=folder(CSIDL_COMMON_DESKTOPDIRECTORY);
 for(auto&dir:{desktop,common}){
  auto f=FindFirstChangeNotificationW(dir.c_str(),FALSE,FILE_NOTIFY_CHANGE_FILE_NAME|FILE_NOTIFY_CHANGE_DIR_NAME|FILE_NOTIFY_CHANGE_LAST_WRITE);
  if(f!=INVALID_HANDLE_VALUE)handles.push_back(f);
 }
 wake=CreateEventW(nullptr,FALSE,FALSE,nullptr);thread(worker).detach();
 auto pending=folder(CSIDL_LOCAL_APPDATA)+L"\\YoloDesktop\\Bar\\launch-"+to_wstring(GetCurrentProcessId())+L".pending";
 if(DeleteFileW(pending.c_str())||show||!resident)showMenu();
 if(testing)SetTimer(win,3,400,nullptr);
 for(;;){
  DWORD k=MsgWaitForMultipleObjects(DWORD(handles.size()),handles.data(),FALSE,INFINITE,QS_ALLINPUT);
  if(k==WAIT_FAILED)ExitProcess(3);
  if(k<handles.size()){
   if(!k&&resident)ExitProcess(0);
   if(!FindNextChangeNotification(handles[k])){FindCloseChangeNotification(handles[k]);handles.erase(handles.begin()+k);}
   dirty=true;if(IsWindowVisible(win))SetTimer(win,2,150,nullptr);
  }
  MSG msg;while(PeekMessageW(&msg,nullptr,0,0,PM_REMOVE)){
   if(msg.message==WM_QUIT)ExitProcess(0);
   TranslateMessage(&msg);DispatchMessageW(&msg);
  }
 }
}


