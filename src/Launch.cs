using System;
using System.IO;
using System.Diagnostics;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Interop;
using System.Windows.Input;
using System.Windows.Markup;
using System.Windows.Threading;
using System.Threading;
class Launch {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr FindWindow(string cls,string title);
 [DllImport("user32.dll")]static extern bool GetWindowRect(IntPtr h,[Out]int[] r);
 [DllImport("user32.dll")]static extern bool PostMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
 [DllImport("user32.dll")]static extern bool DestroyIcon(IntPtr h);
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]struct Info {
  public IntPtr icon;public int index,attr;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=260)]public string name;
  [MarshalAs(UnmanagedType.ByValTStr,SizeConst=80)]public string type;
 }
 [DllImport("shell32.dll",CharSet=CharSet.Unicode)]static extern IntPtr SHGetFileInfo(string path,int attr,out Info info,int size,uint flags);
 [DllImport("user32.dll")]static extern int GetWindowLong(IntPtr h,int i);
 [DllImport("user32.dll")]static extern int SetWindowLong(IntPtr h,int i,int v);
 static bool argsForRender,windowTest,clicked;
 static Window w;static int tab;static bool closing,testing;static int columns;
 static T Get<T>(string id) where T:class{return (T)w.FindName(id);}
 static string desktop=Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory);
 static string common=Environment.GetFolderPath(Environment.SpecialFolder.CommonDesktopDirectory);
 static TextBox query;static WrapPanel tiles;static Button first;
 static List<Button> items=new List<Button>();
 static List<Tuple<string,Image>> queue=new List<Tuple<string,Image>>();
 static bool motion=SystemParameters.ClientAreaAnimation&&RenderCapability.Tier>0;
 static void Animate(Animatable x,DependencyProperty p,double a,double b,int ms,int delay=0){
  if(!motion)return;
  x.BeginAnimation(p,new DoubleAnimation(a,b,TimeSpan.FromMilliseconds(ms)){BeginTime=TimeSpan.FromMilliseconds(delay),EasingFunction=new CubicEase{EasingMode=EasingMode.EaseOut}});
 }
 static void Dismiss(){
  if(closing)return;closing=true;
  if(!motion){Hide();return;}
  var t=(TranslateTransform)Get<Border>("Surface").RenderTransform;
  Animate(t,TranslateTransform.YProperty,t.Y,7,86);
  var fade=new DoubleAnimation(w.Opacity,0,TimeSpan.FromMilliseconds(85));
  fade.Completed+=delegate{if(closing)Hide();};w.BeginAnimation(Window.OpacityProperty,fade);
 }
 static void Open(string path){
  try{
   if(!testing&&!windowTest)Process.Start(new ProcessStartInfo(path){UseShellExecute=true,WorkingDirectory=Path.GetDirectoryName(path)??desktop});
   Dismiss();
  }catch(Exception e){Get<TextBlock>("Count").Text=e.Message;}
 }
 static void Add(string path){
  string ext=Path.GetExtension(path).ToLowerInvariant();
  bool link=ext==".lnk"||ext==".url"||ext==".appref-ms";
  string name=link?Path.GetFileNameWithoutExtension(path):Path.GetFileName(path);
  int type=Directory.Exists(path)?2:link?1:3;
  var image=new Image{Height=36,Width=36,SnapsToDevicePixels=true,Stretch=Stretch.Uniform,StretchDirection=StretchDirection.DownOnly,RenderTransform=new TranslateTransform()};
  RenderOptions.SetBitmapScalingMode(image,BitmapScalingMode.HighQuality);
  var box=new StackPanel();
  var glyph=new TextBlock{Text=type==2?"\uE8B7":type==1?"\uE71B":"\uE8A5",FontFamily=new FontFamily("Segoe MDL2 Assets"),FontSize=29,Foreground=Brushes.LightSteelBlue,HorizontalAlignment=HorizontalAlignment.Center,VerticalAlignment=VerticalAlignment.Center};
  var holder=new Grid();holder.Children.Add(glyph);holder.Children.Add(image);
  image.Tag=glyph;
  box.Children.Add(holder);box.Children.Add(new TextBlock{Text=name,Margin=new Thickness(2,7,2,0),FontSize=12,TextTrimming=TextTrimming.CharacterEllipsis,TextAlignment=TextAlignment.Center,Width=93});
  var b=new Button{Content=box,Width=107,Height=89,Padding=new Thickness(0),Tag=type,ToolTip=path,Focusable=true};
  b.Click+=delegate{Open(path);};
  Action<double> lift=delegate(double y){var t=(TranslateTransform)image.RenderTransform;Animate(t,TranslateTransform.YProperty,t.Y,y,120);};
  b.MouseEnter+=delegate{lift(-2);};b.MouseLeave+=delegate{lift(0);};
  items.Add(b);queue.Add(Tuple.Create(path,image));
 }
 static void Icons(Tuple<string,Image>[] batch,int gen){
  foreach(var pair in batch){
   if(gen!=Volatile.Read(ref epoch))return;
   try{
    Info i;SHGetFileInfo(pair.Item1,0,out i,Marshal.SizeOf(typeof(Info)),0x100);
    if(i.icon==IntPtr.Zero)continue;
    BitmapSource bitmap;
    try{bitmap=Imaging.CreateBitmapSourceFromHIcon(i.icon,Int32Rect.Empty,BitmapSizeOptions.FromEmptyOptions());bitmap.Freeze();}finally{DestroyIcon(i.icon);}
    var img=pair.Item2;
    w.Dispatcher.BeginInvoke(DispatcherPriority.Background,new Action(delegate{img.Source=bitmap;((TextBlock)img.Tag).Visibility=Visibility.Hidden;}));
   }catch(Exception){}
  }
 }
 static void Filter(int n){
  tab=n;first=null;
  int index=0;
  foreach(Button b in Get<StackPanel>("Tabs").Children)b.Background=index++==n?new SolidColorBrush(Color.FromArgb(90,130,126,247)):Brushes.Transparent;
  string s=query.Text.Trim();
  Get<TextBlock>("Placeholder").Visibility=query.Text.Length==0?Visibility.Visible:Visibility.Hidden;
  tiles.Children.Clear();
  foreach(var b in items){
   if((tab!=0&&(int)b.Tag!=tab)||Path.GetFileName((string)b.ToolTip).IndexOf(s,StringComparison.CurrentCultureIgnoreCase)<0)continue;
   if(first==null)first=b;
   tiles.Children.Add(b);
  }
  Get<ScrollViewer>("Scroll").ScrollToHome();
  Get<TextBlock>("Count").Text=tiles.Children.Count+" 个项目    ·    Enter 打开    Esc 关闭";
  Get<TextBlock>("Empty").Visibility=first==null?Visibility.Visible:Visibility.Hidden;
 }
 static void Build(){
  using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("Launch.xaml"))w=(Window)XamlReader.Load(stream);
  query=Get<TextBox>("Search");tiles=Get<WrapPanel>("Tiles");
  Place();
  foreach(var f in Entries())Add(f);
  int j=0;foreach(Button b in Get<StackPanel>("Tabs").Children){int id=j++;b.Click+=delegate{Filter(id);query.Focus();};}
  query.TextChanged+=delegate{Filter(tab);};Filter(0);
  Get<Button>("Folder").Click+=delegate{Open(desktop);};Get<Button>("Exit").Click+=delegate{Dismiss();};
  w.PreviewKeyDown+=(o,e)=>{
   if(e.Key==Key.Escape){e.Handled=true;Dismiss();return;}
   if(first==null)return;
   if(e.Key==Key.Enter&&query.IsKeyboardFocusWithin){e.Handled=true;first.RaiseEvent(new RoutedEventArgs(Button.ClickEvent));return;}
   if(e.Key==Key.Down&&query.IsKeyboardFocusWithin){first.Focus();e.Handled=true;}
   if(e.Key==Key.Up&&first.IsFocused){query.Focus();e.Handled=true;}
  };
  w.Deactivated+=delegate{if(!windowTest&&!bench&&w.IsVisible)Dismiss();};
 }
 static void Place(){
  var work=SystemParameters.WorkArea;
  w.Width=Math.Min(748,work.Width-12);w.Height=Math.Min(556,work.Height-110);
  w.Left=work.Left+(work.Width-w.Width)/2;
  w.Top=Math.Max(work.Top,Math.Min(work.Bottom-4,SystemParameters.PrimaryScreenHeight-72)-w.Height);
  var r=new int[4];var bar=FindWindow("topbar",null);
  double anchor=0.5;
  if(bar!=IntPtr.Zero&&GetWindowRect(bar,r)&&r[1]>SystemParameters.PrimaryScreenHeight*.5&&r[1]<SystemParameters.PrimaryScreenHeight){
   w.Top=Math.Max(work.Top,Math.Min(work.Bottom,r[1]+6)-w.Height);
   anchor=Math.Max(.02,Math.Min(.98,(r[0]+30-w.Left)/w.Width));
  }
  columns=Math.Max(1,(int)((w.Width-92)/107));
  tiles.Width=columns*107;tiles.HorizontalAlignment=HorizontalAlignment.Center;
  var surface=Get<Border>("Surface");surface.RenderTransformOrigin=new Point(anchor,1);if(!(surface.RenderTransform is TranslateTransform))surface.RenderTransform=new TranslateTransform();
 }
 static string[] Entries(){
  var entries=new List<string>();
  foreach(var root in new[]{desktop,common}.Distinct(StringComparer.OrdinalIgnoreCase)){
    try{entries.AddRange(Directory.GetFileSystemEntries(root).Where(f=>!Path.GetFileName(f).Equals("desktop.ini",StringComparison.OrdinalIgnoreCase)&&!Path.GetFileName(f).Equals("Thumbs.db",StringComparison.OrdinalIgnoreCase)));}catch(IOException){}catch(UnauthorizedAccessException){}
  }
  if(testing&&argsForRender)entries=Enumerable.Range(1,30).Select(i=>"示例 "+i+".lnk").ToList();
  return entries.OrderBy(f=>Path.GetFileName(f),StringComparer.CurrentCultureIgnoreCase).ToArray();
 }
 static bool resident,bench;
 static int epoch;
 static readonly List<FileSystemWatcher> watches=new List<FileSystemWatcher>();
 static DispatcherTimer debounce;
 static void Watch(){
  debounce=new DispatcherTimer(DispatcherPriority.Background){Interval=TimeSpan.FromMilliseconds(260)};
  debounce.Tick+=delegate{
   debounce.Stop();
   ThreadPool.QueueUserWorkItem(delegate{
    var list=Entries();
    w.Dispatcher.BeginInvoke(DispatcherPriority.Background,new Action(delegate{
     items.Clear();queue.Clear();
     foreach(var path in list)Add(path);
     Filter(tab);LoadIcons();
    }));
   });
  };
  Action changed=delegate{w.Dispatcher.BeginInvoke(DispatcherPriority.Background,new Action(delegate{debounce.Stop();debounce.Start();}));};
  foreach(var path in new[]{desktop,common}.Distinct(StringComparer.OrdinalIgnoreCase)){
   try{
    var watcher=new FileSystemWatcher(path){NotifyFilter=NotifyFilters.FileName|NotifyFilters.DirectoryName|NotifyFilters.LastWrite};
    watcher.Created+=delegate{changed();};watcher.Deleted+=delegate{changed();};watcher.Renamed+=delegate{changed();};watcher.Changed+=delegate{changed();};watcher.Error+=delegate{changed();};
    watches.Add(watcher);watcher.EnableRaisingEvents=true;
   }catch(IOException){}catch(UnauthorizedAccessException){}catch(ArgumentException){}
  }
 }
 static void LoadIcons(){
  var batch=queue.ToArray();int gen=Interlocked.Increment(ref epoch);
  var worker=new Thread(new ThreadStart(delegate{Icons(batch,gen);})){IsBackground=true};
  worker.SetApartmentState(ApartmentState.STA);worker.Start();
 }
 static void Hide(){
  if(!resident){w.Close();return;}
  w.Hide();
  if(query.Text.Length>0)query.Clear();
  if(tab!=0)Filter(0);
  Get<ScrollViewer>("Scroll").ScrollToHome();
  w.UpdateLayout();
  closing=false;
 }
 static EventHandler measureFrame;
 static void Toggle(){
  if(w.IsVisible&&!closing){Dismiss();return;}
  closing=false;Place();
  w.BeginAnimation(Window.OpacityProperty,null);
  w.Opacity=1;
  var t=(TranslateTransform)Get<Border>("Surface").RenderTransform;
  Animate(t,TranslateTransform.YProperty,9,0,118);
  if(motion)w.BeginAnimation(Window.OpacityProperty,new DoubleAnimation(.74,1,TimeSpan.FromMilliseconds(78)));
  if(!w.IsVisible)w.Show();
  w.Activate();query.Focus();Keyboard.Focus(query);
  if(bench)CompositionTarget.Rendering+=measureFrame;
 }
 static IntPtr Handle(IntPtr h,int m,IntPtr wp,IntPtr lp,ref bool handled){
  if(m==0x8000+183){
   handled=true;
   w.Dispatcher.BeginInvoke(DispatcherPriority.Input,new Action(Toggle));
  }
  return IntPtr.Zero;
 }
 static void Preload(){
  var helper=new WindowInteropHelper(w);
  helper.EnsureHandle();
  var view=(FrameworkElement)w.Content;
  var sz=new Size(w.Width,w.Height);
  view.Measure(sz);view.Arrange(new Rect(sz));view.UpdateLayout();
  LoadIcons();Watch();
 }
 [DllImport("dwmapi.dll")]static extern int DwmFlush();
 static void Bench(){
  var clock=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(1100)};
  int count=0;long start=0;
  EventHandler frame=null;
  frame=delegate{
   CompositionTarget.Rendering-=frame;
   w.Dispatcher.BeginInvoke(DispatcherPriority.ContextIdle,new Action(delegate{
    DwmFlush();
    var dt=(Stopwatch.GetTimestamp()-start)*1000.0/Stopwatch.Frequency;
    File.AppendAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"warm2.txt"),dt.ToString("F2")+Environment.NewLine);
   }));
  };
  clock.Tick+=delegate{
   clock.Interval=TimeSpan.FromMilliseconds(245);
   if(w.IsVisible){Dismiss();return;}
   if(Environment.GetCommandLineArgs().Contains("--watch-test")){
    string f=Path.Combine(desktop,"sample.txt");
    if(count==0)File.WriteAllText(f,"fixture");
    if(count==2){if(items.Count!=1)throw new Exception("watch add");File.Delete(f);}
    if(count==4&&items.Count!=0)throw new Exception("watch delete");
   }
   if(++count>6){clock.Stop();Dispatcher.CurrentDispatcher.InvokeShutdown();return;}
   start=Stopwatch.GetTimestamp();
   measureFrame=frame;
   var handle=FindWindow(null,w.Title);
   if(handle==IntPtr.Zero||handle!=new WindowInteropHelper(w).Handle)throw new Exception("Hidden menu not addressable");
   PostMessage(handle,0x8000+183,IntPtr.Zero,IntPtr.Zero);
  };clock.Start();
 }
 [STAThread]static int Main(string[] args){
  testing=args.Contains("--test");argsForRender=args.Contains("--render");
  try{
   windowTest=args.Contains("--window-test");bench=args.Contains("--bench");resident=bench||args.Contains("--dock");
   if(bench&&args.Contains("--watch-test")){
    desktop=common=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"fixture");Directory.CreateDirectory(desktop);
   }
   Build();
   if(windowTest){
    w.Loaded+=delegate{
     var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(420)};
     timer.Tick+=delegate{
      timer.Stop();var t=(TranslateTransform)Get<Border>("Surface").RenderTransform;
      clicked=Math.Abs(t.Y)<.1 && w.IsVisible && tiles.Children.Count==items.Count;
      Get<Button>("Exit").RaiseEvent(new RoutedEventArgs(Button.ClickEvent));
     };timer.Start();
    };
   }
   if(testing){
    if(!argsForRender){
     Icons(queue.ToArray(),epoch);
     w.Dispatcher.Invoke(DispatcherPriority.ApplicationIdle,new Action(delegate{}));
     if(items.Count>0&&!queue.Any(entry=>entry.Item2.Source!=null))return 5;
    }
    if(args.Contains("--render")){
     var view=(FrameworkElement)w.Content;
     var size=new Size(w.Width,w.Height);
     view.Measure(size);view.Arrange(new Rect(size));view.UpdateLayout();
     var bmp=new RenderTargetBitmap((int)w.Width,(int)w.Height,96,96,PixelFormats.Pbgra32);
     bmp.Render(view);
     var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(bmp));
     using(var f=File.Create(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,@"..\..\menu-test.png")))png.Save(f);
    }
    query.Text="__SilkStage_no_match_5821";if(first!=null)return 3;
    query.Clear();int sum=0;for(int i=1;i<=3;i++){Filter(i);sum+=tiles.Children.Count;}Filter(0);
    if(sum!=items.Count||items.Count!=tiles.Children.Count)return 4;
    File.WriteAllText(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,@"..\..\launcher-test.txt"),"Total "+sum+"; icons "+queue.Count(entry=>entry.Item2.Source!=null)+"; search, tabs, reset passed");return 0;
   }
   bool isNew;using(var mutex=new Mutex(true,@"Local\SilkStageLaunch"+(bench||windowTest?Process.GetCurrentProcess().Id.ToString():""),out isNew)){
    if(!isNew){var old=FindWindow(null,w.Title);if(old!=IntPtr.Zero)PostMessage(old,0x8000+183,IntPtr.Zero,IntPtr.Zero);return 0;}
    w.SourceInitialized+=delegate{var helper=new WindowInteropHelper(w);SetWindowLong(helper.Handle,-20,GetWindowLong(helper.Handle,-20)|0x80);var source=HwndSource.FromHwnd(helper.Handle);source.CompositionTarget.BackgroundColor=Colors.Transparent;source.AddHook(Handle);};
    w.Closed+=delegate{w.Dispatcher.BeginInvokeShutdown(DispatcherPriority.Background);};
    if(resident){
     Preload();
     if(bench)Bench();
     else{
      var parent=Process.GetProcessById(int.Parse(args[1]));
      var dispatcher=w.Dispatcher;
      parent.Exited+=delegate{dispatcher.BeginInvokeShutdown(DispatcherPriority.Send);};
      parent.EnableRaisingEvents=true;
      if(parent.HasExited)return 0;
      string pending=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),@"YoloDesktop\Bar\launch-"+Process.GetCurrentProcess().Id+".pending");
      if(args.Contains("--show")||File.Exists(pending)){File.Delete(pending);Toggle();}
     }
    }else{LoadIcons();Toggle();}
    Dispatcher.Run();if(windowTest&&!clicked)return 7;
   }return 0;
  }catch(Exception ex){File.WriteAllText(Path.Combine(Path.GetTempPath(),"SilkLaunch-error.log"),ex.ToString());return 1;}
 }
}

