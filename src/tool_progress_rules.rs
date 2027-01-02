// Tool proficiency math is independent of the host so it can be tested on CI.
pub const NAMES:[&str;5]=["急速","喜水","耐久","锋利","织网"];
pub const KEYS:[&str;5]=["efficiency_modifier","aquadynamic_modifier","durability_modifier","damage_modifier","slowdown_modifier"];
pub const CAPS:[u8;5]=[10,5,10,5,5];
const WEIGHTS:[u32;5]=[10,5,20,10,5];

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Tool { pub max:u32, pub weapon:bool }
pub fn tool(id:&str)->Option<Tool>{
    let k=id.strip_prefix("mite:")?;
    let (material,kind)=["ancient_metal","rusted_iron","adamantium","vibranium","obsidian","mithril",
        "copper","silver","flint","iron","gold"].into_iter().find_map(|m|k.strip_prefix(m).and_then(|s|s.strip_prefix('_')).map(|s|(m,s)))?;
    if !matches!(kind,"war_hammer"|"battle_axe"|"pickaxe"|"mattock"|"hatchet"|"shovel"|"shears"|"scythe"|"dagger"|"sword"|"knife"|"axe"|"hoe"){return None}
    let tier=match material{"flint"|"obsidian"|"rusted_iron"=>1,"copper"|"silver"|"gold"=>2,"iron"=>3,
        "ancient_metal"|"mithril"=>4,"adamantium"=>5,"vibranium"=>6,_=>return None};
    Some(Tool{max:tier*4,weapon:matches!(kind,"sword"|"dagger"|"war_hammer"|"battle_axe")})
}
impl Tool { pub fn cost(self,level:u32)->u32{(if self.weapon{200}else{100})*(level.min(self.max)+1)} }
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq)]
pub struct Progress { pub level:u32,pub xp:u32,pub perks:[u8;5] }
impl Progress{
    pub fn add(&mut self,tool:Tool,amount:u32,seed:u64)->Option<Option<usize>>{
        if self.level>=tool.max||amount==0{return None}
        self.xp=self.xp.saturating_add(amount);
        if self.xp<tool.cost(self.level){return None}
        // Original progression resets overflow on a level-up.
        self.level+=1;self.xp=0;
        let current=self.perks;
        let applies=|i:usize|current[i]<CAPS[i]&&(i==2||if tool.weapon{i>=3}else{i<2});
        let total=(0..5).filter(|&i|applies(i)).map(|i|WEIGHTS[i]).sum::<u32>();
        if total==0{return Some(None)}
        let mut roll=(seed%u64::from(total)) as u32;
        for i in 0..5{if !applies(i){continue}if roll<WEIGHTS[i]{self.perks[i]+=1;return Some(Some(i))}roll-=WEIGHTS[i];}
        Some(None)
    }
}
pub fn mining_bonus(perks:[u8;5],wet:bool)->f32{0.25*f32::from(perks[0].min(CAPS[0]))+if wet{1.25*f32::from(perks[1].min(CAPS[1]))}else{0.}}
pub fn durability(level:u8)->f32{(1.-0.1*f32::from(level.min(CAPS[2]))).max(0.)}
pub fn health_xp(damage:f32,remaining:f32)->u32{
    if !damage.is_finite()||!remaining.is_finite(){return 0}
    damage.min(remaining).max(0.).floor() as u32
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn tiers_and_thresholds(){
    let t=tool("mite:flint_hatchet").unwrap();assert_eq!(t.max,4);assert_eq!(t.cost(0),100);
    let w=tool("mite:vibranium_sword").unwrap();assert_eq!(w.max,24);assert_eq!(w.cost(0),200);
    assert_eq!(tool("mite:ancient_metal_pickaxe").unwrap().max,16);
    assert!(tool("mite:vibranium_bow").is_none());assert!(tool("minecraft:iron_pickaxe").is_none());
    let mut p=Progress::default();assert_eq!(p.add(t,99,0),None);assert_eq!(p.add(t,25,0),Some(Some(0)));assert_eq!((p.level,p.xp),(1,0));
 }
 #[test]fn weighted_caps_and_no_panics(){
    let w=tool("mite:vibranium_sword").unwrap();
    for roll in 0..35 {let mut p=Progress::default();let i=p.add(w,200,roll).unwrap().unwrap();assert!(i>=2);assert_eq!(p.perks[0],0);}
    let mut p=Progress{level:20,xp:0,perks:[0,0,10,5,5]};
    assert_eq!(p.add(w,4200,0),Some(None));assert_eq!(p.level,21);
    let mut p=Progress{level:24,..p};assert_eq!(p.add(w,100000,0),None);
 }
 #[test]fn actual_health_only_and_bonuses(){
    assert_eq!(health_xp(12.,3.9),3);assert_eq!(health_xp(0.,50.),0);assert_eq!(health_xp(f32::NAN,20.),0);
    assert_eq!(mining_bonus([2,2,0,0,0],false),0.5);assert_eq!(mining_bonus([2,2,0,0,0],true),3.);
    assert_eq!(durability(10),0.);
 }
}
