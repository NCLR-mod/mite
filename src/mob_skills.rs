use mod_api::*;
use std::collections::{BTreeMap,VecDeque};
use std::sync::Mutex;
use crate::mob_progress::{mix,stack};

const PHASE:&str="mite:phase_spider";
const GUARD:&str="mite:longdead_guardian";
const LORD:&str="mite:bone_lord";
const ANCIENT:&str="mite:ancient_bone_lord";
const DEMON:&str="mite:demon_spider";
const INFERNAL:&str="mite:infernal_creeper";
const WOOD:&str="mite:wood_spider";
const REVENANT:&str="mite:revenant";
const SHADOW:&str="mite:shadow";
const LONGDEAD:&str="mite:longdead";
const STALKER:&str="mite:invisible_stalker";
const COPPERSPINE:&str="mite:copperspine";
const HOARY:&str="mite:hoary_silverfish";
pub fn variant(id:&str)->bool {
    crate::extra_mobs::extra(id)||crate::new_mobs::variant(id)||matches!(id,"mite:revenant"|"mite:ghoul"|"mite:wight"|SHADOW|
        LONGDEAD|GUARD|LORD|ANCIENT|"mite:wood_spider"|DEMON|PHASE|INFERNAL)
}
/// 主世界天数（day_at 同款：t/24000+1，封顶 366），由 server_tick 更新。
static DAY:std::sync::atomic::AtomicI64=std::sync::atomic::AtomicI64::new(1);
static PENDING_FIRE:Mutex<VecDeque<(String,[f64;3],f32)>>=Mutex::new(VecDeque::new());
pub fn set_day(t:i64){
    DAY.store((t.max(0)/24_000+1).min(366),std::sync::atomic::Ordering::Relaxed);
}
pub(crate) fn day_now()->i64{DAY.load(std::sync::atomic::Ordering::Relaxed)}

