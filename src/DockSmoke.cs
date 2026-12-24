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
  var h=CreateDesktop(desk,IntPtr.Zero,IntPtr.Zero,0,0x01ff,IntPtr.Zero);
  if(h==IntPtr.Zero)throw new Win32Exception();
  try{
   var file=Path.GetFullPath(@"dock\msvc\release\topbar.exe");
   using(var p=Run(file,"--silk-test")){
    if(!p.WaitForExit(6000)){Process.GetProcessById(p.pi.pid).Kill();return 3;}
    if(p.ExitCode!=0){Console.WriteLine("startup failed {0:X8}",p.ExitCode);return 2;}
   }
   Console.WriteLine("Native startup passed");
   using(var p=Run(file,"--preview menu")){
    if(p.WaitForExit(1800)){Console.WriteLine("preview failed {0:X8}",p.ExitCode);return 4;}
    using(var proc=Process.GetProcessById(p.pi.pid)){proc.Kill();p.WaitForExit(2000);}
   }
   Console.WriteLine("Isolated menu process passed");
   using(var popup=Run(Path.GetFullPath(@"dist\app\SilkLaunch.exe"),"--window-test")){
    if(!popup.WaitForExit(9000)){Process.GetProcessById(popup.pi.pid).Kill();return 5;}
    if(popup.ExitCode!=0){Console.WriteLine("popup failed {0}",popup.ExitCode);return 6;}
    Console.WriteLine("Launcher live layout, animation and close button passed");
   }
   return 0;
  }finally{CloseDesktop(h);}
 }
}
