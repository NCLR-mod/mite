use mod_api::*;
use std::{collections::BTreeMap,sync::{Mutex,atomic::{AtomicU8,AtomicBool,AtomicI32,Ordering::Relaxed}}};
use crate::{moon_calendar::{self as cal,Moon},mob_progress::mix};
const OVER:&str="minecraft:overworld";
const UNDER:&str="mite:underworld";
const NETHER:&str="minecraft:the_nether";
const PREF:&str="mite_underworld_teleport_enabled";
const EXP:&str="mite_underworld_exposure_s";
const RETRY:&str="mite_underworld_retry_s";

#[derive(Default)]
struct SkyState { weather:Option<(i64,bool)>, baseline:Option<SpawnLimits>, applied:Option<SpawnLimits>, announced:Option<(i64,i64)> }
pub struct Events {
    phase:AtomicU8, sky:Mutex<SkyState>, heat:Mutex<BTreeMap<u128,u8>>,
    teleport:AtomicBool, heat_on:AtomicBool, seconds:AtomicI32,
}
impl Default for Events{
    fn default()->Self{Self{phase:AtomicU8::new(0),sky:Mutex::new(SkyState::default()),heat:Mutex::new(BTreeMap::new()),
        teleport:AtomicBool::new(false),heat_on:AtomicBool::new(true),seconds:AtomicI32::new(1800)}}
}
fn note(h:&mut dyn ServerHost,p:PlayerRef,msg:impl Into<String>){let _=p.tell(h,Text::literal(msg.into()));}
fn flag(d:&Compound,key:&str)->Option<bool>{match d.get(&key.into()){Some(Tag::Byte(n))=>Some(*n!=0),_=>None}}
fn int(d:&Compound,key:&str)->i32{match d.get(&key.into()){Some(Tag::Int(n))=>*n,_=>0}}
fn write(d:&mut Compound,key:&str,v:i32){if v==0{d.remove(&key.into());}else{d.insert(key.into(),Tag::Int(v));}}
fn time(h:&dyn Host)->Option<i64>{h.level(OVER)?.day_time(h)}
fn event_at(t:i64)->Moon{cal::moon(cal::date(t).0)}
impl Events{
    pub fn config(&self,c:&ConfigFile){
        if c.mod_id!="mite" || c.file!="mite-server.toml"{return}
        let (mut tp,mut heat,mut duration)=(false,true,1800);
        let mut native_food=false;
        for line in c.text.lines(){
            let raw=line.split('#').next().unwrap_or("");
            let Some((k,v))=raw.split_once('=')else{continue};
            match (k.trim(),v.trim()){
                ("underworld_random_teleport","true")=>tp=true,
                ("netherrack_damage","false")=>heat=false,
                ("native_food_rules","true")=>native_food=true,
                ("legacy_food_rules","true")=>native_food=false,
                ("underworld_random_teleport_seconds",v)=>{if let Ok(n)=v.parse::<i32>(){duration=n.clamp(60,86400);}},
                _=>{}
            }
        }
        self.teleport.store(tp,Relaxed);self.heat_on.store(heat,Relaxed);self.seconds.store(duration,Relaxed);
        crate::world_rules::set_native(native_food);
    }
    pub fn reset(&self){
        self.phase.store(0,Relaxed);
        if let Ok(mut s)=self.sky.lock(){*s=SkyState::default();}
        if let Ok(mut s)=self.heat.lock(){s.clear();}
    }
    fn active(&self)->Moon{Moon::from(self.phase.load(Relaxed))}
    pub fn world(&self,h:&mut dyn ServerHost,l:LevelRef){
        let dim=h.dimension().to_string();
        if dim==UNDER{
            if l.game_time(h).is_some_and(|t|t.rem_euclid(40)==0) && let Some(base)=l.spawn_limits(h){
                let mut plan=base;
                plan.monster=plan.monster.min(26);
                plan.ambient=plan.ambient.min(4);
                if plan!=base{let _=l.set_spawn_limits(h,plan);}
            }
            if let Some(t)=l.game_time(h){cave_spawn(h,l,t);}
            return
        }
        if dim!=OVER{return}
        let Some(t)=l.day_time(h)else{return};
        let (d,hr)=cal::date(t);
        let m=event_at(t);
        let active=if cal::night(t){m}else{Moon::Normal};
        self.phase.store(active as u8,Relaxed);
        // Reapply a plan only when its phase changes. Do not churn weather packets.
        let w=cal::weather(m,t);
        let key=w.map(|(storm,_)|(d,storm));
        let (change,old_active,announce)={
            let Ok(mut s)=self.sky.lock()else{return};
            let change=s.weather!=key;
            s.weather=key;
            let stage=(d,hr);
            // 黄昏固定播报今晚事件；午夜/入夜时特殊事件再提醒一次。
            let dusk=hr==12_000;
            let announce=(dusk||(m!=Moon::Normal&&(hr==0||hr==13000))) && s.announced!=Some(stage);
            if announce{s.announced=Some(stage);}
            (change,s.applied.is_some(),announce)
        };
        if change && let Some((storm,ticks))=w{
            let _=l.set_weather(h,if storm{0}else{ticks},if storm{ticks}else{0},storm,storm);
        }
        // While the event is not active leave the baseline and unrelated dimensions untouched.
        if matches!(active,Moon::Blood|Moon::Blue)||old_active{
            if let Some(current)=l.spawn_limits(h){
                let plan=if let Ok(mut s)=self.sky.lock(){
                    if matches!(active,Moon::Blood|Moon::Blue){
                        if s.applied!=Some(current){s.baseline=Some(current);}
                        let base=s.baseline.unwrap_or(current);
                        let mut planned=base;
                        if active==Moon::Blood{planned.monster=base.monster.saturating_add(base.monster/2).min(base.monster.max(160));}
                        if active==Moon::Blue{planned.creature=base.creature.saturating_mul(2).min(base.creature.max(36));}
                        Some(planned)
                    }else{
                        let base=s.baseline.take().filter(|_|s.applied==Some(current));
                        s.applied=None;base
                    }
                }else{None};
                if let Some(plan)=plan{
                    let applied=plan==current||l.set_spawn_limits(h,plan);
                    if applied&&matches!(active,Moon::Blood|Moon::Blue)&&let Ok(mut s)=self.sky.lock(){s.applied=Some(plan);}
                }
            }
        }
        // Start messages hit each active player once on the first tick of the phase.
        if announce{
            for p in l.online_players(h).unwrap_or_default(){
                let text=if hr==12_000{
                    let detail=match m{
                        Moon::Blood=>"今晚将出现血月：暴风雨、变种敌怪增多，且不能用床跳过。",
                        Moon::Harvest=>"今晚是丰收月：夜空转为橙金色。",
                        Moon::Blue=>"今晚是蓝月：地面少刷敌怪，动物更多。",
                        Moon::Dog=>"今晚有月晕：蓝月即将到来。",
                        Moon::Normal=>"今晚无特殊天气事件，只是普通月夜。",
                    };
                    format!("第 {d} 天 · 黄昏预告：{detail}")
                }else{
                    let detail=match m{Moon::Blood=>if hr==0{"暴风雨来临，今晚不能用床跳夜。"}else{"血月升起，变种敌怪刷得更多，露天作物容易停长。"},Moon::Harvest=>"夜空将转为橙金色。",Moon::Blue=>"今晚地面少刷敌怪，动物更容易出现。",Moon::Dog=>"月亮周围将出现光环，预告蓝月。",_=>""};
                    format!("第 {d} 天 · {}：{detail}",m.label())
                };
                let _=p.action_bar(h,Text::literal(text));
            }
        }
    }
    pub fn potential(&self,h:&dyn Host,e:&mut PotentialSpawnsEvent<'_>)->Flow{
        if e.category!="monster"{return Flow::Continue}
        // 0.4.40: 2.1.0 下内容包 biome_modifier 可能没有并入世界刷怪表，此时由钩子补上变种条目，
        // 避免自然生成全是原版怪物。若数据包的条目已经在列表里就完全不干预。
        if matches!(e.dimension,OVER|UNDER|NETHER) && !e.entries.iter().any(|r|r.entity.starts_with("mite:")){
            let roster:&[(&str,u32,u32)] = if e.dimension==OVER {
                &[("mite:revenant",7,1),("mite:ghoul",5,2),("mite:wight",3,1),("mite:bone_lord",2,1),
                  ("mite:phase_spider",4,1),("mite:zombie_lord",2,1),("mite:invisible_stalker",2,1)]
            } else if e.dimension==UNDER {
                &[("mite:longdead",37,1),("mite:longdead_guardian",9,1),("mite:ancient_bone_lord",4,1),
                  ("mite:shadow",12,1),("mite:demon_spider",14,1),("mite:infernal_creeper",8,1),
                  ("mite:revenant",12,1),("mite:wight",6,1),("mite:invisible_stalker",5,1),
                  ("mite:fire_elemental",5,1),("mite:earth_elemental",7,1),("mite:clay_golem",4,1),
                  ("mite:jelly",6,1),("mite:blob",5,1),("mite:vampire_bat",6,1),("mite:nightwing",4,1),
                  ("mite:copperspine",6,1)]
            } else {
                &[("mite:hellhound",9,2),("mite:fire_elemental",8,1),("mite:netherspawn",10,3),
                  ("mite:nightwing",3,1),("mite:earth_elemental_netherrack",5,1),
                  ("mite:earth_elemental_netherrack_magma",4,1),("mite:zombie_pigman_lord",1,1)]
            };
            for &(id,w,size) in roster {
                e.entries.push(SpawnEntry{entity:id.into(),weight:w,min:1,max:size,constant:false});
            }
        }
        if !matches!(e.dimension,OVER|UNDER){return Flow::Continue}
        // MITE-ITE v2.0.30: a compressed skeleton is an ordinary skeleton that
        // splits on death. 3% of natural vanilla skeleton spawn attempts take it.
        if e.entries.iter().any(|r|r.entity=="minecraft:skeleton"){
            let now=h.level(OVER).and_then(|l|l.game_time(h)).unwrap_or(0) as u64;
            let roll=mix(now.rotate_left(13)^(e.pos[0] as i64 as u64).rotate_left(44)
                ^(e.pos[2] as i64 as u64).wrapping_mul(0x9e3779b97f4a7c15)^(e.pos[1] as i64 as u64));
            if roll%100<3 {
                for row in e.entries.iter_mut(){
                    if row.entity=="minecraft:skeleton"{row.entity="mite:compressed_skeleton".into();}
                }
            }
        }
        // WanderingWitch.getCanSpawnHere: after day 64, 33% of overworld and 50%
        // of underworld spawn attempts may pick it (weight 1). Never in the Nether.
        let day=h.level(OVER).and_then(|l|l.day_time(h)).map_or(0,|t|t.max(0)/24_000);
        if day>64 && !e.entries.iter().any(|r|r.entity=="mite:wandering_witch"){
            let now=h.level(OVER).and_then(|l|l.game_time(h)).unwrap_or(0) as u64;
            let roll=mix(now.rotate_left(23)^(e.pos[0] as i64 as u64).rotate_left(40)
                ^(e.pos[2] as i64 as u64).wrapping_mul(0x517cc1b727220a95)^(e.pos[1] as i64 as u64));
            if roll%100 < if e.dimension==OVER{33}else{50} {
                e.entries.push(SpawnEntry{entity:"mite:wandering_witch".into(),weight:1,min:1,max:1,constant:true});
            }
        }
        if e.dimension!=OVER{return Flow::Continue}
        match self.active(){
            Moon::Blue=>{
                if h.level(OVER).and_then(|l|l.brightness(h,LightLayer::Sky,e.pos)).is_some_and(|sky|sky>0){
                    e.entries.clear();
                    return Flow::Cancel
                }
            }
            Moon::Blood=>{
                // Prefer the migrated night variants without changing any mob's speed or damage.
                for row in e.entries.iter_mut(){
                    if crate::mob_skills::variant(&row.entity){row.weight=row.weight.saturating_mul(3);}
                }
                for (id,w) in [("mite:shadow",5),("mite:demon_spider",3)]{
                    if e.pos[1]>32 && !e.entries.iter().any(|r|r.entity==id){
                        e.entries.push(SpawnEntry{entity:id.into(),weight:w,min:1,max:1,constant:true});
                    }
                }
            }
            _=>{}
        }
        Flow::Continue
    }
    pub fn bed(&self,h:&mut dyn ServerHost,e:&mut CanPlayerSleepEvent<'_>){
        if self.active()!=Moon::Blood||h.dimension().to_string()!=OVER{return}
        if e.problem.is_none(){
            *e.problem=Some("other_problem".into());
            if let Some(p)=h.player(e.player){let _=p.action_bar(h,Text::literal("血月期间不能用床跳过夜晚"));}
        }
    }
    pub fn crop(&self,h:&mut dyn LevelRandomHost,e:&mut CropGrowPreEvent<'_>){
        if self.active()!=Moon::Blood||!matches!(e.dimension,LevelDimension::Overworld){return}
        if !matches!(*e.result,TriState::Default){return}
        let Some(k)=h.state_string(e.state)else{return};
        if !matches!(k.split('[').next(),Some("minecraft:wheat"|"minecraft:carrots"|"minecraft:potatoes"|"minecraft:beetroots")){return}
        if h.brightness(LightLayer::Sky,[e.pos.x,e.pos.y,e.pos.z])<15{return}
        if let Some(mut rng)=h.random(){
            if rng.next_int_bound(4)==Ok(0){*e.result=TriState::False;}
            let _=h.set_random(rng);
        }
    }
    pub fn player(&self,h:&mut dyn ServerHost,p:PlayerRef){
        let ent=p.entity();
        let Some(tick)=ent.tick_count(h)else{return};
        let dim=h.dimension().to_string();
        // 下界过热每 tick 累计（必须在非采样 tick 也跑）；其余逻辑 20 tick 一次。
        // 先做这两项廉价判断，非下界玩家每 tick 只花 2 次宿主查询。
        let hot=dim==NETHER&&self.heat_on.load(Relaxed);
        let due=tick.rem_euclid(20)==0;
        if !hot{
            if let Ok(mut active)=self.heat.lock(){if !active.is_empty(){active.remove(&p.uuid());}}
            if !due{return}
        }
        let play_mode=matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure));
        if !play_mode{return}
        let Some(l)=p.level(h)else{return};
        let Some(body)=h.living(ent)else{return};
        if !body.health(h).is_some_and(|hp|hp>0.){return}
        if hot{
            let touches=ent.position(h).and_then(|pos|block(h,l,[pos[0].floor() as i32,(pos[1]-0.035).floor() as i32,pos[2].floor() as i32])).as_deref()==Some("minecraft:netherrack");
            let uid=p.uuid();
            let burn=if let Ok(mut active)=self.heat.lock(){
                if !touches {false}
                else{let t=active.entry(uid).or_default();*t=t.saturating_add(1);if *t>20{*t=0;true}else{false}}
            }else{false};
            if burn{let _=ent.hurt(h,"minecraft:in_fire",1.,None,None);}
        }
        if !due{return}
        let Some(mut data)=p.persistent_data(h)else{return};
        if data.get(&"mite_portal_transit".into()).is_some(){return}
        let en=flag(&data,PREF).unwrap_or(self.teleport.load(Relaxed));
        let was=int(&data,EXP);
        if !en|| (dim!=UNDER&&was<=0) {return}
        let duration=self.seconds.load(Relaxed);
        let now=cal::exposure(dim==UNDER,was,duration);
        let mut retry=int(&data,RETRY).clamp(0,10);
        let mut next=now;
        let mut msg=None;
        let mut result=None;
        if dim==UNDER{
            let left=duration-now;
            if left==60|| (1..=10).contains(&left){msg=Some(format!("地底随机传送：还有 {left} 秒"));}
            if now>=duration{
                if retry<=1{
                    if ent.is_passenger(h)!=Some(true) && body.is_sleeping(h)!=Some(true){
                        result=destination(h,p,l,l.game_time(h).unwrap_or(0) as u64);
                    }
                    if result.is_none(){retry=10;msg=Some("附近没有安全落脚点，10 秒后再试".into());}
                }else{retry-=1;}
            }
        }else{retry=0;}
        if let Some(at)=result{
            let success=h.transaction(|h,_|{
                write(&mut data,EXP,0);write(&mut data,RETRY,0);
                p.set_persistent_data(h,data.clone()).map_err(|_|())?;
                if !ent.teleport_to(h,at,None){return Err(())}
                let _=ent.set_velocity(h,[0.;3]);let _=ent.reset_fall_distance(h);
                Ok(())
            }).is_ok();
            if success{note(h,p,"地底随机传送：已到达安全落脚点");return}
            next=duration;retry=10;
        }
        write(&mut data,EXP,next);write(&mut data,RETRY,retry);
        let _=p.set_persistent_data(h,data);
        if let Some(msg)=msg{let _=p.action_bar(h,Text::literal(msg));}
    }
    pub fn command(&self,h:&mut dyn ServerHost,e:&RunModCommandEvent<'_>)->Flow{
        let args=e.command.literals.as_slice();
        if args.first().map(String::as_str)!=Some("miteevent"){return Flow::Continue}
        let result=if args.get(1).map(String::as_str)==Some("teleport"){
            if let CommandSource::Player{player,..}=e.source {
                if let Some(mut d)=player.persistent_data(h){
                    let en=args.get(2).map(String::as_str)==Some("on");
                    d.insert(PREF.into(),Tag::Byte(i8::from(en)));
                    if !en{write(&mut d,EXP,0);write(&mut d,RETRY,0);}
                    if player.set_persistent_data(h,d).is_ok(){format!("你的地底随机传送已{}。",if en{"开启"}else{"关闭"})}else{"保存失败。".into()}
                }else{"当前无法读取玩家存档。".into()}
            }else{"请由玩家在游戏聊天框里执行。".into()}
        }else{
            if let Some(t)=time(h){
                let (day,_)=cal::date(t);
                let next=(day..day.saturating_add(40)).find(|d|cal::moon(*d)!=Moon::Normal);
                let upcoming=next.map(|d|format!("；最近的专属事件：第 {d} 天 · {}",cal::moon(d).label())).unwrap_or_default();
                let extra=if let CommandSource::Player{player,..}=e.source{
                    player.persistent_data(h).map(|data|{
                        let enabled=flag(&data,PREF).unwrap_or(self.teleport.load(Relaxed));
                        if enabled{format!("；地底随机传送已开启（剩余约 {} 秒）",(self.seconds.load(Relaxed)-int(&data,EXP)).max(0))}
                        else{"；地底随机传送默认关闭，可用 /miteevent teleport on 开启".into()}
                    }).unwrap_or_default()
                }else{String::new()};
                format!("今天是第 {day} 天 · {}{upcoming}{extra}",event_at(t).label())
            }else{"暂时读不到主世界时间。".into()}
        };
        let _=h.commands().feedback(Text::literal(result));
        Flow::Cancel
    }
}
fn block(h:&dyn Host,l:LevelRef,p:[i32;3])->Option<String>{Some(l.block_state(h,p)?.block().id(h))}
fn destination(h:&dyn Host,p:PlayerRef,l:LevelRef,now:u64)->Option<[f64;3]>{
    let [bx,by,bz]=p.entity().block_position(h)?;
    let border=l.world_border(h)?;
    let shape=l.dimension_shape(h)?;
    let uid=p.uuid();
    let mut r=mix(now.rotate_left(27)^uid as u64^((uid>>64) as u64));
    // Bounded, already-loaded search: never strand the player in an unloaded or solid chunk.
    for _ in 0..18{
        r=mix(r.wrapping_add(0x9e3779b97f4a7c15));
        let dx=((r>>16)%193) as i32-96; let dz=((r>>41)%193) as i32-96;
        if dx*dx+dz*dz<24*24{continue}
        let x=bx.saturating_add(dx);let z=bz.saturating_add(dz);
        let xx=x as f64+0.5;let zz=z as f64+0.5;
        if xx<border[0]+1.||zz<border[1]+1.||xx>border[2]-1.||zz>border[3]-1. {continue}
        if !l.is_loaded(h,[x,by,z]){continue}
        for n in 0..18 {
            for y in [by-n,by+n]{
                if y<=shape.min_y+1||y>=shape.min_y+shape.height-2{continue}
                if !l.block_face_sturdy(h,[x,y-1,z],BlockFace::Up,SupportType::Full).unwrap_or(false){continue}
                if !block(h,l,[x,y-1,z]).is_some_and(|b|!matches!(b.as_str(),"minecraft:magma_block"|"minecraft:campfire"|"minecraft:soul_campfire"|"mite:mantle"|"minecraft:powder_snow")){continue}
                if [y,y+1].into_iter().all(|yy|block(h,l,[x,yy,z]).is_some_and(|b|matches!(b.as_str(),"minecraft:air"|"minecraft:cave_air"))){
                    if l.has_collisions(h,[xx-0.35,y as f64,zz-0.35,xx+0.35,y as f64+1.9,zz+0.35])==Some(false){
                        return Some([xx,y as f64,zz])
                    }
                }
            }
        }
    }
    None
}

