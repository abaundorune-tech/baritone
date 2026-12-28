// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read-only local floor-plan visualization. It only returns points on a
//! finite, caller-supplied map. No live world, game session or control APIs.
use crate::goals::octile;
use std::{cmp::Ordering, collections::BinaryHeap};

#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub struct Point { pub x:usize, pub z:usize }
impl Point { pub const fn new(x:usize,z:usize)->Self { Self{x,z} } }

#[derive(Debug,Eq,PartialEq)]
pub enum Error { InvalidMap, OutsideMap, Blocked, Budget, NoRoute }
const MAX_CELLS:usize=262_144;
pub struct LocalMap { w:usize,h:usize,open:Vec<bool> }
impl LocalMap {
    pub fn new(w:usize,h:usize,open:Vec<bool>)->Result<Self,Error> {
        if w==0 || h==0 || w.checked_mul(h)!=Some(open.len()) || open.len()>MAX_CELLS {
            return Err(Error::InvalidMap)
        }
        Ok(Self{w,h,open})
    }
    fn index(&self,p:Point)->Option<usize>{
        (p.x<self.w&&p.z<self.h).then(||p.z*self.w+p.x)
    }
    fn point(&self,i:usize)->Point { Point::new(i%self.w,i/self.w) }
    fn pass(&self,p:Point)->bool { self.index(p).is_some_and(|i|self.open[i]) }
    fn adjacent(&self,p:Point)->impl Iterator<Item=(usize,f64)>+'_ {
        (-1isize..=1).flat_map(|dz|(-1isize..=1).map(move|dx|(dx,dz))).filter_map(move|(dx,dz)|{
            if dx==0&&dz==0 {return None;}
            let x=p.x.checked_add_signed(dx)?;
            let z=p.z.checked_add_signed(dz)?;
            let q=Point::new(x,z);
            if !self.pass(q) {return None;}
            let diagonal=dx!=0&&dz!=0;
            if diagonal && (!self.pass(Point::new(x,p.z)) || !self.pass(Point::new(p.x,z))) {
                return None;
            }
            Some((self.index(q)?,if diagonal {std::f64::consts::SQRT_2}else{1.0}))
        })
    }
}

#[derive(Clone,Copy,Debug)]
struct Entry { i:usize,g:f64,f:f64 }
impl Eq for Entry {}
impl PartialEq for Entry { fn eq(&self,o:&Self)->bool {self.cmp(o)==Ordering::Equal} }
impl Ord for Entry {
    fn cmp(&self,o:&Self)->Ordering {
        o.f.total_cmp(&self.f).then_with(||o.g.total_cmp(&self.g)).then_with(||o.i.cmp(&self.i))
    }
}
impl PartialOrd for Entry { fn partial_cmp(&self,o:&Self)->Option<Ordering>{Some(self.cmp(o))} }

#[derive(Debug,PartialEq)]
pub struct Preview { pub points:Vec<Point>,pub length:f64,pub expanded:usize }
/// A bounded A* preview on a static 2D walkable map. No movement is executed.
/// The Baritone octile formula at scale 1 is admissible for this graph.
pub fn route(map:&LocalMap,start:Point,end:Point,budget:usize)->Result<Preview,Error> {
    let s=map.index(start).ok_or(Error::OutsideMap)?;
    let t=map.index(end).ok_or(Error::OutsideMap)?;
    if !map.open[s]||!map.open[t] {return Err(Error::Blocked);}
    if s==t {return Ok(Preview{points:vec![start],length:0.0,expanded:0});}
    let mut heap=BinaryHeap::new();let mut best=vec![f64::INFINITY;map.open.len()];
    let mut parent=vec![None;map.open.len()];let mut expanded=0;
    let h=|i| {let p=map.point(i);octile(p.x as i64-end.x as i64,p.z as i64-end.z as i64,1.0)};
    best[s]=0.0;heap.push(Entry{i:s,g:0.0,f:h(s)});
    while let Some(Entry{i,g,..})=heap.pop(){
        if g>best[i] {continue;}
        if i==t {
            let mut points=vec![end];let mut u=t;
            while u!=s {u=parent[u].ok_or(Error::NoRoute)?;points.push(map.point(u));}
            points.reverse();
            return Ok(Preview{points,length:g,expanded});
        }
        if expanded>=budget {return Err(Error::Budget);}
        expanded+=1;
        for (j,cost) in map.adjacent(map.point(i)){
            let ng=g+cost;
            if ng<best[j] {best[j]=ng;parent[j]=Some(i);heap.push(Entry{i:j,g:ng,f:ng+h(j)});}
        }
    }
    Err(Error::NoRoute)
}
#[cfg(test)]
mod tests{
    use super::*;
    fn map(rows:&[&str])->LocalMap{
        let w=rows[0].len();assert!(rows.iter().all(|r|r.len()==w));
        LocalMap::new(w,rows.len(),rows.iter().flat_map(|r|r.bytes().map(|b|b==b'.')).collect()).unwrap()
    }
    #[test]fn diagonal(){let m=map(&["...","...","..."]);let r=route(&m,Point::new(0,0),Point::new(2,2),99).unwrap();assert_eq!(r.points.len(),3);assert!((r.length-2.0*std::f64::consts::SQRT_2).abs()<1e-9);}
    #[test]fn around_wall(){let m=map(&[".#.","...","..."]);let r=route(&m,Point::new(0,0),Point::new(2,0),99).unwrap();assert_eq!(r.length,4.0);assert!(r.points.iter().all(|&p|m.pass(p)));}
    #[test]fn no_corner_cut(){let m=map(&[".#","#."]);assert_eq!(route(&m,Point::new(0,0),Point::new(1,1),99),Err(Error::NoRoute));}
    #[test]fn capped(){let m=map(&["...."]);assert_eq!(route(&m,Point::new(0,0),Point::new(3,0),1),Err(Error::Budget));}
    #[test]fn blocked(){let m=map(&[".#"]);assert_eq!(route(&m,Point::new(0,0),Point::new(1,0),10),Err(Error::Blocked));}
    #[test]fn outside(){let m=map(&["."]);assert_eq!(route(&m,Point::new(usize::MAX,0),Point::new(0,0),10),Err(Error::OutsideMap));}
    #[test]fn invalid_map(){assert!(matches!(LocalMap::new(usize::MAX,2,vec![]),Err(Error::InvalidMap)));assert!(matches!(LocalMap::new(2,2,vec![true]),Err(Error::InvalidMap)));}
    #[test]fn equal_endpoints(){let m=map(&["."]);assert_eq!(route(&m,Point::new(0,0),Point::new(0,0),0).unwrap().length,0.0);}
    #[test]fn deterministic(){
        let m=map(&[".....","..#..","....."]);
        let a=route(&m,Point::new(0,1),Point::new(4,1),99).unwrap();
        for _ in 0..30 {assert_eq!(a,route(&m,Point::new(0,1),Point::new(4,1),99).unwrap());}
    }
}
