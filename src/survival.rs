use mod_api::*;

fn survival(h:&dyn Host,p:PlayerRef)->bool{
    matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))
}
pub fn is_axe(id:&str)->bool{
    id.starts_with("minecraft:")&&id.ends_with("_axe") ||
    id.starts_with("mite:")&&(id.ends_with("_axe")||id.ends_with("_hatchet"))
}
fn is_pickaxe(id:&str)->bool {
    id.starts_with("minecraft:") && id.ends_with("_pickaxe") ||
        crate::mining::tier(id).is_some()
}
pub fn starter_drops(h:&mut dyn ServerHost,e:&mut LootDropsEvent<'_>){
    let ctx=e.context;
    if ctx.explosion.is_some()||ctx.used{return}
    let Some((_,state))=ctx.block else{return};
    let Some(_)=ctx.player.and_then(|id|h.player(id)).filter(|p|survival(h,*p))else{return};
    let id=ctx.tool.map(|t|t.item().id(h)).unwrap_or_default();
    let block=state.block();
    if block.id(h)=="minecraft:gravel"{
        crate::gravel::drop_nugget(h,e);
        return
    }
    let block_name=block.id(h);
    if let Some(need)=crate::mining::required(&block_name){
        if !crate::mining::harvest_tier(&block_name,&id).is_some_and(|got|got>=need){e.drops.clear();}
        return
    }
    // The starter rule does not cancel breaking. A wrong tool
    // only forfeits drops. Lower-tier pickaxes are left to the engine.
    if (h.block_in_tag(block,"minecraft:logs")==Some(true)&&!is_axe(&id))||
       (h.block_in_tag(block,"minecraft:mineable/pickaxe")==Some(true)&&!is_pickaxe(&id)
         &&!(id=="mite:vibranium_battle_axe"&&matches!(block.id(h).as_str(),
            "minecraft:sandstone"|"minecraft:cut_sandstone"|"minecraft:chiseled_sandstone"|"minecraft:smooth_sandstone"))){
        e.drops.clear();
        return
    }
    // Sand, dirt and gravel retain native loot. A stick fallback on leaves
    // keeps the first flint hatchet accessible without requiring planks.
    if h.block_in_tag(block,"minecraft:leaves")!=Some(true) || (!id.is_empty()&&id!="minecraft:air"){return}
    if e.drops.iter().any(|s|s.item().id(h)=="minecraft:stick"){return}
    let Ok(key)=Identifier::parse("minecraft:stick")else{return};
    let Some(out)=h.item_key(&key).and_then(|k|ItemStack::new(k,1))else{return};
    e.drops.push(out);
}
/// 上次已应用的结果：(是否生存模式, 当时经验等级, 营养写入代数, 重置代号)。
/// 都没变就不必再读属性、解析 Identifier：典型 tick 只剩 3 次轻量宿主查询。
static RESET:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
/// 实体离开世界 / 玩家死亡或重生时调用：下次 tick 强制重新应用生命上限
/// （死亡会清掉瞬态属性修饰符，缓存必须失效）。
pub fn forget(_id:u32){RESET.fetch_add(1,std::sync::atomic::Ordering::Relaxed);}
pub fn player_tick(side:HostSide<'_>,e:&mut PlayerTickPostEvent){
    let HostSide::Server(h)=side else{return};
    let p=e.player;
    let surv=matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure));
    let Some(xp)=p.experience(h)else{return};
    let Some(living)=h.living(p.entity()) else{return};
    const HEALTH:&str="minecraft:max_health";
    let Ok(key)=Identifier::parse("mite:survival_hearts")else{return};
    let mods=living.attribute_modifiers(h,HEALTH).unwrap_or_default();
    let old=mods.iter().find(|m|m.id==key);
    if !surv{
        if old.is_some(){let _=living.remove_attribute_modifier(h,HEALTH,&key);}
        return
    }
    // 生命上限随等级提升：每 5 级 +2，最高 40 点（20 颗心）。营养系统的蛋白质
    // 生命加成也计入总上限，因此这里预留它的份额，保证最终总上限不超过 40。
    // 对齐参考客户端：Math.max(Math.min(6 + level / 5 * 2, 40), 6)。
    let target=(6.0+2.0*((xp.level/5).min(17)) as f64).clamp(6.0,40.0);
    let bonus=crate::nutrition::protein_bonus(h,p);
    let base=living.attribute_base(h,HEALTH).unwrap_or(20.);
    let value=(target-base-bonus).max(-base);
    if old.is_none_or(|m|m.amount!=value){
        let _=living.replace_attribute_modifier(h,HEALTH,AttributeModifier::new(key.clone(),value,AttributeOperation::AddValue),ModifierLifetime::Transient);
    }
    // 每次 tick 核对实际上限/当前血量：死亡重生后瞬态修饰符被清空时立即补回，
    // 等级归零后把超过新上限的血量钳回上限（例如 20 → 6）。
    if living.max_health(h).is_none_or(|m|(f64::from(m)-target).abs()>0.01){
        let _=living.remove_attribute_modifier(h,HEALTH,&key);
        let _=living.replace_attribute_modifier(h,HEALTH,AttributeModifier::new(key.clone(),value,AttributeOperation::AddValue),ModifierLifetime::Transient);
    }
    if living.health(h).is_some_and(|hp|f64::from(hp)>target+0.01){
        let _=living.set_health(h,target as f32);
    }
}
