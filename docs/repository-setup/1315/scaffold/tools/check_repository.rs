//! PVF local_contract: deterministic tracked UTF-8 hygiene, small local CPU/disk.
//! No network/provider access; bootstrap CI only, not product qualification.
use std::{fs,path::PathBuf,process::{self,Command}};
fn lines(text:&str)->Vec<&str>{
    let mut out=Vec::new();let mut start=0;let mut chars=text.char_indices().peekable();
    while let Some((i,c))=chars.next(){if ['\n','\r','\u{000b}','\u{000c}','\u{001c}','\u{001d}','\u{001e}','\u{0085}','\u{2028}','\u{2029}'].contains(&c){let mut end=i+c.len_utf8();if c=='\r'&&chars.peek().is_some_and(|(_,v)|*v=='\n'){let (j,v)=chars.next().unwrap();end=j+v.len_utf8();}out.push(&text[start..end]);start=end;}}
    if start<text.len(){out.push(&text[start..]);}out
}
fn run()->Result<bool,Box<dyn std::error::Error>>{
    let args:Vec<_>=std::env::args().skip(1).collect();
    let root=if args.is_empty() {let found=Command::new("git").args(["rev-parse","--show-toplevel"]).output()?;if !found.status.success(){return Err("repository root discovery failed".into());}PathBuf::from(std::str::from_utf8(&found.stdout)?.trim_end_matches(['\r','\n']))} else if args.len()==2&&args[0]=="--repo-root" {PathBuf::from(&args[1])}else{return Err("usage: check-repository [--repo-root ROOT]".into());};
    let root=root.canonicalize()?;
    let output=Command::new("git").args(["ls-files","-z"]).current_dir(&root).output()?;
    if !output.status.success(){return Err("tracked source enumeration failed".into());}
    let mut failures=Vec::new();let mut checked=0;
    for raw in output.stdout.split(|b|*b==0).filter(|s|!s.is_empty()){
        let relative=std::str::from_utf8(raw)?;let path=root.join(relative);
        let Ok(metadata)=fs::symlink_metadata(&path) else {continue;};
        if metadata.file_type().is_symlink()||!metadata.is_file(){continue;}
        let data=fs::read(&path)?;if data.contains(&0){continue;}let Ok(text)=std::str::from_utf8(&data) else{continue;};checked+=1;
        if !data.is_empty()&&!data.ends_with(b"\n"){failures.push(format!("{relative}: missing final newline"));}
        for (n,line) in lines(text).into_iter().enumerate(){
            if line.contains('\r'){failures.push(format!("{relative}:{}: CR line ending",n+1));}
            if line.trim_end_matches(['\r','\n']).ends_with([' ','\t']){failures.push(format!("{relative}:{}: trailing whitespace",n+1));}
        }
    }
    if checked==0{failures.push("No tracked UTF-8 text files checked; stage intended files first".into());}
    if failures.is_empty(){println!("Repository hygiene passed: {checked} tracked text files checked");Ok(true)}else{eprintln!("{}",failures.join("\n"));Ok(false)}
}
fn main(){match run(){Ok(true)=>{},Ok(false)=>process::exit(1),Err(error)=>{eprintln!("{error}");process::exit(1);}}}