pub fn fog(h:&dyn ClientHost,e:&mut ComputeFogColorEvent<'_>){
    if h.dimension().to_string()!=OVER||e.fog_type!=mod_api::client::fog::FogType::Atmospheric{return}
    let Some(t)=time(h)else{return};
    if !cal::night(t){return}
    let (tint,strength)=match event_at(t){
        Moon::Blood=>([0.32,0.035,0.022],0.58),
        Moon::Harvest=>([0.26,0.15,0.055],0.52),
        Moon::Blue=>([0.075,0.14,0.28],0.52),
        Moon::Dog=>([0.10,0.13,0.24],0.44),
        _=>return
    };
    for (v,c) in e.rgb.iter_mut().zip(tint){*v=(*v*(1.-strength)+c*strength).clamp(0.,1.);}
}

/// Moon events tint the moon itself and the surrounding sky instead of drawing a ring.
/// The overlay follows the vanilla celestial frame (rotate X by the moon angle, then Y -90)
/// and is depth-tested so terrain still hides it.
pub fn moon_tint(h:&dyn ClientHost,e:&mut RenderLevelStageEvent<'_>){
    if e.stage!=RenderLevelStage::AfterSky||h.dimension().to_string()!=OVER{return}
    let Some(t)=time(h)else{return};
    if !cal::night(t){return}
    let (color,glow)=match event_at(t){
        Moon::Blood=>(0x9cb0201c,0x40b0201c),
        Moon::Harvest=>(0x8cf0a020,0x40e09020),
        Moon::Blue=>(0x8c5c7cff,0x404060c8),
        Moon::Dog=>(0x707488d8,0x40506090),
        _=>return
    };
    let frac=(cal::date(t).1 as f64+e.view.partial_tick as f64)/24_000.;
    let angle=(frac+0.25)*std::f64::consts::TAU;
    let (sin,cos)=angle.sin_cos();
    let [cx,cy,cz]=e.view.camera;
    let map=|x:f64,z:f64|{
        // Same transform as vanilla celestial_geometry: RotY(-90°) * RotX(angle) on (x, 100, z).
        let y1=100.*cos-z*sin;
        let z1=100.*sin+z*cos;
        [cx-z1,cy+y1,cz+x]
    };
    let quad=|x0:f64,x1:f64,z0:f64,z1:f64,argb:u32|
        WorldQuad::new([map(x0,z0),map(x1,z0),map(x1,z1),map(x0,z1)],argb,WorldDepth::Tested);
    let mut quads=Vec::new();
    // Soft layered sky glow around the moon: filled squares, no outline or ring.
    let base=glow&0xffffff;
    for (half,alpha) in [(95.,0x05u32),(68.,0x07),(45.,0x09),(28.,0x0d)]{
        quads.push(quad(-half,half,-half,half,(alpha<<24)|base));
    }
    // Tint the moon disc (an octagon kept inside the opaque part of the moon sprite).
    let r=15.0;
    let h0=r*0.5;
    for (x0,x1,z0,z1) in [(-h0,h0,-r,-h0),(-r,r,-h0,h0),(-h0,h0,h0,r)]{
        quads.push(quad(x0,x1,z0,z1,color));
    }
    let _=e.draw.quads(&quads);
}

