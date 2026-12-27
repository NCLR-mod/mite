//! 贝爷营养系统：蛋白质与维生素（0..=100）。
//! 食物在吃完时按 item id 增加对应营养；每 1200 tick 缓慢各消耗 1 点。
//! 蛋白质 >=60 提供 +2 最大生命，>=90 提供 +4；维生素 >=60 提供 +10% 挖掘速度，
//! >=90 提供 +20%。数据保存在玩家 PersistentData 的 mite:nutrition 下。
use mod_api::*;

const ROOT:&str="mite:nutrition";
const PROTEIN:&str="protein";
const VITAMIN:&str="vitamin";
const DECAY:&str="decay";
const START:i32=50;
const DECAY_TICKS:i64=1200;
static GENERATION:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
/// 每次营养写入（进食/衰减/调试）自增；生命上限模块据此判断是否需要重算。
pub fn generation()->u64{GENERATION.load(std::sync::atomic::Ordering::Relaxed)}

/// item id -> (蛋白质, 维生素)
pub fn values(id:&str)->Option<(i32,i32)>{
    Some(match id{
        // 蛋白质类：肉类、蛋、熟食
        "minecraft:cooked_beef"=> (16,0),
        "minecraft:beef"=> (8,1),
        "minecraft:cooked_porkchop"=> (14,0),
        "minecraft:porkchop"=> (7,1),
        "minecraft:cooked_mutton"=> (10,0),
        "minecraft:mutton"=> (5,1),
        "minecraft:cooked_chicken"=> (12,0),
        "minecraft:chicken"=> (6,1),
        "minecraft:cooked_rabbit"=> (10,0),
        "minecraft:rabbit"=> (5,1),
        "minecraft:cooked_cod"=> (10,0),
        "minecraft:cod"=> (5,1),
        "minecraft:cooked_salmon"=> (12,0),
        "minecraft:salmon"=> (6,1),
        "minecraft:egg"=> (4,1),
        "minecraft:rotten_flesh"=> (3,0),
        "minecraft:spider_eye"=> (1,0),
        "minecraft:rabbit_stew"=> (14,10),
        "minecraft:golden_apple"=> (2,10),
        "minecraft:enchanted_golden_apple"=> (2,12),
        "mite:meat_skewer"=> (18,2),
        // 维生素类：水果、蔬菜
        "minecraft:apple"=> (0,8),
        "minecraft:sweet_berries"=> (0,6),
        "minecraft:glow_berries"=> (0,6),
        "minecraft:melon_slice"=> (0,6),
        "minecraft:carrot"=> (1,10),
        "minecraft:golden_carrot"=> (1,12),
        "minecraft:beetroot"=> (1,8),
        "minecraft:beetroot_soup"=> (2,12),
        "minecraft:dried_kelp"=> (1,6),
        "minecraft:potato"=> (2,4),
        "minecraft:baked_potato"=> (3,6),
        "minecraft:poisonous_potato"=> (1,2),
        "minecraft:bread"=> (4,2),
        "minecraft:cookie"=> (1,2),
        "minecraft:pumpkin_pie"=> (2,8),
        "minecraft:mushroom_stew"=> (4,4),
        "minecraft:honey_bottle"=> (0,4),
        "mite:orange"=> (0,8),
        "mite:pear"=> (0,7),
        "mite:peach"=> (1,7),
        "mite:cherry"=> (0,5),
        "mite:plum"=> (0,8),
        "mite:wild_grapes"=> (0,9),
        "mite:fruit_salad"=> (2,20),
        "mite:edible_wheat_seeds"=> (2,1),
        _=>return None,
    })
}

