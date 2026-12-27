use mod_api::*;
const EM:&str="mite:emerald_enchanting_table";
const DI:&str="mite:diamond_enchanting_table";
const APPLE:&str="minecraft:golden_apple";
const BOOK:&str="minecraft:book";
const POTION:&str="minecraft:potion";
#[path="enchant_screen_layout.rs"]
mod layout;
use layout::{INPUT, INVENTORY, OPTIONS, PANEL, offer, row_at};
pub struct Custom{pub id:&'static str,pub max:u32,pub weight:u32,pub min:i32,pub step:i32,pub items:&'static [&'static str]}
include!("enchant_pool_data.rs");
const fn original(ids:&str)->bool{matches!(ids.as_bytes(),b"mite:emerald_enchanting_table"|b"mite:diamond_enchanting_table")}
pub fn register(r:&mut dyn Registrar){
 for id in [EM,DI] {
    let short=id.split_once(':').unwrap().1;
    let ty=r.block_entity_type(short).blocks(&[short]).build();
    r.block_entity_part(&ty,Table).expect("MITE enchantment table");
    let block=r.block_key(id);
    r.block_container(&block, ModContainer {slots:1,faces:std::array::from_fn(|_|Vec::new()),inputs:Vec::new(),outputs:Vec::new(),menu:Some(id.into()),facing:None});
    r.menu_part(id,TableMenu);
 }
}
pub fn open(h:&mut dyn ServerHost,e:&mut RightClickBlockEvent<'_>)->Flow{
 if e.click.hand!=Hand::Main{return Flow::Continue}
 let Some(p)=h.player(e.click.player) else{return Flow::Continue};
 let Some(l)=p.level(h)else{return Flow::Continue};
 if !l.block_state(h,e.click.pos).is_some_and(|s|original(&s.block().id(h)))||p.entity().is_shift_key_down(h)==Some(true){return Flow::Continue}
 let Some(be)=h.block_entity(l,e.click.pos)else{return Flow::Continue};
 if p.open_menu(h,be).ok()!=Some(true){return Flow::Continue}
 *e.cancellation_result=InteractionResult::Consume;Flow::Cancel
}
fn water(s:&ItemStack)->bool{
  let Some(p)=s.components().map(Compound::from)else{return true};
  match p.get(&"minecraft:potion_contents".into()){
    None=>true,
    Some(Tag::Compound(c))=>matches!(c.get(&"potion".into()),Some(Tag::String(x)) if x.to_string_lossy()=="minecraft:water")
        && !c.contains_key(&"custom_effects".into()),
    Some(Tag::String(x))=>x.to_string_lossy()=="minecraft:water",_=>false,
  }
}
fn enchants(s:&ItemStack)->bool{
 let Some(c)=s.components().map(Compound::from)else{return false};
 match c.get(&"minecraft:enchantments".into()) {Some(Tag::Compound(e))=>{
  match e.get(&"levels".into()){Some(Tag::Compound(inner))=>!inner.is_empty(),_=>!e.is_empty()}
 },_=>false}
}
fn enchantability(h:&dyn Host,s:&ItemStack)->i32{
 let item=s.item();
 let k=item.id(h);
 if k==BOOK{return 1}
 if k.starts_with("mite:vibranium_")&&h.item_default_component(item,"minecraft:enchantable").is_some(){return 120}
 if h.item_default_component(item,"minecraft:enchantable").is_none(){return 0}
 // MITE materials differ from contemporary Minecraft; use the definition
 // on our tier gear, stable category equivalents for inherited stock gear.
 let patch=s.components().map(Compound::from);
 if let Some(c)=patch.as_ref().and_then(|p|p.get(&"minecraft:enchantable".into())){
   let value=match c{Tag::Int(v)=>*v,Tag::Compound(d)=>match d.get(&"value".into()){Some(Tag::Int(v))=>*v,_=>0},_=>0};
   if value>0{return value.min(120)}
 }
 if k.contains("leather")||k.contains("flint"){10}
 else if k.contains("copper"){20} else if k.contains("silver"){40}
 else if k.contains("ancient_metal"){40} else if k.contains("mithril"){60}
 else if k.contains("adamantium")||k.contains("netherite"){80}
 else if k.contains("golden"){40} else if k.contains("iron")||k.contains("chainmail"){30}
 else if k.contains("diamond"){50} else {15}
}
fn shelves(h:&dyn Host,l:LevelRef,p:[i32;3])->u32{
 let get=|x:i32,y:i32,z:i32|l.block_state(h,[p[0]+x,p[1]+y,p[2]+z]).map(|s|s.block().id(h));
 let open=|x,y,z|get(x,y,z).is_some_and(|k|matches!(k.as_str(),"minecraft:air"|"minecraft:cave_air"|"minecraft:void_air"));
 let mut count=0;
 for y in 0..=3{
    if y==3&&!open(0,1,0){break}
    for (x,z) in [(1i32,0i32),(-1,0),(0,1),(0,-1)]{
      if !open(x,y,z){continue}
      if get(2*x,y,2*z).as_deref()==Some("minecraft:bookshelf"){count+=1;}
    }
    for (x,z) in [(1i32,1i32),(1,-1),(-1,1),(-1,-1)]{
      if !open(x,y,z)||(!open(x,y,0)&&!open(0,y,z)){continue}
      for (a,b) in [(2*x,z),(x,2*z)]{
        if get(a,y,b).as_deref()==Some("minecraft:bookshelf"){count+=1;}
      }
    }
 }
 count
}
fn adjusted(power:i32,e:i32)->i32{
 if power<=e {return power}
 let half=(power.min(e*2)-e).max(0);
 let quarter=(power.min(e*3)-e*2).max(0);
 (4*e+2*half+quarter+2)/4
}
fn mix(mut n:u64)->u64{
 n=(n^(n>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
 n=(n^(n>>27)).wrapping_mul(0x94d049bb133111eb);
 n^(n>>31)
}
fn draw(n:&mut u64,within:u32)->u32{*n=mix(n.wrapping_add(0x9e3779b97f4a7c15));(*n>>32) as u32%within.max(1)}
fn points(h:&dyn Host,s:&ItemStack,emerald:bool,count:u32,n:u64,row:usize)->i32{
 let k=s.item().id(h);
 if k==APPLE||k==POTION&&water(s){return 200}
 if enchants(s){return 0}
 let e=enchantability(h,s);
 if e==0{return 0}
 // 降低附魔难度：15 个书架就达到 B0.3.13 原本的上限（普通 24、振金 48 个有效书架），
 // 不再要求摆满原版上限的 24/48 个书架；绿宝石台与钻石台共用这条书架折算。
 let cap=if k.starts_with("mite:vibranium_"){48u64}else{24u64};
 let count=(count as u64).min(cap);
 let effective=(count*cap/15).min(cap);
 let power=adjusted((1+effective as i32)*if emerald{2}else{4},e);
 let f=(1+row) as f32/3.+if row<2{(mix(n^row as u64)%1001) as f32/5000.-0.1}else{0.};
 ((power as f32*f).round() as i32).max(1)*100
}
type Offer=(&'static str,u32,u32,i32,i32);
fn stock(k:&str,book:bool,vib:bool)->Vec<Offer>{
 let melee=k.ends_with("_sword")||k.ends_with("_axe")||k.ends_with("_dagger")||k.ends_with("_war_hammer");
 let tool=["_axe","_pickaxe","_shovel","_hoe","_mattock","_war_hammer","shears"].iter().any(|e|k.ends_with(e));
 let armor=["_helmet","_chestplate","_leggings","_boots"].iter().any(|e|k.ends_with(e))||k=="minecraft:turtle_helmet";
 let bow=k.ends_with(":bow")||k.ends_with("_bow");
 let mut a=Vec::new();
 let mut add=|fits,id,max,w,min,step|if book||fits{a.push((id,max,w,min,step));};
 add(!armor,"minecraft:unbreaking",3,5,5,8);
 add(melee&&!vib,"minecraft:sharpness",5,10,1,11);
 add(melee&&!vib,"minecraft:smite",5,5,5,8);
 add(melee&&!vib,"minecraft:bane_of_arthropods",5,5,5,8);
 add(melee,"minecraft:knockback",2,5,5,15);
 add(melee,"minecraft:fire_aspect",2,2,10,20);
 add(melee&&!vib,"minecraft:looting",3,2,15,9);
 add(tool,"minecraft:efficiency",5,10,1,10);
 add(tool,"minecraft:silk_touch",1,1,15,0);
 add(tool&&!vib,"minecraft:fortune",3,2,15,9);
 add(armor&&!vib,"minecraft:protection",4,10,1,11);
 add(armor&&!vib,"minecraft:fire_protection",4,5,10,8);
 add(!vib&&crate::armor_rules::solid(k)&&crate::armor_rules::trunk(k),"minecraft:blast_protection",4,2,5,8);
 add(!vib&&crate::armor_rules::solid(k)&&crate::armor_rules::trunk(k),"minecraft:projectile_protection",4,5,3,6);
 add(armor&&k.ends_with("_chestplate")&&!vib,"minecraft:thorns",3,1,10,20);
 add(armor&&k.ends_with("_boots")&&!vib,"minecraft:feather_falling",4,5,5,6);
 add(k.ends_with("_helmet"),"minecraft:respiration",3,2,10,10);
 add(k.ends_with("_helmet"),"minecraft:aqua_affinity",1,2,1,0);
 add(bow,"minecraft:power",5,10,1,10);
 add(bow,"minecraft:punch",2,2,12,20);
 add(bow,"minecraft:flame",1,2,20,0);
 add(bow,"minecraft:infinity",1,1,20,0);
 add(k=="minecraft:fishing_rod","minecraft:luck_of_the_sea",3,2,15,9);
 a
}
pub(crate) fn roll(h:&dyn Host,k:&str,power:i32,mut seed:u64)->Vec<(&'static str,u32)>{
 let book=k==BOOK;
 let vib=k.starts_with("mite:vibranium_");
 let mut options=stock(k,book,vib);
 for c in CUSTOM {
   if c.items.contains(&k)||book&&!c.id.starts_with("mite:vibranium_"){
     options.push((c.id,c.max,c.weight,c.min,c.step));
   }
 }
 let mut budget=(power*(75+draw(&mut seed,51) as i32)/100).max(1);
 let mut result:Vec<(&'static str,u32)>=Vec::new();
 for _ in 0..if book{1}else if vib{4}else{3}{
   let candidates:Vec<_>=options.iter().copied().filter(|&(id,_,_,min,_)|budget>=min&&result.iter().all(|&(a,_)|{
      if a==id{return false}
      if a=="minecraft:silk_touch"&&id=="mite:vibranium_fortune"||id=="minecraft:silk_touch"&&a=="mite:vibranium_fortune"{return false}
      if crate::armor_rules::protected(a)&&crate::armor_rules::protected(id){return false}
      if (a=="minecraft:unbreaking"&&id=="mite:armor_unbreaking")||
         (id=="minecraft:unbreaking"&&a=="mite:armor_unbreaking"){return false}
      h.enchantments_compatible(a,id)
   })).collect();
   if candidates.is_empty(){break}
   let mut ticket=draw(&mut seed,candidates.iter().map(|r|r.2).sum());
   let (id,max,_,min,step)=candidates.into_iter().find(|r|{
      if ticket<r.2{true}else{ticket-=r.2;false}
   }).unwrap();
   let top=if step==0{max}else{((budget-min)/step+1) as u32}.min(max).max(1);
   let n=if result.len()<2&&draw(&mut seed,2)==0{1+draw(&mut seed,top)}else{top};
   result.push((id,n));
   budget-=min+(n as i32-1)*step+5;
   if budget<5{break}
 }
 result
}
fn xp_requirement(l:i64)->i64{if l>=30{9*l-158}else if l>=15{5*l-38}else{2*l+7}}
fn xp_before(l:i64)->i64{
 if l<=16{l*l+6*l}else if l<=31{(5*l*l-81*l+720)/2}else{(9*l*l-325*l+4440)/2}
}
pub(crate) fn spend(h:&mut dyn ServerHost,p:PlayerRef,cost:i32)->bool{
 let Some(x)=p.experience(h)else{return false};
 if x.level<0||x.level>1_000_000||!x.progress.is_finite(){return false}
 let n=i64::from(x.level);
 let partial=((x.progress.clamp(0.,1.)*xp_requirement(n) as f32).round() as i64).clamp(0,xp_requirement(n)-1);
 let left=xp_before(n)+partial-i64::from(cost);
 if left<0{return false}
 let(mut lo,mut hi)=(0,n+1);
 while lo+1<hi{let m=(lo+hi)/2;if xp_before(m)<=left{lo=m}else{hi=m}}
 p.set_experience_levels(h,lo as i32)&&p.set_experience_points(h,(left-xp_before(lo)) as i32)
}
/// 按贝爷附魔池给生物装备随机附魔；已附魔的装备保持原样。
pub(crate) fn enchant_gear(h:&dyn Host,stack:ItemStack,power:i32,seed:u64)->ItemStack{
 if enchants(&stack){return stack}
 let id=stack.item().id(h);
 let values=roll(h,&id,power.max(1),seed);
 if values.is_empty(){return stack}
 let mut levels=Compound::new();
 for (k,n) in values{levels.insert(k.into(),Tag::Int(n as i32));}
 let mut patch=Compound::new();
 patch.insert("minecraft:enchantments".into(),Tag::Compound(levels));
 let mut out=stack.clone();
 if out.apply_components(&patch).is_ok(){out}else{stack}
}
/// 怪物装备随世界天数成长的附魔强度；至少 20 保证每件至少带一条附魔。
pub(crate) fn mob_power(day:i64)->i32{(20+day.max(0)/8).clamp(20,30) as i32}
fn converted(h:&dyn Host,s:&ItemStack,power:i32,seed:u64)->Option<ItemStack>{
 let id=s.item().id(h);
 if s.count()!=1{return None}
 if id==APPLE||id==POTION&&water(s){
   let k=h.item_key(&Identifier::parse(if id==APPLE{"minecraft:enchanted_golden_apple"}else{"minecraft:experience_bottle"}).ok()?)?;
   let mut out=ItemStack::new(k,1)?;
   for c in ["minecraft:custom_name","minecraft:lore"]{out.copy_component_from(s,c);}
   return Some(out)
 }
 let values=roll(h,&id,power,seed);
 if values.is_empty(){return None}
 let mut out=if id==BOOK {
   let mut b=ItemStack::new(h.item_key(&Identifier::parse("minecraft:enchanted_book").ok()?)?,1)?;
   for c in ["minecraft:custom_name","minecraft:lore"]{b.copy_component_from(s,c);}
   b
 }else{s.clone()};
 let mut levels=Compound::new();
 for (k,n) in values{
   levels.insert(k.into(),Tag::Int(n as i32));
   if id=="minecraft:fishing_rod" && k=="mite:fishing_fortune"{
      // NCLR's bobber reads the rod's stored vanilla Lure, not its effective list.
      levels.insert("minecraft:lure".into(),Tag::Int(n.div_ceil(2) as i32));
   }
 }
 let mut patch=Compound::new();
 patch.insert((if id==BOOK{"minecraft:stored_enchantments"}else{"minecraft:enchantments"}).into(),Tag::Compound(levels));
 out.apply_components(&patch).ok()?;Some(out)
}
// The tab lists real enchanted books, not new book item IDs or renamed props.
pub fn creative_books(h:&dyn Host,e:&mut BuildCreativeModeTabContentsEvent<'_>){
 if e.tab!="mite:enchantments" {return}
 let Some(key)=Identifier::parse("minecraft:enchanted_book").ok().and_then(|id|h.item_key(&id)) else{return};
 for enchantment in CUSTOM{
   let Some(mut book)=ItemStack::new(key,1) else{return};
   let mut levels=Compound::new();
   levels.insert(enchantment.id.into(),Tag::Int(enchantment.max as i32));
   let mut patch=Compound::new();
   patch.insert("minecraft:stored_enchantments".into(),Tag::Compound(levels));
   if book.apply_components(&patch).is_ok(){e.items.push(book);}
 }
}
fn seed_at(pos:[i32;3],data:&Compound)->u64{
 let n=match data.get(&"mite_enchant_roll".into()){Some(Tag::Long(n))=>*n as u64,_=>0};
 mix(n^(pos[0] as u64).wrapping_mul(0x9e3779b97f4a7c15)^(pos[1] as u64).rotate_left(16)^(pos[2] as u64).rotate_left(39))
}
fn costs(h:&dyn Host,pos:[i32;3],s:Option<&ItemStack>,id:&str,seed:u64)->Vec<i32>{
 let Some(s)=s else{return vec![0,0,0,0]};
 let power=h.level(&h.dimension().to_string()).map_or(0,|l|shelves(h,l,pos));
 let mut r:Vec<_>=(0..3).map(|i|points(h,s,id==EM,power,seed,i)).collect();
 r.push(power as i32);r
}
struct TableMenu;
#[mod_api::horizon_part]
impl MenuPart for TableMenu{
 fn menu_slot_rules(&self,h:&dyn Host,e:&mut MenuSlotRulesEvent<'_>){
  if e.slot==0&&matches!(e.container,MenuContainer::Main){
    let k=e.stack.item().id(h);e.max_stack=1;
    e.may_place=k==APPLE||k==POTION&&water(e.stack)||k=="minecraft:enchanted_golden_apple"||k=="minecraft:enchanted_book"||enchantability(h,e.stack)>0;
  }
 }
}
struct Table;
#[mod_api::horizon_part]
impl BlockPart for Table{}
#[mod_api::horizon_part]
impl BlockEntityPart for Table{
 fn block_entity_ticks(&self,_:&dyn Host,e:&mut BlockEntityTicksEvent<'_>){e.ticks=true;}
 fn block_entity_tick(&self,h:&mut dyn ServerHost,e:&mut BlockEntityTickEvent<'_>){
   let data=costs(h,e.pos,e.entity.items.first().and_then(Option::as_ref),e.entity.id(),seed_at(e.pos,&e.entity.nbt));
   *e.reply=if data!=e.entity.data {e.entity.data=data;BlockEntityTickReply::Changed}else{BlockEntityTickReply::Unchanged};
 }
 fn screen(&self,_:&dyn Host,_:&mut ScreenEvent<'_>)->Option<Screen>{
   Some(Screen{width:PANEL[0],height:PANEL[1],slots:vec![Some(ScreenSlot{position:INPUT,no_item_icon:None})],inventory_x:INVENTORY[0],inventory_y:INVENTORY[1],own_background:true,own_labels:true,..Default::default()})
 }
 fn screen_draw(&self,h:&dyn ClientHost,e:&mut ScreenDrawEvent<'_>){
   const PANEL_SPRITE:&str="gui/container/enchanting_table";
   let [x,y]=e.origin;
   if e.draw.sprite(PANEL_SPRITE,[0.,0.,PANEL[0],PANEL[1]],[x,y,PANEL[0],PANEL[1]],None){
     // Reuse the same panel's plain grey pixels rather than showing a lapis
     // input that doesn't exist in MITE. The actual item slot is untouched.
     e.draw.sprite(PANEL_SPRITE,[34.,64.,18.,18.],[x+34.,y+46.,18.,18.],None);
   }else{
     e.draw.fill([x,y,PANEL[0],PANEL[1]],0xffc6c6c6);
     e.draw.fill([x+2.,y+2.,172.,1.],0xffffffff);
     e.draw.fill([x+2.,y+163.,172.,1.],0xff555555);
     fallback_slot(e.draw,[x+INPUT[0],y+INPUT[1]]);
     for top in [84.,102.,120.,142.]{
       for i in 0..9{fallback_slot(e.draw,[x+8.+18.*i as f32,y+top]);}
     }
   }
   let title=if e.block==EM{"绿宝石附魔台"}else{"钻石附魔台"};
   e.draw.text(title,[x+8.,y+6.],0xff404040,false);
   e.draw.text("物品栏",[x+8.,y+72.],0xff404040,false);
   let count=e.data.get(3).copied().unwrap_or(0);
   if count>0{
     let shelves=format!("书架 {count}");
     let left=168.-e.draw.text_width(&shelves);
     e.draw.text(&shelves,[x+left,y+6.],0xff404040,false);
   }
   let open=e.data.iter().take(3).any(|&cost|cost>0);
   draw_book(e.draw,[x+14.,y+14.],open);
   e.draw.text("无需青金石",[x+8.,y+63.],0xff555555,false);
   let [mx,my]=h.cursor();
   let hover=row_at([mx-x,my-y]);
   for i in 0..OPTIONS.len(){
     let [bx,by,w,height]=offer(i);
     let cost=e.data.get(i).copied().unwrap_or(0);
     let bright=cost>0&&hover==Some(i);
     let sprite=if cost<=0{"enchantment_slot_disabled"}else if bright{"enchantment_slot_highlighted"}else{"enchantment_slot"};
     let rect=[x+bx,y+by,w,height];
     if !e.draw.sprite(&format!("gui/sprites/container/enchanting_table/{sprite}"),[0.,0.,w,height],rect,None){
       e.draw.fill(rect,if cost<=0{0xff73674d}else if bright{0xffa58a44}else{0xff846e35});
       e.draw.fill([x+bx,y+by,w,1.],0xffaba078);
       e.draw.fill([x+bx,y+by+height-1.,w,1.],0xff615437);
     }
     if cost<=0{continue}
     let badge=format!("gui/sprites/container/enchanting_table/level_{}",i+1);
     if !e.draw.sprite(&badge,[0.,0.,16.,16.],[x+bx+1.,y+by+1.,16.,16.],None){
       e.draw.text(&(i+1).to_string(),[x+bx+5.,y+by+5.],0xfff8da7d,true);
     }
     let ink=if bright{0xffffff80}else{0xffaaa267};
     let runes:[&[u8];3]=[b"bind earth",b"grow spirit",b"elder ward"];
     if !galactic(e.draw,[x+bx+20.,y+by+1.],runes[i],ink){
       e.draw.text(["初阶附魔","进阶附魔","高阶附魔"][i],[x+bx+20.,y+by+1.],ink,false);
     }
     let price=format!("{cost} 点经验");
     let left=bx+w-3.-e.draw.text_width(&price);
     e.draw.text(&price,[x+left,y+by+10.],0xff80ff20,true);
   }
 }
 fn screen_click(&self,_:&dyn ClientHost,e:&mut ScreenClickEvent<'_>)->Option<i32>{
   let row=row_at(e.at)?;
   (e.data.get(row).copied().unwrap_or(0)>0).then_some(OPTIONS[row])
 }
 fn menu_button(&self,h:&mut dyn ServerHost,e:&mut MenuButtonEvent<'_>){
   let Some(row)=OPTIONS.iter().position(|&b|b==e.context.id)else{return};
   let Some(p)=h.player(e.context.player)else{return};
   let mode=p.game_mode(h);
   if !matches!(mode,Some(GameMode::Survival|GameMode::Adventure|GameMode::Creative))||e.carried.is_some(){return}
   let Some(s)=e.entity.items.first().and_then(Option::as_ref)else{return};
   let seed=seed_at(e.context.pos,&e.entity.nbt);
   let cost=costs(h,e.context.pos,Some(s),e.entity.id(),seed)[row];
   let Some(out)=(cost>0).then(||converted(h,s,cost/100,mix(seed^p.uuid() as u64^row as u64))).flatten()else{return};
   if mode!=Some(GameMode::Creative)&&h.transaction(|h,_|if spend(h,p,cost){Ok(())}else{Err(())}).is_err(){
     let _=p.action_bar(h,Text::literal(format!("需要 {cost} 点经验")));return
   }
   e.entity.items[0]=Some(out);
   e.entity.nbt.insert("mite_enchant_roll".into(),Tag::Long(mix(seed^0x1247) as i64));
   e.entity.data=vec![0,0,0,0];
   let _=p.action_bar(h,Text::literal("附魔完成"));
 }
}


// Same standard Galactic glyph sheet as Minecraft's enchanting screen.
fn galactic(draw:&mut dyn DrawContext,at:[f32;2],name:&[u8],color:u32)->bool{
  let mut x=at[0];
  for &b in name{
    if b==b' '{x+=4.;continue}
    let glyph=[f32::from(b%16)*8.,f32::from(b/16)*8.,8.,8.];
    if !draw.sprite("font/ascii_sga",glyph,[x,at[1],8.,8.],Some(color)){return false}
    x+=7.;
  }
  true
}

fn fallback_slot(draw:&mut dyn DrawContext,at:[f32;2]){
 let [x,y]=at;
 draw.fill([x-1.,y-1.,18.,18.],0xff373737);
 draw.fill([x,y,17.,17.],0xffffffff);
 draw.fill([x,y,16.,16.],0xff8b8b8b);
}

fn draw_book(draw:&mut dyn DrawContext,origin:[f32;2],open:bool){
 // Native enchanting-book PictureInPicture is not a mod draw command.
 // Keep the vanilla 38x31 footprint, and draw a shaded book in perspective.
 let mut plane=|points:[[f32;2];4],color| draw.quad(points.map(|[x,y]|[x+origin[0],y+origin[1]]),color);
 if open{
   plane([[1.,21.],[37.,21.],[36.,26.],[18.,29.]],0x22000000);
   plane([[2.,8.],[19.,12.],[19.,28.],[2.,24.]],0xff6a2117);
   plane([[19.,12.],[36.,8.],[36.,24.],[19.,28.]],0xff6d261b);
   plane([[3.,5.],[18.,10.],[18.,26.],[3.,21.]],0xffad9867);
   plane([[20.,10.],[35.,5.],[35.,21.],[20.,26.]],0xff9f8355);
   plane([[4.,4.],[18.,9.],[18.,24.],[4.,19.]],0xfff3e5b7);
   plane([[20.,9.],[34.,4.],[34.,19.],[20.,24.]],0xffdec994);
   plane([[18.,9.],[20.,9.],[20.,26.],[18.,26.]],0xff987648);
   for i in 0..3{
     let y=9.+3.*i as f32;
     plane([[6.,y],[15.,y+3.],[15.,y+4.],[6.,y+1.]],0xffb0a078);
     plane([[23.,y+3.],[32.,y],[32.,y+1.],[23.,y+4.]],0xffae9866);
   }
 }else{
   plane([[6.,22.],[34.,19.],[34.,24.],[19.,29.]],0x22000000);
   plane([[5.,12.],[25.,6.],[34.,19.],[14.,26.]],0xff70261b);
   plane([[7.,10.],[25.,5.],[32.,18.],[14.,24.]],0xffdbc490);
   plane([[5.,8.],[25.,2.],[34.,15.],[14.,22.]],0xff8c3728);
   plane([[5.,8.],[14.,22.],[14.,26.],[5.,12.]],0xff55271a);
   plane([[14.,10.],[22.,7.],[26.,12.],[18.,15.]],0xffd3aa52);
   plane([[16.,10.],[22.,8.],[24.,11.],[18.,13.]],0xff9a5130);
 }
}
