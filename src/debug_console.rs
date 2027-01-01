use mod_api::*;
use std::sync::atomic::{AtomicUsize,Ordering::Relaxed};
use crate::{moon_calendar::{self as cal,Moon},portals,nutrition};
const SHORT:&str="debug_console";
pub const ID:&str="mite:debug_console";
const W:f32=440.;const H:f32=196.;
const TABS:[&str;5]=["传送","时间事件","等级状态","物品机制","测试怪物"];
const PAGES:[&[&str];5]=[
 &["主世界","下界","地下世界","末地","回到复活点","地底传送:开","地底传送:关","地底5秒随机传送","定位地下试炼密室","定位地下远古城市","地底-32层","地底64层"],
 &["白天","夜晚","正午","下一天","血月之夜","蓝月之夜","丰收月之夜","月晕之夜","晴天","下雨","雷暴","查询日期月相"],
 &["等级 +1","等级 -1","等级 +5","等级 -5","等级 +10","等级 -10","等级设为 0","等级设为 35","等级设为 85","回满血","回满饱食","营养 100/100","营养 50/50","营养 10/10","营养 0/0"],
 &["黑曜石×64","打火石","模组铁镐+秘银镐","模组铁剑+铁套","六种水果各16","可食小麦种子×32","肉串与沙拉各16","生存模式","创造模式","清空药水效果","附魔金苹果×8","振金剑+振金镐"],
 &["土元素","黑曜石土元素","火元素","僵尸领主","骷髅领主","远古骷髅领主","黑寡妇蜘蛛","地狱犬","吸血鬼蝙蝠","游荡女巫","长眠守卫","亡魂","远古龙","僵尸+骷髅","清理身边实体"],
];
const PREF:&str="mite_underworld_teleport_enabled";
const EXP:&str="mite_underworld_exposure_s";
const RETRY:&str="mite_underworld_retry_s";
const DURATION:i32=1800;
static PAGE:AtomicUsize=AtomicUsize::new(0);
fn tab_rect(i:usize)->[f32;4]{[12.+84.*i as f32,18.,80.,20.]}
fn btn_rect(i:usize)->[f32;4]{[16.+138.*(i%3) as f32,44.+25.*(i/3) as f32,132.,20.]}
fn hit(r:[f32;4],at:[f32;2])->bool{at[0]>=r[0]&&at[0]<=r[0]+r[2]&&at[1]>=r[1]&&at[1]<=r[1]+r[3]}

