// Per-item proficiency. Host snapshots are queued after genuine removal or
// confirmed melee damage, then applied at the player's next safe tick.
use mod_api::*;
use crate::tool_progress_rules::{self as rules, Progress, Tool};
use std::{collections::BTreeMap,sync::Mutex};

const DATA:&str="minecraft:custom_data";
const MARK:&str="mite_tool_progress";
fn root(s:&ItemStack)->Option<&Compound>{
    match s.components()?.as_nbt().get(&DATA.into())? {Tag::Compound(c)=>Some(c),_=>None}
}
fn number(c:&Compound,key:&str,max:u32)->u32{
    (match c.get(&key.into()){Some(Tag::Int(v))=>(*v).max(0) as u32,_=>0}).min(max)
}
fn perks(s:&ItemStack)->[u8;5]{
    let Some(c)=root(s)else{return [0;5]};
    let Some(Tag::Compound(m))=c.get(&"modifiers".into())else{return [0;5]};
    std::array::from_fn(|i|number(m,rules::KEYS[i],u32::from(rules::CAPS[i])) as u8)
}
fn read(s:&ItemStack,t:Tool)->Progress{
    let mut out=Progress{perks:perks(s),..Progress::default()};
    if let Some(c)=root(s){out.level=number(c,"tool_level",t.max);out.xp=number(c,"tool_exp",t.cost(out.level).saturating_sub(1));}
    out
}
fn write(s:&mut ItemStack,p:Progress)->bool{
    let mut c=root(s).cloned().unwrap_or_default();
    let mut m=match c.get(&"modifiers".into()){Some(Tag::Compound(m))=>m.clone(),_=>Compound::new()};
    for (i,&level) in p.perks.iter().enumerate(){if level>0{m.insert(rules::KEYS[i].into(),Tag::Int(i32::from(level)));}}
    c.insert("modifiers".into(),Tag::Compound(m));
    c.insert(MARK.into(),Tag::Byte(1));
    c.insert("tool_level".into(),Tag::Int(p.level as i32));
    c.insert("tool_exp".into(),Tag::Int(p.xp as i32));
    let mut patch=Compound::new();patch.insert(DATA.into(),Tag::Compound(c));
    s.apply_components(&patch).is_ok()
}
pub fn durable(s:&ItemStack)->f32{rules::durability(perks(s)[2])}
pub fn mining_bonus(s:&ItemStack,wet:bool)->f32{rules::mining_bonus(perks(s),wet)}
pub fn tooltip(h:&dyn ClientHost,s:&ItemStack,lines:&mut Vec<(Text,u32)>){
    let Some(t)=rules::tool(&s.item().id(h))else{return};
    let p=read(s,t);
    let line=if p.level>=t.max{format!("工具等级 {}（已满级）",p.level)}
        else{format!("工具等级 {}/{} · 经验 {}/{}",p.level,t.max,p.xp,t.cost(p.level))};
    lines.push((Text::literal(line),0xffd2b475));
    for (i,&n) in p.perks.iter().enumerate(){if n>0{lines.push((Text::literal(format!("{} {}",rules::NAMES[i],n)),0xffaaddff));}}
}
// The pure attribute hook has no Host: only records explicitly owned by this
// module can add a modifier, and the stable ID prevents double application.
pub fn attributes(e:&mut ItemAttributeModifierEvent<'_>){
    if !root(e.stack).is_some_and(|c|matches!(c.get(&MARK.into()),Some(Tag::Byte(1)))){return}
    let damage=perks(e.stack)[3];if damage==0{return}
    let Ok(attribute)=Identifier::parse("minecraft:attack_damage")else{return};
    let Ok(id)=Identifier::parse("mite:tool_proficiency_damage")else{return};
    e.modifiers.replace(attribute,AttributeModifier::new(id,f64::from(damage),AttributeOperation::AddValue),EquipmentSlotGroup::MainHand);
}

