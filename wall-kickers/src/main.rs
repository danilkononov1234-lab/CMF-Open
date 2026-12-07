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
const MAP_COUNT:usize=11;
const MAPS:[(&str,u16,u16,u16);MAP_COUNT]=[
("Лес",0x1268,0x3447,0x7d46),("Пустыня",0x92a4,0xb482,0xf5c8),
("Ледник",0x2a52,0x5cba,0xc75f),("Вулкан",0x3808,0x6965,0xfa03),
("Космос",0x0845,0x28ae,0x797f),("Океан",0x0130,0x02ba,0x07db),
("Город",0x18c7,0x4a69,0x9df1),("Пещера",0x2107,0x528a,0xa36b),
("Сакура",0x51aa,0x926f,0xfbb8),("Неон",0x1029,0x3957,0x07f5),("Праздник",0xf36f,0x4d1c,0xfddf)];
const SKIN_COUNT:usize=35;
const SKIN_NAMES:[&str;SKIN_COUNT]=["Monkey","Captain Hook","Gorilla","Alessandro","Ice King","Chameleon","Robot","Fire Queen","Barbara Ann","Sloth","Squirrel","Brian","Time Surfer","Snail","Sombrero","Capybara","Dragon","Unicorn","Cyclops","Duck","Game Console","Blue Hat","Spiky Creature","Adventurer","Red Cap","Dark Beast","Green Outfit","Brown Hair","Pink Creature","Tabby Cat","Curly Hair","Red Creature","Grey Helmet","Round Creature","Brown Creature"];
static SKIN_PIXELS:&[u8;SKIN_COUNT*704]=include_bytes!("skin_pixels.bin");
struct Line{b:[u8;64],n:usize}
impl Line{fn new()->Self{Self{b:[0;64],n:0}} fn s(&self)->&str{core::str::from_utf8(&self.b[..self.n]).unwrap_or("")}}
impl Write for Line{fn write_str(&mut self,s:&str)->core::fmt::Result{if self.n+s.len()>64{return Err(core::fmt::Error)}self.b[self.n..self.n+s.len()].copy_from_slice(s.as_bytes());self.n+=s.len();Ok(())}}
fn txt(a:&Api,y:i16,s:&str,c:u16){a.text(233-8*s.chars().count() as i16,y,s,c)}
fn number(a:&Api,y:i16,s:&str,n:u32){let mut b=Line::new();let _=write!(b,"{} {}",s,n);txt(a,y,b.s(),W)}
// Compose gameplay off-screen using an indexed RGB565 surface. No heap, no large stack buffers.
const RW:usize=176;
const RH:usize=176;
const OUT_W:usize=466;
const BAND:usize=6;
static mut FRAME:[u8;RW*RH]=[0;RW*RH];
static mut COLORS:[u16;256]=[0;256];
static mut OUTPUT:[u16;OUT_W*BAND]=[0;OUT_W*BAND];
static mut COLOR_N:usize=0;
static mut HASHES:[u32;78]=[0;78];
static mut VALID:bool=false;
fn invalidate(){unsafe{VALID=false;}}
static mut COMPOSING:bool=false;
fn begin_frame(){unsafe{COMPOSING=true;COLOR_N=0;}}
fn rect(a:&Api,x:i32,y:i32,w:u16,h:u16,c:u16){
 let l=x.max(0).min(466);let r=(x+w as i32).max(0).min(466);
 let top=y.max(0).min(466);let bottom=(y+h as i32).max(0).min(466);
 if l>=r||top>=bottom{return}
 unsafe{
 if !COMPOSING{a.rect(l as i16,top as i16,(r-l)as u16,(bottom-top)as u16,c);return}
 let colors=core::ptr::addr_of_mut!(COLORS).cast::<u16>();
 let mut ci=0usize;while ci<COLOR_N&&*colors.add(ci)!=c{ci+=1;}
 if ci==COLOR_N{if ci<256{*colors.add(ci)=c;COLOR_N+=1;}else{ci=0;}}
 let x0=(l as usize*RW)/466;let x1=((r as usize*RW+465)/466).min(RW);
 let y0=(top as usize*RH)/466;let y1=((bottom as usize*RH+465)/466).min(RH);
 let f=core::ptr::addr_of_mut!(FRAME).cast::<u8>();
 for yy in y0..y1{core::ptr::write_bytes(f.add(yy*RW+x0),ci as u8,x1-x0);}
 }
}
fn present_frame(a:&Api){
 unsafe{
 COMPOSING=false;
 let f=core::ptr::addr_of!(FRAME).cast::<u8>();
 let palette=core::ptr::addr_of!(COLORS).cast::<u16>();
 let out=core::ptr::addr_of_mut!(OUTPUT).cast::<u16>();
 let mut y=0usize;
 while y<466{
 let count=BAND.min(466-y);
 // Hash the actual RGB565 colors, not palette indices; unchanged strips need no panel writes.
 let mut hash=2166136261u32;
 let first=y*RH/466;let last=(y+count-1)*RH/466;
 for sy in first..=last{let src=f.add(sy*RW);for x in 0..RW{hash=(hash^(*palette.add(*src.add(x)as usize)as u32)).wrapping_mul(16777619);}}
 let hp=core::ptr::addr_of_mut!(HASHES).cast::<u32>().add(y/BAND);
 // HUD is drawn outside the surface, so refresh these bands regardless.
 if VALID&&*hp==hash{y+=count;continue}
 *hp=hash;
 for row in 0..count{
 let sy=(y+row)*RH/466;
 if row>0&&sy==(y+row-1)*RH/466{
 core::ptr::copy_nonoverlapping(out.add((row-1)*OUT_W),out.add(row*OUT_W),OUT_W);
 }else{let src=f.add(sy*RW);let dst=out.add(row*OUT_W);
 for x in 0..RW{let c=*palette.add(*src.add(x)as usize);let l=(x*466+RW-1)/RW;let r=((x+1)*466+RW-1)/RW;for xx in l..r{*dst.add(xx)=c;}}}
 }
 let pix=core::slice::from_raw_parts(out,count*OUT_W);
 if a.pixels(pix,0,y as i16,OUT_W as u16,count as u16)<0{*hp=hash^0xffffffff;}
 y+=count;
 }
 VALID=true;
 }
}
fn mix(mut n:u32)->u32{n^=n>>16;n=n.wrapping_mul(0x7feb352d);n^=n>>15;n=n.wrapping_mul(0x846ca68b);n^(n>>16)}
fn btn(a:&Api,y:i16,s:&str,c:u16){a.rect(111,y+4,248,40,0x0845);a.rect(107,y,252,40,0x18c7);a.rect(111,y+3,244,34,c);a.rect(115,y+5,236,3,blend(c,W,15));a.rect(115,y+32,236,3,blend(c,K,12));txt(a,y+12,s,K)}
fn checker(a:&Api){invalidate();a.rect(0,0,466,466,0x04b7);for y in 0..8{for x in 0..8{if (x+y)%2==0{a.rect((x*60)as i16,(y*60)as i16,60,60,0x0494)}}}}
fn menu_title(a:&Api,y:i16,s:&str){txt(a,y+3,s,0x0027);txt(a,y,s,W)}
fn card(a:&Api,x:i16,y:i16,w:u16,h:u16,selected:bool){a.rect(x-3,y-3,w+6,h+6,if selected{W}else{0x0350});a.rect(x,y,w,h,0x032e);}
#[derive(Clone,Copy)]
struct Save{cash:u32,best:u32,skins:u32,maps:u32,skin:usize,map:usize,runs:u32,total:u32,earned:u32,flags:u8}
impl Save{
 fn new()->Self{Self{cash:0,best:0,skins:1,maps:1,skin:0,map:0,runs:0,total:0,earned:0,flags:9}}
 fn load(a:&Api)->Self{let mut b=[0;35];let mut s=Self::new();let n=a.load(&mut b);
 if n>=22&&(&b[..4]==b"WJ01"|| &b[..4]==b"WJ02"|| &b[..4]==b"WJ03"|| &b[..4]==b"WJ04"){
 let r=|i:usize|u32::from_le_bytes([b[i],b[i+1],b[i+2],b[i+3]]);
 s.cash=r(4);s.best=if &b[..4]==b"WJ01"{0}else{r(8)};s.skins=r(12)|1;s.maps=r(16)|1;s.skin=(b[20]as usize).min(SKIN_COUNT-1);s.map=(b[21]as usize).min(MAP_COUNT-1);if s.maps&(1<<s.map)==0{s.map=0}
 if n>=35&&(&b[..4]==b"WJ03"|| &b[..4]==b"WJ04"){s.runs=r(22);s.total=r(26);s.earned=r(30);s.flags=b[34]&15;if &b[..4]==b"WJ03"{s.flags|=8;}}
 }s}
 fn save(&self,a:&Api){let mut b=[0;35];b[..4].copy_from_slice(b"WJ04");for(i,n)in [self.cash,self.best,self.skins,self.maps].iter().enumerate(){b[4+i*4..8+i*4].copy_from_slice(&n.to_le_bytes());}b[20]=self.skin as u8;b[21]=self.map as u8;
 for(i,n)in [self.runs,self.total,self.earned].iter().enumerate(){b[22+i*4..26+i*4].copy_from_slice(&n.to_le_bytes());}b[34]=self.flags;let _=a.save(&b);}
 fn settle(&mut self,a:&Api,g:&mut Run){self.cash=self.cash.saturating_add(g.coins);self.earned=self.earned.saturating_add(g.coins);self.total=self.total.saturating_add(g.score().saturating_sub(g.banked_score));g.banked_score=g.score();self.best=self.best.max(g.score());g.coins=0;self.save(a);}

}
// Fixed 60 Hz simulation, velocities are Q8 pixels per tick. Hazard clock retains 40 Hz timing.
fn advance_clock(deadline:u32,phase:&mut u32)->u32{*phase+=2;let dt=if *phase>=3{*phase-=3;17}else{16};deadline.wrapping_add(dt)}
const SPACING:i32=96;
const VIEW_L:i32=155;const VIEW_R:i32=311;
const GRAVITY:i32=132;
const WALL_HALF:i32=9;
const BODY_HALF:i32=15;
const NORMAL:u32=0; const SPIKES:u32=1; const ELECTRIC:u32=2;
const SPRING:u32=3; const CRUMBLE:u32=4; const MOVING:u32=5; const SAW:u32=6; const ROTATING:u32=7; const BALL:u32=8; const BELT:u32=9;
struct Pole{x:i32,lo:i32,hi:i32,kind:u32}
struct Run{x:i32,h:i32,vx:i32,vy:i32,wall:i32,grip:i32,flip:bool,hold:bool,cam:i32,peak:i32,seed:u32,map:usize,coins:u32,last:i32,t:u32,spin:i32,dead:bool,age:i32,slide:i32,buffer:i32,broken:[i32;8],break_at:usize,checkpoint:i32,continued:i32,safe:i32,score_flash:i32,shown_score:u32,last_scored:i32,fx:i32,fy:i32,sub:u32,shield:bool,pickup:i32,banked_score:u32,fps:u32,coin_flash:i32,jump_fx:i32,sfx:u8,checkpoint_score:u32,checkpoint_h:i32,checkpoint_side:i32,cam_x:i32,spring_air:bool}
impl Run{
 fn new(seed:u32,map:usize)->Self{let mut g=Self{x:128,h:36,vx:0,vy:0,wall:1,grip:0,flip:false,hold:false,cam:0,peak:0,seed,map,coins:0,last:-1,t:0,spin:0,dead:false,age:0,slide:0,buffer:0,broken:[-1;8],break_at:0,checkpoint:0,continued:0,safe:0,score_flash:0,shown_score:0,last_scored:0,fx:0,fy:0,sub:0,shield:false,pickup:0,banked_score:0,fps:0,coin_flash:0,jump_fx:0,sfx:0,checkpoint_score:0,checkpoint_h:0,checkpoint_side:1,cam_x:0,spring_air:false};let p=g.pole(0);g.wall=g.side(0);g.x=p.x+g.wall*(WALL_HALF+BODY_HALF);g}
 fn side(&self,i:i32)->i32{if (i as u32^self.seed)&1==0{1}else{-1}}
 // A continuous, seeded route winds sideways over many screens.
 fn path_center(&self,i:i32)->i32{
 let i=i.max(0);let segment=i/48;let f=i%48;
 let a=if segment==0{0}else{(mix(self.seed^((segment as u32).wrapping_mul(0x9e3779b9)))%561)as i32-280};
 let b=(mix(self.seed^(((segment+1)as u32).wrapping_mul(0x9e3779b9)))%561)as i32-280;
 233+a+(b-a)*f/48
 }
 fn update_camera_x(&mut self){
 let x=self.x-self.cam_x;let delta=if x<VIEW_L{x-VIEW_L}else if x>VIEW_R{x-VIEW_R}else{0};
 if delta!=0{self.cam_x+=if delta>0{(delta+2)/3}else{(delta-2)/3};}
 }
 fn pole(&self,i:i32)->Pole{
 let q=mix(self.seed^(i as u32).wrapping_mul(973733)^(self.map as u32).wrapping_mul(7919));
 let gap=[158,164,150,162,148,154,160,150,156,154,152][self.map]+((q>>20)%17)as i32-8;
 let center=self.path_center(i)+((q>>9)%17)as i32-8;
 let x=center-self.side(i)*gap/2;
 let lo=if i==0{-65+(q%23)as i32}else{i*SPACING-65+(q%17)as i32};
 let hi=if i==0{115+((q>>16)%18)as i32}else{lo+if q%4==0{175+((q>>16)%30)as i32}else{137+((q>>16)%27)as i32}};
 // Introduce each hazard at a readable pace; keep checkpoint walls safe.
 // Specials are isolated: each has an ordinary landing wall immediately before and after it.
 let kind=if i<3||i%3!=(self.seed%3)as i32{NORMAL}else if i<9{match q%6{0=>SPRING,1=>SPIKES,2=>MOVING,_=>NORMAL}}else if i<24{match (q>>4)%12{0=>NORMAL,1|2=>SPIKES,3=>ELECTRIC,4=>SPRING,5=>CRUMBLE,6=>MOVING,7=>SAW,8=>ROTATING,9=>BALL,10=>BELT,_=>NORMAL}}else{match (q>>4)%12{0|1=>SPIKES,2|3=>ELECTRIC,4=>SPRING,5=>CRUMBLE,6=>MOVING,7=>SAW,8|9=>ROTATING,10=>BALL,_=>BELT}};
 let x=x+if kind==MOVING{let p=(self.t as i32+i*13).rem_euclid(72);(if p<36{p}else{72-p})-18}else{0};
 let hi=if i>=12&&kind==NORMAL&&q%3==0{hi-((i/12).min(3)*8)}else{hi};
 Pole{x,lo,hi,kind}
 }
 fn gone(&self,i:i32)->bool{self.broken.contains(&i)}
 fn break_wall(&mut self,i:i32){self.broken[self.break_at]=i;self.break_at=(self.break_at+1)%8;}
 fn launch(&mut self,dir:i32,boost:bool){self.spring_air=boost;self.vx=dir*if boost{2150}else{2050};self.vy=if boost{3000}else{2800};self.sfx=if boost{3}else{1};self.fx=0;self.fy=0;self.wall=0;self.flip=true;self.age=0;self.spin=0;self.slide=0;self.buffer=0;self.jump_fx=10;}
 fn spring_launch(&mut self,i:i32){let p=self.pole(i);let next=self.pole(i+1);let dir=self.side(i);self.x=p.x+dir*(WALL_HALF+BODY_HALF);self.launch(dir,true);self.h=self.h.clamp(p.lo+8,p.hi-8);let tx=next.x+self.side(i+1)*(WALL_HALF+BODY_HALF);let distance=(tx-self.x).abs();let ticks=((distance*256+2149)/2150).max(1);let target=self.h.clamp(next.lo+16,next.hi-16);let rise=target-self.h;self.vy=((rise*256+GRAVITY*ticks*(ticks-1)/2)/ticks).clamp(-1000,4800);self.grip=i;self.safe=self.safe.max(12);}
 fn jump(&mut self){self.hold=true;if self.wall!=0{self.launch(self.wall,false)}else if self.flip&&self.age>=4{let d=if self.vx>=0{-1}else{1};self.spring_air=false;self.vx=d*1850;self.vy=1150;self.sfx=2;self.fx=0;self.fy=0;self.flip=false;self.age=0;self.spin=1;self.buffer=0;self.jump_fx=10;}else{self.buffer=6;}}
 fn release(&mut self){self.hold=false;if !self.spring_air&&self.vy>2480&&self.age<6&&self.spin==0{self.vy=2480}}
 fn coin(&self,row:i32)->i32{self.path_center(row)-58+(mix(self.seed^(row as u32).wrapping_mul(137))%117)as i32}
 fn live_electric(&self,i:i32)->bool{(self.t.wrapping_add((i as u32).wrapping_mul(7)))%112<if i<24{48}else{58}}
 fn electric_warn(&self,i:i32)->bool{(self.t.wrapping_add((i as u32).wrapping_mul(7)))%112>=96}
 fn rot_side(&self,i:i32)->i32{if (self.t.wrapping_add((i as u32).wrapping_mul(11)))/48%2==0{1}else{-1}}
 fn ball(&self,p:&Pole,i:i32)->(i32,i32){let q=(self.t/3+(i as u32).wrapping_mul(3))as usize%16;let dx=[0,12,23,30,33,30,23,12,0,-12,-23,-30,-33,-30,-23,-12][q];let dy=[33,30,23,12,0,-12,-23,-30,-33,-30,-23,-12,0,12,23,30][q];(p.x+self.side(i)*43+dx,p.lo+(p.hi-p.lo)/2+dy)}
 fn saw(&self,p:&Pole,i:i32)->(i32,i32){let q=(self.t as i32*3+i*31).rem_euclid(144);let f=if q<72{q}else{144-q};(p.x+self.side(i)*24,p.lo+24+f*(p.hi-p.lo-48)/72)}
 fn hurt(&self,p:&Pole,i:i32)->bool{
 if self.safe>0{return false}
 let dx=(self.x-p.x).abs();
 (p.kind==SPIKES&&dx<35&&self.h>p.hi-42&&self.h<p.hi+16)||
 (p.kind==ELECTRIC&&self.live_electric(i)&&dx<29&&self.h>p.lo&&self.h<p.hi)||
 (p.kind==SAW&&{let(x,y)=self.saw(p,i);let dx=self.x-x;let dy=self.h-y;dx.abs()<27&&dy.abs()<27&&dx*dx+dy*dy<27*27})||
 (p.kind==ROTATING&&dx<36&&self.h>p.lo+4&&self.h<p.hi-4&&(self.x-p.x).signum()==self.rot_side(i))||
 (p.kind==BALL&&{let(x,y)=self.ball(p,i);let dx=self.x-x;let dy=self.h-y;dx.abs()<29&&dy.abs()<29&&dx*dx+dy*dy<29*29})
 }
 fn take_hit(&mut self){if self.safe>0{return}if self.shield{self.shield=false;self.safe=75;self.sfx=6;}else{self.dead=true;self.sfx=7;}}
 fn revive(&mut self)->bool{if self.checkpoint<=self.continued{return false}let i=self.checkpoint;let p=self.pole(i);let dir=self.checkpoint_side;self.x=p.x+dir*(WALL_HALF+BODY_HALF);self.h=self.checkpoint_h.clamp(p.lo+5,p.hi-5);self.wall=dir;self.grip=i;self.cam=(self.h-96).max(0);self.cam_x=self.x-233;self.vx=0;self.vy=0;self.spin=0;self.flip=false;self.dead=false;self.spring_air=false;self.safe=48;self.fx=0;self.fy=0;self.continued=i;self.buffer=0;self.slide=0;self.hold=false;true}
 fn step(&mut self){if self.dead{return}self.sub+=2;if self.sub>=3{self.sub-=3;self.t=self.t.wrapping_add(1);}self.age=self.age.saturating_add(1);if self.safe>0{self.safe-=1}if self.coin_flash>0{self.coin_flash-=1}if self.jump_fx>0{self.jump_fx-=1}
 if self.spin>0{self.spin+=1;if self.spin>18{self.spin=0}}
 if self.wall!=0{
 let p=self.pole(self.grip);self.x=p.x+self.wall*(WALL_HALF+BODY_HALF);
 if self.grip!=0||self.h>36{self.slide=(self.slide+1).min(120);let rate=if p.kind==BELT{if self.grip%2==0{340}else{-680}}else if self.slide<12{0}else{-(48+self.slide.min(75)+((self.grip/12).min(5)*12))};self.fy+=rate;self.h+=self.fy/256;self.fy%=256;}
 if self.h<p.lo-12||self.h>p.hi+10||self.gone(self.grip){self.vx=self.wall*683;self.vy=-512;self.fx=0;self.fy=0;self.wall=0;self.flip=true;self.age=0;}
 else if p.kind==CRUMBLE&&self.slide>=16{self.break_wall(self.grip);self.wall=0;self.vx=0;self.vy=-683;self.fx=0;self.fy=0;self.flip=true;self.age=0;}
 }else{
 let ox=self.x;let oh=self.h;self.fx+=self.vx;self.fy+=self.vy;self.x+=self.fx/256;self.h+=self.fy/256;self.fx%=256;self.fy%=256;
 self.vy=(self.vy-GRAVITY).max(-3500);let dx=self.x-ox;
 let row=self.h.max(0)/SPACING;
 let mut hit=-1;let mut edge=0;let mut hit_h=0;let mut dist=i32::MAX;
 if dx!=0{let right=dx>0;for i in (row-2).max(0)..=row+3{
 if self.gone(i){continue}let p=self.pole(i);let ex=p.x+if right{-(WALL_HALF+BODY_HALF)}else{WALL_HALF+BODY_HALF};
 let delta=ex-ox;
 if (right&&delta>=0&&ex<=self.x)||(!right&&delta<=0&&ex>=self.x){
 let cross=oh+(self.h-oh)*delta/dx;
 if cross>=p.lo-4&&cross<=p.hi+4&&delta.abs()<dist{dist=delta.abs();hit=i;edge=ex;hit_h=cross;}
 }}}
 if hit>=0{let p=self.pole(hit);self.x=edge;self.h=hit_h;self.fx=0;self.fy=0;let dir=if self.vx>0{-1}else{1};if self.hurt(&p,hit){self.take_hit();}if !self.dead{if hit>self.last_scored{self.last_scored=hit;self.shown_score=self.shown_score.saturating_add(1);self.score_flash=18;}if p.kind==SPRING{self.spring_launch(hit);}else{self.spring_air=false;self.wall=dir;self.grip=hit;self.vx=0;self.vy=0;self.flip=false;self.spin=0;self.slide=0;self.age=0;
 self.sfx=4;if self.shown_score/10>self.checkpoint_score/10&&p.kind==NORMAL{self.checkpoint=hit;self.checkpoint_score=self.shown_score;self.checkpoint_h=self.h;self.checkpoint_side=dir;self.sfx=8;}
 if self.buffer>0{self.launch(dir,false);}
 }}}
 }
 let row=self.h.max(0)/SPACING;for i in (row-1).max(0)..=row+2{if !self.gone(i)&&self.hurt(&self.pole(i),i){self.take_hit();}}
 if self.buffer>0{if self.flip&&self.age>=4&&self.wall==0&&self.hold{self.jump();}else{self.buffer-=1;}}
 self.peak=self.peak.max(self.h);if self.score_flash>0{self.score_flash-=1;}let target=(self.h-90).max(0);if target>self.cam{self.cam+=(target-self.cam+5)/6}
 if row>0&&row>self.last&&(self.h-row*SPACING-45).abs()<19&&(self.x-self.coin(row)).abs()<20{self.coins=self.coins.saturating_add(1);self.last=row;self.coin_flash=20;self.sfx=5;}
 if row>=15&&row%15==0&&row>self.pickup&&(self.h-row*SPACING-76).abs()<24&&(self.x-self.path_center(row)).abs()<24{self.shield=true;self.pickup=row;self.coin_flash=20;self.sfx=6;}
 // The screen is only a viewport, never a physical boundary.
 self.update_camera_x();
 if self.h<self.cam-155||self.h< -65{self.dead=true;self.sfx=7;}
 }
 fn score(&self)->u32{self.shown_score}
}
fn rgb(r:u32,g:u32,b:u32)->u16{(((r>>3)<<11)|((g>>2)<<5)|(b>>3))as u16}
fn blend(a:u16,b:u16,t:u32)->u16{let f=|x:u32,y:u32|((x*(32-t)+y*t)/32)as u16;(f((a>>11)as u32,(b>>11)as u32)<<11)|(f(((a>>5)&63)as u32,((b>>5)&63)as u32)<<5)|f((a&31)as u32,(b&31)as u32)}
fn disc(a:&Api,x:i32,y:i32,r:i32,c:u16){for j in (-r..=r).step_by(4){let mut w=r;while w*w+j*j>r*r{w-=1;}rect(a,x-w,y+j,(2*w+1)as u16,4,c)}}
fn cloud(a:&Api,x:i32,y:i32,c:u16,shade:u16){rect(a,x-33,y,82,13,shade);disc(a,x-20,y-1,14,c);disc(a,x,y-9,22,c);disc(a,x+21,y-4,16,c);rect(a,x-25,y,78,8,c);rect(a,x+35,y+8,33,3,c)}
fn palette(map:usize)->(u16,u16,u16,u16,u16){match map{
0=>(0xfc80,0xffe5,0x7d8c,0x1d04,0x5e46),
1=>(0xeaa5,0xff33,0xd4a7,0xaa65,0xf668),
2=>(0x65bf,0xcfff,0x6d9c,0x34b7,0x65fe),
3=>(0x9105,0xf508,0xa326,0x61c5,0xbae5),
4=>(0x0848,0x4134,0x39d5,0x21ad,0x6b5b),
5=>(0x04df,0x0213,0x359b,0x080b,0x16db),
6=>(0x92f0,0xfdb5,0x9bd3,0x422c,0x6350),
7=>(0x10a9,0x6a36,0x4a91,0x29aa,0x6bb1),
8=>(0xfbd7,0xff3b,0xdb16,0xb2af,0xf536),
10=>(0xeaf0,0xfddc,0xae7e,0x3c19,0x769f),_=>(0x080a,0xd2b4,0x3918,0x0805,0x067f)}}
// Parallax scenery is anchored in world space. Each biome has distinct silhouettes.
fn backdrop(a:&Api,s:&Save,g:&Run){let cam=g.cam;let seed=g.seed;let cx=g.cam_x;
 let(top,bottom,far,dark,light)=palette(s.map);
 for i in 0..12{rect(a,0,i*39,466,39,blend(top,bottom,(i*32/12)as u32));}
 // Distant sky elements and silhouettes.
 for i in 0..5{let q=mix(seed^(i as u32*691+123));let x=((q%546)as i32-cx/8).rem_euclid(546)-40;let y=(i*109+cam/8).rem_euclid(545)-36;
 match s.map{
 4|9=>{rect(a,x,y,4,4,W);rect(a,x+35,y+23,3,3,far);if i==0{disc(a,x,y,25,far);rect(a,x-28,y+4,56,4,light);}},
 5=>{for k in 0..3{let xx=x+k*11;let yy=y+k*13;rect(a,xx,yy,6,2,light);rect(a,xx-2,yy+2,2,5,light);}},
 _=>{cloud(a,x,y,blend(bottom,W,20),blend(bottom,far,11));}
 }}
 for i in 0..6{let q=mix(seed.rotate_left(13)^((i as u32+1)*973));let y=(i*94+cam/3).rem_euclid(564)-45;let x=((if i%2==0{(q%90)as i32}else{355+(q%80)as i32})-cx/3+60).rem_euclid(586)-60;
 match s.map{
 0|8=>{rect(a,x-5,y,12,118,far);rect(a,x+4,y+12,3,100,blend(far,dark,14));disc(a,x,y,33,far);disc(a,x-20,y+12,22,far);disc(a,x+20,y+12,22,far);rect(a,x-17,y-7,24,5,blend(far,light,12));},
 1|2|3|7=>{for k in 0..6{let w=90-k*12;rect(a,x-w/2,y+60-k*10,w as u16,11,far);if k==4||k==5{rect(a,x-w/2,y+60-k*10,w as u16,4,blend(far,light,18));}}if s.map==1{rect(a,x+30,y+44,9,45,dark);rect(a,x+19,y+55,12,7,dark);}},
 6|9=>{let w=38+(q%24)as u16;rect(a,x-20,y,w,124,far);rect(a,x-20,y, w,4,light);for k in 0..4{rect(a,x-12,y+12+k*24,6,8,blend(far,light,20));rect(a,x+6,y+12+k*24,6,8,blend(far,light,10));}},
 _=>{disc(a,x,y,20,far);rect(a,x-15,y+18,30,6,blend(far,light,10));}
 }}
 // The near layer uses continuous world rows, not a repeated screen-sized picture.
 let base=(cam+466).div_euclid(28);
 for j in 0..19{let row=base-j;let y=466+cam-row*28-28;let q=mix(seed^row as u32);
 let wave=((row+(seed%17)as i32).rem_euclid(22)-11).abs();let center=g.path_center(((row*28-136).max(0))/SPACING)+(wave-5)*10-cx;let half=65+(mix(seed^row.div_euclid(4)as u32)%30)as i32;
 rect(a,center-half,y,(half*2)as u16,28,dark);
 let shade=blend(dark,light,11);
 for k in 0..2{let x=center-half+9+(q.rotate_left(k*11)%((half*2-19)as u32))as i32;let yy=y+5+k as i32*12;
 match s.map{
 0|8=>{rect(a,x,yy,12,5,shade);rect(a,x+4,yy-4,6,5,shade);rect(a,x+5,yy+2,3,2,light);},
 1|2|3|7=>{rect(a,x,yy,14,3,shade);rect(a,x+9,yy+3,3,6,shade);},
 4|9=>{rect(a,x,yy,14,2,shade);rect(a,x+10,yy,2,7,light);},
 5=>{rect(a,x,yy,3,9,shade);rect(a,x-3,yy,9,3,light);},
 _=>{rect(a,x,yy,9,5,shade);}
 }}
 if s.map==0||s.map==8{for side in [-1,1]{let x=center+side*half;let r=10+(q%7)as i32;disc(a,x,y+12,r,dark);rect(a,x-5,y+8,8,3,shade);if row%7==0{rect(a,x-2,y+2,5,5,if s.map==8{0xfbb8}else{0xfd60});}}}
 else{rect(a,center-half,y,4,28,shade);rect(a,center+half-4,y,4,28,shade);}
 if row%5==0{let side=if q&1==0{-1}else{1};let x=center+side*(half+12);
 match s.map{
 3=>{for k in 0..7{let w=39-k*5;let yy=y-k*7;let xx=x+side*k*4;rect(a,xx-w/2,yy,w as u16,8,0x7803);rect(a,xx-w/2,yy,w as u16,3,0xe205);}},
 5=>{for k in 0..6{let yy=y-k*8;rect(a,x-3,yy,6,10,0x37bc);let xx=x+if k%2==0{10}else{-10};rect(a,xx-4,yy,9,4,0x7eff);rect(a,xx-3,yy-7,4,9,0x37bc);}},
 9=>{for k in 0..5{let w=20-k*3;rect(a,x-w,y+k*4,3,4,0x07ff);rect(a,x+w,y+k*4,3,4,0xf81f);rect(a,x-w,y+40-k*4,3,4,0x07ff);rect(a,x+w,y+40-k*4,3,4,0xf81f);}},
 10=>{for k in 0..3{let xx=x+(k-1)*14;disc(a,xx,y-18-k*4,9,[0xf9a6,0x7fe0,0x67ff][k as usize]);rect(a,xx,y-7-k*4,2,22,0x9c92);}},
 _=>{}
 }}
 }
}
const NUM:[u16;10]=[0b111101101101111,0b010110010010111,0b111001111100111,0b111001111001111,0b101101111001001,0b111100111001111,0b111100111101111,0b111001001001001,0b111101111101111,0b111101111001111];
fn big_score(a:&Api,score:u32){let mut n=score;let mut d=[0usize;8];let mut len=0;loop{d[len]=(n%10)as usize;len+=1;n/=10;if n==0||len==8{break}}let x=233-len as i32*13;for i in 0..len{let bits=NUM[d[len-1-i]];for yy in 0..5{for xx in 0..3{if bits&(1<<(14-yy*3-xx))!=0{rect(a,x+i as i32*26+xx*7-2,31+yy*7-2,11,11,0x1082);}}}for yy in 0..5{for xx in 0..3{if bits&(1<<(14-yy*3-xx))!=0{rect(a,x+i as i32*26+xx*7,31+yy*7,7,7,W);}}}}}
fn pole_draw(a:&Api,g:&Run,p:&Pole,i:i32){if g.gone(i){return}let px=p.x-g.cam_x;if px< -100||px>566{return}let y=330-(p.hi-g.cam);let h=(p.hi-p.lo)as u16;if y>466||y+(h as i32)<0{return}
 let c=match p.kind{SPRING=>0x995f,CRUMBLE=>0x9c92,ELECTRIC=>0x06fc,MOVING=>0x7db9,SAW=>0x9d75,ROTATING=>0xa554,BALL=>0x8c71,BELT=>0x5350,_=>[0xe185,0xdb46,0x9e7f,0xa245,0x7b7d,0x3d18,0xc34a,0x8c4e,0xc52f,0x725b,0xd9db][g.map]};
 let bright=blend(c,W,12);let dark=blend(c,0x18a3,18);
 rect(a,px-9,y,18,h,0x3183);rect(a,px-6,y+3,12,h-6,c);rect(a,px-6,y+4,3,h-8,bright);rect(a,px-9,y,18,4,bright);rect(a,px-9,y+h as i32-4,18,4,dark);rect(a,px+4,y+4,2,h-8,dark);
 for k in 0..h/13{let yy=y+5+k as i32*13;rect(a,px-6,yy,12,2,dark);
 if p.kind==NORMAL{let bx=px+if k%2==0{-1}else{3};rect(a,bx,yy+2,2,9,dark);rect(a,px-6,yy+2,8,3,bright);rect(a,px-5,yy+6,5,3,blend(c,dark,7));if g.map==0||g.map==8{rect(a,px-7,yy+1,7,3,0x45c5);}else if g.map==2{rect(a,px-6,yy+2,10,2,W);}else if g.map==9{rect(a,px-5,yy+2,10,2,0x07ff);}}
 if p.kind==BELT{let f=((g.t/2+k as u32)%3)as i32;rect(a,px-4,yy+3+f,8,2,bright);rect(a,px-2,yy+1+f,4,2,W);}
if p.kind==SPRING{rect(a,px-4,yy-6,8,3,W);rect(a,px-2,yy-9,4,3,W)}if p.kind==CRUMBLE{rect(a,px-3,yy-12,2,12,dark);rect(a,px+2,yy,2,9,dark);}}
 if p.kind==SPIKES{for j in 0..3{for k in 0..6{let w=12-k*2;rect(a,px+9,y+4+j*13+k*2,w as u16,2,0xe71c);rect(a,px-9-w,y+4+j*13+k*2,w as u16,2,0xe71c);}}}
 if p.kind==ROTATING{
 let side=g.rot_side(i);let edge=px+side*9;
 for k in 0..h/17{let yy=y+5+k as i32*17;for j in 0..5{let w=12-2*j;let x=if side>0{edge}else{edge-w};rect(a,x,yy+j*2,w as u16,2,0xdedb);}}
 for k in 0..h/28{let yy=y+8+k as i32*28;disc(a,px,yy,4,0x3186);rect(a,px-2,yy-2,4,4,W);}
 }
 if p.kind==BALL{let(bx,bh)=g.ball(p,i);let bx=bx-g.cam_x;let by=330-(bh-g.cam);let ay=y+h as i32/2;for k in 0..12{let xx=px+(bx-px)*k/12;let yy=ay+(by-ay)*k/12;rect(a,xx-2,yy-2,4,4,0x8410);}
 disc(a,bx,by,13,0x2104);disc(a,bx,by,10,0x632c);disc(a,bx-3,by-4,5,0x9cf3);rect(a,bx-4,by-7,6,3,0xd6ba);rect(a,bx+2,by+4,5,4,0x3186);
 let dx=[0,9,13,9,0,-9,-13,-9];let dy=[-13,-9,0,9,13,9,0,-9];
 for k in 0..8{let j=(k+(g.t/4)as usize)%8;let xx=bx+dx[j];let yy=by+dy[j];rect(a,xx-3,yy-3,6,6,0xc638);rect(a,xx+dx[j]/3-1,yy+dy[j]/3-1,3,3,W);}
 }
 if p.kind==ELECTRIC&&g.electric_warn(i){rect(a,px-6,y+4,12,7,0xffe0);rect(a,px-6,y+h as i32-11,12,7,0xffe0);}
 if p.kind==ELECTRIC&&g.live_electric(i){for j in 0..h/10{let yy=y+j as i32*10;let n=((g.t+j as u32*3)%3)as i32;rect(a,px-15+n*2,yy,5,6,0xffe0);rect(a,px+11-n*2,yy+2,5,6,W);}}
 if p.kind==SAW{let(x,h)=g.saw(p,i);let x=x-g.cam_x;let yy=330-(h-g.cam);disc(a,x,yy,13,0xd69a);disc(a,x,yy,6,0x3186);for j in 0..8{let dx=[0,10,14,10,0,-10,-14,-10][(j+(g.t/3)as usize)%8];let dy=[-14,-10,0,10,14,10,0,-10][(j+(g.t/3)as usize)%8];rect(a,x+dx-3,yy+dy-3,6,6,W);}}
 if i>0&&g.checkpoint==i{let c=GOLD;rect(a,px-3,y-20,3,20,W);rect(a,px,y-20,17,11,c);rect(a,px+13,y-16,7,4,c);}
}
fn sprite_index(base:usize,i:usize)->u8{let bit=i*5;let p=base+64+bit/8;let sh=bit%8;let v=SKIN_PIXELS[p]as u16|if sh>3{(SKIN_PIXELS[p+1]as u16)<<8}else{0};((v>>sh)&31)as u8}
fn sprite_color(base:usize,index:u8)->u16{let i=base+index as usize*2;u16::from_le_bytes([SKIN_PIXELS[i],SKIN_PIXELS[i+1]])}
fn actor(a:&Api,x:i32,y:i32,s:usize,d:i32,t:u32,spin:i32,wall:i32){
 let base=s.min(SKIN_COUNT-1)*704;
 let cs=[256,222,128,0,-128,-222,-256,-222,-128,0,128,222];let sn=[0,128,222,256,222,128,0,-128,-222,-256,-222,-128];
 let q=if spin==0{0}else{(((spin-1)*2/3)as usize).min(11)};
 let y=y+if wall!=0{0}else{(t%4==0)as i32};
 // Original image samples: transparent index zero, palette stored in RGB565.
 if q==0{
 for j in 0..32{let mut i=0usize;while i<32{let v=sprite_index(base,j*32+i);if v==0{i+=1;continue}let mut end=i+1;while end<32&&sprite_index(base,j*32+end)==v{end+=1}
 let (l,r)=if d>=0{(i,end)}else{(32-end,32-i)};
 let x0=x-24+(l as i32*3)/2;let x1=x-24+(r as i32*3)/2;let y0=y-24+(j as i32*3)/2;let y1=y-24+((j as i32+1)*3)/2;
 rect(a,x0,y0,(x1-x0)as u16,(y1-y0)as u16,sprite_color(base,v));i=end;}}
 }else{
 for j in 0..32{for i in 0..32{let v=sprite_index(base,j*32+i);if v==0{continue}let u=(i as i32*3/2-24)*d;let z=j as i32*3/2-24;
 let xx=(u*cs[q]-z*sn[q])/256;let yy=(u*sn[q]+z*cs[q])/256;
 rect(a,x+xx,y+yy,2,2,sprite_color(base,v));}}
 }
}
fn draw(a:&Api,s:&Save,g:&Run){begin_frame();backdrop(a,s,g);
 let lo=(g.cam-210).max(0)/SPACING;let hi=(g.cam+390)/SPACING+1;
 for i in lo..=hi{let p=g.pole(i);pole_draw(a,g,&p,i);if i>=15&&i%15==0&&i>g.pickup{let y=330-(i*SPACING+76-g.cam);let x=g.path_center(i)-g.cam_x;rect(a,x-10,y-12,20,22,0x18c7);rect(a,x-7,y-9,14,15,0x07ff);rect(a,x-3,y-5,6,7,W);rect(a,x-3,y+6,6,4,0x07ff);}if i>0&&i>g.last{let yy=330-(i*SPACING+45-g.cam);let x=g.coin(i)-g.cam_x;let ww=if g.t%16<8{10}else{5};rect(a,x-ww/2-2,yy-9,(ww+4)as u16,18,0x8203);rect(a,x-ww/2,yy-7,ww as u16,14,GOLD);rect(a,x-ww/2+1,yy-5,2,9,0xfffe);}}
 if s.flags&1!=0&&g.wall==0{for j in 1..4{let xx=g.x-g.cam_x-g.vx*j/170;let yy=330-(g.h-g.cam)+g.vy*j/170;rect(a,xx-3,yy-2,(9-j*2)as u16,4,0xffde);}}
 if g.safe==0||g.t%4<2{actor(a,g.x-g.cam_x,330-(g.h-g.cam),s.skin,if g.wall!=0{g.wall}else if g.vx>=0{1}else{-1},g.t,g.spin,g.wall);}
 if g.shield{let y=330-(g.h-g.cam);for j in 0..8{let dx=[0,20,28,20,0,-20,-28,-20][j];let dy=[-28,-20,0,20,28,20,0,-20][j];rect(a,g.x-g.cam_x+dx-2,y+dy-2,5,5,0x07ff);}}
 if s.flags&1!=0&&g.jump_fx>0{let y=330-(g.h-g.cam);let dir=if g.vx>=0{1}else{-1};for j in 0..3{rect(a,g.x-g.cam_x-dir*(24+j*8),y+5+j*4,5,4,0xffdf);}}
 if g.checkpoint>0{let yy=330-(g.checkpoint_h-g.cam);if yy>118&&yy<390{for x in (60..406).step_by(12){rect(a,x,yy,6,2,GOLD);}let mut l=Line::new();let _=write!(l,"{}",g.checkpoint_score/10*10);pixtext(a,104,yy-17,l.s(),2,GOLD);}}
 big_score(a,g.score());if g.score_flash>0{rect(a,210,72,46,3,GOLD);}
 // Coins are part of the same composed frame, including the glyphs.
 rect(a,87,78,97,26,0x18c7);rect(a,90,81,91,20,if g.coin_flash>0{0x8260}else{0x3186});rect(a,94,84,12,14,GOLD);rect(a,97,86,3,9,W);
 let mut n=g.coins.min(999999);let mut ds=[0usize;6];let mut len=0;loop{ds[len]=(n%10)as usize;len+=1;n/=10;if n==0||len==6{break}}
 for i in 0..len{let bits=NUM[ds[len-1-i]];for yy in 0..5{for xx in 0..3{if bits&(1<<(14-yy*3-xx))!=0{rect(a,112+i as i32*11+xx*3,83+yy*3,3,3,W);}}}}
 // Pause and all indicators are composited: no text erased between frame updates.
 rect(a,326,78,36,30,0x18c7);rect(a,334,85,6,16,W);rect(a,347,85,6,16,W);
 if g.checkpoint>g.continued{rect(a,223,83,20,20,0x18c7);rect(a,228,86,3,14,W);rect(a,231,86,9,8,GOLD);}
 if g.score()==0&&g.wall!=0&&g.grip==0{rect(a,158,382,150,25,0x18c7);pixtext(a,233,388,"TAP TO JUMP",3,W);}
 if s.flags&2!=0{rect(a,187,113,92,20,0x18c7);let mut l=Line::new();let _=write!(l,"{} FPS",g.fps);pixtext(a,233,117,l.s(),2,W);}
 present_frame(a);a.show();
}
fn glyph(c:u8)->[u8;7]{match c{
 b'A'=>[14,17,17,31,17,17,17],b'C'=>[14,17,16,16,16,17,14],b'E'=>[31,16,16,30,16,16,31],b'F'=>[31,16,16,30,16,16,16],b'I'=>[31,4,4,4,4,4,31],b'J'=>[7,2,2,2,18,18,12],b'K'=>[17,18,20,24,20,18,17],b'L'=>[16,16,16,16,16,16,31],b'M'=>[17,27,21,21,17,17,17],b'O'=>[14,17,17,17,17,17,14],b'P'=>[30,17,17,30,16,16,16],b'R'=>[30,17,17,30,20,18,17],b'S'=>[15,16,16,14,1,1,30],b'T'=>[31,4,4,4,4,4,4],b'U'=>[17,17,17,17,17,17,14],b'W'=>[17,17,17,21,21,27,17],b'0'=>[14,17,19,21,25,17,14],b'1'=>[4,12,4,4,4,4,14],b'2'=>[14,17,1,2,4,8,31],b'3'=>[30,1,1,14,1,1,30],b'4'=>[2,6,10,18,31,2,2],b'5'=>[31,16,16,30,1,1,30],b'6'=>[14,16,16,30,17,17,14],b'7'=>[31,1,2,4,8,8,8],b'8'=>[14,17,17,14,17,17,14],b'9'=>[14,17,17,15,1,1,14],_=>[0;7]}}
