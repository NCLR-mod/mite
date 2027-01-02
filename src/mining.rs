use mod_api::*;
pub const MITHRIL:&str="mite:mithril_ore";
pub const ADAMANTIUM:&str="mite:adamantium_ore";
pub fn required(k:&str)->Option<u8>{
    match k {"minecraft:obsidian"|"minecraft:crying_obsidian"=>Some(3),"mite:silver_ore"|"mite:deepslate_silver_ore"=>Some(2),MITHRIL|"mite:deepslate_mithril_ore"=>Some(3),ADAMANTIUM|"mite:deepslate_adamantium_ore"|"mite:mantle"=>Some(4),_=>None}
}
pub fn tier(k:&str)->Option<u8>{
    Some(match k{
        "minecraft:wooden_pickaxe"|"minecraft:golden_pickaxe"=>0,
        "minecraft:copper_pickaxe"|"minecraft:stone_pickaxe"|"mite:copper_pickaxe"|"mite:copper_war_hammer"=>2,
        "minecraft:iron_pickaxe"|"mite:iron_pickaxe"|"minecraft:diamond_pickaxe"|"mite:iron_war_hammer"=>3,
        "mite:ancient_metal_pickaxe"|"mite:ancient_metal_war_hammer"|"mite:mithril_pickaxe"|"mite:mithril_war_hammer"|"minecraft:netherite_pickaxe"=>4,
        "mite:adamantium_pickaxe"|"mite:adamantium_war_hammer"=>5,
        "mite:vibranium_pickaxe"|"mite:vibranium_war_hammer"=>6,
        _=>return None,
    })
}
pub fn harvest_tier(block:&str,tool:&str)->Option<u8>{
    if block=="mite:mantle"&&tool=="minecraft:diamond_pickaxe"{return Some(4)}
    if matches!(block,ADAMANTIUM|"mite:deepslate_adamantium_ore") &&
        !matches!(tool,"mite:mithril_pickaxe"|"mite:mithril_war_hammer"|
                "mite:adamantium_pickaxe"|"mite:adamantium_war_hammer"|
                "mite:vibranium_pickaxe"|"mite:vibranium_war_hammer"){return None}
    tier(tool)
}
fn held(h:&dyn Host,id:u32)->Option<String>{
    h.living(h.entity(id)?)?.hand_item(h,Hand::Main).map(|s|s.item().id(h))
}
// Stock iOS ABI exposes only the global numeric state on HarvestCheck,
// without a usable inverse lookup. Pair the synchronous server callbacks by
// player, dimension and position; never infer a custom ore from cleared air.
type BreakKey=(u32,String,[i32;3]);
static HARVEST:std::sync::Mutex<std::collections::BTreeMap<BreakKey,String>>=
    std::sync::Mutex::new(std::collections::BTreeMap::new());
