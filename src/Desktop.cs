using System;
using System.IO;
using System.Net;
using System.Text;
using System.Linq;
using System.Windows.Forms;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Reflection;
using System.Diagnostics;
using System.Threading;
using System.Text.RegularExpressions;
using System.Drawing;
class Desktop {
 const string Repo="https://github.com/cyancity/yolo-desktop",Name="SilkStage";
 static string root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"YoloDesktop");
 static string At(string path){return Path.Combine(path.StartsWith("Bar\\") ? root : Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"SilkStage"),path);}
 static string bin=Application.StartupPath;
 static string[] files={"topbar.exe","StageManagerForWindows.exe","DeskFold.exe"};
 static bool Has(string feature){return File.Exists(Path.Combine(bin,feature+".on"));}
 static string Hash(string path){using(var f=File.OpenRead(path))using(var h=SHA256.Create())return BitConverter.ToString(h.ComputeHash(f)).Replace("-","");}
 static string Verify(string manifest,string file){
  string[] p=manifest.Trim().Split(' ');
  if(p.Length!=3||!Regex.IsMatch(p[0],@"^\d+\.\d+\.\d+$")||!Regex.IsMatch(p[1],"^[0-9A-F]{64}$"))throw new InvalidDataException();
  using(var key=new RSACryptoServiceProvider())
  using(var r=new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("PublicKey"))){
   key.PersistKeyInCsp=false;key.FromXmlString(r.ReadToEnd());
   if(!key.VerifyData(Encoding.ASCII.GetBytes(p[0]+" "+p[1]),"SHA256",Convert.FromBase64String(p[2])))throw new InvalidDataException("更新签名无效");
  }
  if(file!=null&&Hash(file)!=p[1])throw new InvalidDataException("更新校验失败");
  return p[0];
 }
 static Process Start(string exe,string args){
  var p=new ProcessStartInfo(exe,args){WorkingDirectory=Path.GetDirectoryName(exe),UseShellExecute=false};
  // SilkStage's own Rust dock reads its profile directly from LocalAppData.
  p.EnvironmentVariables["STAGEMANAGER_DATA_DIR"]=At("Stage");
  if(Has("measure"))p.EnvironmentVariables["YOLO_STAGE_TIMINGS"]=At("frames.log");
  return Process.Start(p);
 }
 static string Read(string f){return File.ReadAllText(Path.Combine(bin,f)).Trim();}
 // No API tokens in settings or in the public installer. Only the maintainer opts in.
 static bool Preview(){return File.Exists(At("preview.on"));}
 static string Gh(string args){
  string gh=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),@"GitHub CLI\gh.exe");
  var info=new ProcessStartInfo(gh,args){UseShellExecute=false,CreateNoWindow=true,RedirectStandardOutput=true,RedirectStandardError=true,WorkingDirectory=root};
  info.EnvironmentVariables["GH_PROMPT_DISABLED"]="1";
  info.EnvironmentVariables["GH_NO_UPDATE_NOTIFIER"]="1";
  using(var p=Process.Start(info)){
   var output=p.StandardOutput.ReadToEndAsync();var errors=p.StandardError.ReadToEndAsync();
   if(!p.WaitForExit(60000)){p.Kill();throw new TimeoutException();}
   if(p.ExitCode!=0)throw new IOException("无法读取预览草稿，请检查 GitHub CLI 登录状态。");
   return output.Result.Trim();
  }
 }
 static string Draft(){
  var text=Gh("release list -R cyancity/yolo-desktop --limit 20 --json tagName,isDraft --jq \".[] | select(.isDraft) | .tagName\"");
  return text.Split('\n').Select(x=>x.Trim()).Where(x=>Regex.IsMatch(x,@"^v\d+\.\d+\.\d+$"))
   .OrderByDescending(x=>new Version(x.Substring(1))).FirstOrDefault();
 }
 static void GetDraftAsset(string tag,string name,string path){
  Gh("release download "+tag+" -R cyancity/yolo-desktop -p "+name+" --output \""+path+"\"");
 }
 const string Mirror="https://gitee.com/santangai_0/yolo-desktop/releases/download/";
 class FeedClient:WebClient{
  protected override WebRequest GetWebRequest(Uri uri){
   var req=base.GetWebRequest(uri);req.Timeout=15000;
   var http=req as HttpWebRequest;if(http!=null)http.ReadWriteTimeout=30000;
   return req;
  }
 }
 static void Fetch(bool manual,bool test=false,bool mirrorOnly=false){
  ServicePointManager.SecurityProtocol=SecurityProtocolType.Tls12;
  using(var wc=new FeedClient()){
   var installed=new Version(Read("version.txt"));
   wc.Headers["User-Agent"]="YOLODesktop/"+installed;
   var cacheBust="?channel=stable&ts="+DateTime.UtcNow.Ticks;
   bool mirror=mirrorOnly;
   string tag=!mirrorOnly&&(Preview()||test)?Draft():null;
   if(test&&!mirrorOnly&&tag==null)throw new InvalidDataException("Missing draft");
   string manifest;
   if(tag!=null){
    string tmp=At("manifest-"+Guid.NewGuid().ToString("N")+".tmp");
    try{GetDraftAsset(tag,"update.txt",tmp);manifest=File.ReadAllText(tmp);}
    finally{if(File.Exists(tmp))File.Delete(tmp);}
   }else if(mirrorOnly)manifest=wc.DownloadString(Mirror+"latest/update.txt"+cacheBust);
   else{
    try{manifest=wc.DownloadString(Repo+"/releases/latest/download/update.txt"+cacheBust);}
    catch(WebException){mirror=true;manifest=wc.DownloadString(Mirror+"latest/update.txt"+cacheBust);}
   }
   string v=Verify(manifest,null);
   if(tag!=null&&tag!="v"+v)throw new InvalidDataException("草稿版本不匹配");
   if(!test&&new Version(v)<=installed){if(manual)MessageBox.Show("当前版本 "+installed+(Preview()?" · 先行体验":" · 正式通道")+"，暂无新版。",Name);return;}
   string marker=At("notified.txt");
   if(!test){
    if(!manual&&File.Exists(marker)&&File.ReadAllText(marker)==v)return;
    if(!manual)File.WriteAllText(marker,v);
    if(MessageBox.Show("YOLO Desktop "+v+(tag==null?" 已发布。":" 先行体验已就绪。")+"下载并验证安装包？安装时将重启所选桌面组件。",Name,MessageBoxButtons.YesNo)!=DialogResult.Yes)return;
   }
   string path=At("YOLO-Desktop-"+v+".exe");
   string part=path+"."+Guid.NewGuid().ToString("N")+".part";
   try{
    if(tag!=null)GetDraftAsset(tag,"YOLO-Desktop.exe",part);
    else{
     string file="v"+v+"/YOLO-Desktop.exe";
     if(mirror)wc.DownloadFile(Mirror+file,part);
     else try{wc.DownloadFile(Repo+"/releases/download/"+file,part);}
     catch(WebException){wc.DownloadFile(Mirror+file,part);}
    }
    Verify(manifest,part);
    if(test)return;
    if(File.Exists(path))File.Replace(part,path,null);else File.Move(part,path);
    Start(path,"");
   }finally{if(File.Exists(part))File.Delete(part);}
  }
 }
 delegate bool EnumProc(IntPtr hwnd,IntPtr param);
 [DllImport("user32.dll")]static extern bool EnumWindows(EnumProc cb,IntPtr arg);
 [DllImport("user32.dll")]static extern int GetWindowThreadProcessId(IntPtr h,out int id);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)]static extern int GetClassName(IntPtr h,StringBuilder buf,int len);
 [DllImport("user32.dll")]static extern bool PostMessage(IntPtr h,int msg,IntPtr w,IntPtr l);
 static bool Own(Process p){
  try{return string.Equals(Path.GetDirectoryName(p.MainModule.FileName),bin,StringComparison.OrdinalIgnoreCase);}catch{return false;}
 }
 // A Windows process can report its final exit code before its last thread
 // disappears. Keep inaccessible live processes in the collision check.
 static bool Active(Process p){
  try{return !p.HasExited;}catch(InvalidOperationException){return false;}catch(System.ComponentModel.Win32Exception){return true;}
 }
 static Process[] Running(int i){
  int sid=Process.GetCurrentProcess().SessionId;
  return Process.GetProcessesByName(Path.GetFileNameWithoutExtension(files[i])).Where(p=>Active(p)&&p.SessionId==sid).ToArray();
 }
 [DllImport("kernel32.dll")] static extern bool IsProcessInJob(IntPtr process, IntPtr job, out bool member);
 [DllImport("kernel32.dll")] static extern bool QueryInformationJobObject(IntPtr job,int kind,IntPtr data,int size,IntPtr written);
 static string DockJob(Process bar){
  bool member;
  if(!IsProcessInJob(bar.Handle,IntPtr.Zero,out member))return "unknown";
  if(!member)return "none";
  // JOBOBJECT_EXTENDED_LIMIT_INFORMATION, x64. Query only our own inherited job.
  var buf=Marshal.AllocHGlobal(144);
  try{
   if(IntPtr.Size!=8||!QueryInformationJobObject(IntPtr.Zero,9,buf,144,IntPtr.Zero))return "member";
   return (Marshal.ReadInt32(buf,16)&0x2000)!=0?"kill-on-close":"member";
  }finally{Marshal.FreeHGlobal(buf);}
 }
 static void LogDock(string action,int pid,int code){
  try{
   var path=At("dock.log");
   Directory.CreateDirectory(Path.GetDirectoryName(path));
   if(File.Exists(path)&&new FileInfo(path).Length>131072)File.Copy(path,path+".previous",true);
   var line=DateTime.Now.ToString("yyyy-MM-ddTHH:mm:ss.fff")+" controller="+Process.GetCurrentProcess().Id+" "+action+" pid="+pid+" status="+code.ToString("X8")+Environment.NewLine;
   if(File.Exists(path)&&new FileInfo(path).Length>131072)File.WriteAllText(path,line);else File.AppendAllText(path,line);
  }catch{}
 }
 static void Stop(bool barOnly=false){
  LogDock(barOnly?"requested Dock stop":"requested component stop",Process.GetCurrentProcess().Id,0);
  if(!barOnly){
  EventWaitHandle signal;
  if(EventWaitHandle.TryOpenExisting(@"Local\SilkStageStop",out signal)){
   using(signal)signal.Set();
  }
  foreach(var tm in Process.GetProcessesByName("rtaskmgr-win32")){
   if(Own(tm)&&!tm.HasExited){
    tm.CloseMainWindow();
    if(!tm.WaitForExit(4000))throw new Exception("请先关闭 YOLO Desktop 的 Rust 任务管理器。");
   }
  }
  }
  foreach(int i in (barOnly?new[]{0}:new[]{2,1,0}))foreach(var p in Running(i)){
   if(!Own(p))continue;
   if(i==1)Start(p.MainModule.FileName,"--quit");
   else EnumWindows(delegate(IntPtr h,IntPtr arg){
    int id;GetWindowThreadProcessId(h,out id);if(id!=p.Id)return true;
    var cls=new StringBuilder(128);GetClassName(h,cls,128);
    if(i==0?cls.ToString()=="topbar":cls.ToString().StartsWith("WindowsForms10.Window"))
     PostMessage(h,16,IntPtr.Zero,IntPtr.Zero);
    return true;
   },IntPtr.Zero);
   if(!p.WaitForExit(8000))throw new Exception("请从托盘退出 "+files[i]+" 后重试。");
  }
  foreach(var ctl in Process.GetProcessesByName("DesktopControl"))
   if(ctl.Id!=Process.GetCurrentProcess().Id&&Own(ctl)&&!ctl.WaitForExit(5000))throw new Exception("请关闭更新提示后重试。");
  var hidden=At(@"Drawer\hidden.txt");
  if(!barOnly&&File.Exists(hidden)&&new FileInfo(hidden).Length>0&&Running(2).Length==0&&File.Exists(Path.Combine(bin,files[2])))
   Start(Path.Combine(bin,files[2]),"--restore").WaitForExit(4000);
  if(Has("part0")&&File.Exists(At(@"Bar\topbar-taskbar-state.txt"))&&Running(0).Length==0&&File.Exists(Path.Combine(bin,files[0])))
   Start(Path.Combine(bin,files[0]),"--restore").WaitForExit(4000);
 }
 static void Launch(){
  foreach(int i in new[]{1,2,0})if(Has("part"+i)){
   if(Running(i).Any(p=>!Own(p)))throw new Exception("请先退出已有的 "+files[i]+"，避免两个版本同时运行。");
  }
  foreach(int i in new[]{1,2,0})if(Has("part"+i)&&Running(i).Length==0){
   var p=Start(Path.Combine(bin,files[i]),i==2?"--login":i==1?"--mygo-opened-at-login":"");
   if(i==0)LogDock("launch",p.Id,0);
   if(p.WaitForExit(550)){
    if(i==0)LogDock("startup failed",p.Id,p.ExitCode);
    throw new Exception("未能启动 "+files[i]+"，请检查其他桌面组件。");
   }
   if(i==0)Start(Application.ExecutablePath,"--guard "+p.Id);
  }
 }
 static int Main(string[] args){
  string mode=args.FirstOrDefault()??"--start";
  try{
   if(mode=="--verify-draft"){Fetch(false,true);return 0;}
   if(mode=="--verify-mirror"){Fetch(false,true,true);return 0;}
   if(mode=="--verify"){Console.WriteLine(Verify(File.ReadAllText(args[1]),args[2]));return 0;}
   if(mode=="--guard"){
    int pid=int.Parse(args[1]);
    for(int attempt=0;attempt<2;attempt++){
     int status;
     using(var bar=Process.GetProcessById(pid)){
      if(!Own(bar)||bar.ProcessName!="topbar")return 1;
      // Keep the process handle open across exit. A PID alone cannot be reopened after termination.
      var handle=bar.Handle;
      LogDock("guard started job="+DockJob(bar)+" attempt="+attempt,pid,0);
      while(!bar.WaitForExit(60000)){
       try{
        bar.Refresh();
        LogDock("guard alive privateMiB="+(bar.PrivateMemorySize64/1048576)+" handles="+bar.HandleCount,pid,0);
       }catch(Exception){/* Exit can race this optional sample. */}
      }
      status=bar.ExitCode;
     }
     var marker=At(@"Bar\topbar-taskbar-state.txt");
     bool interrupted=File.Exists(marker);
     LogDock(interrupted?"exited before restore":"exited after restore",pid,status);
     if(!Has("part0")||Running(0).Length!=0||!interrupted)return 0;
     using(var restore=Start(Path.Combine(bin,files[0]),"--restore")){
      if(!restore.WaitForExit(5000)){LogDock("restore timeout",pid,-1);return 1;}
      LogDock("restore finished",pid,restore.ExitCode);
      if(restore.ExitCode!=0)return 1;
     }
     if(attempt!=0||status==0||!Has("part0")||Running(0).Length!=0)return 0;
     using(var next=Start(Path.Combine(bin,files[0]),"")){
      pid=next.Id;LogDock("retry",pid,0);
      if(next.WaitForExit(700)){
       LogDock("retry failed",pid,next.ExitCode);
       if(File.Exists(marker)&&Running(0).Length==0)Start(Path.Combine(bin,files[0]),"--restore").WaitForExit(5000);
       return 1;
      }
     }
    }
    return 0;
   }
   if(mode=="--check"){Fetch(true);return 0;}
   if(mode=="--stage-on"||mode=="--stage-off"){
    bool first;
    using(var gate=new Mutex(true,@"Local\SilkStageStageToggle",out first)){
     if(!first)return 0;
     var running=Running(1);
     if(running.Any(p=>!Own(p)))throw new Exception("请先退出其他位置运行的台前调度。");
     var path=Path.Combine(bin,files[1]);
     var marker=Path.Combine(bin,"part1.on");
     if(mode=="--stage-off"){
      if(running.Length>0){
       using(var quit=Start(path,"--quit")){
        if(!quit.WaitForExit(6000)||running.Any(p=>!p.WaitForExit(6000)))throw new Exception("台前调度尚未退出，请稍后重试。");
       }
      }
      File.Delete(marker);
     }else{
      if(!File.Exists(path))throw new Exception("未找到台前调度组件。");
      if(running.Length==0){
       using(var p=Start(path,"--mygo-opened-at-login")){
        if(p.WaitForExit(650))throw new Exception("无法启动台前调度。");
       }
      }
      File.WriteAllText(marker,"");
     }
    }
    return 0;
   }
   if(mode=="--stage"){
    var path=Path.Combine(bin,files[1]);
    if(!Has("part1")||!File.Exists(path))throw new Exception("请先安装台前调度组件。");
    if(Running(1).Any(p=>!Own(p)))throw new Exception("请先退出其他位置运行的台前调度。");
    // A second launch asks the existing instance to show Settings.
    using(var p=Start(path,"")){
     if(p.WaitForExit(550)&&p.ExitCode!=0)throw new Exception("台前调度启动失败。");
    }
    return 0;
   }
   if(mode=="--stop-dock"){Stop(true);return 0;}
   if(mode=="--stop"){Stop();return 0;}
   if(mode=="--probe"){
    for(int i=0;i<3;i++)if(args.Contains(i.ToString())&&Running(i).Any(p=>!Own(p)))return 10+i;
    return 0;
   }
   if(mode=="--watch"){
    bool first;
    using(var m=new Mutex(true,@"Local\YoloDesktopUpdates",out first)){
     if(!first)return 0;
     using(var quit=new EventWaitHandle(false,EventResetMode.ManualReset,@"Local\SilkStageStop")){
     var version=Read("version.txt");
     while(Has("updates")&&Read("version.txt")==version){
      ThreadPool.QueueUserWorkItem(delegate{try{Fetch(false);}catch(Exception){}});
      if(quit.WaitOne(TimeSpan.FromMinutes(Preview()?5:30)))break;
     }
     }
    }
    return 0;
   }
   Launch();
   if(Has("updates"))Start(Application.ExecutablePath,"--watch");
   return 0;
  }catch(Exception ex){
   if(mode=="--guard")LogDock("guard error "+ex.GetType().Name,Process.GetCurrentProcess().Id,ex.HResult);
   if(mode=="--verify-draft"||mode=="--verify-mirror"||mode=="--verify"||mode=="--watch"||mode=="--guard")return 1;
   // A failed optional component must not tear down an existing stage.
   if(mode=="--start"&&Has("part0")&&Running(0).Length==0&&File.Exists(At(@"Bar\topbar-taskbar-state.txt"))){
    try{Start(Path.Combine(bin,files[0]),"--restore").WaitForExit(4000);}catch(Exception){}
   }
   MessageBox.Show(ex.Message,Name,MessageBoxButtons.OK,MessageBoxIcon.Warning);
   return 1;
  }
 }
}



