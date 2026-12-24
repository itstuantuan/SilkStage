using System;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Diagnostics;
using System.Reflection;
using System.Linq;
using System.Threading.Tasks;
using Microsoft.Win32;

class Panel {
 static string home=AppDomain.CurrentDomain.BaseDirectory, bin=Path.Combine(home,"app");
 static string local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
 static string[] parts={"topbar","StageManagerForWindows","DeskFold"};
 static string[] labels={"悬浮底栏","台前调度","桌面抽屉"};
 const string run=@"Software\Microsoft\Windows\CurrentVersion\Run";
 static Window w;
 static T Find<T>(string id) where T:class {return (T)w.FindName(id);}
 static CheckBox Check(string id){return Find<CheckBox>(id);}
 static void Hint(string s){Find<TextBlock>("Hint").Text=s;}
 static string Flag(int i){return Path.Combine(bin,"part"+i+".on");}
 static bool On(int i){return File.Exists(Flag(i));}
 static void Seed(string name,string target) {
  string dir=Path.Combine(bin,"defaults",name);
  foreach(string f in Directory.GetFiles(dir,"*",SearchOption.AllDirectories)){
   string dest=Path.Combine(name=="rtaskmgr"?Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData):local,target,name,f.Substring(dir.Length+1));
   if(File.Exists(dest))continue;
   Directory.CreateDirectory(Path.GetDirectoryName(dest));
   if(name=="Stage" && Path.GetFileName(f)=="settings.json"){
    var displays=System.Windows.Forms.Screen.AllScreens.Where(x=>!x.Primary).ToDictionary(x=>x.DeviceName,x=>false);
    var json=new System.Web.Script.Serialization.JavaScriptSerializer().Serialize(displays);
    File.WriteAllText(dest,File.ReadAllText(f).Insert(1,"\"displays\":"+json+","));
   }else File.Copy(f,dest);
  }
 }
 static void Defaults(bool[] enabled){
  if(enabled[1])Seed("Stage","SilkStage");
  if(enabled[2])Seed("Drawer","SilkStage");
  if(enabled[0]){Seed("Bar","YoloDesktop");Seed("WinRust","YoloDesktop");}
 }
 static int Control(string args){
  using(var p=Process.Start(new ProcessStartInfo(Path.Combine(bin,"DesktopControl.exe"),args){WorkingDirectory=bin,UseShellExecute=false})){
   p.WaitForExit();return p.ExitCode;
  }
 }
 static bool Own(int i){
  foreach(var p in Process.GetProcessesByName(parts[i]))using(p){
   try{if(String.Equals(Path.GetDirectoryName(p.MainModule.FileName),bin,StringComparison.OrdinalIgnoreCase))return true;}catch{}
  }return false;
 }
 static void Status(){
  var active=Enumerable.Range(0,3).Where(Own).Select(i=>labels[i]).ToArray();
  Find<TextBlock>("State").Text=active.Length==0?"●  未启动":"●  "+String.Join("  ·  ",active);
 }
 [System.Runtime.InteropServices.DllImport("user32.dll",CharSet=System.Runtime.InteropServices.CharSet.Unicode)]static extern IntPtr FindWindow(string cls,string title);
 [System.Runtime.InteropServices.DllImport("user32.dll")]static extern bool PostMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
 static string Setting(string file){return Path.Combine(local,"YoloDesktop",file);}
 const string topOff=@"Bar\silk-top-off.txt";
 [System.Runtime.InteropServices.DllImport("dwmapi.dll")]static extern int DwmSetWindowAttribute(IntPtr hwnd,int attr,ref int value,int size);
 static void Theme(bool dark){
  var keys=new[]{"Page","Surface","Ink","Muted","Track","Status","Rule"};
  var palette=dark?new[]{"#131621","#202534","#F0F3FC","#AEB8D0","#51596B","#B6AEFF","#323B50"}:new[]{"#F5F6FA","#FFFFFF","#20243A","#687189","#D9DDE7","#5752C4","#EFF0F5"};
  for(int i=0;i<keys.Length;i++)w.Resources[keys[i]]=new SolidColorBrush((Color)ColorConverter.ConvertFromString(palette[i]));
  var hwnd=new System.Windows.Interop.WindowInteropHelper(w).Handle;
  int value=dark?1:0;
  if(hwnd!=IntPtr.Zero&&DwmSetWindowAttribute(hwnd,20,ref value,4)!=0)DwmSetWindowAttribute(hwnd,19,ref value,4);
 }
 static void SyncTheme(){
  Theme((int)Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize","AppsUseLightTheme",1)==0);
 }
 const string hide=@"WinRust\autohide.txt",island=@"Bar\topbar-island.txt";
 static bool ReadOption(string path,string value,bool fallback){return File.Exists(Setting(path))?File.ReadAllText(Setting(path)).Trim()==value:fallback;}
 static void Apply(bool[] enabled,bool login,bool keep,bool show,bool top){
  if(!enabled.Any(x=>x))throw new Exception("请至少选择一个组件，或点击退出并恢复桌面。");
  int code=Control("--probe "+String.Join(" ",Enumerable.Range(0,3).Where(i=>enabled[i])));
  if(code!=0)throw new Exception(code>=10&&code<=12?"请先退出其他目录的"+labels[code-10]+"。":"组件检查失败");
  Defaults(enabled);
  if(enabled[0]){
   File.WriteAllText(Setting(hide),keep?"0":"2");
   File.WriteAllText(Setting(island),show?"1":"0");
   if(top)File.Delete(Setting(topOff));else File.WriteAllText(Setting(topOff),"1");
   if(Own(0)){
    var h=FindWindow("topbar",null);
    if(h!=IntPtr.Zero){
     PostMessage(h,0x8000+182,new IntPtr(show?1:0),IntPtr.Zero);
     PostMessage(h,0x8000+182,new IntPtr(keep?2:3),IntPtr.Zero);
     PostMessage(h,0x8000+182,new IntPtr(4),IntPtr.Zero);
    }
   }
  }
  if(Enumerable.Range(0,3).Any(i=>!enabled[i]&&Own(i)) && Control("--stop")!=0)throw new Exception("请先退出已运行的组件。");
  for(int i=0;i<3;i++){if(enabled[i])File.WriteAllText(Flag(i),"");else File.Delete(Flag(i));}
  if(Control("--start")!=0)throw new Exception("启动失败，请检查组件冲突。");
  using(var key=Registry.CurrentUser.CreateSubKey(run)){
   if(login)key.SetValue("SilkStage","\""+Path.Combine(home,"SilkStage.exe")+"\" --login");
   else key.DeleteValue("SilkStage",false);
  }
 }
 static async void Action(string id){
  bool[] enabled={Check("Bar").IsChecked==true,Check("Stage").IsChecked==true,Check("Drawer").IsChecked==true};
  if(id=="Apps"){Process.Start(Path.Combine(bin,"SilkLaunch.exe"));return;}
  bool login=Check("Login").IsChecked==true,keep=Check("Fixed").IsChecked==true,show=Check("Island").IsChecked==true,top=Check("TopMenu").IsChecked==true;
  w.IsEnabled=false;
  Hint("正在处理…");
  try{
   await Task.Run(delegate{
    if(id=="Start")Apply(enabled,login,keep,show,top);
    if(id=="Stop"&&Control("--stop")!=0)throw new Exception("请从托盘退出仍在运行的组件。");
    if(id=="Tasks"){Seed("rtaskmgr","YoloDesktop");Process.Start(Path.Combine(bin,"rtaskmgr-win32.exe"));}
    if(id=="Settings"){
     if(!Own(1))throw new Exception("请先勾选台前调度并点击应用并启动。");
     if(Control("--stage")!=0)throw new Exception("无法打开调度设置。");
    }
   });
   Hint(id=="Stop"?"已退出，保留上次选择。":"关闭控制台后，已启动的组件继续运行。");
   Status();
   if(id=="Start")w.Close();
  }catch(Exception e){Hint(e.Message);}finally{w.IsEnabled=true;}
 }
 [STAThread] static int Main(string[] args){
  try{
   if(args.Contains("--login"))return Control("--start");
   if(args.Contains("--stop"))return Control("--stop");
   using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("Panel.xaml"))w=(Window)XamlReader.Load(stream);
   SyncTheme();
   w.SourceInitialized+=delegate{
    SyncTheme();
    var source=(System.Windows.Interop.HwndSource)PresentationSource.FromVisual(w);
    source.AddHook(delegate(IntPtr hwnd,int msg,IntPtr wp,IntPtr lp,ref bool handled){
     if(msg==0x1A||msg==0x31A||msg==0x15)SyncTheme();
     return IntPtr.Zero;
    });
   };
   Check("TopMenu").IsChecked=!File.Exists(Setting(topOff));
   Check("Bar").IsChecked=On(0);Check("Stage").IsChecked=On(1);Check("Drawer").IsChecked=On(2);
   using(var key=Registry.CurrentUser.OpenSubKey(run))Check("Login").IsChecked=key!=null&&key.GetValue("SilkStage")!=null;
   Check("Fixed").IsChecked=ReadOption(hide,"0",true);
   Check("Island").IsChecked=ReadOption(island,"1",false);
   foreach(string id in new[]{"Start","Stop","Settings","Tasks","Apps"})Find<Button>(id).Click+=delegate{Action(id);};
   Action preview=delegate{
    bool bar=Check("Bar").IsChecked==true;
    Check("TopMenu").IsEnabled=Check("Fixed").IsEnabled=Check("Island").IsEnabled=bar;
    Find<Border>("Dock").Visibility=bar?Visibility.Visible:Visibility.Hidden;
    Hint(bar?"底栏会接管任务栏，退出时自动恢复。":"保留 Windows 任务栏和现有桌面文件。");
   };
   Check("Bar").Checked+=delegate{preview();};Check("Bar").Unchecked+=delegate{preview();};
   preview(); Status();
   if(args.Contains("--test")){
    local=Path.Combine(Path.GetTempPath(),"SilkStage-"+Guid.NewGuid().ToString("N"));
    try{
     Defaults(new[]{true,true,true});
     string file=Path.Combine(local,@"SilkStage\Stage\settings.json");
     File.Copy(file,Path.Combine(home,"../test-settings.json"),true);
     File.WriteAllText(file,"test"); Defaults(new[]{true,true,true});
     if(File.ReadAllText(file)!="test"||File.Exists(Path.Combine(local,@"SilkStage\Drawer\hide.txt")))throw new Exception("defaults");
     if(args.Contains("--light"))Theme(false);if(args.Contains("--dark"))Theme(true);
     var view=(FrameworkElement)w.Content;
     view.Measure(new Size(754,559));view.Arrange(new Rect(0,0,754,559));view.UpdateLayout();
     var bmp=new RenderTargetBitmap(754,559,96,96,PixelFormats.Pbgra32);
     var surface=new DrawingVisual();
     using(var dc=surface.RenderOpen()){dc.DrawRectangle(w.Background,null,new Rect(0,0,754,559));dc.DrawRectangle(new VisualBrush(view),null,new Rect(26,19,view.ActualWidth,view.ActualHeight));}
     bmp.Render(surface);
     var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(bmp));
     using(var f=File.Create(Path.Combine(home,"../panel.png")))png.Save(f);
    }finally{if(Directory.Exists(local))Directory.Delete(local,true);}
    return Control("--probe");
   }
   w.ShowDialog();return 0;
  }catch(Exception e){if(args.Contains("--test"))File.WriteAllText(Path.Combine(home,"../error.log"),e.ToString());else MessageBox.Show(e.Message,"SilkStage");return 1;}
 }
}