pub fn register(r:&mut dyn Registrar){
 let ty=r.block_entity_type(SHORT).blocks(&[SHORT]).build();
 r.block_entity_part(&ty,Console).expect("MITE debug console");
 let key=r.block_key(ID);
 r.block_container(&key,ModContainer{slots:1,faces:std::array::from_fn(|_|Vec::new()),inputs:vec![],outputs:vec![],menu:Some(ID.into()),facing:None});
 r.menu_part(ID,ConsoleMenu);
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
struct ConsoleMenu;
#[mod_api::horizon_part]
impl MenuPart for ConsoleMenu{}
struct Console;
#[mod_api::horizon_part]
impl BlockPart for Console{}
#[mod_api::horizon_part]
impl BlockEntityPart for Console{
 fn block_entity_ticks(&self,_:&dyn Host,e:&mut BlockEntityTicksEvent<'_>){e.ticks=true;}
 fn screen(&self,_:&dyn Host,_:&mut ScreenEvent<'_>)->Option<Screen>{
  PAGE.store(0,Relaxed);
  Some(Screen{width:W,height:H,slots:vec![None],inventory_x:-2000.,inventory_y:-2000.,own_background:true,own_labels:true,..Default::default()})
 }
 fn screen_draw(&self,_:&dyn ClientHost,e:&mut ScreenDrawEvent<'_>){
  let [ox,oy]=e.origin;
  e.draw.fill([ox,oy,W,H],0xff20242b);
  e.draw.text("贝爷生存调试台",[ox+14.,oy+3.],0xffffe6a8,false);
  let page=PAGE.load(Relaxed).min(TABS.len()-1);
  for (i,label) in TABS.iter().enumerate(){
   let [x,y,w,h]=tab_rect(i);
   let _=e.draw.widget_button([ox+x,oy+y,w,h],&Text::literal(*label),true,i==page);
  }
  for (i,label) in PAGES[page].iter().enumerate(){
   let [x,y,w,h]=btn_rect(i);
   let _=e.draw.widget_button([ox+x,oy+y,w,h],&Text::literal(*label),true,false);
  }
  e.draw.text("点击按钮立即执行 · 仅用于测试",[ox+16.,oy+176.],0xffb8c2cc,false);
 }
 fn screen_click(&self,_:&dyn ClientHost,e:&mut ScreenClickEvent<'_>)->Option<i32>{
  let at=e.at;
  for i in 0..TABS.len(){if hit(tab_rect(i),at){PAGE.store(i,Relaxed);return Some(9000+i as i32);}}
  let page=PAGE.load(Relaxed).min(TABS.len()-1);
  for i in 0..PAGES[page].len(){
   if hit(btn_rect(i),at){return Some(((page+1)*100+i) as i32)}
  }
  None
 }
 fn menu_button(&self,h:&mut dyn ServerHost,e:&mut MenuButtonEvent<'_>){
  let id=e.context.id;
  if id>=9000||id<=0{return}
  let Some(p)=h.player(e.context.player)else{return};
  let page=(id/100-1) as usize;let idx=(id%100) as usize;
  if page>=PAGES.len()||idx>=PAGES[page].len(){return}
  let label=PAGES[page][idx];
  act(h,p,page,idx,label);
 }
}
fn say(h:&mut dyn ServerHost,p:PlayerRef,msg:impl Into<String>){let _=p.action_bar(h,Text::literal(format!("[调试] {}",msg.into())));}
fn cmd(h:&mut dyn ServerHost,p:PlayerRef,line:&str)->bool{p.entity().run_command(h,line,PermissionLevel::Owners)}
fn teleport_dim(h:&mut dyn ServerHost,p:PlayerRef,dim:&str,y:i32){
 let Some([x,_,z])=p.entity().block_position(h)else{say(h,p,"读不到当前位置");return};
 if p.entity().teleport_to_level(h,dim,[x as f64+0.5,y as f64,z as f64+0.5],None){
  say(h,p,format!("传送到 {dim} ({x}, {y}, {z})"));return;
 }
 let line=format!("execute in {dim} run tp @s {x} {y} {z}");
 if cmd(h,p,&line){say(h,p,format!("传送到 {dim} ({x}, {y}, {z})"));}
 else{say(h,p,format!("传送失败：{dim} ({x}, {y}, {z})"));}
}
fn set_teleport(h:&mut dyn ServerHost,p:PlayerRef,enabled:bool,arm_left:Option<i32>){
 let Some(mut d)=p.persistent_data(h)else{return};
 d.insert(PREF.into(),Tag::Byte(i8::from(enabled)));
 if enabled{
  if let Some(left)=arm_left{let v=(DURATION-left).clamp(0,DURATION);d.insert(EXP.into(),Tag::Int(v));}
  d.insert(RETRY.into(),Tag::Int(0));
 }else{
  d.remove(&EXP.into());d.remove(&RETRY.into());
 }
 let ok=p.set_persistent_data(h,d).is_ok();
 if ok{
  if let Some(left)=arm_left{say(h,p,format!("地底随机传送将在约 {left} 秒后触发"));}
  else{say(h,p,if enabled{"地底随机传送已开启"}else{"地底随机传送已关闭"});}
 }
}
fn set_hour(h:&mut dyn ServerHost,p:PlayerRef,hour:i64){
 let Some(l)=h.level("minecraft:overworld")else{say(h,p,"读不到主世界");return};
 let Some(t)=l.day_time(h)else{say(h,p,"读不到时间");return};
 let day=t.div_euclid(cal::DAY);
 let mut target=day*cal::DAY+hour.clamp(0,cal::DAY-1);
 if target<=t{target+=cal::DAY;}
 let delta=target-t;
 if cmd(h,p,&format!("time add {delta}")){say(h,p,format!("时间已设为 {hour} tick"));}
}
fn jump_moon(h:&mut dyn ServerHost,p:PlayerRef,want:Moon,hour:i64){
 let Some(l)=h.level("minecraft:overworld")else{say(h,p,"读不到主世界");return};
 let Some(t)=l.day_time(h)else{say(h,p,"读不到时间");return};
 let (day,_)=cal::date(t);
 let mut found=None;
 for d in day..=day+600{
  if cal::moon(d)==want{
   let target=(d-1)*cal::DAY+hour;
   if target>t{found=Some(target);break}
  }
 }
 match found{
  Some(target)=>{
   if cmd(h,p,&format!("time add {}",target-t)){say(h,p,format!("已跳到{}（第 {} 天）",want.label(),cal::date(target).0));}
   else{say(h,p,"时间跳动命令执行失败");}
  }
  None=>say(h,p,format!("{}只在固定日期出现，当前已超过或无法到达",want.label())),
 }
}
fn set_level(h:&mut dyn ServerHost,p:PlayerRef,lv:i32){
 let lv=lv.clamp(0,1000);
 let ok=p.set_experience_levels(h,lv)&&p.set_experience_points(h,0);
 if ok{say(h,p,format!("等级已设为 {lv}"));}else{say(h,p,"设置等级失败");}
}
fn heal(h:&mut dyn ServerHost,p:PlayerRef){
 let Some(l)=h.living(p.entity())else{return};
 let max=l.max_health(h).unwrap_or(20.);
 if l.set_health(h,max){say(h,p,format!("生命已回满（{max}）"));}
}
fn fill_food(h:&mut dyn ServerHost,p:PlayerRef){
 let cap=if matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){
  crate::world_rules::cap(h,p).unwrap_or(6)
 }else{20};
 let ok=p.set_food_level(h,cap)&&p.set_saturation(h,cap as f32);
 if ok{say(h,p,format!("饱食度与饱和度已回满（{cap} 点）"));}else{say(h,p,"设置饱食度失败");}
}
fn give(h:&mut dyn ServerHost,p:PlayerRef,id:&str,n:u32){
 let key=Identifier::parse(id).ok().and_then(|i|h.item_key(&i));
 let mut left=n;
 if let Some(key)=key{
  while left>0{
   let count=left.min(h.max_stack_size(key).unwrap_or(1).max(1));
   let Some(stack)=ItemStack::new(key,count)else{break};
   if p.give_stack(h,stack).is_err(){break;}
   left-=count;
  }
 }
 if left==n && !cmd(h,p,&format!("give @s {id} {n}")){say(h,p,format!("发放失败：{id}"));return;}
 if left>0 && left<n{let _=cmd(h,p,&format!("give @s {id} {left}"));}
 say(h,p,format!("已发放 {id} ×{n}"));
}
fn summon(h:&mut dyn ServerHost,p:PlayerRef,id:&str,dx:f64,dy:f64,dz:f64){
 let mut ok=false;
 if let Some([x,y,z])=p.entity().position(h){
  ok=h.summon(&h.dimension().to_string(),id,[x+dx,y+dy,z+dz],Compound::new()).is_some();
 }
 if !ok{ok=cmd(h,p,&format!("summon {id} ~{dx} ~{dy} ~{dz}"));}
 say(h,p,if ok{format!("已召唤 {id}")}else{format!("召唤失败：{id}")});
}
fn act(h:&mut dyn ServerHost,p:PlayerRef,page:usize,idx:usize,label:&str){
 match (page,idx){
  // 传送
  (0,0)=>teleport_dim(h,p,"minecraft:overworld",100),
  (0,1)=>teleport_dim(h,p,"minecraft:the_nether",64),
  (0,2)=>teleport_dim(h,p,"mite:underworld",64),
  (0,3)=>teleport_dim(h,p,"minecraft:the_end",80),
  (0,4)=>{if portals::home_teleport(h,p){say(h,p,"已回到复活点");}else{say(h,p,"回城失败：读不到复活点");}},
  (0,5)=>set_teleport(h,p,true,None),
  (0,6)=>set_teleport(h,p,false,None),
  (0,7)=>{set_teleport(h,p,true,Some(5));teleport_dim(h,p,"mite:underworld",64);},
  (0,8)=>{let _=cmd(h,p,"execute in mite:underworld run locate structure mite:underworld_trial_chambers");say(h,p,"已请求定位，位置见聊天栏");},
  (0,9)=>{let _=cmd(h,p,"execute in mite:underworld run locate structure mite:underworld_ancient_city");say(h,p,"已请求定位，位置见聊天栏");},
  (0,10)=>teleport_dim(h,p,"mite:underworld",-32),
  (0,11)=>teleport_dim(h,p,"mite:underworld",64),
  // 时间事件
  (1,0)=>set_hour(h,p,1000),
  (1,1)=>set_hour(h,p,14000),
  (1,2)=>set_hour(h,p,6000),
  (1,3)=>{if cmd(h,p,"time add 24000"){say(h,p,"已跳过一天");}},
  (1,4)=>jump_moon(h,p,Moon::Blood,14000),
  (1,5)=>jump_moon(h,p,Moon::Blue,14000),
  (1,6)=>jump_moon(h,p,Moon::Harvest,14000),
  (1,7)=>jump_moon(h,p,Moon::Dog,14000),
  (1,8)=>{if cmd(h,p,"weather clear"){say(h,p,"天气：晴");}},
  (1,9)=>{if cmd(h,p,"weather rain"){say(h,p,"天气：雨");}},
  (1,10)=>{if cmd(h,p,"weather thunder"){say(h,p,"天气：雷暴");}},
  (1,11)=>{let _=cmd(h,p,"miteevent");},
  // 等级状态
  (2,0)=>{let lv=p.experience(h).map_or(0,|x|x.level);set_level(h,p,lv+1);},
  (2,1)=>{let lv=p.experience(h).map_or(0,|x|x.level);set_level(h,p,(lv-1).max(0));},
  (2,2)=>{let lv=p.experience(h).map_or(0,|x|x.level);set_level(h,p,lv+5);},
  (2,3)=>{let lv=p.experience(h).map_or(0,|x|x.level);set_level(h,p,(lv-5).max(0));},
  (2,4)=>{let lv=p.experience(h).map_or(0,|x|x.level);set_level(h,p,lv+10);},
  (2,5)=>{let lv=p.experience(h).map_or(0,|x|x.level);set_level(h,p,(lv-10).max(0));},
  (2,6)=>set_level(h,p,0),
  (2,7)=>set_level(h,p,35),
  (2,8)=>set_level(h,p,85),
  (2,9)=>heal(h,p),
  (2,10)=>fill_food(h,p),
  (2,11)=>nutrition::debug_set(h,p,100,100),
  (2,12)=>nutrition::debug_set(h,p,50,50),
  (2,13)=>nutrition::debug_set(h,p,10,10),
  (2,14)=>nutrition::debug_set(h,p,0,0),
  // 物品机制
  (3,0)=>give(h,p,"minecraft:obsidian",64),
  (3,1)=>give(h,p,"minecraft:flint_and_steel",1),
  (3,2)=>{give(h,p,"mite:iron_pickaxe",1);give(h,p,"mite:mithril_pickaxe",1);},
  (3,3)=>{give(h,p,"mite:iron_sword",1);for k in ["iron_helmet","iron_chestplate","iron_leggings","iron_boots"]{give(h,p,&format!("mite:{k}"),1);}},
  (3,4)=>{for k in ["orange","pear","peach","cherry","plum","wild_grapes"]{give(h,p,&format!("mite:{k}"),16);}},
  (3,5)=>give(h,p,"mite:edible_wheat_seeds",32),
  (3,6)=>{give(h,p,"mite:meat_skewer",16);give(h,p,"mite:fruit_salad",16);},
  (3,7)=>{if p.set_game_mode(h,GameMode::Survival){say(h,p,"已切换到生存模式");}},
  (3,8)=>{if p.set_game_mode(h,GameMode::Creative){say(h,p,"已切换到创造模式");}},
  (3,9)=>{if cmd(h,p,"effect clear @s"){say(h,p,"已清空药水效果");}},
  (3,10)=>give(h,p,"minecraft:enchanted_golden_apple",8),
  (3,11)=>{give(h,p,"mite:vibranium_sword",1);give(h,p,"mite:vibranium_pickaxe",1);},
  // 测试怪物
  (4,0)=>summon(h,p,"mite:earth_elemental",0.0,0.0,3.0),
  (4,1)=>summon(h,p,"mite:earth_elemental_obsidian",0.0,0.0,3.0),
  (4,2)=>summon(h,p,"mite:fire_elemental",0.0,0.0,3.0),
  (4,3)=>summon(h,p,"mite:zombie_lord",0.0,0.0,3.0),
  (4,4)=>summon(h,p,"mite:bone_lord",0.0,0.0,3.0),
  (4,5)=>summon(h,p,"mite:ancient_bone_lord",0.0,0.0,3.0),
  (4,6)=>summon(h,p,"mite:black_widow_spider",0.0,0.0,3.0),
  (4,7)=>summon(h,p,"mite:hellhound",0.0,0.0,3.0),
  (4,8)=>summon(h,p,"mite:vampire_bat",0.0,0.0,3.0),
  (4,9)=>summon(h,p,"mite:wandering_witch",0.0,0.0,3.0),
  (4,10)=>summon(h,p,"mite:longdead_guardian",0.0,0.0,3.0),
  (4,11)=>summon(h,p,"mite:revenant",0.0,0.0,3.0),
  (4,12)=>summon(h,p,"mite:ancient_dragon",0.0,6.0,8.0),
  (4,13)=>{summon(h,p,"minecraft:zombie",0.0,0.0,3.0);summon(h,p,"minecraft:skeleton",0.0,0.0,4.0);},
  (4,14)=>{let _=cmd(h,p,"kill @e[type=!minecraft:player,type=!minecraft:item,distance=..12]");say(h,p,"已清理附近实体");},
  _=>say(h,p,format!("未实现的调试动作：{label}")),
 }
}

/// 击杀末影龙：在原死亡位置额外掉落一个贝爷调试台，不替代原版龙蛋/经验。
pub fn dragon_drops(h:&mut dyn ServerHost,e:&mut LivingDropsEvent<'_>){
 if e.kind!="minecraft:ender_dragon"{return;}
 if e.drops.iter().any(|d|d.stack.item().id(h)=="mite:debug_console"){return;}
 let Some(pos)=h.entity(e.entity).and_then(|ent|ent.position(h))else{return};
 let Some(key)=Identifier::parse(ID).ok().and_then(|id|h.item_key(&id))else{return};
 let Some(stack)=ItemStack::new(key,1)else{return};
 e.drops.push(ItemDrop::new(stack,pos,[0.0,0.25,0.0],0).with_age(ItemDrop::UNLIMITED_LIFETIME));
}

