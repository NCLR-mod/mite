use mod_api::*;
use std::sync::atomic::{AtomicBool,Ordering};
pub fn register(r:&mut dyn Registrar){
    let mut d=DimensionSettings::default();
    d.biome="mite:underworld_caverns".into();
    d.noise_settings="mite:underworld_stone".into();
    d.has_skylight=false;
    d.has_ceiling=true;
    d.skybox="none".into();
    d.has_fixed_time=true;
    d.can_start_raid=false;
    r.register_dimension("underworld",d);
}
/// NCLR 2.5.2 原生 FoodRules：0 级 3 格，每 5 级增加 1 格，35 级封顶。
/// 负经验等级仍保留 3 格；不得把生命上限 40 点套到食物上限。
pub fn cap_for_level(level:i32)->i32{6+2*(level.max(0)/5).min(7)}
pub fn rules_for(cap:i32)->FoodRules{
    let cap=cap.clamp(6,20);
    FoodRules{
        max_level:cap,
        sprint_threshold:cap as f32*0.30,
        saturated_regen_min_food:cap,
        natural_regen_min_food:cap,
        peaceful_saturation_cap:cap as f32,
    }
}
pub fn cap(h:&dyn Host,p:PlayerRef)->Option<i32>{
    let xp=p.experience(h)?;
    Some(cap_for_level(xp.level))
}
/// 再生护甲仍在饱食上限的约 90% 时生效。
pub fn regen_threshold(h:&dyn Host,p:PlayerRef)->i32{
    cap(h,p).map_or(5,|c|(c*9+5)/10)
}
#[derive(Clone,Copy)]
struct Before{saturation:f32}
static BEFORE:std::sync::Mutex<std::collections::BTreeMap<u128,Before>>=std::sync::Mutex::new(std::collections::BTreeMap::new());
/// 实体网络 id -> 当前是否处于“可被引擎自然回血”的状态（生存/冒险、饱食达到回血线、没有再生药水效果）。
/// living_heal 钩子只能拿到实体 id，不能回查 host，因此每 tick 在服务端刷新这份快照。
static SNAP:std::sync::Mutex<std::collections::BTreeMap<u32,bool>>=std::sync::Mutex::new(std::collections::BTreeMap::new());
static FREE_HEAL:AtomicBool=AtomicBool::new(false);
/// 每次引擎因消耗饱和度/疲劳而扣掉 1 点饱和度时，额外再扣等量（1.0 = 饱和度总下降速度翻倍）。
const EXTRA_SAT_MULT:f32=1.0;
const NATURAL_HEAL_SCALE:f32=0.5;

fn survival(h:&dyn Host,p:PlayerRef)->bool{
    matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))
}
/// 模组自身提供的额外治疗（胸部再生附魔、吸血附魔）不参与自然回血减速。
pub fn free_heal<F:FnOnce()>(f:F){
    FREE_HEAL.store(true,Ordering::Relaxed);
    f();
    FREE_HEAL.store(false,Ordering::Relaxed);
}
pub fn reset(){
    if let Ok(mut m)=BEFORE.lock(){m.clear();}
    if let Ok(mut m)=SNAP.lock(){m.clear();}
    FREE_HEAL.store(false,Ordering::Relaxed);
}

