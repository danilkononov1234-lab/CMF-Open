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
struct Run{x:i32,h:i32,vx:i32,vy:i32,wall:i32,flip:bool,hold:bool,cam:i32,peak:i32,seed:u32,coins:u32,last:i32,t:u32,dead:bool}
impl Run{
 fn new(seed:u32)->Self{Self{x:125,h:0,vx:0,vy:0,wall:1,flip:false,hold:false,cam:0,peak:0,seed,coins:0,last:-1,t:0,dead:false}}
 fn jump(&mut self){self.hold=true;if self.wall!=0{self.vx=self.wall*18;self.vy=21;self.wall=0;self.flip=true;}else if self.flip{self.vx=-self.vx;self.vy=19;self.flip=false;}}
 fn release(&mut self){self.hold=false;if self.vy>12{self.vy=12}}
 fn tile(&self,row:i32,side:i32)->u32{if row<2||row%3==0{return 0}let q=mix(self.seed^(row as u32).wrapping_mul(973733));if (q&1==0)==(side==1){if q%7==0&&row>6{2}else if q%4==0||row>18{1}else{0}}else{0}}
 fn coin(&self,row:i32)->i32{145+(mix(self.seed^(row as u32).wrapping_mul(137))%176)as i32}
 fn step(&mut self){if self.dead{return}self.t=self.t.wrapping_add(1);
  if self.wall==0{self.x+=self.vx;self.h+=self.vy;self.vy-=if self.hold&&self.vy>0{1}else{2};
   let side=if self.x<=125{1}else if self.x>=341{-1}else{0};
   if side!=0{self.x=if side==1{125}else{341};let tile=self.tile(self.h.max(0)/100,side);if tile==1{self.dead=true;}else if tile==2{self.vx=side*12;}else{self.wall=side;self.vx=0;self.vy=0;self.flip=false;}}
  }else if self.h>0{self.h-=2;let tile=self.tile(self.h/100,self.wall);if tile==1{self.dead=true;}else if tile==2{self.vx=self.wall*12;self.wall=0;self.vy=-4;}}
  if self.h>self.peak{self.peak=self.h}self.cam=self.cam.max(self.h-120);
  let row=self.h.max(0)/100;if row>0&&row>self.last&&(self.h-row*100-50).abs()<22&&(self.x-self.coin(row)).abs()<24{self.coins+=1;self.last=row;}
  if self.h<self.cam-90{self.dead=true}if self.h<0&&self.cam==0{self.h=0;if self.wall==0{self.dead=true}}
 }
 fn score(&self)->u32{(self.peak.max(0)/10)as u32}
}
fn backdrop(a:&Api,s:&Save,cam:i32){let(_,bg,mid,edge)=MAPS[s.map];a.rect(0,0,a.width,a.height,bg);
 for i in 0..9{let x=25+i*51;let q=mix((i as u32)*79+s.map as u32*31);let h=35+(q%110)as i32;let y=330+(cam/4).rem_euclid(65)-h;
 match s.map{0|8=>{rect(a,x,y,9,190,mid);rect(a,x-13,y-20,35,30,edge);rect(a,x-6,y-32,22,16,edge);}
 1|2|3|7=>{for k in 0..5{rect(a,x+k*4,y+k*12,45-(k*8)as u16,13,mid);}}
 4|5|9=>{let yy=((q%360)as i32+cam/3).rem_euclid(420);rect(a,x,yy,5,5,edge);rect(a,x+16,((yy+117)%420),3,3,W);}
 _=>{rect(a,x,y,40,180,mid);for k in 0..4{rect(a,x+7,y+12+k*21,7,8,edge);rect(a,x+23,y+12+k*21,7,8,edge);}}}
 }}
