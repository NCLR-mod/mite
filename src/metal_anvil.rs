use mod_api::*;
use std::{collections::BTreeMap,sync::Mutex};
static OPEN_ANVIL:Mutex<Option<BTreeMap<u128,[i32;3]>>>=Mutex::new(None);
fn remember_open(player:u128,pos:[i32;3]){
    if let Ok(mut m)=OPEN_ANVIL.lock(){m.get_or_insert_with(BTreeMap::new).insert(player,pos);}
}
fn peek_open(player:u128)->Option<[i32;3]>{
    OPEN_ANVIL.lock().ok().and_then(|m|m.as_ref().and_then(|b|b.get(&player).copied()))
}
fn forget_open(player:u128){
    if let Ok(mut m)=OPEN_ANVIL.lock(){if let Some(b)=m.as_mut(){b.remove(&player);}}
}
fn flag(n:&Compound,key:&str)->bool{
    match n.get(&key.into()){Some(Tag::Int(v))=>*v!=0,Some(Tag::Byte(v))=>*v!=0,_=>false}
}
const METALS:[(&str,&str,u32);7]=[
    ("copper","mite:copper_nugget",640),
    ("iron","minecraft:iron_nugget",1280),
    ("ancient_metal","mite:ancient_metal_nugget",2560),
    ("mithril","mite:mithril_nugget",10240),
    ("adamantium","mite:adamantium_nugget",102400),
    ("vibranium","mite:vibranium_nugget",204800),
    ("silver","mite:silver_nugget",250)
];
fn physical_anvil_rank(id:&str)->Option<usize>{
    let short=id.strip_prefix("mite:anvil_")?;
    METALS.iter().position(|(m,..)|short==*m||short.strip_suffix("_chipped")==Some(m)||short.strip_suffix("_damaged")==Some(m))
}
fn tool(id:&str)->Option<(usize,u32,u32)>{
    let (ns,short)=id.split_once(':')?;
    if ns!="minecraft"&&ns!="mite"{return None}
    if ns=="mite"{
        for (prefix,rank,factor) in [("mithril_",3,64),("adamantium_",4,128)]{
            if let Some(part)=short.strip_prefix(prefix){
                let n=match part{"helmet"=>5,"chestplate"=>8,"leggings"=>7,"boots"=>4,_=>0};
                if n>0{return Some((rank,n*2,n*factor))}
            }
        }
        let armor=short.strip_prefix("ancient_metal_chainmail_").map(|part|(part,16,true))
            .or_else(||short.strip_prefix("ancient_metal_").map(|part|(part,32,false)));
        if let Some((suffix,factor,chain))=armor{
            let n=match suffix{"helmet"=>5,"chestplate"=>8,"leggings"=>7,"boots"=>4,_=>0};
            if n>0{return Some((2,if chain{n}else{2*n},n*factor))}
        }
    }
    for (rank,(metal,_,per)) in METALS.iter().enumerate(){
        let Some(k)=short.strip_prefix(metal).and_then(|s|s.strip_prefix('_'))else{continue};
        let n=match k{
            "knife"|"dagger"|"shovel"|"hatchet"=>1,
            "sword"|"hoe"|"shears"=>2,
            "pickaxe"|"axe"|"scythe"=>3,
            "battle_axe"|"mattock"=>4,
            "war_hammer"=>5,
            _=>return None,
        };
        let cap=match (ns,k){
            ("minecraft",_) if *metal=="iron"=>250,
            ("minecraft",_) if *metal=="copper"=>190,
            ("minecraft",_)=>return None,
            ("mite",_) if *metal=="vibranium"&&!matches!(k,"war_hammer"|"battle_axe")=>2031,
            _=>per*n
        };
        return Some((rank,n,cap));
    }
    None
}
const SHORT:&str="metal_anvil";
const MENU:&str="mite:metal_anvil";
const REPAIR:i32=670;
const METAL_NAMES:[&str;6]=["铜砧","铁砧","远古金属砧","秘银砧","艾德曼砧","振金砧"];
fn access_rank(mat:usize)->usize{if mat==6{0}else{mat}}
fn rank_at(h:&dyn Host,p:[i32;3])->Option<usize>{
    let state=h.level(&h.dimension().to_string())?.block_state(h,p)?;
    physical_anvil_rank(&state.block().id(h))
}
pub fn register(r:&mut dyn Registrar){
    let block_names:Vec<_>=METALS[..6].iter().flat_map(|(metal,..)|["","_chipped","_damaged"].into_iter()
        .map(move |stage|format!("anvil_{metal}{stage}"))).collect();
    let refs:Vec<_>=block_names.iter().map(String::as_str).collect();
    let ty=r.block_entity_type(SHORT).blocks(&refs).build();
    r.block_entity_part(&ty,RepairStation).expect("MITE metal anvil");
    for short in block_names{
        let key=r.block_key(&format!("mite:{short}"));
        r.block_container(&key,ModContainer{slots:3,faces:std::array::from_fn(|_|Vec::new()),
            inputs:vec![0,1],outputs:vec![2],menu:Some(MENU.into()),facing:None});
    }
    r.menu_part(MENU,RepairMenu);
}
pub fn open(h:&mut dyn ServerHost,e:&mut RightClickBlockEvent<'_>)->Flow{
    if e.click.hand!=Hand::Main{return Flow::Continue}
    let Some(p)=h.player(e.click.player)else{return Flow::Continue};
    if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative)){return Flow::Continue}
    let Some(l)=p.level(h)else{return Flow::Continue};
    if !l.block_state(h,e.click.pos).is_some_and(|s|physical_anvil_rank(&s.block().id(h)).is_some()){return Flow::Continue}
    let Some(ent)=h.block_entity(l,e.click.pos)else{return Flow::Continue};
    if p.open_menu(h,ent).ok()!=Some(true){return Flow::Continue}
    remember_open(e.click.player,e.click.pos);
    *e.cancellation_result=InteractionResult::Consume;
    Flow::Cancel
}
struct Quote{fixed:ItemStack,take:u32,cost:i32}
fn book_levels(s:&ItemStack)->BTreeMap<String,u32>{
 let mut out=BTreeMap::new();
 let Some(c)=s.components().map(Compound::from)else{return out};
 for key in ["minecraft:stored_enchantments","minecraft:enchantments"]{
  if let Some(Tag::Compound(e))=c.get(&key.into()){
   let src=match e.get(&"levels".into()){Some(Tag::Compound(inner))=>inner,_=>e};
   for (k,v) in src.iter(){
    if let Tag::Int(n)=v{ if *n>0{out.insert(k.to_string_lossy().to_string(),*n as u32);} }
   }
   if !out.is_empty(){break}
  }
 }
 out
}
fn on_item_levels(s:&ItemStack)->BTreeMap<String,u32>{
 let mut out=BTreeMap::new();
 let Some(c)=s.components().map(Compound::from)else{return out};
 if let Some(Tag::Compound(e))=c.get(&"minecraft:enchantments".into()){
  let src=match e.get(&"levels".into()){Some(Tag::Compound(inner))=>inner,_=>e};
  for (k,v) in src.iter(){
   if let Tag::Int(n)=v{ if *n>0{out.insert(k.to_string_lossy().to_string(),*n as u32);} }
  }
 }
 out
}
fn with_levels(s:&ItemStack,levels:&BTreeMap<String,u32>)->Option<ItemStack>{
 let mut map=Compound::new();
 for (k,v) in levels{map.insert(k.as_str().into(),Tag::Int((*v).min(i32::MAX as u32) as i32));}
 let mut patch=Compound::new();
 let existing=s.components().map(Compound::from).and_then(|c|c.get(&"minecraft:enchantments".into()).cloned());
 match existing{
  Some(Tag::Compound(e)) if e.contains_key(&"levels".into())=>{
   let mut wrap=e.clone();wrap.insert("levels".into(),Tag::Compound(map));
   patch.insert("minecraft:enchantments".into(),Tag::Compound(wrap));
  }
  _=>{patch.insert("minecraft:enchantments".into(),Tag::Compound(map));}
 }
 let mut out=s.clone();
 out.apply_components(&patch).ok()?;
 Some(out)
}
fn item_short(id:&str)->&str{id.rsplit(':').next().unwrap_or(id)}
fn suffix_of(id:&str)->&str{
 let s=item_short(id);
 for m in ["vibranium_","adamantium_","mithril_","ancient_metal_","rusted_iron_","copper_","silver_","iron_","golden_","diamond_","netherite_","stone_","wooden_","leather_","chainmail_"]{
  if let Some(r)=s.strip_prefix(m){return r}
 }
 s
}
fn is_armor(id:&str)->bool{
 let s=item_short(id);
 s.ends_with("helmet")||s.ends_with("chestplate")||s.ends_with("leggings")||s.ends_with("boots")
}
fn is_boots(id:&str)->bool{item_short(id).ends_with("boots")}
fn is_helmet(id:&str)->bool{item_short(id).ends_with("helmet")}
fn is_leggings(id:&str)->bool{item_short(id).ends_with("leggings")}
fn is_bow(id:&str)->bool{item_short(id).ends_with("bow")}
fn is_rod(id:&str)->bool{item_short(id).ends_with("fishing_rod")}
fn is_trident(id:&str)->bool{item_short(id).ends_with("trident")}
fn is_shears(id:&str)->bool{item_short(id).ends_with("shears")}
fn is_mace(id:&str)->bool{item_short(id).ends_with("mace")}
fn is_swordish(id:&str)->bool{
 let s=suffix_of(id);
 s=="sword"||s=="dagger"||s=="scythe"||s=="battle_axe"||s=="war_hammer"
}
fn is_diggable(id:&str)->bool{
 let s=suffix_of(id);
 s=="pickaxe"||s=="axe"||s=="shovel"||s=="hoe"||s=="mattock"||s=="shears"
}
fn supports_enchant(item:&str,ench:&str,lvl:u32)->bool{
 if let Some(c)=crate::enchant_table::CUSTOM.iter().find(|c|c.id==ench){
  return c.items.iter().any(|i|*i==item);
 }
 if let Some(rest)=ench.strip_prefix("mite:vibranium_"){
  // 贝爷专属附魔：最高等级书只能给振金装备，低等级可按语义用于任意材质对应装备。
  if lvl>=ench_info(ench).0 as u32 && !item.starts_with("mite:vibranium_"){return false}
  return match rest{
   "sharpness"|"smite"|"bane_of_arthropods"|"looting"=>{
    is_swordish(item)||suffix_of(item)=="axe"
   }
   "fortune"=>is_diggable(item),
   "feather_falling"=>is_boots(item),
   _=>is_armor(item),
  }
 }
 if let Some(rest)=ench.strip_prefix("mite:armor_"){
  // 耐久与护甲附魔书同样能用于工具/武器，方便各等级铁砧直接给装备打书。
  return is_armor(item)||matches!(rest,"unbreaking")&&(tool(item).is_some()||is_bow(item)||is_rod(item)||is_shears(item));
 }
 let Some(rest)=ench.strip_prefix("minecraft:")else{
  // 未知命名空间附魔：只要求目标有耐久基础，不拦玩家自带的附魔书。
  return tool(item).is_some()||is_armor(item)||is_bow(item)||is_rod(item)||is_trident(item)||is_shears(item)||is_mace(item);
 };
 match rest{
  "unbreaking"|"mending"|"vanishing_curse"=>tool(item).is_some()||is_armor(item)||is_bow(item)||is_rod(item)||is_trident(item)||is_shears(item)||is_mace(item),
  "binding_curse"=>is_armor(item),
  "protection"|"fire_protection"|"blast_protection"|"projectile_protection"|"thorns"=>is_armor(item),
  "feather_falling"=>is_boots(item),
  "respiration"|"aqua_affinity"=>is_helmet(item),
  "depth_strider"|"frost_walker"|"soul_speed"=>is_boots(item),
  "swift_sneak"=>is_leggings(item),
  "sharpness"|"smite"|"bane_of_arthropods"=>is_swordish(item)||suffix_of(item)=="axe",
  "knockback"|"fire_aspect"|"sweeping_edge"|"looting"=>is_swordish(item),
  "efficiency"|"silk_touch"|"fortune"=>is_diggable(item),
  "power"|"punch"|"flame"|"infinity"=>is_bow(item),
  "lure"|"luck_of_the_sea"=>is_rod(item),
  "loyalty"|"impaling"|"riptide"|"channeling"=>is_trident(item),
  "density"|"breach"|"wind_burst"=>is_mace(item),
  _=>true,
 }
}
fn ench_info(id:&str)->(u32,u32){
 if let Some(c)=crate::enchant_table::CUSTOM.iter().find(|c|c.id==id){return (c.max,2)}
 if id=="mite:armor_unbreaking"{return (5,2)}
 if let Some(rest)=id.strip_prefix("mite:vibranium_"){
  return match rest{"sharpness"|"smite"|"bane_of_arthropods"=>(7,2),_=>(5,2)};
 }
 match id{
  "minecraft:unbreaking"=>(3,2),"minecraft:mending"=>(1,4),"minecraft:vanishing_curse"=>(1,8),
  "minecraft:fortune"=>(3,4),"minecraft:silk_touch"=>(1,8),"minecraft:efficiency"=>(5,1),
  "minecraft:sharpness"=>(5,1),"minecraft:smite"=>(5,2),"minecraft:bane_of_arthropods"=>(5,2),
  "minecraft:looting"=>(3,2),"minecraft:knockback"=>(2,2),"minecraft:fire_aspect"=>(2,4),"minecraft:sweeping_edge"=>(3,4),
  "minecraft:protection"=>(4,1),"minecraft:fire_protection"=>(4,2),"minecraft:blast_protection"=>(4,4),
  "minecraft:projectile_protection"=>(4,2),"minecraft:feather_falling"=>(4,2),"minecraft:respiration"=>(3,4),
  "minecraft:aqua_affinity"=>(1,4),"minecraft:thorns"=>(3,8),"minecraft:depth_strider"=>(3,4),
  "minecraft:frost_walker"=>(2,4),"minecraft:binding_curse"=>(1,8),"minecraft:soul_speed"=>(3,8),"minecraft:swift_sneak"=>(3,8),
  "minecraft:power"=>(5,1),"minecraft:punch"=>(2,4),"minecraft:flame"=>(1,4),"minecraft:infinity"=>(1,8),
  "minecraft:lure"=>(3,4),"minecraft:luck_of_the_sea"=>(3,4),"minecraft:density"=>(5,1),"minecraft:breach"=>(4,2),
  "minecraft:wind_burst"=>(3,4),"minecraft:loyalty"=>(3,2),"minecraft:impaling"=>(5,4),"minecraft:riptide"=>(3,4),
  "minecraft:channeling"=>(1,8),_=>(1,2),
 }
}
fn quote(h:&dyn Host,rank:usize,slots:&[Option<ItemStack>])->Result<Quote,i32>{
    if slots.len()!=3{return Err(0)}
    let left=slots[0].as_ref().ok_or(0)?;
    let right=slots[1].as_ref().ok_or(0)?;
    if left.count()!=1{return Err(2)}
    let id=left.item().id(h);
    if let Some((mat,..))=tool(&id){if access_rank(mat)>rank{return Err(3)}}
    let r=right.item().id(h);
    if r=="minecraft:enchanted_book"||r=="minecraft:book"&&!book_levels(right).is_empty(){
        // 附魔书：按原版铁砧规则合并同附魔等级、检查互斥与适用物品。
        let book=book_levels(right);
        if book.is_empty(){return Err(6)}
        let existing=on_item_levels(left);
        let mut merged=existing.clone();
        let mut applied=0u32;let mut cost=0i32;
        for (eid,lvl) in &book{
            if !supports_enchant(&id,eid,*lvl){continue}
            if merged.iter().any(|(old,_)|old!=eid&&!h.enchantments_compatible(old,eid)){continue}
            let (max,anvil_cost)=ench_info(eid);
            let cur=merged.get(eid).copied().unwrap_or(0);
            let new=if cur==0{*lvl}else if cur==*lvl{(cur+1).min(max).max(cur)}else{cur.max(*lvl)};
            if new>cur{
                merged.insert(eid.clone(),new);
                applied+=1;
                cost=cost.saturating_add((*lvl as i32).saturating_mul(anvil_cost.max(1) as i32).max(1));
            }
        }
        if applied==0{return Err(6)}
        let out=with_levels(left,&merged).ok_or(4)?;
        return Ok(Quote{fixed:out,take:1,cost:cost.max(1)});
    }
    let (mat,n,fallback)=tool(&id).ok_or(2)?;
    if access_rank(mat)>rank{return Err(3)}
    if left.damage()==0{return Err(2)}
    let cap=h.max_damage(left.item()).filter(|n|*n>0).unwrap_or(fallback);
    let wear=left.damage().min(cap);
    let nugget=METALS[mat].1;
    let ingot=match mat{
        0=>"minecraft:copper_ingot",1=>"minecraft:iron_ingot",2=>"mite:ancient_metal_ingot",
        3=>"mite:mithril_ingot",4=>"mite:adamantium_ingot",5=>"mite:vibranium",_=>"mite:silver_ingot",
    };
    let fixed_by=(cap/4).max(1);
    let (take,restored,cost)=if r==nugget||r==ingot{
        let unit=if r==nugget{n}else{1};
        let count=(right.count()/unit).min(wear.div_ceil(fixed_by));
        if count==0{return Err(4)}
        (count*unit,fixed_by.saturating_mul(count),count as i32)
    }else if left.item()==right.item() && right.count()==1 &&
              right.components().is_none_or(|c|Compound::from(c).is_empty()){
        // Like a vanilla same-item durability merge, including the 12% bonus.
        // Don't discard enchantments, names or mod data on a sacrificed tool.
        (1,cap.saturating_sub(right.damage()).saturating_add(cap*12/100),2)
    }else{return Err(4)};
    let mut out=left.clone();
    out.set_damage(wear.saturating_sub(restored));
    Ok(Quote{fixed:out,take,cost})
}
fn preview(h:&dyn Host,rank:usize,slots:&[Option<ItemStack>])->Vec<i32>{
    match quote(h,rank,slots){
        Ok(q)=>vec![rank as i32,1,q.cost,q.take as i32],
        Err(code)=>vec![rank as i32,code,0,0],
    }
}
struct RepairMenu;
#[mod_api::horizon_part]
impl MenuPart for RepairMenu{
    fn menu_slot_rules(&self,_:&dyn Host,e:&mut MenuSlotRulesEvent<'_>){
        if e.container==MenuContainer::Main&&e.slot==2{e.may_place=false;}
    }
}
struct RepairStation;
#[mod_api::horizon_part]
impl BlockPart for RepairStation{}
#[mod_api::horizon_part]
impl BlockEntityPart for RepairStation{
    fn block_entity_ticks(&self,_:&dyn Host,e:&mut BlockEntityTicksEvent<'_>){e.ticks=true;}
    fn block_entity_tick(&self,h:&mut dyn ServerHost,e:&mut BlockEntityTickEvent<'_>){
        *e.reply=BlockEntityTickReply::Unchanged;
        let Some(rank)=rank_at(h,e.pos)else{
            let next=vec![0,0,0,0];
            if e.entity.data!=next{e.entity.data=next;*e.reply=BlockEntityTickReply::Changed;}
            return
        };
        let mut items=e.entity.items.clone();
        let mut n=e.entity.nbt.clone();
        let mut done=flag(&n,"mite_done");
        let next;
        if done&&items[2].is_some(){
            next=vec![rank as i32,5,0,0];
        }else{
            if done{n.remove(&"mite_done".into());}
            let probe=[items.get(0).cloned().flatten(),items.get(1).cloned().flatten(),None];
            match quote(h,rank,&probe){
                Ok(q)=>{items[2]=Some(q.fixed.clone());next=vec![rank as i32,1,q.cost,q.take as i32];}
                Err(code)=>{items[2]=None;next=vec![rank as i32,code,0,0];}
            }
        }
        if items!=e.entity.items || n!=e.entity.nbt || e.entity.data!=next{
            e.entity.items=items;e.entity.nbt=n;e.entity.data=next;
            *e.reply=BlockEntityTickReply::Changed;
        }
    }
    fn screen(&self,_:&dyn Host,_:&mut ScreenEvent<'_>)->Option<Screen>{
        Some(Screen{width:176.,height:166.,slots:vec![Some(ScreenSlot{position:[27.,47.],no_item_icon:None}),Some(ScreenSlot{position:[76.,47.],no_item_icon:None}),Some(ScreenSlot{position:[134.,47.],no_item_icon:None})],
            inventory_x:8.,inventory_y:84.,own_background:true,own_labels:true,..Default::default()})
    }
    fn screen_draw(&self,_:&dyn ClientHost,e:&mut ScreenDrawEvent<'_>){
        let [x,y]=e.origin;
        let data=e.data;
        let rank=data.first().copied().unwrap_or(0).clamp(0,5) as usize;
        let status=data.get(1).copied().unwrap_or(0);
        let cost=data.get(2).copied().unwrap_or(0);
        // 原版铁砧界面：原版 GUI 贴图 + 原版槽位/标题/附魔花费。
        let mut bg=e.draw.sprite("gui/container/anvil",[0.,0.,176.,166.],[x,y,176.,166.],None);
        if !bg{bg=e.draw.sprite("gui/sprites/container/anvil",[0.,0.,176.,166.],[x,y,176.,166.],None);}
        if !bg{
            e.draw.fill([x,y,176.,166.],0xffc6c6c6);
            for (sx,sy) in [(27.,47.),(76.,47.),(134.,47.),(8.,84.)]{e.draw.fill([x+sx-1.,y+sy-1.,18.,18.],0xff8b8b8b);}
        }
        // 原版 anvil 贴图在名称输入框位置自带红色占位，必须盖一层原版输入框底图，
        // 否则标题下方会露出一条红条（本模组铁砧不提供改名输入）。
        let mut field=e.draw.sprite("gui/sprites/container/anvil/text_field_disabled",[0.,0.,110.,16.],[x+59.,y+20.,110.,16.],None);
        if !field{field=e.draw.sprite("gui/sprites/container/anvil/text_field",[0.,0.,110.,16.],[x+59.,y+20.,110.,16.],None);}
        if !field{e.draw.fill([x+59.,y+20.,110.,16.],0xff3f3f3f);}
        e.draw.text("修理和命名",[x+60.,y+6.],0xff404040,false);
        if status==1{
            e.draw.text(&format!("附魔花费：{}",cost.max(1)),[x+68.,y+68.],if cost>=40{0xffff5555}else{0xff80ff20},false);
        }else if status!=0{
            let label=match status{
                2=>"不能修复此物品",3=>"需要更高级铁砧",4=>"请放入材料或附魔书",
                5=>"请取出修复结果",6=>"附魔书不适用",_=>"",
            };
            if !label.is_empty(){e.draw.text(label,[x+8.,y+68.],0xffaa2222,false);}
        }
        let _=rank;
    }
    fn screen_click(&self,_:&dyn ClientHost,_:&mut ScreenClickEvent<'_>)->Option<i32>{None}
    fn menu_button(&self,h:&mut dyn ServerHost,e:&mut MenuButtonEvent<'_>){
        if e.context.id!=REPAIR||e.carried.is_some(){return}
        let Some(p)=h.player(e.context.player)else{return};
        let gm=p.game_mode(h);
        if !matches!(gm,Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative)){return}
        let Some(rank)=rank_at(h,e.context.pos)else{return};
        let Ok(q)=quote(h,rank,&e.entity.items)else{return};
        if e.entity.data!=preview(h,rank,&e.entity.items){return}
        if gm!=Some(GameMode::Creative) && h.transaction(|h,_|{
            let xp=p.experience(h).ok_or(())?.level;
            if xp<q.cost || !p.set_experience_levels(h,xp-q.cost){return Err(())}
            Ok(())
        }).is_err(){
            let _=p.action_bar(h,Text::literal("经验等级不足"));return
        }
        e.entity.items[0]=None;
        e.entity.items[1]=e.entity.items[1].take().and_then(|r|r.shrink(q.take));
        e.entity.items[2]=Some(q.fixed);
        e.entity.data=vec![rank as i32,5,0,0];
    }
}
pub fn container_click(h:&mut dyn ServerHost,e:&mut ContainerClickEvent<'_>)->Flow{
 // 成品槽常驻显示修复/附魔结果预览：点预览结算扣经验，再点一次取走成品。
 if e.slot!=2||e.button!=0||e.mode!=0||e.carried.is_some(){return Flow::Continue}
 let Some(pos)=peek_open(e.player)else{return Flow::Continue};
 let Some(p)=h.player(e.player)else{return Flow::Continue};
 let Some(l)=p.level(h)else{return Flow::Continue};
 let Some(state)=l.block_state(h,pos)else{return Flow::Continue};
 let Some(rank)=physical_anvil_rank(&state.block().id(h))else{return Flow::Continue};
 let Some(ent)=h.block_entity(l,pos)else{return Flow::Continue};
 let mut items:Vec<Option<ItemStack>>=Vec::with_capacity(3);
 let Some(backend)=mod_api::backend_of(h)else{return Flow::Continue};
 for slot in 0..3u32{
  match backend.block_entity_item_slot(ent,slot){Ok(s)=>items.push(s),Err(_)=>return Flow::Continue}
 }
 let data=backend.block_entity_data_slots(ent).unwrap_or_default();
 let status=data.get(1).copied().unwrap_or(0);
 if status==5&&items[2].is_some(){
  // 已经是做好的成品：放行原版取出逻辑。
  forget_open(e.player);
  return Flow::Continue
 }
 if status!=1||items[2].is_none(){return Flow::Continue}
 let probe=[items[0].clone(),items[1].clone(),None];
 let Ok(q)=quote(h,rank,&probe)else{return Flow::Continue};
 let rest=items[1].clone().and_then(|r|r.shrink(q.take));
 let ok=h.transaction(|h,_|{
  let p=h.player(e.player).ok_or(())?;
  if p.game_mode(h)!=Some(GameMode::Creative){
   let xp=p.experience(h).ok_or(())?.level;
   if xp<q.cost||!p.set_experience_levels(h,xp-q.cost){return Err(())}
  }
  let tx=h.transaction_current().ok_or(())?;
  let bm=mod_api::backend_mut_of(h).ok_or(())?;
  bm.block_entity_set_item_slot(ent,&tx,0,None).map_err(|_|())?;
  bm.block_entity_set_item_slot(ent,&tx,1,rest).map_err(|_|())?;
  bm.block_entity_set_item_slot(ent,&tx,2,Some(q.fixed)).map_err(|_|())?;
  let _=bm.block_entity_set_data_slots(ent,vec![rank as i32,5,0,0]);
  Ok(())
 }).is_ok();
 if ok{
  let mut n=Compound::new();n.insert("mite_done".into(),Tag::Int(1));
  if let Some(bm)=mod_api::backend_mut_of(h){let _=bm.block_entity_merge_data(ent,n);}
  e.cancelled=true;Flow::Cancel
 }else{
  let _=p.action_bar(h,Text::literal("经验等级不足"));
  e.cancelled=true;Flow::Cancel
 }
}