pub fn food_pre(side:HostSide<'_>,e:&mut PlayerTickPreEvent){
    let HostSide::Server(h)=side else{return};
    let p=e.player;
    if !survival(h,p){
        // 游戏模式改变时恢复原版规则，避免创造模式继续携带生存上限。
        if p.food_rules(h).is_some_and(|r|r!=FoodRules::default()){
            let _=p.set_food_rules(h,FoodRules::default());
        }
        return
    }
    let Some(cap)=cap(h,p)else{return};
    // 先应用真实上限再执行引擎进食、疾跑和回血判定，不能只在 tick 后修改数值。
    if !ensure_food_rules(h,p,cap){return}
    clamp_food(h,p,cap);
    let Some(f)=p.food(h) else{return};
    if let Ok(mut m)=BEFORE.lock(){
        if m.len()>=1024{m.clear();}
        m.insert(p.uuid(),Before{saturation:f.saturation.max(0.0)});
    }
}
fn clamp_food(h:&mut dyn ServerHost,p:PlayerRef,cap:i32){
    let Some(f)=p.food(h)else{return};
    let level=f.level.clamp(0,cap);
    if level!=f.level{let _=p.set_food_level(h,level);}
    let saturation=f.saturation.max(0.0).min(level as f32);
    if (saturation-f.saturation).abs()>f32::EPSILON{let _=p.set_saturation(h,saturation);}
}
/// 引擎这一 tick 因疲劳消耗掉的饱和度，按 EXTRA_SAT_MULT 再追加扣一次，让饱和度下降更快。
fn extra_saturation_decay(h:&mut dyn ServerHost,p:PlayerRef){
    let Some(before)=BEFORE.lock().ok().and_then(|mut m|m.remove(&p.uuid()))else{return};
    let Some(f)=p.food(h)else{return};
    let drop=(before.saturation-f.saturation).max(0.0);
    if drop<=0.0{return}
    let saturation=(f.saturation.max(0.0)-drop*EXTRA_SAT_MULT).max(0.0).min(f.level.max(0) as f32);
    if (saturation-f.saturation).abs()>f32::EPSILON{let _=p.set_saturation(h,saturation);}
}
fn update_snapshot(h:&dyn Host,p:PlayerRef,cap:i32){
    let Some(f)=p.food(h)else{return};
    let Some(l)=h.living(p.entity())else{return};
    let regen=l.effects(h).unwrap_or_default().iter().any(|e|e.id.id(h)=="minecraft:regeneration");
    let threshold=regen_threshold(h,p).min(cap);
    let natural=f.level>=threshold&&!regen;
    if let Ok(mut m)=SNAP.lock(){
        if m.len()>=1024{m.clear();}
        m.insert(p.entity().id(),natural);
    }
}
/// 只有真实规则确认写入才允许压低实际饱食量。若宿主未准备好，
/// 下一 tick 重试；避免原版疾跑门槛 6 与贝爷上限 6 互相冲突。
fn ensure_food_rules(h:&mut dyn ServerHost,p:PlayerRef,cap:i32)->bool{
    let rules=rules_for(cap);
    match p.food_rules(h){
        Some(current) if current==rules=>true,
        Some(_)=>p.set_food_rules(h,rules),
        None=>false,
    }
}
/// tick 后处理实际变化和等级下降，不把上限收缩误算成疲劳消耗。
pub fn food_tick(h:&mut dyn ServerHost,p:PlayerRef){
    if !survival(h,p){
        if let Ok(mut m)=SNAP.lock(){m.remove(&p.entity().id());}
        if let Ok(mut m)=BEFORE.lock(){m.remove(&p.uuid());}
        return;
    }
    let Some(cap)=cap(h,p)else{return};
    if !ensure_food_rules(h,p,cap){
        if let Ok(mut m)=BEFORE.lock(){m.remove(&p.uuid());}
        return;
    }
    extra_saturation_decay(h,p);
    clamp_food(h,p,cap);
    update_snapshot(h,p,cap);
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn food_progression(){
        for (level,want) in [(-100,6),(0,6),(4,6),(5,8),(10,10),(30,18),(34,18),(35,20),(85,20),(i32::MAX,20)]{
            assert_eq!(cap_for_level(level),want);
            let r=rules_for(want);
            assert!(r.is_valid());
            assert_eq!(r.max_level,want);
            assert!(r.sprint_threshold<want as f32);
            assert_eq!(r.peaceful_saturation_cap,want as f32);
        }
    }
}
/// 引擎的自然回血（饱食/和平）每次最多 1 点，统一减半：1 点/80 tick → 2 点/160 tick 的实际速度。
/// 瞬时治疗药水（4/8 点）、再生药水效果和模组自身治疗不在此列。
pub fn living_heal(context:&dyn LoopContext,e:&mut LivingHealEvent)->Flow{
    if !matches!(context.side(),LoopSide::Server){return Flow::Continue}
    if FREE_HEAL.load(Ordering::Relaxed){return Flow::Continue}
    if e.amount<=0.0||e.amount>1.0001{return Flow::Continue}
    let natural=SNAP.lock().ok().is_some_and(|m|m.get(&e.entity).copied().unwrap_or(false));
    if natural{e.amount*=NATURAL_HEAL_SCALE;}
    Flow::Continue
}

