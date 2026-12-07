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
("Обезьянка",0xa2e4,0xfdb1),("Лис",0xfaa0,0xffdf),("Панда",0xffff,0x18e3),("Кролик",0xef9f,0xfbb7),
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
// 25 ms fixed simulation ticks. All distances in logical screen pixels.
const SPACING:i32=138;
const WALL_HALF:i32=9;
const BODY_HALF:i32=15;
const NORMAL:u32=0; const SPIKES:u32=1; const ELECTRIC:u32=2;
const SPRING:u32=3; const CRUMBLE:u32=4; const MOVING:u32=5; const SAW:u32=6;
struct Pole{x:i32,lo:i32,hi:i32,kind:u32}
struct Run{x:i32,h:i32,vx:i32,vy:i32,wall:i32,grip:i32,flip:bool,hold:bool,cam:i32,peak:i32,seed:u32,map:usize,coins:u32,last:i32,t:u32,spin:i32,dead:bool,age:i32,slide:i32,buffer:i32,broken:[i32;8],break_at:usize,checkpoint:i32,continued:i32,safe:i32}
impl Run{
 fn new(seed:u32,map:usize)->Self{Self{x:128,h:36,vx:0,vy:0,wall:1,grip:0,flip:false,hold:false,cam:0,peak:0,seed,map,coins:0,last:-1,t:0,spin:0,dead:false,age:0,slide:0,buffer:0,broken:[-1;8],break_at:0,checkpoint:0,continued:0,safe:0}}
 fn pole(&self,i:i32)->Pole{
 let q=mix(self.seed^(i as u32).wrapping_mul(973733)^(self.map as u32).wrapping_mul(7919));
 let gap=[196,206,188,210,178,194,202,184,192,200][self.map];
 let center=233+((q>>9)%21)as i32-10;
 let x=if i==0{104}else if i%2==0{center-gap/2}else{center+gap/2};
 let lo=if i==0{-65}else{i*SPACING-62+(q%22)as i32};
 let hi=if i==0{110}else{lo+172+((q>>16)%48)as i32};
 let kind=if i<3||i%6==0||i%6==1{NORMAL}else{let n=(q>>4)%12;match n{0|1=>SPIKES,2=>ELECTRIC,3=>SPRING,4=>CRUMBLE,5=>MOVING,6 if i>8=>SAW,_=>NORMAL}};
 let x=x+if kind==MOVING{let p=(self.t as i32+i*13).rem_euclid(72);(if p<36{p}else{72-p})-18}else{0};
 Pole{x,lo,hi,kind}
 }
 fn gone(&self,i:i32)->bool{self.broken.contains(&i)}
 fn break_wall(&mut self,i:i32){self.broken[self.break_at]=i;self.break_at=(self.break_at+1)%8;}
 fn launch(&mut self,dir:i32,boost:bool){self.vx=dir*if boost{13}else{10};self.vy=if boost{23}else{19};self.wall=0;self.flip=true;self.age=0;self.spin=0;self.slide=0;self.buffer=0;}
 fn jump(&mut self){self.hold=true;if self.wall!=0{self.launch(self.wall,false)}else if self.flip&&self.age>=3{let d=if self.vx>=0{-1}else{1};self.vx=d*11;self.vy=18;self.flip=false;self.age=0;self.spin=1;self.buffer=0;}else{self.buffer=4;}}
 fn release(&mut self){self.hold=false;if self.vy>15&&self.age<5&&self.spin==0{self.vy=15}}
 fn coin(&self,row:i32)->i32{175+(mix(self.seed^(row as u32).wrapping_mul(137))%117)as i32}
 fn live_electric(&self,i:i32)->bool{(self.t+i as u32*7)%96<34}
 fn saw(&self,p:&Pole,i:i32)->(i32,i32){let q=(self.t as i32*3+i*31).rem_euclid(144);let f=if q<72{q}else{144-q};(p.x+if i%2==0{24}else{-24},p.lo+24+f*(p.hi-p.lo-48)/72)}
 fn hurt(&self,p:&Pole,i:i32)->bool{
 if self.safe>0{return false}
 let dx=(self.x-p.x).abs();
 (p.kind==SPIKES&&dx<35&&self.h>p.hi-42&&self.h<p.hi+16)||
 (p.kind==ELECTRIC&&self.live_electric(i)&&dx<29&&self.h>p.lo&&self.h<p.hi)||
 (p.kind==SAW&&{let(x,y)=self.saw(p,i);(self.x-x).abs()<25&&(self.h-y).abs()<25})
 }
 fn revive(&mut self)->bool{if self.checkpoint<=self.continued{return false}let i=self.checkpoint;let p=self.pole(i);let dir=if i%2==0{1}else{-1};self.x=p.x+dir*(WALL_HALF+BODY_HALF);self.h=p.hi-48;self.wall=dir;self.grip=i;self.cam=(self.h-96).max(0);self.vx=0;self.vy=0;self.spin=0;self.flip=false;self.dead=false;self.safe=32;self.continued=i;self.buffer=0;self.slide=0;self.hold=false;true}
 fn step(&mut self){if self.dead{return}self.t=self.t.wrapping_add(1);self.age+=1;if self.safe>0{self.safe-=1}
 if self.spin>0{self.spin+=1;if self.spin>12{self.spin=0}}
 if self.wall!=0{
 let p=self.pole(self.grip);self.x=p.x+self.wall*(WALL_HALF+BODY_HALF);
 if self.grip!=0||self.h>36{self.slide=(self.slide+1).min(36);self.h-=1+self.slide/18;}
 if self.h<p.lo-12||self.gone(self.grip){self.vx=self.wall*4;self.vy=-3;self.wall=0;self.flip=true;self.age=0;}
 else if p.kind==CRUMBLE&&self.slide>=9{self.break_wall(self.grip);self.wall=0;self.vx=0;self.vy=-4;self.flip=true;self.age=0;}
 }else{
 let ox=self.x;let oh=self.h;self.x+=self.vx;self.h+=self.vy;
 self.vy=(self.vy-1).max(-23);
 let row=self.h.max(0)/SPACING;
 let mut hit=-1;let mut edge=0;let mut dist=i32::MAX;
 if self.vx!=0{let right=self.vx>0;for i in (row-2).max(0)..=row+3{
 if self.gone(i){continue}let p=self.pole(i);let ex=p.x+if right{-(WALL_HALF+BODY_HALF)}else{WALL_HALF+BODY_HALF};
 let delta=ex-ox;
 if (right&&delta>=0&&ex<=self.x)||(!right&&delta<=0&&ex>=self.x){
 let cross=oh+(self.h-oh)*delta/self.vx;
 if cross>=p.lo-4&&cross<=p.hi+4&&delta.abs()<dist{dist=delta.abs();hit=i;edge=ex;}
 }}}
 if hit>=0{let p=self.pole(hit);self.x=edge;let dir=if self.vx>0{-1}else{1};if self.hurt(&p,hit){self.dead=true;}else if p.kind==SPRING{self.launch(dir,true);}else{self.wall=dir;self.grip=hit;self.vx=0;self.vy=0;self.flip=false;self.spin=0;self.slide=0;self.age=0;
 if hit%6==0&&hit>self.checkpoint{self.checkpoint=hit;}
 if self.buffer>0{self.launch(dir,false);}
 }}
 }
 let row=self.h.max(0)/SPACING;for i in (row-1).max(0)..=row+2{if !self.gone(i)&&self.hurt(&self.pole(i),i){self.dead=true}}
 if self.buffer>0{self.buffer-=1;}
 self.peak=self.peak.max(self.h);let target=(self.h-90).max(0);if target>self.cam{self.cam+=(target-self.cam+3)/4}
 if row>0&&row>self.last&&(self.h-row*SPACING-45).abs()<19&&(self.x-self.coin(row)).abs()<20{self.coins+=1;self.last=row;}
 if self.h<self.cam-118||self.h< -65||self.x<25||self.x>441{self.dead=true}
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
fn pole_draw(a:&Api,g:&Run,p:&Pole,i:i32){if g.gone(i){return}let y=330-(p.hi-g.cam);let h=(p.hi-p.lo)as u16;
 let c=match p.kind{SPRING=>0x995f,CRUMBLE=>0x9c92,ELECTRIC=>0x06fc,MOVING=>0x7db9,SAW=>0x9d75,_=>0xd3a4};
 let bright=blend(c,W,12);let dark=blend(c,0x18a3,18);
 rect(a,p.x-9,y,18,h,0x3183);rect(a,p.x-6,y+3,12,h-6,c);rect(a,p.x-6,y+4,3,h-8,bright);rect(a,p.x+4,y+4,2,h-8,dark);
 for k in 0..h/26{let yy=y+8+k as i32*26;rect(a,p.x-6,yy,12,3,dark);if p.kind==SPRING{rect(a,p.x-4,yy-6,8,3,W);rect(a,p.x-2,yy-9,4,3,W)}if p.kind==CRUMBLE{rect(a,p.x-3,yy-12,2,12,dark);rect(a,p.x+2,yy,2,9,dark);}}
 if p.kind==SPIKES{for j in 0..3{for k in 0..6{let w=12-k*2;rect(a,p.x+9,y+4+j*13+k*2,w as u16,2,0xe71c);rect(a,p.x-9-w,y+4+j*13+k*2,w as u16,2,0xe71c);}}}
 if p.kind==ELECTRIC&&g.live_electric(i){for j in 0..h/10{let yy=y+j as i32*10;let n=((g.t+j as u32*3)%3)as i32;rect(a,p.x-15+n*2,yy,5,6,0xffe0);rect(a,p.x+11-n*2,yy+2,5,6,W);}}
 if p.kind==SAW{let(x,h)=g.saw(p,i);let yy=330-(h-g.cam);disc(a,x,yy,13,0xd69a);disc(a,x,yy,6,0x3186);for j in 0..8{let dx=[0,10,14,10,0,-10,-14,-10][(j+(g.t/3)as usize)%8];let dy=[-14,-10,0,10,14,10,0,-10][(j+(g.t/3)as usize)%8];rect(a,x+dx-3,yy+dy-3,6,6,W);}}
 if i>0&&i%6==0{let c=if g.checkpoint>=i{0x77e0}else{GOLD};rect(a,p.x-3,y-20,3,20,W);rect(a,p.x,y-20,17,11,c);rect(a,p.x+13,y-16,7,4,c);}
}
const MONKEY:[&str;13]=["....kkkkk.....","...kccccck....",".kkccccccckk..","kchhchhhhchhk.","kchhkhhkhhhhk.",".kchhhhhhhhk..","..kkhhhhhhk...","...kcccckk....","..kchhhcck.kk.","..kchhhcckkck.","..kcccccckck..","...kkckckkk...","....kk.kk....."];
const CAT:[&str;13]=["..kk.....kk...",".kcck...kcck..",".kccckkkccck..",".kccccccccck..","kccchhhhcccck.","kchhkhhkhhhck.","kchhhhhhhhhck."," .kkhhhkhhkk..","...kccccck....","..kccaaacc k..","..kccaaacck.k.","...kccccckkk..","...kk...kk...."];
const RABBIT:[&str;13]=["...kk...kk....","..kcck.kcck...","..kack.kack...","..kack.kack...","...kckkkck....","..kccccccck...","..kchkhkhck...","..kchhhhcck...","...kkkkkk.....","...kcaack.....","..kccaaacck...","..kcccccckk...","...kk..kk....."];
const ROBOT:[&str;13]=["......ak......","......kk......","...kkkkkkkk...","..kcccccccck..","..kcaaaaaack..","..kcakaaakck..","..kcaaaaaack..","..kcccccccck..","...kkkkkkkk...","..kckaaakck...","..kckaaakck...","...kccccc k...","...kk...kk...."];
const BIRD:[&str;13]=[".....kkkk.....","...kkcccckk...","..kcccccccck..","..kchhkhhcck..","..kchhhhaaak..","..kcccccaak...","..kchhhhcck..."," .kchhhhcck...","kckchhhhcck...","kccchhhhcck...","..kcccccck....","...kkkkkk.....","...aa..aa....."];
const GHOST:[&str;13]=["....kkkkkk....","...kcccccck...","..kcccccccck..","..kchkhkhcck..","..kchkhkhcck..","..kcccccccck..","..kccaaaacck..","..kcccccccck..",".kcccccccccck.",".kcccccccccck.",".kckcckcckcck.",".kk.kk.kk.kk..",".............."];
const FROG:[&str;13]=["..kkkk..kkkk..",".kchhkkkchhck.",".kchkkkchkkck.","..kcccccccck..",".kcccccccccck.","kchhhhhhhhhhck","kchhhhhhhhhhck",".kkhhhhhhhhkk.","..kcccccccck..","..kchhhhccck..",".kccchhhcccck.","kcccckkkkcccck",".kkkk....kkkk."];
const HELMET:[&str;13]=["....kkkkkk....","..kkcccccckk..",".kcccccccccck.",".kcaaaaaaaack.",".kcahhhhhaack.",".kcahkhkhack..",".kcaaaaaaaack.","..kcccccccck..","...kkkkkkkk...","..kccaaacck...","..kccaaacck...","..kccccccck...","...kk...kk...."];
fn actor(a:&Api,x:i32,y:i32,s:usize,d:i32,t:u32,spin:i32,wall:i32){let(_,c,ac)=SKINS[s];let face=blend(c,0xffdf,22);let outline=0x2124;
 let body=match s{0|6|13|20=>&MONKEY,1|2|7|10|17|18|23=>&CAT,3=>&RABBIT,5|22=>&ROBOT,8|12|14|15=>&BIRD,9|16|19|21=>&GHOST,4=>&FROG,_=>&HELMET};
 // Q8 sine/cosine for 12-step backflip; transform every pixel, including decorations.
 let cos=[256,222,128,0,-128,-222,-256,-222,-128,0,128,222];
 let sin=[0,128,222,256,222,128,0,-128,-222,-256,-222,-128];
 let q=if spin==0{0}else{((spin-1)as usize).min(11)};
 for(j,row)in body.iter().enumerate(){let mut i=0;let b=row.as_bytes();while i<b.len(){let ch=b[i];if ch==b'.'||ch==b' '{i+=1;continue}let color=match ch{b'k'=>outline,b'c'=>c,b'h'=>face,_=>ac};
 let u=(i as i32-7)*3*d;let mut v=(j as i32-6)*3;
 if spin==0&&wall!=0&&j>=10{v+=((t/4+j as u32)%2)as i32*2;}
 let xx=(u*cos[q]-v*sin[q])/256;let yy=(u*sin[q]+v*cos[q])/256;
 rect(a,x+xx,y+yy,3,3,color);i+=1;}}
 if spin==0{match s{1|10=>{rect(a,x-24*d-3,y+5,9,6,c);rect(a,x-29*d-3,y+2,6,6,face);},2=>{rect(a,x-12,y-6,6,6,outline);rect(a,x+6,y-6,6,6,outline);},7=>rect(a,x-12,y-6,24,4,ac),12=>{rect(a,x-20*d-4,y,8,10,W);rect(a,x-10,y+5,20,3,outline);},17|18=>rect(a,x-2,y-25,5,8,ac),19=>rect(a,x-3,y-24,6,8,ac),21=>{rect(a,x-11,y-1,22,3,ac);rect(a,x-12,y+8,24,3,ac);},_=>{}}
 if wall!=0{rect(a,x-wall*17-2,y-4,6,6,face);rect(a,x-wall*17-2,y+9,6,5,c);}else{rect(a,x-7,y+18+(t%2)as i32*2,5,4,c);}}
}
fn draw(a:&Api,s:&Save,g:&Run){backdrop(a,s,g.cam);
 let lo=(g.cam-210).max(0)/SPACING;let hi=(g.cam+390)/SPACING+1;
 for i in lo..=hi{let p=g.pole(i);pole_draw(a,g,&p,i);if i>0&&i>g.last{let yy=330-(i*SPACING+45-g.cam);let x=g.coin(i);let ww=if g.t%16<8{10}else{5};rect(a,x-ww/2-2,yy-9,(ww+4)as u16,18,0x8203);rect(a,x-ww/2,yy-7,ww as u16,14,GOLD);rect(a,x-ww/2+1,yy-5,2,9,0xfffe);}}
 if g.wall==0{for j in 1..4{let xx=g.x-g.vx*j;let yy=330-(g.h-g.cam)+g.vy*j;rect(a,xx-3,yy-2,(9-j*2)as u16,4,0xffde);}}
 if g.safe==0||g.t%4<2{actor(a,g.x,330-(g.h-g.cam),s.skin,if g.wall!=0{-g.wall}else if g.vx>=0{1}else{-1},g.t,g.spin,g.wall);}
 if g.cam==0&&g.peak<45{txt(a,393,"Нажми для прыжка",W);}
 big_score(a,g.score());if g.checkpoint>g.continued{txt(a,75,"ЧЕКПОИНТ",0xffe0);}
 a.show();
}
fn menu(a:&Api,s:&Save){backdrop(a,s,0);txt(a,58,"WALL JUMP",W);actor(a,233,132,s.skin,1,0,0,0);number(a,175,"Рекорд",s.best);number(a,197,"Монеты",s.cash);btn(a,229,"ИГРАТЬ",GOLD);btn(a,277,"СКИНЫ",0x9e7f);btn(a,325,"КАРТЫ",0x7ef0);txt(a,383,"Нажми - прыгай",W);a.show()}
fn shop(a:&Api,s:&Save,skin:bool,i:usize){backdrop(a,s,0);txt(a,55,if skin{"СКИНЫ"}else{"КАРТЫ"},W);number(a,80,"Монеты",s.cash);
 if skin{actor(a,233,170,i,1,0,0,0);txt(a,214,SKINS[i].0,W);}else{let(_,bg,mid,edge)=MAPS[i];a.rect(133,130,200,75,bg);a.rect(144,140,28,55,mid);a.rect(294,140,28,55,edge);txt(a,214,MAPS[i].0,W);}
 let mut b=Line::new();let _=write!(b,"<  {} / {}  >",i+1,if skin{24}else{10});txt(a,249,b.s(),W);
 let unlocked=if skin{s.skins&(1<<i)!=0}else{s.maps&(1<<i)!=0};let selected=if skin{s.skin==i}else{s.map==i};
 if selected{btn(a,287,"ВЫБРАН",0x7ef0)}else if unlocked{btn(a,287,"ВЫБРАТЬ",GOLD)}else{let mut l=Line::new();let _=write!(l,"КУПИТЬ {}",if skin{5+i*3}else{10+i*5});btn(a,287,l.s(),GOLD)}
 btn(a,338,"НАЗАД",0xbdf7);a.show()}
fn end(a:&Api,s:&Save,g:&Run){backdrop(a,s,g.cam);txt(a,95,"ИГРА ОКОНЧЕНА",W);number(a,135,"Высота",g.score());number(a,163,"Рекорд",s.best);number(a,191,"Монеты +",g.coins);btn(a,224,"ЕЩЁ РАЗ",GOLD);if g.checkpoint>g.continued{btn(a,272,"ЧЕКПОИНТ",0x7ef0);}btn(a,320,"МЕНЮ",0xbdf7);a.show()}
fn main(a:&'static Api)->i32{let mut s=Save::load(a);let mut mode=0u8;let mut idx=0usize;let mut g=Run::new(a.now(),s.map);let mut next=a.now();a.keep_screen_on(true);menu(a,&s);
 loop{let wait=if mode==1{(next.wrapping_sub(a.now())as i32).max(0)as u32}else{u32::MAX};if let Some(e)=a.event(wait){match e.kind{
 BUTTON=>{if mode==1{s.cash=s.cash.saturating_add(g.coins);s.best=s.best.max(g.score());}s.save(a);a.keep_screen_on(false);return 0;},
 PAUSE=>{if mode==1{g.release();}loop{match a.event(u32::MAX).map(|v|v.kind){Some(RESUME)=>break,Some(BUTTON)=>{if mode==1{s.cash=s.cash.saturating_add(g.coins);s.best=s.best.max(g.score());}s.save(a);a.keep_screen_on(false);return 0},_=>{}}}next=a.now();if mode==1{draw(a,&s,&g)}else if mode==0{menu(a,&s)}else if mode==4{end(a,&s,&g)}else{shop(a,&s,mode==2,idx)}},
 CROWN if mode==2||mode==3=>{let n=if mode==2{24}else{10};idx=(idx as i32+e.delta.signum()as i32).rem_euclid(n)as usize;shop(a,&s,mode==2,idx)},
 TOUCH_UP if mode==1=>g.release(),
 TOUCH_DOWN=>{let y=e.y;match mode{
 0=>{if (229..269).contains(&y){g=Run::new(a.now(),s.map);mode=1;next=a.now();}else if (277..317).contains(&y){mode=2;idx=s.skin;shop(a,&s,true,idx);}else if (325..365).contains(&y){mode=3;idx=s.map;shop(a,&s,false,idx);}},
 1=>g.jump(),
 2|3=>{let is_skin=mode==2;let n=if is_skin{24}else{10};if (235..280).contains(&y){idx=(idx+if e.x<233{n-1}else{1})%n;}else if (287..327).contains(&y){let bit=1u32<<idx;let price=if is_skin{5+idx*3}else{10+idx*5}as u32;let owned=if is_skin{s.skins&bit!=0}else{s.maps&bit!=0};if owned||s.cash>=price{if !owned{s.cash-=price;}if is_skin{s.skins|=bit;s.skin=idx;}else{s.maps|=bit;s.map=idx;}s.save(a);}}else if (338..378).contains(&y){mode=0;menu(a,&s);continue}shop(a,&s,is_skin,idx);},
 4=>{if (224..264).contains(&y){g=Run::new(a.now(),s.map);next=a.now();mode=1;}else if (272..312).contains(&y)&&g.revive(){g.coins=0;next=a.now();mode=1;}else if (320..360).contains(&y){mode=0;menu(a,&s);}},_=>{}
 }},_=>{}}}
 if mode==1&&(a.now().wrapping_sub(next)as i32)>=0{let mut steps=0;while (a.now().wrapping_sub(next)as i32)>=0&&steps<4&&!g.dead{g.step();next=next.wrapping_add(25);steps+=1;}if g.dead{s.cash=s.cash.saturating_add(g.coins);s.best=s.best.max(g.score());s.save(a);mode=4;end(a,&s,&g);}else{draw(a,&s,&g);}if steps==4&&(a.now().wrapping_sub(next)as i32)>=0{next=a.now().wrapping_add(25);}}
 }
}
}
