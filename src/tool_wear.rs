use mod_api::*;
use std::{collections::BTreeMap,sync::Mutex};
use crate::mining_rules;
const SUFFIXES:[&str;13]=["war_hammer","battle_axe","pickaxe","mattock","hatchet","shovel","shears","scythe","dagger","sword","knife","axe","hoe"];
fn family(id:&str)->Option<&'static str>{
    if !id.starts_with("mite:"){return None}
    SUFFIXES.into_iter().find(|suffix| id.strip_suffix(suffix).is_some_and(|s|s.ends_with('_')))
}
#[derive(Clone)]
struct Wear{stack:ItemStack,amount:i32}
static PENDING:Mutex<BTreeMap<u32,Wear>>=Mutex::new(BTreeMap::new());
pub fn clear(){if let Ok(mut p)=PENDING.lock(){p.clear();}}
pub fn leave(entity:u32){if let Ok(mut p)=PENDING.lock(){p.remove(&entity);}}
pub fn register(r:&mut dyn Registrar){
    // Generated from the tool IDs that are actually in the pack.
    for id in include!("tool_wear_ids.rs"){
        if !id.is_empty(){let key=r.item_key(id);r.item_part(key,MiningWear);}
    }
}
fn ratio(family:&str,sandstone:bool,crops:bool,soft:bool)->f32{
    let axe=if sandstone{1.875}else{1.};
    match family{
        "war_hammer"=>2./3.,"axe"=>axe,"hatchet"=>axe*4./3.,"battle_axe"=>axe*1.25,
        "shovel"=>0.5,"mattock"=>0.4,"hoe"|"sword"|"dagger"=>2.,
        "scythe"=>if crops{0.5}else{2.},"knife"=>if soft{0.5}else{1.},_=>1.
    }
}
fn wear(hardness:f32,base:f32,durable:u32)->i32{
    let bare=(hardness*100.*base).floor().max((100.*base/20.).floor()).max(1.);
    (bare*(1.-0.1*durable.min(10) as f32).max(0.)).floor().clamp(0.,i32::MAX as f32) as i32
}
fn portable(id:&str,be:bool)->bool{
    be||matches!(id,"minecraft:crafting_table"|"minecraft:torch"|"minecraft:wall_torch"|"minecraft:redstone_wire"|"minecraft:ladder"|
          "minecraft:lever"|"minecraft:lantern"|"minecraft:soul_lantern"|"minecraft:carpet")
        ||id.ends_with("_button")||id.ends_with("_carpet")||id.ends_with("_pressure_plate")
}
pub fn removed(h:&mut dyn ServerHost,e:&PlayerDestroyedBlockEvent){
    let Some(p)=h.players().acting_player()else{return};
    let id=p.entity().id();
    // A later block must not consume any pending debit belonging to an earlier block.
    leave(id);
    if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return}
    let Some(stack)=h.living(p.entity()).and_then(|l|l.hand_item(h,Hand::Main))else{return};
    let name=stack.item().id(h);
    let Some(k)=family(&name)else{return};
    let block=e.state.block();
    let kind=block.id(h);
    let tag=|s|h.block_in_tag(block,s)==Some(true);
    let logs=tag("minecraft:logs");
    let leaves=tag("minecraft:leaves");
    let web=kind=="minecraft:cobweb";
    let crop=matches!(kind.as_str(),"minecraft:wheat"|"minecraft:short_grass"|"minecraft:tall_grass");
    let sandstone=matches!(kind.as_str(),"minecraft:sandstone"|"minecraft:red_sandstone"|"minecraft:cut_sandstone"|"minecraft:smooth_sandstone"|"minecraft:chiseled_sandstone");
    let shovel=tag("minecraft:mineable/shovel");
    let pick=tag("minecraft:mineable/pickaxe")||crate::mining::required(&kind).is_some();
    let axe=tag("minecraft:mineable/axe")||logs||leaves;
    let hard=if kind=="minecraft:stone"{2.4}else if logs{1.2}else if leaves{0.2}
        else{let native=h.block_states().destroy_speed(e.state).unwrap_or(0.);
            native/mining_rules::hardness_ratio(&kind,leaves,logs).max(0.01)};
    let eligible=match k{
        "war_hammer"|"pickaxe"=>pick,
        "battle_axe"=>axe||sandstone,"hatchet"|"axe"=>axe,
        "shovel"=>shovel,"mattock"=>shovel||tag("minecraft:mineable/hoe"),
        "hoe"=>tag("minecraft:mineable/hoe"),"scythe"=>crop||tag("minecraft:mineable/hoe"),
        "shears"=>leaves||web||tag("minecraft:wool")||crop,
        "knife"=>leaves||web||crop||tag("minecraft:wool"),
        "sword"|"dagger"=>web||crop,
        _=>false
    };
    let durable=stack.components().map(Compound::from).and_then(|c|
        match c.get(&"minecraft:custom_data".into()){
           Some(Tag::Compound(nbt))=>match nbt.get(&"modifiers".into()){
               Some(Tag::Compound(m))=>match m.get(&"durability_modifier".into()){
                  Some(Tag::Int(level))=>Some((*level).clamp(0,10) as u32),_=>None
               },_=>None
           },_=>None
        }).unwrap_or(0);
    let valid=eligible&&hard.is_finite()&&hard>0.&&!portable(&kind,e.block_entity.is_some())
        &&crate::mining::required(&kind).is_none_or(|need|crate::mining::harvest_tier(&kind,&name).is_some_and(|tier|tier>=need));
    if valid&&!matches!(k,"sword"|"dagger"){crate::tool_progress::mined(h,p,&stack);}
    let amount=if !valid{0}
        else{wear(hard,ratio(k,sandstone,crop,tag("minecraft:wool")||leaves||crop),durable)};
    // The native mining wear call follows the harvest decision and its
    // held-stack snapshot. Replacing that call keeps the last block's loot.
    if let Ok(mut queue)=PENDING.lock(){queue.insert(id,Wear{stack,amount});}
}
struct MiningWear;
#[mod_api::horizon_part]
impl ItemPart for MiningWear{
    fn tooltip(&self,h:&dyn ClientHost,e:&mut TooltipEvent<'_>){crate::tool_progress::tooltip(h,e.stack,e.lines);}
    fn damage_item(&self,_:&mut dyn ServerHost,e:&mut DamageItemEvent<'_>)->Flow{
        let Some(owner)=e.entity else{return Flow::Continue};
        if let Some(p)=PENDING.lock().ok().and_then(|mut m|m.remove(&owner.entity().id())){
            if &p.stack==e.stack&&!e.break_now{e.amount=p.amount;return Flow::Continue}
        }
        if e.amount>0&&!e.break_now{let factor=crate::tool_progress::durable(e.stack);
            e.amount=if factor<=0.{0}else{(e.amount as f32*factor).floor().max(1.) as i32};}
        Flow::Continue
    }
}
