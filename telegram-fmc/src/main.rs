#![no_std]
#![no_main]
use cmf_wp2_app::{Api, BUTTON, CROWN, TOUCH_DOWN, PAUSE, RESUME, MSG_MAX};
cmf_wp2_app::entry!(main);
cmf_wp2_app::app_icon!();
mod model;
use model::{decode,Note,Reply};
fn center(api:&Api,y:i16,t:&str,c:u16){
    api.text((api.width as i16/2-8*t.chars().count() as i16).max(8),y,t,c);
}
fn draw(api:&Api,notes:&[Note],sel:usize,status:&str){
    api.rect(0,0,api.width,api.height,0);
    center(api,52,"Telegram",0x2d7f);
    if let Some(n)=notes.get(sel){
        center(api,96,"Сообщение",0x9cf3);
        let mut line=[0u8;64];let mut len=0;let mut count=0;let mut y=144;
        for ch in n.text().chars(){
            if count>=21 || ch=='\n' {
                api.text(65,y,core::str::from_utf8(&line[..len]).unwrap_or("?"),0xffff);
                y+=26;count=0;len=0;
            }
            if ch=='\n'{continue;}
            if y>300{break;}
            let mut tmp=[0u8;4];let b=ch.encode_utf8(&mut tmp).as_bytes();
            if len+b.len()>line.len(){break;}
            line[len..len+b.len()].copy_from_slice(b);len+=b.len();count+=1;
        }
        if len>0 && y<=300 {api.text(65,y,core::str::from_utf8(&line[..len]).unwrap_or("?"),0xffff);}
        center(api,337,"Колёсико: листать",0x9cf3);
    }else{center(api,185,status,0xffff);}
    api.rect(135,374,196,36,0x19aa);center(api,383,"Обновить",0xffff);api.show();
}
fn main(api:&'static Api)->i32{
    let mut notes=[Note::EMPTY;10];let mut next=[Note::EMPTY;10];
    let mut n=0usize;let mut sel=0usize;let mut id=0u8;let mut mask=0u16;
    let mut expected=0u8;let mut pending=false;let mut due=api.now();let mut status="Подключение...";
    draw(api,&notes[..n],sel,status);
    loop{
        let now=api.now();
        if now.wrapping_sub(due) as i32>=0{
            id=id.wrapping_add(1);mask=0;expected=0;
            pending=api.send(&[b'R',b'1',b'Q',id,0x50,10])==0;
            due=now.wrapping_add(if pending{10_000}else{3000});
            if !pending{n=0;sel=0;status="Нет связи с FMC";draw(api,&notes[..n],sel,status);}
        }
        match api.event(250){
            Some(e) if e.kind==BUTTON=>return 0,
            Some(e) if e.kind==PAUSE=>{loop{match api.event(u32::MAX){Some(e) if e.kind==BUTTON=>return 0,Some(e) if e.kind==RESUME=>break,_=>{}}}pending=false;due=api.now();},
            Some(e) if e.kind==CROWN=>{if n>0{sel=(sel as i16+e.delta).rem_euclid(n as i16) as usize;draw(api,&notes[..n],sel,status);}},
            Some(e) if e.kind==TOUCH_DOWN && e.y>=360=>{if !pending{due=api.now();}},
            _=>{}
        }
        let mut buf=[0u8;MSG_MAX];
        while let Some(m)=api.recv(&mut buf){
            if !pending{continue;}
            match decode(m,id){
                Some(Reply::Status(code))=>{pending=false;n=0;sel=0;status=match code{0=>"Нет уведомлений",2=>"Доступ запрещён",4=>"Разреши в FMC",_=>"Ошибка связи"};due=api.now().wrapping_add(5000);draw(api,&notes[..n],sel,status);},
                Some(Reply::Record{index,total,note})=>{
                    if expected!=0 && expected!=total{continue;}expected=total;
                    let bit=1u16<<index;if mask&bit!=0{continue;}mask|=bit;
                    next[index as usize]=note.unwrap_or(Note::EMPTY);
                    if mask==(1u16<<total)-1{
                        n=0;for item in &next[..total as usize]{if item.valid{notes[n]=*item;n+=1;}}
                        sel=sel.min(n.saturating_sub(1));pending=false;status="Нет новых сообщений";due=api.now().wrapping_add(8000);draw(api,&notes[..n],sel,status);
                    }
                },_=>{}
            }
        }
    }
}
