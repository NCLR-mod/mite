pub const NAMES:[&str;7]=["持久","弹射物保护","爆炸保护","火焰保护","保护","稳定","神圣"];
pub const KEYS:[&str;7]=["durability_modifier","projectile_protection_modifier","explosion_protection_modifier","fire_protection_modifier","protection_modifier","steady_modifier","blessed_modifier"];
const WEIGHTS:[u32;7]=[20,7,7,7,5,8,8];
pub const VALUES:[f32;7]=[0.1,0.5,0.5,0.5,0.25,0.15,1.0];
pub fn trunk(k:&str)->bool{k.ends_with("_chestplate")||k.ends_with("_leggings")}
pub fn solid(k:&str)->bool{
 ["minecraft:iron_","minecraft:copper_","mite:iron_","mite:copper_",
   "mite:silver_","mite:ancient_metal_","mite:mithril_","mite:adamantium_"].into_iter().any(|s|k.starts_with(s))&&!k.contains("chainmail")
}
pub fn protected(k:&str)->bool{
 matches!(k,"minecraft:protection"|"minecraft:fire_protection"|"minecraft:blast_protection"|"minecraft:projectile_protection"|
    "mite:vibranium_protection"|"mite:vibranium_fire_protection")
}
pub fn info(name:&str,slot:usize)->Option<(u32,u32)>{
 let (ns,local)=name.split_once(':')?;
 if !matches!(ns,"minecraft"|"mite"){return None}
 let prefix=local.strip_suffix(["_helmet","_chestplate","_leggings","_boots"].get(slot)?)?;
 let (prot,tier)=match prefix{
   "leather"=>(2,1),"rusted_iron"=>(6,2),"copper"|"silver"=>(7,2),"golden"=>(6,2),
   "chainmail"|"ancient_metal_chainmail"=>(6,3),
   "iron"|"ancient_metal"=>(8,3),"mithril"|"diamond"=>(9,4),
   "adamantium"|"netherite"=>(10,5),"vibranium"=>(15,6),_=>return None,
 };
 Some((prot*[7,10,9,6][slot],tier*3))
}
#[derive(Clone,Copy,Default,PartialEq,Eq,Debug)]
pub struct Progress {pub level:u32,pub xp:u32,pub perks:[u8;7]}
impl Progress {
 pub fn add(&mut self,n:u32,base:u32,max:u32,seed:u64)->Option<usize>{
   if self.level>=max{return None}
   self.xp=self.xp.saturating_add(n);
   if self.xp<base*(self.level+1){return None}
   self.level+=1;self.xp=0;
   let unlocked=|i|!(1..=4).contains(&i)||(1..=4).all(|other|other==i||self.perks[other]==0);
   let total=(0..7).filter(|i|unlocked(*i)).map(|i|WEIGHTS[i]).sum::<u32>();
   let mut roll=(seed%u64::from(total)) as u32;
   for i in 0..7{
     if !unlocked(i){continue}
     if roll<WEIGHTS[i]{self.perks[i]=self.perks[i].saturating_add(1);return Some(i)}
     roll-=WEIGHTS[i];
   }
   None
 }
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn armor_slots_materials(){
  assert_eq!(info("mite:vibranium_chestplate",1),Some((150,18)));
  assert_eq!(info("mite:ancient_metal_chainmail_leggings",2),Some((54,9)));
  assert_eq!(info("mite:ancient_metal_chainmail_leggings",3),None);
  assert!(solid("mite:ancient_metal_leggings"));
  assert!(solid("mite:mithril_chestplate"));assert!(solid("mite:adamantium_boots"));
  assert_eq!(info("mite:mithril_helmet",0),Some((63,12)));assert_eq!(info("mite:adamantium_chestplate",1),Some((100,15)));
  for k in ["mite:vibranium_boots","minecraft:golden_leggings","mite:ancient_metal_chainmail_leggings"]{assert!(!solid(k));}
 }
 #[test]fn weighted_gain_and_exclusive_protections(){
  for (lo,hi,i) in [(0,20,0),(20,27,1),(27,34,2),(34,41,3),(41,46,4),(46,54,5),(54,62,6)]{
   for roll in lo..hi{
    let mut p=Progress::default();
    assert_eq!(p.add(69,70,9,roll),None);
    assert_eq!(p.add(1,70,9,roll),Some(i));
    assert_eq!(p.level,1);assert_eq!(p.xp,0);assert_eq!(p.perks[i],1);
    for s in 0..100 {let mut copy=p;copy.add(1000,70,9,s);
     assert!(copy.perks[1..=4].iter().filter(|v|**v>0).count()<=1);}
   }
  }
  let mut p=Progress{level:3,..Default::default()};
  assert_eq!(p.add(900,7,3,5),None);
 }
}

