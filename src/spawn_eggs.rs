//! 2.1.0 的刷怪蛋模板会按 minecraft: 命名空间取模板实体，导致贝爷变种刷怪蛋
//! 只生成原版僵尸/骷髅。这里自己接管 use_on：服务端按物品 id 召唤 mite:<变种>。
use mod_api::*;

const EGGS:&[&str]=&[
    "ancient_bone_lord","black_widow_spider","blob","bone_lord","clay_golem","compressed_skeleton",
    "copperspine","demon_spider","dire_wolf","earth_elemental","fire_elemental","ghoul",
    "giant_vampire_bat","hellhound","hoary_silverfish","infernal_creeper","invisible_stalker","jelly",
    "longdead_guardian","longdead","netherspawn","nightwing","ooze","phase_spider","pudding",
    "revenant","shadow","vampire_bat","wandering_witch","wight","wood_spider","zombie_lord",
    "zombie_pigman_lord",
];

pub fn register(r:&mut dyn Registrar){
    for name in EGGS{
        let k=r.item_key(&format!("mite:{name}_spawn_egg"));
        r.item_part(k,SpawnEggPart);
    }
}

struct SpawnEggPart;
#[mod_api::horizon_part]
impl ItemPart for SpawnEggPart{
    fn use_on(&self,side:HostSide<'_>,e:&mut UseOnEvent<'_>)->Option<InteractionResult>{
        // 客户端只做预测：返回 Success 阻止模板刷怪蛋自己再生成一只原版生物。
        let HostSide::Server(h)=side else{return Some(InteractionResult::Success)};
        let id=e.stack.item().id(h);
        let Some(name)=id.strip_prefix("mite:").and_then(|s|s.strip_suffix("_spawn_egg"))else{return None};
        if !EGGS.contains(&name){return None}
        let kind=format!("mite:{name}");
        let [x,y,z]=e.hit.point;
        let [fx,fy,fz]=e.face;
        // 点在方块表面上，沿点击面法线挪半个方块，等效于原版刷怪蛋生成位置。
        let pos=[x+fx as f64*0.5,y+fy as f64*0.5,z+fz as f64*0.5];
        let dim=h.dimension().to_string();
        if h.summon(&dim,&kind,pos,Compound::new()).is_none(){return Some(InteractionResult::Fail)}
        if let Some(p)=h.player(e.player)
            && matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){
            let _=h.transaction(|h,_|{
                let slot=u32::try_from(p.selected_slot(h).ok_or(())?).map_err(|_|())?;
                if slot>8{return Err(())}
                let current=h.living(p.entity()).and_then(|l|l.hand_item(h,Hand::Main)).ok_or(())?;
                if &current!=e.stack{return Err(())}
                p.set_inventory_slot(h,slot,current.shrink(1)).map_err(|_|())?;
                Ok(())
            });
        }
        Some(InteractionResult::Success)
    }
}
