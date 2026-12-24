using System;
using System.Runtime.InteropServices;
using System.Diagnostics;
using System.IO;
using System.Threading;
using System.ComponentModel;
class IsolationTest {
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]struct Startup {
  public int size; public string reserved,desktop,title;
  public int x,y,w,h,cx,cy,fill,flags;
  public short show,pad; public IntPtr data,input,output,error;
 }
 [StructLayout(LayoutKind.Sequential)]struct Info{public IntPtr process,thread;public int pid,tid;}
 [DllImport("user32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern IntPtr CreateDesktop(string name,IntPtr dev,IntPtr dm,int flags,uint access,IntPtr sa);
 [DllImport("user32.dll")]static extern bool CloseDesktop(IntPtr h);
 [DllImport("kernel32.dll")]static extern bool CloseHandle(IntPtr h);
 [DllImport("kernel32.dll",CharSet=CharSet.Unicode,SetLastError=true)]static extern bool CreateProcess(string file,string args,IntPtr a,IntPtr b,bool inherit,int flags,IntPtr env,string cwd,ref Startup start,out Info info);
 static string desk="SilkTest"+Guid.NewGuid().ToString("N");
 [DllImport("kernel32.dll")]static extern uint WaitForSingleObject(IntPtr h,int ms);
 [DllImport("kernel32.dll")]static extern bool GetExitCodeProcess(IntPtr h,out int code);
 class Child:IDisposable{
  public Info pi;
  public bool WaitForExit(int ms){return WaitForSingleObject(pi.process,ms)==0;}
  public int ExitCode{get{int code; GetExitCodeProcess(pi.process,out code);return code;}}
  public bool HasExited{get{return WaitForExit(0);}}
  public void Dispose(){CloseHandle(pi.process);}
 }
 static Child Run(string file,string args){
  var s=new Startup{desktop=desk,size=Marshal.SizeOf(typeof(Startup))};Info pi;
  if(!CreateProcess(file,"\""+file+"\" "+args,IntPtr.Zero,IntPtr.Zero,false,0,IntPtr.Zero,Path.GetDirectoryName(file),ref s,out pi))throw new Win32Exception();
  CloseHandle(pi.thread);return new Child{pi=pi};
 }
 static int Main(string[] args){try{return Test(args);}catch(Exception e){Console.WriteLine(e.GetType().Name+" "+e.Message+" "+e.StackTrace);return 9;}}
 static int Test(string[] args){
  if(Process.GetProcessesByName("StageManagerForWindows").Length>0)return 2;
  var h=CreateDesktop(desk,IntPtr.Zero,IntPtr.Zero,0,0x01ff,IntPtr.Zero);
  if(h==IntPtr.Zero)throw new Win32Exception();
  try{
   foreach(var arg in args){
    var file=Path.GetFullPath(arg);
    if(file.EndsWith("ZoomTests.exe")){
      using(var z=Run(file,"")){if(!z.WaitForExit(15000)||z.ExitCode!=0)return 6;Console.WriteLine("Zoom tests passed");}continue;
    }
    var dir=Path.Combine(Path.GetTempPath(),desk+Guid.NewGuid().ToString("N"));
    Directory.CreateDirectory(dir);
    Environment.SetEnvironmentVariable("STAGEMANAGER_DATA_DIR",dir);
    File.Copy(@"test-settings.json",Path.Combine(dir,"settings.json"));
    using(var p=Run(file,"--mygo-opened-at-login")){
      try{
       if(p.WaitForExit(3500)){Console.WriteLine("Startup exit {0}",p.ExitCode);return 3;}
       var proc=Process.GetProcessById(p.pi.pid);var cpu=proc.TotalProcessorTime;
       Thread.Sleep(6000);proc.Refresh();
       Console.WriteLine("{0}  idle 6s CPU time {1:F1}ms, working set {2:F1} MiB, private {3:F1} MiB",arg,(proc.TotalProcessorTime-cpu).TotalMilliseconds,proc.WorkingSet64/1048576.0,proc.PrivateMemorySize64/1048576.0);
       if(arg.StartsWith("dist"))using(var z=Run(Path.GetFullPath("ZoomTests.exe"),"")){if(!z.WaitForExit(10000)||z.ExitCode!=0)Console.WriteLine("Zoom failed");else Console.WriteLine("Zoom passed");}
       using(var stop=Run(file,"--quit")){if(!stop.WaitForExit(5000)||!p.WaitForExit(5000))return 4;}
       Console.WriteLine("Normal exit {0}",p.ExitCode);
       if(p.ExitCode!=0)return 5;
      }finally{if(!p.HasExited){Process.GetProcessById(p.pi.pid).Kill();p.WaitForExit(3000);}}
    }
    Directory.Delete(dir,true);
   }
   return 0;
  }finally{CloseDesktop(h);}
 }
}


