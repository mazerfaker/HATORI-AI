use crate::inference::{Backend,Message};
use std::{io::{BufRead,BufReader,Read},time::Duration};
pub struct Llama;
impl Backend for Llama {
 fn generate(&self,model:&str,messages:&[Message],emit:&mut dyn FnMut(String)->bool)->Result<(),String>{
 (||->Result<(),Box<dyn std::error::Error>>{
 let client=reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).connect_timeout(Duration::from_secs(4)).timeout(Duration::from_secs(300)).build()?;
 let response=client.post("http://127.0.0.1:8080/v1/chat/completions").json(&serde_json::json!({"model":model,"messages":messages,"stream":true})).send()?.error_for_status()?;
 decode(BufReader::new(response.take(4*1024*1024)),emit)
 })().map_err(|e|e.to_string())
 }
 fn models(&self)->Result<Vec<String>,String>{
 (||->Result<Vec<String>,Box<dyn std::error::Error>>{
 let v:serde_json::Value=reqwest::blocking::Client::builder().no_proxy().redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(5)).build()?.get("http://127.0.0.1:8080/v1/models").send()?.error_for_status()?.json()?;
 Ok(v["data"].as_array().into_iter().flatten().filter_map(|m|m["id"].as_str().map(str::to_owned)).collect())
 })().map_err(|e|e.to_string())
 }
}
fn decode(mut reader:impl BufRead,emit:&mut dyn FnMut(String)->bool)->Result<(),Box<dyn std::error::Error>>{
 while let Some(line)=crate::inference::bounded_line(&mut reader)?{let Some(data)=line.strip_prefix("data:") else{continue;};let data=data.trim();if data=="[DONE]"{return Ok(());}
 let v:serde_json::Value=serde_json::from_str(data)?;
 if !v["error"].is_null(){return Err(v["error"].to_string().into());}
 if let Some(s)=v["choices"][0]["delta"]["content"].as_str(){if !emit(s.to_owned()){return Err("Generation cancelled".into());}}
 } Err("Incomplete llama-server stream".into())
}
#[cfg(test)]mod tests{use super::*;#[test]fn stream(){let mut out=String::new();decode(std::io::Cursor::new(b"data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\ndata: [DONE]\n"),&mut|s|{out.push_str(&s);true}).unwrap();assert_eq!(out,"Hi");}#[test]fn truncated(){assert!(decode(std::io::Cursor::new(b""),&mut |_|true).is_err());}}

#[cfg(test)]
#[test]fn cancellation_stops_stream(){let mut calls=0;let result=decode(std::io::Cursor::new("data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\ndata: [DONE]\n"),&mut |_|{calls+=1;false});assert!(result.is_err());assert_eq!(calls,1);}