#[derive(Clone,Copy)]
struct Hit { attacker:u32, victim:u32, epoch:u64, phase_loss:f32, damage:f32, arrow:bool }
#[derive(Clone,Copy)]
struct Evasion { charges:u8, clock:i64 }
#[derive(Default)]
pub struct Skills {
    queue:Mutex<(u64,Vec<Hit>)>,
    phase:Mutex<BTreeMap<u32,Evasion>>,
}
impl Skills{
    pub fn advance(&self){
        if let Ok(mut q)=self.queue.lock(){
            q.0=q.0.wrapping_add(1);
            let now=q.0;
            q.1.retain(|h|now.wrapping_sub(h.epoch)<=1);
        }
    }
    pub fn damage(&self,e:&LivingDamagePostEvent<'_>){
        let dmg=e.container.health_damage();
        if e.entity<=0 || e.source.causing<=0 || !dmg.is_finite() || dmg<=0. {return}
        let phase_loss=if e.kind==PHASE && evadable(e.source.damage_type){dmg}else{0.};
        let arrow=matches!(e.source.damage_type,"minecraft:arrow"|"minecraft:mob_projectile");
        let melee=e.source.direct==e.source.causing && e.source.damage_type=="minecraft:mob_attack";
        // Projectiles only carry the skeleton fire-arrow branch; other hits cannot trigger bite powers.
        if phase_loss==0. && !melee && !arrow{return}
        if let Ok(mut q)=self.queue.lock(){
            let epoch=q.0;
            if q.1.len()<512{q.1.push(Hit{attacker:e.source.causing as u32,victim:e.entity as u32,epoch,phase_loss,damage:dmg,arrow});}
        }
    }
    pub fn leave(&self,id:u32){
        if let Ok(mut q)=self.queue.lock(){q.1.retain(|hit|hit.victim!=id && hit.attacker!=id);}
        if let Ok(mut m)=self.phase.lock(){m.remove(&id);}
    }
    pub fn apply(&self,h:&mut dyn ServerHost,victim:u32,player:Option<PlayerRef>){
        let hits=if let Ok(mut q)=self.queue.lock(){
            if q.1.is_empty(){return}
            let (hits,rest):(Vec<_>,Vec<_>)=std::mem::take(&mut q.1).into_iter().partition(|hit|hit.victim==victim);
            q.1=rest;hits
        }else{return};
        if hits.is_empty(){return}
        let Some(ent)=h.entity(victim)else{return};
        let Some(l)=h.living(ent)else{return};
        if !l.health(h).is_some_and(|v|v>0.){return}
        let Some(level)=ent.level(h)else{return};
        let now=level.game_time(h).unwrap_or(0);
        for hit in hits{
            let Some(attacker)=h.entity(hit.attacker).filter(|e|e.level(h)==Some(level))else{continue};
            if hit.phase_loss>0. {
                self.evade(h,ent,l,attacker,now,hit.phase_loss);
                continue
            }
            let Some(id)=attacker.kind(h).map(|k|k.id(h))else{continue};
            let roll=mix((hit.epoch<<20)^u64::from(victim)^u64::from(hit.attacker).rotate_left(40));
            let skeleton=matches!(id.as_str(),LONGDEAD|GUARD|LORD|ANCIENT);
            let fire_arrow=hit.arrow && skeleton &&
                ((day_now()>196 && attacker.tags(h).unwrap_or_default().iter().any(|t|t=="mite_fire_arrow")) ||
                 (attacker.fire_ticks(h).unwrap_or(0)>0 && roll%3==0));
            apply_bite(h,l,player,&id,roll,hit.arrow,fire_arrow);
            crate::nether_restore::melee(h,l,&id,roll,hit.arrow);
            crate::extra_mobs::hit(h,l,attacker,&id,roll,hit.damage);
        }
    }
    fn evade(&self,h:&mut dyn ServerHost,ent:EntityRef,l:LivingRef,attacker:EntityRef,now:i64,damage:f32){
        let Some((a,b))=ent.position(h).zip(attacker.position(h))else{return};
        let max=2+(mix(u64::from(ent.id()))%3) as u8;
        {
            let Ok(mut m)=self.phase.lock()else{return};
            let c=m.entry(ent.id()).or_insert(Evasion{charges:max,clock:now});
            let elapsed=now.saturating_sub(c.clock).max(0)/100;
            if elapsed>0 {c.charges=c.charges.saturating_add(elapsed.min(4) as u8).min(max);c.clock=c.clock.saturating_add(elapsed*100);}
            if c.charges==0{return}
            c.charges-=1;
        }
        let angle=(a[2]-b[2]).atan2(a[0]-b[0]);
        for i in [0_i32,1,-1,2,-2]{
            let theta=angle+f64::from(i)*0.55;
            let p=[a[0]+(4.+i.abs() as f64)*theta.cos(),a[1]+1.,a[2]+(4.+i.abs() as f64)*theta.sin()];
            if blink(h,ent,l,p){
                // The engine's damage hook cannot move entities safely. Reimburse a nonfatal
                // hit only once the native checked teleport confirms success.
                let _=l.heal(h,damage);
                if let Some(u)=attacker.level(h).and_then(|w|w.online_players(h)).and_then(|ps|ps.into_iter().find(|p|p.entity()==attacker)){
                    crate::extra_mobs::hint(h,u,"相位蜘蛛闪避了这次攻击：连续出手耗尽闪避次数。");
                }
                break
            }
        }
    }
    pub fn tick(&self,h:&mut dyn ServerHost,e:&EntityTickPostEvent<'_>){
        if e.kind!="minecraft:player"{self.apply(h,e.entity,None);}
        if !matches!(e.kind,LORD|ANCIENT|PHASE|GUARD|SHADOW|LONGDEAD|WOOD|DEMON|REVENANT){return}
        let Some(ent)=h.entity(e.entity)else{return};
        let Some(t)=ent.tick_count(h)else{return};
        let period=if matches!(e.kind,LORD|ANCIENT){if e.dimension=="mite:underworld"{40}else{20}}else if e.kind==SHADOW{40}else{10};
        if (i64::from(t)+i64::from(e.entity)).rem_euclid(period)!=0{return}
        let Some(l)=h.living(ent)else{return};
        if !l.health(h).is_some_and(|v|v>0.){return}
        let Some(level)=ent.level(h)else{return};
        let Some(at)=ent.position(h)else{return};
        if e.kind==SHADOW {
            let Some(pos)=ent.block_position(h)else{return};
            let block=level.brightness(h,LightLayer::Block,pos).unwrap_or(15);
            let sky=level.brightness(h,LightLayer::Sky,pos).unwrap_or(15);
            let daylight=h.level("minecraft:overworld").and_then(|w|w.day_time(h)).is_some_and(|t|t.rem_euclid(24_000)<12_000);
            if e.dimension=="minecraft:overworld" && daylight && sky==15 &&
                level.can_see_sky(h,pos)==Some(true) && level.is_raining_at(h,pos)==Some(false) {
                let _=h.kill_mob(e.dimension,e.entity);
                return
            }
            // 暗影会主动拆掉身边光源（原版只拆火把类，不动红石和建筑）。
            if let Some([x,y,z])=ent.block_position(h){
                for [dx,dy,dz] in [[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]]{
                    let at=[x+dx,y+dy,z+dz];
                    if !level.is_loaded(h,at){continue}
                    if level.block_state(h,at).map(|b|b.block().id(h)).is_some_and(|b|matches!(b.as_str(),"minecraft:torch"|"minecraft:wall_torch")){
                        if let Some(air)=h.block_state_id("minecraft:air"){
                            let _=level.set_block(h,at,air,BlockUpdateFlags::CLIENTS);
                            break
                        }
                    }
                }
            }
            let light=block.max(if daylight{sky}else{(sky-11).max(0)});
            let heal=((6-light)/2).clamp(0,3);
            if heal>0{let _=l.heal(h,heal as f32);}
            return
        }
        let Some(m)=h.mob(ent)else{return};
        let target=m.target(h).filter(|v|v.health(h).is_some_and(|hp|hp>0.));
        let can_see=|h:&dyn Host,v:LivingRef|l.has_line_of_sight(h,v.entity())==Some(true);
        let need_see=!matches!(e.kind,WOOD|REVENANT);
        let target=target.and_then(|v|v.entity().position(h).map(|p|(v,p))).or_else(||{
            // The current engine's Mob.target reader omits the local single-player
            // body. Use a same-dimension player in range and line of sight instead.
            level.online_players(h).unwrap_or_default().into_iter().filter_map(|p|{
                if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return None}
                let v=h.living(p.entity())?;
                let p=p.entity().position(h)?;
                let d=dist(at,p);
                (d<=16. && v.health(h).is_some_and(|hp|hp>0.) && (!need_see||can_see(h,v))).then_some((d,v,p))
            }).min_by(|a,b|a.0.total_cmp(&b.0)).map(|(_,v,p)|(v,p))
        });
        let now=level.game_time(h).unwrap_or(0);
        let roll=mix((now as u64).rotate_left(20)^u64::from(e.entity));
        match e.kind{
            PHASE|WOOD|DEMON=>{
                let Some((v,p))=target else{return};
                let distance=dist(at,p);
                let nx=(p[0]-at[0])/distance.max(0.1);
                let nz=(p[2]-at[2])/distance.max(0.1);
                // 蜘蛛贴墙时向上爬，避免被一格高台挡住。
                if distance<5.5 && p[1]>at[1]+0.6 && wall_ahead(h,level,at,nx,nz){
                    let _=ent.set_velocity(h,[nx*0.22,0.30,nz*0.22]);
                }
                if e.kind==WOOD && distance<=8. && leaf_between(h,level,at,p){
                    // 木蜘蛛穿过树叶：直接跳到树叶另一侧的安全落脚点。
                    let _=blink(h,ent,l,[at[0]+nx*2.5,at[1]+1.,at[2]+nz*2.5]);
                }
                if e.kind==PHASE && (4.0..=15.0).contains(&distance) && roll%3==0 && ent.on_ground(h)==Some(true) && can_see(h,v){
                    // 相位蜘蛛随机传送到目标周围 4～8 格的可站立位置；无合适落点再退回向目标逼近。
                    let mut moved=false;
                    for i in 0..4u64{
                        let r=mix(roll^(i+1).wrapping_mul(0x9e3779b97f4a7c15));
                        let angle=(r&0xffff) as f64/65536.0*std::f64::consts::TAU;
                        let rad=4.0+((r>>16)%5) as f64;
                        if blink(h,ent,l,[p[0]+rad*angle.cos(),p[1]+1.,p[2]+rad*angle.sin()]){moved=true;break;}
                    }
                    if !moved{
                        let n=3.0/distance;
                        let _=blink(h,ent,l,[at[0]+(p[0]-at[0])*n,at[1]+1.,at[2]+(p[2]-at[2])*n]);
                    }
                }
            }
            REVENANT=>{
                if let Some((v,p))=target && dist(at,p)<=10. && !can_see(h,v){
                    let _=crate::extra_mobs::break_path(h,level,m,at,p,REVENANT);
                }else{
                    let _=m.stop_breaking_block(h);
                }
            }
            GUARD|LONGDEAD=>{
                // 远古骷髅守卫会自动回复生命。
                if e.kind==GUARD && t%40==0 && l.health(h).zip(l.max_health(h)).is_some_and(|(v,max)|v<max){let _=l.heal(h,1.);}
                let Some((v,p))=target else{return};
                if can_see(h,v){guardian(h,l,dist(at,p),e.kind==LONGDEAD);}
            }
            LORD|ANCIENT=>{
                let target=target.filter(|(v,p)|dist(at,*p)<=16. && can_see(h,*v)
                    &&v.entity().kind(h).is_some_and(|k|k.id(h)=="minecraft:player"));
                bone_lord(h,level,ent,l,at,target,roll,e.kind==ANCIENT);
            }
            _=>{}
        }
    }
}

