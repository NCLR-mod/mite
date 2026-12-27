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
/// player_food_rules / player_set_food_rules 是 2026-12-16（NCLR commit e1a5ec6）
/// 才追加的新主机调用。尚不含该提交的 NCLR 构建（包括不少 26.3 安装包）一旦被调用
/// 就会 wasm trap 并停用整组模组，导致生命/饱食上限/饱和度封顶/挖掘速度全部失效。
/// 因此默认关闭，只有确认主机已带该接口后在 mite-server.toml 设
/// native_food_rules = true 才启用；其余情况走旧的增量缩放路径。
static NATIVE:AtomicBool=AtomicBool::new(false);
pub fn set_native(on:bool){NATIVE.store(on,Ordering::Relaxed);}
pub fn native_enabled()->bool{NATIVE.load(Ordering::Relaxed)}
/// 原生 FoodRules 模式（需新主机）：开局 3 格（6 点），每 5 级增加 1 格，
/// 最高 10 格（20 点）。引擎的 FoodRules::max_level 上限就是 20，
/// horizon-world/src/food.rs 的 MAX_FOOD=20 也把全部逻辑封死在 10 格。
pub fn cap_for_level(_level:i32)->i32{20}
pub fn rules_for(cap:i32)->FoodRules{
    let cap=cap.clamp(6,20);
    FoodRules{
        max_level:cap,
        // 原版 20 点中 >6 可疾跑，换算成食物容量的 30%，否则容量只有 6 点时永远无法疾跑。
        sprint_threshold:cap as f32*0.30,
        // 原版满 20 点且带饱和度时快速回血：换算成满格。
        saturated_regen_min_food:cap,
        // 只有吃饱（满格）才允许自然回血：不再 18/20 就缓慢自愈。
        natural_regen_min_food:cap,
        peaceful_saturation_cap:cap as f32,
    }
}
pub fn cap(h:&dyn Host,p:PlayerRef)->Option<i32>{
    let xp=p.experience(h)?;
    Some(cap_for_level(xp.level))
}
/// 再生护甲触发门槛：原生规则按当前饱食上限的 90%；默认原版条按 18/20。
pub fn regen_threshold(h:&dyn Host,p:PlayerRef)->i32{
    cap(h,p).map_or(5,|c|(c*9+5)/10)
}
/// 默认（旧主机）路径的内部原版上限仍为 20 点，但每 tick 强制把实际
/// 饱食/饱和度压到 6 点（3 格），不再随等级涨到 10 格。
/// 引擎 FoodRules::max_level 只能到 20 点（10 格），健康上限已扩到 40 点
/// （20 颗心），饱食条无法再跟着扩到 20 格；旧客户端也不一定响应自定义
/// health_hud。因此按用户要求退回“默认 10 格满格”，通过把每次实际消耗翻倍
/// （饱食/饱和度每下降 1 点再追加扣 1 点）保持生存压力。
const LEGACY_FOOD_CAP:i32=20;
#[derive(Clone,Copy)]
struct Before{level:i32,saturation:f32}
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
    if !survival(h,p){return}
    let Some(f)=p.food(h) else{return};
    if let Ok(mut m)=BEFORE.lock(){
        if m.len()>=1024{m.clear();}
        m.insert(p.uuid(),Before{level:f.level.clamp(0,LEGACY_FOOD_CAP),saturation:f.saturation.max(0.0)});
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
fn native_food_tick(h:&mut dyn ServerHost,p:PlayerRef,cap:i32){
    let rules=rules_for(cap);
    if p.food_rules(h)!=Some(rules){
        let _=p.set_food_rules(h,rules);
    }
    clamp_food(h,p,cap);
}
/// 玩家 tick 后同步饱食上限；旧主机走增量缩放，开启原生规则时用引擎 FoodRules。
/// 无论哪条路径，都额外加速饱和度消耗并刷新自然回血快照。
pub fn food_tick(h:&mut dyn ServerHost,p:PlayerRef){
    if !survival(h,p){
        if let Ok(mut m)=SNAP.lock(){m.remove(&p.entity().id());}
        if let Ok(mut m)=BEFORE.lock(){m.remove(&p.uuid());}
        return;
    }
    let Some(cap)=cap(h,p)else{return};
    let cap=cap.clamp(6,LEGACY_FOOD_CAP);
    if native_enabled(){native_food_tick(h,p,cap)}else{clamp_food(h,p,cap)}
    extra_saturation_decay(h,p);
    update_snapshot(h,p,cap);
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
