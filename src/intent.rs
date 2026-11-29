//! Bounded, deterministic turn classification. Hints never grant action permissions.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Intent{Direct,Continue,Correct,Acknowledge,NewTopic}
fn normalize(s:&str)->String{
 s.chars().take(12000).collect::<String>().to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|w|!w.is_empty()).collect::<Vec<_>>().join(" ")
}
fn starts(s:&str,patterns:&[&str])->bool{patterns.iter().any(|p|s==*p||s.strip_prefix(p).is_some_and(|t|t.starts_with(' ')))}
pub fn classify(query:&str)->Intent{
 let q=normalize(query);
 if starts(&q,&["інша тема","змінимо тему","нове питання","до речі","другая тема","new topic","different question","by the way"]){Intent::NewTopic}
 else if matches!(q.as_str(),"далі"|"давай"|"продовжуй"|"продовжити"|"перевір"|"перевір і далі"|"перевірка"|"перевірь"|"роби"|"ок"|"так"|"continue"|"go ahead"|"next"|"check"|"check and continue"|"yes"|"дальше"|"продолжай"|"проверь"|"проверь и дальше"){Intent::Continue}
 else if starts(&q,&["не так","я мав на увазі","я мала на увазі","не це","i meant","not that","я имел в виду"]){Intent::Correct}
 else if matches!(q.as_str(),"дякую"|"спасибі"|"спасибо"|"thanks"|"thank you"|"супер"|"чудово"|"great"|"awesome"){Intent::Acknowledge}
 else{Intent::Direct}
}
pub fn bare_correction(query:&str)->bool{matches!(normalize(query).as_str(),"не так"|"не це"|"not that")}
/// Explicit one-turn opt-out of approved-memory retrieval (not history or profile).
pub fn no_memory(query:&str)->bool{
 let q=normalize(query);
 starts(&q,&["не використовуй пам ять","не використовуй спогади","без спогадів","do not use memories","don t use memories","without memories","не используй воспоминания"])
}
pub fn guidance(query:&str)->&'static str{
 let q=normalize(query);
 if starts(&q,&["покроково","крок за кроком","step by step","поэтапно"]){
  "For a multi-step request, preserve constraints, order dependent steps, distinguish completed and pending work, and report blockers."
 }else{
  "Preserve the latest explicit constraints. For factual or technical work distinguish observed evidence from inference; if evidence or capability is missing, say so. Do not invent completed actions or verification."
 }
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn multilingual(){assert_eq!(classify("Перевірь!"),Intent::Continue);assert_eq!(classify("проверь"),Intent::Continue);assert_eq!(classify("Дякую!"),Intent::Acknowledge);assert_eq!(classify("Дякую, виправ код"),Intent::Direct);assert_eq!(classify("До речі, Rust"),Intent::NewTopic);assert_eq!(classify("Я мав на увазі інше"),Intent::Correct);}
 #[test]fn explicit_scope(){assert!(no_memory("Не використовуй пам’ять: поясни Rust"));assert!(!no_memory("Що означає «не використовуй пам’ять»?"));assert!(guidance("Покроково поясни").contains("dependent steps"));}
}
