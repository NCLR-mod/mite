// Ender Dragon survival rules. Kept independent of host event dispatch.
pub const TARGET_HP:f64=1250.;
pub const FRENZY_HP:f32=150.;
pub const WEAKNESS_INTERVAL:i64=1200;
pub const WEAKNESS_TICKS:i32=600;
pub const SLOW_TICKS:i32=300;
pub const WITHER_TICKS:i32=200;
pub fn immune_arrow(hp:f32,max:f32)->bool{hp>0.&&max>0.&&hp<max*0.30}
pub fn incoming(hp:f32,amount:f32)->f32{
    if hp>0.&&hp<FRENZY_HP{amount*0.8}else{amount}
}
pub fn contact(hp:f32,amount:f32)->f32{
    amount.max(if hp>0.&&hp<FRENZY_HP{28.}else{20.})
}
pub fn weakness(hp:f32,max:f32)->bool{hp>0.&&max>0.&&hp<max*0.5}
pub fn migrate_hp(old:f32,old_max:f32,new_max:f32,fresh:bool)->f32{
    if old<=0.||!old.is_finite()||!new_max.is_finite()||new_max<=0.{return old}
    if fresh{new_max}else if old_max.is_finite()&&old_max>0.{(old/old_max).clamp(0.,1.)*new_max}else{old.min(new_max)}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn phases(){
    assert!(!immune_arrow(375.,1250.));assert!(immune_arrow(374.,1250.));
    assert!(!immune_arrow(0.,1250.));assert!(!weakness(625.,1250.));
    assert!(weakness(624.,1250.));assert!(!weakness(0.,1250.));
    assert_eq!(incoming(150.,10.),10.);assert_eq!(incoming(149.,10.),8.);
    assert_eq!(contact(150.,10.),20.);assert_eq!(contact(149.,10.),28.);
 }
 #[test]fn loaded_world_no_free_heal(){
    assert_eq!(migrate_hp(200.,200.,1024.,true),1024.);
    assert_eq!(migrate_hp(100.,200.,1024.,false),512.);
    assert_eq!(migrate_hp(0.,200.,1024.,false),0.);
    assert_eq!(migrate_hp(100.,1024.,1024.,false),100.);
 }
}