/// The roof makes the native uniform-height roll waste most tries on solid
/// rock. Spawn one nearby cave mob at most every three seconds if the native
/// pass left the area practically empty. The ordinary biome pass, caps,
/// custom dungeon spawner, and peaceful/rule checks all remain in place.
fn cave_spawn(h:&mut dyn ServerHost,level:LevelRef,time:i64){
    if time.rem_euclid(60)!=13 || level.difficulty(h).is_none_or(|n|n=="peaceful")
        || level.spawn_flags(h).is_none_or(|f|!f.monsters)
        || level.spawn_limits(h).is_none_or(|f|f.monster==0) {return}
    let enabled=|rule|matches!(level.game_rule(h,rule),Ok(Some(GameRuleValue::Bool(true))));
    if !enabled("minecraft:spawn_mobs") || !enabled("minecraft:spawn_monsters"){return}
    let Some(players)=level.online_players(h) else{return};
    let mut near=Vec::new();
    for p in players{
        if p.game_mode(h).is_none_or(|m|m==GameMode::Spectator){continue}
        let e=p.entity();
        if h.living(e).and_then(|m|m.health(h)).is_none_or(|hp|hp<=0.){continue}
        if let Some(pos)=e.position(h){near.push((p.uuid(),pos));}
    }
    if near.is_empty(){return}
    near.sort_unstable_by_key(|(id,_)|*id);
    let (id,center)=near[(time.div_euclid(60) as usize)%near.len()];
    const RANGE:[f64;3]=[48.,24.,48.];
    let low=std::array::from_fn(|i|center[i]-RANGE[i]);
    let high=std::array::from_fn(|i|center[i]+RANGE[i]);
    let Some(ents)=level.entities_in(h,low,high) else{return};
    let cap=level.spawn_limits(h).map_or(0,|f|f.monster.min(3)) as usize;
    let local=ents.into_iter().filter(|e|{
        e.kind(h).is_some_and(|k|crate::mob_progress::hostile(&k.id(h))) &&
        h.living(*e).and_then(|m|m.health(h)).is_some_and(|v|v>0.)
    }).take(cap).count();
    if local>=cap{return}

    let Some(border)=level.world_border(h) else{return};
    let base=center.map(|v|v.floor() as i32);
    let seed=mix((time as u64)^id as u64^(id>>64) as u64);
    for column in 0..8{
        let roll=mix(seed.wrapping_add(column));
        // A sparse ring with randomized direction. The lower bound mirrors
        // the normal 24-block exclusion; a few points can lie in neighboring
        // loaded chunks even when the render distance is two.
        let rad=25.+(roll%10) as f64;
        let angle=((roll>>12)%360) as f64 * std::f64::consts::PI/180.;
        let x=base[0]+(rad*angle.cos()).round() as i32;
        let z=base[2]+(rad*angle.sin()).round() as i32;
        if (x as f64)<border[0] || (x as f64)+1.>border[2] ||
            (z as f64)<border[1] || (z as f64)+1.>border[3]{continue}
        if level.can_spawn_entities_in_chunk(h,[x>>4,z>>4])!=Some(true){continue}
        for dy in [0,-1,1,-2,2,-3,3,-4,4,-5,5,-6,6]{
            let y=base[1]+dy;
            let at=[x,y,z];
            let pos=[x as f64+0.5,y as f64,z as f64+0.5];
            if near.iter().any(|(_,p)|(0..3).map(|i|(p[i]-pos[i]).powi(2)).sum::<f64>()<=576.){continue}
            let name=|p|level.block_state(h,p).map(|s|s.block().id(h));
            let solid=|p|name(p).is_some_and(|s|matches!(s.as_str(),
                "minecraft:stone"|"minecraft:deepslate"|"minecraft:cobblestone"|"minecraft:mossy_cobblestone"|
                "minecraft:gravel"|"minecraft:tuff"|"minecraft:andesite"|"minecraft:diorite"|"minecraft:granite"));
            let air=|p|name(p).is_some_and(|s|matches!(s.as_str(),"minecraft:air"|"minecraft:cave_air"));
            if !solid([x,y-1,z])||!air(at)||!air([x,y+1,z])||level.brightness(h,LightLayer::Block,at)!=Some(0){continue}
            let [px,py,pz]=pos;
            if level.has_collisions(h,[px-0.33,py,pz-0.33,px+0.33,py+1.99,pz+0.33])!=Some(false)
                || level.entities_in(h,[px-0.33,py,pz-0.33],[px+0.33,py+1.99,pz+0.33]).is_none_or(|v|!v.is_empty()){
                continue
            }
            const GROUND:[&str;8]=["mite:longdead","mite:longdead","minecraft:zombie","minecraft:skeleton",
                "mite:revenant","mite:wight","mite:longdead_guardian","mite:infernal_creeper"];
            let kind=GROUND[((roll>>24)%GROUND.len() as u64) as usize];
            if level.spawn_mob(h,kind,pos,SpawnReason::Natural).is_some(){return}
        }
    }
}
