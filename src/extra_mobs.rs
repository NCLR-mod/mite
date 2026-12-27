use mod_api::*;
use std::sync::atomic::{AtomicI64,Ordering};

const NS:&str="mite:";
pub const HOUND:&str="mite:hellhound";
pub const FLAME:&str="mite:fire_elemental";
pub const WIDOW:&str="mite:black_widow_spider";
pub const STALKER:&str="mite:invisible_stalker";
pub const DRAGON:&str="mite:ancient_dragon";
pub const NIGHT:&str="mite:nightwing";
const BAT:&str="mite:vampire_bat";
const GIANT:&str="mite:giant_vampire_bat";
const NETHER:&str="mite:netherspawn";
pub const GHOUL:&str="mite:ghoul";
pub const WIGHT:&str="mite:wight";
pub const SHADOW:&str="mite:shadow";
pub const WOOD_ELEMENTAL:&str="mite:earth_elemental_wood";

pub fn elemental(id:&str)->bool{
    id.starts_with("mite:earth_elemental") || id.starts_with("mite:clay_golem")
}
fn bat(id:&str)->bool{ matches!(id,BAT|GIANT|NIGHT) }
fn multiplier(id:&str)->Option<f64>{
    Some(match id.strip_prefix(NS)?{
        "jelly"=>2., "blob"|"ooze"=>3., "pudding"=>4., _=>return None
    })
}
pub fn extra(id:&str)->bool{
    elemental(id)||bat(id)||multiplier(id).is_some()||matches!(id,HOUND|FLAME|WIDOW|STALKER|
      NETHER|DRAGON|"mite:dire_wolf"|"mite:copperspine"|"mite:hoary_silverfish"|WIGHT|SHADOW)
}
pub fn join(h:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
    if !extra(e.kind){return}
    load_tool_kinds(h);
    let Some(ent)=h.entity(e.entity)else{return};
    if e.kind==STALKER{let _=ent.set_invisible(h,true);}
    if let Some(mult)=multiplier(e.kind){
        let Some(l)=h.living(ent)else{return};
        if e.loaded_from_disk{return}
        // Current vanilla cube NBT stores size - 1 (0 is the smallest).
        // Attack is based on native size; splits fire the same join hook.
        let size=match ent.nbt(h).as_ref().and_then(|n|n.get(&"Size".into())){
            Some(Tag::Int(v))=>(*v+1).clamp(1,32),Some(Tag::Byte(v))=>(i32::from(*v)+1).clamp(1,32),
            _=>l.attribute_base(h,"minecraft:attack_damage").unwrap_or(1.).round().clamp(1.,32.) as i32
        };
        let _=l.set_attribute_base(h,"minecraft:attack_damage",f64::from(size)*mult);
        let new_hp=f64::from((size*size+4).max(8));
        if l.set_attribute_base(h,"minecraft:max_health",new_hp){
            if let Some(max)=l.max_health(h){let _=l.set_health(h,max);}
        }
        if let Some(speed)=l.attribute_base(h,"minecraft:movement_speed"){
            if speed.is_finite() && speed>0.{let _=l.set_attribute_base(h,"minecraft:movement_speed",(speed*1.08).min(0.65));}
        }
        return
    }
    if matches!(e.kind,FLAME|STALKER|DRAGON)||elemental(e.kind){
        if !e.loaded_from_disk && let Some(l)=h.living(ent){
            let _=l.set_hand_item(h,Hand::Main,None);
            let _=l.set_hand_item(h,Hand::Off,None);
            for (s,_) in crate::mob_progress::ARMOR{let _=l.set_equipment(h,s,None);}
        }
        if let Some(m)=h.mob(ent){let _=m.set_can_pick_up_loot(h,false);}
    }
}

