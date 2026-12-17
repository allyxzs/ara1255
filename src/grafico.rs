
use crate::nucleo::Summary;
pub fn svg(s:&Summary)->String{
 let max=s.categories.iter().map(|(_,v)|v.abs()).fold(1.0f64,f64::max);
 let mut out=String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 900 420\" font-family=\"sans-serif\">\n<rect width=\"900\" height=\"420\" fill=\"#04120d\"/>\n<text x=\"40\" y=\"48\" font-size=\"28\" fill=\"#ffffff\">ARA 1255 - category net (demo)</text>\n");
 for (i,(c,v)) in s.categories.iter().enumerate(){
   let y=80+i*44;let w=(v.abs()/max*520.0) as i64;let col=if *v>=0.0{"#10d98a"}else{"#f87171"};
   out+=&format!("<text x=\"40\" y=\"{}\" font-size=\"18\" fill=\"#c7d2e0\">{}</text><rect x=\"230\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"8\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" font-size=\"17\" fill=\"#ffffff\">{:+.0}</text>\n",y+19,c,y,w,col,245+w,y+19,v);
 }
 out+="</svg>\n";out
}
