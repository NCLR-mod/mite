// Server-authoritative Ender Dragon difficulty. Native boss fight, respawn,
// movement, hitboxes and loot remain under the host's control.
use mod_api::*;
use crate::dragon_rules as rules;
use std::{collections::BTreeMap,sync::Mutex};
const DRAGON:&str="minecraft:ender_dragon";
const END:&str="minecraft:the_end";
const SCALED:&str="mite_dragon_scaled_v1";
#[derive(Clone,Copy)]
struct State{hp:f32,max:f32,crystals:i32,weak_at:i64,seq:u64}
#[derive(Clone,Copy,Default)]
struct Effects{slow:bool,wither:bool}
static DRAGONS:Mutex<BTreeMap<u32,State>>=Mutex::new(BTreeMap::new());
static EFFECTS:Mutex<BTreeMap<u32,Effects>>=Mutex::new(BTreeMap::new());
fn pulse(h:&mut dyn ServerHost,l:LivingRef,id:&str,duration:i32){
    if let Some(k)=h.effect_key(id){let _=l.add_effect(h,&ActiveEffect::new(k,duration,0,false,true,true));}
}
fn eligible(h:&dyn Host,p:PlayerRef)->bool{
    matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))
}
pub fn join(h:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
    if e.kind!=DRAGON||e.dimension!=END||e.cancelled{return}
    let Some(entity)=h.entity(e.entity)else{return};
    let Some(l)=h.living(entity)else{return};
    let Some((hp,max))=l.health(h).zip(l.max_health(h))else{return};
    if hp<=0.||max<=0.{return}
    let scaled=entity.tags(h).is_some_and(|tags|tags.iter().any(|x|x==SCALED));
    if !scaled&&l.set_attribute_base(h,"minecraft:max_health",rules::TARGET_HP){
        // Host may clamp max_health. Read the actual accepted value, preserve
        // damage proportion in old worlds, never resurrect a dying dragon.
        if let Some(new_max)=l.max_health(h){
            if new_max>0.&&l.set_health(h,rules::migrate_hp(hp,max,new_max,!e.loaded_from_disk)){
                let _=entity.add_tag(h,SCALED);
            }
        }
    }
    if let Some((hp,max))=l.health(h).zip(l.max_health(h)){
        if let Ok(mut m)=DRAGONS.lock(){m.insert(e.entity,State{hp,max,crystals:0,weak_at:0,seq:0});}
    }
}
pub fn tick(h:&mut dyn ServerHost,e:&EntityTickPostEvent<'_>){
    if e.kind!=DRAGON||e.dimension!=END{return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(l)=h.living(ent)else{return};
    let Some((hp,max))=l.health(h).zip(l.max_health(h))else{return};
    if hp<=0.||max<=0.{leave(e.entity);return}
    let Some(lvl)=ent.level(h)else{return};
    let Some(now)=lvl.game_time(h)else{return};
    let crystals=h.dragon(ent).and_then(|d|d.alive_crystals(h)).unwrap_or(0);
    let cast={
        let Ok(mut m)=DRAGONS.lock()else{return};
        let d=m.entry(e.entity).or_insert(State{hp,max,crystals,weak_at:0,seq:0});
        d.hp=hp;d.max=max;d.crystals=crystals;
        if rules::weakness(hp,max)&&now>=d.weak_at{
            d.weak_at=now.saturating_add(rules::WEAKNESS_INTERVAL);true
        }else{false}
    };
    if cast{
        // A dimension-scoped pulse, no scan of chunks or non-player entities.
        for p in lvl.online_players(h).unwrap_or_default(){
            if !eligible(h,p){continue}
            if let Some(v)=h.living(p.entity()){if v.health(h).is_some_and(|hp|hp>0.){pulse(h,v,"minecraft:weakness",rules::WEAKNESS_TICKS);}}
        }
    }
}
pub fn incoming(e:&mut LivingIncomingDamageEvent<'_>)->Flow{
    if e.kind!=DRAGON && !(e.kind=="minecraft:player"&&e.source.damage_type=="minecraft:mob_attack"){return Flow::Continue}
    let Ok(m)=DRAGONS.lock()else{return Flow::Continue};
    if e.kind==DRAGON&&e.entity>0{
        if let Some(d)=m.get(&(e.entity as u32)){
            if e.source.damage_type=="minecraft:arrow"&&rules::immune_arrow(d.hp,d.max){return Flow::Cancel}
            let n=e.container.new_damage();
            if n.is_finite()&&n>0. {e.container.set_new_damage(rules::incoming(d.hp,n));}
        }
    }else if e.kind=="minecraft:player"&&e.source.causing>0&&e.source.direct==e.source.causing&&e.source.damage_type=="minecraft:mob_attack"{
        if let Some(d)=m.get(&(e.source.causing as u32)){
            let n=e.container.new_damage();
            if n.is_finite()&&n>0.&&d.hp>0.{e.container.set_new_damage(rules::contact(d.hp,n));}
        }
    }
    Flow::Continue
}
pub fn damage(e:&LivingDamagePostEvent<'_>){
    if e.kind!=DRAGON&&!(e.kind=="minecraft:player"&&e.source.damage_type=="minecraft:mob_attack"){return}
    let damage=e.container.health_damage();
    if !damage.is_finite()||damage<=0.||e.entity<=0||e.source.causing<=0{return}
    let mut pending=None;
    {
        let Ok(mut m)=DRAGONS.lock()else{return};
        if e.kind==DRAGON{
            if let Some(d)=m.get_mut(&(e.entity as u32)){
                d.hp=(d.hp-damage).max(0.);
                d.seq=d.seq.wrapping_add(1);
                let roll=crate::mob_progress::mix(d.seq^u64::from(e.entity as u32).rotate_left(17)^u64::from(e.source.causing as u32).rotate_left(37));
                if roll%5==0{pending=Some((e.source.causing as u32,false,true));}
            }
        }else if e.kind=="minecraft:player"&&e.source.damage_type=="minecraft:mob_attack"&&e.source.causing==e.source.direct&&m.contains_key(&(e.source.causing as u32)){
            pending=Some((e.entity as u32,true,false));
        }
    }
    if let Some((id,slow,wither))=pending{
        if let Ok(mut m)=EFFECTS.lock(){if m.len()<256||m.contains_key(&id){
            let fx=m.entry(id).or_default();fx.slow|=slow;fx.wither|=wither;
        }}
    }
}
pub fn player(h:&mut dyn ServerHost,p:PlayerRef){
    let Some(fx)=EFFECTS.lock().ok().and_then(|mut m|m.remove(&p.entity().id()))else{return};
    if h.dimension().to_string()!=END||!eligible(h,p){return}
    let Some(l)=h.living(p.entity())else{return};
    if !l.health(h).is_some_and(|hp|hp>0.){return}
    if fx.slow{pulse(h,l,"minecraft:slowness",rules::SLOW_TICKS);}
    if fx.wither{pulse(h,l,"minecraft:wither",rules::WITHER_TICKS);}
}
pub fn heal(context:&dyn LoopContext,e:&mut LivingHealEvent){
    if !matches!(context.side(),LoopSide::Server)||e.cancelled||e.amount!=1.{return}
    // Native crystal healing normally arrives as a one-point heal. There
    // is no source field or linked-crystal handle, so gate on fight crystals.
    if let Ok(mut m)=DRAGONS.lock(){if let Some(d)=m.get_mut(&e.entity){
        if d.hp>0.&&d.crystals>0{e.amount=2.;d.hp=(d.hp+2.).min(d.max);}
    }}
}
pub fn leave(id:u32){
    if let Ok(mut m)=DRAGONS.lock(){m.remove(&id);}
    if let Ok(mut m)=EFFECTS.lock(){m.remove(&id);}
}
pub fn clear(){if let Ok(mut m)=DRAGONS.lock(){m.clear();}if let Ok(mut m)=EFFECTS.lock(){m.clear();}}
