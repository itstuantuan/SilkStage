using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

partial class DeskFold {
 bool drawer, liveLayout;
 Point anchor;
 Rectangle trigger;
 long closedAt=-1000;
 readonly Timer reveal=new Timer{Interval=15};
 long revealStart;
 float revealAmount;

 static Icon FolderBadge(){
  using(var b=new Bitmap(64,64)){
   using(var g=Graphics.FromImage(b)){
    g.SmoothingMode=SmoothingMode.AntiAlias;
    Box(g,Color.FromArgb(32,99,213),2,9,28,21,6);
    Box(g,Color.FromArgb(32,99,213),2,16,60,40,8);
    Box(g,Color.FromArgb(220,245,255),7,20,50,21,4);
    using(var p=Round(2,25,60,32,8))
    using(var brush=new LinearGradientBrush(new Rectangle(2,25,60,32),Color.FromArgb(98,206,255),Color.FromArgb(22,119,239),90f))g.FillPath(brush,p);
    Box(g,Color.White,24,32,16,4,2);
   }
   IntPtr handle=b.GetHicon();
   try{return (Icon)Icon.FromHandle(handle).Clone();}finally{DestroyIcon(handle);}
  }
 }
 void InitDrawer(){
  var mode=new ToolStripMenuItem("直播多窗 · 暂停自动居中"){CheckOnClick=true};
  mode.CheckedChanged+=delegate{liveLayout=mode.Checked;pending=IntPtr.Zero;};
  menu.Items.Add(mode);
  tray.MouseClick+=(s,e)=>{
   if(e.Button!=MouseButtons.Left)return;
   if(drawer){CloseDrawer();return;}
   var p=Cursor.Position;
   if(clock.ElapsedMilliseconds-closedAt<250&&trigger.Contains(p))return;
   var screen=Screen.FromPoint(p).Bounds;
   trigger=new Rectangle(p.X-S(24),p.Y-S(36),S(48),S(72));
   anchor=new Point(Math.Min(screen.Right-S(12),Math.Max(screen.Left+S(442),p.X+S(39))),
    Math.Max(screen.Top+S(12),Math.Min(p.Y-S(42),screen.Bottom-S(72))-S(336)));
   drawer=true;over=-1;revealAmount=0;revealStart=clock.ElapsedMilliseconds;
   DrawFrame();Show();SetWindowPos(Handle,new IntPtr(-1),0,0,0,0,19);
   WatchTransient();reveal.Start();
  };
  reveal.Tick+=delegate{
   float t=Unit((clock.ElapsedMilliseconds-revealStart)/165f);
   revealAmount=1-(1-t)*(1-t)*(1-t);
   if(t>=1)reveal.Stop();
   DrawFrame();
  };
  FormClosed+=delegate{reveal.Dispose();};
 }
 void CloseDrawer(){
  if(!drawer)return;
  closedAt=clock.ElapsedMilliseconds;drawer=false;
  reveal.Stop();frames.Stop();leave.Stop();dwell.Stop();dismiss.Stop();
  candidate=over=open=targetGroup=-1;travel=0;pinned=false;
  if(oldGrid!=null){oldGrid.Dispose();oldGrid=null;}
  Hide();
 }
}