#[derive(Clone,Copy)]
struct State{p:i32,v:i32,decay:i32}
fn read(h:&dyn Host,p:PlayerRef)->State{
    let mut st=State{p:START,v:START,decay:0};
    let Some(root)=p.persistent_data(h) else{return st};
    let Some(Tag::Compound(c))=root.get(&ROOT.into()) else{return st};
    if let Some(Tag::Int(x))=c.get(&PROTEIN.into()){st.p=(*x).clamp(0,100);}
    if let Some(Tag::Int(x))=c.get(&VITAMIN.into()){st.v=(*x).clamp(0,100);}
    if let Some(Tag::Int(x))=c.get(&DECAY.into()){st.decay=*x;}
    st
}
fn write(h:&mut dyn ServerHost,p:PlayerRef,st:State){
    let Some(mut root)=p.persistent_data(h) else{return};
    let mut c=match root.remove(&ROOT.into()){Some(Tag::Compound(c))=>c,_=>Compound::new()};
    c.insert(PROTEIN.into(),Tag::Int(st.p.clamp(0,100)));
    c.insert(VITAMIN.into(),Tag::Int(st.v.clamp(0,100)));
    c.insert(DECAY.into(),Tag::Int(st.decay));
    root.insert(ROOT.into(),Tag::Compound(c));
    let _=p.set_persistent_data(h,root);
    GENERATION.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
}
fn survival(h:&dyn Host,p:PlayerRef)->bool{
    matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))
}
pub fn vitamin(h:&dyn Host,p:PlayerRef)->i32{read(h,p).v}
pub fn protein_bonus(h:&dyn Host,p:PlayerRef)->f64{protein_health(read(h,p).p)}
pub fn multiplier(v:i32)->f32{
    if v>=90{1.2}else if v>=60{1.1}else{1.}
}
fn protein_health(p:i32)->f64{
    if p>=90{4.}else if p>=60{2.}else{0.}
}
fn apply_protein_health(h:&mut dyn ServerHost,p:PlayerRef,protein:i32){
    let Some(living)=h.living(p.entity())else{return};
    const HEALTH:&str="minecraft:max_health";
    let Ok(key)=Identifier::parse("mite:nutrition_protein_health")else{return};
    let mods=living.attribute_modifiers(h,HEALTH).unwrap_or_default();
    let old=mods.iter().find(|m|m.id==key);
    let bonus=protein_health(protein);
    if bonus==0.{
        if old.is_some(){let _=living.remove_attribute_modifier(h,HEALTH,&key);}
        return
    }
    if old.is_none_or(|m|m.amount!=bonus){
        let _=living.replace_attribute_modifier(h,HEALTH,AttributeModifier::new(key,bonus,AttributeOperation::AddValue),ModifierLifetime::Transient);
    }
}
/// 只有蛋白质加成档位（0/2/4）与上次实际写到实体上的不同时才读写属性，
/// 避免每 tick 都解析 Identifier 并取一遍属性修饰符列表。
static APPLIED:std::sync::Mutex<Option<std::collections::BTreeMap<u128,i32>>>=std::sync::Mutex::new(None);
fn apply_cached(h:&mut dyn ServerHost,p:PlayerRef,protein:i32){
    let uuid=p.uuid();
    if let Ok(mut g)=APPLIED.lock(){
        let m=g.get_or_insert_with(std::collections::BTreeMap::new);
        if m.len()>1024{m.clear();}
        if m.get(&uuid)==Some(&protein){return}
        apply_protein_health(h,p,protein);
        m.insert(uuid,protein);
        return
    }
    apply_protein_health(h,p,protein);
}
/// 玩家死亡/重生后瞬态属性被清空，丢弃“已应用档位”缓存。
pub fn reset_applied(){if let Ok(mut g)=APPLIED.lock(){*g=None;}}
fn msg(h:&mut dyn ServerHost,p:PlayerRef,protein:i32,vitamin:i32,extra:&str){
    let mut line=format!("[MITE营养] 蛋白质 {}/100  维生素 {}/100",protein.clamp(0,100),vitamin.clamp(0,100));
    if protein<20{line.push_str("  蛋白质不足");}
    if vitamin<20{line.push_str("  维生素不足");}
    if !extra.is_empty(){line.push_str(extra);}
    let _=p.action_bar(h,Text::literal(line));
}

/// 吃完食物时更新营养并提示；由 living_entity_use_item_finish 调用。
pub fn eaten(h:&mut dyn ServerHost,e:&LivingEntityUseItemFinishEvent<'_>){
    let Some(p)=h.players().acting_player()else{return};
    if !survival(h,p){return}
    let id=e.stack.item().id(h);
    let Some((add_p,add_v))=values(&id)else{return};
    let mut st=read(h,p);
    st.p=(st.p+add_p).clamp(0,100);
    st.v=(st.v+add_v).clamp(0,100);
    write(h,p,st);
    apply_cached(h,p,st.p);
    let extra=format!("  (+蛋白 {} +维生素 {})",add_p,add_v);
    msg(h,p,st.p,st.v,&extra);
}

/// 玩家 tick（调用方按 5 tick 错峰采样一次）：营养缓慢衰减并维持蛋白质生命加成。
/// 衰减按实体 tick 时钟每 1200 tick 一次；生命加成只在档位变化时写属性。
pub fn tick(h:&mut dyn ServerHost,p:PlayerRef,tick:i64){
    if !survival(h,p){return}
    let mut st=read(h,p);
    apply_cached(h,p,st.p);
    if tick.rem_euclid(DECAY_TICKS)!=0{return}
    let before_p=st.p;let before_v=st.v;
    if st.p>0{st.p-=1;}
    if st.v>0{st.v-=1;}
    write(h,p,st);
    apply_cached(h,p,st.p);
    if (before_p>=20)!=(st.p>=20)||(before_v>=20)!=(st.v>=20){msg(h,p,st.p,st.v,"");}
}

