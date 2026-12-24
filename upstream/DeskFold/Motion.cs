using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using System.Diagnostics;

partial class DeskFold {
 [StructLayout(LayoutKind.Sequential,Pack=1)] struct Blend {public byte op,flags,opacity,alpha;}
 [DllImport("user32.dll",SetLastError=true)] static extern bool UpdateLayeredWindow(IntPtr hwnd,IntPtr screen,ref Point dest,ref Size size,IntPtr src,ref Point origin,uint key,ref Blend blend,int flags);
 [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
 [DllImport("gdi32.dll")] static extern IntPtr SelectObject(IntPtr dc,IntPtr bmp);
 [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr bmp);
 [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
 readonly Timer frames=new Timer{Interval=15};
 readonly Timer dwell=new Timer{Interval=95};
 readonly Timer leave=new Timer{Interval=220};
 readonly Stopwatch clock=Stopwatch.StartNew();
 int targetGroup=-1,candidate=-1;
 long began,switched=-1000;
 float travel,from;
 bool pinned;
 Bitmap oldGrid,cachedGrid;
 string gridKey;
 void InitMotion(){
  dark=(int)Microsoft.Win32.Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize","AppsUseLightTheme",1)==0;
  frames.Tick+=delegate{Advance();};
  dwell.Tick+=delegate{
   dwell.Stop();
   if(!menu.Visible&&candidate>=0&&Bounds.Contains(Cursor.Position)&&Hit(PointToClient(Cursor.Position))==candidate)
    Expand(candidate);
  };
  leave.Tick+=delegate{
   leave.Stop();
   if(!pinned&&!menu.Visible&&!Bounds.Contains(Cursor.Position))Expand(-1);
  };
  menu.Opened+=delegate{dwell.Stop();leave.Stop();};
  menu.Closed+=delegate{if(!Bounds.Contains(Cursor.Position)&&!pinned)leave.Start();};
  FormClosed+=delegate{frames.Dispose();leave.Dispose();dwell.Dispose();if(cachedGrid!=null)cachedGrid.Dispose();if(oldGrid!=null)oldGrid.Dispose();};
  DrawFrame();
  Shown+=delegate{ Hide();
   DrawFrame();
   // Resolve shell icons once before the first hover.
   foreach(var list in sets)foreach(var path in list)AppIcon(path);
  };
 }
 protected override void OnMouseMove(MouseEventArgs e){
  leave.Stop();
  int i=Hit(e.Location);
  if(over==i)return;
  over=i;Cursor=i>=0?Cursors.Hand:Cursors.Default;
  dwell.Stop();candidate=-1;
  if(!menu.Visible&&i>=0&&i<4&&i!=targetGroup){
   candidate=i;dwell.Interval=targetGroup<0?95:65;dwell.Start();
  }
  DrawFrame();
 }
 protected override void OnMouseLeave(EventArgs e){
  dwell.Stop();candidate=-1;over=-1;
  if(!pinned&&!menu.Visible&&targetGroup>=0)leave.Start();
  DrawFrame();
 }
 void Expand(int index){
  dwell.Stop();leave.Stop();candidate=-1;
  if(index<0)pinned=false;
  if(index==targetGroup)return;
  if(oldGrid!=null){oldGrid.Dispose();oldGrid=null;}
  if(index>=0&&open>=0&&index!=open&&travel>.7f){
   oldGrid=(Bitmap)Grid().Clone();switched=clock.ElapsedMilliseconds;
  }else switched=-1000;
  if(index>=0)open=index;
  targetGroup=index;count=0;WatchTransient();
  from=travel;began=clock.ElapsedMilliseconds;
  frames.Start();Advance();
 }
 static float Unit(float n){return Math.Max(0f,Math.Min(1f,n));}
 void Advance(){
  float t=Unit((clock.ElapsedMilliseconds-began)/(targetGroup<0?185f:255f));
  float u=1-t;
  travel=from+((targetGroup<0?0:1)-from)*(1-u*u*u*(1+2*t));
  if(t==1){
   frames.Stop();if(targetGroup<0)open=-1;
   if(oldGrid!=null){oldGrid.Dispose();oldGrid=null;}
  }
  DrawFrame();
 }
 Bitmap Grid(){
  string key=open+"|"+dark+"|"+stats+"|"+(over>=4?over:-1);
  if(cachedGrid!=null&&gridKey==key)return cachedGrid;
  if(cachedGrid!=null)cachedGrid.Dispose();
  var b=new Bitmap(S(352),S(336),PixelFormat.Format32bppPArgb);
  using(var g=Graphics.FromImage(b))DrawArt(g,false);
  cachedGrid=b;gridKey=key;return b;
 }
 void Fade(Graphics g,Bitmap b,int x,float opacity){
  if(opacity<=0)return;
  if(opacity>=1){g.DrawImageUnscaled(b,x,0);return;}
  using(var att=new ImageAttributes()){
   var cm=new ColorMatrix();cm.Matrix33=opacity;att.SetColorMatrix(cm);
   g.DrawImage(b,new Rectangle(x,0,b.Width,b.Height),0,0,b.Width,b.Height,GraphicsUnit.Pixel,att);
  }
 }
 void DrawFrame(){
  if(!drawer||!IsHandleCreated||IsDisposed||Disposing)return;

  int h=S(336),w=S(78)+(int)Math.Round((S(430)-S(78))*travel);
  var area=new Rectangle(anchor.X-S(430),anchor.Y,S(430),h);
  using(var b=new Bitmap(w,h,PixelFormat.Format32bppPArgb)){
   using(var g=Graphics.FromImage(b)){
    g.SmoothingMode=SmoothingMode.AntiAlias;
    BackgroundLayer(g,w,h,area);
    if(open>=0&&travel>.16f){
     float fade=Unit((travel-.16f)/.84f),cross=Unit((clock.ElapsedMilliseconds-switched)/130f);
     int offset=(int)((w-S(430))*.5);
     var state=g.Save();
     g.SetClip(new Rectangle(0,0,w-S(78),h));
     if(oldGrid!=null)Fade(g,oldGrid,offset-(int)(S(10)*cross),(1-cross)*fade);
     Fade(g,Grid(),offset+(int)(S(10)*(1-cross)),cross*fade);
     g.Restore(state);
    }
    g.TranslateTransform(w-S(78),0);DrawArt(g,true);
   }
   var dest=new Point(anchor.X-w,area.Top+(int)(S(12)*(1-revealAmount)));var size=b.Size;var origin=new Point();
   var blend=new Blend{opacity=(byte)(255*revealAmount),alpha=1};
   IntPtr dc=CreateCompatibleDC(IntPtr.Zero),bmp=b.GetHbitmap(Color.FromArgb(0)),old=SelectObject(dc,bmp);
   try{if(!UpdateLayeredWindow(Handle,IntPtr.Zero,ref dest,ref size,dc,ref origin,0,ref blend,2))
    throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
   }finally{SelectObject(dc,old);DeleteObject(bmp);DeleteDC(dc);}
  }
 }
}

