use mod_api::*;
use std::{collections::BTreeMap,sync::{Arc,Mutex}};
const SHORT:&str="disassembly_table";
pub const ID:&str="mite:disassembly_table";
const N:usize=9;
const CLICK:i32=620;
const HELP:[&str;6]=["放入待拆物品","确认后扣经验","合成材料不明确","请凑齐一批产物","取出上次的材料","有特殊数据，不能拆"];
#[derive(Clone,PartialEq,Eq)]
struct Bill { batch:u32, materials:Vec<(String,u32)> }
type Index=BTreeMap<String,Option<Bill>>;
static RECIPES:Mutex<Option<Arc<Index>>>=Mutex::new(None);
pub fn reset(){if let Ok(mut p)=RECIPES.lock(){*p=None;}}
fn own(id:&str)->bool{
 id.len()<=80 && id.is_ascii()&&(id.starts_with("minecraft:")||id.starts_with("mite:"))
}
fn plain(s:&ItemStack)->bool{s.components().is_none_or(|p|Compound::from(p).is_empty())}
// The enchantment map can be transferred unchanged to a stored-enchantments
// book. Reject every other component override (including renamed, upgraded,
// filled and otherwise customized stacks) so dismantling never erases data.
fn preserved(s:&ItemStack)->Result<Option<Compound>,i32>{
   let Some(p)=s.components().map(Compound::from)else{return Ok(None)};
   if p.is_empty(){return Ok(None)}
   if p.len()!=1{return Err(5)}
   let Some(Tag::Compound(e))=p.get(&"minecraft:enchantments".into())else{return Err(5)};
   let e=match e.get(&"levels".into()){
      Some(Tag::Compound(inner)) if e.len()==1=>inner,
      Some(_)=>return Err(5),None=>e,
   };
   if !e.iter().all(|(k,v)|Identifier::parse(&k.to_string_lossy()).is_ok()&&matches!(v,Tag::Int(n) if *n>0&&*n<=255)){return Err(5)}
   if e.is_empty(){Ok(None)}else{Ok(Some(e.clone()))}
}
fn no_recovery(id:&str)->bool{
 // Quest rewards, debug/extra systems, and multi-path structures are not raw
 // materials. These identities must not be turned into recipes' ingredients.
 !own(id)||matches!(id,ID|"minecraft:air"|"minecraft:enchanted_golden_apple"|"minecraft:enchanted_book"|
         "minecraft:experience_bottle"|"minecraft:written_book"|"minecraft:barrier"|"minecraft:bedrock"|
         "minecraft:structure_block"|"minecraft:command_block"|"minecraft:spawner")||
    id.ends_with("shulker_box")||id.ends_with("bundle")||id.ends_with("bucket")||
    id.contains("spawn_egg")||id.contains("potion")
}
fn tool_bill(h:&dyn Host,name:&str)->Option<Bill>{
 let r=crate::workbench::tool_recipes_all().into_iter().find(|r|r.result==name)?;
 let mut values=BTreeMap::new();
 for cell in r.cells.iter().flatten(){
  let key=h.item_key(&Identifier::parse(cell).ok()?)?;
  if h.item_crafting_remainder(&ItemStack::of(key)).is_some(){return None}
  *values.entry(cell.clone()).or_insert(0u32)+=1;
 }
 if values.is_empty(){return None}
 Some(Bill{batch:1,materials:values.into_iter().collect()})
}
fn recipe_bill(h:&dyn Host,r:&Recipe,result:&ItemStack)->Option<Bill>{
 let id=result.item().id(h);
 if !own(&r.id)||no_recovery(&id)||r.rule.is_some()||!plain(result)||result.damage()!=0
  ||r.results.len()!=1||r.ingredients.is_empty()||r.ingredients.len()>N{return None}
 let ty=r.json.get("type").and_then(|ty|ty.as_str())?;
 if !matches!(ty,"minecraft:crafting_shaped"|"minecraft:crafting_shapeless"|"crafting_shaped"|"crafting_shapeless"){return None}
 let mut values=BTreeMap::new();
 for i in &r.ingredients{
    if i.custom.is_some()||i.children.is_some()||i.rule.is_some()||i.items.len()!=1||i.order.len()!=1{return None}
    let name=i.order.first()?;
    if !i.items.contains(name)||name==&id||no_recovery(name){return None}
    let key=h.item_key(&Identifier::parse(name).ok()?)?;
    if h.item_crafting_remainder(&ItemStack::of(key)).is_some(){return None}
    *values.entry(name.clone()).or_insert(0u32)+=1;
 }
 Some(Bill{batch:result.count(),materials:values.into_iter().collect()})
}
fn index(h:&dyn Host)->Option<Arc<Index>>{
 {
   if let Ok(held)=RECIPES.lock()&&let Some(y)=held.as_ref(){return Some(y.clone())}
 }
 // Query the authoritative live recipes once per data reload, not once per
 // click, and reject alternate routes with different material multisets.
 let rows=h.recipes_of_type("minecraft:crafting");
 if rows.is_empty(){return None}
 let mut out=Index::new();
 for r in rows.iter(){
   for stack in &r.results{
     let name=stack.item().id(h);
     if no_recovery(&name){continue}
     let bill=recipe_bill(h,r,stack);
     out.entry(name).and_modify(|old|{if old.as_ref()!=bill.as_ref(){*old=None;}}).or_insert(bill);
   }
 }
 let out=Arc::new(out);
 if let Ok(mut held)=RECIPES.lock(){*held=Some(out.clone());}
 Some(out)
}
struct Plan{bill:Bill,cost:i32,slots:Vec<Option<ItemStack>>}
fn plan(h:&dyn Host,s:&ItemStack)->Result<Plan,i32>{
 let ench=preserved(s)?;
 let name=s.item().id(h);
 let recipe=tool_bill(h,&name).or_else(||index(h).and_then(|map|map.get(&name).cloned().flatten())).ok_or(2)?;
 if s.count()<recipe.batch{return Err(3)}
 if ench.is_some()&&(recipe.batch!=1||s.count()!=1){return Err(5)}
 let wear=s.damage();
 let total=h.max_damage(s.item()).unwrap_or(0);
 if wear!=0 && (total<=wear || recipe.batch!=1){return Err(2)}
 let mut materials:Vec<_>=recipe.materials.into_iter().filter_map(|(id,n)|{
   let n=if wear==0 {n}else{(u64::from(n)*u64::from(total-wear)/u64::from(total)) as u32};
   (n>0).then_some((id,n))
 }).collect();
 if materials.is_empty(){return Err(2)}
 let mut slots=vec![None;N];
 let mut i=0;
 for (id,n) in &materials {
   let key=h.item_key(&Identifier::parse(id).map_err(|_|2)?).ok_or(2)?;
   let max=h.max_stack_size(key).filter(|x|*x>0).ok_or(2)?;
   let mut left=*n;
   while left>0 {
     if i>=N{return Err(2)}
     let count=left.min(max);
     slots[i]=ItemStack::new(key,count);i+=1;left-=count;
   }
 }
 let book_cost=if let Some(ench)=ench {
    if i>=N{return Err(2)}
    let id="minecraft:enchanted_book";
    let item=h.item_key(&Identifier::parse(id).map_err(|_|2)?).ok_or(2)?;
    let mut book=ItemStack::of(item);let mut patch=Compound::new();
    patch.insert("minecraft:stored_enchantments".into(),Tag::Compound(ench));
    book.apply_components(&patch).map_err(|_|2)?;
    slots[i]=Some(book);materials.push((id.into(),1));10
 }else{0};
 let cost=5+2*materials.iter().filter(|(id,_)|id!="minecraft:enchanted_book").map(|(_,n)|*n as i32).sum::<i32>()
    +book_cost+if name.starts_with("mite:vibranium_"){20}else{0};
 Ok(Plan{cost,slots,bill:Bill{batch:recipe.batch,materials}})
}
// Only small ASCII IDs and counts cross the menu data slots; all values fit
// signed i16, including when a guest reads the server's custom datapacks.
fn preview(p:&Plan)->Vec<i32>{
 let mut data=vec![1,p.cost,p.bill.batch as i32,p.bill.materials.len() as i32];
 for (id,n) in &p.bill.materials {
   data.push(*n as i32);data.push(id.len() as i32);
   data.extend(id.as_bytes().chunks(2).map(|c|i32::from(c[0])+128*i32::from(*c.get(1).unwrap_or(&0))));
 }
 // 菜单数据槽上限 256；超长列表按上限截断，界面解析到不完整条目时会停止绘制。
 data.truncate(256);
 data
}
fn preview_icon(data:&[i32],ix:&mut usize)->Option<(String,i32)>{
 let n=*data.get(*ix)?; let bytes=usize::try_from(*data.get(*ix+1)?).ok()?;
 if n<=0||n>9||bytes==0||bytes>80{return None}
 *ix+=2;
 let packed=data.get(*ix..*ix+bytes.div_ceil(2))?;
 *ix+=packed.len();
 let out=packed.iter().flat_map(|p|[(*p%128) as u8,(*p/128) as u8]).take(bytes).collect::<Vec<_>>();
 Some((String::from_utf8(out).ok()?,n))
}
fn status(h:&dyn Host,items:&[Option<ItemStack>])->Vec<i32>{
 if items.len()!=N+1{return vec![0]}
 if items[1..].iter().any(Option::is_some){return vec![4]}
 match items[0].as_ref().map(|s|plan(h,s)){
   None=>vec![0],Some(Ok(p))=>preview(&p),Some(Err(e))=>vec![e],
 }
}
pub fn register(r:&mut dyn Registrar){
 let ty=r.block_entity_type(SHORT).blocks(&[SHORT]).build();
 r.block_entity_part(&ty,Table).expect("MITE disassembly table");
 let key=r.block_key(ID);
 r.block_container(&key,ModContainer{slots:N+1,faces:std::array::from_fn(|_|Vec::new()),inputs:vec![0],outputs:(1..=N).collect(),menu:Some(ID.into()),facing:None});
 r.menu_part(ID,TableMenu);
}
pub fn on_container_close(h:&mut dyn ServerHost,e:&mut PlayerContainerCloseEvent<'_>){
 if e.menu!=ID{return}
 let Some(pos)=e.pos else{return};
 let Some(p)=h.player(e.player)else{return};
 let Some(l)=p.level(h)else{return};
 let Some(ent)=h.block_entity(l,pos)else{return};
 let Some(b)=mod_api::backend_of(h)else{return};
 let mut items=Vec::with_capacity(N+1);
 for slot in 0..(N+1) as u32{
  match b.block_entity_item_slot(ent,slot){Ok(s)=>items.push(s),Err(_)=>return}
 }
 if items.iter().all(Option::is_none){return}
 let ok=h.transaction(|h,_|{
  let tx=h.transaction_current().ok_or(())?;
  let bm=mod_api::backend_mut_of(h).ok_or(())?;
  for slot in 0..(N+1) as u32{
   bm.block_entity_set_item_slot(ent,&tx,slot,None).map_err(|_|())?;
  }
  let _=bm.block_entity_set_data_slots(ent,vec![0]);
  Ok::<(),()>(())
 }).is_ok();
 if !ok{return}
 for st in items.into_iter().flatten(){
  if p.give_stack(h,st.clone()).is_err(){let _=p.drop_stack(h,st,false);}
 }
}
pub fn open(h:&mut dyn ServerHost,e:&mut RightClickBlockEvent<'_>)->Flow{
 if e.click.hand!=Hand::Main{return Flow::Continue}
 let Some(p)=h.player(e.click.player)else{return Flow::Continue};
 if p.entity().is_shift_key_down(h)==Some(true){return Flow::Continue}
 let Some(l)=p.level(h)else{return Flow::Continue};
 if !l.block_state(h,e.click.pos).is_some_and(|s|s.block().id(h)==ID){return Flow::Continue}
 let Some(ent)=h.block_entity(l,e.click.pos)else{return Flow::Continue};
 if p.open_menu(h,ent).ok()!=Some(true){return Flow::Continue}
 *e.cancellation_result=InteractionResult::Consume;Flow::Cancel
}
struct TableMenu;
#[mod_api::horizon_part]
impl MenuPart for TableMenu{
 fn menu_slot_rules(&self,_:&dyn Host,e:&mut MenuSlotRulesEvent<'_>){
  if e.container==MenuContainer::Main&&(1..=N).contains(&e.slot){e.may_place=false;}
 }
}
struct Table;
#[mod_api::horizon_part]
impl BlockPart for Table{}
fn xy(i:usize)->[f32;2]{[116.+18.*(i%3) as f32,17.+18.*(i/3) as f32]}
#[mod_api::horizon_part]
impl BlockEntityPart for Table{
 fn block_entity_ticks(&self,_:&dyn Host,e:&mut BlockEntityTicksEvent<'_>){e.ticks=true;}
 fn screen(&self,_:&dyn Host,_:&mut ScreenEvent<'_>)->Option<Screen>{
  let slots=[Some(ScreenSlot{position:[14.,35.],no_item_icon:None})].into_iter().chain((0..N).map(|i|Some(ScreenSlot{position:xy(i),no_item_icon:None}))).collect();
  // 使用引擎原版容器面板与槽框，不再自绘平灰色块。
  Some(Screen{width:176.,height:166.,slots,inventory_x:8.,inventory_y:84.,own_background:false,own_labels:true,..Default::default()})
 }
 fn screen_draw(&self,h:&dyn ClientHost,e:&mut ScreenDrawEvent<'_>){
  let [x,y]=e.origin;let i=e.data.first().copied().unwrap_or(0).clamp(0,5) as usize;
  e.draw.text("贝爷拆解台",[x+8.,y+6.],0xff404040,false);
  e.draw.text(HELP[i],[x+7.,y+60.],0xff404040,false);
  e.draw.text("物品栏",[x+8.,y+73.],0xff404040,false);
  // 原版 widget 按钮：可拆时正常态，不可拆时禁用态。
  let charge=if i==1{format!("拆解 · {} XP",e.data.get(1).copied().unwrap_or(0))}else{"拆解".into()};
  let btn="gui/sprites/widget/button";
  let disabled="gui/sprites/widget/button_disabled";
  let spr=if i==1{btn}else{disabled};
  if !e.draw.sprite(spr,[0.,0.,67.,20.],[x+40.,y+34.,67.,20.],None){
    e.draw.fill([x+40.,y+34.,67.,20.],if i==1{0xff6f6f6f}else{0xff3c3c3c});
  }
  let tw=e.draw.text_width(&charge);
  e.draw.text(&charge,[x+40.+(67.-tw)/2.,y+40.],if i==1{0xffffffff}else{0xffa0a0a0},true);
  if i==1 {
    let mut ix=4;
    for s in 0..e.data.get(3).copied().unwrap_or(0).clamp(0,N as i32) as usize{
      let Some((id,n))=preview_icon(e.data,&mut ix)else{break};
      let Some(item)=Identifier::parse(&id).ok().and_then(|k|h.item_key(&k))else{continue};
      let [a,b]=xy(s);
      e.draw.item(item,[x+a,y+b],16.);
      if n>1{e.draw.text(&n.to_string(),[x+a+9.,y+b+7.],0xffffffff,true);}
    }
    if let Some(n)=e.data.get(2).filter(|n|**n>1){e.draw.text(&format!("每批 {n} 件"),[x+42.,y+21.],0xff404040,false);}
  }
 }
 fn screen_click(&self,_:&dyn ClientHost,e:&mut ScreenClickEvent<'_>)->Option<i32>{
   let [x,y]=e.at;((40. ..107.).contains(&x)&&(34. ..55.).contains(&y)).then_some(CLICK)
 }
 fn block_entity_tick(&self,h:&mut dyn ServerHost,e:&mut BlockEntityTickEvent<'_>){
  let s=status(h,&e.entity.items);
  *e.reply=if s!=e.entity.data{e.entity.data=s;BlockEntityTickReply::Changed}else{BlockEntityTickReply::Unchanged};
 }
 fn menu_button(&self,h:&mut dyn ServerHost,e:&mut MenuButtonEvent<'_>){
   if e.context.id!=CLICK||e.carried.is_some()||e.entity.items.len()!=N+1{return}
   let Some(p)=h.player(e.context.player)else{return};
   if !matches!(p.game_mode(h),Some(GameMode::Adventure|GameMode::Survival|GameMode::Creative)){return}
   if e.entity.items[1..].iter().any(Option::is_some){let _=p.action_bar(h,Text::literal(HELP[4]));return}
   let Some(s)=e.entity.items[0].as_ref()else{return};
   let result=match plan(h,s){Ok(r)=>r,Err(k)=>{let _=p.action_bar(h,Text::literal(HELP[k as usize]));return}};
   // 始终按当前槽位里的物品重新报价并结算，不依赖客户端数据槽是否已同步。
   let left=s.clone().shrink(result.bill.batch);
   if h.transaction(|h,_|{
      if crate::enchant_table::spend(h,p,result.cost){Ok(())}else{Err(())}
   }).is_err(){
      let _=p.action_bar(h,Text::literal(format!("需要 {} 点经验",result.cost)));return
   }
   e.entity.items[0]=left;
   e.entity.items[1..].clone_from_slice(&result.slots);
   e.entity.data=vec![4];
   let _=p.action_bar(h,Text::literal(format!("拆解完成 · 消耗 {} 点经验",result.cost)));
 }
}
