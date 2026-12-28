// SPDX-License-Identifier: LGPL-3.0-or-later
//! Explicit offline map input. No world readers, game control, or networking.
use std::io::{self,Read};
use baritone_offline_preview::preview::{LocalMap,Point,route,Error};
const MAX_INPUT:u64=20_000;
const MAX_SIDE:usize=128;
const BUDGET:usize=16_384;

fn run(text:&str)->Result<String,&'static str>{
    let rows:Vec<&str>=text.lines().collect();
    let h=rows.len(); let w=rows.first().map(|s|s.len()).unwrap_or(0);
    if w==0||h==0||w>MAX_SIDE||h>MAX_SIDE||rows.iter().any(|r|r.len()!=w){return Err("invalid_map_dimensions");}
    let mut start=None;let mut end=None;let mut open=Vec::with_capacity(w*h);
    for (z,row) in rows.iter().enumerate(){for(x,c)in row.bytes().enumerate(){
        match c {
            b'.'=>open.push(true), b'#'=>open.push(false),
            b'S'=>{if start.replace(Point::new(x,z)).is_some(){return Err("multiple_starts");}open.push(true);},
            b'G'=>{if end.replace(Point::new(x,z)).is_some(){return Err("multiple_goals");}open.push(true);},
            _=>return Err("invalid_map_character"),
        }
    }}
    let s=start.ok_or("missing_start")?;let g=end.ok_or("missing_goal")?;
    let m=LocalMap::new(w,h,open).map_err(|_|"invalid_map")?;
    match route(&m,s,g,BUDGET) {
        Ok(p)=>{
            let points=p.points.iter().map(|v|format!("[{},{}]",v.x,v.z)).collect::<Vec<_>>().join(",");
            Ok(format!("{{\"schema\":1,\"status\":\"ok\",\"width\":{w},\"height\":{h},\"length\":{:.12},\"expanded\":{},\"points\":[{}]}}",p.length,p.expanded,points))
        },
        Err(Error::NoRoute)=>Ok(format!("{{\"schema\":1,\"status\":\"no_route\",\"width\":{w},\"height\":{h},\"points\":[]}}")),
        Err(Error::Budget)=>Ok(format!("{{\"schema\":1,\"status\":\"budget\",\"width\":{w},\"height\":{h},\"points\":[]}}")),
        Err(_)=>Err("unexpected_map_error")
    }
}
fn main(){
    let mut bytes=Vec::new();
    let result=io::stdin().lock().take(MAX_INPUT+1).read_to_end(&mut bytes).map_err(|_|"read_error")
      .and_then(|_|if bytes.len() as u64>MAX_INPUT{Err("input_too_large")}else{Ok(())})
      .and_then(|_|std::str::from_utf8(&bytes).map_err(|_|"invalid_encoding"))
      .and_then(run);
    match result{Ok(r)=>println!("{r}"),Err(e)=>{eprintln!("{e}");std::process::exit(2);}}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn good(){let r=run("S..\n..G\n").unwrap();assert!(r.contains("\"status\":\"ok\""));assert!(r.contains("[0,0]"));assert!(r.ends_with("[2,1]]}"));}
    #[test]fn no_route(){assert!(run("S#\n#G").unwrap().contains("no_route"));}
    #[test]fn repeated_marks(){assert_eq!(run("SSG"),Err("multiple_starts"));assert_eq!(run("SGG"),Err("multiple_goals"));}
    #[test]fn malformed(){assert_eq!(run("SG\n."),Err("invalid_map_dimensions"));assert_eq!(run("S G"),Err("invalid_map_character"));assert_eq!(run("..G"),Err("missing_start"));assert_eq!(run("S.."),Err("missing_goal"));}
    #[test]fn maximum(){assert!(run(&("S".to_owned()+&".".repeat(126)+"G")).is_ok());assert_eq!(run(&("S".to_owned()+&".".repeat(127)+"G")),Err("invalid_map_dimensions"));}
}
