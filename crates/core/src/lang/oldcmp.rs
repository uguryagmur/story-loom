use super::lower;use crate::Language;use std::cmp::Ordering;
include!("/tmp/oc.rs");
#[test] fn oldnew(){ 
 let mut v:Vec<String>=vec![]; for f in ["tr-common","tr-names","en-common"] { let s=std::fs::read_to_string(format!("/tmp/wp-story-loom-lang/tools/dict/{f}.txt")).unwrap(); v.extend(s.lines().filter(|l|!l.starts_with('#')&&!l.is_empty()).map(|l|l.to_string()).step_by(if f=="tr-names"{1}else{7}).take(3000)); }
 for x in ["Bölüm 2","Bölüm 10","Bölüm 010","2. Bölüm","Hale","Hâle","hâle","HALE","Ayşe Nur","Ayşenur","Ayşe-Nur","Ayşe'nin","Ayşe","3 Mayıs","Âlem","Alem","Kâğıt","Kağıt","kağıt","İbrahim","Ibrahim","ırak"," a","(a)","“a”","_a","-a","!a"] {v.push(x.into())}
 for lang in [Language::Turkish,Language::EnglishUs]{ let mut n=0; let mut seen=0; for i in 0..v.len(){ for j in (i%13..v.len()).step_by(13).chain(v.len()-28..v.len()){ n+=1; let (a,b)=(&v[i],&v[j]); let (o,w)=(compare(lang,a,b),super::compare(lang,a,b)); if o!=w { seen+=1; if seen%(if lang==Language::Turkish {1}else{40})==1||seen<40 {println!("{lang:?} {a} / {b}: old {o:?} new {w:?}");} } } } println!("{lang:?} {seen} of {n}"); } }
