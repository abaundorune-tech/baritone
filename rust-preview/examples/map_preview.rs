// SPDX-License-Identifier: LGPL-3.0-or-later
// Demonstration of the offline floor-plan renderer using fictional fixtures.
use baritone_offline_preview::preview::{LocalMap, Point, route};
fn main(){
    let rows=["............","...###......","......#.....","......#.....","......#.....","............"];
    let mut out:Vec<Vec<char>>=rows.iter().map(|r|r.chars().collect()).collect();
    let map=LocalMap::new(rows[0].len(),rows.len(),rows.iter().flat_map(|r|r.bytes().map(|b|b==b'.')).collect()).unwrap();
    let start=Point::new(1,1);let goal=Point::new(10,4);
    let result=route(&map,start,goal,128).expect("demo map must have a route");
    for i in &result.points {out[i.z][i.x]='*';}
    out[start.z][start.x]='S';out[goal.z][goal.x]='G';
    for row in out {println!("{}",row.iter().collect::<String>());}
    println!("Length: {:.3}; visited: {}",result.length,result.expanded);
}