pub fn command(h:&mut dyn ServerHost){
    let Some(p)=h.players().acting_player()else{return};
    let st=read(h,p);
    let _=p.tell(h,Text::literal(format!(
        "[MITE营养] 蛋白质 {}/100（{}）  维生素 {}/100（{}）",
        st.p,if st.p>=90{"+4生命"}else if st.p>=60{"+2生命"}else if st.p<20{"不足"}else{"正常"},
        st.v,if st.v>=90{"+20%挖掘"}else if st.v>=60{"+10%挖掘"}else if st.v<20{"不足"}else{"正常"})));
}

fn mix(mut x:u64)->u64{
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);
    x^(x>>31)
}
fn fortune(s:&ItemStack,id:&str)->u32{
    let Some(patch)=s.components().map(Compound::from)else{return 0};
    let Some(Tag::Compound(enchants))=patch.get(&"minecraft:enchantments".into())else{return 0};
    let enchants=match enchants.get(&"levels".into()){Some(Tag::Compound(l))=>l,_=>enchants};
    match enchants.get(&id.into()){Some(Tag::Int(n))=>(*n).max(0) as u32,Some(Tag::Short(n))=>(*n).max(0) as u32,_=>0}
}
fn stack(h:&dyn Host,id:&str,count:u32)->Option<ItemStack>{
    let k=Identifier::parse(id).ok().and_then(|id|h.item_key(&id))?;
    ItemStack::new(k,count)
}
fn rnd(state:&mut u64,n:u64)->u64{
    if n==0{return 0}
    *state=mix(state.wrapping_add(0x9e3779b97f4a7c15));*state%n
}

/// 草/蕨掉可食用小麦种子，树叶掉新增水果（受时运影响）。
pub fn loot(h:&mut dyn ServerHost,e:&mut LootDropsEvent<'_>){
    let ctx=e.context;
    let Some((pos,state))=ctx.block else{return};
    let name=state.block().id(h);
    let grass=matches!(name.as_str(),"minecraft:grass_block"|"minecraft:short_grass"|"minecraft:grass"|"minecraft:tall_grass"|"minecraft:large_fern"|"minecraft:fern");
    let leaves=!grass&&(h.block_in_tag(state.block(),"minecraft:leaves")==Some(true)||name.ends_with("_leaves"));
    if !grass&&!leaves{return}
    let Some(l)=h.level(ctx.dimension)else{return};
    let silk=ctx.tool.is_some_and(|s|fortune(s,"minecraft:silk_touch")!=0);
    if grass&&silk{return}
    let time=l.game_time(h).unwrap_or(0) as u64;
    let seed=l.seed(h).unwrap_or(0) as u64;
    let mut rng=mix(seed^time.rotate_left(17)^(pos[0] as u64).rotate_left(5)^(pos[1] as u64).rotate_left(29)^(pos[2] as u64).rotate_left(43));
    let luck=ctx.tool.map_or(0,|s|fortune(s,"minecraft:fortune"));
    if grass{
        if rnd(&mut rng,100)<22{let n=1+rnd(&mut rng,2) as u32;if let Some(s)=stack(h,"mite:edible_wheat_seeds",n){e.drops.push(s);}}
    }else{
        let chance=16+(luck.min(3) as u64)*4;
        if rnd(&mut rng,100)<chance{
            let fruits=["mite:orange","mite:pear","mite:peach","mite:cherry","mite:plum","mite:wild_grapes","minecraft:apple"];
            let id=fruits[rnd(&mut rng,fruits.len() as u64) as usize];
            if let Some(s)=stack(h,id,1){e.drops.push(s);}
        }
    }
}

/// 物品 tooltip：显示该食物的蛋白质/维生素数值。
pub fn tooltip(h:&dyn ClientHost,e:&mut ItemTooltipEvent<'_>){
    let id=e.stack.item().id(h);
    if let Some((p,v))=values(&id){
        e.lines.push((Text::literal(format!("MITE 营养：蛋白质 +{}  维生素 +{}",p,v)),0xFFF2C94C));
    }
}

/// 调试台：直接设置蛋白质/维生素并立即刷新生命加成。
pub fn debug_set(h:&mut dyn ServerHost,p:PlayerRef,protein:i32,vitamin:i32){
    let mut st=read(h,p);
    st.p=protein.clamp(0,100);st.v=vitamin.clamp(0,100);st.decay=0;
    write(h,p,st);
    apply_cached(h,p,st.p);
    msg(h,p,st.p,st.v,"（调试设置）");
}
