using System;
using System.Drawing;
using System.Windows.Forms;
using System.Diagnostics;

class ZoomTests {
 [STAThread] public static int Main(){
  try{DeskFold.TestZoom();return 0;}catch(Exception ex){Console.WriteLine(ex);return 1;}
 }
}
partial class DeskFold {
 DeskFold(bool testing){scale=1;}
 class Fixture:Form{
  protected override bool ShowWithoutActivation{get{return true;}}
 }
 static void Check(bool ok,string name){if(!ok)throw new Exception(name);}
 static void WaitForResize(DeskFold d){
  var sw=Stopwatch.StartNew();
  while(sw.ElapsedMilliseconds<450){
   Application.DoEvents();System.Threading.Thread.Sleep(5);
  }
  Check(!d.resizeFrames.Enabled,"timer did not stop");
 }
 internal static void TestZoom(){
  SetProcessDPIAware();
  var area=new Rectangle(-1920,40,1920,1040);
  var start=Center(area,1248,800);
  foreach(double target in new double[]{1,600,980,1400,20000}){
   var r=ScaleStage(area,start,target);
   Check(area.Contains(r)&&Math.Abs(r.Width*800.0/1248-r.Height)<1,"proportional bounds");
   Check(Math.Abs(r.Left+r.Right-area.Left-area.Right)<=1&&Math.Abs(r.Top+r.Bottom-area.Top-area.Bottom)<=1,"center");
   Check(Tween(start,r,0)==start&&Tween(start,r,1)==r,"animation endpoints");
  }
  using(var d=new DeskFold(true))using(var f=new Fixture()){
   var handle=d.Handle;
   d.InitZoom();
   try{
    Check(d.hook!=IntPtr.Zero,"hook");
    var screen=Screen.PrimaryScreen;
    area=screen.WorkingArea;
    f.Text="窗口缩放测试";
    f.ShowInTaskbar=true;
    f.StartPosition=FormStartPosition.Manual;
    f.Bounds=Center(area,area.Width*65/100,area.Height*80/100);
    f.Show();Application.DoEvents();
    d.TrackStage(f.Handle);
    Check(d.StageActive(screen.DeviceName),"no active stage");
    Check(d.Eligible(f.Handle),"fixture eligibility");
    start=f.Bounds;
    d.BeginZoom(f.Handle,120,true);
    d.BeginZoom(f.Handle,120,true);
    WaitForResize(d);
    Console.WriteLine("start {0}, enlarged {1}",start,f.Bounds);
    Check(f.Width>start.Width&&f.Height>start.Height,"enlarge");
    d.BeginZoom(f.Handle,0,true);WaitForResize(d);
    Check(f.Bounds==start,"restore");
    d.width=69;d.previewWindow=f.Handle;d.PreviewSize();WaitForResize(d);
    Check(f.Width==area.Width*69/100,"slider preview");
    d.liveLayout=true;Check(!d.Eligible(f.Handle),"live mode");
    Console.WriteLine("PASS: bounds, animation, hook, stage, resize, restore, slider, live mode");
   }finally{UnhookWindowsHookEx(d.hook);d.resizeFrames.Dispose();}
  }
 }
}