fn pixtext(a:&Api,cx:i32,y:i32,label:&str,k:i32,color:u16){let x=cx-(label.len()as i32*6-1)*k/2;for(i,c)in label.bytes().enumerate(){for(j,row)in glyph(c).iter().enumerate(){for b in 0..5{if row&(1<<(4-b))!=0{rect(a,x+(i as i32*6+b)*k,y+j as i32*k,k as u16,k as u16,color);}}}}}
fn title_logo(a:&Api){pixtext(a,233,49,"WALL",6,0x18c7);pixtext(a,233,45,"WALL",6,0xffc0);pixtext(a,233,100,"KICKERS",5,0x18c7);pixtext(a,233,96,"KICKERS",5,W);}
fn mini_map(a:&Api,x:i32,y:i32,map:usize){let(top,bottom,far,dark,light)=palette(map);for j in 0..8{rect(a,x,y+j*10,138,10,blend(top,bottom,(j*4)as u32));}for j in 0..4{let xx=x+8+j*35;rect(a,xx,y+22+j%2*8,27,51,far);rect(a,xx+4,y+16+j%2*8,19,12,far);}rect(a,x+53,y+9,39,71,dark);rect(a,x+17,y+36,8,44,light);rect(a,x+109,y+12,8,45,light);}
fn menu(a:&Api,s:&Save){checker(a);title_logo(a);
 card(a,170,149,126,55,true);actor(a,199,175,s.skin,1,0,0,0);let mut l=Line::new();let _=write!(l,"{}",s.best);a.text(230,162,"BEST",W);a.text(230,181,l.s(),0xffe0);
 btn(a,221,"ИГРАТЬ",GOLD);btn(a,270,"ПЕРСОНАЖИ",0x9e7f);btn(a,319,"ЛОКАЦИИ",0x7ef0);
 card(a,146,369,78,35,false);card(a,242,369,78,35,false);a.text(154,379,"СТАТ.",W);a.text(249,379,"НАСТР.",W);a.show();}
