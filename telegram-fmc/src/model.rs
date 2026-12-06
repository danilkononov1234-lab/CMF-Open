#[derive(Clone,Copy)]
pub struct Note{pub valid:bool,bytes:[u8;64],len:u8}
impl Note{
    pub const EMPTY:Self=Self{valid:false,bytes:[0;64],len:0};
    pub fn text(&self)->&str{core::str::from_utf8(&self.bytes[..self.len as usize]).unwrap_or("?")}
    fn new(s:&str)->Self{let mut n=Self::EMPTY;let mut k=s.len().min(64);while !s.is_char_boundary(k){k-=1;}n.bytes[..k].copy_from_slice(&s.as_bytes()[..k]);n.len=k as u8;n.valid=true;n}
}
pub enum Reply{Status(u8),Record{index:u8,total:u8,note:Option<Note>}}
pub fn decode(m:&[u8],id:u8)->Option<Reply>{
    if m.len()<7 || &m[..3]!=b"R1A" || m[3]!=id{return None;}
    let(status,index,total)=(m[4],m[5],m[6]);
    if status!=0 || total==0{return if index==0 && total==0 && m.len()==7{Some(Reply::Status(status))}else{None};}
    if total>10 || index>=total || m.len()<11{return None;}
    let r=&m[7..];let a=r[3] as usize;if a>24 || r.len()<4+a || r.len()>4+a+64{return None;}
    let app=core::str::from_utf8(&r[4..4+a]).ok()?;
    let text=core::str::from_utf8(&r[4+a..]).ok()?;
    let tg=app.eq_ignore_ascii_case("Telegram") || app.eq_ignore_ascii_case("Telegram X") || app=="Телеграм";
    let note=if tg{Some(Note::new(if r[2]&4!=0{"Текст скрыт в FMC"}else if text.is_empty(){"Без текста"}else{text}))}else{None};
    Some(Reply::Record{index,total,note})
}
