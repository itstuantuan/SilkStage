//! Grayscale coverage for the capsule's layered surface. A ClearType
//! RGB fringe assumes an opaque background, which the Dock never has.
use super::*;

const S:i32=3;
#[derive(Default)]
struct Mask {
    label:String, width:i32, height:i32, size:i32,
    coverage:Vec<u8>,
}
thread_local!{
    static MASKS:RefCell<[Mask;3]>=RefCell::new(Default::default());
}

unsafe fn raster(label:&str,w:i32,h:i32,size:i32,slot:usize)->Option<Mask>{
    if !(1..=2048).contains(&w)||!(1..=512).contains(&h){return None}
    let dc=CreateCompatibleDC(null_mut());
    if dc.is_null(){return None}
    let (bmp,bits)=mac::dib(dc,w*S,h*S);
    if bits.is_null(){DeleteDC(dc);return None}
    let old=SelectObject(dc,bmp);
    let face=if label.is_ascii(){"Segoe UI"}else{"Microsoft YaHei UI"};
    let font=CreateFontW(-size*S,0,0,0,if slot==1{600}else{400},0,0,0,1,0,0,4,0,wide(face).as_ptr());
    let prev=SelectObject(dc,font);
    PatBlt(dc,0,0,w*S,h*S,BLACKNESS);
    SetBkMode(dc,TRANSPARENT as i32);
    SetTextColor(dc,0xffffff);
    let mut r=RECT{left:0,top:0,right:w*S,bottom:h*S};
    let ok=DrawTextW(dc,wide(label).as_ptr(),-1,&mut r,DT_SINGLELINE|DT_CENTER|DT_VCENTER|DT_NOPREFIX|DT_END_ELLIPSIS);
    GdiFlush();
    let mut coverage=Vec::with_capacity((w*h) as usize);
    let src=std::slice::from_raw_parts(bits,(w*h*S*S) as usize);
    for y in 0..h {
        for x in 0..w {
            let mut sum=0;
            for j in 0..S {
                let p=((y*S+j)*w*S+x*S) as usize;
                sum+=src[p..p+S as usize].iter().map(|v|v&255).sum::<u32>();
            }
            coverage.push(((sum+4)/9) as u8);
        }
    }
    SelectObject(dc,prev);SelectObject(dc,old);
    DeleteObject(font);DeleteObject(bmp);DeleteDC(dc);
    (ok!=0).then(||Mask{label:label.into(),width:w,height:h,size,coverage})
}

// Three bounded slots: input language, time and date. Colour is applied
// after lookup, so hover and theme changes never require re-rasterization.
pub(super) unsafe fn draw(dc:HDC,pixels:&mut [u32],stride:i32,slot:usize,label:&str,r:RECT,color:u32){
    if label.is_empty(){return}
    let (w,h)=(r.right-r.left,r.bottom-r.top);
    let pct=match opt(Opt::FontPct){0=>100,n=>n as i32};
    let size=((sc([15,15,13][slot])*pct+50)/100).min(h-1).max(1);
    let drawn=MASKS.with_borrow_mut(|cache|{
        if stride<=0||r.left<0||r.top<0||r.right>stride||r.bottom as usize>pixels.len()/stride as usize{return false}
        let mask=&mut cache[slot];
        if (mask.width,mask.height,mask.size)!=(w,h,size)||mask.label!=label {
            let Some(next)=raster(label,w,h,size,slot) else{return false};
            *mask=next;
        }
        let ink=((color&255)<<16)|(color&0xff00)|((color>>16)&255);
        for (y,row) in mask.coverage.chunks_exact(w as usize).enumerate(){
            let start=(r.top as usize+y)*stride as usize+r.left as usize;
            for (v,&a) in pixels[start..start+w as usize].iter_mut().zip(row){
                if a==0{continue}
                let alpha=a as u32;
                let ch=|s:u32| (((*v>>s&255)*(255-alpha)+(ink>>s&255)*alpha+127)/255)<<s;
                let out=alpha+((*v>>24)*(255-alpha)+127)/255;
                *v=(out<<24)|ch(16)|ch(8)|ch(0);
            }
        }
        true
    });
    if !drawn{menu_text(dc,label,r,color,DT_CENTER);}
}

#[test]
fn small_labels_keep_smooth_edges(){
    unsafe{
        for (slot,s,w,h,size) in [(0,"英",28,40,15),(1,"18:55",60,20,15),(2,"12-24",60,20,13),(1,"18:55:59",92,26,19)]{
            let m=raster(s,w,h,size,slot).unwrap();
            assert!(m.coverage.iter().any(|&a|a>180));
            assert!(m.coverage.iter().any(|&a|a>10 && a<235));
            assert!(m.coverage.chunks_exact(w as usize).all(|row|row[0]==0 && row[w as usize-1]==0));
            if let Some(dir)=std::env::var_os("SILK_TEXT_TEST"){
                std::fs::write(std::path::PathBuf::from(dir).join(format!("mask-{slot}-{w}.bin")),m.coverage).unwrap();
            }
        }
    }
}