fn draw(a:&Api,s:&Save,g:&Run){backdrop(a,s,g.cam);let(_,_,mid,edge)=MAPS[s.map];let lo=(g.cam-150).max(0)/100;let hi=(g.cam+420)/100;
 for row in lo..=hi{let y=345-(row*100-g.cam)-100;
  for side in [1,-1]{let x=if side==1{63}else{356};let tile=g.tile(row,side);if tile!=2{rect(a,x,y,47,100,mid);rect(a,if side==1{101}else{356},y,9,100,edge);for i in 0..4{rect(a,x+3,y+i*25,39,2,K);}
   if tile==1{for j in 0..4{for k in 0..6{let width=12-k*2;let xx=if side==1{110+k*2}else{356-12};rect(a,xx,y+j*25+2+k*2,width as u16,2,0xf9a0);}}}}
  }
  if row>0&&row>g.last{let x=g.coin(row);let yy=345-(row*100+50-g.cam);rect(a,x-6,yy-7,12,14,GOLD);rect(a,x-2,yy-4,4,8,W);}
 }
 if g.cam==0{rect(a,63,369,340,12,edge)}
 let y=345-(g.h-g.cam);sprite(a,g.x,y,s.skin,if g.wall!=0{g.wall}else if g.vx>=0{1}else{-1},g.t);
 number(a,36,"",g.score());number(a,60,"Монеты",g.coins);a.show();
}
fn menu(a:&Api,s:&Save){backdrop(a,s,0);txt(a,58,"WALL JUMP",W);sprite(a,233,132,s.skin,1,0);number(a,175,"Рекорд",s.best);number(a,197,"Монеты",s.cash);btn(a,229,"ИГРАТЬ",GOLD);btn(a,277,"СКИНЫ",0x9e7f);btn(a,325,"КАРТЫ",0x7ef0);txt(a,383,"Нажми - прыгай",W);a.show()}
fn shop(a:&Api,s:&Save,skin:bool,i:usize){backdrop(a,s,0);txt(a,55,if skin{"СКИНЫ"}else{"КАРТЫ"},W);number(a,80,"Монеты",s.cash);
 if skin{sprite(a,233,170,i,1,0);txt(a,214,SKINS[i].0,W);}else{let(_,bg,mid,edge)=MAPS[i];a.rect(133,130,200,75,bg);a.rect(144,140,28,55,mid);a.rect(294,140,28,55,edge);txt(a,214,MAPS[i].0,W);}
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
 0=>{if (229..269).contains(&y){g=Run::new(a.now());g.jump();g.release();mode=1;next=a.now();}else if (277..317).contains(&y){mode=2;idx=s.skin;shop(a,&s,true,idx);}else if (325..365).contains(&y){mode=3;idx=s.map;shop(a,&s,false,idx);}},
 1=>g.jump(),
 2|3=>{let is_skin=mode==2;let n=if is_skin{24}else{10};if (235..280).contains(&y){idx=(idx+if e.x<233{n-1}else{1})%n;}else if (287..327).contains(&y){let bit=1u32<<idx;let price=if is_skin{5+idx*3}else{10+idx*5}as u32;let owned=if is_skin{s.skins&bit!=0}else{s.maps&bit!=0};if owned||s.cash>=price{if !owned{s.cash-=price;}if is_skin{s.skins|=bit;s.skin=idx;}else{s.maps|=bit;s.map=idx;}s.save(a);}}else if (338..378).contains(&y){mode=0;menu(a,&s);continue}shop(a,&s,is_skin,idx);},
 4=>{if (241..281).contains(&y){g=Run::new(a.now());g.jump();g.release();next=a.now();mode=1;}else if (294..334).contains(&y){mode=0;menu(a,&s);}},_=>{}
 }},_=>{}}}
 if mode==1&&(a.now().wrapping_sub(next)as i32)>=0{g.step();if g.dead{s.cash=s.cash.saturating_add(g.coins);s.best=s.best.max(g.score());s.save(a);mode=4;end(a,&s,&g);}else{draw(a,&s,&g);}next=a.now().wrapping_add(25);}
 }
}
}
