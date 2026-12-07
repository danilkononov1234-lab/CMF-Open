#![cfg_attr(target_os="none", no_std)]
#![cfg_attr(any(target_os="none",wp2_sim), no_main)]
#[cfg(not(any(target_os="none",wp2_sim)))]
fn main(){}
#[cfg(any(target_os="none",wp2_sim))]
mod device {
use cmf_wp2_app::{Api,BUTTON,CROWN,PAUSE,RESUME,TOUCH_DOWN,TOUCH_UP};
use core::fmt::Write;
cmf_wp2_app::entry!(main);
cmf_wp2_app::app_icon!();
const W:u16=0xffff; const K:u16=0; const GOLD:u16=0xffa0;
const MAPS:[(&str,u16,u16,u16);10]=[
("Лес",0x1268,0x3447,0x7d46),("Пустыня",0x92a4,0xb482,0xf5c8),
("Ледник",0x2a52,0x5cba,0xc75f),("Вулкан",0x3808,0x6965,0xfa03),
("Космос",0x0845,0x28ae,0x797f),("Океан",0x0130,0x02ba,0x07db),
("Город",0x18c7,0x4a69,0x9df1),("Пещера",0x2107,0x528a,0xa36b),
("Сакура",0x51aa,0x926f,0xfbb8),("Неон",0x1029,0x3957,0x07f5)];
const SKINS:[(&str,u16,u16);24]=[
("Кот",0xfce5,0xffdd),("Лис",0xfaa0,0xffdf),("Панда",0xffff,0x18e3),("Кролик",0xef9f,0xfbb7),
("Лягушка",0x6e23,0xe7e0),("Робот",0x9e7b,0x07ff),("Капибара",0xb3c5,0xddc9),("Ниндзя",0x6b4d,0xf800),
("Пингвин",0x7dff,0xffff),("Призрак",0xdfff,0x7dff),("Дракон",0x07e0,0xf800),("Космонавт",0xffdf,0x04bf),
("Пчела",0xff20,0x39e7),("Медведь",0xa2e5,0xddc9),("Акула",0x4dbb,0xf7ff),("Динозавр",0x86a2,0xfaa0),
("Слизень",0xafe0,0x47e0),("Демон",0xf940,0xffe0),("Единорог",0xfbbf,0xffff),("Тыква",0xfd00,0x36a0),
("Сова",0xabaf,0xffa0),("Мумия",0xe6d6,0xb5aa),("Рыцарь",0x9cf3,0xf800),("Золотой",0xffa0,0xffff)];
struct Line{b:[u8;64],n:usize}
impl Line{fn new()->Self{Self{b:[0;64],n:0}} fn s(&self)->&str{core::str::from_utf8(&self.b[..self.n]).unwrap_or("")}}
impl Write for Line{fn write_str(&mut self,s:&str)->core::fmt::Result{if self.n+s.len()>64{return Err(core::fmt::Error)}self.b[self.n..self.n+s.len()].copy_from_slice(s.as_bytes());self.n+=s.len();Ok(())}}
fn txt(a:&Api,y:i16,s:&str,c:u16){a.text(233-8*s.chars().count() as i16,y,s,c)}
fn number(a:&Api,y:i16,s:&str,n:u32){let mut b=Line::new();let _=write!(b,"{} {}",s,n);txt(a,y,b.s(),W)}
fn rect(a:&Api,x:i32,y:i32,w:u16,h:u16,c:u16){if x<466&&x+w as i32>0&&y<466&&y+h as i32>0{a.rect(x as i16,y as i16,w,h,c)}}
fn mix(mut n:u32)->u32{n^=n>>16;n=n.wrapping_mul(0x7feb352d);n^=n>>15;n=n.wrapping_mul(0x846ca68b);n^(n>>16)}
fn btn(a:&Api,y:i16,s:&str,c:u16){a.rect(107,y,252,40,c);txt(a,y+12,s,K)}
#[derive(Clone,Copy)]
struct Save{cash:u32,best:u32,skins:u32,maps:u32,skin:usize,map:usize}
impl Save{
 fn new()->Self{Self{cash:0,best:0,skins:1,maps:1,skin:0,map:0}}
 fn load(a:&Api)->Self{let mut b=[0;22];let mut s=Self::new();if a.load(&mut b)==22&& &b[..4]==b"WJ01"{let r=|i:usize|u32::from_le_bytes([b[i],b[i+1],b[i+2],b[i+3]]);s.cash=r(4);s.best=r(8);s.skins=r(12)|1;s.maps=r(16)|1;s.skin=(b[20] as usize).min(23);s.map=(b[21] as usize).min(9);if s.skins&(1<<s.skin)==0{s.skin=0}if s.maps&(1<<s.map)==0{s.map=0}}s}
 fn save(&self,a:&Api){let mut b=[0;22];b[..4].copy_from_slice(b"WJ01");for(i,n)in [self.cash,self.best,self.skins,self.maps].iter().enumerate(){b[4+4*i..8+4*i].copy_from_slice(&n.to_le_bytes())}b[20]=self.skin as u8;b[21]=self.map as u8;let _=a.save(&b);}
}
fn sprite(a:&Api,x:i32,y:i32,s:usize,d:i32,t:u32){let(_,c,accent)=SKINS[s];let feet=if t%8<4{0}else{3};
 // Each costume has its own head silhouette and markings, drawn at a 4px pixel scale.
 rect(a,x-16,y-12,32,28,K);rect(a,x-12,y-16,24,28,c);rect(a,x-8,y+12,16,8,c);
 match s{
 0|1|7|10|13|17|20=>{rect(a,x-16,y-24,8,12,c);rect(a,x+8,y-24,8,12,c);rect(a,x-12,y-20,4,4,accent);rect(a,x+8,y-20,4,4,accent);}
 2=>{rect(a,x-16,y-20,10,10,accent);rect(a,x+6,y-20,10,10,accent);rect(a,x-10,y-8,20,8,accent);}
 3=>{rect(a,x-12,y-32,8,20,c);rect(a,x+4,y-32,8,20,c);rect(a,x-10,y-28,4,12,accent);rect(a,x+6,y-28,4,12,accent);}
 4=>{rect(a,x-16,y-20,12,12,c);rect(a,x+4,y-20,12,12,c);}
 5=>{rect(a,x-2,y-28,4,12,accent);rect(a,x-6,y-30,12,4,accent);}
 6=>{rect(a,x-18,y-6,12,14,c);rect(a,x-16,y-20,8,8,c);}
 8=>{rect(a,x-8,y-4,16,16,accent);rect(a,x+8*d-4,y,8,4,GOLD);}
 9=>{rect(a,x-16,y+12,8,10,c);rect(a,x,y+12,8,10,c);}
 11|22=>{rect(a,x-16,y-20,32,8,accent);rect(a,x-12,y-8,24,12,accent);}
 12=>{rect(a,x-12,y-4,24,5,accent);rect(a,x-12,y+7,24,5,accent);rect(a,x-22,y-8,10,10,W);}
 14|15=>{rect(a,x-4,y-28,8,12,c);rect(a,x-20*d-4,y+4,12,8,accent);}
 16=>{rect(a,x-18,y+4,36,16,c);rect(a,x-10,y-16,20,6,accent);}
 18=>{rect(a,x-2,y-32,4,16,GOLD);rect(a,x-16,y-22,8,16,accent);}
 19=>{rect(a,x-2,y-24,4,8,accent);rect(a,x-8,y-8,16,4,K);}
 21=>{rect(a,x-12,y-12,24,4,accent);rect(a,x-12,y+4,24,4,accent);}
 _=>{rect(a,x-4,y-22,8,8,W);rect(a,x-20,y-4,4,4,GOLD);}
 }
 if s!=9{rect(a,x-8,y+16-feet,6,6,c);rect(a,x+2,y+13+feet,6,6,c);}
 let ex=x+4*d;rect(a,ex-8,y-7,5,6,K);rect(a,ex+3,y-7,5,6,K);rect(a,ex-7,y-7,2,2,W);rect(a,ex+4,y-7,2,2,W);
}
struct Pole{x:i32,lo:i32,hi:i32,kind:u32}
struct Run{x:i32,h:i32,vx:i32,vy:i32,wall:i32,grip:i32,flip:bool,hold:bool,cam:i32,peak:i32,seed:u32,coins:u32,last:i32,t:u32,spin:i32,dead:bool}
impl Run{
 fn new(seed:u32)->Self{Self{x:126,h:16,vx:0,vy:0,wall:1,grip:0,flip:false,hold:false,cam:0,peak:0,seed,coins:0,last:-1,t:0,spin:0,dead:false}}
 fn pole(&self,i:i32)->Pole{let q=mix(self.seed^(i as u32).wrapping_mul(973733));let x=if i==0{104}else if i%2==0{88+(q%46)as i32}else{330+(q%35)as i32};let lo=if i==0{-40}else{i*154-48+(q%20)as i32};let hi=if i==0{130}else{lo+190+(q%35)as i32};Pole{x,lo,hi,kind:if i>3&&q%5==0{1}else if i>7&&q%7==0{2}else{0}}}
 fn jump(&mut self){self.hold=true;if self.wall!=0{self.vx=self.wall*15;self.vy=22;self.wall=0;self.flip=true;self.spin=0;}else if self.flip{self.vx=-self.vx;self.vy=21;self.flip=false;self.spin=1;}}
 fn release(&mut self){self.hold=false;if self.vy>20{self.vy=20}}
 fn coin(&self,row:i32)->i32{160+(mix(self.seed^(row as u32).wrapping_mul(137))%147)as i32}
 fn step(&mut self){if self.dead{return}self.t=self.t.wrapping_add(1);
 if self.spin>0{self.spin+=1;if self.spin>16{self.spin=0}}
 if self.wall==0{let ox=self.x;self.x+=self.vx;self.h+=self.vy;self.vy-=1;
  let row=self.h.max(0)/154;for i in (row-2).max(0)..=row+2{let p=self.pole(i);if self.h<p.lo-9||self.h>p.hi+9{continue}
  let right=self.vx>0;let edge=if right{p.x-22}else{p.x+22};
  if (right&&ox<=edge&&self.x>=edge)||(!right&&ox>=edge&&self.x<=edge){
   if p.kind==1&&self.h>p.hi-48{self.dead=true;break;}
   if p.kind==2&&self.t/12%4==0{self.dead=true;break;}
   self.x=edge;self.wall=if right{-1}else{1};self.grip=i;self.vx=0;self.vy=0;self.flip=false;self.spin=0;break;
  }}
 }else{let p=self.pole(self.grip);if self.h>0||self.grip!=0{self.h-=2;}if self.h<p.lo-8{self.wall=0;self.vx=0;self.vy=-3;self.flip=true;}}
 self.peak=self.peak.max(self.h);let target=(self.h-75).max(0);if target>self.cam{self.cam+=(target-self.cam+3)/4}
 let row=self.h.max(0)/154;if row>0&&row>self.last&&(self.h-row*154-68).abs()<18&&(self.x-self.coin(row)).abs()<20{self.coins+=1;self.last=row;}
 if self.h<self.cam-112||self.h< -58||self.x< -30||self.x>496{self.dead=true}
 }
 fn score(&self)->u32{(self.peak.max(0)/10)as u32}
}
fn rgb(r:u32,g:u32,b:u32)->u16{(((r>>3)<<11)|((g>>2)<<5)|(b>>3))as u16}
fn blend(a:u16,b:u16,t:u32)->u16{let f=|x:u32,y:u32|((x*(32-t)+y*t)/32)as u16;(f((a>>11)as u32,(b>>11)as u32)<<11)|(f(((a>>5)&63)as u32,((b>>5)&63)as u32)<<5)|f((a&31)as u32,(b&31)as u32)}
fn disc(a:&Api,x:i32,y:i32,r:i32,c:u16){for j in (-r..=r).step_by(4){let mut w=r;while w*w+j*j>r*r{w-=1;}rect(a,x-w,y+j,(2*w+1)as u16,4,c)}}
fn cloud(a:&Api,x:i32,y:i32,c:u16,shade:u16){rect(a,x-33,y,82,13,shade);disc(a,x-20,y-1,14,c);disc(a,x,y-9,22,c);disc(a,x+21,y-4,16,c);rect(a,x-25,y,78,8,c);rect(a,x+35,y+8,33,3,c)}
fn palette(map:usize)->(u16,u16,u16,u16,u16){match map{
0=>(0xfcc1,0xff68,0x7d8c,0x24a5,0x3da6),
1=>(0xeaa5,0xff33,0xd4a7,0xaa65,0xf668),
2=>(0x65bf,0xcfff,0x6d9c,0x34b7,0x65fe),
3=>(0x3808,0xda45,0x7b49,0x5185,0xc30a),
4=>(0x0848,0x4134,0x39d5,0x21ad,0x6b5b),
5=>(0x0210,0x5e7d,0x3d5a,0x02d0,0x0c55),
6=>(0x92f0,0xfdb5,0x9bd3,0x422c,0x6350),
7=>(0x10a9,0x6a36,0x4a91,0x29aa,0x6bb1),
8=>(0xfbd7,0xff3b,0xdb16,0xb2af,0xf536),
_=>(0x100c,0x4018,0x631b,0x2810,0x6a1f)}}
fn backdrop(a:&Api,s:&Save,cam:i32){let(top,bottom,far,dark,light)=palette(s.map);for i in 0..16{rect(a,0,i*30,466,30,blend(top,bottom,(i*2)as u32));}
 for i in 0..4{let q=mix(i as u32*691+123);let x=(q%430)as i32;let y=(i*136+cam/5).rem_euclid(560)-45;if s.map==4||s.map==9{rect(a,x,y,4,4,W);rect(a,x+31,y+35,3,3,far)}else{cloud(a,x,y,if s.map==3{0x9a69}else{0xf7ff},if s.map==3{dark}else{0xb71e});}}
 for i in 0..4{let y=(i*150+cam/3).rem_euclid(600)-65;let q=mix(900+i as u32*973);let x=if i%2==0{(q%72)as i32}else{350+(q%70)as i32};
 match s.map{0|8=>{disc(a,x,y,50,far);disc(a,x+25,y-19,28,far);rect(a,x-5,y,11,72,far);},4|5|9=>{disc(a,x,y,24,far);disc(a,x-9,y-7,10,blend(far,bottom,12));},_=>{for j in 0..6{rect(a,x+j*8-36,y+j*12,90-(j*12)as u16,14,far)}}}}
 // Meandering foreground silhouette made of textured tile strips, separate from the playable poles.
 for j in 0..16{let y=j*32;let row=(cam+466-y).div_euclid(32);let wave=(row.rem_euclid(18)-9).abs();let center=233+(wave-4)*15;let half=67+(mix(row.div_euclid(3)as u32)%32)as i32;
 rect(a,center-half,y,(half*2)as u16,32,dark);
 if s.map==0||s.map==8{for k in 0..3{let yy=y+k*11;let q=mix((row as u32).wrapping_mul(23)+k as u32);let r=10+(q%9)as i32;disc(a,center-half,yy,r,dark);disc(a,center+half,yy,r,dark);rect(a,center-half-5,yy-3,5,4,light);rect(a,center+half-5,yy-3,5,4,light);}
 if row%5==0{rect(a,center+10,y+6,7,5,light);rect(a,center+6,y+10,15,5,light);}}
 else{rect(a,center-half,y,6,32,light);rect(a,center+half-6,y,6,32,light);if row%2==0{rect(a,center-half+18,y+6,38,3,light);rect(a,center+10,y+22,43,3,light);}}
 }
}
const NUM:[u16;10]=[0b111101101101111,0b010110010010111,0b111001111100111,0b111001111001111,0b101101111001001,0b111100111001111,0b111100111101111,0b111001001001001,0b111101111101111,0b111101111001111];
fn big_score(a:&Api,score:u32){let mut n=score;let mut d=[0usize;8];let mut len=0;loop{d[len]=(n%10)as usize;len+=1;n/=10;if n==0||len==8{break}}let x=233-len as i32*13;for i in 0..len{let bits=NUM[d[len-1-i]];for yy in 0..5{for xx in 0..3{if bits&(1<<(14-yy*3-xx))!=0{rect(a,x+i as i32*26+xx*7-2,31+yy*7-2,11,11,0x1082);}}}for yy in 0..5{for xx in 0..3{if bits&(1<<(14-yy*3-xx))!=0{rect(a,x+i as i32*26+xx*7,31+yy*7,7,7,W);}}}}}
fn pole_draw(a:&Api,p:&Pole,cam:i32,t:u32){let y=330-(p.hi-cam);let h=(p.hi-p.lo)as u16;let c=if p.kind==2{if t/12%4==0{GOLD}else{0x7bcf}}else{0xd3a4};
 rect(a,p.x-9,y,18,h,0x3183);rect(a,p.x-6,y+3,12,h-6,c);rect(a,p.x-5,y+5,4,h-10,if p.kind==2{W}else{0xfe66});rect(a,p.x+5,y+6,2,h-12,0x92a4);
 rect(a,p.x-6,y+2,12,5,GOLD);rect(a,p.x-6,y+h as i32-7,12,5,0x9a64);
 if p.kind==1{for j in 0..3{for k in 0..5{let w=12-k*2;rect(a,p.x+9,y+4+j*15+k*2,w as u16,2,0x6000);rect(a,p.x-9-w,y+4+j*15+k*2,w as u16,2,0xf986);}}}
 if p.kind==2{for j in 0..(h/14){let yy=y+7+j as i32*14;rect(a,p.x-5,yy,10,3,0x2104);}}
}
const BODY:[&str;15]=["....kk..kk....","...kcckkcck...","..kcccccccck..","..kchhccchhk..",".kchhhccchhhk.",".kchkhcckhhhk.",".kchkhcckhhhk.",".kchhhhhhhhhk.","..khhkkkhhhk..","...kkkkkkkk...","..kccaaacck...","..kccaaaccck..",".kcckccckcck..","..kkkccckkk...","....kkkk......"];
fn actor(a:&Api,x:i32,y:i32,s:usize,d:i32,t:u32,spin:i32,wall:i32){let(_,c,ac)=SKINS[s];let face=blend(c,0xffdf,20);let outline=0x2983;let q=if spin==0{0}else{(spin/4).min(3)};
 for (j,row) in BODY.iter().enumerate(){for(i,ch)in row.bytes().enumerate(){if ch==b'.'{continue}let mut u=i as i32-7;let mut v=j as i32-7;if d<0{u=-u}if q==1{let tmp=u;u=-v;v=tmp}else if q==2{u=-u;v=-v}else if q==3{let tmp=u;u=v;v=-tmp}
 let color=match ch{b'k'=>outline,b'c'=>c,b'h'=>face,_=>ac};rect(a,x+u*3,y+v*3,3,3,color);}}
 if spin==0{if s==3{rect(a,x-12,y-29,6,10,c);rect(a,x+6,y-29,6,10,c);}if s==5{rect(a,x-2,y-29,4,9,ac);}if s==7||s==22{rect(a,x-13,y-10,26,5,ac);}if wall!=0{rect(a,x-wall*19,y-3,7,7,c);rect(a,x-wall*19,y+11,7,5,c);}else{rect(a,x-8,y+20+(t%2)as i32*3,7,4,c);}}
}
fn draw(a:&Api,s:&Save,g:&Run){backdrop(a,s,g.cam);
 let lo=(g.cam-190).max(0)/154;let hi=(g.cam+440)/154+1;
 for i in lo..=hi{let p=g.pole(i);pole_draw(a,&p,g.cam,g.t);if i>0&&i>g.last{let yy=330-(i*154+68-g.cam);let x=g.coin(i);let ww=if g.t%16<8{10}else{5};rect(a,x-ww/2-2,yy-9,(ww+4)as u16,18,0x8203);rect(a,x-ww/2,yy-7,ww as u16,14,GOLD);rect(a,x-ww/2+1,yy-5,2,9,0xfffe);}
 if i>0&&i%6==0{let yy=330-(i*154-g.cam);for k in 0..29{rect(a,k*16,yy,9,2,0x3164);}rect(a,p.x-5,yy-24,5,23,GOLD);rect(a,p.x,yy-24,15,9,0xf9ac);}
 }
 if g.wall==0{for j in 1..4{let xx=g.x-g.vx*j;let yy=330-(g.h-g.cam)+g.vy*j;rect(a,xx-3,yy-2,(9-j*2)as u16,4,0xffde);}}
 actor(a,g.x,330-(g.h-g.cam),s.skin,if g.wall!=0{-g.wall}else if g.vx>=0{1}else{-1},g.t,g.spin,g.wall);
 if g.cam==0&&g.peak<30{txt(a,393,"Нажми для прыжка",W);}
 big_score(a,g.score());a.show();
}
fn menu(a:&Api,s:&Save){backdrop(a,s,0);txt(a,58,"WALL JUMP",W);actor(a,233,132,s.skin,1,0,0,0);number(a,175,"Рекорд",s.best);number(a,197,"Монеты",s.cash);btn(a,229,"ИГРАТЬ",GOLD);btn(a,277,"СКИНЫ",0x9e7f);btn(a,325,"КАРТЫ",0x7ef0);txt(a,383,"Нажми - прыгай",W);a.show()}
fn shop(a:&Api,s:&Save,skin:bool,i:usize){backdrop(a,s,0);txt(a,55,if skin{"СКИНЫ"}else{"КАРТЫ"},W);number(a,80,"Монеты",s.cash);
 if skin{actor(a,233,170,i,1,0,0,0);txt(a,214,SKINS[i].0,W);}else{let(_,bg,mid,edge)=MAPS[i];a.rect(133,130,200,75,bg);a.rect(144,140,28,55,mid);a.rect(294,140,28,55,edge);txt(a,214,MAPS[i].0,W);}
 let mut b=Line::new();let _=write!(b,"<  {} / {}  >",i+1,if skin{24}else{10});txt(a,249,b.s(),W);
 let unlocked=if skin{s.skins&(1<<i)!=0}else{s.maps&(1<<i)!=0};let selected=if skin{s.skin==i}else{s.map==i};
 if selected{btn(a,287,"ВЫБРАН",0x7ef0)}else if unlocked{btn(a,287,"ВЫБРАТЬ",GOLD)}else{let mut l=Line::new();let _=write!(l,"КУПИТЬ {}",if skin{5+i*3}else{10+i*5});btn(a,287,l.s(),GOLD)}
 btn(a,338,"НАЗАД",0xbdf7);a.show()}
fn end(a:&Api,s:&Save,g:&Run){backdrop(a,s,g.cam);txt(a,95,"ИГРА ОКОНЧЕНА",W);number(a,135,"Высота",g.score());number(a,163,"Рекорд",s.best);number(a,191,"Монеты +",g.coins);btn(a,241,"ЕЩЁ РАЗ",GOLD);btn(a,294,"МЕНЮ",0xbdf7);a.show()}
fn main(a:&'static Api)->i32{let mut s=Save::load(a);let mut mode=0u8;let mut idx=0usize;let mut g=Run::new(a.now());let mut next=a.now();a.keep_screen_on(true);menu(a,&s);
 loop{let wait=if mode==1{(next.wrapping_sub(a.now())as i32).max(0)as u32}else{u32::MAX};if let Some(e)=a.event(wait){match e.kind{
 BUTTON=>{if mode==1{s.cash=s.cash.saturating_add(g.coins);s.best=s.best.max(g.score());}s.save(a);a.keep_screen_on(false);return 0;},
 PAUSE=>{if mode==1{g.release();}loop{match a.event(u32::MAX).map(|v|v.kind){Some(RESUME)=>break,Some(BUTTON)=>{if mode==1{s.cash=s.cash.saturating_add(g.coins);s.best=s.best.max(g.score());}s.save(a);a.keep_screen_on(false);return 0},_=>{}}}next=a.now();if mode==1{draw(a,&s,&g)}else if mode==0{menu(a,&s)}else if mode==4{end(a,&s,&g)}else{shop(a,&s,mode==2,idx)}},
 CROWN if mode==2||mode==3=>{let n=if mode==2{24}else{10};idx=(idx as i32+e.delta.signum()as i32).rem_euclid(n)as usize;shop(a,&s,mode==2,idx)},
 TOUCH_UP if mode==1=>g.release(),
 TOUCH_DOWN=>{let y=e.y;match mode{
 0=>{if (229..269).contains(&y){g=Run::new(a.now());mode=1;next=a.now();}else if (277..317).contains(&y){mode=2;idx=s.skin;shop(a,&s,true,idx);}else if (325..365).contains(&y){mode=3;idx=s.map;shop(a,&s,false,idx);}},
 1=>g.jump(),
 2|3=>{let is_skin=mode==2;let n=if is_skin{24}else{10};if (235..280).contains(&y){idx=(idx+if e.x<233{n-1}else{1})%n;}else if (287..327).contains(&y){let bit=1u32<<idx;let price=if is_skin{5+idx*3}else{10+idx*5}as u32;let owned=if is_skin{s.skins&bit!=0}else{s.maps&bit!=0};if owned||s.cash>=price{if !owned{s.cash-=price;}if is_skin{s.skins|=bit;s.skin=idx;}else{s.maps|=bit;s.map=idx;}s.save(a);}}else if (338..378).contains(&y){mode=0;menu(a,&s);continue}shop(a,&s,is_skin,idx);},
 4=>{if (241..281).contains(&y){g=Run::new(a.now());next=a.now();mode=1;}else if (294..334).contains(&y){mode=0;menu(a,&s);}},_=>{}
 }},_=>{}}}
 if mode==1&&(a.now().wrapping_sub(next)as i32)>=0{g.step();if g.dead{s.cash=s.cash.saturating_add(g.coins);s.best=s.best.max(g.score());s.save(a);mode=4;end(a,&s,&g);}else{draw(a,&s,&g);}next=a.now().wrapping_add(25);}
 }
}
}