fn shop(a:&Api,s:&Save,skin:bool,i:usize){checker(a);menu_title(a,55,if skin{"ПЕРСОНАЖИ"}else{"ЛОКАЦИИ"});number(a,80,"Монеты",s.cash);
 if skin{card(a,196,129,74,80,true);card(a,120,142,56,56,false);card(a,290,142,56,56,false);actor(a,233,170,i,1,0,0,0);actor(a,148,170,(i+SKIN_COUNT-1)%SKIN_COUNT,1,0,0,0);actor(a,318,170,(i+1)%SKIN_COUNT,1,0,0,0);txt(a,214,SKIN_NAMES[i],W);}else{card(a,164,127,138,80,true);mini_map(a,164,127,i);txt(a,214,MAPS[i].0,W);}
 let mut b=Line::new();let _=write!(b,"<  {} / {}  >",i+1,if skin{SKIN_COUNT}else{MAP_COUNT});txt(a,249,b.s(),W);
 let unlocked=if skin{true}else{s.maps&(1<<i)!=0};let selected=if skin{s.skin==i}else{s.map==i};
 if selected{btn(a,287,"ВЫБРАН",0x7ef0)}else if unlocked{btn(a,287,"ВЫБРАТЬ",GOLD)}else{let mut l=Line::new();let _=write!(l,"КУПИТЬ {}",if skin{5+i*3}else{10+i*5});btn(a,287,l.s(),GOLD)}
 btn(a,338,"НАЗАД",0xbdf7);a.show()}
