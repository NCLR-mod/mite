// MITE-ITE v2.0.30 additions (non-boss only):
//   mite:zombie_lord / mite:zombie_pigman_lord - day-scaled lords in vibranium kit
//   mite:wandering_witch - fleeing witch that slows and calls bats
//   mite:compressed_skeleton - skeleton that splits into four on death
// Sources: EntityZombieLord / EntityZombiePigmanLord / EntityWanderingWitch /
// EntitySkeletonTrans (MinecraftIsTooEasy/MITE-ITE v2.0.30).
use mod_api::*;
use std::collections::BTreeMap;
use std::sync::Mutex;
use crate::mob_progress::{mix, stack, ARMOR};

pub const ZOMBIE_LORD:&str="mite:zombie_lord";
pub const PIGMAN_LORD:&str="mite:zombie_pigman_lord";
pub const WITCH:&str="mite:wandering_witch";
pub const COMPRESSED:&str="mite:compressed_skeleton";
pub const SPIDER_CHAIN:&str="mite:spider_chain";
const CHAIN_READY:&str="mite_spider_chain_ready";
const BAT_TAG:&str="mite_witch_bat";
const OVER:&str="minecraft:overworld";

pub fn is(id:&str)->bool{matches!(id,ZOMBIE_LORD|PIGMAN_LORD|WITCH|COMPRESSED|SPIDER_CHAIN)}
pub fn variant(id:&str)->bool{is(id)}

/// Overworld day count as the Java source reads it (0 on the first day).
fn world_day(h:&dyn Host)->i64{
    h.level(OVER).and_then(|l|l.day_time(h)).map_or(0,|t|(t.max(0)/24_000).min(366))
}
fn effect(h:&mut dyn ServerHost,l:LivingRef,id:&str,ticks:i32,amp:i32){
    if let Some(key)=h.effect_key(id){let _=l.add_effect(h,&ActiveEffect::new(key,ticks,amp,false,true,true));}
}
fn dist(a:[f64;3],b:[f64;3])->f64{
    ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()
}

/// 给一件装备按贝爷附魔池随机附魔；确定性种子保证同一领主每次重载装备一致。
fn enchant(h:&dyn Host,id:u32,stack:ItemStack,power:i32,salt:u64)->Option<ItemStack>{
    Some(crate::enchant_table::enchant_gear(h,stack,power,crate::mob_progress::mix(u64::from(id)^salt.wrapping_mul(0x9e3779b97f4a7c15))))
}
pub fn join(h:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
    if !is(e.kind){return}
    let Some(ent)=h.entity(e.entity)else{return};
    match e.kind{
        ZOMBIE_LORD|PIGMAN_LORD=>{
            if !e.loaded_from_disk{
                let day=world_day(h).min(366);
                let Some(l)=h.living(ent)else{return};
                // applyEntityAttributes: attack 12 + day/48, health 50 + day/14, speed 0.3
                let attack=12.+day as f64/48.;
                let health=50.+day as f64/14.;
                let _=l.set_attribute_base(h,"minecraft:attack_damage",attack);
                let _=l.set_attribute_base(h,"minecraft:max_health",health);
                let _=l.set_health(h,health as f32);
                let _=l.set_attribute_base(h,"minecraft:movement_speed",0.3);
                // addRandomEquipment: full vibranium kit. 领主装备按原版
                // addRandomEquipment 先附魔再穿上（按贝爷附魔池逐件随机）。
                let power=crate::enchant_table::mob_power(day as i64);
                if let Some(s)=stack(h,"mite:vibranium_sword").and_then(|s|enchant(h,e.entity,s,power,1)){let _=l.set_hand_item(h,Hand::Main,Some(s));}
                for (ix,(slot,id)) in [(EquipmentSlot::Head,"mite:vibranium_helmet"),
                    (EquipmentSlot::Chest,"mite:vibranium_chestplate"),
                    (EquipmentSlot::Legs,"mite:vibranium_leggings"),
                    (EquipmentSlot::Feet,"mite:vibranium_boots")].into_iter().enumerate(){
                    if let Some(s)=stack(h,id).and_then(|s|enchant(h,e.entity,s,power,ix as u64+2)){let _=l.set_equipment(h,slot,Some(s));}
                }
                // 召唤烟雾：领主出场时在原版 2004 号事件位置播一次烟。
                if let Some(at)=ent.block_position(h){let Some(w)=ent.level(h)else{return};let _=w.level_event(h,2004,at,0);}
            }
            // Permanent speed I and strength I (refreshed on every join, saved on disk).
            if let Some(l)=h.living(ent){
                effect(h,l,"minecraft:speed",i32::MAX,0);
                effect(h,l,"minecraft:strength",i32::MAX,0);
            }
            // The generic day HP bonus and random armor must not stack on the lord's own curve.
            let _=ent.add_tag(h,crate::mob_progress::SCALED);
        }
        WITCH=>{
            // EntityAIAvoidEntity(this, EntityPlayer.class, 3.0F, 1.1, 1.4). Goals are not saved.
            if let Some(m)=h.mob(ent){
                let _=m.add_goal(h,1,&GoalSpec::AvoidEntity{what:MobFilter::Player,max_dist:3.0,walk:1.1,sprint:1.4});
            }
        }
        _=>{}
    }
}

