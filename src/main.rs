
use ara1255::grafico::svg;
use ara1255::json::parse;
use ara1255::nucleo::{analyze,demo,to_text};
use std::process::ExitCode;
fn main()->ExitCode{
 let args:Vec<String>=std::env::args().skip(1).filter(|a|!a.starts_with("--lang")).collect();
 match args.first().map(|s|s.as_str()){
  Some("--version")|Some("version")=>{println!("ara1255 1.0.0");ExitCode::SUCCESS}
  Some("demo")=>{print!("{}",to_text(&demo()));ExitCode::SUCCESS}
  Some("grafico")=>{let path=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
    match std::fs::write(path,svg(&demo())){Ok(_)=>{println!("wrote {}",path);ExitCode::SUCCESS}Err(e)=>{eprintln!("{}",e);ExitCode::FAILURE}}}
  Some("serve")=>{match ara1255::web::serve(12550){Ok(_)=>ExitCode::SUCCESS,Err(e)=>{eprintln!("{}",e);ExitCode::FAILURE}}}
  Some("plan")=>{let Some(path)=args.get(1) else{eprintln!("usage: ara1255 plan <file.json>");return ExitCode::FAILURE};
    let txt=match std::fs::read_to_string(path){Ok(t)=>t,Err(e)=>{eprintln!("{}",e);return ExitCode::FAILURE}};
    match parse(&txt).and_then(|v|analyze(&v)){Ok(s)=>{print!("{}",to_text(&s));ExitCode::SUCCESS}Err(e)=>{eprintln!("error: {}",e);ExitCode::FAILURE}}}
  _=>{println!("ARA 1255 - Cash Flow Manager\nusage: ara1255 demo|plan <file.json>|grafico [path]|serve|--version");ExitCode::SUCCESS}
 }
}