pub fn clear_breaks(){if let Ok(mut pending)=HARVEST.lock(){pending.clear();}}
pub fn harvest(side:HostSide<'_>,e:&mut PlayerHarvestCheckEvent){
    let server=matches!(side,HostSide::Server(_));
    let h:&dyn Host=match side{HostSide::Server(h)=>&*h,HostSide::Client(h)=>h};
    let dim=h.dimension().to_string();
    let remembered=if server{HARVEST.lock().ok().and_then(|mut p|p.remove(&(e.player,dim.clone(),e.pos)))}else{None};
    let block=remembered.or_else(|| h.level(&dim)?.block_state(h,e.pos).map(|s|s.block().id(h)));
    let Some(block)=block else{return};
    let Some(need)=required(&block)else{return};
    e.can_harvest=held(h,e.player).as_deref().and_then(|k|harvest_tier(&block,k))
        .is_some_and(|tier|tier>=need);
}
fn matches_blocks(h:&dyn Host,key:BlockKey,name:&str,blocks:&Tag)->bool{
    match blocks{
        Tag::String(id)=>{
            let id=id.to_string_lossy();
            id.strip_prefix('#').map_or(id==name,|tag|h.block_in_tag(key,tag)==Some(true))
        }
        Tag::List(ids)=>ids.iter().any(|id|matches_blocks(h,key,name,&id)),
        _=>false,
    }
}
fn num(t:Option<&Tag>)->Option<f32>{
    match t{Some(Tag::Double(x))=>Some(f64::from_bits(*x) as f32),Some(Tag::Float(x))=>Some(f32::from_bits(*x)),Some(Tag::Int(x))=>Some(*x as f32),_=>None}
}
// Match the same first speed rule / first correct_for_drops rule as the
// modern engine, including inherited defaults and incorrect-for-tier tags.
fn native_tool(h:&dyn Host,held:Option<&ItemStack>,b:BlockKey,name:&str)->(f32,bool){
    let Some(held)=held else{return (1.,false)};
    let patch=held.components().map(|c|c.as_nbt());
    let tool=if patch.is_some_and(|c|c.contains_key(&"!minecraft:tool".into())){None}
        else{patch.and_then(|p|p.get(&"minecraft:tool".into())).cloned().or_else(||h.item_default_component(held.item(),"minecraft:tool"))};
    let Some(Tag::Compound(t))=tool else{return (1.,false)};
    let (mut speed,mut correct)=(None,None);
    if let Some(Tag::List(rules))=t.get(&"rules".into()){
        for rule in rules.iter(){
            let Tag::Compound(row)=rule else{continue};
            if row.get(&"blocks".into()).is_some_and(|a|matches_blocks(h,b,name,a)){
                if speed.is_none(){speed=num(row.get(&"speed".into()));}
                if correct.is_none(){
                    if let Some(Tag::Byte(v))=row.get(&"correct_for_drops".into()){correct=Some(*v!=0);}
                }
                if speed.is_some()&&correct.is_some(){break}
            }
        }
    }
    (speed.or_else(||num(t.get(&"default_mining_speed".into()))).unwrap_or(1.),correct.unwrap_or(false))
}
pub fn speed(mut side:HostSide<'_>,e:&mut PlayerBreakSpeedEvent)->Flow{
    if !e.new_speed.is_finite()||e.new_speed<=0.{return Flow::Continue}
    let player=match &mut side{
        HostSide::Client(h)=>h.local_player().filter(|p|p.entity().id()==e.player),
        HostSide::Server(h)=>{
            h.players().acting_player().filter(|p|p.entity().id()==e.player)
        }
    };
    let h:&dyn Host=match &side{HostSide::Server(h)=>&**h,HostSide::Client(h)=>*h};
    if player.is_some_and(|p|p.game_mode(h)==Some(GameMode::Creative)){return Flow::Continue}
    let Some(state)=h.level(&h.dimension().to_string()).and_then(|l|l.block_state(h,e.pos)) else{return Flow::Continue};
    let block=state.block();
    let name=block.id(h);
    let tag=|name|h.block_in_tag(block,name)==Some(true);
    let leaves=tag("minecraft:leaves");
    let logs=tag("minecraft:logs");
    let axe=logs||tag("minecraft:mineable/axe");
    let shovel=tag("minecraft:mineable/shovel")||matches!(name.as_str(),"minecraft:dirt"|"minecraft:grass_block"|"minecraft:coarse_dirt"|"minecraft:sand"|"minecraft:red_sand"|"minecraft:gravel");
    let hoe=tag("minecraft:mineable/hoe");
    let web=name=="minecraft:cobweb";
    let need=required(&name);
    let pickaxe=need.is_some()||tag("minecraft:mineable/pickaxe");
    if !(leaves||axe||shovel||hoe||web||pickaxe){return Flow::Continue}
    let stack=h.entity(e.player).and_then(|ent|h.living(ent)).and_then(|l|l.hand_item(h,Hand::Main));
    let tool=stack.as_ref().map(|s|s.item().id(h)).unwrap_or_default();
    let tier=harvest_tier(&name,&tool);
    // Wrong tools used to mine extremely slowly but could still remove
    // the custom ore without a drop. This is a hard gate for mod ores.
    if need.is_some_and(|n|tier.is_none_or(|t|t<n)){
        e.new_speed=0.;
        return Flow::Cancel
    }
    let (vanilla_speed,correct)=native_tool(h,stack.as_ref(),block,&name);
    let effective=need.map_or_else(||{
        (pickaxe&&(tier.is_some()||tool.ends_with("_mattock")||correct))||
        ((axe||leaves)&&crate::survival::is_axe(&tool))||
        (leaves&&tool.ends_with("shears"))||(web&&tool.ends_with("shears"))||
        (shovel&&(tool.ends_with("_shovel")||tool.ends_with("_mattock")))||
        (hoe&&(tool.ends_with("_hoe")||tool.ends_with("_mattock")))
    },|need|tier.is_some_and(|t|t>=need));
    let harvest=need.map_or(!pickaxe&&!web||correct,|need|tier.is_some_and(|t|t>=need));
    let level=stack.as_ref().map_or(0,|s|crate::mite_enchant::stack_level(s,"minecraft:efficiency"));
    let modern_eff=if vanilla_speed>1.&&level>0{(level*level+1) as f32}else{0.};
    let env=e.new_speed/(vanilla_speed+modern_eff).max(1.);
    let rank=player.and_then(|p|p.experience(h)).map_or(0,|xp|xp.level);
    let food=player.and_then(|p|p.food(h)).is_none_or(|f|f.level>0||f.saturation>0.);
    let nutrition=player.map_or(1.,|p|crate::nutrition::multiplier(crate::nutrition::vitamin(h,p)));
    let bonus=if effective&&crate::tool_progress_rules::tool(&tool).is_some(){
        stack.as_ref().map_or(0.,|s|{
            let dry=crate::tool_progress::mining_bonus(s,false);
            let wet=crate::tool_progress::mining_bonus(s,true);
            if wet>dry&&player.is_some_and(|p|{
                p.entity().is_in_water(h)==Some(true)||(matches!(&side,HostSide::Server(_))&&p.entity().position(h).is_some_and(|v|
                    h.level(&h.dimension().to_string()).and_then(|l|l.is_raining_at(h,v.map(|x|x.floor() as i32)))==Some(true)))
            }){wet}else{dry}
        })
    }else{0.};
    e.new_speed=crate::mining_rules::speed(crate::mining_rules::strength_with_bonus(&tool,effective,leaves,web,level,bonus),
        env,rank,food,crate::mining_rules::hardness_ratio(&name,leaves,logs),harvest)*nutrition;
    Flow::Continue
}


