using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Diagnostics;
using System.Windows.Forms;
using System.Text.RegularExpressions;
using System.Collections.Generic;
using Microsoft.Win32;
using System.Runtime.InteropServices;
partial class DeskFold:Form {
 [DllImport("user32.dll")] static extern bool SetProcessDPIAware();
 [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
 [DllImport("user32.dll")] static extern bool IsZoomed(IntPtr h);
 [DllImport("user32.dll")] static extern bool IsIconic(IntPtr h);
 [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr h,int n);
 [DllImport("user32.dll")] static extern IntPtr GetWindow(IntPtr h,int n);
 [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,int flags);
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,[Out]int[] r);
 [DllImport("user32.dll")] static extern short GetAsyncKeyState(int k);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int GetClassName(IntPtr h,StringBuilder b,int n);
 [DllImport("user32.dll")] static extern bool DestroyIcon(IntPtr i);
 [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx([In,Out]long[] mem);
 [DllImport("shell32.dll",CharSet=CharSet.Unicode)] static extern IntPtr SHGetFileInfo(string path,int attr,IntPtr info,int size,int flags);
 static string root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"YoloDesktop","Drawer"), desktop=Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
 static string log=Path.Combine(root,"hidden.txt"), state=Path.Combine(root,"width.txt"), stage=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"YoloDesktop\Stage\parked-windows.json");
 static string[] names={"开发","工作流","创作","日常"},marks={"‹›","Y","✦","●"};
 static string[] palette={"#3984EF","#7561DA","#DB664B","#169D88"};
 List<string>[] sets=names.Select(x=>new List<string>()).ToArray();
 Dictionary<string,Image> icons=new Dictionary<string,Image>();
 NotifyIcon tray=new NotifyIcon();
 Timer pulse=new Timer();
 int open=-1,over=-1,width=65,count;
 bool dark;
 float scale;
 string stats="";
 IntPtr pending; DateTime due,mtime;
 HashSet<long> prev=new HashSet<long>();
 protected override bool ShowWithoutActivation { get {return true;} }
 protected override CreateParams CreateParams {get{var p=base.CreateParams;p.ExStyle|=0x08080080;return p;}}
 static void Restore(){
  if(!File.Exists(log))return;
  var left=new List<string>();
  foreach(var name in File.ReadAllLines(log)){
   if(name!=Path.GetFileName(name)||!name.EndsWith(".lnk",StringComparison.OrdinalIgnoreCase))continue;
   string file=Path.Combine(desktop,name);
   try{if(File.Exists(file))File.SetAttributes(file,File.GetAttributes(file)&~FileAttributes.Hidden);}catch{left.Add(name);}
  }
  File.WriteAllLines(log,left);
 }
 // Optional per-user presentation settings. Never execute code or commands from this file.
 readonly Dictionary<string,string> aliases=new Dictionary<string,string>(StringComparer.OrdinalIgnoreCase);
 readonly Dictionary<string,int> groups=new Dictionary<string,int>(StringComparer.OrdinalIgnoreCase);
 readonly List<string> extra=new List<string>();
 void ReadPreferences(){
  aliases.Clear();groups.Clear();extra.Clear();
  ReadPreferencesFile(Path.Combine(root,"preferences.txt"));
  ReadPreferencesFile(Path.Combine(root,"preferences.local.txt"));
 }
 void ReadPreferencesFile(string file){
  if(!File.Exists(file))return;
  foreach(string line in File.ReadAllLines(file)){
   var pair=line.Split(new[]{'='},2);if(pair.Length!=2)continue;
   if(pair[0]=="folder"&&pair[1].IndexOfAny(Path.GetInvalidPathChars())<0&&!pair[1].Contains("..")&&!Path.IsPathRooted(pair[1]))extra.Add(pair[1]);
   if(pair[0].StartsWith("alias."))aliases[pair[0].Substring(6)]=pair[1];
   int n;if(pair[0].StartsWith("group.")&&int.TryParse(pair[1],out n)&&n>=0&&n<4)groups[pair[0].Substring(6)]=n;
  }
 }
 string DisplayNameFor(string file){
  var name=Path.GetFileNameWithoutExtension(file);string label;
  return aliases.TryGetValue(name,out label)?label:name;
 }
 void Collect(){
  ReadPreferences();
  Restore();
  foreach(var file in Directory.GetFiles(desktop,"*.lnk")){
   if((File.GetAttributes(file)&(FileAttributes.Hidden|FileAttributes.ReparsePoint))!=0)continue;
   string name=Path.GetFileNameWithoutExtension(file);
   int g=Regex.IsMatch(name,"^(GitHub|MiniMax Code|Claude|Hermes|Cindy|Codex|Visual Studio|Cursor|Trae|Qoder)",RegexOptions.IgnoreCase)?0:
     Regex.IsMatch(name,"^(Slack|Notion|Teams|飞书|微信|钉钉)",RegexOptions.IgnoreCase)?1:Regex.IsMatch(name,"^(OBS|Figma|Photoshop|剪映|ChatCut|Blender)")?2:3;
   int preferred;if(groups.TryGetValue(name,out preferred))g=preferred;
   if(sets[g].Count>=9)continue;
   try{
    if(File.Exists(Path.Combine(root,"hide.txt"))){File.AppendAllText(log,Path.GetFileName(file)+Environment.NewLine);
    File.SetAttributes(file,File.GetAttributes(file)|FileAttributes.Hidden);}
    sets[g].Add(file);
   }catch{}
  }
  foreach(string name in (extra.Count>0?extra.ToArray():new[]{"Documents","Downloads"})){
   var d=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),name);
   if(Directory.Exists(d)&&sets[0].Count<9)sets[0].Add(d);
  }
 }
 Image AppIcon(string path){
  if(!icons.ContainsKey(path)){
   var buf=Marshal.AllocHGlobal(1024);
   try{
    if(SHGetFileInfo(path,0,buf,1024,0x100)!=IntPtr.Zero){
     var h=Marshal.ReadIntPtr(buf);
     if(h!=IntPtr.Zero)try{icons[path]=Icon.FromHandle(h).ToBitmap();}finally{DestroyIcon(h);}
    }
   }finally{Marshal.FreeHGlobal(buf);}
   if(!icons.ContainsKey(path))icons[path]=SystemIcons.Application.ToBitmap();
  }
  return icons[path];
 }
 // The desktop surface is NOACTIVATE, so WinForms may never receive Deactivate.
 // Observe input only while a transient surface exists. Never consume the shell click.
 readonly Timer dismiss=new Timer{Interval=16};
 readonly ContextMenuStrip menu=new ContextMenuStrip{AutoClose=true};
 IntPtr focusAtOpen;
 bool wasPressed;
 static bool ButtonDown(){
  return GetAsyncKeyState(1)<0||GetAsyncKeyState(2)<0||GetAsyncKeyState(4)<0;
 }
 void WatchTransient(){
  if(!menu.Visible&&!drawer){dismiss.Stop();return;}
  focusAtOpen=GetForegroundWindow();
  wasPressed=ButtonDown();
  dismiss.Start();
 }
 void DismissTick(object sender,EventArgs e){
  if(!menu.Visible&&!drawer){dismiss.Stop();return;}
  IntPtr fg=GetForegroundWindow();
  bool pressed=ButtonDown(),click=pressed&&!wasPressed;
  wasPressed=pressed;
  bool escape=GetAsyncKeyState(27)<0;
  bool changed=fg!=IntPtr.Zero&&fg!=focusAtOpen&&fg!=Handle&&(!menu.Visible||fg!=menu.Handle);
  bool inMenu=menu.Visible&&menu.Bounds.Contains(Cursor.Position);
  if(inMenu&&click||menu.Visible&&menu.Controls.Cast<Control>().Any(c=>c.Capture))return;
  if(!escape&&!changed&&!click)return;
  bool outside=!Bounds.Contains(Cursor.Position)&&!inMenu;
  if(menu.Visible){
   menu.Close(escape?ToolStripDropDownCloseReason.Keyboard:ToolStripDropDownCloseReason.AppFocusChange);
   if(escape)return;
  }
  if(drawer&&(escape||changed||outside))CloseDrawer();
 }
 public DeskFold(){
  Text="DeskFold";DoubleBuffered=true;FormBorderStyle=FormBorderStyle.None;ShowInTaskbar=false;
  StartPosition=FormStartPosition.Manual;
  using(var g=CreateGraphics())scale=g.DpiX/96;
  int w;if(File.Exists(state)&&int.TryParse(File.ReadAllText(state),out w)&&(w==0||w>=45&&w<=90))width=w;
  tray.Icon=FolderBadge();tray.Text="DeskFold · 桌面分组";
  dismiss.Tick+=DismissTick;
  menu.Opened+=delegate{WatchTransient();};
  menu.Closed+=delegate{WatchTransient();};
  InitZoom();
  menu.Items.Add(new ToolStripSeparator());
  InitGlass();
  menu.Items.Add("回收站",null,delegate{
   CloseDrawer();
   Process.Start(new ProcessStartInfo("explorer.exe","shell:RecycleBinFolder"){UseShellExecute=true});
  });
  var hideSetting=new ToolStripMenuItem("隐藏已分组的桌面快捷方式"){Checked=File.Exists(Path.Combine(root,"hide.txt"))};
  hideSetting.Click+=delegate{
   var file=Path.Combine(root,"hide.txt");
   if(File.Exists(file))File.Delete(file);else File.WriteAllText(file,"1");
   hideSetting.Checked=File.Exists(file);foreach(var list in sets)list.Clear();Collect();DrawFrame();
  };
  menu.Items.Add(hideSetting);
  menu.Items.Add("打开图标目录",null,delegate{Process.Start(root);});
  menu.Items.Add("退出并恢复桌面",null,delegate{Close();});
  tray.ContextMenuStrip=ContextMenuStrip=menu;tray.Visible=true;
  InitDrawer();InitMenuGlass();
  Collect();InitMotion();
  pulse.Interval=250;pulse.Tick+=Tick;pulse.Start();
  FormClosing+=delegate{pulse.Stop();dismiss.Stop();tray.Visible=false;var badge=tray.Icon;tray.Dispose();badge.Dispose();Restore();};
 }
 [DllImport("user32.dll")] static extern bool ShowWindowAsync(IntPtr window,int command);
 readonly bool login=Environment.GetCommandLineArgs().Contains("--login");
 bool recover=Environment.GetCommandLineArgs().Contains("--recover-login");
 readonly HashSet<long> loginSeen=new HashSet<long>(), loginParked=new HashSet<long>();
 IntPtr loginTarget;
 void Stage(IntPtr fg){
  bool starting=login&&clock.ElapsedMilliseconds<180000;
  var now=DateTime.UtcNow;
  var stamp=File.GetLastWriteTimeUtc(stage);
  if(stamp!=mtime){
   string data=File.Exists(stage)?File.ReadAllText(stage).Trim():"[]";
   if(!data.EndsWith("]")&&data!="null")return;
   var next=new HashSet<long>(Regex.Matches(data,"\"Handle\"\\s*:\\s*(\\d+)").Cast<Match>().Select(m=>long.Parse(m.Groups[1].Value)));
   var restored=prev.Except(next).ToArray();
   if(restored.Length==1||restored.Contains(fg.ToInt64())){
    loginTarget=IntPtr.Zero;pending=restored.Contains(fg.ToInt64())?fg:new IntPtr(restored[0]);due=now.AddMilliseconds(300);
   }
   if(starting||recover)foreach(long handle in next)if(!loginSeen.Contains(handle))loginParked.Add(handle);
   recover=false;
   prev=next;mtime=stamp;
  }
  long id=fg.ToInt64();
  if(fg!=IntPtr.Zero&&!prev.Contains(id)&&(starting||loginParked.Contains(id))&&!IsIconic(fg)&&loginSeen.Add(id)){
   loginParked.Remove(id);
   if(!liveLayout&&width>0&&IsZoomed(fg)){
    loginTarget=pending=fg;due=now.AddMilliseconds(450);
   }
  }
  if(pending==IntPtr.Zero||now<due)return;
  if(now>due.AddSeconds(2)){pending=IntPtr.Zero;return;}
  if(pending!=fg||GetAsyncKeyState(1)<0)return;
  bool initial=loginTarget==fg;loginTarget=pending=IntPtr.Zero;
  if(liveLayout||width==0||IsIconic(fg)||GetWindow(fg,4)!=IntPtr.Zero||(GetWindowLong(fg,-16)&0xc40000)!=0xc40000||(GetWindowLong(fg,-20)&128)!=0)return;
  if(IsZoomed(fg)){
   // Restore a maximized startup window once. Leave later user maximizations alone.
   if(initial&&GetForegroundWindow()==fg&&ShowWindowAsync(fg,9)){
    pending=fg;due=now.AddMilliseconds(220);
   }
   return;
  }
  var r=Screen.FromHandle(fg).WorkingArea;var a=new int[4];
  if(!GetWindowRect(fg,a)||!r.Contains((a[0]+a[2])/2,(a[1]+a[3])/2)|| (a[2]-a[0]>=r.Width&&a[3]-a[1]>=r.Height))return;
  int w=r.Width*width/100,h=DefaultHeight(r,a[3]-a[1]);
  SetWindowPos(fg,IntPtr.Zero,r.Left+(r.Width-w)/2,r.Top+(r.Height-h)/2,w,h,0x4014);
 }
 void Tick(object sender,EventArgs e){
  var fg=GetForegroundWindow();
  TrackStage(fg);
  try{Stage(fg);}catch(IOException){}catch(UnauthorizedAccessException){}
  if(++count%8!=1)return;
  bool d=(int)Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize","AppsUseLightTheme",1)==0;
  if(d!=dark){dark=d;DrawFrame();}
  if(!drawer)return;
  if(targetGroup>=0){
   long[] m=new long[8];m[0]=64;GlobalMemoryStatusEx(m);
   stats="内存 "+(m[0]>>32)+"%";
   try{var drive=new DriveInfo(Path.GetPathRoot(root));if(drive.IsReady)stats+="   /   磁盘剩余 "+drive.AvailableFreeSpace/1073741824+" GB";}catch{}
   DrawFrame();
  }
 }
 int S(int x){return (int)Math.Round(x*scale);}
 static GraphicsPath Round(int x,int y,int w,int h,int rad){
  var p=new GraphicsPath();int d=rad*2;
  p.AddArc(x,y,d,d,180,90);p.AddArc(x+w-d,y,d,d,270,90);p.AddArc(x+w-d,y+h-d,d,d,0,90);p.AddArc(x,y+h-d,d,d,90,90);p.CloseFigure();return p;
 }
 static void Box(Graphics g,Color c,int x,int y,int w,int h,int r){
  using(var p=Round(x,y,w,h,r))using(var b=new SolidBrush(c))g.FillPath(b,p);
 }
 static void Label(Graphics g,string t,Color c,int x,int y,int w,int h,int size,bool bold){
  using(var f=new Font("Microsoft YaHei UI",size,bold?FontStyle.Bold:FontStyle.Regular,GraphicsUnit.Pixel))
  using(var b=new SolidBrush(c))using(var fmt=new StringFormat{Alignment=StringAlignment.Center,LineAlignment=StringAlignment.Center,Trimming=StringTrimming.EllipsisCharacter,FormatFlags=StringFormatFlags.NoWrap})g.DrawString(t,f,b,new RectangleF(x,y,w,h),fmt);
 }
 int Hit(Point pt){
  int x=(int)(pt.X/scale),y=(int)(pt.Y/scale);
  if(pt.X>=Width-S(78))return Math.Min(3,y/84);
  if(travel<.99f||targetGroup<0)return -1;
  if(open<0||x<8||x>=344||y<54||y>=306)return -1;
  int n=(y-54)/84*3+(x-8)/112;
  return n<sets[open].Count?n+4:-1;
 }
 protected override void OnMouseClick(MouseEventArgs e){
  if(e.Button!=MouseButtons.Left)return;
  int i=Hit(e.Location);if(i<0)return;
  if(i<4){bool close=pinned&&targetGroup==i;Expand(close?-1:i);pinned=!close;return;}
  var file=sets[open][i-4];CloseDrawer();
  try{Process.Start(new ProcessStartInfo(file){UseShellExecute=true});}catch(Exception err){tray.ShowBalloonTip(2500,"无法打开",err.Message,ToolTipIcon.Warning);}
 }
 void DrawArt(Graphics g,bool groups){
  g.TextRenderingHint=System.Drawing.Text.TextRenderingHint.AntiAliasGridFit;g.SmoothingMode=SmoothingMode.AntiAlias;g.ScaleTransform(scale,scale);
  var fg=dark?Color.WhiteSmoke:Color.FromArgb(30,39,58);
  var accent=dark?Color.FromArgb(56,66,83):Color.FromArgb(222,233,249);
  int x=0;
  if(groups){
  for(int i=0;i<4;i++){
   int y=i*84;var c=ColorTranslator.FromHtml(palette[i]);
   if(i==open||i==over)Box(g,accent,x+5,y+5,68,74,16);
   var icon=Path.Combine(root,(i+1)+(dark?"-dark.png":"-light.png"));
   if(!icons.ContainsKey(icon)&&File.Exists(icon))try{using(var img=Image.FromFile(icon))icons[icon]=new Bitmap(img);}catch{icons[icon]=null;}
   if(icons.ContainsKey(icon)&&icons[icon]!=null)g.DrawImage(icons[icon],x+18,y+10,42,42);
   else{
    Box(g,c,x+18,y+15,20,14,5);Box(g,c,x+18,y+19,42,30,6);
    Box(g,Color.FromArgb(195,Color.White),x+21,y+21,36,20,3);
    using(var p=Round(x+17,y+24,44,28,6))using(var b=new LinearGradientBrush(new Rectangle(x+17,y+24,44,28),ControlPaint.Light(c,.4f),c,90f))g.FillPath(b,p);
    Label(g,marks[i],Color.White,x+17,y+23,44,28,17,true);
   }
   Label(g,names[i],fg,x,y+54,78,22,12,false);
  }
  return;}
  if(open<0)return;
  Label(g,names[open],fg,12,10,84,35,16,true);
  Label(g,stats,fg,110,12,226,32,12,false);
  for(int i=0;i<sets[open].Count;i++){
   string file=sets[open][i];int u=8+i%3*112,v=54+i/3*84;
   if(over==i+4)Box(g,accent,u+2,v,108,81,14);
   g.DrawImage(AppIcon(file),u+38,v+9,36,36);
   Label(g,DisplayNameFor(file),fg,u+2,v+49,108,25,12,false);
  }
 }
 [STAThread]static void Main(string[] args){
  if(args.Contains("--compare")){SetProcessDPIAware();Application.EnableVisualStyles();Application.Run(new Compare());return;}
  bool first;using(var mutex=new System.Threading.Mutex(true,"Local\\YoloDeskFold",out first)){
   if(!first)return;
   Directory.CreateDirectory(root);SetProcessDPIAware();Application.EnableVisualStyles();
   try{if(!args.Contains("--restore"))Application.Run(new DeskFold());}finally{Restore();}
  }
 }
}




