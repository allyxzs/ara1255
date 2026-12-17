
use crate::json::{esc,fmt_num,parse,V};
use std::collections::BTreeMap;
pub const DEMO_JSON:&str=r#"{"entries":[{"label":"Sales","category":"revenue","kind":"in","amount":18400,"status":"paid"},{"label":"Service contracts","category":"revenue","kind":"in","amount":9200,"status":"paid"},{"label":"Receivables due","category":"receivables","kind":"in","amount":6100,"status":"pending"},{"label":"Payroll","category":"people","kind":"out","amount":9800,"status":"paid"},{"label":"Rent","category":"facilities","kind":"out","amount":2400,"status":"paid"},{"label":"Suppliers","category":"suppliers","kind":"out","amount":5300,"status":"pending"},{"label":"Taxes","category":"taxes","kind":"out","amount":1750,"status":"paid"}]}"#;
#[derive(Debug,Clone)]
pub struct Summary{pub inflow:f64,pub outflow:f64,pub balance:f64,pub pending_net:f64,pub paid_balance:f64,pub entries:usize,pub reconciled:usize,pub categories:Vec<(String,f64)>}
pub fn analyze(input:&V)->Result<Summary,String>{
 let entries=input.get("entries").ok_or("missing entries")?.arr();
 if entries.is_empty(){return Err("entries must not be empty".into())}
 let (mut inflow,mut outflow,mut pin,mut pout,mut paid_in,mut paid_out)=(0.0,0.0,0.0,0.0,0.0,0.0);
 let mut cats:BTreeMap<String,f64>=BTreeMap::new();let mut reconciled=0usize;
 for e in entries{
   let kind=e.get("kind").map(|v|v.s()).unwrap_or("");let amount=e.get("amount").map(|v|v.num()).unwrap_or(-1.0);
   let status=e.get("status").map(|v|v.s()).unwrap_or("paid");let cat=e.get("category").map(|v|v.s()).unwrap_or("uncategorized");
   if amount<0.0{return Err("amount must be >= 0".into())}
   match kind{"in"=>{inflow+=amount;*cats.entry(cat.into()).or_default()+=amount;
       if status=="pending"{pin+=amount}else{paid_in+=amount;reconciled+=1}}
     "out"=>{outflow+=amount;*cats.entry(cat.into()).or_default()-=amount;
       if status=="pending"{pout+=amount}else{paid_out+=amount;reconciled+=1}}
     _=>return Err("kind must be in or out".into())}
 }
 let mut categories:Vec<(String,f64)>=cats.into_iter().collect();
 categories.sort_by(|a,b|b.1.abs().partial_cmp(&a.1.abs()).unwrap());
 Ok(Summary{inflow,outflow,balance:inflow-outflow,pending_net:pin-pout,paid_balance:paid_in-paid_out,entries:entries.len(),reconciled,categories})
}
pub fn demo()->Summary{analyze(&parse(DEMO_JSON).unwrap()).unwrap()}
pub fn to_json(s:&Summary)->String{
 let items:Vec<String>=s.categories.iter().map(|(c,v)|format!(r#"{{"t":"{}","v":{},"d":"category"}}"#,esc(c),fmt_num(*v))).collect();
 format!(r#"{{"agent":"ara1255","metrics":[{{"k":"balance","v":{}}},{{"k":"inflow","v":{}}},{{"k":"outflow","v":{}}},{{"k":"pending_net","v":{}}}],"items":[{}],"paid_balance":{},"entries":{},"reconciled":{}}}"#,
  fmt_num(s.balance),fmt_num(s.inflow),fmt_num(s.outflow),fmt_num(s.pending_net),items.join(","),fmt_num(s.paid_balance),s.entries,s.reconciled)
}
pub fn to_text(s:&Summary)->String{
 let mut out=format!("ARA 1255 - Cash Flow Manager (demo, 2026-12-17)\nbalance {:.2} · inflows {:.2} · outflows {:.2} · pending net {:.2}\npaid balance {:.2} · {}/{} entries reconciled\ncategories:\n",
  s.balance,s.inflow,s.outflow,s.pending_net,s.paid_balance,s.reconciled,s.entries);
 for (c,v) in &s.categories{out+=&format!("- {} {:+.2}\n",c,v)} out
}
