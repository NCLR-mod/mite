use mod_api::*;
const HP:&str="minecraft:max_health";
const ATK:&str="minecraft:attack_damage";
const RANGE:&str="minecraft:follow_range";
const SPEED:&str="minecraft:movement_speed";
const RESIST:&str="minecraft:knockback_resistance";
fn text(t:Option<&Tag>)->Option<String>{match t?{Tag::String(s)=>Some(s.to_string_lossy()),_=>None}}
fn num(t:Option<&Tag>)->Option<f64>{match t?{
    Tag::Double(v)=>Some(f64::from_bits(*v)),Tag::Float(v)=>Some(f32::from_bits(*v).into()),
    Tag::Int(v)=>Some((*v).into()),Tag::Short(v)=>Some((*v).into()),Tag::Byte(v)=>Some((*v).into()),_=>None
}}
fn near(a:f64,b:f64)->bool{(a-b).abs()<0.00001}
fn migrated_keys(kind:&str,nbt:&Compound,attrs:&[Tag])->Option<&'static [&'static str]>{
    let val=|id:&str|attrs.iter().find(|t|text(t.get("id")).as_deref()==Some(id))
        .and_then(|t|num(t.get("base"))).unwrap_or(-100.);
    let hp=val(HP);let atk=val(ATK);let r=val(RANGE);let speed=val(SPEED);
    let age_match=|hp0:f64,atk0:f64,hpdiv:f64,atkdiv:f64|{
        hp>=hp0&&atk>=atk0&&near((hp-hp0)*hpdiv,(atk-atk0)*atkdiv)
    };
    // Detect the previous release's paired base values only. Don't reset
    // arbitrary named, commanded or other mods' mobs wholesale.
    match kind {
        "minecraft:zombie"|"minecraft:husk"|"minecraft:drowned"|"minecraft:zombie_villager"
            if r==64.&&near(speed,0.23)&&age_match(50.,10.,14.,48.)&& (0. ..=0.1).contains(&val(RESIST))=>
            Some(&[HP,ATK,RANGE,SPEED,RESIST]),
        "minecraft:zombified_piglin" if r==40.&&near(speed,0.25)&&age_match(50.,8.,12.,48.)&&
            (0. ..=0.1).contains(&val(RESIST))=>Some(&[HP,ATK,RANGE,SPEED,RESIST]),
        "minecraft:skeleton"|"minecraft:stray"|"minecraft:bogged"|"minecraft:wither_skeleton"
            if near(atk,14.4)&&r==64.&&near(speed,0.30)=>Some(&[HP,ATK,RANGE,SPEED]),
        "minecraft:spider" if r==64.&&age_match(18.,6.,28.,90.)=>Some(&[HP,ATK,RANGE]),
        "minecraft:cave_spider" if hp==16.&&atk==4.&&r==28.=>Some(&[HP,ATK,RANGE]),
        "minecraft:creeper" if hp>=18.&&r==64.&&near(speed,0.25)&&num(nbt.get(&"Fuse".into())).is_some_and(|v|v>=45.)=>Some(&[HP,RANGE,SPEED]),
        "minecraft:enderman" if hp==80.&&atk==20.&&near(speed,0.30)=>Some(&[HP,ATK,SPEED]),
        "minecraft:blaze" if hp==40.&&atk==6.=>Some(&[HP,ATK]),
        _=>None
    }
}
pub fn join(h:&mut dyn ServerHost,e:&mut EntityJoinLevelEvent<'_>)->Flow{
    if e.kind=="mite:infernal_creeper"&&!e.loaded_from_disk{
        if let Some(entity)=h.entity(e.entity){
            let mut edit=Compound::new();edit.insert("ExplosionRadius".into(),Tag::Byte(6));
            let _=entity.merge_nbt(h,edit);
        }
    }
    if !e.loaded_from_disk{crate::mob_progress::spawn(h,e);return Flow::Continue}
    if !matches!(e.kind,"minecraft:zombie"|"minecraft:husk"|"minecraft:drowned"|
       "minecraft:zombie_villager"|"minecraft:zombified_piglin"|"minecraft:skeleton"|
       "minecraft:stray"|"minecraft:bogged"|"minecraft:wither_skeleton"|"minecraft:spider"|
       "minecraft:cave_spider"|"minecraft:creeper"|"minecraft:enderman"|"minecraft:blaze"){return Flow::Continue}
    let Some(entity)=h.entity(e.entity)else{return Flow::Continue};
    let Some(nbt)=entity.nbt(h)else{return Flow::Continue};
    let Some(Tag::List(attrs))=nbt.get(&"attributes".into())else{return Flow::Continue};
    let Some(keys)=migrated_keys(e.kind,&nbt,attrs)else{return Flow::Continue};
    let mut kept=attrs.clone();
    // Removing only the saved base lets the entity's vanilla type supply it.
    // Preserve a permanent modifier list even on one of those attributes.
    kept.retain_mut(|tag|{
        if !text(tag.get("id")).as_deref().is_some_and(|id|keys.contains(&id)){return true}
        let Tag::Compound(row)=tag else{return true};
        if row.get(&"modifiers".into()).is_none(){return false}
        row.remove(&"base".into());true
    });
    let mut delta=Compound::new();
    delta.insert("attributes".into(),Tag::List(kept));
    if e.kind=="minecraft:creeper"{delta.insert("Fuse".into(),Tag::Short(30));}
    let _=entity.merge_nbt(h,delta);
    Flow::Continue
}
