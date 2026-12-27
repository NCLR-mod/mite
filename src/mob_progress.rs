use mod_api::*;

const HP:&str="minecraft:max_health";
pub(crate) const SCALED:&str="mite_day_scaled";
pub(crate) const ARMOR:[(EquipmentSlot,&str);4]=[(EquipmentSlot::Head,"helmet"),(EquipmentSlot::Chest,"chestplate"),(EquipmentSlot::Legs,"leggings"),(EquipmentSlot::Feet,"boots")];
pub(crate) const TIERS:[&str;5]=["leather","chainmail","iron","diamond","netherite"];

pub(crate) fn hostile(id:&str)->bool {
    id.starts_with("mite:")&&crate::mob_skills::variant(id) ||
    matches!(id,"minecraft:zombie"|"minecraft:husk"|"minecraft:drowned"|"minecraft:zombie_villager"|
        "minecraft:zombified_piglin"|"minecraft:skeleton"|"minecraft:stray"|"minecraft:bogged"|
        "minecraft:wither_skeleton"|"minecraft:spider"|"minecraft:cave_spider"|"minecraft:creeper"|
        "minecraft:enderman"|"minecraft:blaze"|"minecraft:ghast"|"minecraft:witch"|"minecraft:slime"|
        "minecraft:magma_cube"|"minecraft:phantom"|"minecraft:silverfish"|"minecraft:endermite"|
        "minecraft:piglin"|"minecraft:piglin_brute"|"minecraft:hoglin"|"minecraft:zoglin"|
        "minecraft:breeze"|"minecraft:shulker"|"minecraft:guardian"|"minecraft:elder_guardian"|
        "minecraft:pillager"|"minecraft:vindicator"|"minecraft:evoker"|"minecraft:ravager"|
        "minecraft:vex")
}
fn humanoid(id:&str)->bool {
    matches!(id,"minecraft:zombie"|"minecraft:husk"|"minecraft:drowned"|"minecraft:zombie_villager"|
        "minecraft:zombified_piglin"|"minecraft:skeleton"|"minecraft:stray"|"minecraft:bogged"|
        "minecraft:wither_skeleton"|"minecraft:piglin"|"minecraft:piglin_brute"|"minecraft:pillager"|
        "minecraft:vindicator"|"mite:revenant"|"mite:ghoul"|"mite:wight"|
        "mite:shadow"|"mite:longdead"|"mite:longdead_guardian"|
        "mite:bone_lord"|"mite:ancient_bone_lord")
}
pub fn mix(mut x:u64)->u64{
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);
    x^(x>>31)
}
fn day_at(t:i64)->i64 { t.max(0)/24_000+1 }
fn hp_bonus(day:i64)->f64 { if day<30{0.}else{((day-29) as f64/14.).min(20.)} }
// Roll each armor slot separately. Use defensive equipment only, never weapons or enchantments.
// Low odds at first; after each 32-day step a small chance of the next armor tier opens.
fn armor_tier(day:i64,roll:u64)->Option<usize>{
    if day<30 || roll%100>=((day-30)/4+8).min(75) as u64{return None}
    let earned=((day-30)/32).min(4) as usize;
    Some(if earned==0||((roll>>12)%100)<35{earned}else{earned-1})
}
pub fn stack(h:&dyn Host,id:&str)->Option<ItemStack>{ItemStack::new(h.item_key(&Identifier::parse(id).ok()?)?,1)}
/// 僵尸系变种（食尸鬼、亡魂、暗影、尸妖、僵尸领主、僵尸猪人领主）一律按成年生成，
/// 避免原版僵尸模板的 5% 幼年判定带出小僵尸。
const ZOMBIE_VARIANTS:&[&str]=&["mite:ghoul","mite:revenant","mite:shadow","mite:wight","mite:zombie_lord","mite:zombie_pigman_lord"];
pub fn adult_only(h:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
    if !ZOMBIE_VARIANTS.contains(&e.kind){return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(m)=h.mob(ent)else{return};
    if m.living().baby(h)==Some(true){let _=m.set_baby(h,false);}
}
pub fn spawn(h:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
    if !hostile(e.kind){return}
    let Some(day)=h.level("minecraft:overworld").and_then(|l|l.day_time(h)).map(day_at)else{return};
    if day<30{return}
    let Some(entity)=h.entity(e.entity)else{return};
    // Portal transfers can also produce a fresh join. The persistent tag makes scaling one-shot.
    let Some(tags)=entity.tags(h)else{return};
    if tags.iter().any(|t|t==SCALED){return}
    let Some(l)=h.living(entity)else{return};
    let Some((base,health))=l.attribute_base(h,HP).zip(l.health(h))else{return};
    if !base.is_finite() || base<=0. || !health.is_finite() || health<=0. {return}
    let Some(old_max)=l.max_health(h)else{return};
    let flagged=h.transaction(|h,_|{
        if !entity.add_tag(h,SCALED){return Err(())}
        if !l.set_attribute_base(h,HP,base+hp_bonus(day)){return Err(())}
        if let Some(max)=l.max_health(h) {
            if !l.set_health(h,(max-(old_max-health).max(0.)).max(health).min(max)){return Err(())}
        }
        Ok(())
    });
    if flagged.is_err(){return}
    if crate::variant_armor::equip(h,l,e.kind,e.entity,day){return}
    if humanoid(e.kind){
        let time=h.level("minecraft:overworld").and_then(|l|l.game_time(h)).unwrap_or(0) as u64;
        for (i,(slot,suffix)) in ARMOR.into_iter().enumerate(){
            let Some(tier)=armor_tier(day,mix(time.rotate_left(20)^u64::from(e.entity).wrapping_mul(0x9e3779b97f4a7c15)^(i as u64+1).wrapping_mul(0x517cc1b727220a95)))else{continue};
            if l.equipment(h,slot).is_some(){continue} // keep any natural armor and never overwrite loot
            if let Some(s)=stack(h,&format!("minecraft:{}_{suffix}",TIERS[tier])){
                let s=crate::enchant_table::enchant_gear(h,s,crate::enchant_table::mob_power(day),mix(time.rotate_left(9)^u64::from(e.entity)^(i as u64+1).wrapping_mul(0x517cc1b727220a95)));
                let _=l.set_equipment(h,slot,Some(s));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn first_29_days_are_unmodified() {
        assert_eq!(day_at(0),1);
        assert_eq!(day_at(29*24_000-1),29);
        assert_eq!(day_at(29*24_000),30);
        for d in 1..30 {assert_eq!(hp_bonus(d),0.);assert_eq!(armor_tier(d,0),None);}
        assert!(hp_bonus(30)>0. && hp_bonus(44)>hp_bonus(30));
        assert_eq!(armor_tier(30,0),Some(0));
        assert_eq!(armor_tier(94,0),Some(2));
        assert_eq!(hp_bonus(i64::MAX),20.);
    }
}
