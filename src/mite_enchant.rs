use mod_api::*;
use std::{collections::BTreeMap,sync::Mutex};
const REGEN:&str="mite:regeneration";
fn stack_enchantments(s:&ItemStack)->Option<&Compound>{
    let patch=s.components()?.as_nbt();
    let Tag::Compound(e)=patch.get(&"minecraft:enchantments".into())? else{return None};
    Some(match e.get(&"levels".into()){Some(Tag::Compound(l))=>l,_=>e})
}
fn enchant_level(e:&Compound,name:&str)->u32{
    match e.get(&name.into()){
       Some(Tag::Int(n))=>(*n).clamp(0,8) as u32,
       Some(Tag::Short(n))=>(*n).clamp(0,8) as u32,
       _=>0,
    }
}
pub fn stack_level(s:&ItemStack,name:&str)->u32 {
    stack_enchantments(s).map_or(0,|e|enchant_level(e,name))
}
/// 物品是否带有任意附魔（不区分是原版还是模组附魔）。
pub fn any_enchantment(s:&ItemStack)->bool {
    if stack_enchantments(s).is_some_and(|e|!e.is_empty()) { return true; }
    let Some(patch)=s.components().map(|c|c.as_nbt()) else { return false; };
    matches!(patch.get(&"minecraft:stored_enchantments".into()),Some(Tag::Compound(e)) if !e.is_empty())
}
fn cap(s:&ItemStack,id:&str,n:u32)->u32{stack_level(s,id).min(n)}
fn armor(h:&dyn Host,l:LivingRef,slot:EquipmentSlot,name:&str,limit:u32)->u32{
    l.equipment(h,slot).as_ref().map_or(0,|s|cap(s,name,limit))
}
fn survivable(h:&dyn Host,p:PlayerRef)->bool{matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))}
fn now(h:&dyn Host)->i64{h.level(&h.dimension().to_string()).and_then(|l|l.game_time(h)).unwrap_or(0)}
fn entropy(tick:i64,number:u32)->u64{
    let mut x=(tick as u64).rotate_left(21)^(u64::from(number).wrapping_mul(0x9e3779b97f4a7c15));
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x^(x>>27)
}
static EXHAUST:Mutex<BTreeMap<u128,f32>>=Mutex::new(BTreeMap::new());
pub fn pre(h:&mut dyn ServerHost,p:PlayerRef){
    if !survivable(h,p){return}
    let Some(l)=h.living(p.entity())else{return};
    let n=armor(h,l,EquipmentSlot::Chest,"mite:endurance",4);
    if n>0&&let Some(food)=p.food(h)&&let Ok(mut m)=EXHAUST.lock(){
       if m.len()>=1024{m.clear()}
       m.insert(p.uuid(),food.exhaustion);
    }
}
pub fn regen(h:&mut dyn ServerHost,p:PlayerRef,tick:i64){
    if !survivable(h,p){return}
    let Some(l)=h.living(p.entity())else{return};
    if let Some(prev)=EXHAUST.lock().ok().and_then(|mut m|m.remove(&p.uuid())){
       let n=armor(h,l,EquipmentSlot::Chest,"mite:endurance",4);
       if n>0&&let Some(food)=p.food(h) {
          let actual=if food.exhaustion<prev-2.{food.exhaustion+4.}else{food.exhaustion};
          let added=actual-prev;
          if added>0.&&added<4. {
             let _=p.set_exhaustion(h,(food.exhaustion-added*0.2*n as f32).max(0.));
          }
       }
    }
    free_action(h,p,l);
    let n=armor(h,l,EquipmentSlot::Chest,REGEN,5);
    // "Full hunger" follows the MITE food cap (90% of the bar), not a fixed 18 of 20.
    if n==0 || !p.food(h).is_some_and(|f|f.level>=crate::world_rules::regen_threshold(h,p)){return}
    // The original scales natural healing by (1 + n*.5); spare its stock
    // healing and supply only the additional healing at full hunger.
    let period=i64::from(160/n);
    // 按“下次应回血时刻”判定，而不是 tick%period：调用方按 5 tick 采样时，
    // 奇数周期（n=3 → 53）也不会漏掉或明显变慢。
    let due=if let Ok(mut g)=HEAL_AT.lock(){
        let m=g.get_or_insert_with(BTreeMap::new);
        if m.len()>1024{m.clear();}
        let next=m.entry(p.uuid()).or_insert(tick);
        if tick>=*next{*next=tick+period;true}else{false}
    }else{false};
    if due && l.health(h).zip(l.max_health(h)).is_some_and(|(v,max)|v>0.&&v<max) {
        crate::world_rules::free_heal(||{let _=l.heal(h,1.0);});
    }
}
static HEAL_AT:Mutex<Option<BTreeMap<u128,i64>>>=Mutex::new(None);
const MOVEMENT:&str="minecraft:movement_speed";
static FREE:Mutex<BTreeMap<u128,f64>>=Mutex::new(BTreeMap::new());
fn free_action(h:&mut dyn ServerHost,p:PlayerRef,l:LivingRef){
 let n=armor(h,l,EquipmentSlot::Legs,"mite:free_action",4);
 let slow=if n>0{l.effects(h).unwrap_or_default().into_iter()
    .find(|e|e.id.id(h)=="minecraft:slowness").map_or(0,|e|(e.amplifier+1).clamp(0,6))}else{0};
 let loss=0.15*f64::from(slow);
 let amount=if loss>0.{loss*0.2*f64::from(n)/(1.-loss)}else{0.};
 let Ok(mut m)=FREE.lock()else{return};
 let old=m.get(&p.uuid()).copied().unwrap_or(0.);
 if old==amount{return}
 let id=Identifier::parse("mite:free_action_resist").unwrap();
 if amount>0.{
  if m.len()<1024&&l.replace_attribute_modifier(h,MOVEMENT,AttributeModifier::new(id,amount,AttributeOperation::AddMultipliedTotal),ModifierLifetime::Transient){
      m.insert(p.uuid(),amount);
  }
 }else{
   let _=l.remove_attribute_modifier(h,MOVEMENT,&id);m.remove(&p.uuid());
 }
}
fn add_effect(h:&mut dyn ServerHost,l:LivingRef,id:&str,ticks:i32,amplifier:i32){
    if ticks>0&&let Some(k)=h.effect_key(id){let _=l.add_effect(h,&ActiveEffect::new(k,ticks,amplifier,true,false,false));}
}
fn disarm(h:&mut dyn ServerHost,v:LivingRef){
    if h.mob(v.entity()).is_none(){return}
    let Some(s)=v.hand_item(h,Hand::Main)else{return};
    let (Some(l),Some([x,y,z]))=(v.entity().level(h),v.entity().position(h))else{return};
    if v.set_hand_item(h,Hand::Main,None).ok()!=Some(true){return}
    if l.spawn_item(h,x,y+0.25,z,s.clone(),40).ok().flatten().is_none(){
       let _=v.set_hand_item(h,Hand::Main,Some(s));
    }
}
pub fn post_attack(h:&mut dyn ServerHost,e:&EnchantEffectEvent<'_>){
    let mut rng=entropy(now(h),e.victim);
    let Some(v)=h.entity(e.victim).and_then(|e|h.living(e))else{return};
    let amount=e.level.min(5) as i32;
    if amount==0{return}
    match e.kind{
       "mite:stun_hit" if rng%10<amount as u64=>{
           let resistance=armor(h,v,EquipmentSlot::Legs,"mite:free_action",4) as i32;
           let duration=50*amount*(5-resistance)/5;
           add_effect(h,v,"minecraft:slowness",duration,6);
       },
       "mite:disarming_hit" if rng%5<amount as u64=>disarm(h,v),
       "mite:vampiric_hit" if rng%10<amount as u64=>{
           let Some(p)=h.players().acting_player()else{return};
           let Some(source)=h.living(p.entity())else{return};
           let Some(kind)=v.entity().kind(h)else{return};
           let name=kind.id(h);
           if h.entity_type_in_tag(&name,"minecraft:undead")||
              matches!(name.as_str(),"minecraft:iron_golem"|"minecraft:snow_golem"|"minecraft:armor_stand"|"minecraft:shulker"|
                "mite:revenant"|"mite:wight"|"mite:ghoul"|"mite:shadow"|"mite:longdead"|"mite:bone_lord"|
                "mite:ancient_bone_lord"|"mite:longdead_guardian"){return}
           let base=source.attribute_value(h,"minecraft:attack_damage").unwrap_or(2.).clamp(1.,100.);
           rng=rng.rotate_left(23);
           let amount=((rng%100) as f64*0.01*base*0.5).floor().max(1.);
           crate::world_rules::free_heal(||{let _=source.heal(h,amount as f32);});
       },
       _=>{}
    }
}
pub fn aliases(e:&mut GetEnchantmentLevelEvent<'_>){
 // The renderer/simulation can inspect many enchanted stacks. Bail out
 // before walking item NBT on an unrelated target; borrow data, don't clone.
 let target=e.target.map(|id|(id.namespace(),id.path()));
 if target.is_some_and(|(ns,p)|ns!="minecraft" || !matches!(p,"fortune"|"looting")){return}
 let Some(source)=stack_enchantments(e.stack)else{return};
 for (old,new) in [("fortune","mite:vibranium_fortune"),("looting","mite:vibranium_looting")]{
  if target.is_some_and(|(_,p)|p!=old){continue}
  let amount=enchant_level(source,new).min(5);
  if amount==0{continue}
  let id=Identifier::from_parts("minecraft",old).unwrap();
  let n=e.enchantments.level(&id).max(amount);
  e.enchantments.set(id,n);
 }
}
pub fn loose(e:&mut ArrowLooseEvent<'_>)->Flow{
 if !e.has_ammo||e.charge<0{return Flow::Continue}
 let n=cap(e.stack,"mite:quickness",5) as i32;
 if n>0{e.charge=e.charge.min(20)*20/(20-2*n);}
 Flow::Continue
}
struct Ammo{ammo:Option<ItemStack>,poison:u32,accuracy:u32,recover:u32,tick:i64,vibranium:bool}
struct Shot{dim:String,ammo:Option<ItemStack>,poison:u32,recover:u32,tick:i64}
struct Hit{who:u32,at:Option<[f64;3]>,shot:Shot}
static AMMO:Mutex<BTreeMap<u128,Ammo>>=Mutex::new(BTreeMap::new());
static SHOTS:Mutex<BTreeMap<u32,Shot>>=Mutex::new(BTreeMap::new());
static HITS:Mutex<Vec<Hit>>=Mutex::new(Vec::new());
pub fn ammo(h:&dyn ServerHost,e:&LivingGetProjectileEvent<'_>){
 let Some(p)=e.player else{return};
 let id=e.weapon.item().id(h);
 if !(id=="minecraft:bow"||id=="mite:vibranium_bow"){return}
 let a=Ammo{ammo:e.projectile.as_ref().and_then(|a|{let mut a=a.clone();a.set_count(1).ok().map(|_|a)}),poison:cap(e.weapon,"mite:poison",5),
    accuracy:cap(e.weapon,"mite:true_flight",5),recover:cap(e.weapon,"mite:arrow_recovery",5),tick:now(h),vibranium:id=="mite:vibranium_bow"};
 if let Ok(mut m)=AMMO.lock(){if m.len()>=1024{m.clear()}m.insert(p,a);}
}
pub fn shot(h:&mut dyn ServerHost,e:&EntityShootBowEvent<'_>){
 let Some(a)=AMMO.lock().ok().and_then(|mut m|m.remove(&e.player))else{return};
 let t=now(h);if a.tick!=t {return}
 let Some(entity)=h.entity(e.projectile)else{return};
 let Some(proj)=h.projectile(entity)else{return};
 if (a.accuracy>0||a.vibranium)&&let Some(mut v)=entity.velocity(h){
    if a.accuracy>0&&let Some(dir)=proj.owner(h).and_then(|owner|owner.view_vector(h)){
      let length=v.iter().map(|x|x*x).sum::<f64>().sqrt();
      let spread=(0.80f64).powi((a.accuracy*8) as i32);
      v=std::array::from_fn(|i|dir[i]*length*(1.-spread)+v[i]*spread);
    }
    if a.vibranium{v=v.map(|x|x*1.75);}
    if v.iter().all(|x|x.is_finite()){let _=entity.set_velocity(h,v);}
 }
 let ammo=if proj.pickup(h)==Some(ArrowPickup::Allowed){a.ammo}else{None};
 if (a.poison>0||a.recover>0)&&let Ok(mut m)=SHOTS.lock(){
    if m.len()>=2048{m.retain(|_,s|t-s.tick<1200);if m.len()>=2048{return}}
    m.insert(e.projectile,Shot{dim:h.dimension().to_string(),ammo,poison:a.poison,recover:a.recover,tick:t});
 }
}
pub fn hit(_level:&mut dyn LevelRandomHost,e:&LivingDamagePostEvent<'_>){
 if e.source.damage_type!="minecraft:arrow"||e.entity<0||e.source.direct<=0||e.container.health_damage()<=0.{return}
 let Some(shot)=SHOTS.lock().ok().and_then(|mut m|m.remove(&(e.source.direct as u32)))else{return};
 let at=e.source.position;
 if let Ok(mut hits)=HITS.lock(){
    if hits.len()<1024{hits.push(Hit{who:e.entity as u32,at,shot});}
 }
}
pub fn leave(id:u32){if let Ok(mut m)=SHOTS.lock(){m.remove(&id);}}
pub fn pump(h:&mut dyn ServerHost){
 let hits=HITS.lock().map(|mut v|std::mem::take(&mut*v)).unwrap_or_default();
 for hit in hits {
  let Some(level)=h.level(&hit.shot.dim)else{continue};
  let t=level.game_time(h).unwrap_or(0);
  let r=entropy(t,hit.who);
  let dest=h.entity(hit.who).filter(|e|e.level(h)==Some(level));
  if r%5<u64::from(hit.shot.poison)&&let Some(l)=dest.and_then(|e|h.living(e)){
       add_effect(h,l,"minecraft:poison",160+48*hit.shot.poison as i32,0);
  }
  if (r>>17)%5<u64::from(hit.shot.recover)&&let Some(s)=hit.shot.ammo{
    let Some([x,y,z])=dest.and_then(|e|e.position(h)).or(hit.at)else{continue};
    let _=level.spawn_item(h,x,y+0.3,z,s,10);
  }
 }
}
pub fn felled(h:&mut dyn ServerHost,e:&PlayerDestroyedBlockEvent){
 let Some(p)=h.players().acting_player().filter(|p|survivable(h,*p))else{return};
 if h.block_in_tag(e.state.block(),"minecraft:logs")!=Some(true){return}
 let Some(living)=h.living(p.entity())else{return};
 let Some(s)=living.hand_item(h,Hand::Main)else{return};
 if !crate::survival::is_axe(&s.item().id(h)){return}
 let n=cap(&s,"mite:tree_felling",5) as i32;
 if n==0{return}
 let Some(l)=p.level(h)else{return};
 static ACTIVE:Mutex<Vec<u128>>=Mutex::new(Vec::new());
 if let Ok(mut a)=ACTIVE.lock(){if a.contains(&p.uuid()){return}a.push(p.uuid());}else{return}
 for dy in 1..=n {
  let pos=[e.pos[0],e.pos[1]+dy,e.pos[2]];
  if !l.block_state(h,pos).is_some_and(|s|s.block()==e.state.block())||
     !living.hand_item(h,Hand::Main).is_some_and(|k|k.item()==s.item())||
     !p.destroy_block(h,pos,false){break}
 }
 if let Ok(mut a)=ACTIVE.lock(){a.retain(|i|*i!=p.uuid());}
}
pub fn loot(h:&mut dyn ServerHost,e:&mut LootDropsEvent<'_>){
 let Some(who)=e.context.player else{return};
 let seed=entropy(now(h),who as u32);
 if let Some((_pos,state))=e.context.block{
  let Some(s)=e.context.tool else{return};
  let n=cap(s,"mite:harvesting",5);
  if n==0{return}
  let rid=state.block().id(h);
  if !matches!(rid.as_str(),"minecraft:wheat"|"minecraft:carrots"|"minecraft:potatoes"|"minecraft:beetroots"|"minecraft:nether_wart"){return}
  let product=match rid.as_str(){
    "minecraft:carrots"=>"minecraft:carrot","minecraft:potatoes"=>"minecraft:potato","minecraft:beetroots"=>"minecraft:beetroot",_=>&rid};
  let target=if matches!(rid.as_str(),"minecraft:beetroots"|"minecraft:nether_wart"){"3"}else{"7"};
  if !h.block_state_string(state).is_some_and(|properties|properties.split(['[',']',',']).any(|v|v.strip_prefix("age=")==Some(target))){return}
  for drop in e.drops.iter_mut().filter(|d|d.item().id(h)==product){
    let a=drop.count()*n;let extra=a/10+u32::from(seed%10<u64::from(a%10));
    let _=drop.set_count((drop.count()+extra).min(64));
  }
 }else if e.context.entity.is_some()&&e.context.damage_source.is_some_and(|s|s.damage_type=="minecraft:player_attack"){
   let Some(s)=e.context.weapon_item(h)else{return};
   let n=cap(&s,"mite:butchering",3);
   if n==0{return}
   for drop in e.drops.iter_mut().filter(|d|matches!(d.item().id(h).as_str(),
       "minecraft:beef"|"minecraft:cooked_beef"|"minecraft:porkchop"|"minecraft:cooked_porkchop"|
       "minecraft:chicken"|"minecraft:cooked_chicken"|"minecraft:mutton"|"minecraft:cooked_mutton"|
       "minecraft:rabbit"|"minecraft:cooked_rabbit")) {
     let _=drop.set_count((drop.count()+1+(seed%(u64::from(n)+1)) as u32).min(64));
   }
 }
}
struct Piercing;
impl EnchantmentDamageEffect for Piercing{
 fn apply(&self,h:&dyn ServerHost,e:&EnchantmentDamageContext<'_>,value:f32)->f32{
   let Some(v)=h.living(e.victim)else{return value};
   let ar=v.attribute_value(h,"minecraft:armor").unwrap_or(0.).clamp(0.,30.) as f32;
   if ar<=0.||value<=0.{return value}
   let tough=v.attribute_value(h,"minecraft:armor_toughness").unwrap_or(0.).clamp(0.,20.) as f32;
   let after=|damage:f32,armor:f32|damage*(1.-(armor-damage/(2.+tough/4.)).max(armor*0.2).min(20.)/25.);
   let desired=after(value,(ar-e.level.min(5) as f32).max(0.));
   let(mut a,mut b)=(value,(value*5.).min(1024.).max(value));
   for _ in 0..12 {let c=(a+b)*0.5;if after(c,ar)<desired{a=c}else{b=c}}
   (a+b)*0.5
 }
}
pub fn register_damage(e:&mut RegisterEnchantmentDamageEffectsEvent<'_>){
 let _=e.effects.register(Identifier::parse("mite:piercing_damage").unwrap(),std::sync::Arc::new(Piercing));
}
static TILLED:Mutex<Vec<(String,[i32;3])>>=Mutex::new(Vec::new());
pub fn till(h:&mut dyn ServerHost,e:&RightClickBlockEvent<'_>){
 let n=e.click.stack.map_or(0,|s|cap(s,"mite:fertility",5));
 if n==0{return}
 let pos=e.click.pos;
 let dim=h.dimension().to_string();
 let Some(l)=h.level(&dim)else{return};
 let Some(s)=l.block_state(h,pos)else{return};
 if !matches!(s.block().id(h).as_str(),"minecraft:dirt"|"minecraft:grass_block"){return}
 if entropy(now(h),pos[0] as u32^(pos[2] as u32).rotate_left(13))%5>=u64::from(n){return}
 if let Ok(mut pending)=TILLED.lock(){
   if pending.len()<128&&!pending.contains(&(dim.clone(),pos)){pending.push((dim,pos));}
 }
}
pub fn hydrate(h:&mut dyn ServerHost){
 let pending=TILLED.lock().map(|mut v|std::mem::take(&mut*v)).unwrap_or_default();
 for (dim,pos) in pending {
  if h.dimension().to_string()!=dim{continue}
  let Some(l)=h.level(&dim)else{continue};
  if l.block_state(h,pos).is_some_and(|b|b.block().id(h)=="minecraft:farmland"){
    let _=h.set_block_property(pos,"moisture","7");
  }
 }
}
