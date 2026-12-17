
// Minimal JSON parser/serializer (std only).
#[derive(Clone, Debug, PartialEq)]
pub enum V { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<V>), Obj(Vec<(String,V)>) }
impl V {
    pub fn get(&self,k:&str)->Option<&V>{ if let V::Obj(m)=self { m.iter().find(|(a,_)|a==k).map(|(_,v)|v) } else { None } }
    pub fn num(&self)->f64{ if let V::Num(x)=self {*x} else {0.0} }
    pub fn s(&self)->&str{ if let V::Str(x)=self {x} else {""} }
    pub fn arr(&self)->&[V]{ if let V::Arr(x)=self {x} else {&[]} }
}
pub fn parse(txt:&str)->Result<V,String>{ let b:Vec<char>=txt.chars().collect(); let mut i=0usize; let v=val(&b,&mut i)?; ws(&b,&mut i); if i!=b.len(){return Err("trailing data".into())} Ok(v) }
fn ws(b:&[char],i:&mut usize){ while *i<b.len() && b[*i].is_whitespace() {*i+=1} }
fn val(b:&[char],i:&mut usize)->Result<V,String>{ ws(b,i); if *i>=b.len(){return Err("eof".into())}
 match b[*i] {
  '{'=>{*i+=1;let mut m=Vec::new();ws(b,i);if *i<b.len()&&b[*i]=='}'{*i+=1;return Ok(V::Obj(m))}
    loop{ws(b,i);let k=match val(b,i)?{V::Str(s)=>s,_=>return Err("key".into())};ws(b,i);
      if *i>=b.len()||b[*i]!=':'{return Err("colon".into())} *i+=1;let v=val(b,i)?;m.push((k,v));ws(b,i);
      if *i<b.len()&&b[*i]==','{*i+=1;continue} if *i<b.len()&&b[*i]=='}'{*i+=1;break} return Err("obj".into())}
    Ok(V::Obj(m))}
  '['=>{*i+=1;let mut a=Vec::new();ws(b,i);if *i<b.len()&&b[*i]==']'{*i+=1;return Ok(V::Arr(a))}
    loop{a.push(val(b,i)?);ws(b,i);if *i<b.len()&&b[*i]==','{*i+=1;continue} if *i<b.len()&&b[*i]==']'{*i+=1;break} return Err("arr".into())}
    Ok(V::Arr(a))}
  '"'=>{*i+=1;let mut s=String::new();while *i<b.len(){let c=b[*i];*i+=1;match c{'"'=>return Ok(V::Str(s)),
      '\\'=>{if *i>=b.len(){return Err("esc".into())} let e=b[*i];*i+=1;match e{'n'=>s.push('\n'),'t'=>s.push('\t'),'r'=>s.push('\r'),
        'u'=>{let h:String=b[*i..(*i+4).min(b.len())].iter().collect();*i+=4;s.push(char::from_u32(u32::from_str_radix(&h,16).unwrap_or(63)).unwrap_or('?'))}
        _=>s.push(e)}} _=>s.push(c)}} Err("unterminated".into())}
  't'=>{lit(b,i,"true")?;Ok(V::Bool(true))} 'f'=>{lit(b,i,"false")?;Ok(V::Bool(false))} 'n'=>{lit(b,i,"null")?;Ok(V::Null)}
  _=>{let st=*i;while *i<b.len()&&(b[*i].is_ascii_digit()||"-+.eE".contains(b[*i])){*i+=1}
      b[st..*i].iter().collect::<String>().parse::<f64>().map(V::Num).map_err(|_|"number".to_string())}
 }}
fn lit(b:&[char],i:&mut usize,w:&str)->Result<(),String>{ for c in w.chars(){ if *i>=b.len()||b[*i]!=c{return Err("literal".into())} *i+=1 } Ok(()) }
pub fn esc(s:&str)->String{ s.replace('\\',"\\\\").replace('"',"\\\"").replace('\n',"\\n") }
pub fn fmt_num(x:f64)->String{ if x==x.trunc() && x.abs()<1e15 { format!("{}",x as i64) } else { format!("{:.2}",x) } }
