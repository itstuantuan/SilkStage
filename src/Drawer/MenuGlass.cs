using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

partial class DeskFold {
 Bitmap menuSurface;
 string menuKey;
 Color Ink {get{return SystemInformation.HighContrast?SystemColors.MenuText:dark?Color.White:Color.FromArgb(25,34,50);}}
 Color Accent {get{return SystemInformation.HighContrast?SystemColors.Highlight:dark?Color.FromArgb(104,189,255):Color.FromArgb(0,100,208);}}
 void InitMenuGlass(){
  var live=menu.Items[menu.Items.Count-1];
  menu.Items.Remove(live);menu.Items.Insert(4,live);
  menu.Items.Insert(menu.Items.Count-3,new ToolStripSeparator());
  menu.ShowImageMargin=false;menu.ShowCheckMargin=false;
  menu.Font=new Font("Microsoft YaHei UI",9.5f);
  menu.Renderer=new GlassMenuRenderer(this);
  foreach(ToolStripItem item in menu.Items)if(item is ToolStripMenuItem)item.Padding=new Padding(S(4),S(5),S(4),S(5));
  menu.Opened+=delegate{
   using(var path=Round(0,0,menu.Width,menu.Height,S(16)))menu.Region=new Region(path);
   var host=(ToolStripControlHost)menu.Items[0];
   host.Control.Left=(menu.Width-host.Control.Width)/2;
   PrepareSurface();menu.Invalidate(true);
  };
  menu.Disposed+=delegate{if(menuSurface!=null)menuSurface.Dispose();};
  FormClosed+=delegate{menu.Dispose();};
 }
 void PrepareSurface(){
  if(menu.Width<S(36)||menu.Height<S(36))return;
  string key=menu.Bounds.ToString()+glass+dark+SystemInformation.HighContrast;
  if(key==menuKey)return;
  menuKey=key;
  if(menuSurface!=null)menuSurface.Dispose();
  menuSurface=null;
  if(!glass||SystemInformation.HighContrast)return;
  Bitmap sw=null;
  try{sw=Sample(Screen.FromControl(menu).Bounds,menu.Bounds);}catch(Exception){}
  using(sw)menuSurface=Lens(sw,menu.Width,menu.Height,S(16),dark);
 }
 void PaintMenu(Graphics g,int x,int y){
  if(menuSurface!=null)g.DrawImageUnscaled(menuSurface,-x,-y);
  else g.Clear(SystemInformation.HighContrast?SystemColors.Menu:dark?Color.FromArgb(32,36,46):Color.FromArgb(247,249,253));
 }
 class GlassMenuRenderer:ToolStripRenderer {
  readonly DeskFold d;
  public GlassMenuRenderer(DeskFold owner){d=owner;}
  protected override void OnRenderToolStripBackground(ToolStripRenderEventArgs e){d.PaintMenu(e.Graphics,0,0);}
  protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e){
   e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
   using(var path=Round(1,1,e.ToolStrip.Width-3,e.ToolStrip.Height-3,d.S(16)-1))
   using(var pen=new Pen(Color.FromArgb(d.dark?65:180,Color.White)))e.Graphics.DrawPath(pen,path);
  }
  protected override void OnRenderMenuItemBackground(ToolStripItemRenderEventArgs e){
   if(!e.Item.Selected)return;
   e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
   Box(e.Graphics,SystemInformation.HighContrast?SystemColors.Highlight:Color.FromArgb(d.dark?48:35,d.Accent),d.S(6),1,e.Item.Width-d.S(12),e.Item.Height-2,d.S(8));
  }
  protected override void OnRenderItemText(ToolStripItemTextRenderEventArgs e){
   var item=e.Item as ToolStripMenuItem;
   var color=SystemInformation.HighContrast&&e.Item.Selected?SystemColors.HighlightText:d.Ink;
   TextRenderer.DrawText(e.Graphics,e.Text,e.TextFont,new Rectangle(d.S(15),0,e.Item.Width-d.S(48),e.Item.Height),color,
    TextFormatFlags.VerticalCenter|TextFormatFlags.SingleLine|TextFormatFlags.NoPrefix|TextFormatFlags.EndEllipsis);
   if(item!=null&&item.Checked){
    int x=d.menu.Width-e.Item.Bounds.Left-d.S(26),y=e.Item.Height/2;
    e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
    using(var pen=new Pen(SystemInformation.HighContrast?color:d.Accent,d.S(2)){StartCap=LineCap.Round,EndCap=LineCap.Round})
     e.Graphics.DrawLines(pen,new[]{new Point(x,y),new Point(x+d.S(3),y+d.S(3)),new Point(x+d.S(9),y-d.S(4))});
   }
  }
  protected override void OnRenderSeparator(ToolStripSeparatorRenderEventArgs e){
   using(var p=new Pen(Color.FromArgb(35,d.Ink)))e.Graphics.DrawLine(p,d.S(15),e.Item.Height/2,e.Item.Width-d.S(15),e.Item.Height/2);
  }
 }
 class WidthSlider:Control {
  readonly DeskFold d;
  public int Value;
  public event EventHandler Scroll;
  public WidthSlider(DeskFold owner,int initial){
   d=owner;Value=initial;Size=new Size(d.S(250),d.S(82));DoubleBuffered=true;
   AccessibleName="台前调度默认窗口宽度";AccessibleRole=AccessibleRole.Slider;
   SetStyle(ControlStyles.ResizeRedraw,true);
  }
  void Set(int v){
   v=Math.Max(45,Math.Min(90,v));
   if(v==Value&&d.width!=0)return;
   Value=v;Invalidate();if(Scroll!=null)Scroll(this,EventArgs.Empty);
  }
  void Drag(int x){Set(45+(int)Math.Round(45.0*(x-d.S(22))/(Width-2*d.S(22))));}
  protected override void OnMouseDown(MouseEventArgs e){
   if(e.Button==MouseButtons.Left&&Math.Abs(e.Y-d.S(42))<=d.S(14)){Capture=true;Drag(e.X);}else Capture=false;
  }
  protected override void OnMouseMove(MouseEventArgs e){
   Cursor=Math.Abs(e.Y-d.S(42))<=d.S(14)?Cursors.Hand:Cursors.Default;
   if(Capture&&e.Button==MouseButtons.Left)Drag(e.X);
  }
  protected override void OnMouseUp(MouseEventArgs e){Capture=false;Invalidate();}
  protected override void OnMouseWheel(MouseEventArgs e){Set(Value+Math.Sign(e.Delta));}
  protected override bool IsInputKey(Keys k){return k==Keys.Left||k==Keys.Right||base.IsInputKey(k);}
  protected override void OnKeyDown(KeyEventArgs e){
   if(e.KeyCode==Keys.Left||e.KeyCode==Keys.Right){Set(Value+(e.KeyCode==Keys.Left?-1:1));e.Handled=true;}else base.OnKeyDown(e);
  }
  protected override void OnPaintBackground(PaintEventArgs e){d.PaintMenu(e.Graphics,Left,Top);}
  protected override void OnPaint(PaintEventArgs e){
   var g=e.Graphics;g.SmoothingMode=SmoothingMode.AntiAlias;
   int margin=d.S(6),left=d.S(13),y=d.S(42),h=d.S(4),span=Width-left*2;
   int x=left+(int)Math.Round(span*(Value-45)/45.0);
   var align=TextFormatFlags.SingleLine|TextFormatFlags.VerticalCenter|TextFormatFlags.NoPadding;
   var title=new Rectangle(margin,d.S(5),Width-2*margin,d.S(24));
   using(var bold=new Font(Font,FontStyle.Bold)){
    TextRenderer.DrawText(g,"台前调度 · 默认宽度",bold,title,d.Ink,align);
    TextRenderer.DrawText(g,Value+"%",bold,title,d.Accent,align|TextFormatFlags.Right);
   }
   Box(g,Color.FromArgb(48,d.Ink),left,y-h/2,span,h,h/2);
   if(x-left>=h)Box(g,d.Accent,left,y-h/2,x-left,h,h/2);
   int r=d.S(Capture?8:7);
   using(var shadow=new SolidBrush(Color.FromArgb(32,Color.Black)))g.FillEllipse(shadow,x-r-1,y-r+1,2*r+2,2*r+2);
   g.FillEllipse(Brushes.White,x-r,y-r,2*r,2*r);
   using(var pen=new Pen(Color.FromArgb(105,d.Accent),1))g.DrawEllipse(pen,x-r,y-r,2*r,2*r);
   using(var hint=new Font(Font.FontFamily,8.5f))
    TextRenderer.DrawText(g,"Ctrl + Alt   ·   滚轮缩放    中键复原",hint,new Rectangle(margin,d.S(55),Width-2*margin,d.S(22)),
     SystemInformation.HighContrast?d.Ink:d.dark?Color.FromArgb(208,219,237):Color.FromArgb(63,80,102),align);
  }
 }
}