fn effect(h:&mut dyn ServerHost,l:LivingRef,name:&str,t:i32){
    if let Some(k)=h.effect_key(name){let _=l.add_effect(h,&ActiveEffect::new(k,t,0,false,true,true));}
}
fn fire(d:&str)->bool{
    matches!(d,"minecraft:in_fire"|"minecraft:on_fire"|"minecraft:lava"|"minecraft:hot_floor"|"minecraft:campfire")
}
fn weapon_flags(s:Option<&ItemStack>)->u8 {
    s.and_then(|s|TOOL_KINDS.lock().ok().and_then(|v|v.iter().find(|(k,_)|*k==s.item()).map(|(_,x)|*x))).unwrap_or(0)
}
fn weapon_damage(d:&str)->bool{
    matches!(d,"minecraft:player_attack"|"minecraft:mob_attack"|"minecraft:mob_attack_no_aggro"|
        "minecraft:arrow"|"minecraft:mob_projectile"|"minecraft:trident"|"minecraft:spit")
}
fn blocked(kind:&str,d:&str,weapon:u8,enchanted:bool)->Option<&'static str>{
    if matches!(d,"minecraft:generic_kill"|"minecraft:out_of_world"){return None}
    let magic=matches!(d,"minecraft:magic"|"minecraft:indirect_magic"|"minecraft:wither"|"minecraft:sonic_boom");
    let snow=matches!(d,"minecraft:freeze"|"minecraft:thrown");
    let melee=matches!(d,"minecraft:player_attack"|"minecraft:mob_attack");
    match kind{
        WIGHT if weapon_damage(d) && weapon&1==0 && !enchanted => Some("尸妖免疫普通武器：用银制或附魔武器，治疗药水也能伤到它。"),
        SHADOW if weapon_damage(d) && weapon&1==0 && !enchanted => Some("暗影免疫普通武器：用银制或附魔武器。"),
        FLAME if !(magic||snow||enchanted||matches!(d,"minecraft:dry_out"|"minecraft:drown"))=>Some("火元素不怕普通攻击：用附魔武器、雪球、水或魔法。"),
        NIGHT if !(magic||d=="minecraft:dry_out"||weapon&1!=0)=>Some("夜翼不怕普通武器：用银剑或魔法，也可引到阳光下。"),
        NETHER if fire(d)||d=="minecraft:fall"=>Some("火焰和摔落伤不到下界蠹虫：用普通武器或雪球。"),
        "mite:ooze" if !(magic||snow||d=="minecraft:lava"||enchanted)=>Some("灰色软泥怪免疫普通攻击：用附魔武器、雪球、熔岩或魔法。"),
        "mite:pudding" if !(magic||snow||fire(d)||enchanted)=>Some("黑色布丁怪免疫普通攻击：用附魔武器、火、雪球或魔法。"),
        "mite:earth_elemental_wood" if !(magic||fire(d)||(melee&&weapon&2!=0))=>Some("用斧头砍木质土元素，也能用火或魔法。"),
        id if elemental(id) && !matches!(id,"mite:clay_golem"|"mite:earth_elemental_wood") &&
            !(magic||(melee&&weapon&4!=0))=>Some("用镐或战锤打破矿石外壳，也能用魔法。"),
        _=>None,
    }
}
pub fn incoming(e:&mut LivingIncomingDamageEvent<'_>)->Flow{
    let kind=e.kind;
    if !extra(kind){return Flow::Continue}
    let d=e.source.damage_type;
    if kind=="mite:blob" && d=="minecraft:player_attack" && e.weapon.is_none() && e.source.causing>0 {
        if let Ok(mut q)=REFLECT.lock(){if q.len()>=64{q.clear();}q.insert(e.source.causing as u32,e.entity as u32);}
    }
    let enchanted=e.weapon.is_some_and(crate::mite_enchant::any_enchantment);
    if let Some(message)=blocked(kind,d,weapon_flags(e.weapon),enchanted){
        if e.source.causing>0 {queue_hint(e.source.causing as u32,message);}
        return Flow::Cancel
    }
    if kind=="mite:earth_elemental_wood" && fire(d){e.container.set_new_damage(e.container.new_damage()*2.);}
    Flow::Continue
}
type Hint = &'static str;
static PENDING_HINTS:Mutex<BTreeMap<u32,Hint>>=Mutex::new(BTreeMap::new());
static HINT_TIME:Mutex<BTreeMap<(u128,Hint),i64>>=Mutex::new(BTreeMap::new());
static HINT_TICK:AtomicI64=AtomicI64::new(0);
static REFLECT:Mutex<BTreeMap<u32,u32>>=Mutex::new(BTreeMap::new());
fn queue_hint(id:u32,message:Hint){
    if let Ok(mut q)=PENDING_HINTS.lock() && q.len()<64{q.insert(id,message);}
}
pub fn attack_hint(h:&mut dyn ServerHost,p:PlayerRef,kind:&str){
    if !extra(kind){return}
    load_tool_kinds(h);
    let held=h.living(p.entity()).and_then(|l|l.hand_item(h,Hand::Main));
    let enchanted=held.as_ref().is_some_and(crate::mite_enchant::any_enchantment);
    if let Some(msg)=blocked(kind,"minecraft:player_attack",weapon_flags(held.as_ref()),enchanted){hint(h,p,msg);}
}
pub fn flush_hint(h:&mut dyn ServerHost,p:PlayerRef){
    HINT_TICK.fetch_add(1,Ordering::Relaxed);
    let hit=REFLECT.lock().ok().and_then(|mut q|q.remove(&p.entity().id()));
    if let Some(blob)=hit.and_then(|id|h.entity(id)){
        let _=p.entity().hurt(h,"minecraft:mob_attack",1.,Some(blob),Some(blob));
    }
    let msg=PENDING_HINTS.lock().ok().and_then(|mut q|q.remove(&p.entity().id()));
    if let Some(msg)=msg{hint(h,p,msg);}
}
pub fn hint(h:&mut dyn ServerHost,p:PlayerRef,msg:Hint){
    let now=HINT_TICK.load(Ordering::Relaxed);
    let Ok(mut times)=HINT_TIME.lock()else{return};
    let key=(p.uuid(),msg);
    if let Some(last)=times.get(&key) && now>=*last && now-*last<60{return}
    if times.len()>=256{times.clear();}
    times.insert(key,now);
    drop(times);
    // 聊天栏可见性比 action bar 可靠，避免提示被其他 HUD 覆盖。
    let _=p.tell(h,Text::literal(msg));
}
pub fn snowball(h:&mut dyn ServerHost,e:&ProjectileImpactEvent<'_>){
    if e.kind!="minecraft:snowball" || !matches!(e.entity_kind,FLAME|NETHER|"mite:ooze"|"mite:pudding"){return}
    let Some(body)=e.entity.and_then(|id|h.entity(id))else{return};
    let Some(owner)=h.entity(e.owner)else{return};
    if !owner.kind(h).is_some_and(|k|k.id(h)=="minecraft:player"){return}
    // These carriers do not have Blaze's native snowball damage.
    let direct=h.entity(e.projectile);
    let _=body.hurt(h,"minecraft:thrown",3.,direct,Some(owner));
}
/// 下界蠹虫死亡时爆炸（原版特性）。
pub fn death(h:&mut dyn ServerHost,e:&LivingDeathEvent<'_>){
    if e.kind!=NETHER{return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(w)=ent.level(h)else{return};
    let Some(pos)=ent.position(h)else{return};
    let _=w.explode(h,Some(ent),pos,2.5,false,ExplosionInteraction::Mob,ExplosionSettings::default());
}
pub fn hit(h:&mut dyn ServerHost,l:LivingRef,a:EntityRef,id:&str,roll:u64,damage:f32){
    match id{
        HOUND if roll%10<4=>{
            let _=a.play_sound(h,"mite:mob.hellhound.breath",1.,1.);
            let v=l.entity();
            let ticks=v.fire_ticks(h).unwrap_or(0).max(20*(1+(roll>>12)%8) as i32);
            let _=v.set_remaining_fire_ticks(h,ticks);
        }
        FLAME => {
            let v=l.entity();
            let ticks=v.fire_ticks(h).unwrap_or(0).max(120);
            let _=v.set_remaining_fire_ticks(h,ticks);
        }
        WIDOW=>effect(h,l,"minecraft:poison",960),
        NIGHT=>{effect(h,l,"minecraft:darkness",80);effect(h,l,"minecraft:weakness",600);}
        "mite:blob"=>effect(h,l,"minecraft:slowness",100),
        BAT|GIANT=>{
            if let Some(x)=h.living(a){
                let _=x.heal(h,damage);
                if id==BAT && x.health(h).zip(x.max_health(h)).is_some_and(|(p,max)|p>=max){
                    let now=a.level(h).and_then(|w|w.game_time(h)).unwrap_or(0);
                    let expiry=now.saturating_add(1200);
                    for tag in a.tags(h).unwrap_or_default().iter().filter(|s|s.starts_with("mite_feed_")){
                        let _=a.remove_tag(h,tag);
                    }
                    let _=a.add_tag(h,&format!("mite_feed_{expiry}"));
                    if let Ok(mut feeds)=FEEDS.lock(){feeds.insert(a.id(),expiry);}
                }
            }
        }
        id if id.starts_with(NS) && id.ends_with("_magma")=>{
            let v=l.entity();
            let ticks=v.fire_ticks(h).unwrap_or(0).max(80);
            let _=v.set_remaining_fire_ticks(h,ticks);
        }
        id if multiplier(id).is_some()=>{
            // The original enzyme/acid harms equipped items, not all carried
            // inventory. Use the real durability write (Unbreaking still works).
            if let Some((slot,_))=crate::mob_progress::ARMOR.get((roll as usize)%4){
                let _=l.hurt_and_break(h,*slot,if matches!(id,"mite:ooze"|"mite:pudding"){3}else{1});
            }
        }
        _=>{}
    }
}
use std::{collections::BTreeMap,sync::Mutex};
static TOOL_KINDS:Mutex<Vec<(ItemKey,u8)>>=Mutex::new(Vec::new());
fn load_tool_kinds(h:&dyn Host){
    let Ok(mut keys)=TOOL_KINDS.lock()else{return};
    if !keys.is_empty(){return}
    for (ns,materials) in [("minecraft",&["wooden","stone","copper","iron","golden","diamond","netherite"][..]),
       ("mite",&["copper","silver","gold","iron","ancient_metal","mithril","adamantium","vibranium","flint"][..])] {
        for mat in materials{
            for (tool,flags) in [("axe",2),("hatchet",2),("battle_axe",2),("pickaxe",4),("war_hammer",4),
                  ("sword",0),("dagger",0),("shovel",0),("hoe",0),("arrow",0)] {
                let f=flags|u8::from(*mat=="silver");
                if f==0{continue}
                if let Some(id)=Identifier::parse(&format!("{ns}:{mat}_{tool}")).ok().and_then(|id|h.item_key(&id)){
                    keys.push((id,f));
                }
            }
        }
    }
}
static FEEDS:Mutex<BTreeMap<u32,i64>>=Mutex::new(BTreeMap::new());
pub fn leave(id:u32){if let Ok(mut q)=PENDING_HINTS.lock(){q.remove(&id);}if let Ok(mut m)=FEEDS.lock(){m.remove(&id);}if let Ok(mut m)=HEAT.lock(){m.remove(&id);}if let Ok(mut m)=REFLECT.lock(){m.retain(|_,v|*v!=id);}}
fn nearest(h:&dyn ServerHost,w:LevelRef,l:LivingRef,pos:[f64;3],radius:f64,sight:bool)->Option<(LivingRef,[f64;3],f64)>{
    let players=w.online_players(h).unwrap_or_default();
    players.into_iter().filter_map(|p|{
        if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return None}
        let e=p.entity();
        let v=h.living(e)?;
        let t=e.position(h)?;
        let d=(0..3).map(|i|(t[i]-pos[i]).powi(2)).sum::<f64>().sqrt();
        (d<=radius && v.health(h).is_some_and(|v|v>0.) && (!sight||l.has_line_of_sight(h,e)==Some(true))).then_some((v,t,d))
    }).min_by(|a,b|a.2.total_cmp(&b.2))
}
/// 蠹虫寄生：MITE 的蠹虫会钻进石头类方块。蠹虫在裸露的石头系方块旁停留时，
/// 把该方块换成原版 infested 变体；方块被破坏时由引擎放出蠹虫。
fn infest_target(id:&str)->Option<&'static str>{
    Some(match id{
        "minecraft:stone"|"minecraft:granite"|"minecraft:diorite"|"minecraft:andesite"=>"minecraft:infested_stone",
        "minecraft:cobblestone"|"minecraft:mossy_cobblestone"=>"minecraft:infested_cobblestone",
        "minecraft:stone_bricks"=>"minecraft:infested_stone_bricks",
        "minecraft:mossy_stone_bricks"=>"minecraft:infested_mossy_stone_bricks",
        "minecraft:cracked_stone_bricks"=>"minecraft:infested_cracked_stone_bricks",
        "minecraft:chiseled_stone_bricks"=>"minecraft:infested_chiseled_stone_bricks",
        "minecraft:deepslate"|"minecraft:cobbled_deepslate"=>"minecraft:infested_deepslate",
        _=>return None,
    })
}
fn infest(h:&mut dyn ServerHost,e:&EntityTickPostEvent<'_>){
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(age)=ent.tick_count(h)else{return};
    if (i64::from(age)+i64::from(e.entity))%120!=0{return}
    let Some(w)=ent.level(h)else{return};
    let Some([bx,by,bz])=ent.block_position(h)else{return};
    if w.difficulty(h)==Some("peaceful"){return}
    // 脚下与四周共 9 处，优先地板；每只蠹虫每 6 秒最多寄生一块。
    for [dx,dy,dz] in [[0,-1,0],[1,-1,0],[-1,-1,0],[0,-1,1],[0,-1,-1],[1,0,0],[-1,0,0],[0,0,1],[0,0,-1]]{
        let at=[bx+dx,by+dy,bz+dz];
        if !w.is_loaded(h,at){continue}
        let Some(state)=w.block_state(h,at)else{continue};
        let Some(replacement)=infest_target(&state.block().id(h))else{continue};
        let Some(new)=h.block_state_id(replacement)else{continue};
        if w.set_block(h,at,new,BlockUpdateFlags::CLIENTS).ok()==Some(true){
            return
        }
    }
}
pub fn tick(h:&mut dyn ServerHost,e:&EntityTickPostEvent<'_>){
    let id=e.kind;
    if matches!(id,"minecraft:silverfish"|"mite:hoary_silverfish"){infest(h,e);}
    let lord=matches!(id,"mite:zombie_lord"|"mite:zombie_pigman_lord");
    if id==GHOUL || lord{
        // R196 食尸鬼/领主免疫阳光：模板僵尸的日光燃烧由引擎按物种强制触发，
        // 内容包没有 burns_in_day 字段，这里在露天白天把火焰清掉（食尸鬼缓慢回血）。
        let Some(ent)=h.entity(e.entity)else{return};
        let Some(age)=ent.tick_count(h)else{return};
        let clock=i64::from(age)+i64::from(e.entity);
        if clock%5!=0{return}
        let Some(l)=h.living(ent)else{return};
        if !l.health(h).is_some_and(|v|v>0.){return}
        let Some(w)=ent.level(h)else{return};
        if w.difficulty(h)==Some("peaceful"){return}
        if id==GHOUL && clock%40==0 && l.health(h).zip(l.max_health(h)).is_some_and(|(v,max)|v<max){let _=l.heal(h,1.);}
        if ent.fire_ticks(h).unwrap_or(0)>0 && e.dimension=="minecraft:overworld"
            && w.day_time(h).is_some_and(|t|t.rem_euclid(24000)<12000)
            && let Some(at)=ent.block_position(h)
            && w.can_see_sky(h,at)==Some(true) && w.is_raining_at(h,at)==Some(false){
            let _=ent.set_remaining_fire_ticks(h,0);
        }
        return
    }
    if !(bat(id)||elemental(id)||multiplier(id).is_some()||matches!(id,FLAME|STALKER|DRAGON|HOUND|NETHER|WIDOW|"mite:dire_wolf")){return}
    let Some(ent)=h.entity(e.entity)else{return};
    let Some(age)=ent.tick_count(h)else{return};
    let clock=i64::from(age)+i64::from(e.entity);
    if clock%5!=0{return}
    let under=e.dimension=="mite:underworld";
    let flying=bat(id);
    // Most cave variants do no work before their 10/20-tick pursuit cadence.
    // Avoid crossing into the native host for health, position and level on
    // invocations that cannot change anything. Temperature stays independent.
    if under && !elemental(id) && clock%(if flying{10}else{20})!=0{return}
    let Some(l)=h.living(ent)else{return};
    if !l.health(h).is_some_and(|v|v>0.){return}
    let Some(w)=ent.level(h)else{return};
    let Some(pos)=ent.position(h)else{return};
    if w.difficulty(h)==Some("peaceful"){return}
    if multiplier(id).is_some() && clock%20==0 {slime_field(h,w,ent,id,pos);}
    if id=="mite:jelly" && ent.is_in_water(h)==Some(true) && clock%5==0 {let _=ent.set_velocity(h,[0.,-0.18,0.]);}
    // 火元素、下界蠹虫和地狱犬怕水（地狱犬原版免疫火焰但遇水受伤）。
    if matches!(id,FLAME|NETHER|HOUND) && clock%40==0 && ent.is_in_water(h)==Some(true){
        let _=ent.hurt(h,"minecraft:dry_out",1.,None,None);
    }
    if elemental(id){
        if clock%100==0{let _=l.heal(h,1.);}
        if temperature(h,w,ent,l,pos,id){return}
    }
    if id==NIGHT && clock%20==0 && e.dimension=="minecraft:overworld" && w.day_time(h).is_some_and(|t|t.rem_euclid(24000)<12000){
        if let Some(at)=ent.block_position(h) && w.can_see_sky(h,at)==Some(true) && w.is_raining_at(h,at)==Some(false){
            let _=ent.hurt(h,"minecraft:dry_out",2.,None,None);
        }
    }
    if id==STALKER && clock%40==0{
        // Original calls tryDisableNearbyLightSource. Only the original
        // torch form here; never erase redstone or buildings wholesale.
        if let Some([x,y,z])=ent.block_position(h){
            for [dx,dy,dz] in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
                let at=[x+dx,y+dy,z+dz];
                if !w.is_loaded(h,at){continue}
                if w.block_state(h,at).map(|b|b.block().id(h)).is_some_and(|b|matches!(b.as_str(),"minecraft:torch"|"minecraft:wall_torch")){
                    if let Some(air)=h.block_state_id("minecraft:air"){
                        let _=w.set_block(h,at,air,BlockUpdateFlags::CLIENTS);
                        break
                    }
                }
            }
        }
    }
    if id==NETHER{return}
    let now=w.game_time(h).unwrap_or(0);
    if id==BAT{
        let cached=FEEDS.lock().ok().and_then(|m|m.get(&ent.id()).copied());
        let until=cached.unwrap_or_else(||{
            let t=ent.tags(h).unwrap_or_default().iter().filter_map(|s|s.strip_prefix("mite_feed_")?.parse::<i64>().ok()).max().unwrap_or(0);
            if let Ok(mut m)=FEEDS.lock(){m.insert(ent.id(),t);}
            t
        });
        if now<until{return}
    }
    // Avoid repeated path searches for every mob in the densely spawned
    // cave biome. Keep temperature and bite clocks independent.
    if under && clock%(if flying{10}else{20})!=0{return}
    let radius=if under{12.}else if id==FLAME||id==STALKER{24.}else{16.};
    let Some((target,p,d))=nearest(h,w,l,pos,radius,!elemental(id))else{return};
    let Some(m)=h.mob(ent)else{return};
    let body=target.entity();
    if (id.starts_with("mite:earth_elemental")) && clock%20==0 {
        if d<=10. {let _=break_path(h,w,m,pos,p,id);}
        else{let _=m.stop_breaking_block(h);}
    }
    if id=="mite:ooze"{
        if clock%10==0 && d<6. && p[1]>pos[1]+0.75 && ent.on_ground(h)==Some(false){
            let wall=[pos[0]+(p[0]-pos[0])/d*0.55,pos[1]+0.45,pos[2]+(p[2]-pos[2])/d*0.55];
            if w.has_collisions(h,[wall[0]-0.12,wall[1],wall[2]-0.12,wall[0]+0.12,wall[1]+0.65,wall[2]+0.12])==Some(true){
                let _=ent.set_velocity(h,[0.,0.20,0.]);
            }
        }
        return
    }
    if flying{
        // Vanilla bat keeps its wandering/roosting when there is nobody to
        // hunt; during a hunt steer it through the ordinary entity movement.
        let aim=[p[0],p[1]+1.0,p[2]];
        let delta=[aim[0]-pos[0],aim[1]-pos[1],aim[2]-pos[2]];
        let len=(delta[0]*delta[0]+delta[1]*delta[1]+delta[2]*delta[2]).sqrt();
        if len>0.15{
            let _=m.look_at(h,aim);
            let _=ent.set_velocity(h,delta.map(|x|x/len*0.30));
        }
        if clock%20==0 && len<if id==GIANT{1.55}else{1.10}{
            let _=body.hurt(h,"minecraft:mob_attack",if id==GIANT{2.}else{1.},Some(ent),Some(ent));
        }
        return
    }
    let _=m.set_target(h,Some(target));
    let reach=if id==DRAGON{3.6}else{1.65};
    if d>reach{
        if clock%20==0{let _=m.move_to(h,p,1.0);}
    }else if clock%20==0{
        // Skeleton carrier has no bow. Call the regular melee-damage path,
        // with attacker attribution, so armour/cooldowns apply to both modes.
        let atk=l.attribute_base(h,"minecraft:attack_damage").unwrap_or(4.) as f32;
        let _=body.hurt(h,"minecraft:mob_attack",atk,Some(ent),Some(ent));
    }
}

