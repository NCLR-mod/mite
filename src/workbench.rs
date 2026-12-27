use std::collections::BTreeMap;
use mod_api::*;
pub const ID:&str="mite:timed_workbench";
const PRODUCT:usize=9;
const OVER:&str="mite_out_over";
const START:i32=700;
pub const AUTOFILL_BASE:i32=800;
static OPEN_BENCH:std::sync::Mutex<Option<BTreeMap<u128,[i32;3]>>> = std::sync::Mutex::new(None);
fn remember_open(player:u128,pos:[i32;3]){
 if let Ok(mut m)=OPEN_BENCH.lock(){m.get_or_insert_with(BTreeMap::new).insert(player,pos);}
}
fn peek_open(player:u128)->Option<[i32;3]>{
 OPEN_BENCH.lock().ok().and_then(|m|m.as_ref().and_then(|b|b.get(&player).copied()))
}
fn forget_open(player:u128){
 if let Ok(mut m)=OPEN_BENCH.lock(){if let Some(b)=m.as_mut(){b.remove(&player);}}
}
// Stronger tools in the table finish the same recipe sooner. The existing
// Vibranium block entity ID and timing stay intact in migrated saves.
// (方块短名, 方块 ID, 中文名, 合成耗时档, 工作台等级)
// 工具材质顺序：燧石 → 铜 → 银 → 金 → 铁 → 黑曜石 → 远古金属 →
// 秘银 → 艾德曼 → 振金。黑曜石没有独立工作台，由铁工作台解锁；
// 铁工作台等级设为 6，因此可做铁与黑曜石工具，远古金属台为 7。
const BENCHES:[(&str,&str,&str,i32,i32);9]=[
 ("workbench_flint","mite:workbench_flint","燧石工作台",2,1),
 ("workbench_copper","mite:workbench_copper","铜工作台",3,2),
 ("workbench_silver","mite:workbench_silver","银工作台",3,3),
 ("workbench_gold","mite:workbench_gold","金工作台",3,4),
 ("workbench_iron","mite:workbench_iron","铁工作台",4,6),
 ("workbench_ancient_metal","mite:workbench_ancient_metal","远古金属工作台",5,7),
 ("workbench_mithril","mite:workbench_mithril","秘银工作台",6,8),
 ("workbench_adamantium","mite:workbench_adamantium","艾德曼工作台",7,9),
 ("timed_workbench",ID,"振金工作台",8,10),
];
fn bench(id:&str)->Option<&'static (&'static str,&'static str,&'static str,i32,i32)>{
 BENCHES.iter().find(|b|b.1==id)
}
pub fn bench_rank(id:&str)->i32{bench(id).map_or(0,|b|b.4)}
pub struct ToolRecipeId{pub result:String,pub rank:i32,pub cells:[Option<String>;9]}
pub fn tool_recipes_all()->Vec<ToolRecipeId>{
 let mut out=Vec::new();
 for t in TIERS.iter(){
  for name in t.kinds{
   let Some(pat)=pattern_of(name)else{continue};
   let mut cells:[Option<String>;9]=std::array::from_fn(|_|None);
   for row in 0..3{for col in 0..3{
    let ch=pat[row].as_bytes().get(col).copied().unwrap_or(b' ');
    cells[row*3+col]=match ch{b'I'=>Some(t.ingot.to_owned()),b'S'=>Some(t.handle.to_owned()),_=>None};
   }}
   out.push(ToolRecipeId{result:format!("mite:{}_{}",t.prefix,name),rank:t.rank,cells});
  }
 }
 out
}
const ALL_TOOLS:&[&str]=&["sword","shovel","pickaxe","axe","hoe","hatchet","knife","dagger","battle_axe","war_hammer","mattock","scythe","shears","bucket"];
const NO_SHEARS:&[&str]=&["sword","shovel","pickaxe","axe","hoe","hatchet","knife","dagger","battle_axe","war_hammer","mattock","scythe","bucket"];
const TOOL_PATTERNS:[(&str,[&str;3]);14]=[
 ("sword",["I","I","S"]),
 ("shovel",["I","S","S"]),
 ("pickaxe",["III"," S "," S "]),
 ("axe",["II","IS"," S"]),
 ("hoe",["II"," S"," S"]),
 ("hatchet",["SI","S ",""]),
 ("knife",["IS","",""]),
 ("dagger",["I","S",""]),
 ("battle_axe",["I I","ISI"," S "]),
 ("war_hammer",["III","ISI"," S "]),
 ("mattock",["III","IS "," S "]),
 ("scythe",["III","  S","  S"]),
 ("shears",[" I","I ",""]),
 ("bucket",["I I"," I ",""]),
];
struct TierTools{rank:i32,prefix:&'static str,ingot:&'static str,handle:&'static str,kinds:&'static [&'static str]}
const TIERS:[TierTools;9]=[
 TierTools{rank:1,prefix:"flint",ingot:"minecraft:flint",handle:"minecraft:stick",kinds:&["hatchet"]},
 TierTools{rank:2,prefix:"copper",ingot:"minecraft:copper_ingot",handle:"minecraft:stick",kinds:ALL_TOOLS},
 TierTools{rank:3,prefix:"silver",ingot:"mite:silver_ingot",handle:"minecraft:stick",kinds:&["sword","bucket"]},
 TierTools{rank:5,prefix:"iron",ingot:"minecraft:iron_ingot",handle:"minecraft:stick",kinds:NO_SHEARS},
 TierTools{rank:6,prefix:"obsidian",ingot:"minecraft:obsidian",handle:"minecraft:stick",kinds:&["shovel","knife","hatchet","axe","bucket"]},
 TierTools{rank:7,prefix:"ancient_metal",ingot:"mite:ancient_metal_ingot",handle:"minecraft:stick",kinds:ALL_TOOLS},
 TierTools{rank:8,prefix:"mithril",ingot:"mite:mithril_ingot",handle:"minecraft:stick",kinds:ALL_TOOLS},
 TierTools{rank:9,prefix:"adamantium",ingot:"mite:adamantium_ingot",handle:"minecraft:stick",kinds:ALL_TOOLS},
 TierTools{rank:10,prefix:"vibranium",ingot:"mite:vibranium",handle:"minecraft:stick",kinds:&["sword","battle_axe","war_hammer","dagger","pickaxe","axe","shovel","bucket"]},
];
pub fn register(r:&mut dyn Registrar){
 for (short,id,_,_,_) in BENCHES{
  let ty=r.block_entity_type(short).blocks(&[short]).build();
  r.block_entity_part(&ty,Bench).expect("MITE timed workbench");
  let b=r.block_key(id);
  r.block_container(&b,ModContainer{slots:10,faces:std::array::from_fn(|_|Vec::new()),inputs:(0..9).collect(),outputs:vec![PRODUCT],menu:Some(id.into()),facing:None});
  r.menu_part(id,BenchMenu);
 }
}
pub fn open(h:&mut dyn ServerHost,e:&mut RightClickBlockEvent<'_>)->Flow {
 if !matches!(e.click.hand,Hand::Main){return Flow::Continue}
 let Some(p)=h.player(e.click.player) else{return Flow::Continue};
 let Some(l)=p.level(h) else{return Flow::Continue};
 if !l.block_state(h,e.click.pos).is_some_and(|s|bench(&s.block().id(h)).is_some()){return Flow::Continue}
 if p.entity().is_shift_key_down(h)==Some(true){return Flow::Continue}
 let Some(ent)=h.block_entity(l,e.click.pos) else{return Flow::Continue};
 if p.open_menu(h,ent).ok()!=Some(true){return Flow::Continue}
 remember_open(p.uuid(),e.click.pos);
 *e.cancellation_result=InteractionResult::Consume;Flow::Cancel
}
// 关闭工作台界面时归还方块实体里的真实物品：0..9 是玩家放入的材料/剩余物；
// 成品槽 9 只有在制作已完成（mite_done）时才是真实产物，平时只是配方预览，不能白给。
pub fn on_container_close(h:&mut dyn ServerHost,e:&mut PlayerContainerCloseEvent<'_>){
 if bench(e.menu).is_none(){return}
 let remembered=peek_open(e.player);
 forget_open(e.player);
 let Some(pos)=e.pos.or(remembered)else{return};
 let Some(p)=h.player(e.player)else{return};
 let Some(l)=p.level(h)else{return};
 let Some(ent)=h.block_entity(l,pos)else{return};
 let Some(b)=mod_api::backend_of(h)else{return};
 let mut items=Vec::with_capacity(10);
 for slot in 0..10u32{
  match b.block_entity_item_slot(ent,slot){Ok(s)=>items.push(s),Err(_)=>return}
 }
 let nbt=b.block_entity_data(ent).unwrap_or_default();
 let done=number(&nbt,"mite_done")!=0&&items[PRODUCT].is_some();
 let over=number(&nbt,OVER).max(0) as u32;
 let mut take:Vec<ItemStack>=items[..PRODUCT].iter().flatten().cloned().collect();
 if done{
  if let Some(product)=items[PRODUCT].clone(){
   take.push(product);
   if over>0{if let Some(mut extra)=items[PRODUCT].clone(){if extra.set_count(over).is_ok(){take.push(extra);}}}
  }
 }
 if items.iter().all(Option::is_none)&&over==0{return}
 let ok=h.transaction(|h,_|{
  let tx=h.transaction_current().ok_or(())?;
  let bm=mod_api::backend_mut_of(h).ok_or(())?;
  for slot in 0..10u32{
   bm.block_entity_set_item_slot(ent,&tx,slot,None).map_err(|_|())?;
  }
  let _=bm.block_entity_replace_data(ent,Compound::new());
  let _=bm.block_entity_set_data_slots(ent,vec![0]);
  Ok::<(),()>(())
 }).is_ok();
 if !ok{return}
 for st in take{
  // give_stack 会把背包放不下的部分掉落在玩家面前。
  if p.give_stack(h,st.clone()).is_err(){let _=p.drop_stack(h,st,false);}
 }
}
fn pattern_of(kind:&str)->Option<&'static [&'static str;3]>{
 TOOL_PATTERNS.iter().find(|(name,_)|*name==kind).map(|(_,p)|p)
}
fn matches_pattern(h:&dyn Host,slots:&[Option<ItemStack>],pat:&[&str;3],ingot:&str,handle:&str)->bool{
 if slots.len()!=9{return false}
 for row in 0..3{
  for col in 0..3{
   let want=pat[row].as_bytes().get(col).copied().unwrap_or(b' ');
   let actual=&slots[row*3+col];
   let ok=match want{
    b' '=>actual.is_none(),
    b'I'=>actual.as_ref().is_some_and(|s|s.count()>0&&s.item().id(h)==ingot),
    b'S'=>actual.as_ref().is_some_and(|s|{
     let id=s.item().id(h);s.count()>0&&(id==handle||(handle=="minecraft:stick"&&id=="mite:obsidian_stick"))
    }),
    _=>false,
   };
   if !ok{return false}
  }
 }
 true
}
fn tool_recipe(h:&dyn Host,slots:&[Option<ItemStack>],kind:&str)->Option<RecipeMatch>{
 let rank=bench(kind).map_or(0,|b|b.4);
 if rank==0{return None}
 for t in TIERS.iter().filter(|t|t.rank<=rank){
  for name in t.kinds{
   let Some(pat)=pattern_of(name)else{continue};
   if !matches_pattern(h,slots,pat,t.ingot,t.handle){continue}
   let out=format!("mite:{}_{}",t.prefix,name);
   let Some(id)=Identifier::parse(&out).ok()else{continue};
   let Some(item)=h.item_key(&id)else{continue};
   return Some(RecipeMatch::new(id,ItemStack::new(item,1)?,vec![None;9],0.,0))
  }
 }
 None
}
pub struct BookRecipe{pub result:ItemKey,pub cells:[Option<ItemKey>;9]}
pub fn book_recipes(h:&dyn ClientHost,kind:&str)->Vec<BookRecipe>{
 let mut out=Vec::new();
 let rank=bench(kind).map_or(0,|b|b.4);
 for t in TIERS.iter().filter(|t|t.rank<=rank){
  let ingot=Identifier::parse(t.ingot).ok().and_then(|i|h.item_key(&i));
  let handle=Identifier::parse(t.handle).ok().and_then(|i|h.item_key(&i));
  for name in t.kinds{
   let Some(pat)=pattern_of(name)else{continue};
   let out_id=format!("mite:{}_{}",t.prefix,name);
   let Some(result)=Identifier::parse(&out_id).ok().and_then(|i|h.item_key(&i))else{continue};
   let mut cells=[None;9];
   for row in 0..3{for col in 0..3{
    let ch=pat[row].as_bytes().get(col).copied().unwrap_or(b' ');
    cells[row*3+col]=match ch{b'I'=>ingot,b'S'=>handle,_=>None};
   }}
   out.push(BookRecipe{result,cells});
  }
 }
 out
}
fn duration(id:&str,output:&str)->i32{
 if id.starts_with("mite:") && output.contains("vibranium"){100}
 else if ["_pickaxe","_axe","_sword","_helmet","_chestplate","_leggings","_boots"].iter().any(|s|output.ends_with(s)){60}
 else{30}
}
fn number(data:&Compound,key:&str)->i64{
 match data.get(&key.into()){Some(Tag::Long(n))=>*n,Some(Tag::Int(n))=>i64::from(*n),_=>0}
}
// 单槽最多只能放 max_stack_size 个；锭在贝爷里只叠 8 个，但「块 → 9 锭」这类
// 配方的产物数量会超过上限。成品槽显示第一批（最多一叠），余量记在 OVER，
// 玩家取出成品或关闭工作台时把余量按满叠分批一并交付，避免方块拆不成锭。
fn output_max(h:&dyn Host,stack:&ItemStack)->u32{
 h.max_stack_size(stack.item()).filter(|n|*n>0).unwrap_or(64).max(1)
}
fn output_parts(h:&dyn Host,output:&ItemStack)->Vec<ItemStack>{
 let max=output_max(h,output);
 let mut left=output.count();
 let mut out=Vec::new();
 while left>0{
  let n=left.min(max);
  let mut part=output.clone();
  if part.set_count(n).is_err(){break}
  out.push(part);left-=n;
 }
 out
}
fn give_output(h:&mut dyn ServerHost,p:PlayerRef,output:&ItemStack){
 for st in output_parts(h,output){
  if p.give_stack(h,st.clone()).is_err(){let _=p.drop_stack(h,st,false);}
 }
}
fn clear_over(h:&mut dyn ServerHost,ent:BlockEntityRef){
 if let Some(b)=mod_api::backend_of(h)
  && let Some(mut data)=b.block_entity_data(ent)
  && data.contains_key(&OVER.into()){
   data.remove(&OVER.into());
   if let Some(bm)=mod_api::backend_mut_of(h){let _=bm.block_entity_replace_data(ent,data);}
 }
}
fn fingerprint(slots:&[Option<ItemStack>],r:&RecipeMatch)->i64 {
 let snapshot=format!("{:?}/{:?}/{:?}/{:?}",slots,r.recipe,r.output,r.remainders);
 snapshot.bytes().fold(0xcbf29ce484222325u64,|n,b|(n^u64::from(b)).wrapping_mul(0x100000001b3)) as i64
}
fn craft_plan(h:&dyn Host,slots:&[Option<ItemStack>],r:&RecipeMatch)->Option<Vec<Option<ItemStack>>>{
 if slots.iter().all(Option::is_none)||r.remainders.len()!=9||slots.len()!=9{return None}
 let mut plan=Vec::with_capacity(9);
 for (src,rem) in slots.iter().zip(&r.remainders) {
  let left=src.as_ref().and_then(|s|s.clone().shrink(1));
  let combined=match (left,rem) {
   (None,Some(keep))=>Some(keep.clone()),
   (Some(mut left),Some(rem))=>{
    let sum=left.count().checked_add(rem.count())?;
    if !left.is_stackable_with(rem)||sum>h.max_stack_size(left.item())?||left.set_count(sum).is_err(){return None}
    Some(left)
   },
   (x,None)=>x,
  };
  plan.push(combined);
 }
 Some(plan)
}
fn resolve_recipe(h:&dyn Host,id:&str,slots:&[Option<ItemStack>])->Option<(RecipeMatch,i64)>{
 let l=h.level(&h.dimension().to_string())?;
 let ty=Identifier::parse("minecraft:crafting").unwrap();
 let own=tool_recipe(h,slots,id);
 let r=own.or_else(||l.recipe_for(h,&ty,&RecipeInput::Crafting{width:3,height:3,slots:slots.to_vec()}).ok().flatten())?;
 if !matches!(r.recipe.namespace(),"minecraft"|"mite")
  ||!matches!(r.output.item().id(h).split(':').next(),Some("minecraft"|"mite")){return None}
 craft_plan(h,slots,&r)?;
 let sig=fingerprint(slots,&r);
 Some((r,sig))
}
pub fn container_click(h:&mut dyn ServerHost,e:&mut ContainerClickEvent<'_>)->Flow{
 // 成品槽常驻显示可制作成品的预览，但预览不是真实产物：任何点击方式都不能直接取走。
 // 只有 已完成(mite_done) 时才放行原版取出；制作中或仅预览时统一拦截，
 // 其中空手左键点预览才作为“确认开始制作”，其余（右键/Shift/数字键/手持物品/拖拽）
 // 全部取消，避免把预览成品白拿出去再被下一 tick 重新生成。
 if e.slot!=PRODUCT as i32{return Flow::Continue}
 let Some(pos)=peek_open(e.player)else{return Flow::Continue};
 let Some(p)=h.player(e.player)else{return Flow::Continue};
 let Some(l)=p.level(h)else{return Flow::Continue};
 let Some(state)=l.block_state(h,pos)else{return Flow::Continue};
 let id=state.block().id(h);
 if bench_rank(&id)==0{return Flow::Continue}
 let Some(ent)=h.block_entity(l,pos)else{return Flow::Continue};
 let mut items:Vec<Option<ItemStack>>=Vec::with_capacity(10);
 let Some(backend)=mod_api::backend_of(h)else{return Flow::Continue};
 for slot in 0..10u32{
  match backend.block_entity_item_slot(ent,slot){Ok(s)=>items.push(s),Err(_)=>return Flow::Continue}
 }
 if items.len()!=10{return Flow::Continue}
 let bar=backend.block_entity_data_slots(ent).and_then(|d|d.first().copied()).unwrap_or(0);
 let done=backend.block_entity_data(ent).is_some_and(|n|number(&n,"mite_done")!=0);
 if items[PRODUCT].is_some(){
  if done{
   // 成品超出单格叠加上限时，余量随第一次取出一并交付（先清 NBT 防止重复发）。
   let over=backend.block_entity_data(ent).map(|n|number(&n,OVER)).unwrap_or(0).max(0) as u32;
   if over>0{
    if let Some(mut extra)=items[PRODUCT].clone(){
     if extra.set_count(over).is_ok(){give_output(h,p,&extra);}
    }
    clear_over(h,ent);
   }
   // 保持打开映射：同一界面里继续制作下一批时仍要拦截预览成品。
   return Flow::Continue
  }
  if bar>0||e.button!=0||e.mode!=0||e.carried.is_some(){
   e.cancelled=true;return Flow::Cancel
  }
 }else if e.button!=0||e.mode!=0||e.carried.is_some(){
  return Flow::Continue
 }
 let Some((_,sig))=resolve_recipe(h,&id,&items[..9])else{
  // 预览已经过期（材料在 tick 之前被拿走）：不能放行取出旧预览。
  if items[PRODUCT].is_some(){e.cancelled=true;return Flow::Cancel}
  return Flow::Continue
 };
 let mut n=Compound::new();
 n.insert("mite_run_sig".into(),Tag::Long(sig));
 n.insert("mite_elapsed".into(),Tag::Int(0));
 n.insert("mite_sig".into(),Tag::Long(0));
 n.insert("mite_done".into(),Tag::Int(0));
 if let Some(bm)=mod_api::backend_mut_of(h){let _=bm.block_entity_merge_data(ent,n);}
 // 保持映射：制作期间继续拦截成品槽，做完后再放行取走并清理。
 e.cancelled=true;
 Flow::Cancel
}
fn inventory_items(h:&mut dyn ServerHost,p:PlayerRef)->Option<Vec<(u32,ItemStack)>>{
 let b=mod_api::backend_of(h)?;
 Some(b.player_inventory_slots(p)?.into_iter().filter(|(slot,_)|*slot<36).collect())
}
fn counts_from(inv:&[(u32,ItemStack)],h:&dyn Host,extra:&[Option<ItemStack>])->BTreeMap<String,u32>{
 let mut m=BTreeMap::new();
 for (_,st) in inv{let n=st.count().max(1);*m.entry(st.item().id(h)).or_insert(0)+=n;}
 for st in extra.iter().flatten(){let n=st.count().max(1);*m.entry(st.item().id(h)).or_insert(0)+=n;}
 m
}
fn solve_slots(slots:&[Option<Vec<String>>;9],have:&BTreeMap<String,u32>)->Option<[Option<String>;9]>{
 let mut cells:Vec<(usize,&Vec<String>)>=Vec::new();
 for (i,c) in slots.iter().enumerate(){if let Some(v)=c{cells.push((i,v));}}
 if cells.is_empty(){return None}
 let mut rem=have.clone();
 let mut out:[Option<String>;9]=std::array::from_fn(|_|None);
 fn rec(i:usize,cells:&[(usize,&Vec<String>)],rem:&mut BTreeMap<String,u32>,out:&mut [Option<String>;9])->bool{
  if i>=cells.len(){return true}
  let (slot,cands)=cells[i];
  for id in cands{
   if let Some(n)=rem.get_mut(id)&&*n>0{
    *n-=1;out[slot]=Some(id.clone());
    if rec(i+1,cells,rem,out){return true}
    out[slot]=None;*rem.get_mut(id).unwrap()+=1;
   }
  }
  false
 }
 if rec(0,&cells,&mut rem,&mut out){Some(out)}else{None}
}
fn take_from_inventory(h:&mut dyn ServerHost,p:PlayerRef,inv:&mut Vec<(u32,ItemStack)>,id:&str)->bool{
 let Some(pos)=inv.iter().position(|(_,s)|s.count()>0&&s.item().id(h)==id)else{return false};
 let rest=inv[pos].1.clone().shrink(1);
 if p.set_inventory_slot(h,inv[pos].0,rest.clone()).is_err(){return false}
 if let Some(left)=rest{inv[pos].1=left}else{inv.remove(pos);}
 true
}
fn autofill(h:&mut dyn ServerHost,p:PlayerRef,e:&mut MenuButtonEvent<'_>,mut raw:i32){
 if raw<0{return}
 let specs=crate::recipe_book::specs(&*h);
 let Some(spec)=specs.get(raw as usize)else{return};
 if spec.rank>bench_rank(e.entity.id()){
  let _=p.action_bar(h,Text::literal(format!("工作台等级不足，需要等级 {} 的工作台",spec.rank)));
  return
 }
 let bar=e.entity.data.first().copied().unwrap_or(0);
 if bar>0||number(&e.entity.nbt,"mite_run_sig")!=0||number(&e.entity.nbt,"mite_done")!=0{
  let _=p.action_bar(h,Text::literal("工作台正在制作中，请稍候"));return
 }
 let mut items=e.entity.items.clone();
 if items.len()!=10{return}
 let Some(mut inv)=inventory_items(h,p)else{
  let _=p.action_bar(h,Text::literal("读取背包失败，请手动把材料放进合成格"));return
 };
 // 先只检查材料，不够时不改动原有合成格，由客户端显示配方预览。
 let have=counts_from(&inv,h,&items[..9]);
 if solve_slots(&spec.slots,&have).is_none(){
  let _=p.action_bar(h,Text::literal("材料不足，已在合成格显示所需配方"));return
 }
 // 材料足够：先把原合成格里的东西还给玩家，再按配方从背包取一份材料放进格子。
 for slot in 0..9{
  if let Some(st)=items[slot].take(){
   if p.give_stack(h,st.clone()).is_err(){
    items[slot]=Some(st);e.entity.items=items;
    let _=p.action_bar(h,Text::literal("背包已满，无法取出合成格原有物品"));return
   }
  }
 }
 e.entity.items=items.clone();
 let Some(mut inv2)=inventory_items(h,p)else{return};
 let have2=counts_from(&inv2,h,&[]);
 let Some(chosen)=solve_slots(&spec.slots,&have2)else{
  let _=p.action_bar(h,Text::literal("材料不足，无法制作这个配方"));return
 };
 for (slot,id) in chosen.iter().enumerate(){
  let Some(id)=id else{continue};
  if !take_from_inventory(h,p,&mut inv2,id){
   let _=p.action_bar(h,Text::literal("材料放入合成格失败"));return
  }
  let Some(key)=h.item_key(&Identifier::parse(id).unwrap_or_else(|_|Identifier::parse("minecraft:air").unwrap()))else{
   items[..9].iter_mut().for_each(|s|*s=None);e.entity.items=items;return
  };
  let Some(stack)=ItemStack::new(key,1)else{return};
  items[slot]=Some(stack);
 }
 // 只把材料放入合成格并清空计时状态；玩家确认点击成品槽/“制作”后才开始计时。
 items[PRODUCT]=None;
 e.entity.items=items;
 let mut n=e.entity.nbt.clone();
 n.remove(&"mite_run_sig".into());n.remove(&"mite_elapsed".into());
 n.remove(&"mite_sig".into());n.remove(&"mite_done".into());n.remove(&"mite_auto_owner".into());
 e.entity.nbt=n;e.entity.data=vec![0];
 let _=p.action_bar(h,Text::literal("材料已放入合成格，请点击制作或成品槽确认"));
}
struct BenchMenu;
#[mod_api::horizon_part]
impl MenuPart for BenchMenu{
 fn menu_slot_rules(&self,_:&dyn Host,e:&mut MenuSlotRulesEvent<'_>){if e.slot==PRODUCT{e.may_place=false;}}
}
struct Bench;
#[mod_api::horizon_part]
impl BlockPart for Bench{}
#[mod_api::horizon_part]
impl BlockEntityPart for Bench {
 fn block_entity_ticks(&self,_:&dyn Host,e:&mut BlockEntityTicksEvent<'_>){e.ticks=true;}
 fn menu_button(&self,h:&mut dyn ServerHost,e:&mut MenuButtonEvent<'_>){
  if (AUTOFILL_BASE..AUTOFILL_BASE+20000).contains(&e.context.id){
   let Some(p)=h.player(e.context.player)else{return};
   autofill(h,p,e,e.context.id-AUTOFILL_BASE);
   return
  }
  if e.context.id!=START{return}
  let items=e.entity.items.clone();
  if items.len()!=10{return}
  let bar=e.entity.data.first().copied().unwrap_or(0);
  if bar>0{return}
  let Some((_,sig))=resolve_recipe(h,e.entity.id(),&items[..9])else{return};
  let mut n=e.entity.nbt.clone();
  n.insert("mite_run_sig".into(),Tag::Long(sig));
  n.insert("mite_elapsed".into(),Tag::Int(0));
  n.remove(&"mite_sig".into());
  n.insert("mite_done".into(),Tag::Int(0));
  if items!=e.entity.items || n!=e.entity.nbt || e.entity.data!=vec![0]{
   e.entity.items=items;e.entity.nbt=n;e.entity.data=vec![0];
  }
 }
 fn screen(&self,_:&dyn Host,_:&mut ScreenEvent<'_>)->Option<Screen>{
  crate::recipe_book::reset();
  // 原版 3×3 合成台布局：176×166，九宫格 (30,17) 起每格 18px，
  // 结果槽 (124,35)，物品栏 (8,84)。不再绘制自定义大面板/侧边配方栏。
  let grid=(0..9).map(|i|Some(ScreenSlot{position:[30.+18.*(i%3) as f32,17.+18.*(i/3) as f32],no_item_icon:None}));
  Some(Screen{width:176.,height:166.,slots:grid.chain([Some(ScreenSlot{position:[124.,35.],no_item_icon:None})]).collect(),
   inventory_x:8.,inventory_y:84.,own_background:true,own_labels:true,..Default::default()})
 }
 fn screen_draw(&self,h:&dyn ClientHost,e:&mut ScreenDrawEvent<'_>){
  let [x,y]=e.origin;
  // 直接用原版合成台 GUI 贴图（含九宫格、结果槽、物品栏格子与箭头）。
  let mut bg=e.draw.sprite("gui/container/crafting_table",[0.,0.,176.,166.],[x,y,176.,166.],None);
  if !bg{bg=e.draw.sprite("gui/sprites/container/crafting_table",[0.,0.,176.,166.],[x,y,176.,166.],None);}
  if !bg{
   e.draw.fill([x,y,176.,166.],0xffc6c6c6);
   for i in 0..9{e.draw.fill([x+29.+18.*(i%3) as f32,y+16.+18.*(i/3) as f32,18.,18.],0xff737373);}
   for row in 0..3{for col in 0..9{e.draw.fill([x+7.+18.*col as f32,y+83.+18.*row as f32,18.,18.],0xff737373);}}
   for col in 0..9{e.draw.fill([x+7.+18.*col as f32,y+141.,18.,18.],0xff737373);}
   e.draw.fill([x+123.,y+34.,18.,18.],0xff737373);
  }
  let name_key=if e.block.starts_with("mite:"){format!("block.{}",e.block)}else{format!("block.mite.{}",e.block)};
  let title=h.translate(&name_key).unwrap_or_else(||bench(e.block).map_or("工作台",|b|b.2).to_owned());
  e.draw.text(&title,[x+29.,y+6.],0xff404040,false);
  let inv=h.translate("container.inventory").unwrap_or_else(||"物品栏".to_owned());
  e.draw.text(&inv,[x+8.,y+72.],0xff404040,false);
  // 原版熔炉进度箭头。
  let bar=(e.data.first().copied().unwrap_or(0).clamp(0,36) as f32)/36.;
  let fill=24.*bar;
  if fill>0.5{
   if !e.draw.sprite("gui/sprites/container/furnace/burn_progress",[0.,0.,fill,16.],[x+90.,y+35.,fill,16.],None){
    e.draw.fill([x+91.,y+40.,fill,4.],0xffd98a32);
   }
  }
  // 成品槽在引擎里属于槽位，点击不会走 screen_click；额外提供一个非槽位的“制作”按钮。
  if !e.draw.sprite("gui/sprites/widget/button",[0.,0.,67.,20.],[x+86.,y+54.,34.,15.],None){
   e.draw.fill([x+86.,y+54.,34.,15.],0xff777777);
  }
  let st=if bar>0.{"制作中".to_owned()}else{"制作".to_owned()};
  let sw=e.draw.text_width(&st);
  e.draw.text(&st,[x+86.+(34.-sw)/2.,y+57.],0xffffffff,true);
  crate::recipe_book::draw(h,e);
  crate::recipe_book::draw_preview(h,e);
 }
 fn screen_click(&self,h:&dyn ClientHost,e:&mut ScreenClickEvent<'_>)->Option<i32>{
  if let Some(id)=crate::recipe_book::click(h,e){return Some(id)}
  let [x,y]=e.at;
  // 结果槽为空且尚未开始制作时，点击右侧成品槽才开始计时。
  if e.data.first().copied().unwrap_or(0)==0 && !e.right
   && (((124. ..142.).contains(&x) && (35. ..53.).contains(&y))
    || ((86. ..120.).contains(&x) && (54. ..69.).contains(&y))){return Some(START)}
  None
 }
 fn block_entity_tick(&self,h:&mut dyn ServerHost,e:&mut BlockEntityTickEvent<'_>){
  *e.reply=BlockEntityTickReply::Unchanged;
  if e.entity.items.len()!=10{return}
  let mut items=e.entity.items.clone();
  let mut n=e.entity.nbt.clone();
  let mut used=0;
  let mut run_sig=number(&n,"mite_run_sig");
  let mut done=number(&n,"mite_done")!=0;
  let mut bar=0;
  if done&&items[PRODUCT].is_some(){
   // 成品已做好，等玩家取走；此时不再计时，也不覆盖成品。
   run_sig=0;bar=36;
   n.remove(&"mite_run_sig".into());n.remove(&"mite_elapsed".into());n.remove(&"mite_sig".into());n.remove(&"mite_auto_owner".into());
  }else if done{
   done=false;run_sig=0;
   n.remove(&"mite_done".into());n.remove(&"mite_run_sig".into());n.remove(&"mite_elapsed".into());n.remove(&"mite_sig".into());n.remove(&OVER.into());
  }else if let Some((r,sig))=resolve_recipe(h,e.entity.id(),&items[..9]){
   // 材料满足配方时立即把成品放进结果槽作为预览，玩家点击预览才开始计时。
   // 产物数量超过单格叠加上限时只预览第一叠，其余数量记入 OVER，完成后补发。
   let mut parts=output_parts(h,&r.output);
   let first=parts.first().cloned().unwrap_or_else(||r.output.clone());
   let over=parts.drain(1..).map(|s|s.count()).sum::<u32>();
   let preview_ok=items[PRODUCT].as_ref().is_some_and(|p|p.item().id(h)==first.item().id(h)&&p.count()==first.count());
   if !preview_ok{items[PRODUCT]=Some(first.clone());}
   if over>0{n.insert(OVER.into(),Tag::Int(over as i32));}else{n.remove(&OVER.into());}
   if run_sig!=0 && run_sig==sig {
    let timing=bench(e.entity.id()).map_or(8,|b|b.3);
    let base=duration(&r.recipe.to_string(),&r.output.item().id(h));
    let limit=(base*8/timing).max(1);
    used=(number(&n,"mite_elapsed").clamp(0,i64::from(limit)) as i32).saturating_add(1);
    bar=used*36/limit;
    if used>=limit && let Some(plan)=craft_plan(h,&items[..9],&r){
     let owner=match n.get(&"mite_auto_owner".into()){Some(Tag::String(x))=>u128::from_str_radix(&x.to_string_lossy(),16).ok(),_=>None};
     let mut delivered=false;
     if let Some(p)=owner.and_then(|u|h.player(u)){
      // 配方书一键制作：成品（按满叠分批）和合成格剩余物（桶等返还物）直接还给玩家。
      give_output(h,p,&r.output);
      for slot in 0..9{
       if let Some(st)=plan[slot].clone(){
        if p.give_stack(h,st.clone()).is_ok(){items[slot]=None;}else{items[slot]=Some(st);}
       }else{items[slot]=None;}
      }
      items[PRODUCT]=None;
      done=false;used=0;run_sig=0;bar=0;delivered=true;
      n.remove(&"mite_run_sig".into());n.remove(&"mite_elapsed".into());
      n.remove(&"mite_sig".into());n.remove(&"mite_done".into());n.remove(&"mite_auto_owner".into());n.remove(&OVER.into());
     }
     if !delivered{
      items[..9].clone_from_slice(&plan);
      items[PRODUCT]=Some(first);
      done=true;used=0;run_sig=0;bar=36;
      n.remove(&"mite_run_sig".into());n.remove(&"mite_elapsed".into());n.remove(&"mite_sig".into());
      n.remove(&"mite_auto_owner".into());
      n.insert("mite_done".into(),Tag::Int(1));
      if over>0{n.insert(OVER.into(),Tag::Int(over as i32));}else{n.remove(&OVER.into());}
     }
    } else {
     n.insert("mite_elapsed".into(),Tag::Int(used));
    }
   } else {
    // 配方或材料变化：取消进行中的制作；点击成品槽（container_click）或界面上的
    // “制作”按钮后才开始计时。
    used=0;bar=0;run_sig=0;
    n.remove(&"mite_run_sig".into());n.remove(&"mite_elapsed".into());n.remove(&"mite_done".into());n.remove(&"mite_auto_owner".into());n.remove(&OVER.into());
    n.insert("mite_sig".into(),Tag::Long(sig));
   }
  } else {
   used=0;bar=0;run_sig=0;done=false;
   items[PRODUCT]=None;
   n.remove(&"mite_run_sig".into());n.remove(&"mite_elapsed".into());n.remove(&"mite_sig".into());n.remove(&"mite_done".into());n.remove(&"mite_auto_owner".into());n.remove(&OVER.into());
  }
  if run_sig==0{n.remove(&"mite_run_sig".into());}
  let data=vec![bar];
  if items!=e.entity.items || n!=e.entity.nbt||data!=e.entity.data{
   e.entity.items=items;e.entity.nbt=n;e.entity.data=data;*e.reply=BlockEntityTickReply::Changed;
  }
 }

}