pub fn explosion_start(h:&mut dyn ServerHost,e:&mut ExplosionStartEvent<'_>)->Flow{
    if e.cancelled || e.explosion.fire{return Flow::Continue}
    let Some(src)=e.explosion.source else{return Flow::Continue};
    if h.entity(src).and_then(|ent|ent.kind(h)).is_some_and(|k|k.id(h)==INFERNAL){
        if let Ok(mut q)=PENDING_FIRE.lock(){
            if q.len()<32{q.push_back((e.explosion.dimension.to_owned(),e.explosion.center,e.explosion.radius));}
        }
    }
    Flow::Continue
}
/// 地狱苦力怕爆炸后的下一 tick，在弹坑附近的地表补上火焰。
pub fn explosion_fire(h:&mut dyn ServerHost,level:LevelRef){
    let Some(fire)=h.block_state_id("minecraft:fire")else{return};
    let dim=h.dimension().to_string();
    let due=if let Ok(mut q)=PENDING_FIRE.lock(){
        let mut due=Vec::new();let mut keep=VecDeque::new();
        while let Some((d,c,r))=q.pop_front(){
            if d==dim{due.push((c,r));}else{keep.push_back((d,c,r));}
        }
        *q=keep;due
    }else{return};
    for (center,radius) in due{
        let r=(radius*1.25).ceil().max(2.0) as i32;
        let cx=center[0].floor() as i32;
        let cy=center[1].floor() as i32;
        let cz=center[2].floor() as i32;
        let mut placed=0;
        'cols: for dx in -r..=r{
            for dz in -r..=r{
                if dx*dx+dz*dz>r*r{continue}
                let x=cx+dx;let z=cz+dz;
                let hsh=mix((x as u64).wrapping_mul(0x9e3779b97f4a7c15)^(z as u64).rotate_left(23)^(cy as u64));
                if hsh%5>=2{continue}
                for dy in [2,1,0,-1,-2,-3,-4,-5,-6]{
                    let y=cy+dy;let pos=[x,y,z];
                    if !level.is_loaded(h,pos){continue}
                    let Some(st)=level.block_state(h,pos)else{continue};
                    let id=st.block().id(h);
                    if !matches!(id.as_str(),"minecraft:air"|"minecraft:cave_air"|"minecraft:void_air"){continue}
                    let below=[x,y-1,z];
                    if !level.is_loaded(h,below){continue}
                    let solid=level.block_state(h,below).is_some_and(|b|{
                        let bid=b.block().id(h);
                        !matches!(bid.as_str(),"minecraft:air"|"minecraft:cave_air"|"minecraft:void_air"|
                            "minecraft:water"|"minecraft:lava"|"minecraft:fire"|"minecraft:soul_fire")
                    });
                    if solid{
                        let _=level.set_block(h,pos,fire,BlockUpdateFlags::CLIENTS);
                        placed+=1;
                    }
                    break
                }
                if placed>=96{break 'cols}
            }
        }
    }
}
pub fn reset_fire(){if let Ok(mut q)=PENDING_FIRE.lock(){q.clear();}}
fn fire(id:&str)->bool{
    matches!(id,"minecraft:in_fire"|"minecraft:on_fire"|"minecraft:lava"|"minecraft:hot_floor"|"minecraft:campfire")
}
fn evadable(id:&str)->bool{
    !fire(id)&&!matches!(id,"minecraft:fall"|"minecraft:stalagmite"|"minecraft:magic"|"minecraft:out_of_world"|"minecraft:generic_kill")
}
pub fn incoming(e:&mut LivingIncomingDamageEvent<'_>)->Flow {
    if matches!(e.kind,DEMON|INFERNAL|SHADOW)&&fire(e.source.damage_type){return Flow::Cancel}
    if e.kind==INFERNAL{
        // v2.0.30 EntityInfernalCreeperTrans.getNaturalDefense:
        // 非破甲伤害 +2，另加 天数×0.075 的天然防御，这里按等量减伤实现。
        let d=e.source.damage_type;
        let bypass=matches!(d,"minecraft:magic"|"minecraft:indirect_magic"|"minecraft:wither"|
            "minecraft:sonic_boom"|"minecraft:drown"|"minecraft:starve"|"minecraft:fall"|
            "minecraft:out_of_world"|"minecraft:generic_kill");
        let defense=day_now() as f32*0.075+if bypass{0.}else{2.};
        let next=(e.container.new_damage()-defense).max(0.);
        if next<=0.{return Flow::Cancel}
        e.container.set_new_damage(next);
    }
    Flow::Continue
}
fn effect(h:&mut dyn ServerHost,l:LivingRef,id:&str,ticks:i32,amp:i32){
    if let Some(key)=h.effect_key(id){let _=l.add_effect(h,&ActiveEffect::new(key,ticks,amp,false,true,true));}
}
fn apply_bite(h:&mut dyn ServerHost,l:LivingRef,p:Option<PlayerRef>,kind:&str,roll:u64,arrow:bool,fire_arrow:bool){
    match kind{
        "mite:ghoul"=>effect(h,l,"minecraft:slowness",50,5),
        "mite:wight"=>{if roll%10<4 && let Some(p)=p{drain(h,p);}},
        SHADOW=>{
            effect(h,l,"minecraft:weakness",600,0);
            if p.is_some(){effect(h,l,"minecraft:darkness",60,0);}
        }
        STALKER=>effect(h,l,"minecraft:weakness",600,0),
        COPPERSPINE=>effect(h,l,"minecraft:poison",240,0),
        HOARY=>effect(h,l,"minecraft:slowness",100,0),
        "mite:wood_spider"=>effect(h,l,"minecraft:poison",240,0),
        DEMON=>{
            effect(h,l,"minecraft:poison",480,0);
            effect(h,l,"minecraft:slowness",50,5);
        }
        "mite:vampire_bat"|"mite:giant_vampire_bat"=>{
            // v2.0.30 EntityVampireBatTrans：命中后 50% 概率中毒 480 tick。
            if roll%2==0{effect(h,l,"minecraft:poison",480,0);}
        }
        _=>{}
    }
    // R196 EntitySkeleton：长夜（>196天）40% 骷髅的箭带火；着火的骷髅也有 1/3 概率射出火箭。
    if arrow && fire_arrow {
        let v=l.entity();
        let ticks=v.fire_ticks(h).unwrap_or(0).max(100);
        let _=v.set_remaining_fire_ticks(h,ticks);
    }
}
/// 箭矢发射瞬间的真火箭：R196 骷髅系在长夜、自身着火或带有领主标记时，
/// 让箭矢本身带上火焰（箭体燃烧、命中点火），而不只是命中后给目标点火。
pub fn launched(h:&mut dyn ServerHost,e:&mut ProjectileLaunchEvent<'_>){
    if !matches!(e.kind,"minecraft:arrow"|"minecraft:spectral_arrow"){return}
    let Some(arrow)=h.entity(e.entity) else{return};
    let Some(pj)=h.projectile(arrow) else{return};
    let Some(owner)=pj.owner(h) else{return};
    let Some(kind)=owner.kind(h).map(|k|k.id(h)) else{return};
    if !matches!(kind.as_str(),"minecraft:skeleton"|"minecraft:stray"|"minecraft:bogged"|"minecraft:wither_skeleton"|LONGDEAD|GUARD|LORD|ANCIENT){return}
    let burning=owner.fire_ticks(h).is_some_and(|t|t>0);
    let tagged=owner.tags(h).is_some_and(|t|t.iter().any(|s|s=="mite_fire_arrow"));
    let night=day_now()>196;
    let roll=mix(u64::from(e.entity).wrapping_mul(0x9e3779b97f4a7c15)^(day_now().max(0) as u64).rotate_left(29));
    let fire=(burning&&roll%3==0)||(tagged&&roll%2==0)||(night&&roll%10<4);
    if !fire{return}
    let _=arrow.set_remaining_fire_ticks(h,2000);
}