fn end(a:&Api,s:&Save,g:&Run){checker(a);menu_title(a,66,"ИГРА ОКОНЧЕНА");card(a,132,103,202,111,true);pixtext(a,233,119,"SCORE",3,W);let mut l=Line::new();let _=write!(l,"{}",g.score());pixtext(a,233,146,l.s(),6,GOLD);number(a,194,"Рекорд",s.best);number(a,217,"Монеты",g.coins);btn(a,249,"ЕЩЁ РАЗ",GOLD);if g.checkpoint>g.continued{btn(a,298,"ЧЕКПОИНТ",0x7ef0);}btn(a,347,"МЕНЮ",0xbdf7);a.show()}
fn paused(a:&Api,s:&Save,g:&Run){checker(a);menu_title(a,80,"ПАУЗА");number(a,124,"Очки",g.score());number(a,150,"Монеты",g.coins);actor(a,233,191,s.skin,1,0,0,0);btn(a,224,"ПРОДОЛЖИТЬ",GOLD);btn(a,272,"ЗАНОВО",0x9e7f);btn(a,320,"В МЕНЮ",0xbdf7);a.show();}
fn stats(a:&Api,s:&Save){checker(a);menu_title(a,64,"СТАТИСТИКА");number(a,110,"Рекорд",s.best);number(a,148,"Забеги",s.runs);number(a,186,"Всего очков",s.total);number(a,224,"Собрано монет",s.earned);number(a,262,"Монеты",s.cash);btn(a,330,"НАЗАД",0xbdf7);a.show();}
fn settings(a:&Api,s:&Save){checker(a);menu_title(a,64,"НАСТРОЙКИ");btn(a,120,if s.flags&1!=0{"ЭФФЕКТЫ: ВКЛ"}else{"ЭФФЕКТЫ: ВЫКЛ"},0x9e7f);btn(a,175,if s.flags&2!=0{"FPS: ВИДНО"}else{"FPS: СКРЫТО"},0x9e7f);btn(a,230,if s.flags&4!=0{"РЕЖИМ: 30 FPS"}else{"РЕЖИМ: 60 FPS"},0x7ef0);btn(a,280,if s.flags&8!=0{"ЗВУК: ВКЛ"}else{"ЗВУК: ВЫКЛ"},0x9e7f);btn(a,330,"НАЗАД",0xbdf7);a.show();}
fn fresh_run(a:&Api,s:&mut Save)->Run{s.skins=s.skins.wrapping_add(2);s.runs=s.runs.saturating_add(1);s.save(a);Run::new(mix(a.now()^s.skins.wrapping_mul(0x9e3779b9)),s.map)}
static mut PCM:[u8;1280]=[0;1280];
fn sound(a:&Api,id:u8){if id==0{return}let (start,end,n)=match id{1=>(320,640,400),2=>(660,340,360),3=>(240,1050,640),4=>(160,85,180),5=>(920,1440,480),6=>(450,1300,640),7=>(390,65,640),8=>(540,1080,640),_=>(600,720,200)};
 let mut phase=0u32;let out=core::ptr::addr_of_mut!(PCM).cast::<u8>();
 unsafe{for i in 0..n{let f=start+(end-start)*i/n;phase=phase.wrapping_add((f as u32)*65536/8000);let v=((phase>>8)&255)as i32;let tri=if v<128{v*2-128}else{383-v*2};let sample=(tri*(n-i)*45/n)as i16;let b=sample.to_le_bytes();*out.add(i as usize*2)=b[0];*out.add(i as usize*2+1)=b[1];}
 let _=a.audio_write(core::slice::from_raw_parts(out,n as usize*2));}}
