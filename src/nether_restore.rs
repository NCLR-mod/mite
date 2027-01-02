// Targeted Nether restoration, leaving the existing ordinary mob scaling and
// native AI intact. No synthetic fireball spawning or chunk loading.
use mod_api::*;
use crate::{mob_progress::mix,restoration_rules as rules};
const PIG:&str="minecraft:zombified_piglin";
const GHAST:&str="minecraft:ghast";
const CHECKED:&str="mite_pigman_elite_checked";
const ELITE:&str="mite_pigman_elite";
const GHAST_SCALED:&str="mite_ghast_power_v1";
fn day(h:&dyn Host)->i64{h.level("minecraft:overworld").and_then(|l|l.day_time(h)).map_or(0,|t|t.max(0)/24000)}
pub fn join(h:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
    if e.cancelled||e.loaded_from_disk||!matches!(e.kind,PIG|GHAST){return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(tags)=ent.tags(h)else{return};
    if e.kind==PIG{
        if tags.iter().any(|s|s==CHECKED){return}
        let now=ent.level(h).and_then(|l|l.game_time(h)).unwrap_or(0) as u64;
        if rules::elite(mix(now.rotate_left(21)^u64::from(e.entity))){
            let _=ent.add_tag(h,ELITE);
        }
        let _=ent.add_tag(h,CHECKED);
        return
    }
    if tags.iter().any(|s|s==GHAST_SCALED){return}
    // Ghast's saved explosion power is a vanilla mob field; do not replace
    // native fireballs or the attack goal. Apply once before generic day bonus.
    let mut patch=Compound::new();
    patch.insert("ExplosionPower".into(),Tag::Byte(6));
    let _=ent.merge_nbt(h,patch);
    if let Some(l)=h.living(ent){
        if let Some((old,max))=l.health(h).zip(l.max_health(h)){
            if old>0.&&max>0.&&l.set_attribute_base(h,"minecraft:max_health",15.){
                if let Some(new)=l.max_health(h){let _=l.set_health(h,(old/max).clamp(0.,1.)*new);}
            }
        }
    }
    let _=ent.add_tag(h,GHAST_SCALED);
}
fn effect(h:&mut dyn ServerHost,l:LivingRef,id:&str,ticks:i32,amp:i32){
    if let Some(k)=h.effect_key(id){let _=l.add_effect(h,&ActiveEffect::new(k,ticks,amp,false,false,true));}
}
pub fn tick(h:&mut dyn ServerHost,e:&EntityTickPostEvent<'_>){
    if e.kind=="minecraft:fireball"{
        // The host cannot change fireball acceleration directly. Give the
        // first non-zero motion sample a one-time speed bump instead.
        let Some(ent)=h.entity(e.entity)else{return};
        if ent.tick_count(h)!=Some(1){return}
        let Some(owner)=h.projectile(ent).and_then(|p|p.owner(h))else{return};
        if owner.kind(h).map(|k|k.id(h)).as_deref()!=Some(GHAST){return}
        if let Some(v)=ent.velocity(h){if v.iter().all(|x|x.is_finite()){let _=ent.set_velocity(h,v.map(|x|x*1.15));}}
        return
    }
    if e.kind!=PIG{return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(age)=ent.tick_count(h)else{return};
    if age.rem_euclid(30)!=0{return}
    if !ent.tags(h).is_some_and(|t|t.iter().any(|s|s==ELITE)){return}
    let day=day(h);
    if day<=128{return}
    if !h.living(ent).and_then(|l|l.health(h)).is_some_and(|hp|hp>0.){return}
    let Some(pos)=ent.position(h)else{return};
    let Some(level)=ent.level(h)else{return};
    let min=[pos[0]-16.,pos[1]-8.,pos[2]-16.];
    let max=[pos[0]+16.,pos[1]+8.,pos[2]+16.];
    let Some(nearby)=level.entities_in(h,min,max)else{return};
    // An elite scans once every 1.5 seconds. Cap recipients so crowded
    // XP farms cannot trigger unbounded host writes.
    let mut count=0;
    for other in nearby{
        if count>=64{break}
        if other.kind(h).map(|k|k.id(h)).as_deref()!=Some(PIG){continue}
        let Some(l)=h.living(other)else{continue};
        if !l.health(h).is_some_and(|hp|hp>0.){continue}
        let roll=mix(u64::from(e.entity)^u64::from(other.id()).rotate_left(27)^(age as u64).rotate_left(41));
        if let Some((speed,sa,strength,ta))=rules::aura(day,roll){
            effect(h,l,"minecraft:speed",speed,sa);
            effect(h,l,"minecraft:strength",strength,ta);
            count+=1;
        }
    }
    if count>0{if let Some(at)=ent.block_position(h){let _=level.level_event(h,2004,at,0);}}
}
pub fn melee(h:&mut dyn ServerHost,target:LivingRef,kind:&str,roll:u64,arrow:bool){
    if kind!=PIG||arrow||roll%2!=0{return}
    let ent=target.entity();
    if ent.fire_immune(h)==Some(true){return}
    let current=ent.fire_ticks(h).unwrap_or(0);
    if current<100{let _=ent.set_remaining_fire_ticks(h,100);}
}
