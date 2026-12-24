using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows.Forms;

partial class DeskFold {
 readonly string glassFile=Path.Combine(root,"glass.txt");
 bool glass;
 Bitmap panel;
 string panelKey;
 static string wallpaper=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),@"Microsoft\Windows\Themes\TranscodedWallpaper");
 static Bitmap Sample(Rectangle screen,Rectangle area){
  // Downsample only the wallpaper. Never read running window contents.
  using(var stream=new FileStream(wallpaper,FileMode.Open,FileAccess.Read,FileShare.ReadWrite|FileShare.Delete))
  using(var src=Image.FromStream(stream)){
   double z=Math.Max((double)screen.Width/src.Width,(double)screen.Height/src.Height);
   var small=new Bitmap(Math.Max(2,area.Width/10),Math.Max(2,area.Height/10));
   using(var g=Graphics.FromImage(small)){
    g.InterpolationMode=InterpolationMode.HighQualityBicubic;
    g.DrawImage(src,new Rectangle(0,0,small.Width,small.Height),
     (float)(src.Width*.5+(area.Left-screen.Left-screen.Width*.5)/z),
     (float)(src.Height*.5+(area.Top-screen.Top-screen.Height*.5)/z),
     (float)(area.Width/z),(float)(area.Height/z),GraphicsUnit.Pixel);
   }
   return small;
  }
 }
 static Bitmap Lens(Image sample,int w,int h,int radius,bool night){
  var result=new Bitmap(w,h,PixelFormat.Format32bppArgb);
  using(var g=Graphics.FromImage(result)){
   g.Clear(night?Color.FromArgb(34,42,63):Color.FromArgb(192,215,250));
   if(sample!=null)g.DrawImage(sample,0,0,w,h);
  }
  var data=result.LockBits(new Rectangle(0,0,w,h),ImageLockMode.ReadWrite,PixelFormat.Format32bppArgb);
  try{
   var pixels=new int[w*h];var dest=new int[w*h];Marshal.Copy(data.Scan0,pixels,0,pixels.Length);
   float rim=radius*.50f;
   for(int y=0;y<h;y++)for(int x=0;x<w;x++){
    int dx=x-Math.Min(w-radius-1,Math.Max(radius,x)),dy=y-Math.Min(h-radius-1,Math.Max(radius,y));
    double dist=Math.Sqrt(dx*dx+dy*dy),edge=Math.Max(0,radius-dist);
    double k=Math.Max(0,1-edge/rim),bend=.38*k*k;
    int pixel=pixels[(y-(int)(dy*bend))*w+x-(int)(dx*bend)];
    double light=Math.Max(0,(-.65*dx-.76*dy)/radius);
    double shine=(edge<1.8?.36:0)+k*k*(.06+.26*light)+.09*Math.Pow(1.0-(double)y/h,3);
    double tint=(night?.74:.66)-.12*k;
    int rgb=unchecked((int)0xff000000);
    for(int c=0;c<3;c++){
     double v=((pixel>>(c*8))&255)*(1-tint)+(night?48-10*c:255-5*c)*tint;
     rgb|=(int)Math.Min(255,v+(255-v)*shine)<<(8*c);
    }
    dest[y*w+x]=rgb;
   }
   Marshal.Copy(dest,0,data.Scan0,dest.Length);
  }finally{result.UnlockBits(data);}
  return result;
 }
 Bitmap swatch;
 Rectangle sampleArea;
 void BackgroundLayer(Graphics g,int w,int h,Rectangle area){
  using(var contour=Round(0,0,w,h,S(22))){
   if(!glass||SystemInformation.HighContrast){
    using(var brush=new SolidBrush(dark?Color.FromArgb(31,35,45):Color.FromArgb(248,250,254)))g.FillPath(brush,contour);
    return;
   }
   string key=area.ToString()+dark;
   if(key!=panelKey){
    if(panel!=null)panel.Dispose();
    if(area!=sampleArea){
     if(swatch!=null)swatch.Dispose();swatch=null;
     try{swatch=Sample(Screen.PrimaryScreen.Bounds,area);}catch(Exception){}
     sampleArea=area;
    }
    panel=Lens(swatch,area.Width,area.Height,S(22),dark);
    panelKey=key;
   }
   using(var brush=new TextureBrush(panel,WrapMode.Clamp)){
    brush.TranslateTransform(w-area.Width,0);
    g.FillPath(brush,contour);
   }
   using(var outline=new Pen(Color.FromArgb(dark?58:155,Color.White),1.2f))
   using(var rim=Round(1,1,w-2,h-2,S(22)-1))g.DrawPath(outline,rim);
  }
 }
 void InitGlass(){
  glass=File.Exists(glassFile)&&File.ReadAllText(glassFile).Trim()=="1";
  var option=new ToolStripMenuItem("液态玻璃 · 壁纸折射"){Checked=glass,CheckOnClick=true};
  option.Click+=delegate{glass=option.Checked;File.WriteAllText(glassFile,glass?"1":"0");DrawFrame();};
  menu.Items.Add(option);
  menu.Items.Add("对比两种外观",null,delegate{new Compare().Show();});
  FormClosed+=delegate{if(panel!=null)panel.Dispose();if(swatch!=null)swatch.Dispose();};
 }
 class Compare:Form{
  bool liquid=true,night;
  Bitmap wall,bar;
  Image[] icons;
  public Compare(){
   Text="桌面材质对比  ·  本地预览";StartPosition=FormStartPosition.CenterScreen;
   FormBorderStyle=FormBorderStyle.FixedDialog;MaximizeBox=false;MinimizeBox=false;
   DoubleBuffered=true;KeyPreview=true;
   float scale;using(var g=CreateGraphics())scale=g.DpiX/96;
   ClientSize=new Size((int)(720*scale),(int)(392*scale));
   wall=new Bitmap(720,320);
   using(var g=Graphics.FromImage(wall)){
    g.Clear(Color.SteelBlue);
    try{using(var stream=File.OpenRead(wallpaper))using(var im=Image.FromStream(stream))g.DrawImage(im,0,-32,720,405);}catch(Exception){}
   }
   icons=new[]{SystemIcons.Application.ToBitmap(),SystemIcons.Information.ToBitmap()};
   var paths=new[]{@"C:\Windows\explorer.exe",Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),@"Google\Chrome\Application\chrome.exe"),@"C:\Program Files\NetEase\CloudMusic\cloudmusic.exe",@"C:\Windows\system32\notepad.exe",@"C:\Windows\system32\Taskmgr.exe",@"C:\Windows\system32\cmd.exe"};
   var list=new System.Collections.Generic.List<Image>();
   foreach(var f in paths)try{using(var ic=Icon.ExtractAssociatedIcon(f))list.Add(ic.ToBitmap());}catch(Exception){}
   if(list.Count>0){foreach(var i in icons)i.Dispose();icons=list.ToArray();}
   KeyDown+=(s,e)=>{if(e.KeyCode==Keys.Escape)Close();if(e.KeyCode==Keys.Space){liquid=!liquid;Invalidate();}};
   MouseClick+=(s,e)=>{int x=e.X*720/ClientSize.Width,y=e.Y*392/ClientSize.Height;if(y<320)liquid=!liquid;else if(x<242)liquid=false;else if(x<454)liquid=true;else night=!night;Invalidate();};
   FormClosed+=delegate{wall.Dispose();if(bar!=null)bar.Dispose();foreach(var i in icons)i.Dispose();};
  }
  protected override void OnPaint(PaintEventArgs e){
   var g=e.Graphics;g.ScaleTransform(ClientSize.Width/720f,ClientSize.Height/392f);
   g.SmoothingMode=SmoothingMode.AntiAlias;var fg=night?Color.White:Color.FromArgb(25,39,65);
   g.Clear(night?Color.FromArgb(26,30,40):Color.WhiteSmoke);g.DrawImage(wall,0,0,720,320);
   if(night)Box(g,Color.FromArgb(86,Color.Black),0,0,720,320,1);
   Box(g,Color.FromArgb(64,Color.Black),245,20,230,32,16);
   Label(g,liquid?"B   /   液态玻璃模拟":"A   /   浅雾胶囊模拟",Color.White,245,20,230,32,14,true);
   Box(g,Color.FromArgb(39,Color.Black),57,214,606,88,37);
   if(liquid){
    using(var small=new Bitmap(75,10)){
     using(var b=Graphics.FromImage(small)){b.InterpolationMode=InterpolationMode.HighQualityBicubic;b.DrawImage(wall,new Rectangle(0,0,75,10),new Rectangle(60,212,600,80),GraphicsUnit.Pixel);}
     if(bar!=null)bar.Dispose();bar=Lens(small,600,80,34,night);
     using(var p=Round(60,212,600,80,34)){var state=g.Save();g.SetClip(p);g.DrawImage(bar,60,212);g.Restore(state);}
    }
   }else Box(g,night?Color.FromArgb(34,39,51):Color.FromArgb(234,239,248),60,212,600,80,20);
   for(int i=0;i<icons.Length;i++)g.DrawImage(icons[i],89+i*63,232,40,40);
   using(var p=new Pen(Color.FromArgb(60,fg)))g.DrawLine(p,482,232,482,272);
   Label(g,"中    "+DateTime.Now.ToString("HH:mm"),fg,486,226,162,52,18,true);
   for(int i=0;i<3;i++){
    bool sel=i==(liquid?1:0);
    if(sel)Box(g,Color.FromArgb(42,103,215),32+213*i,336,198,40,20);
    Label(g,new[]{"A    原有风格","B    液态玻璃",night?"切到浅色":"切到深色"}[i],sel?Color.White:fg,32+213*i,336,198,40,15,true);
   }
  }
 }
}
