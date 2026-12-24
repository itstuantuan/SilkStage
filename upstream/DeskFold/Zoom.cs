using System;
using System.IO;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using System.Diagnostics;
using System.Collections.Generic;

partial class DeskFold {
 delegate IntPtr MouseProc(int code,IntPtr msg,IntPtr data);
 [DllImport("user32.dll",SetLastError=true)] static extern IntPtr SetWindowsHookEx(int type,MouseProc fn,IntPtr mod,uint thread);
 [DllImport("user32.dll")] static extern bool UnhookWindowsHookEx(IntPtr hook);
 [DllImport("user32.dll")] static extern IntPtr CallNextHookEx(IntPtr hook,int code,IntPtr msg,IntPtr data);
 [DllImport("kernel32.dll")] static extern IntPtr GetModuleHandle(string name);
 [DllImport("user32.dll")] static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string cls,string title);
 [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window,out int pid);
 [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
 [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
 [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h,uint flag);
 readonly Timer resizeFrames=new Timer{Interval=15};
 readonly Dictionary<string,IntPtr> activeStages=new Dictionary<string,IntPtr>();
 MouseProc mouseProc;
 IntPtr hook,zoomWindow,recentWindow,previewWindow;
 bool swallowUp,previewing;
 long zoomStart;
 Rectangle zoomFrom,zoomTo,baseline,workspace;
 int savedWidth;
 static int DefaultHeight(Rectangle r,int h){return Math.Max(r.Height*76/100,Math.Min(h,r.Height*88/100));}
 static Rectangle Center(Rectangle area,int w,int h){
  return new Rectangle(area.Left+(area.Width-w)/2,area.Top+(area.Height-h)/2,w,h);
 }
 static Rectangle ScaleStage(Rectangle area,Rectangle basis,double requestedWidth){
  double hi=Math.Min(area.Width*.96/basis.Width,area.Height*.98/basis.Height);
  double lo=Math.Min(hi,Math.Max(area.Width*.30/basis.Width,area.Height*.30/basis.Height));
  double k=Math.Max(lo,Math.Min(hi,requestedWidth/basis.Width));
  return Center(area,(int)Math.Round(basis.Width*k),(int)Math.Round(basis.Height*k));
 }
 static Rectangle Tween(Rectangle a,Rectangle b,double progress){
  double t=1-Math.Pow(1-Math.Min(1,Math.Max(0,progress)),3);
  return new Rectangle(a.X+(int)Math.Round((b.X-a.X)*t),a.Y+(int)Math.Round((b.Y-a.Y)*t),
   a.Width+(int)Math.Round((b.Width-a.Width)*t),a.Height+(int)Math.Round((b.Height-a.Height)*t));
 }
 bool Eligible(IntPtr fg){
  return fg!=IntPtr.Zero&&!liveLayout&&IsWindowVisible(fg)&&!IsZoomed(fg)&&!IsIconic(fg)
   &&GetWindow(fg,4)==IntPtr.Zero&&(GetWindowLong(fg,-16)&0xc40000)==0xc40000
   &&(GetWindowLong(fg,-20)&128)==0&&!prev.Contains(fg.ToInt64());
 }
 bool StageActive(string device){
  IntPtr strip;
  return activeStages.TryGetValue(device,out strip)&&IsWindowVisible(strip);
 }
 void TrackStage(IntPtr fg){
  if(count%8==0){
   activeStages.Clear();
   foreach(var proc in Process.GetProcessesByName("StageManagerForWindows"))using(proc){
    IntPtr h=IntPtr.Zero;
    while((h=FindWindowEx(IntPtr.Zero,h,"MyGoWindow",null))!=IntPtr.Zero){
     int pid;GetWindowThreadProcessId(h,out pid);
     if(pid!=proc.Id||!IsWindowVisible(h))continue;
     int[] a=new int[4];
     if(GetWindowRect(h,a)&&a[3]-a[1]>a[2]-a[0])activeStages[Screen.FromHandle(h).DeviceName]=h;
    }
   }
  }
  if(!menu.Visible&&!drawer&&Eligible(fg))recentWindow=fg;
 }
 void InitZoom(){
  savedWidth=width;
  var slider=new WidthSlider(this,width==0?65:width);
  var keep=new ToolStripMenuItem("保留原窗口尺寸"){Checked=width==0};
  Action update=delegate{slider.Invalidate();keep.Checked=width==0;};
  menu.Items.Add(new ToolStripControlHost(slider){AutoSize=false,Size=slider.Size,Margin=Padding.Empty,Padding=Padding.Empty});
  menu.Items.Add(new ToolStripSeparator());
  menu.Items.Add("恢复默认宽度 · 65%",null,delegate{slider.Value=65;width=65;update();PreviewSize();});
  menu.Items.Add(keep);
  keep.Click+=delegate{width=width==0?slider.Value:0;update();if(width>0)PreviewSize();};
  slider.Scroll+=delegate{width=slider.Value;update();PreviewSize();};
  menu.Opening+=delegate{var fg=GetForegroundWindow();previewWindow=Eligible(fg)?fg:recentWindow;};
  menu.Closed+=delegate{
   if(savedWidth!=width)try{File.WriteAllText(state,width.ToString());savedWidth=width;}
   catch(IOException){tray.ShowBalloonTip(2500,"台前调度","未能保存窗口宽度",ToolTipIcon.Warning);}
   catch(UnauthorizedAccessException){tray.ShowBalloonTip(2500,"台前调度","没有权限保存窗口宽度",ToolTipIcon.Warning);}
  };
  resizeFrames.Tick+=delegate{ResizeFrame();};
  mouseProc=StageMouse;
  hook=SetWindowsHookEx(14,mouseProc,GetModuleHandle(null),0);
  if(hook==IntPtr.Zero)menu.Items.Add("鼠标快捷键不可用").Enabled=false;
  FormClosing+=delegate{if(hook!=IntPtr.Zero)UnhookWindowsHookEx(hook);resizeFrames.Dispose();};
 }
 void PreviewSize(){
  if(Eligible(previewWindow))BeginZoom(previewWindow,0,true);
 }
 IntPtr StageMouse(int code,IntPtr msg,IntPtr data){
  int m=msg.ToInt32();
  if(code>=0&&m==0x208&&swallowUp){swallowUp=false;return new IntPtr(1);}
  if(code>=0&&(m==0x20a||m==0x207)&&width>0&&!liveLayout&&!menu.Visible&&!drawer
    &&GetAsyncKeyState(17)<0&&GetAsyncKeyState(18)<0&&GetAsyncKeyState(1)>=0&&GetAsyncKeyState(2)>=0){
   IntPtr fg=GetForegroundWindow();
   var point=new Point(Marshal.ReadInt32(data),Marshal.ReadInt32(data,4));
   if(Eligible(fg)&&GetAncestor(WindowFromPoint(point),2)==fg&&StageActive(Screen.FromHandle(fg).DeviceName)){
    var bounds=Screen.FromHandle(fg).Bounds;
    int[] rect=new int[4];
    if(!GetWindowRect(fg,rect)||Rectangle.FromLTRB(rect[0],rect[1],rect[2],rect[3]).Contains(bounds))
     return CallNextHookEx(hook,code,msg,data);
    int delta=m==0x207?0:Marshal.ReadInt16(data,10);
    if(m==0x207)swallowUp=true;
    BeginInvoke(new Action(delegate{if(fg==GetForegroundWindow()&&Eligible(fg))BeginZoom(fg,delta,false);}));
    return new IntPtr(1);
   }
  }
  return CallNextHookEx(hook,code,msg,data);
 }
 void BeginZoom(IntPtr fg,int delta,bool preview){
  var screen=Screen.FromHandle(fg);
  if(width==0||!StageActive(screen.DeviceName))return;
  int[] a=new int[4];if(!GetWindowRect(fg,a))return;
  var rect=Rectangle.FromLTRB(a[0],a[1],a[2],a[3]);
  var area=screen.WorkingArea;
  if(!area.Contains(rect.Left+rect.Width/2,rect.Top+rect.Height/2)||rect.Contains(screen.Bounds))return;
  bool same=zoomWindow==fg&&workspace==area&&(resizeFrames.Enabled||rect==zoomTo);
  if(!same||baseline.Width!=area.Width*width/100){
   baseline=Center(area,area.Width*width/100,DefaultHeight(area,same?baseline.Height:rect.Height));
  }
  var basis=same?zoomTo:rect;
  zoomWindow=fg;workspace=area;zoomFrom=rect;previewing=preview;
  zoomTo=delta==0?baseline:ScaleStage(area,basis,basis.Width*Math.Pow(1.045,delta/120.0));
  pending=loginTarget=IntPtr.Zero;
  zoomStart=clock.ElapsedMilliseconds;
  resizeFrames.Start();
 }
 void ResizeFrame(){
  if(!Eligible(zoomWindow)||(!previewing&&GetForegroundWindow()!=zoomWindow)||!StageActive(Screen.FromHandle(zoomWindow).DeviceName)){
   resizeFrames.Stop();return;
  }
  double t=(clock.ElapsedMilliseconds-zoomStart)/155.0;
  var r=Tween(zoomFrom,zoomTo,t);
  if(!SetWindowPos(zoomWindow,IntPtr.Zero,r.X,r.Y,r.Width,r.Height,0x4014)||t>=1)resizeFrames.Stop();
 }
}
