//! Bounded UI stream batching and predictable repaint intervals.
pub const HISTORY_PAGE:usize=100;
pub fn history_start(total:usize,limit:usize,searching:bool)->usize{if searching{0}else{total.saturating_sub(limit.max(HISTORY_PAGE))}}
pub fn repaint_ms(active:bool,animated:bool,economy:bool,minimized:bool)->u64{
 if minimized{if active{100}else{500}}
 else if active||animated{if economy{66}else{33}}
 else if economy{500}else{250}
}
#[derive(Default)]
pub struct StreamBatch{pending:String,last_ms:Option<u64>}
impl StreamBatch{
 pub fn push(&mut self,token:String,now_ms:u64)->Option<String>{
  if token.is_empty(){return None;}
  self.pending.push_str(&token);
  if self.pending.len()>=1024||self.last_ms.is_none_or(|t|now_ms.saturating_sub(t)>=25){self.last_ms=Some(now_ms);self.flush()}else{None}
 }
 pub fn flush(&mut self)->Option<String>{if self.pending.is_empty(){None}else{Some(std::mem::take(&mut self.pending))}}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn batch_preserves_unicode_and_order(){let mut b=StreamBatch::default();assert_eq!(b.push("П".into(),0).as_deref(),Some("П"));assert_eq!(b.push("ри".into(),1),None);assert_eq!(b.push("віт".into(),25).as_deref(),Some("ривіт"));assert_eq!(b.push("!".into(),26),None);assert_eq!(b.flush().as_deref(),Some("!"));assert_eq!(b.flush(),None);}
 #[test]fn size_and_ui_limits(){let mut b=StreamBatch::default();b.push("a".into(),0);assert_eq!(b.push("x".repeat(1024),1).unwrap().len(),1024);assert_eq!(history_start(1000,100,false),900);assert_eq!(history_start(1000,200,false),800);assert_eq!(history_start(1000,100,true),0);assert!(repaint_ms(false,false,true,true)>repaint_ms(true,true,false,false));}
 #[test]fn synthetic_stream_qa(){let start=std::time::Instant::now();let mut b=StreamBatch::default();let mut text=String::new();let mut count=0;for i in 0..10000{if let Some(s)=b.push("а".into(),i/10){count+=1;text.push_str(&s);}}if let Some(s)=b.flush(){count+=1;text.push_str(&s);}assert_eq!(text,"а".repeat(10000));assert!(count<1000);println!("Synthetic stream: 10000 fragments -> {count} UI updates; elapsed {:?}",start.elapsed());}
}
