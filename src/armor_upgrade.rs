// R196/B0.3.13 armor proficiency: use the original per-piece XP
// thresholds/weights and keep this data separate from enchantments.
use crate::{armor_rules::{self as rules, Progress},mob_progress::{ARMOR,mix}};
use mod_api::*;
use std::{collections::{BTreeMap,BTreeSet},sync::Mutex};
const DATA:&str="minecraft:custom_data";
const KEY:&str="mite_armor_upgrade";
type Key=(String,u32);
static PLAYERS:Mutex<BTreeMap<u32,ArmorState>>=Mutex::new(BTreeMap::new());
static UNDEAD:Mutex<BTreeSet<Key>>=Mutex::new(BTreeSet::new());
#[derive(Clone)]
struct Piece {item:ItemKey,state:Progress}
#[derive(Default)]
struct ArmorState {
    pieces:[Option<Piece>;4], xp:[u32;4], seq:u64, uuid:u128, dim:String,
}
fn root(s:&ItemStack)->Option<&Compound>{
 match s.components()?.as_nbt().get(&DATA.into())?{
    Tag::Compound(n)=>Some(n), _=>None,
 }
}
fn uint(c:&Compound,k:&str,max:u32)->u32{
 if let Some(Tag::Int(v))=c.get(&k.into()){(*v).max(0) as u32}else{0}.min(max)
}
fn data(s:&ItemStack)->Progress{
 let Some(r)=root(s)else{return Progress::default()};
 let Some(Tag::Compound(c))=r.get(&KEY.into())else{return Progress::default()};
 Progress{level:uint(c,"level",18),xp:uint(c,"xp",10000),perks:std::array::from_fn(|i|uint(c,rules::KEYS[i],18) as u8)}
}
fn update(s:&mut ItemStack,p:Progress)->bool{
 let mut n=Compound::new();
 n.insert("level".into(),Tag::Int(p.level as i32));
 n.insert("xp".into(),Tag::Int(p.xp as i32));
 for (i,&lvl) in p.perks.iter().enumerate(){if lvl>0{n.insert(rules::KEYS[i].into(),Tag::Int(lvl as i32));}}
 let mut r=root(s).cloned().unwrap_or_default();r.insert(KEY.into(),Tag::Compound(n));
 let mut patch=Compound::new();patch.insert(DATA.into(),Tag::Compound(r));
 // 同步为真正的附魔条目：获得附魔光效，并出现在物品附魔列表中。
 let mut levels=match s.components().and_then(|c|match c.as_nbt().get(&"minecraft:enchantments".into()){Some(Tag::Compound(e))=>Some(e.clone()),_=>None}){
   Some(e)=>e,None=>Compound::new(),
 };
 for (i,id) in rules::KEYS.iter().enumerate(){
   let k=format!("mite:armor_{id}");
   if p.perks[i]>0{levels.insert(k.as_str().into(),Tag::Int(i32::from(p.perks[i])));}else{levels.remove(&k.as_str().into());}
 }
 if !levels.is_empty(){patch.insert("minecraft:enchantments".into(),Tag::Compound(levels));}
 s.apply_components(&patch).is_ok()
}
pub fn register(r:&mut dyn Registrar){
 // Every relevant armor item has one explicit handler; no double dispatch
 // if a piece is in more than one vanilla tag. Modern standalone armor
 // substitutes use the closest original material progression.
 let sets=[
    ("minecraft", &["leather","copper","golden","chainmail","iron","diamond","netherite"][..]),
    ("mite", &["rusted_iron","ancient_metal_chainmail","ancient_metal","vibranium","iron","copper","mithril","adamantium"][..]),
 ];
 for (ns,sets) in sets {
    for material in sets {for (_,part) in ARMOR {
       let k=r.item_key(&format!("{ns}:{material}_{part}"));r.item_part(k,ArmorPart);
    }}
 }
}
struct ArmorPart;
#[mod_api::horizon_part]
impl ItemPart for ArmorPart{
 fn tooltip(&self,h:&dyn ClientHost,e:&mut TooltipEvent<'_>){
   let item=e.stack.item().id(h);
   let Some((base,max))=(0..4).find_map(|i|rules::info(&item,i))else{return};
   let p=data(e.stack);
   let info=if p.level>=max{format!("装备等级 {}（已满级）",max)}else{
     format!("装备等级 {}/{} · 经验 {}/{}",p.level,max,p.xp,base*(p.level+1))
   };
   e.lines.push((Text::literal(info),0xffd2b475));
 }
 fn damage_item(&self,h:&mut dyn ServerHost,e:&mut DamageItemEvent<'_>)->Flow{
   let p=data(e.stack);
   if p.perks[0]==0||e.amount<=0{return Flow::Continue}
   let Some(ent)=e.entity else{return Flow::Continue};
   let Some(kind)=ent.entity().kind(h)else{return Flow::Continue};
   if kind.id(h)!="minecraft:player"{return Flow::Continue}
   e.amount=(e.amount as f32*(1.-rules::VALUES[0]*f32::from(p.perks[0])).max(0.)).floor().max(1.) as i32;
   Flow::Continue
 }
}
pub fn tick(h:&mut dyn ServerHost,p:PlayerRef){
 let dim=h.dimension().to_string();let id=p.entity().id();let who=p.uuid();
 let key=id;
 let old=PLAYERS.lock().ok().and_then(|mut m|m.remove(&key)).filter(|p|p.uuid==who);
 if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return}
 let Some(l)=h.living(p.entity())else{return};
 let mut next=ArmorState::default();next.uuid=who;next.dim=dim;
 let time=h.level(&next.dim).and_then(|l|l.game_time(h)).unwrap_or(0) as u64;
 for (i,(slot,_)) in ARMOR.into_iter().enumerate(){
    let Some(mut s)=l.equipment(h,slot)else{continue};
    let item=s.item();
    let Some((base,max))=rules::info(&item.id(h),i)else{continue};
    let previous=data(&s);
    let mut current=previous;
    if let Some(o)=old.as_ref() && o.xp[i]>0 && o.pieces[i].as_ref().is_some_and(|a|a.item==item&&a.state==previous){
       let seed=mix(time.rotate_left(19)^who as u64^o.seq.rotate_left(23)^i as u64);
       let won=current.add(o.xp[i],base,max,seed);
       if current!=previous{
          if update(&mut s,current)&&l.set_equipment(h,slot,Some(s)).ok()==Some(true){
             if let Some(k)=won{
                 let _=p.action_bar(h,Text::literal(format!("装备等级 {} · {} {}",current.level,rules::NAMES[k],current.perks[k])));
             }
          }else{current=previous;}
       }
    }
    next.pieces[i]=Some(Piece{item,state:current});
 }
 if next.pieces.iter().any(Option::is_some)&&let Ok(mut m)=PLAYERS.lock()&&m.len()<1024{
    next.seq=old.map_or(0,|o|o.seq);m.insert(key,next);
 }
}
fn player_key(_level:&dyn LevelHost,kind:&str,id:i32)->Option<u32>{
 if kind!="minecraft:player"||id<0{return None}
 Some(id as u32)
}
fn qualifies_for_armor(kind:&str)->bool{
 !matches!(kind,"minecraft:out_of_world"|"minecraft:generic_kill"|"minecraft:starve"|
     "minecraft:drown"|"minecraft:in_wall"|"minecraft:freeze"|"minecraft:fall"|"minecraft:fly_into_wall"|
     "minecraft:wither"|"minecraft:magic"|"minecraft:indirect_magic"|"minecraft:sonic_boom")
}
fn category(kind:&str)->Option<usize>{
 match kind{
  "minecraft:in_fire"|"minecraft:on_fire"|"minecraft:lava"|"minecraft:hot_floor"|
  "minecraft:fireball"|"minecraft:unattributed_fireball"=>Some(3),
  "minecraft:explosion"|"minecraft:player_explosion"|"minecraft:fireworks"|"minecraft:bad_respawn_point"=>Some(2),
  "minecraft:arrow"|"minecraft:trident"|"minecraft:spear"|"minecraft:mob_projectile"|
  "minecraft:thrown"|"minecraft:wind_charge"=>Some(1),
  _=>None
 }
}
pub fn mitigate(level:&dyn LevelHost,e:&mut LivingDamagePreEvent<'_>){
 if !qualifies_for_armor(e.source.damage_type){return}
 let Some(key)=player_key(level,e.kind,e.entity)else{return};
 
 let kind=category(e.source.damage_type);
 let Some(reduce)=PLAYERS.lock().ok().and_then(|m|m.get(&key).map(|a|{
 let undead=e.source.causing>0&&UNDEAD.lock().is_ok_and(|s|s.contains(&(a.dim.clone(),e.source.causing as u32)));
 a.pieces.iter().flatten().map(|p|{
      let b=p.state.perks;
      rules::VALUES[4]*f32::from(b[4])
      +kind.map_or(0.,|ix|rules::VALUES[ix]*f32::from(b[ix]))
      +if undead{rules::VALUES[6]*f32::from(b[6])}else{0.}
 }).sum::<f32>()}))else{return};
 if reduce>0.{e.container.set_new_damage((e.container.new_damage()-reduce).max(0.));}
}
pub fn took_damage(level:&dyn LevelHost,e:&LivingDamagePostEvent<'_>){
 if e.source.causing<=0 || !qualifies_for_armor(e.source.damage_type){return}
 let absorbed=e.container.reduction(Reduction::Armor);
 if !absorbed.is_finite()||absorbed<=0.{return}
 let Some(key)=player_key(level,e.kind,e.entity)else{return};
 let Ok(mut m)=PLAYERS.lock()else{return};
 let Some(st)=m.get_mut(&key)else{return};
 let mut total=(absorbed.ceil() as u32).clamp(1,48);
 let mut slots:Vec<_>=st.pieces.iter().enumerate().filter_map(|(i,p)|p.as_ref().map(|_|i)).collect();
 // Pure distribution of the pre-perk armor portion; no awarding XP for
 // falls, self-harm, or armor-bypassing attacks. XP is stored on the item.
 st.seq=st.seq.wrapping_add(1);
 let mut seed=mix(st.uuid as u64^st.seq^(e.source.causing as u64).rotate_left(37));
 while total>0&&!slots.is_empty(){
   let i=slots.swap_remove((seed%slots.len() as u64) as usize);
   let portion=if slots.is_empty(){total}else{1+(seed.rotate_left(7)%u64::from(total)) as u32};
   st.xp[i]=st.xp[i].saturating_add(portion).min(192);
   seed=mix(seed);total-=portion;
 }
}
pub fn knock(level:&dyn LevelHost,e:&mut LivingKnockbackEvent<'_>)->Flow{
 let Some(key)=player_key(level,e.kind,e.entity)else{return Flow::Continue};
 if let Ok(m)=PLAYERS.lock()&&let Some(p)=m.get(&key){
   e.strength*=p.pieces.iter().flatten().fold(1.,|s,a|s*(1.-0.15*f64::from(a.state.perks[5])).max(0.));
 }
 Flow::Continue
}
pub fn entity_join(h:&dyn Host,e:&EntityJoinLevelEvent<'_>){
 let kind=e.kind;
 if !matches!(kind,"mite:revenant"|"mite:ghoul"|"mite:wight"|"mite:shadow"|
   "mite:longdead"|"mite:longdead_guardian"|"mite:bone_lord"|"mite:ancient_bone_lord")&&
    !(kind.starts_with("minecraft:")&&h.entity_type_in_tag(kind,"minecraft:undead")){return}
 if let Ok(mut set)=UNDEAD.lock()&&set.len()<16384{set.insert((e.dimension.into(),e.entity));}
}
pub fn leave(dim:&str,id:u32){
 let key=(dim.into(),id);
 if let Ok(mut m)=PLAYERS.lock()&&m.get(&id).is_some_and(|a|a.dim==dim){m.remove(&id);}
 if let Ok(mut m)=UNDEAD.lock(){m.remove(&key);}
}
pub fn clear(dim:&str){
 if let Ok(mut m)=PLAYERS.lock(){m.retain(|_,x|x.dim!=dim);}
 if let Ok(mut m)=UNDEAD.lock(){m.retain(|(k,_)|k!=dim);}
}