/// 加入世界时为原版有初始装备的变种补上主手武器/护甲。
pub fn join(h:&mut dyn ServerHost,e:&EntityJoinLevelEvent<'_>){
    if e.loaded_from_disk{return}
    if !matches!(e.kind,"mite:revenant"|LONGDEAD|GUARD|LORD|ANCIENT){return}
    let Some(ent)=h.entity(e.entity)else{return};
    if matches!(e.kind,LONGDEAD|GUARD|LORD|ANCIENT) && mix(u64::from(e.entity).wrapping_mul(0x9e3779b97f4a7c15))%10>5 {
        let _=ent.add_tag(h,"mite_fire_arrow");
    }
    let Some(l)=h.living(ent)else{return};
    match e.kind{
        "mite:revenant"=>{
            // Revenant：铁甲、持斧的亡魂，装备均按贝爷附魔池随机附魔。
            let power=crate::enchant_table::mob_power(day_now());
            let seed=|salt:u64|mix(u64::from(e.entity)^salt.wrapping_mul(0x9e3779b97f4a7c15));
            if l.hand_item(h,Hand::Main).is_none(){
                if let Some(s)=stack(h,"mite:iron_axe").map(|s|crate::enchant_table::enchant_gear(h,s,power,seed(1))){let _=l.set_hand_item(h,Hand::Main,Some(s));}
            }
            for (ix,(slot,suffix)) in crate::mob_progress::ARMOR.into_iter().enumerate(){
                if l.equipment(h,slot).is_some(){continue}
                if let Some(s)=stack(h,&format!("mite:rusted_iron_{suffix}")).map(|s|crate::enchant_table::enchant_gear(h,s,power,seed(ix as u64+2))){let _=l.set_equipment(h,slot,Some(s));}
            }
        }
        LONGDEAD=>{
            if l.hand_item(h,Hand::Main).is_none(){
                let sword=if mix(u64::from(e.entity))%2==0{"minecraft:bow"}else{"mite:iron_sword"};
                let power=crate::enchant_table::mob_power(day_now());
                let sd=mix(u64::from(e.entity)^0x51f15e);
                if let Some(s)=stack(h,sword).map(|s|crate::enchant_table::enchant_gear(h,s,power,sd)){let _=l.set_hand_item(h,Hand::Main,Some(s));}
            }
        }
        ANCIENT=>{
            // 远古骷髅领主：手持远古金属大剑。
            if l.hand_item(h,Hand::Main).is_none(){
                let power=crate::enchant_table::mob_power(day_now());
                let sd=mix(u64::from(e.entity)^0xa1c1e47);
                if let Some(s)=stack(h,"mite:ancient_metal_sword").map(|s|crate::enchant_table::enchant_gear(h,s,power,sd)){let _=l.set_hand_item(h,Hand::Main,Some(s));}
            }
        }
        _=>{}
    }
}
fn xp_needed(n:i64)->i64 {if n>=30{9*n-158}else if n>=15{5*n-38}else{2*n+7}}
fn xp_start(n:i64)->i64 {
    if n<=16{n*n+6*n}else if n<=31{(5*n*n-81*n+720)/2}else{(9*n*n-325*n+4440)/2}
}
fn after_drain(level:i32,progress:f32)->(i32,i32){
    let n=i64::from(level.clamp(0,1_000_000));
    let bar=((progress.clamp(0.,1.)*xp_needed(n) as f32).round() as i64).clamp(0,xp_needed(n)-1);
    let left=(xp_start(n)+bar-((n+1)*10).max(20)).max(0);
    let(mut lo,mut hi)=(0,n+1);
    while lo+1<hi{let m=(lo+hi)/2;if xp_start(m)<=left{lo=m}else{hi=m}}
    (lo as i32,(left-xp_start(lo)) as i32)
}
fn drain(h:&mut dyn ServerHost,p:PlayerRef){
    if !matches!(p.game_mode(h),Some(GameMode::Adventure|GameMode::Survival)){return}
    let Some(xp)=p.experience(h)else{return};
    if xp.level<0 || (xp.level==0&&xp.progress<=0.) || !xp.progress.is_finite(){return}
    let (lv,points)=after_drain(xp.level,xp.progress);
    let _=h.transaction(|h,_| {
        if p.set_experience_levels(h,lv)&&p.set_experience_points(h,points){Ok(())}else{Err(())}
    });
}
fn wall_ahead(h:&dyn Host,level:LevelRef,at:[f64;3],nx:f64,nz:f64)->bool{
    let x=at[0]+nx*0.75;
    let z=at[2]+nz*0.75;
    level.has_collisions(h,[x-0.18,at[1]+0.2,z-0.18,x+0.18,at[1]+1.5,z+0.18])==Some(true)
}
fn leaf_between(h:&dyn Host,level:LevelRef,at:[f64;3],target:[f64;3])->bool{
    let dx=target[0]-at[0];
    let dz=target[2]-at[2];
    let len=(dx*dx+dz*dz).sqrt();
    if len<0.5{return false}
    let nx=dx/len;let nz=dz/len;
    for d in [1.0,1.8,2.6]{
        let x=(at[0]+nx*d).floor() as i32;
        let z=(at[2]+nz*d).floor() as i32;
        for dy in [0,1]{
            let y=(at[1]+f64::from(dy)).floor() as i32;
            if level.block_state(h,[x,y,z]).map(|s|s.block().id(h)).is_some_and(|id|id.ends_with("_leaves")){
                return true
            }
        }
    }
    false
}
fn dist(a:[f64;3],b:[f64;3])->f64{
    ((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()
}
fn blink(h:&mut dyn ServerHost,ent:EntityRef,l:LivingRef,at:[f64;3])->bool{
    let Some(level)=ent.level(h)else{return false};
    if let Some(p)=safe_floor(h,level,at) && l.random_teleport(h,p,Some("minecraft:lava")){
        let _=ent.play_sound(h,"minecraft:entity.enderman.teleport",0.65,1.2);
        true
    }else{false}
}
fn safe_floor(h:&dyn Host,level:LevelRef,at:[f64;3])->Option<[f64;3]>{
    let x=at[0].floor() as i32;
    let y=at[1].floor() as i32;
    let z=at[2].floor() as i32;
    if !level.is_loaded(h,[x,y,z]){return None}
    // A dry 1.4 x 2 cavity with a collision floor. No chunk loads and no tunnelling into walls.
    for dy in [0,-1,1,-2] {
        let y=y+dy; let [fx,fy,fz]=[at[0],f64::from(y),at[2]];
        if !level.is_loaded(h,[x,y-1,z]) || !level.is_loaded(h,[x,y+1,z]){continue}
        if [y-1,y,y+1].into_iter().any(|yy|level.fluid_state(h,[x,yy,z]).is_none_or(|f|!f.is_empty())){continue}
        if level.has_collisions(h,[fx-0.7,fy,fz-0.7,fx+0.7,fy+2.,fz+0.7])==Some(false) &&
            level.has_collisions(h,[fx-0.2,fy-0.1,fz-0.2,fx+0.2,fy,fz+0.2])==Some(true){
            return Some([fx,fy,fz])
        }
    }
    None
}
fn guardian(h:&mut dyn ServerHost,l:LivingRef,dist:f64,longdead:bool){
    let sword=if longdead{"mite:iron_sword"}else{"mite:ancient_metal_sword"};
    let current=l.hand_item(h,Hand::Main).map(|s|s.item().id(h));
    let bow=current.as_deref()==Some("minecraft:bow");
    let has_sword=current.as_deref()==Some(sword);
    let next=if dist<5.&&!has_sword&&(bow||current.is_none()){sword}
    else if dist>6.&&!bow&&(has_sword||current.is_none()){"minecraft:bow"}else{return};
    if let Some(s)=stack(h,next){let _=l.set_hand_item(h,Hand::Main,Some(s));}
}
fn bone_lord(h:&mut dyn ServerHost,level:LevelRef,ent:EntityRef,l:LivingRef,at:[f64;3],
             target:Option<(LivingRef,[f64;3])>,roll:u64,ancient:bool){
    if l.health(h).zip(l.max_health(h)).is_some_and(|(v,max)|v<max){let _=l.heal(h,1.);}
    let min=[at[0]-16.,at[1]-8.,at[2]-16.];
    let max=[at[0]+16.,at[1]+8.,at[2]+16.];
    for e in level.entities_in(h,min,max).unwrap_or_default().into_iter().take(80){
        if e==ent{continue}
        let Some(k)=e.kind(h).map(|k|k.id(h))else{continue};
        if !matches!(k.as_str(),"minecraft:skeleton"|"minecraft:stray"|"minecraft:wither_skeleton"|"minecraft:bogged"|"mite:longdead"|GUARD){continue}
        let Some(v)=h.living(e)else{continue};
        if !v.health(h).is_some_and(|x|x>0.) || v.has_line_of_sight(h,ent)!=Some(true){continue}
        let _=v.heal(h,1.);
        let amp=if ancient{1}else{0};
        effect(h,v,"minecraft:strength",120,amp);
        effect(h,v,"minecraft:speed",120,0);
        if let Some((target,_))=target && let Some(m)=h.mob(e){let _=m.set_target(h,Some(target));}
    }
    let Some((target,p))=target else{return};
    let Some(tags)=ent.tags(h)else{return};
    let summoned=(0..6).filter(|n|tags.iter().any(|s|s==&format!("mite_troop_{n}"))).count();
    if summoned>=6 || roll%8 >= (7-summoned) as u64{return}
    let kind=if ancient{"mite:longdead"}else{"minecraft:skeleton"};
    for i in 0..6{
        let angle=(roll.rotate_left(i*9)%628) as f64/100.;
        let place=[at[0]+angle.cos()*4.,at[1]+1.,at[2]+angle.sin()*4.];
        if dist(place,p)<2.5 {continue}
        let Some(place)=safe_floor(h,level,place)else{continue};
        let tag=format!("mite_troop_{summoned}");
        if !ent.add_tag(h,&tag){return}
        if let Some(e)=level.spawn_mob(h,kind,place,SpawnReason::MobSummoned){
            if let Some(m)=h.mob(e){let _=m.set_target(h,Some(target));}
        }else{let _=ent.remove_tag(h,&tag);}
        break
    }
}

