//! 自定义怪物受击音效兜底：部分宿主不会为 mite: 自定义实体队列播放
//! entity_type 里的 sounds.hurt，这里在受伤后下一 tick 由服务端直接播放。
use mod_api::*;
use std::sync::Mutex;
static QUEUE:Mutex<Vec<(i32,&'static str)>>=Mutex::new(Vec::new());

fn hurt_sound(kind:&str)->Option<&'static str>{
 let k=kind.strip_prefix("mite:")?;
 Some(match k{
  // 元素类怪物统一用铁傀儡受击音效。
  "earth_elemental"|"earth_elemental_obsidian"|"earth_elemental_wood"|
  "earth_elemental_netherrack"|"earth_elemental_end_stone"|
  "earth_elemental_stone_magma"|"earth_elemental_obsidian_magma"|
  "earth_elemental_netherrack_magma"|"earth_elemental_end_stone_magma"|
  "clay_golem"|"clay_golem_hardened"|"fire_elemental" => "minecraft:entity.iron_golem.hurt",
  "revenant"|"zombie_lord" => "minecraft:entity.zombie.hurt",
  "ghoul" => "minecraft:entity.husk.hurt",
  "wight" => "minecraft:entity.drowned.hurt",
  "shadow" => "minecraft:entity.zombie_villager.hurt",
  "zombie_pigman_lord" => "minecraft:entity.zombified_piglin.hurt",
  "longdead"|"compressed_skeleton" => "minecraft:entity.skeleton.hurt",
  "longdead_guardian" => "minecraft:entity.stray.hurt",
  "bone_lord"|"ancient_bone_lord" => "minecraft:entity.wither_skeleton.hurt",
  "hellhound" => "mite:mob.hellhound.hurt",
  "invisible_stalker"|"netherspawn" => "mite:mob.invisiblestalker.hurt",
  "black_widow_spider"|"demon_spider"|"giant_spider" => "minecraft:entity.spider.hurt",
  "vampire_bat"|"nightwing"|"giant_vampire_bat" => "minecraft:entity.bat.hurt",
  "wandering_witch" => "minecraft:entity.witch.hurt",
  "ancient_dragon" => "minecraft:entity.ender_dragon.hurt",
  "dire_wolf" => "minecraft:entity.wolf.hurt",
  _ => return None,
 })
}
pub fn damaged(e:&LivingDamagePostEvent<'_>){
 if e.entity==0||!e.container.should_cause_side_effects(){return}
 let Some(s)=hurt_sound(e.kind)else{return};
 if let Ok(mut q)=QUEUE.lock(){if q.len()<256{q.push((e.entity,s));}}
}
pub fn flush(h:&mut dyn ServerHost){
 let batch=QUEUE.lock().ok().map(|mut q|std::mem::take(&mut *q)).unwrap_or_default();
 for (id,snd) in batch{
  if id>0 && let Some(ent)=h.entity(id as u32){let _=ent.play_sound(h,snd,1.0,1.0);}
 }
}
