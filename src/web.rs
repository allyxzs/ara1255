use crate::json::parse;
use crate::nucleo::{analyze,demo,to_json};
use std::io::{Read,Write};
use std::net::TcpListener;
pub const PAGE:&str=r#"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1255</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,Segoe UI,sans-serif;background:#04120d;color:#f4f7fb}
.wrap{max-width:1080px;margin:auto;padding:22px}.top{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{display:flex;gap:14px;align-items:center;flex-wrap:wrap}.badge{background:linear-gradient(135deg,#10d98a,#0ea5a4);color:#06121a;font-weight:800;border-radius:999px;padding:8px 14px}
h1{margin:0;font-size:clamp(28px,5vw,48px)} .slogan{color:#c7d2e0;max-width:720px;line-height:1.5}
.langs{display:flex;gap:8px;flex-wrap:wrap}.langs button,.act{border:1px solid rgba(255,255,255,.25);background:rgba(255,255,255,.08);color:#fff;border-radius:999px;padding:9px 16px;cursor:pointer;font-weight:700}
.langs button.on{background:#10d98a;color:#06121a}.act.primary{background:linear-gradient(135deg,#10d98a,#0ea5a4);color:#06121a;border:0}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:24px;padding:20px;backdrop-filter:blur(12px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.heroSvg{width:100%;height:auto;display:block}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(190px,1fr));gap:14px}
.metric{background:rgba(0,0,0,.25);border-radius:18px;padding:16px}.metric b{display:block;font-size:clamp(26px,4vw,40px);color:#10d98a;overflow-wrap:anywhere}
.metric span{color:#c7d2e0}textarea{width:100%;min-height:170px;background:#0a0f1a;color:#e8f6ff;border:1px solid rgba(255,255,255,.2);border-radius:16px;padding:14px;font-family:ui-monospace,monospace}
.row{display:flex;gap:10px;flex-wrap:wrap;margin-top:12px}.item{display:flex;justify-content:space-between;gap:14px;flex-wrap:wrap;padding:11px 4px;border-bottom:1px solid rgba(255,255,255,.1)}
.small{color:#aebdd0;line-height:1.5}.pill{display:inline-block;border:1px solid #10d98a;color:#10d98a;border-radius:999px;padding:4px 11px}
@media(max-width:640px){.wrap{padding:14px}.card{padding:15px}}
</style></head><body><div class="wrap">
<header class="top"><div class="brand"><span class="badge">ARA 1255</span><div><h1 data-i18n="title"></h1><div class="small" data-i18n="subtitle"></div></div></div>
<nav class="langs" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<p class="slogan" data-i18n="slogan"></p>
<section class="card"><svg viewBox="0 0 900 180" class="heroSvg" aria-hidden="true"><path d="M0 45 C180 10 320 85 520 45 S800 15 900 50 L900 95 C700 60 520 130 300 95 S80 70 0 95Z" fill="url(#g)" opacity=".85"/><path d="M0 130 C220 95 420 165 650 125 S840 105 900 130 L900 180 L0 180Z" fill=" #0ea5a4" opacity=".35"/><defs><linearGradient id="g" x1="0" x2="1"><stop offset="0" stop-color=" #10d98a"/><stop offset="1" stop-color=" #0ea5a4"/></linearGradient></defs></svg><div class="row"><span class="pill" data-i18n="hero"></span><span class="small" data-i18n="stages"></span></div></section>
<section class="card"><h2 data-i18n="results"></h2><div class="grid" id="metrics"></div><h3 data-i18n="items"></h3><div id="items"></div><p class="small" data-i18n="note"></p></section>
<section class="card"><label for="inp" data-i18n="input_label"></label><textarea id="inp">{
 "entries": [
  {
   "label": "Sales",
   "category": "revenue",
   "kind": "in",
   "amount": 18400,
   "status": "paid"
  },
  {
   "label": "Service contracts",
   "category": "revenue",
   "kind": "in",
   "amount": 9200,
   "status": "paid"
  },
  {
   "label": "Receivables due",
   "category": "receivables",
   "kind": "in",
   "amount": 6100,
   "status": "pending"
  },
  {
   "label": "Payroll",
   "category": "people",
   "kind": "out",
   "amount": 9800,
   "status": "paid"
  },
  {
   "label": "Rent",
   "category": "facilities",
   "kind": "out",
   "amount": 2400,
   "status": "paid"
  },
  {
   "label": "Suppliers",
   "category": "suppliers",
   "kind": "out",
   "amount": 5300,
   "status": "pending"
  },
  {
   "label": "Taxes",
   "category": "taxes",
   "kind": "out",
   "amount": 1750,
   "status": "paid"
  }
 ]
}</textarea>
<div class="row"><button class="act primary" id="run" data-i18n="run_btn"></button><button class="act" id="demo" data-i18n="demo_btn"></button></div>
<p class="small" id="msg"></p></section>
<footer class="small" data-i18n="footer"></footer></div>
<script>
var I18N={"en": {"subtitle": "Local and private · 127.0.0.1 only", "demo_btn": "Load demo", "run_btn": "Run analysis", "input_label": "Input JSON", "results": "Indicators", "items": "Details", "note": "Fictional fixed demo data (2026-12-17). Not financial advice.", "footer": "No cloud, no telemetry, no CDN. Your data stays on this machine.", "error": "Invalid input — check the JSON.", "lang_label": "Language", "balance": "Balance", "inflow": "Inflows", "outflow": "Outflows", "pending_net": "Pending net", "hero": "Cash river", "stages": "Capture → classify → reconcile → forecast", "title": "Cash Flow Manager", "slogan": "A river of inflows and outflows — processes and indicators organized, on your machine only."}, "pt": {"subtitle": "Local e privado · só 127.0.0.1", "demo_btn": "Carregar demo", "run_btn": "Executar análise", "input_label": "JSON de entrada", "results": "Indicadores", "items": "Detalhes", "note": "Dados fictícios fixos da demo (2026-12-17). Não é recomendação financeira.", "footer": "Sem nuvem, sem telemetria, sem CDN. Seus dados ficam nesta máquina.", "error": "Entrada inválida — confira o JSON.", "lang_label": "Idioma", "balance": "Saldo", "inflow": "Entradas", "outflow": "Saídas", "pending_net": "Pendente líquido", "hero": "Rio de caixa", "stages": "Capturar → classificar → conciliar → projetar", "title": "Gestor de Fluxo de Caixa", "slogan": "Um rio de entradas e saídas — processos e indicadores organizados, só na sua máquina."}, "es": {"subtitle": "Local y privado · solo 127.0.0.1", "demo_btn": "Cargar demo", "run_btn": "Ejecutar análisis", "input_label": "JSON de entrada", "results": "Indicadores", "items": "Detalles", "note": "Datos ficticios fijos de la demo (2026-12-17). No es asesoramiento financiero.", "footer": "Sin nube, sin telemetría, sin CDN. Tus datos quedan en esta máquina.", "error": "Entrada no válida — revisa el JSON.", "lang_label": "Idioma", "balance": "Saldo", "inflow": "Entradas", "outflow": "Salidas", "pending_net": "Pendiente neto", "hero": "Río de caja", "stages": "Capturar → clasificar → conciliar → proyectar", "title": "Gestor de Flujo de Caja", "slogan": "Un río de entradas y salidas — procesos e indicadores organizados, solo en tu máquina."}};var lang=localStorage.getItem("ara1255-lang")||"en";if(!I18N[lang])lang="en";
function t(k){return I18N[lang][k]||k}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.title="ARA 1255 — "+t("title");
document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t(el.getAttribute("data-i18n"))});
document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.getAttribute("data-lang")===lang)});}
document.querySelectorAll("[data-lang]").forEach(function(b){b.addEventListener("click",function(){lang=b.getAttribute("data-lang");localStorage.setItem("ara1255-lang",lang);apply();loadDemo();})});
function fmt(v){return typeof v==="number"?v.toLocaleString(lang==="en"?"en-US":lang==="pt"?"pt-BR":"es-ES",{maximumFractionDigits:2}):v}
function render(d){var m=document.getElementById("metrics");m.innerHTML="";(d.metrics||[]).forEach(function(x){var div=document.createElement("div");div.className="metric";var b=document.createElement("b");b.textContent=fmt(x.v);var s=document.createElement("span");s.textContent=t(x.k);div.appendChild(b);div.appendChild(s);m.appendChild(div);});
var it=document.getElementById("items");it.innerHTML="";(d.items||[]).forEach(function(x){var div=document.createElement("div");div.className="item";var a=document.createElement("span");a.textContent=(x.t||t(x.k))+(x.d?" · "+x.d:"");var b=document.createElement("b");b.textContent=fmt(x.v);div.appendChild(a);div.appendChild(b);it.appendChild(div);});}
function loadDemo(){fetch("/api/demo").then(function(r){return r.json()}).then(render).catch(function(){document.getElementById("msg").textContent=t("error")});}
document.getElementById("demo").addEventListener("click",loadDemo);
document.getElementById("run").addEventListener("click",function(){var body;try{body=JSON.parse(document.getElementById("inp").value)}catch(e){document.getElementById("msg").textContent=t("error");return}
fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:JSON.stringify(body)}).then(function(r){if(!r.ok)throw new Error("bad");return r.json()}).then(function(d){document.getElementById("msg").textContent="";render(d)}).catch(function(){document.getElementById("msg").textContent=t("error")});});
apply();loadDemo();
</script></body></html>
"#;

pub fn serve(port:u16)->std::io::Result<()>{
 let listener=TcpListener::bind(("127.0.0.1",port))?;
 println!("ARA 1255 at http://127.0.0.1:{}",port);
 for stream in listener.incoming(){ if let Ok(mut s)=stream{ let _=handle(&mut s,port); } }
 Ok(())
}
fn handle(s:&mut std::net::TcpStream,port:u16)->std::io::Result<()>{
 let mut buf=vec![0u8;65536];let n=s.read(&mut buf)?;let req=String::from_utf8_lossy(&buf[..n]).to_string();
 let first=req.lines().next().unwrap_or("").to_string();
 let (code,ctype,body)=if first.starts_with("GET /api/health"){
   (200,"application/json",format!(r#"{{"ok":true,"agente":"ara1255","porta":{}}}"#,port))
 } else if first.starts_with("GET /api/demo"){ (200,"application/json",to_json(&demo()))
 } else if first.starts_with("POST /api/plan"){
   let payload=req.split("\r\n\r\n").nth(1).unwrap_or("");
   match parse(payload).and_then(|v|analyze(&v)){Ok(sum)=>(200,"application/json",to_json(&sum)),
     Err(e)=>(400,"application/json",format!(r#"{{"error":"{}"}}"#,e))}
 } else if first.starts_with("GET / "){ (200,"text/html; charset=utf-8",PAGE.to_string())
 } else { (404,"application/json","{\"error\":\"not found\"}".to_string()) };
 write!(s,"HTTP/1.1 {} OK\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,body.len(),body)
}
