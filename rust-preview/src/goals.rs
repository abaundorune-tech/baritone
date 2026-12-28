// SPDX-License-Identifier: LGPL-3.0-or-later
// This file is a modified Rust translation of Baritone's GoalXZ, GoalBlock,
// GoalYLevel, GoalNear, GoalComposite and ActionCosts (2026-12-28).
// Original authors: leijurv, avecowa and Baritone contributors.
// https://github.com/cabaletta/baritone
// See PORT-NOTICE.md for the exact source commit and blob identifiers.
// Provided without warranty under the LGPL-3.0-or-later.
use std::f64::consts::SQRT_2;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Pos { pub x: i32, pub y: i32, pub z: i32 }
impl Pos { pub const fn new(x:i32,y:i32,z:i32)->Self { Self{x,y,z} } }
fn diff(a:i32,b:i32)->i64 { i64::from(a)-i64::from(b) }

/// Equivalent to GoalXZ.calculate for finite, valid cost scale.
/// Widened differences avoid Java i32 subtraction overflow.
pub fn octile(dx:i64,dz:i64,scale:f64)->f64 {
    let (x,z)= (dx.unsigned_abs() as f64, dz.unsigned_abs() as f64);
    (x.min(z)*SQRT_2 + (x-z).abs())*scale
}
pub const WALK_ONE_BLOCK_COST:f64=20.0/4.317;

fn velocity(ticks:i32)->f64 { (0.98_f64.powi(ticks)-1.0)*-3.92 }
/// Original ActionCosts fall model, used for the original goal heuristic.
/// This private helper receives only fixed, small positive distances.
fn distance_to_ticks(mut distance:f64)->f64 {
    if distance == 0.0 { return 0.0; }
    let mut ticks=0;
    loop {
        let fall=velocity(ticks);
        if distance <= fall { return ticks as f64 + distance/fall; }
        distance-=fall; ticks+=1;
    }
}
fn vertical(goal_y:i32,y:i32)->f64 {
    let dy=diff(y,goal_y);
    if dy>0 { distance_to_ticks(2.0)/2.0*dy as f64 }
    else if dy<0 { (distance_to_ticks(1.25)-distance_to_ticks(0.25))*(-dy) as f64 }
    else { 0.0 }
}

#[derive(Clone,Debug,Eq,PartialEq)]
pub enum Goal {
    Xz { x:i32,z:i32 },
    Block(Pos),
    YLevel(i32),
    Near { center:Pos, radius:u32 },
    Any(Vec<Goal>),
}
impl Goal {
    pub fn contains(&self,p:Pos)->bool {
        match self {
            Self::Xz{x,z}=>p.x==*x && p.z==*z,
            Self::Block(q)=>p==*q,
            Self::YLevel(y)=>p.y==*y,
            Self::Near{center:q,radius:r}=>{
                // u128 prevents overflow even for opposite i32 extrema.
                let sq=|a,b| { let d=diff(a,b).unsigned_abs() as u128; d*d };
                sq(p.x,q.x)+sq(p.y,q.y)+sq(p.z,q.z)<=u128::from(*r).pow(2)
            },
            Self::Any(goals)=>goals.iter().any(|g|g.contains(p)),
        }
    }

    /// Baritone's original point heuristic; Near intentionally retains
    /// upstream's distance to its center. Not guaranteed admissible for
    /// arbitrary movement graphs. Offline preview uses a distinct bound.
    /// Invalid scale or empty composite -> None instead of invalid cost.
    pub fn heuristic(&self,p:Pos,scale:f64)->Option<f64> {
        if !scale.is_finite() || scale<0.0 { return None; }
        let b=|q:Pos| vertical(q.y,p.y)+octile(diff(p.x,q.x),diff(p.z,q.z),scale);
        let h=match self {
            Self::Xz{x,z}=>octile(diff(p.x,*x),diff(p.z,*z),scale),
            Self::Block(q)=>b(*q),
            Self::YLevel(y)=>vertical(*y,p.y),
            Self::Near{center,..}=>b(*center),
            Self::Any(goals)=>goals.iter().filter_map(|g|g.heuristic(p,scale)).reduce(f64::min)?,
        };
        h.is_finite().then_some(h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a:f64,b:f64) { assert!((a-b).abs()<1e-9, "{a} vs {b}"); }
    #[test] fn xz_ignores_height_and_matches_octile(){
        let goal=Goal::Xz{x:10,z:20};
        assert!(goal.contains(Pos::new(10,-100,20)));
        close(goal.heuristic(Pos::new(8,7,19),1.0).unwrap(),1.0+SQRT_2);
    }
    #[test] fn octile_symmetry() {
        for x in -50..50 { for z in -50..50 {
            close(octile(x,z,1.0),octile(z,-x,1.0));
        }}
    }
    #[test] fn block_includes_vertical(){
        let goal=Goal::Block(Pos::new(4,9,8));
        assert!(!goal.contains(Pos::new(4,8,8)));
        assert!(goal.contains(Pos::new(4,9,8)));
        let up=goal.heuristic(Pos::new(4,8,8),1.0).unwrap();
        let down=goal.heuristic(Pos::new(4,10,8),1.0).unwrap();
        close(up, distance_to_ticks(1.25)-distance_to_ticks(0.25));
        close(down, distance_to_ticks(2.0)/2.0);
    }
    #[test] fn near_radius_and_overflow(){
        let goal=Goal::Near{center:Pos::new(0,0,0),radius:5};
        assert!(goal.contains(Pos::new(3,4,0)));
        assert!(!goal.contains(Pos::new(3,4,1)));
        assert!(!Goal::Near{center:Pos::new(i32::MIN,i32::MIN,i32::MIN),radius:1}
            .contains(Pos::new(i32::MAX,i32::MAX,i32::MAX)));
    }
    #[test] fn composite_selects_min(){
        let p=Pos::new(0,0,0);
        let goal=Goal::Any(vec![Goal::Xz{x:3,z:4},Goal::Xz{x:1,z:1}]);
        close(goal.heuristic(p,1.0).unwrap(),SQRT_2);
        assert!(goal.contains(Pos::new(1,50,1)));
        assert!(Goal::Any(vec![]).heuristic(p,1.0).is_none());
    }
    #[test] fn invalid_and_extreme_values(){
        let goal=Goal::Xz{x:i32::MIN,z:i32::MIN};
        let p=Pos::new(i32::MAX,0,i32::MAX);
        assert!(goal.heuristic(p,1.0).unwrap()>6e9);
        for scale in [f64::NAN,f64::INFINITY,-1.0] { assert!(goal.heuristic(p,scale).is_none()); }
    }
    #[test] fn y_level_exact(){
        let g=Goal::YLevel(64);
        assert!(g.contains(Pos::new(100,64,-10)));
        assert!(!g.contains(Pos::new(0,63,0)));
        close(g.heuristic(Pos::new(100,64,-10),1.0).unwrap(),0.0);
    }
}
