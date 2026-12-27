use mod_api::*;
use crate::mob_progress::{ARMOR, mix, stack};

fn variant_set(kind:&str)->Option<(&'static str,i64)> {
    // The skeleton branches compare max(world day - 64, 0) to their thresholds.
    match kind {
        "mite:revenant"=>Some(("rusted_iron",128)),
        "mite:bone_lord"=>Some(("rusted_iron",192)),
        "mite:longdead"|"mite:longdead_guardian"=>Some(("ancient_metal_chainmail",224)),
        "mite:ancient_bone_lord"=>Some(("ancient_metal",256)),
        _=>None,
    }
}
fn base_cap(id:&str)->Option<u32>{
    let id=id.strip_prefix("mite:")?;
    let (k,base)=if let Some(k)=id.strip_prefix("ancient_metal_chainmail_"){(k,16)}
        else if let Some(k)=id.strip_prefix("ancient_metal_"){(k,32)}
        else{(id.strip_prefix("rusted_iron_")?,8)};
    Some(base*match k{"helmet"=>5,"chestplate"=>8,"leggings"=>7,"boots"=>4,_=>return None})
}
pub fn equip(h:&mut dyn ServerHost,l:LivingRef,kind:&str,id:u32,day:i64)->bool{
    let Some((preset,cutoff))=variant_set(kind)else{return false};
    if day<30{return false}
    let time=h.level("minecraft:overworld").and_then(|l|l.game_time(h)).unwrap_or(0) as u64;
    let mut updates=Vec::with_capacity(4);
    for (i,(slot,part)) in ARMOR.into_iter().enumerate(){
        // Preserve any existing slot instead of deleting other equipment.
        if l.equipment(h,slot).is_some(){continue}
        let r=mix(time.rotate_left(13)^u64::from(id).wrapping_mul(0x9e3779b97f4a7c15)^(i as u64+1).wrapping_mul(0x517cc1b727220a95));
        let key=if day<cutoff{format!("mite:{preset}_{part}")}else{
            // Retain the full-set late fallback but use the port's existing armor ladder,
            // not every unmigrated Java material/quality combination.
            let tiers=["iron","diamond","netherite"];
            let max=((day-cutoff)/64+1).min(2) as usize;
            format!("minecraft:{}_{part}",tiers[(r%((max+1) as u64)) as usize])
        };
        let Some(mut armor)=stack(h,&key)else{return true};
        let cap=base_cap(&key).or_else(||h.max_damage(armor.item())).unwrap_or(0);
        // R196 mobs generated clothing with roughly 70–100% wear and
        // random enchantments; roll them through the MITE enchant pool.
        if cap>1{armor.set_damage(((u64::from(cap)*(700+r.rotate_right(17)%300))/1000) as u32);}
        let armor=crate::enchant_table::enchant_gear(h,armor,crate::enchant_table::mob_power(day),r);
        updates.push((slot,armor));
    }
    if !updates.is_empty(){
        let _=h.transaction(|h,_|{
            for (slot,s) in &updates {
                if l.set_equipment(h,*slot,Some(s.clone())).ok()!=Some(true){return Err(())}
            }
            Ok(())
        });
    }
    true
}
pub fn drop_chance(h:&dyn Host,e:&mut GetEquipmentDropChanceEvent<'_>){
    if variant_set(e.kind).is_none() || !ARMOR.iter().any(|(slot,_)|*slot==e.slot){return}
    let Some(cap)=h.max_damage(e.stack.item()).filter(|v|*v>0).or_else(||base_cap(&e.stack.item().id(h))) else{return};
    // EntityMonsterTrans.a(boolean,int): a damageable item requires both
    // provenance from pickup and strictly more than 1/4 durability remaining.
    if !e.preserved || cap.saturating_sub(e.stack.damage())<=cap/4 {e.chance=0.;}
    else{e.chance=1.;}
}