fn crop_block(id:&str)->bool{
    let b=id.strip_prefix("minecraft:").unwrap_or(id);
    b.ends_with("_crop") || matches!(b,"wheat"|"carrots"|"potatoes"|"beetroots"|"cocoa"|"nether_wart"|
        "pumpkin_stem"|"melon_stem"|"attached_pumpkin_stem"|"attached_melon_stem")
}
fn digestible(id:&str)->bool{
    matches!(id,"minecraft:beef"|"minecraft:porkchop"|"minecraft:chicken"|"minecraft:mutton"|"minecraft:rabbit"|
        "minecraft:cod"|"minecraft:salmon"|"minecraft:rotten_flesh"|"minecraft:leather"|"minecraft:rabbit_hide") ||
        id.contains("cheese")
}
fn slime_field(h:&mut dyn ServerHost,w:LevelRef,ent:EntityRef,id:&str,pos:[f64;3]){
    let torch=id=="mite:pudding";
    let crops=matches!(id,"mite:jelly"|"mite:blob"|"mite:pudding");
    if torch||crops {
        let Some([bx,by,bz])=ent.block_position(h) else{return};
        let air=h.block_state_id("minecraft:air");
        let mut changed=0;
        'blocks: for dx in -2..=2{for dy in -1..=2{for dz in -2..=2{
            let at=[bx+dx,by+dy,bz+dz];
            if !w.is_loaded(h,at){continue}
            let Some(state)=w.block_state(h,at) else{continue};
            let bid=state.block().id(h);
            let is_torch=matches!(bid.as_str(),"minecraft:torch"|"minecraft:wall_torch"|"minecraft:soul_torch"|"minecraft:soul_wall_torch");
            if (torch&&is_torch)||(crops&&crop_block(&bid)) {
                if let Some(a)=air {
                    let _=w.set_block(h,at,a,BlockUpdateFlags::CLIENTS);
                    changed+=1;
                    if changed>=12{break 'blocks}
                }
            }
        }}}
    }
    if matches!(id,"mite:blob"|"mite:jelly") {
        let min=[pos[0]-1.8,pos[1]-0.6,pos[2]-1.8];
        let max=[pos[0]+1.8,pos[1]+1.2,pos[2]+1.8];
        for e in w.entities_in(h,min,max).unwrap_or_default().into_iter().take(24){
            if e==ent || e.kind(h).map(|k|k.id(h)).as_deref()!=Some("minecraft:item"){continue}
            let Some(nbt)=e.nbt(h) else{continue};
            let Some(Tag::Compound(item))=nbt.get(&"Item".into()) else{continue};
            let Some(Tag::String(s))=item.get(&"id".into()) else{continue};
            let item_id=s.to_string_lossy();
            if digestible(&item_id){let _=e.discard(h);}
        }
    }
}
fn breakable(block:&str,kind:&str)->bool{
    let b=block.strip_prefix("minecraft:").unwrap_or(block);
    if kind==WOOD_ELEMENTAL {
        return b.ends_with("_leaves")||b.ends_with("_log")||b.ends_with("_wood")||b.ends_with("_planks")||b=="vine";
    }
    if kind=="mite:revenant" {
        return b.ends_with("_leaves")||b.ends_with("_log")||b.ends_with("_wood")||b.ends_with("_planks")||
            matches!(b,"dirt"|"grass"|"grass_block"|"sand"|"red_sand"|"gravel"|"clay"|"glass"|"short_grass"|"fern"|
                "dead_bush"|"snow"|"stone"|"cobblestone"|"deepslate"|"tuff");
    }
    matches!(b,"dirt"|"grass"|"grass_block"|"sand"|"red_sand"|"gravel"|"clay"|"stone"|"cobblestone"|"deepslate"|
        "cobbled_deepslate"|"granite"|"diorite"|"andesite"|"tuff"|"netherrack"|"end_stone"|"soul_sand"|"soul_soil"|
        "short_grass"|"fern"|"dead_bush") || b.ends_with("_leaves")
}
/// 亡魂/土元素/木质土元素隔着障碍时逐步拆掉身前的软方块。
/// 走 NCLR 2.1.0 的 mob_break_block：按方块硬度和生物主手工具速度逐 tick 推进，
/// 向附近玩家广播破坏裂纹，进度满时由引擎走原版生物破坏流程（粒子和掉落）。
pub fn break_path(h:&mut dyn ServerHost,w:LevelRef,m:MobRef,pos:[f64;3],target:[f64;3],kind:&str)->bool{
    let dx=target[0]-pos[0];
    let dz=target[2]-pos[2];
    let len=(dx*dx+dz*dz).sqrt();
    if len<0.7{let _=m.stop_breaking_block(h);return false}
    let nx=dx/len;let nz=dz/len;
    for dist in [1.0,1.8]{
        let x=(pos[0]+nx*dist).floor() as i32;
        let z=(pos[2]+nz*dist).floor() as i32;
        for dy in [0.,1.]{
            let y=(pos[1]+dy).floor() as i32;
            let at=[x,y,z];
            if !w.is_loaded(h,at){continue}
            let Some(st)=w.block_state(h,at) else{continue};
            if !breakable(&st.block().id(h),kind){continue}
            if m.break_block(h,at,true){return true}
        }
    }
    let _=m.stop_breaking_block(h);
    false
}
static HEAT:Mutex<BTreeMap<u32,(i32,i32)>>=Mutex::new(BTreeMap::new());
fn heated_form(id:&str)->Option<&'static str>{
    Some(match id{
        "mite:earth_elemental"=>"mite:earth_elemental_stone_magma",
        "mite:earth_elemental_obsidian"=>"mite:earth_elemental_obsidian_magma",
        "mite:earth_elemental_netherrack"=>"mite:earth_elemental_netherrack_magma",
        "mite:earth_elemental_end_stone"=>"mite:earth_elemental_end_stone_magma",
        "mite:clay_golem"=>"mite:clay_golem_hardened",
        _=>return None,
    })
}
fn cooled_form(id:&str)->Option<&'static str>{
    Some(match id{
        "mite:earth_elemental_stone_magma"=>"mite:earth_elemental",
        "mite:earth_elemental_obsidian_magma"=>"mite:earth_elemental_obsidian",
        "mite:earth_elemental_netherrack_magma"=>"mite:earth_elemental_netherrack",
        "mite:earth_elemental_end_stone_magma"=>"mite:earth_elemental_end_stone",
        _=>return None, // hardened clay does not become raw clay again
    })
}
fn switch_form(h:&mut dyn ServerHost,w:LevelRef,ent:EntityRef,l:LivingRef,at:[f64;3],new_id:&str)->bool{
    let old_health=l.health(h);
    let nbt=ent.nbt(h);
    let name=nbt.as_ref().and_then(|n|n.get(&"CustomName".into())).cloned();
    let persistent=nbt.as_ref().and_then(|n|n.get(&"PersistenceRequired".into())).is_some_and(|v|matches!(v,Tag::Byte(1)));
    let Some(next)=w.spawn_mob(h,new_id,at,SpawnReason::Conversion)else{return false};
    if next==ent{return false}
    let Some(next_living)=h.living(next)else{let _=next.discard(h);return false};
    if let Some(old_hp)=old_health{
        let max=next_living.max_health(h).unwrap_or(old_hp);
        let _=next_living.set_health(h,old_hp.min(max));
    }
    if let Some(n)=name {
        let mut patch=Compound::new();patch.insert("CustomName".into(),n);
        let _=next.merge_nbt(h,patch);
    }
    if persistent && let Some(m)=h.mob(next){let _=m.set_persistence_required(h);}
    // No kill, no XP/drops. On a refused removal, undo the replacement.
    if ent.discard(h){true}else{let _=next.discard(h);false}
}
fn temperature(h:&mut dyn ServerHost,w:LevelRef,ent:EntityRef,l:LivingRef,at:[f64;3],id:&str)->bool{
    let hot=ent.is_in_lava(h)==Some(true) ||
        id=="mite:clay_golem" && ent.block_position(h).and_then(|p|w.block_state(h,p))
              .is_some_and(|state|matches!(state.block().id(h).as_str(),"minecraft:fire"|"minecraft:soul_fire"));
    let cold=ent.is_in_water(h)==Some(true);
    let side=if hot{heated_form(id).map(|k|(k,100,1))}
        else{cooled_form(id).map(|k|(k,if cold{100}else{1000},if cold{2}else{0}))};
    let Some((form,threshold,phase))=side else{
        if let Ok(mut m)=HEAT.lock(){m.remove(&ent.id());}
        return false
    };
    let ready={
        let Ok(mut m)=HEAT.lock()else{return false};
        let c=m.entry(ent.id()).or_insert((phase,0));
        if c.0!=phase{*c=(phase,0);}
        c.1=(c.1+5).min(threshold);
        c.1>=threshold
    };
    ready && switch_form(h,w,ent,l,at,form)
}