#[derive(Clone)]
struct Credit{stack:ItemStack,amount:u32}
struct Attack {slot:u32,stack:ItemStack,target:EntityRef,health:f32,slow:u8}
struct Pending {uuid:u128,credits:BTreeMap<u32,Credit>,attack:Option<Attack>,slows:Vec<(EntityRef,u8)>}
static PENDING:Mutex<BTreeMap<u32,Pending>>=Mutex::new(BTreeMap::new());
fn same(a:&ItemStack,b:&ItemStack)->bool{
    if a.item()!=b.item()||a.count()!=b.count(){return false}
    if a==b{return true}
    // Native durability changes between the event and the next player tick;
    // every other component must still equal the event snapshot.
    let (mut a,mut b)=(a.clone(),b.clone());a.clear_damage();b.clear_damage();a==b
}
fn entry(m:&mut BTreeMap<u32,Pending>,id:u32,uuid:u128)->&mut Pending{
    let e=m.entry(id).or_insert_with(||Pending{uuid,credits:BTreeMap::new(),attack:None,slows:Vec::new()});
    if e.uuid!=uuid{*e=Pending{uuid,credits:BTreeMap::new(),attack:None,slows:Vec::new()};}e
}
fn credit(p:&mut Pending,slot:u32,stack:ItemStack,amount:u32){
    if amount==0{return}
    if let Some(old)=p.credits.get_mut(&slot){
        if same(&old.stack,&stack){old.amount=old.amount.saturating_add(amount);return}
    }
    p.credits.insert(slot,Credit{stack,amount});
}
pub fn mined(h:&dyn ServerHost,p:PlayerRef,stack:&ItemStack){
    let Some(t)=rules::tool(&stack.item().id(h))else{return};
    if read(stack,t).level>=t.max{return}
    let Some(slot)=p.selected_slot(h).filter(|&s|s<9)else{return};
    if let Ok(mut m)=PENDING.lock(){if m.len()<1024||m.contains_key(&p.entity().id()){
        credit(entry(&mut m,p.entity().id(),p.uuid()),slot as u32,stack.clone(),1);
    }}
}
pub fn attack(h:&mut dyn ServerHost,e:&AttackEntityEvent<'_>){
    let Some(p)=h.players().acting_player()else{return};let id=p.entity().id();
    if let Ok(mut m)=PENDING.lock(){if let Some(p)=m.get_mut(&id){p.attack=None;}}
    if e.cancelled||e.entity<=0||!matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return}
    let Some(target)=h.entity(e.entity as u32)else{return};
    if h.mob(target).is_none(){return} // actual mob only, never armor stands/PvP
    let Some(health)=h.living(target).and_then(|l|l.health(h)).filter(|v|v.is_finite()&&*v>0.)else{return};
    let Some(stack)=h.living(p.entity()).and_then(|l|l.hand_item(h,Hand::Main))else{return};
    let Some(t)=rules::tool(&stack.item().id(h))else{return};if !t.weapon{return}
    let Some(slot)=p.selected_slot(h).filter(|&s|s<9)else{return};
    let slow=perks(&stack)[4];
    if let Ok(mut m)=PENDING.lock(){if m.len()<1024||m.contains_key(&id){
        entry(&mut m,id,p.uuid()).attack=Some(Attack{slot:slot as u32,stack,target,health,slow});
    }}
}
pub fn hurt(e:&LivingDamagePostEvent<'_>){
    if e.source.damage_type!="minecraft:player_attack"||e.source.causing<=0||e.source.direct!=e.source.causing||e.entity<=0{return}
    let Ok(mut m)=PENDING.lock()else{return};
    let Some(p)=m.get_mut(&(e.source.causing as u32))else{return};
    if !p.attack.as_ref().is_some_and(|a|a.target.id()==e.entity as u32){return}
    let Some(a)=p.attack.take()else{return};
    let damage=e.container.health_damage();
    if !damage.is_finite()||damage<=0.{return}
    // Even a fractional hit may slow the victim, but only whole health loss earns XP.
    if a.slow>0&&p.slows.len()<32{p.slows.push((a.target,a.slow));}
    let amount=rules::health_xp(damage,a.health);
    credit(p,a.slot,a.stack,amount);
}
pub fn tick(h:&mut dyn ServerHost,p:PlayerRef){
    let id=p.entity().id();
    let Some(pending)=PENDING.lock().ok().and_then(|mut m|m.remove(&id))else{return};
    if pending.uuid!=p.uuid()||!matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return}
    for (target,level) in pending.slows{
        if let Some(l)=h.living(target){
            if let Some(effect)=h.effect_key("minecraft:slowness"){let _=l.add_effect(h,&ActiveEffect::new(effect,i32::from(level)*20,i32::from(level)/2,false,true,true));}
        }
    }
    if pending.credits.is_empty(){return}
    let Some(slots)=p.inventory_slots(h)else{return};
    let tick=crate::clock(h,p.entity()) as u64;
    for (slot,c) in pending.credits{
        let Some((_,old))=slots.iter().find(|(i,_)|*i==slot)else{continue};
        if !same(old,&c.stack){continue} // moved, broken, renamed, altered or replaced
        let Some(t)=rules::tool(&old.item().id(h))else{continue};
        let mut s=old.clone();let mut progress=read(&s,t);let previous=progress;
        let seed=crate::mob_progress::mix(tick^(p.uuid() as u64)^(u64::from(slot)<<24)^(u64::from(progress.level)<<40));
        let upgraded=progress.add(t,c.amount,seed);
        if previous==progress||!write(&mut s,progress){continue}
        if p.update_inventory_slot(h,slot,s).is_ok(){
            if let Some(perk)=upgraded{
                let detail=perk.map_or(String::new(),|i|format!(" · {} {}",rules::NAMES[i],progress.perks[i]));
                let _=p.action_bar(h,Text::literal(format!("工具等级 {}{}",progress.level,detail)));
            }
        }
    }
}
pub fn leave(id:u32){if let Ok(mut m)=PENDING.lock(){m.remove(&id);}}
pub fn leave_uuid(uuid:u128){if let Ok(mut m)=PENDING.lock(){m.retain(|_,p|p.uuid!=uuid);}}
pub fn clear(){if let Ok(mut m)=PENDING.lock(){m.clear();}}
