
use ara1255::grafico::svg;
use ara1255::json::parse;
use ara1255::nucleo::{analyze,demo,to_json};
use ara1255::web::PAGE;
#[test] fn demo_totals(){let s=demo();assert_eq!(s.inflow,33700.0);assert_eq!(s.outflow,19250.0);assert_eq!(s.balance,14450.0);assert_eq!(s.pending_net,800.0);assert_eq!(s.reconciled,5);}
#[test] fn rejects_bad_kind(){assert!(analyze(&parse(r#"{"entries":[{"kind":"x","amount":1}]}"#).unwrap()).is_err());}
#[test] fn rejects_empty(){assert!(analyze(&parse(r#"{"entries":[]}"#).unwrap()).is_err());}
#[test] fn json_shape(){let j=to_json(&demo());assert!(j.contains("\"balance\""));assert!(parse(&j).is_ok());}
#[test] fn chart_deterministic(){assert_eq!(svg(&demo()),svg(&demo()));assert!(svg(&demo()).contains("<svg"));}
#[test] fn trilingual_page(){
 for k in ["\"en\"","\"pt\"","\"es\"","data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1255-lang"]{assert!(PAGE.contains(k),"missing {}",k)}
 for k in ["title","slogan","demo_btn","run_btn","balance","inflow","outflow","pending_net","hero"]{
   assert_eq!(PAGE.matches(&format!("\"{}\":",k)).count(),3,"key {} must exist in en/pt/es",k)}
}
#[test] fn readmes_link_each_other(){
 for f in ["README.md","README.pt-BR.md","README.es.md"]{
   let t=std::fs::read_to_string(f).unwrap();
   for link in ["README.md","README.pt-BR.md","README.es.md"]{assert!(t.contains(link),"{} missing {}",f,link)}
   assert!(t.contains("assets/demo.gif")&&t.contains("assets/print.png")&&t.contains("assets/grafico.svg"));
 }
}
