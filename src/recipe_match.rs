//! Pure recipe-book placement/matching helpers, testable without Horizon.
use std::collections::BTreeMap;

pub fn centered(slots:[Option<Vec<String>>;9])->[Option<Vec<String>>;9]{
    let occupied:Vec<usize>=slots.iter().enumerate().filter_map(|(i,s)|s.as_ref().map(|_|i)).collect();
    if occupied.is_empty(){return slots}
    let x0=occupied.iter().map(|i|i%3).min().unwrap();
    let y0=occupied.iter().map(|i|i/3).min().unwrap();
    let width=occupied.iter().map(|i|i%3).max().unwrap()-x0+1;
    let height=occupied.iter().map(|i|i/3).max().unwrap()-y0+1;
    let dx=usize::from(width==1);let dy=usize::from(height==1);
    let mut out=std::array::from_fn(|_|None);
    for i in occupied{out[(i/3-y0+dy)*3+i%3-x0+dx]=slots[i].clone();}
    out
}

/// Exact bounded bipartite matching: every ingredient cell consumes a distinct unit,
/// including tags/alternatives with overlapping candidate sets. At most nine units
/// of each item are needed; no arbitrary backtracking budget.
pub fn solve_slots(slots:&[Option<Vec<String>>;9],counts:&BTreeMap<String,u32>)->Option<[Option<String>;9]>{
    let required:Vec<usize>=slots.iter().enumerate().filter_map(|(i,x)|x.as_ref().map(|_|i)).collect();
    if required.is_empty(){return None}
    let mut units=Vec::new();
    let mut by_id:BTreeMap<&str,Vec<usize>>=BTreeMap::new();
    for &i in &required{
        for id in slots[i].as_ref()?{
            if by_id.contains_key(id.as_str()){continue}
            let mut ids=Vec::new();
            for _ in 0..counts.get(id).copied().unwrap_or(0).min(9){
                ids.push(units.len());units.push(id.as_str());
            }
            by_id.insert(id.as_str(),ids);
        }
    }
    let edges:Vec<Vec<usize>>=required.iter().map(|&i|slots[i].as_ref().unwrap().iter()
        .flat_map(|id|by_id.get(id.as_str()).into_iter().flatten().copied()).collect()).collect();
    fn assign(cell:usize,edges:&[Vec<usize>],owner:&mut[Option<usize>],seen:&mut[bool])->bool{
        for &unit in &edges[cell]{
            if seen[unit]{continue}
            seen[unit]=true;
            let prev=owner[unit];
            if prev.is_none_or(|previous|assign(previous,edges,owner,seen)){owner[unit]=Some(cell);return true}
        }
        false
    }
    let mut owner=vec![None;units.len()];
    for i in 0..required.len(){if !assign(i,&edges,&mut owner,&mut vec![false;units.len()]){return None}}
    let mut out=std::array::from_fn(|_|None);
    for (unit,cell) in owner.into_iter().enumerate(){if let Some(i)=cell{out[required[i]]=Some(units[unit].to_owned());}}
    Some(out)
}

#[cfg(test)]
mod tests{
    use super::*;
    fn slots(cells:&[&[&str]])->[Option<Vec<String>>;9]{
        std::array::from_fn(|i|cells.get(i).map(|c|c.iter().map(|x|x.to_string()).collect()))
    }
    fn counts(v:&[(&str,u32)])->BTreeMap<String,u32>{v.iter().map(|(s,n)|(s.to_string(),*n)).collect()}
    #[test]
    fn overlapping_tags_require_distinct_units(){
        let s=slots(&[&["oak","birch"],&["oak"]]);
        let got=solve_slots(&s,&counts(&[("oak",1),("birch",1)])).unwrap();
        assert_eq!(got[0].as_deref(),Some("birch"));
        assert_eq!(got[1].as_deref(),Some("oak"));
        assert!(solve_slots(&s,&counts(&[("oak",1)])).is_none());
    }
    #[test]
    fn quantities_and_empty_slots(){
        let s=slots(&[&["iron"],&["iron"],&["iron"]]);
        assert!(solve_slots(&s,&counts(&[("iron",2)])).is_none());
        let out=solve_slots(&s,&counts(&[("iron",3)])).unwrap();
        assert_eq!(out.iter().flatten().count(),3);
        assert!(out[3..].iter().all(Option::is_none));
        assert!(solve_slots(&slots(&[]),&BTreeMap::new()).is_none());
    }
    #[test]
    fn placement_centers_one_column_and_one_cell(){
        let mut s=slots(&[&["stick"]]);s[3]=s[0].clone();
        let out=centered(s);
        assert!(out[1].is_some()&&out[4].is_some()&&out[0].is_none());
        let out=centered(slots(&[&["iron"]]));
        assert!(out[4].is_some()&&out.iter().flatten().count()==1);
    }
}
