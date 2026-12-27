use mod_api::*;
use std::collections::BTreeMap;
use std::sync::Mutex;

const UNDER:&str="mite:underworld";
const CHEST_PREFIX:&str="minecraft:chests/";
const SIMPLE_DUNGEON:&str="minecraft:chests/simple_dungeon";

#[derive(Clone,Copy)]
struct Entry{
    id:&'static str,
    low:u32,
    high:u32,
    weight:u32,
    damage:u32,
    book:u8,
}
const fn s(id:&'static str,low:u32,high:u32,weight:u32)->Entry{Entry{id,low,high,weight,damage:0,book:0}}
const fn d(id:&'static str,weight:u32,damage:u32)->Entry{Entry{id,low:1,high:1,weight,damage,book:0}}
const fn b(tier:u8,weight:u32)->Entry{Entry{id:"minecraft:enchanted_book",low:1,high:1,weight,damage:0,book:tier}}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Family{Starter,Common,Underworld,Trial,Ancient,End,EndCity}

// 只列替换后允许进入宝箱的物品。原版钻石/绿宝石/下界合金/附魔金苹果/附魔书/
// 末影珍珠/末影之眼/烈焰棒等直接跨越阶段的原版奖励一律不再出现。
const T0:&[Entry]=&[
    s("minecraft:bread",1,3,14),s("minecraft:apple",1,2,10),s("minecraft:carrot",1,3,6),
    s("minecraft:iron_nugget",2,6,10),s("minecraft:iron_ingot",1,1,4),
    s("minecraft:flint",1,3,10),s("minecraft:stick",2,6,8),s("minecraft:coal",1,3,8),
    s("minecraft:torch",2,6,6),s("minecraft:string",1,3,6),s("minecraft:feather",1,2,5),
    s("minecraft:bone",1,2,5),s("minecraft:leather",1,2,6),s("minecraft:arrow",2,6,5),
    s("minecraft:rotten_flesh",1,2,5),s("minecraft:gunpowder",1,2,3),
    s("minecraft:paper",1,3,3),s("minecraft:book",1,1,2),b(1,4),
    d("mite:iron_helmet",1,18),d("mite:iron_boots",1,12),
];
const STARTER:&[Entry]=&[
    s("minecraft:bread",2,3,16),s("minecraft:apple",1,2,10),s("minecraft:stick",4,8,12),
    s("minecraft:flint",2,4,12),s("minecraft:iron_nugget",4,8,12),
    s("minecraft:torch",4,8,8),s("minecraft:coal",2,4,8),
];
const T1:&[Entry]=&[
    s("minecraft:bread",1,3,10),s("minecraft:apple",1,2,6),s("minecraft:cooked_beef",1,2,5),
    s("minecraft:baked_potato",1,3,5),s("minecraft:iron_nugget",2,8,8),
    s("minecraft:iron_ingot",1,3,10),
    s("minecraft:iron_nugget",2,8,8),s("minecraft:coal",1,4,7),
    s("minecraft:redstone",1,4,5),s("minecraft:flint",1,3,6),s("minecraft:stick",2,6,5),
    s("minecraft:arrow",3,8,6),s("minecraft:bone",1,3,5),s("minecraft:string",1,3,5),
    s("minecraft:leather",1,3,5),s("minecraft:gunpowder",1,2,4),
    s("minecraft:torch",2,8,5),s("minecraft:paper",1,4,4),s("minecraft:book",1,1,2),b(1,7),
    s("minecraft:saddle",1,1,1),s("minecraft:name_tag",1,1,1),
    d("mite:iron_helmet",2,24),d("mite:iron_chestplate",2,30),
    d("mite:iron_leggings",2,26),d("mite:iron_boots",2,18),
    d("mite:iron_sword",2,30),d("mite:iron_pickaxe",2,35),
];
const T2:&[Entry]=&[
    s("minecraft:bread",1,3,8),s("minecraft:cooked_beef",1,2,7),
    s("minecraft:baked_potato",1,3,6),s("minecraft:iron_ingot",1,3,6),
    s("minecraft:iron_nugget",3,9,4),s("minecraft:gold_nugget",1,5,6),
    s("minecraft:gold_ingot",1,1,3),s("mite:silver_nugget",1,5,8),
    s("mite:silver_ingot",1,2,4),s("mite:ancient_metal_nugget",2,6,11),
    s("mite:ancient_metal_ingot",1,2,8),
    s("minecraft:lapis_lazuli",1,4,5),s("minecraft:amethyst_shard",1,3,4),
    s("minecraft:redstone",1,4,5),s("minecraft:coal",1,4,6),
    s("minecraft:arrow",3,8,5),s("minecraft:string",1,3,5),s("minecraft:bone",1,3,5),
    s("minecraft:leather",1,3,5),s("minecraft:gunpowder",1,2,3),
    s("minecraft:paper",1,4,3),s("minecraft:book",1,1,2),b(1,8),b(2,4),
    d("mite:silver_sword",1,30),
    d("mite:ancient_metal_chainmail_helmet",2,28),
    d("mite:ancient_metal_chainmail_chestplate",1,34),
    d("mite:ancient_metal_chainmail_leggings",1,30),
    d("mite:ancient_metal_chainmail_boots",1,20),
    d("mite:ancient_metal_helmet",1,24),d("mite:ancient_metal_chestplate",1,30),
    d("mite:ancient_metal_leggings",1,26),d("mite:ancient_metal_boots",1,18),
    d("mite:ancient_metal_sword",1,34),d("mite:ancient_metal_pickaxe",1,40),
    d("mite:ancient_metal_hatchet",1,30),
];
const T3:&[Entry]=&[
    s("minecraft:bread",1,3,7),s("minecraft:cooked_beef",1,2,7),
    s("minecraft:baked_potato",1,3,6),s("mite:mithril_nugget",1,4,10),
    s("mite:mithril_ingot",1,1,4),s("mite:ancient_metal_ingot",1,2,8),
    s("mite:ancient_metal_nugget",3,8,7),s("mite:silver_ingot",1,2,5),
    s("minecraft:gold_ingot",1,2,5),s("minecraft:gold_nugget",2,6,5),
    s("minecraft:iron_ingot",1,3,6),s("minecraft:lapis_lazuli",2,6,6),
    s("minecraft:amethyst_shard",1,4,5),s("mite:diamond_chunk",1,1,3),
    s("minecraft:arrow",3,8,4),s("minecraft:coal",1,4,4),s("minecraft:redstone",1,4,4),
    b(2,7),b(3,3),
    d("mite:mithril_sword",1,40),d("mite:mithril_pickaxe",1,45),
    d("mite:mithril_battle_axe",1,40),d("mite:mithril_shovel",1,35),
    d("mite:ancient_metal_helmet",2,24),d("mite:ancient_metal_chestplate",2,30),
    d("mite:ancient_metal_leggings",2,26),d("mite:ancient_metal_boots",2,18),
    d("mite:ancient_metal_chainmail_helmet",2,28),
    d("mite:ancient_metal_chainmail_chestplate",2,34),
    d("mite:ancient_metal_chainmail_leggings",2,30),
    d("mite:ancient_metal_chainmail_boots",2,20),
    d("mite:ancient_metal_sword",2,40),d("mite:ancient_metal_pickaxe",2,45),
];
const T4:&[Entry]=&[
    s("minecraft:cooked_beef",1,2,6),s("minecraft:baked_potato",1,3,5),
    s("minecraft:bread",1,3,5),s("mite:adamantium_nugget",1,3,9),
    s("mite:adamantium_ingot",1,1,3),s("mite:mithril_ingot",1,2,7),
    s("mite:mithril_nugget",2,6,7),s("mite:ancient_metal_ingot",2,3,6),
    s("mite:silver_ingot",1,2,4),s("minecraft:gold_ingot",1,2,4),
    s("mite:diamond_chunk",1,2,6),s("minecraft:gold_nugget",2,6,4),
    s("minecraft:lapis_lazuli",2,6,5),s("minecraft:amethyst_shard",1,4,4),
    b(2,5),b(3,6),
    d("mite:adamantium_sword",1,50),d("mite:adamantium_pickaxe",1,55),
    d("mite:adamantium_battle_axe",1,50),d("mite:adamantium_war_hammer",1,50),
    d("mite:mithril_sword",2,40),d("mite:mithril_pickaxe",2,45),
    d("mite:mithril_battle_axe",2,40),d("mite:mithril_war_hammer",2,40),
    d("mite:ancient_metal_helmet",2,24),d("mite:ancient_metal_chestplate",2,30),
    d("mite:ancient_metal_leggings",2,26),d("mite:ancient_metal_boots",2,18),
];

const ITEM_IDS:&[&str]=&[
    "minecraft:bread","minecraft:apple","minecraft:carrot","minecraft:cooked_beef",
    "minecraft:baked_potato","minecraft:flint","minecraft:stick","minecraft:coal",
    "minecraft:torch","minecraft:string","minecraft:feather","minecraft:bone",
    "minecraft:leather","minecraft:arrow","minecraft:rotten_flesh","minecraft:gunpowder",
    "minecraft:paper","minecraft:book","minecraft:enchanted_book","minecraft:saddle","minecraft:name_tag",
    "minecraft:iron_ingot","minecraft:iron_nugget",
    "minecraft:gold_ingot","minecraft:gold_nugget","minecraft:redstone",
    "minecraft:lapis_lazuli","minecraft:amethyst_shard",
    "mite:iron_helmet","mite:iron_chestplate","mite:iron_leggings","mite:iron_boots",
    "mite:iron_sword","mite:iron_pickaxe",
    "mite:silver_nugget","mite:silver_ingot","mite:silver_sword",
    "mite:ancient_metal_nugget","mite:ancient_metal_ingot",
    "mite:ancient_metal_helmet","mite:ancient_metal_chestplate","mite:ancient_metal_leggings","mite:ancient_metal_boots",
    "mite:ancient_metal_chainmail_helmet","mite:ancient_metal_chainmail_chestplate",
    "mite:ancient_metal_chainmail_leggings","mite:ancient_metal_chainmail_boots",
    "mite:ancient_metal_sword","mite:ancient_metal_pickaxe","mite:ancient_metal_hatchet",
    "mite:mithril_nugget","mite:mithril_ingot","mite:mithril_sword","mite:mithril_pickaxe",
    "mite:mithril_battle_axe","mite:mithril_shovel","mite:mithril_war_hammer",
    "mite:adamantium_nugget","mite:adamantium_ingot","mite:adamantium_sword","mite:adamantium_pickaxe",
    "mite:adamantium_battle_axe","mite:adamantium_war_hammer","mite:diamond_chunk",
    "mite:vibranium_helmet","mite:vibranium_chestplate","mite:vibranium_leggings","mite:vibranium_boots",
];
static KEYS:Mutex<Option<Vec<(&'static str,ItemKey)>>>=Mutex::new(None);
// 玩家当前装备/手持进度（按 UUID 单调记录），避免靠低级装备跳到高级宝箱池。
static STAGES:Mutex<Option<BTreeMap<u128,u8>>>=Mutex::new(None);

pub fn register(r:&mut dyn Registrar){
    let mut keys=Vec::with_capacity(ITEM_IDS.len());
    for id in ITEM_IDS{keys.push((*id,r.item_key(id)));}
    if let Ok(mut slot)=KEYS.lock(){*slot=Some(keys);}
}
fn mix(mut x:u64)->u64{
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);
    x^(x>>31)
}
fn next(rng:&mut u64)->u64{
    *rng=mix(rng.wrapping_add(0x9e3779b97f4a7c15));
    *rng
}
fn key(id:&str)->Option<ItemKey>{
    KEYS.lock().ok()?.as_ref()?.iter().find(|(k,_)|*k==id).map(|(_,v)|*v)
}

// 装备阶段：0 燧石/铜，1 铁，2 银/远古金属，3 秘银，4 艾德曼/振金。
fn stage_of(raw:&str)->u8{
    let s=raw.strip_prefix("mite:deepslate_").or_else(||raw.strip_prefix("minecraft:deepslate_"))
        .unwrap_or_else(||raw.strip_prefix("mite:").or_else(||raw.strip_prefix("minecraft:")).unwrap_or(raw));
    if s.starts_with("adamantium")||s.starts_with("raw_adamantium")||s.starts_with("vibranium")||s.starts_with("netherite"){4}
    else if s.starts_with("mithril")||s.starts_with("raw_mithril"){3}
    else if s.starts_with("silver")||s.starts_with("ancient_metal"){2}
    else if (s.starts_with("iron")&&s!="iron_nugget")||s=="raw_iron"{1}
    else{0}
}
pub fn observe(h:&mut dyn ServerHost,p:PlayerRef){
    // 阶段只升不降；已是最高档（4）时不再每 10 tick 读一遍装备与手持。
    let uuid=p.uuid();
    if STAGES.lock().ok().and_then(|g|g.as_ref().and_then(|m|m.get(&uuid).copied()))==Some(4){return}
    let Some(l)=h.living(p.entity())else{return};
    let mut best=0u8;
    for (slot,_) in crate::mob_progress::ARMOR{
        if let Some(stack)=l.equipment(h,slot){best=best.max(stage_of(&stack.item().id(h)));}
    }
    if let Some(stack)=l.hand_item(h,Hand::Main){best=best.max(stage_of(&stack.item().id(h)));}
    if let Some(stack)=l.hand_item(h,Hand::Off){best=best.max(stage_of(&stack.item().id(h)));}
    if best==0{return}
    if let Ok(mut guard)=STAGES.lock(){
        let map=guard.get_or_insert_with(BTreeMap::new);
        let entry=map.entry(p.uuid()).or_insert(0);
        if best>*entry{*entry=best;}
    }
}
fn player_stage(opener:Option<u128>)->u8{
    let Some(uuid)=opener else{return 0};
    STAGES.lock().ok().and_then(|g|g.as_ref().and_then(|m|m.get(&uuid).copied())).unwrap_or(0)
}
pub fn reset_stages(){
    if let Ok(mut g)=STAGES.lock(){*g=None;}
}

fn day_tier(day:i64)->u8{
    match day{
        ..30=>0,
        30..64=>1,
        64..128=>2,
        128..192=>3,
        _=>4,
    }
}
fn classify(table:&str,dimension:&str)->Option<(Family,u8)>{
    let path=table.strip_prefix(CHEST_PREFIX)?;
    let (family,tier)=if path=="spawn_bonus_chest"{(Family::Starter,0)}
    else if path.contains("trial_chambers"){(Family::Trial,3)}
    else if path.contains("ancient_city"){(Family::Ancient,4)}
    else if path=="end_city_treasure"{(Family::EndCity,4)}
    else if path.starts_with("bastion_"){(Family::End,3)}
    else if path=="nether_bridge"{(Family::End,2)}
    else if path=="simple_dungeon"{
        if dimension==UNDER{(Family::Underworld,2)}else{(Family::Common,1)}
    }
    else if path.starts_with("stronghold_")||path=="woodland_mansion"{(Family::Common,2)}
    else{(Family::Common,1)};
    Some((family,tier))
}
fn pool(tier:u8)->&'static [Entry]{
    match tier{0=>T0,1=>T1,2=>T2,3=>T3,_=>T4}
}
const BOOK1:&[(&str,i32)]=&[
    ("minecraft:unbreaking",3),("minecraft:efficiency",4),("minecraft:protection",3),
    ("minecraft:sharpness",3),("minecraft:power",3),("minecraft:fortune",2),
    ("minecraft:silk_touch",1),("minecraft:looting",2),("minecraft:mending",1),
    ("mite:tree_felling",2),("mite:fishing_fortune",2),("mite:harvesting",2),
    ("mite:butchering",2),("mite:armor_unbreaking",3),("mite:speed",2),("mite:endurance",2),
];
const BOOK2:&[(&str,i32)]=&[
    ("minecraft:unbreaking",3),("minecraft:efficiency",5),("minecraft:protection",4),
    ("minecraft:sharpness",4),("minecraft:power",4),("minecraft:fortune",3),
    ("minecraft:silk_touch",1),("minecraft:looting",3),("minecraft:mending",1),
    ("mite:tree_felling",4),("mite:fishing_fortune",4),("mite:harvesting",4),
    ("mite:butchering",3),("mite:armor_unbreaking",4),("mite:speed",3),
    ("mite:endurance",3),("mite:vampiric",3),("mite:quickness",3),("mite:regeneration",3),
];
const BOOK3:&[(&str,i32)]=&[
    ("minecraft:unbreaking",3),("minecraft:efficiency",5),("minecraft:fortune",3),
    ("minecraft:silk_touch",1),("minecraft:sharpness",5),("minecraft:power",5),
    ("minecraft:protection",4),("minecraft:looting",3),("minecraft:mending",1),
    ("mite:tree_felling",5),("mite:fishing_fortune",5),("mite:harvesting",5),
    ("mite:armor_unbreaking",5),("mite:vibranium_sharpness",7),
    ("mite:vibranium_looting",5),("mite:vibranium_fortune",5),
    ("mite:vibranium_protection",5),("mite:vibranium_thorns",5),
];
fn apply_levels(stack:&mut ItemStack,comp:&str,list:&[(&str,i32)]){
    let mut levels=Compound::new();
    for &(id,lvl) in list{levels.insert(id.into(),Tag::Int(lvl));}
    let mut patch=Compound::new();
    patch.insert(comp.into(),Tag::Compound(levels));
    let _=stack.apply_components(&patch);
}
fn make_book(rng:&mut u64,tier:u8)->Option<ItemStack>{
    let list=match tier{0|1=>BOOK1,2=>BOOK2,_=>BOOK3};
    let mut book=ItemStack::new(key("minecraft:enchanted_book")?,1)?;
    let idx=(next(rng)%list.len() as u64) as usize;
    let (id,max)=list[idx];
    let lvl=if max<=1{1}else{1+(next(rng)%max as u64) as i32};
    let mut picked=vec![(id,lvl)];
    if tier>=2&&picked.len()<2{
        let j=(next(rng)%list.len() as u64) as usize;
        let (id2,max2)=list[j];
        if id2!=id{
            let l2=if max2<=1{1}else{1+(next(rng)%max2 as u64) as i32};
            picked.push((id2,l2));
        }
    }
    apply_levels(&mut book,"minecraft:stored_enchantments",&picked);
    Some(book)
}
fn draw(rng:&mut u64,entries:&[Entry])->Option<ItemStack>{
    let total:u32=entries.iter().map(|e|e.weight).sum();
    if total==0{return None}
    let mut roll=(next(rng)%total as u64) as u32;
    let mut chosen=entries.last()?;
    for entry in entries{
        if roll<entry.weight{chosen=entry;break}
        roll-=entry.weight;
    }
    if chosen.book>0{return make_book(rng,chosen.book);}
    let span=(chosen.high-chosen.low+1) as u64;
    let count=chosen.low+(next(rng)%span) as u32;
    let mut stack=ItemStack::new(key(chosen.id)?,count)?;
    if chosen.damage>0{
        let dmg=1+(next(rng)%chosen.damage as u64) as u32;
        stack.set_damage(dmg);
    }
    Some(stack)
}
fn push_drop(out:&mut Vec<ItemStack>,stack:ItemStack){
    if !stack.is_damaged()&&let Some(existing)=out.iter_mut().find(|x|
        !x.is_damaged()&&x.same_item(&stack)&&x.count()+stack.count()<=64){
        let _=existing.grow(stack.count());
        return
    }
    out.push(stack);
}
fn table_hash(table:&str)->u64{
    let mut h=1469598103934665603u64;
    for b in table.bytes(){h^=b as u64;h=h.wrapping_mul(1099511628211);}
    h
}

// 末地城宝箱只产出满耐久、高声望附魔的秘银/艾德曼装备。
struct EndGear{id:&'static str,kind:u8,weight:u32}
const END_GEAR:&[EndGear]=&[
    EndGear{id:"mite:adamantium_sword",kind:0,weight:6},
    EndGear{id:"mite:adamantium_battle_axe",kind:0,weight:4},
    EndGear{id:"mite:adamantium_war_hammer",kind:0,weight:4},
    EndGear{id:"mite:adamantium_pickaxe",kind:1,weight:6},
    EndGear{id:"mite:adamantium_axe",kind:1,weight:4},
    EndGear{id:"mite:adamantium_shovel",kind:1,weight:3},
    EndGear{id:"mite:vibranium_helmet",kind:2,weight:3},
    EndGear{id:"mite:vibranium_chestplate",kind:2,weight:3},
    EndGear{id:"mite:vibranium_leggings",kind:2,weight:3},
    EndGear{id:"mite:vibranium_boots",kind:2,weight:3},
    EndGear{id:"mite:mithril_sword",kind:0,weight:5},
    EndGear{id:"mite:mithril_battle_axe",kind:0,weight:4},
    EndGear{id:"mite:mithril_war_hammer",kind:0,weight:4},
    EndGear{id:"mite:mithril_pickaxe",kind:1,weight:5},
    EndGear{id:"mite:mithril_axe",kind:1,weight:4},
    EndGear{id:"mite:mithril_shovel",kind:1,weight:3},
    EndGear{id:"mite:ancient_metal_helmet",kind:2,weight:4},
    EndGear{id:"mite:ancient_metal_chestplate",kind:2,weight:4},
    EndGear{id:"mite:ancient_metal_leggings",kind:2,weight:4},
    EndGear{id:"mite:ancient_metal_boots",kind:2,weight:4},
];
fn end_enchants(id:&str,kind:u8)->Vec<(&'static str,i32)>{
    if kind==0{
        let mut v=vec![("minecraft:sharpness",5),("minecraft:unbreaking",3),("minecraft:mending",1)];
        if id.ends_with("_sword"){v.push(("minecraft:looting",3));v.push(("minecraft:fire_aspect",2));}
        else{v.push(("minecraft:fire_aspect",2));}
        v
    }else if kind==1{
        vec![("minecraft:efficiency",5),("minecraft:fortune",3),("minecraft:unbreaking",3),("minecraft:mending",1)]
    }else{
        let mut v=vec![("minecraft:protection",4),("minecraft:unbreaking",3),("minecraft:mending",1),("minecraft:thorns",3)];
        if id.ends_with("_boots"){v.push(("minecraft:feather_falling",4));}
        if id.ends_with("_helmet"){v.push(("minecraft:respiration",3));v.push(("minecraft:aqua_affinity",1));}
        v
    }
}
fn fill_end_city(e:&mut ContainerLootFilledEvent<'_>,block:Option<[i32;3]>,opener:Option<u128>){
    let [x,y,z]=block.unwrap_or([0,0,0]);
    let mut rng=mix((x as u64).rotate_left(7)^(y as u64).rotate_left(27)^(z as u64).rotate_left(45)
        ^table_hash(e.context.table).rotate_left(13)^(opener.unwrap_or(0) as u64));
    let total:u32=END_GEAR.iter().map(|g|g.weight).sum();
    let rolls=2+(next(&mut rng)%3) as u32;
    let mut drops=Vec::with_capacity(rolls as usize);
    for _ in 0..rolls{
        let mut roll=(next(&mut rng)%total as u64) as u32;
        let mut chosen=&END_GEAR[0];
        for g in END_GEAR{
            if roll<g.weight{chosen=g;break;}
            roll-=g.weight;
        }
        let Some(k)=key(chosen.id)else{continue};
        let Some(mut stack)=ItemStack::new(k,1)else{continue};
        let ench=end_enchants(chosen.id,chosen.kind);
        apply_levels(&mut stack,"minecraft:enchantments",&ench);
        drops.push(stack);
    }
    e.drops.extend(drops);
}

pub fn fill(e:&mut ContainerLootFilledEvent<'_>){
    let c=e.context;
    let Some((family,base))=classify(c.table,c.dimension)else{return};
    let block=c.block;
    if c.dimension==UNDER&&c.table==SIMPLE_DUNGEON&&c.entity.is_none(){
        if let (Some(pos),Some(_))=(block,c.opener){queue_spawner(pos);}
    }
    // 任何原版宝箱表都先清空，再按贝爷阶段池重新生成，原版强力物品不会残留。
    e.drops.clear();
    if family==Family::EndCity{fill_end_city(e,block,c.opener);return;}
    let [x,y,z]=block.unwrap_or([0,0,0]);
    let mut rng=mix((x as u64).rotate_left(7)^(y as u64).rotate_left(27)^(z as u64).rotate_left(45)
        ^table_hash(c.table).rotate_left(13)^(c.opener.unwrap_or(0) as u64));
    let tier=if family==Family::Starter{0}
        else{
            let mut t=base.min(day_tier(crate::mob_skills::day_now())).min(player_stage(c.opener));
            if matches!(family,Family::Underworld|Family::Trial|Family::Ancient){t=t.max(2);}
            t
        };
    let entries=if family==Family::Starter{STARTER}else{pool(tier)};
    let (low,high):(u32,u32)=match family{
        Family::Starter=>(3,4),
        Family::Common=>(3,5),
        Family::Underworld=>(5,7),
        Family::Trial=>(6,8),
        Family::Ancient=>(7,9),
        Family::End=>(5,7),
        Family::EndCity=>(2,4),
    };
    let mut rolls=low+(next(&mut rng)%(high-low+1) as u64) as u32;
    if family!=Family::Starter&&tier>0{
        let extra=match family{
            Family::Underworld=>1+(next(&mut rng)%2) as u32,
            Family::Trial=>2+(next(&mut rng)%2) as u32,
            Family::Ancient=>3+(next(&mut rng)%2) as u32,
            Family::End=>1+(next(&mut rng)%2) as u32,
            _=>0,
        };
        rolls+=extra;
    }
    let mut drops=Vec::with_capacity(rolls as usize);
    for _ in 0..rolls{
        if let Some(stack)=draw(&mut rng,entries){push_drop(&mut drops,stack);}
    }
    if drops.is_empty()&&let Some(stack)=draw(&mut rng,STARTER){push_drop(&mut drops,stack);}
    e.drops.extend(drops);
}

use std::collections::{BTreeSet,VecDeque};
static PENDING:Mutex<VecDeque<[i32;3]>>=Mutex::new(VecDeque::new());
static VISITED:Mutex<BTreeSet<[i32;3]>>=Mutex::new(BTreeSet::new());
pub fn reset_spawners(){
    if let Ok(mut q)=PENDING.lock(){q.clear();}
    if let Ok(mut s)=VISITED.lock(){s.clear();}
}
fn queue_spawner(chest:[i32;3]){
    if let Ok(mut q)=PENDING.lock() && q.len()<64 && !q.contains(&chest){q.push_back(chest);}
}
pub fn patch_spawners(h:&mut dyn ServerHost){
    if h.dimension().to_string()!=UNDER{return}
    let Some(p)=PENDING.lock().ok().and_then(|mut q|q.pop_front())else{return};
    let Some(l)=h.level(UNDER)else{return};
    let [x,y,z]=p;
    for dx in -3..=3{
        for dz in -3..=3{
            let pos=[x+dx,y,z+dz];
            if !l.is_loaded(h,pos){continue}
            if !l.block_state(h,pos).is_some_and(|s|s.block().id(h)=="minecraft:spawner"){continue}
            if VISITED.lock().is_ok_and(|s|s.contains(&pos)){continue}
            let Some(be)=h.block_entity(l,pos)else{continue};
            let Some(b)=be.data(h)else{continue};
            let native=b.get(&"SpawnData".into()).and_then(|n|n.get("entity"))
                .and_then(|n|n.get("id")).is_some_and(|tag|matches!(tag,Tag::String(s)
                    if matches!(s.to_string_lossy().as_str(),"minecraft:skeleton"|"minecraft:zombie"|"minecraft:spider")));
            if !native{continue}
            if !l.block_state(h,[pos[0],pos[1]-1,pos[2]]).is_some_and(|s|matches!(
                s.block().id(h).as_str(),"minecraft:cobblestone"|"minecraft:mossy_cobblestone")){continue}
            let seed=l.seed(h).unwrap_or(0) as u64;
            let draw=mix(seed^(pos[0] as u64).rotate_left(7)^(pos[1] as u64).rotate_left(27)^(pos[2] as u64).rotate_left(45));
            // 每间刷怪笼只随机抽取一种变种：食尸/亡灵系僵尸变种或
            // 远古/领主系骷髅变种，避免每只生成时反复改表。
            const POOL:&[(&str,u64)]=&[
                ("mite:revenant",14),("mite:ghoul",12),("mite:wight",8),
                ("mite:shadow",10),("mite:zombie_lord",4),
                ("mite:longdead",14),("mite:longdead_guardian",8),
                ("mite:bone_lord",5),("mite:ancient_bone_lord",3),
                ("mite:compressed_skeleton",4),
            ];
            let total:u64=POOL.iter().map(|x|x.1).sum();
            let mut roll=draw%total;
            let mut choice=POOL[0].0;
            for &(id,weight) in POOL{
                if roll<weight{choice=id;break;}
                roll-=weight;
            }
            let mut ent=Compound::new();ent.insert("id".into(),Tag::String(choice.into()));
            let mut spawn=Compound::new();spawn.insert("entity".into(),Tag::Compound(ent));
            let mut edit=Compound::new();
            edit.insert("SpawnData".into(),Tag::Compound(spawn));
            edit.insert("SpawnPotentials".into(),Tag::List(vec![]));
            if be.merge_data(h,edit).ok()==Some(true){
                if let Ok(mut s)=VISITED.lock(){if s.len()>=2048{s.clear();}s.insert(pos);}
                return
            }
        }
    }
}