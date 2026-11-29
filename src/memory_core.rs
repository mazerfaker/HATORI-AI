use std::collections::HashSet;
fn words(s:&str)->HashSet<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>=3).map(str::to_lowercase).collect()}
pub fn relevant(query:&str,memories:&[String])->Vec<String>{
 let q=words(query);let mut ranked:Vec<_>=memories.iter().enumerate().map(|(i,m)|(words(m).intersection(&q).count(),i,m)).collect();
 ranked.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)));
 ranked.into_iter().take(12).map(|(_,_,m)|m.clone()).collect()
}
#[cfg(test)] mod tests{use super::*;#[test]fn ranking(){let m=vec!["Люблю гітару".into(),"Маю кота".into()];assert_eq!(relevant("гітару",&m)[0],m[0]);}#[test]fn empty(){assert!(relevant("test",&[]).is_empty());}}

pub const CATEGORIES:[&str;8]=["General","Interests","Preferences","Skills","Goals","Projects","Relationships","Other"];
pub fn ranked(query:&str,memories:&[(String,u8,i64)])->Vec<String>{
 let mut q=words(query);q.retain(|w|!matches!(w.as_str(),"please"|"explain"|"make"|"create"|"check"|"continue"|"what"|"about"|"the"|"and"|"for"|"with"|"будь"|"ласка"|"поясни"|"зроби"|"створи"|"перевір"|"далі"|"підготуй"|"про"|"що"|"для"|"пожалуйста"|"объясни"|"сделай"|"проверь"));if q.is_empty(){return vec![];}
 let mut hits:Vec<_>=memories.iter().filter_map(|(content,importance,id)|{
 // Only retain words actually present in the query, not every distinct memory word.
 let mut matched=HashSet::new();
 for word in content.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>=3){let lower=word.to_lowercase();if let Some(key)=q.get(&lower){matched.insert(key);}}
 let overlap=matched.len();
 if overlap==0{return None;}
 Some((overlap,*importance,*id,content))
 }).collect();
 hits.sort_by(|a,b|b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)));
 distinct(hits.into_iter().map(|(_,_,_,s)|s.clone()),12)
}
#[cfg(test)]#[test]fn priority_and_relevance(){let m=vec![("guitar rock".into(),20,1),("guitar jazz".into(),90,2),("unrelated".into(),100,3)];assert_eq!(ranked("guitar",&m),vec!["guitar jazz","guitar rock"]);assert!(ranked("unknown",&m).is_empty());}

 
/// Recognized follow-ups inherit the latest substantive user turn, never assistant output.
pub fn continuation_query(query:&str,history:&[crate::inference::Message])->String{
 use crate::intent::{self,Intent};
 if intent::no_memory(query)||intent::classify(query)==Intent::Acknowledge{return String::new();}
 if intent::classify(query)!=Intent::Continue&&!intent::bare_correction(query){return query.chars().take(1500).collect();}
 // Acknowledgments and previous generic continuations are not substantive context.
 for m in history.iter().rev().take(32).filter(|m|m.role=="user"){
  if m.content.trim().is_empty()||intent::bare_correction(&m.content)||matches!(intent::classify(&m.content),Intent::Continue|Intent::Acknowledge){continue;}
  if intent::no_memory(&m.content){return String::new();}
  return m.content.chars().take(1500).collect();
 }
 String::new()
}

#[cfg(test)]mod continuity_tests{
 use super::*;use crate::inference::Message;
 fn m(role:&str,content:&str)->Message{Message{role:role.into(),content:content.into()}}
 #[test]fn followup_recalls_project(){
  let h=vec![m("user","Hatoriel Rust"),m("assistant","unrelated private topic"),m("user","далі"),m("user","перевір і далі!")];
  let q=continuation_query("перевір і далі!",&h);
  let records=vec![("Hatoriel project".into(),80,1),("unrelated private topic".into(),100,2)];
  assert_eq!(ranked(&q,&records),vec!["Hatoriel project"]);
 }
 #[test]fn no_history_no_recall(){assert_eq!(continuation_query("далі",&[m("assistant","private topic")]),"");}
 #[test]fn new_topic_not_inherited(){assert_eq!(continuation_query("guitar",&[m("user","Rust")]),"guitar");}
}

pub fn distinct(items:impl IntoIterator<Item=String>,limit:usize)->Vec<String>{
 let mut seen=HashSet::new();let mut out=Vec::new();
 for s in items{if out.len()>=limit{break;}let key=s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();if !key.is_empty()&&seen.insert(key){out.push(s);}}
 out
}
/// Similar records may need manual review, never automatic deletion or rewriting.
pub fn review_candidates(query:&str,memories:&[(String,u8,i64)])->Vec<i64>{
 let a=words(query);if a.len()<2{return vec![];}
 let mut hits:Vec<_>=memories.iter().filter_map(|(s,_,id)|{
  let b=words(s);let shared=a.intersection(&b).count();
  (shared>=2&&shared*2>=a.union(&b).count()).then_some((shared,*id))
 }).collect();
 hits.sort_by(|a,b|b.cmp(a));hits.into_iter().take(5).map(|(_,id)|id).collect()
}
#[cfg(test)]mod review_tests{
 use super::*;
 #[test]fn exact_dedup_preserves_meaning(){assert_eq!(distinct(vec![" I like Rust ".into(),"i LIKE rust".into(),"I dislike Rust".into()],12).len(),2);}
 #[test]fn similar_not_unrelated(){let m=vec![("I prefer short answers".into(),80,1),("I prefer long answers".into(),80,2),("I play guitar".into(),99,3)];assert_eq!(review_candidates("I prefer short answers",&m),vec![1,2]);}
}

#[cfg(test)]#[test]fn ranking_keeps_distinct_overlap_and_order(){let rows=vec![("Rust rust rust".into(),90,1),("Rust GPU".into(),10,2),("unrelated".into(),100,3)];assert_eq!(ranked("Rust GPU",&rows),vec!["Rust GPU","Rust rust rust"]);assert!(ranked("",&rows).is_empty());}

#[cfg(test)]mod intelligence_tests{
 use super::*;use crate::inference::Message;
 fn user(s:&str)->Message{Message{role:"user".into(),content:s.into()}}
 #[test]fn acknowledgments_do_not_recall_and_continuation_skips_them(){let h=vec![user("Rust project"),user("дякую"),user("проверь")];assert_eq!(continuation_query("дякую",&h),"");assert_eq!(continuation_query("проверь",&h),"Rust project");assert_eq!(continuation_query("не так",&h),"Rust project");}
 #[test]fn opt_out_and_generic_words(){let h=vec![user("Не використовуй пам’ять: Rust"),user("далі")];assert_eq!(continuation_query("далі",&h),"");let m=vec![("check private topic".into(),100,1),("Rust project".into(),10,2)];assert_eq!(ranked("check Rust",&m),vec!["Rust project"]);assert!(ranked("check",&m).is_empty());}
}
