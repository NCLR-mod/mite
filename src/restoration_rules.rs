// Independent coordinate and Nether balance rules.
pub fn crop_key(pos:[i32;3])->([i32;2],i32){
    ([pos[0].div_euclid(16),pos[2].div_euclid(16)],
     pos[1].saturating_mul(256)+pos[0].rem_euclid(16)*16+pos[2].rem_euclid(16))
}
pub fn insert_mark(marks:&mut Vec<i32>,key:i32)->bool{
    match marks.binary_search(&key){
        Ok(_)=>false,
        Err(i) if marks.len()<2048=>{marks.insert(i,key);true},
        _=>false,
    }
}
pub fn remove_mark(marks:&mut Vec<i32>,key:i32)->bool{
    if let Ok(i)=marks.binary_search(&key){marks.remove(i);true}else{false}
}
pub fn elite(roll:u64)->bool{roll%40==0}
pub fn aura(day:i64,roll:u64)->Option<(i32,i32,i32,i32)>{
    if day<=128{return None}
    let d=day.min(366);
    Some((40+(d/32*10) as i32,(roll%((d-96)/96).max(1) as u64) as i32,
        (d/32*10) as i32,((roll>>32)%((d-128)/96).max(1) as u64) as i32))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn coordinates_and_removal(){
    assert_eq!(crop_key([-1,-64,-1]),([-1,-1],-16129));
    assert_ne!(crop_key([0,0,0]),crop_key([16,0,0]));
    let mut v=vec![];assert!(insert_mark(&mut v,-1));assert!(insert_mark(&mut v,9));
    assert!(!insert_mark(&mut v,9));assert!(remove_mark(&mut v,-1));assert_eq!(v,vec![9]);
    assert!(!remove_mark(&mut v,-1));
 }
 #[test]fn probability_and_aura(){
    assert_eq!((0..400).filter(|r|elite(*r)).count(),10);
    assert_eq!(aura(128,0),None);assert_eq!(aura(129,0),Some((80,0,40,0)));
    assert_eq!(aura(200,0),Some((100,0,60,0)));
 }
}