fn main(a:&'static Api)->i32{
 let mut s=Save::load(a);let mut mode=0u8;let mut idx=0usize;let mut g=Run::new(a.now(),s.map);let mut next=a.now();let mut render_at=next;let mut sim_phase=0u32;let mut render_phase=0u32;let mut fps_at=next;let mut frames=0u32;
 let mut last_coins=0u32;
 a.keep_screen_on(true);let mut audio=s.flags&8!=0&&a.audio_open(8)==0;if audio{let _=a.audio_volume(45);}menu(a,&s);
 loop{
 let wait=if mode==1{let now=a.now();(next.wrapping_sub(now)as i32).min(render_at.wrapping_sub(now)as i32).max(0)as u32}else{u32::MAX};
 if let Some(e)=a.event(wait){match e.kind{
 BUTTON=>{if mode==1||mode==5{s.settle(a,&mut g);}s.save(a);let _=a.audio_close();a.keep_screen_on(false);return 0;},
 PAUSE=>{if mode==1{g.release();}loop{match a.event(u32::MAX).map(|v|v.kind){Some(RESUME)=>break,Some(BUTTON)=>{if mode==1||mode==5{s.settle(a,&mut g);}s.save(a);let _=a.audio_close();a.keep_screen_on(false);return 0},_=>{}}}
 next=a.now();render_at=next;fps_at=next;frames=0;invalidate();match mode{0=>menu(a,&s),1=>draw(a,&s,&g),2|3=>shop(a,&s,mode==2,idx),4=>end(a,&s,&g),5=>paused(a,&s,&g),6=>stats(a,&s),_=>settings(a,&s)}},
 CROWN if mode==2||mode==3=>{let n=if mode==2{SKIN_COUNT}else{MAP_COUNT};idx=(idx as i32+e.delta.signum()as i32).rem_euclid(n as i32)as usize;shop(a,&s,mode==2,idx)},
 TOUCH_UP if mode==1=>g.release(),
 TOUCH_DOWN=>{let y=e.y;let x=e.x;if mode!=1&&audio{sound(a,9);}match mode{
 0=>{if (221..261).contains(&y){g=fresh_run(a,&mut s);mode=1;next=a.now();render_at=next;fps_at=next;frames=0;last_coins=0;invalidate();}
 else if (270..310).contains(&y){mode=2;idx=s.skin;shop(a,&s,true,idx);}
 else if (319..359).contains(&y){mode=3;idx=s.map;shop(a,&s,false,idx);}
 else if (366..407).contains(&y){if x<233{mode=6;stats(a,&s);}else{mode=7;settings(a,&s);}}},
 1=>{if (75..111).contains(&y)&&(318..372).contains(&x){g.release();mode=5;paused(a,&s,&g);}else{g.jump();}},
 2|3=>{let is_skin=mode==2;let n=if is_skin{SKIN_COUNT}else{MAP_COUNT};if (235..280).contains(&y)||((130..205).contains(&y)&&(x<190||x>275)){idx=(idx+if x<233{n-1}else{1})%n;}
 else if (287..327).contains(&y){if is_skin{s.skin=idx;s.save(a);}else{let bit=1u32<<idx;let price=(10+idx*5)as u32;let owned=s.maps&bit!=0;if owned||s.cash>=price{if !owned{s.cash-=price;}s.maps|=bit;s.map=idx;s.save(a);}}}
 else if (338..378).contains(&y){mode=0;menu(a,&s);continue}shop(a,&s,is_skin,idx);},
 4=>{if (249..289).contains(&y){g=fresh_run(a,&mut s);next=a.now();render_at=next;fps_at=next;frames=0;last_coins=0;mode=1;invalidate();}
 else if (298..338).contains(&y)&&g.revive(){g.coins=0;last_coins=0;next=a.now();render_at=next;fps_at=next;frames=0;mode=1;invalidate();}
 else if (347..387).contains(&y){mode=0;menu(a,&s);}},
 5=>{if (224..264).contains(&y){mode=1;next=a.now();render_at=next;fps_at=next;frames=0;invalidate();}
 else if (272..312).contains(&y){s.settle(a,&mut g);g=fresh_run(a,&mut s);mode=1;next=a.now();render_at=next;fps_at=next;frames=0;last_coins=0;invalidate();}
 else if (320..360).contains(&y){s.settle(a,&mut g);mode=0;menu(a,&s);}},
 6=>{if (330..370).contains(&y){mode=0;menu(a,&s);}},
 7=>{if (120..160).contains(&y){s.flags^=1;}else if (175..215).contains(&y){s.flags^=2;}else if (230..270).contains(&y){s.flags^=4;}else if (280..320).contains(&y){s.flags^=8;if s.flags&8==0{let _=a.audio_close();audio=false;}else{audio=a.audio_open(8)==0;if audio{let _=a.audio_volume(45);sound(a,9);}}}else if (330..370).contains(&y){mode=0;menu(a,&s);continue;}s.save(a);settings(a,&s);},_=>{}
 }},_=>{}}}
 if mode==1{
 let mut steps=0;while (a.now().wrapping_sub(next)as i32)>=0&&steps<6&&!g.dead{g.step();next=advance_clock(next,&mut sim_phase);steps+=1;}
 if g.sfx!=0{if audio{sound(a,g.sfx);}g.sfx=0;}
 if g.dead{let coins=g.coins;s.settle(a,&mut g);g.coins=coins;mode=4;end(a,&s,&g);}
 else if (a.now().wrapping_sub(render_at)as i32)>=0{
 let now=a.now();let dt=now.wrapping_sub(fps_at);if dt>=1000{g.fps=(frames.saturating_mul(1000)/dt).min(99);fps_at=now;frames=0;}
 if g.coins!=last_coins{last_coins=g.coins;}
 draw(a,&s,&g);frames=frames.saturating_add(1);
 render_at=advance_clock(render_at,&mut render_phase);if s.flags&4!=0{render_at=advance_clock(render_at,&mut render_phase);}
 let now=a.now();if (now.wrapping_sub(render_at)as i32)>=0{render_at=advance_clock(now,&mut render_phase);if s.flags&4!=0{render_at=advance_clock(render_at,&mut render_phase);}}
 }
 if steps==6&&(a.now().wrapping_sub(next)as i32)>=0{next=advance_clock(a.now(),&mut sim_phase);}
 }
 }
}
}