/// Fleeing cooldown per entity id (game time until the next bat wave/slowness is allowed).
static COOLDOWN:Mutex<BTreeMap<u32,i64>>=Mutex::new(BTreeMap::new());
pub fn leave(id:u32){if let Ok(mut m)=COOLDOWN.lock(){m.remove(&id);}}

fn closest_player(h:&dyn Host,w:LevelRef,pos:[f64;3],radius:f64)->Option<(LivingRef,[f64;3])>{
    w.online_players(h).unwrap_or_default().into_iter().filter_map(|p|{
        if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return None}
        let e=p.entity();
        let v=h.living(e)?;
        let t=e.position(h)?;
        (v.health(h).is_some_and(|hp|hp>0.) && dist(pos,t)<=radius).then_some((v,t))
    }).min_by(|a,b|dist(pos,a.1).total_cmp(&dist(pos,b.1)))
}

/// Construct one native passenger chain once; the tag persists through save/load.
fn spider_chain(h:&mut dyn ServerHost,e:&EntityTickPostEvent<'_>){
    let Some(base)=h.entity(e.entity)else{return};
    let Some(tags)=base.tags(h)else{return};
    if tags.iter().any(|t|t==CHAIN_READY){return}
    let Some(w)=base.level(h)else{return};
    let Some(pos)=base.position(h)else{return};
    if w.difficulty(h)==Some("peaceful"){return}
    if !h.living(base).and_then(|l|l.health(h)).is_some_and(|hp|hp>0.){return}
    // Set our durable guard before spawning: nested join callbacks and a saved
    // partially-built stack must never generate more riders on reload.
    if !base.add_tag(h,CHAIN_READY){return}
    let seed=mix(u64::from(e.entity));
    let count=3+(seed%3) as usize;
    // A rotation gives each member a different species without allocations,
    // while keeping the stack deterministic. Phase spiders are deliberately
    // excluded: their independent teleport skill would detach them abruptly.
    const SPECIES:[&str;5]=["minecraft:cave_spider","mite:wood_spider",
        "mite:demon_spider","mite:black_widow_spider","minecraft:spider"];
    let start=((seed>>16)%SPECIES.len() as u64) as usize;
    let mut vehicle=base;
    for i in 0..count{
        let species=SPECIES[(start+i)%SPECIES.len()];
        let Some(rider)=w.spawn_mob(h,species,pos,SpawnReason::MobSummoned)else{break};
        if !rider.start_riding(h,vehicle,true){
            let _=rider.discard(h);
            break
        }
        vehicle=rider;
    }
}
pub fn tick(h:&mut dyn ServerHost,e:&EntityTickPostEvent<'_>){
    if e.kind==SPIDER_CHAIN{spider_chain(h,e);return}
    if e.kind!=WITCH{return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(age)=ent.tick_count(h)else{return};
    let clock=i64::from(age)+i64::from(e.entity);
    if clock%5!=0{return}
    let Some(l)=h.living(ent)else{return};
    if !l.health(h).is_some_and(|v|v>0.){return}
    let Some(w)=ent.level(h)else{return};
    let Some(pos)=ent.position(h)else{return};
    if w.difficulty(h)==Some("peaceful"){return}
    // fleeing = any survival player within 4 blocks (getClosestPlayerToEntity(this, 4, true))
    let Some((target,tpos))=closest_player(h,w,pos,4.)else{return};
    let now=w.game_time(h).unwrap_or(0);
    {
        let Ok(mut m)=COOLDOWN.lock()else{return};
        if m.len()>=256{m.clear();}
        let next=m.entry(ent.id()).or_insert(0);
        if now<*next{return}
        *next=now.saturating_add(80);
    }
    let roll=mix((now as u64).rotate_left(17)^u64::from(e.entity).wrapping_mul(0x9e3779b97f4a7c15));
    // addPotionEffect(moveSlowdown, rand(30)+20, 0) on the closest player.
    if let Some(tl)=h.living(target.entity()){
        effect(h,tl,"minecraft:slowness",20+(roll%30) as i32,0);
    }
    // summonWolvesITE: refill up to 8 living bats, 10% nightwing, the rest giant vampire bats,
    // each with permanent damageBoost II and the player as target. The potion throw is skipped.
    let min=[pos[0]-24.,pos[1]-16.,pos[2]-24.];
    let max=[pos[0]+24.,pos[1]+16.,pos[2]+24.];
    let alive=w.entities_in(h,min,max).unwrap_or_default().into_iter().filter(|b|{
        b.tags(h).is_some_and(|t|t.iter().any(|s|s==BAT_TAG)) &&
        h.living(*b).and_then(|v|v.health(h)).is_some_and(|hp|hp>0.)
    }).count();
    let missing=8usize.saturating_sub(alive);
    if missing==0{return}
    let mid=[(tpos[0]+pos[0])/2.,(tpos[1]+pos[1])/2.,(tpos[2]+pos[2])/2.];
    for i in 0..missing{
        let r=mix(roll.wrapping_add((i as u64+1).wrapping_mul(0x517cc1b727220a95)));
        let kind=if r%10>8{NIGHTWING}else{GIANT_BAT};
        let ang=(r>>12)%628 as u64;
        let theta=ang as f64/100.;
        let at=[mid[0]+theta.cos()*1.5,mid[1],mid[2]+theta.sin()*1.5];
        let Some(b)=w.spawn_mob(h,kind,at,SpawnReason::MobSummoned)else{continue};
        let _=b.add_tag(h,BAT_TAG);
        if let Some(bl)=h.living(b){effect(h,bl,"minecraft:strength",i32::MAX,1);}
        if let Some(m)=h.mob(b){let _=m.set_target(h,Some(target));}
    }
}
const NIGHTWING:&str="mite:nightwing";
const GIANT_BAT:&str="mite:giant_vampire_bat";

/// LivingDeathEvent (before loot): a compressed skeleton expands into four fresh skeletons.
pub fn death(h:&mut dyn ServerHost,e:&LivingDeathEvent<'_>){
    if e.kind!=COMPRESSED{return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(w)=ent.level(h)else{return};
    let Some(pos)=ent.position(h)else{return};
    let Some(base)=ent.block_position(h)else{return};
    let target=h.mob(ent).and_then(|m|m.target(h));
    let day=world_day(h);
    let now=w.game_time(h).unwrap_or(0) as u64;
    const EXPAND:usize=4;
    for i in 0..EXPAND{
        let roll=mix(now.rotate_left(9)^u64::from(e.entity).wrapping_mul(0x9e3779b97f4a7c15)^(i as u64+1).wrapping_mul(0x517cc1b727220a95));
        let dx=((roll%9) as f64-4.)*0.4;
        let dz=(((roll>>8)%9) as f64-4.)*0.4;
        let at=[base[0] as f64+0.5+dx,pos[1],base[2] as f64+0.5+dz];
        let Some(s)=w.spawn_mob(h,"minecraft:skeleton",at,SpawnReason::MobSummoned)else{continue};
        if let Some(sl)=h.living(s){
            // COMPRESSED_SKELETON_CRACK_STAND_TIME = 20 ticks at amplifier 127.
            effect(h,sl,"minecraft:weakness",20,127);
            effect(h,sl,"minecraft:slowness",20,127);
            effect(h,sl,"minecraft:resistance",20,127);
            if day>64{
                // Random armor tier, clamped to index 1 (chainmail) .. 4 (netherite).
                let tier=(((roll>>24)%3) as usize+1).clamp(1,ARMOR_TIERS.len()-1);
                if let Some(st)=stack(h,&format!("minecraft:{}_{}",ARMOR_TIERS[tier],ARMOR[0].1)){
                    let _=sl.set_equipment(h,EquipmentSlot::Head,Some(st));
                }
            }
        }
        if let Some(t)=target{if let Some(m)=h.mob(s){let _=m.set_target(h,Some(t));}}
    }
}
const ARMOR_TIERS:[&str;5]=["leather","chainmail","iron","diamond","netherite"];