/// Server-side backstop for a completed break request. Normal stone/logs and
/// vanilla ores still obey the existing vanilla/starter drop rules.
pub fn deny_ore_break(h:&mut dyn ServerHost,e:&BreakBlockEvent<'_>)->Flow{
    let block=e.state.block().id(h);
    let Some(p)=h.players().acting_player()else{return Flow::Continue};
    if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return Flow::Continue}
    let key=(p.entity().id(),h.dimension().to_string(),e.pos);
    if let Ok(mut pending)=HARVEST.lock(){pending.remove(&key);}
    let Some(need)=required(&block)else{return Flow::Continue};
    let item=held(h,p.entity().id());
    if !item.as_deref().and_then(|k|harvest_tier(&block,k)).is_some_and(|t|t>=need){return Flow::Cancel}
    if let Ok(mut pending)=HARVEST.lock(){pending.insert(key,block);}
    Flow::Continue
}

/// 黑曜石改为铁镐（tier>=3）即可正常采集，并保证铁镐破坏时有掉落。
pub fn obsidian_loot(h:&mut dyn ServerHost,e:&mut LootDropsEvent<'_>){
    let ctx=e.context;
    let Some((_,state))=ctx.block else{return};
    let block=state.block().id(h);
    if !matches!(block.as_str(),"minecraft:obsidian"|"minecraft:crying_obsidian"){return}
    if e.drops.iter().any(|s|s.item().id(h)==block){return}
    let tool=ctx.tool.map(|s|s.item().id(h)).unwrap_or_default();
    if !harvest_tier(&block,&tool).is_some_and(|t|t>=3){return}
    let Ok(key)=Identifier::parse(&block)else{return};
    let Some(stack)=h.item_key(&key).and_then(|k|ItemStack::new(k,1))else{return};
    e.drops.push(stack);
}

/// 模组矿石掉落兜底：正确工具采集后若引擎掉落表未给出自身，补发 1 个矿石方块。
/// 覆盖银/秘银/艾德曼的普通与深层变种，避免地下世界挖掉后空手。
pub fn ore_loot(h:&mut dyn ServerHost,e:&mut LootDropsEvent<'_>){
    let ctx=e.context;
    let Some((_,state))=ctx.block else{return};
    let block=state.block().id(h);
    if !matches!(block.as_str(),"mite:silver_ore"|"mite:deepslate_silver_ore"|
        "mite:mithril_ore"|"mite:deepslate_mithril_ore"|
        "mite:adamantium_ore"|"mite:deepslate_adamantium_ore"){return}
    let tool=ctx.tool.map(|s|s.item().id(h)).unwrap_or_default();
    let Some(need)=required(&block)else{return};
    if !harvest_tier(&block,&tool).is_some_and(|t|t>=need){return}
    if e.drops.iter().any(|s|s.item().id(h)==block){return}
    let Ok(key)=Identifier::parse(&block)else{return};
    if let Some(stack)=h.item_key(&key).and_then(|k|ItemStack::new(k,1)){e.drops.push(stack);}
}

/// 原版铜矿（含深层变种）只掉落 1 个粗铜；保留精准采集掉方块与错误工具无掉落。
pub fn copper_loot(h:&mut dyn ServerHost,e:&mut LootDropsEvent<'_>){
    let ctx=e.context;
    let Some((_,state))=ctx.block else{return};
    let block=state.block().id(h);
    if !matches!(block.as_str(),"minecraft:copper_ore"|"minecraft:deepslate_copper_ore"){return}
    if !e.drops.iter().any(|s|s.item().id(h)=="minecraft:raw_copper"){return}
    e.drops.clear();
    let Ok(key)=Identifier::parse("minecraft:raw_copper")else{return};
    if let Some(stack)=h.item_key(&key).and_then(|k|ItemStack::new(k,1)){e.drops.push(stack);}
}
