use mod_api::*;
use std::collections::BTreeMap;
use std::sync::Mutex;
const OVER:&str="minecraft:overworld";
const UNDER:&str="mite:underworld";
const NETHER:&str="minecraft:the_nether";
const BEDROCK:&str="minecraft:bedrock";
const MANTLE:&str="mite:mantle";
const OBSIDIAN:&str="minecraft:obsidian";
const LIT:&str="minecraft:nether_portal";
const TRANSIT:&str="mite_portal_transit";
const RETURN_OVER:&str="mite_portal_from_over";
const RETURN_UNDER:&str="mite_portal_from_under";
const EXIT_UNDER:&str="mite_portal_exit_under";
const EXIT_NETHER:&str="mite_portal_exit_nether";
fn exit_key(dst:i32)->&'static str{if dst==1{EXIT_UNDER}else{EXIT_NETHER}}
fn id(h:&dyn Host,l:LevelRef,p:[i32;3])->Option<String>{Some(l.block_state(h,p)?.block().id(h))}
fn air(s:&str)->bool{matches!(s,"minecraft:air"|"minecraft:cave_air"|"minecraft:void_air")}
fn add(p:[i32;3],axis:usize,x:i32,y:i32)->[i32;3]{let mut p=p;p[axis]+=x;p[1]+=y;p}
/// Only check the normal 2×3 opening (optional corners) and the support
/// directly beneath its bottom frame. The clicked block can be any edge.
fn frame(h:&dyn Host,l:LevelRef,on:[i32;3],support:&str,base:i32)->Option<([i32;3],usize)>{
    if support!=""&&on[1]>base+13{return None}
    for axis in [0,2]{
        for dx in -2..=1{
            for dy in -4..=0{
                let x=-dx;let y=-dy;
                if !((x==-1||x==2)&&(1..=3).contains(&y)||(y==0||y==4)&&(0..=1).contains(&x)){continue}
                let p=add(on,axis,dx,dy);
                if support!=""&&p[1]>base+8{continue}
                if !(0..2).all(|i|[0,4].into_iter().all(|j|id(h,l,add(p,axis,i,j)).as_deref()==Some(OBSIDIAN))){continue}
                if ![-1,2].into_iter().all(|i|(1..=3).all(|j|id(h,l,add(p,axis,i,j)).as_deref()==Some(OBSIDIAN))){continue}
                if !(0..2).all(|i|(1..=3).all(|j|id(h,l,add(p,axis,i,j)).is_some_and(|k|air(&k)||k==LIT||k=="minecraft:fire"))){continue}
                if support!=""&&!(0..2).any(|i|id(h,l,add(p,axis,i,-1)).as_deref()==Some(support)){continue}
                return Some((add(p,axis,0,1),axis))
            }
        }
    }
    None
}
fn array(data:&Compound,key:&str)->Option<Vec<i32>>{
    if let Some(Tag::IntArray(v))=data.get(&key.into()){Some(v.clone())}else{None}
}
fn named(dim:i32)->&'static str{match dim{1=>UNDER,2=>NETHER,_=>OVER}}
fn travel(h:&mut dyn ServerHost,p:PlayerRef,src:i32,dst:i32,from:[i32;3],axis:usize)->bool{
    let Some(mut data)=p.persistent_data(h)else{return false};
    if array(&data,TRANSIT).is_some(){return false}
    let out=matches!((src,dst),(0,1)|(1,2));
    let from_v=[from[0],from[1],from[2],axis as i32];
    let mut dst_axis=axis;
    let saved=match (src,dst){
        (0,1)|(1,2)=>{
            data.insert((if dst==1{RETURN_OVER}else{RETURN_UNDER}).into(),Tag::IntArray(from_v.to_vec()));
            array(&data,exit_key(dst)).filter(|v|v.len()==8&&v[..4]==from_v).map(|v|v[4..].to_vec())
        },
        (1,0)=>array(&data,RETURN_OVER),
        (2,1)=>array(&data,RETURN_UNDER),
        _=>return false,
    };
    let spot=if let Some(v)=saved.filter(|v|matches!(v.len(),3|4)){
        if v.len()==4{dst_axis=if v[3]==2{2}else{0};}
        [v[0],v[1],v[2]]
    }else{
        match (src,dst){
            (1,2)=>[from[0].div_euclid(8),64,from[2].div_euclid(8)],
            (2,1)=>[from[0].saturating_mul(8),45,from[2].saturating_mul(8)],
            (_,1)=>[from[0],45,from[2]],
            _=>[from[0],64,from[2]],
        }
    };
    if spot[0].unsigned_abs()>29_999_900||spot[2].unsigned_abs()>29_999_900{return false}
    // Wait just above the closed ceiling, not in its bedrock.
    let roof=if dst==2{250.0}else{322.0};
    data.insert(TRANSIT.into(),Tag::IntArray(vec![src,dst,from[0],from[1],from[2],spot[0],spot[1],spot[2],0,axis as i32,dst_axis as i32,i32::from(out)]));
    if p.set_persistent_data(h,data.clone()).is_err(){return false}
    mark_transit(p.uuid(),true);
    let _=p.entity().set_velocity(h,[0.;3]);
    if p.entity().teleport_to_level(h,named(dst),[spot[0] as f64+0.5,roof,spot[2] as f64+0.5],None){return true}
    data.remove(&TRANSIT.into());let _=p.set_persistent_data(h,data);
    false
}
fn safe(h:&dyn Host,l:LevelRef,p:[i32;3])->bool{
    let [x,y,z]=p;
    if !id(h,l,p).is_some_and(|v|air(&v))||!id(h,l,[x,y+1,z]).is_some_and(|v|air(&v)){return false}
    let below=[x,y-1,z];
    l.block_face_sturdy(h,below,BlockFace::Up,SupportType::Full)==Some(true)&&
       id(h,l,below).is_some_and(|v|!matches!(v.as_str(),"minecraft:magma_block"|"minecraft:campfire"|"minecraft:soul_campfire"|"mite:mantle"))
}
fn across(mut p:[i32;3],axis:usize,offset:i32)->[i32;3]{p[2-axis]+=offset;p}
fn landing(h:&dyn Host,l:LevelRef,root:[i32;3],axis:usize)->Option<[i32;3]>{
    if frame(h,l,add(root,axis,0,-1),"",0)!=Some((root,axis))
       ||id(h,l,root).as_deref()!=Some(LIT){return None}
    for side in [1,-1,2,-2]{
        for i in 0..2{
            let p=across(add(root,axis,i,0),axis,side);
            if safe(h,l,p){return Some(p)}
        }
    }
    None
}
fn natural(k:&str)->bool{
    air(k)||matches!(k,"minecraft:stone"|"minecraft:deepslate"|"minecraft:netherrack"|
        "minecraft:tuff"|"minecraft:andesite"|"minecraft:diorite"|"minecraft:granite"|"minecraft:basalt"|"minecraft:blackstone")
}
fn create_return(h:&mut dyn ServerHost,l:LevelRef,root:[i32;3],axis:usize)->Option<[i32;3]>{
    let portal=h.block_state_id(if axis==0{"minecraft:nether_portal[axis=x]"}else{"minecraft:nether_portal[axis=z]"})?;
    let obs=h.block_state_id(OBSIDIAN)?;
    let air_state=h.block_state_id("minecraft:air")?;
    let mut desired=std::collections::BTreeMap::new();
    for x in -1..=2 { for y in -1..=3{
        let rim=x==-1||x==2||y==-1||y==3;
        desired.insert(add(root,axis,x,y),if rim{(OBSIDIAN,obs)}else{(LIT,portal)});
    }}
    for w in 1..=2 {for x in 0..=1 {
        let floor=across(add(root,axis,x,-1),axis,w);
        let old=id(h,l,floor)?;
        if air(&old){desired.insert(floor,(OBSIDIAN,obs));}
        else if !natural(&old)||l.block_face_sturdy(h,floor,BlockFace::Up,SupportType::Full)!=Some(true){return None}
        for y in 0..=2{desired.insert(across(add(root,axis,x,y),axis,w),("minecraft:air",air_state));}
    }}
    let mut planned=Vec::with_capacity(desired.len());
    for (pos,(need,value)) in desired{
        let before=l.block_state(h,pos)?;
        let key=before.block().id(h);
        if key==need||(need=="minecraft:air"&&air(&key)){continue}
        if !natural(&key){return None} // no containers, structures, lava or bedrock edits
        planned.push((pos,before,value,need==LIT));
    }
    planned.sort_by_key(|row|row.3); // complete rim/landing before placing portal cells
    let mut applied=Vec::new();
    for (pos,old,new,_) in planned{
        if l.set_block(h,pos,new,BlockUpdateFlags::CLIENTS).ok()!=Some(true){
            for (p,s) in applied.into_iter().rev(){let _=l.set_block(h,p,s,BlockUpdateFlags::CLIENTS);}
            return None
        }
        applied.push((pos,old));
    }
    let at=across(root,axis,1);
    if safe(h,l,at){return Some(at)}
    for (p,s) in applied.into_iter().rev(){let _=l.set_block(h,p,s,BlockUpdateFlags::CLIENTS);}
    None
}
/// 每个玩家是否“确定没有待落地的传送记录”。land() 原本每 tick 都要克隆一次
/// PersistentData 才能发现没有 TRANSIT；这里缓存结论：只有发起传送或记录还在时才读档。
static TRANSIT_STATE:Mutex<Option<BTreeMap<u128,bool>>>=Mutex::new(None);
fn mark_transit(uuid:u128,pending:bool){
    if let Ok(mut g)=TRANSIT_STATE.lock(){
        let m=g.get_or_insert_with(BTreeMap::new);
        if m.len()>1024{m.clear();}
        m.insert(uuid,pending);
    }
}
fn transit_marked(uuid:u128)->Option<bool>{
    TRANSIT_STATE.lock().ok().and_then(|g|g.as_ref().and_then(|m|m.get(&uuid).copied()))
}
pub fn land(h:&mut dyn ServerHost,p:PlayerRef){
    let uuid=p.uuid();
    if transit_marked(uuid)==Some(false){return}
    let pending=land_pending(h,p);
    if let Some(v)=pending{mark_transit(uuid,v)}
}
/// 返回 Some(true)=仍有待落地记录，Some(false)=没有记录，None=本 tick 无法判断。
fn land_pending(h:&mut dyn ServerHost,p:PlayerRef)->Option<bool>{
    if !matches!(h.dimension().to_string().as_str(),OVER|UNDER|NETHER){return None}
    let Some(mut data)=p.persistent_data(h)else{return None};
    let Some(t)=array(&data,TRANSIT)else{return Some(false)};
    if !matches!(t.len(),9|12){return Some(false)}
    let Some(l)=p.level(h)else{return None};
    let current=h.dimension().to_string();
    if current!=named(t[1]){
        // A request can be queued before the player leaves its source.
        // Allow the engine time to open the target without clearing the record.
        let kept=current==named(t[0])&&t[8]<320;
        if kept{
            let mut next=t;next[8]+=1;data.insert(TRANSIT.into(),Tag::IntArray(next));
        }else{data.remove(&TRANSIT.into());}
        let _=p.set_persistent_data(h,data);
        return Some(kept)
    }
    let _=p.entity().set_velocity(h,[0.;3]);
    let _=p.entity().reset_fall_distance(h);
    let [x,z]=[t[5],t[7]];
    let (lo,hi)=if t[1]==2{(6,116)}else{(-60,310)};
    let by=t[6].clamp(lo,hi);
    if t[8]%8==0&&id(h,l,[x,by,z]).is_some(){
        let src_axis=if t.get(9)==Some(&2){2}else{0};
        let axis=if t.get(10)==Some(&2){2}else{0};
        let outbound=t.get(11)==Some(&1);
        let mut dest=landing(h,l,[x,by,z],axis);
        let mut link=dest.map(|_|[x,by,z]);
        if outbound&&dest.is_none(){
            'sites:for shift_y in [0,8,-8,16,-16,24,-24]{
                let yy=by+shift_y;
                if !(lo..=hi-3).contains(&yy){continue}
                for [ox,oz] in [[0,0],[4,0],[-4,0],[0,4],[0,-4]]{
                    let root=[x+ox,yy,z+oz];
                    if let Some(at)=create_return(h,l,root,axis){dest=Some(at);link=Some(root);break 'sites}
                }
            }
        }
        if outbound{
            // Never strand a traveler again: land only if a return frame exists.
            if let (Some(at),Some(root))=(dest,link){
                if p.entity().teleport_to(h,[at[0] as f64+0.5,at[1] as f64,at[2] as f64+0.5],None){
                    data.insert(exit_key(t[1]).into(),Tag::IntArray(vec![t[2],t[3],t[4],src_axis as i32,root[0],root[1],root[2],axis as i32]));
                    data.remove(&TRANSIT.into());let _=p.set_persistent_data(h,data);
                    let _=p.action_bar(h,Text::literal("回程门已连通，走进紫色门即可返回"));
                    return Some(false)
                }
            }
        }else{
            if dest.is_none(){for off in 0..=30 {
                for yy in [by+off,by-off] {
                    if !(lo..=hi).contains(&yy){continue}
                    for [ox,oz] in [[0,0],[1,0],[-1,0],[0,1],[0,-1]]{
                        let q=[x+ox,yy,z+oz];
                        if safe(h,l,q){dest=Some(q);break}
                    }
                    if dest.is_some(){break}
                }
                if dest.is_some(){break}
            }}
            // When the target has no air pocket, only carve natural stone in
            // a two-block niche over safe natural ground; never edit a container.
            if dest.is_none() && t[1]!=0 {
                let plain=|k:&str|matches!(k,"minecraft:stone"|"minecraft:deepslate"|"minecraft:netherrack"|"minecraft:tuff");
                if [by-1,by,by+1].into_iter().all(|y|id(h,l,[x,y,z]).is_some_and(|k|plain(&k))){
                    if let Some(a)=h.block_state_id("minecraft:air"){
                        for y in [by,by+1] {let _=l.set_block(h,[x,y,z],a,BlockUpdateFlags::CLIENTS);}
                        if safe(h,l,[x,by,z]){dest=Some([x,by,z]);}
                    }
                }
            }
            if let Some([px,y,pz])=dest{
                if p.entity().teleport_to(h,[px as f64+0.5,y as f64,pz as f64+0.5],None){
                    data.remove(&TRANSIT.into());let _=p.set_persistent_data(h,data);return Some(false)
                }
            }
        }
    }
    if t[8]>=320 && t[8]%8==0{
        let axis=if t.get(9)==Some(&2){2}else{0};
        let at=across([t[2],t[3],t[4]],axis,1);
        if p.entity().teleport_to_level(h,named(t[0]),[at[0] as f64+0.5,at[1] as f64,at[2] as f64+0.5],None){
            data.remove(&TRANSIT.into());let _=p.set_persistent_data(h,data);
            let _=p.action_bar(h,Text::literal("没有找到安全出口，已退回入口"));
            return Some(false)
        }
    }
    let mut next=t;next[8]=if next[8]>=327{320}else{next[8]+1};data.insert(TRANSIT.into(),Tag::IntArray(next));
    let _=p.set_persistent_data(h,data);
    Some(true)
}
pub fn activate(h:&mut dyn ServerHost,e:&mut RightClickBlockEvent<'_>)->Flow{
    if !matches!(e.click.hand,Hand::Main){return Flow::Continue}
    let Some(p)=h.player(e.click.player)else{return Flow::Continue};
    let Some(l)=p.level(h)else{return Flow::Continue};
    if id(h,l,e.click.pos).as_deref()!=Some(OBSIDIAN){return Flow::Continue}
    let Some(held)=h.living(p.entity()).and_then(|r|r.hand_item(h,Hand::Main))else{return Flow::Continue};
    if held.item().id(h)!="minecraft:flint_and_steel"{return Flow::Continue}
    let current=h.dimension().to_string();
    let base=if current==NETHER{0}else{-64};
    let choice=route(h,l,&current,e.click.pos,base);
    // 任意位置搭建的普通 2×3 黑曜石传送门（不贴底部基岩/地幔）作为回城传送门：
    // 点亮后站入门中即可返回个人复活点（床/重生锚/spawnpoint），否则回世界出生点。
    let is_home=choice.is_none();
    let target_frame=choice.map(|(_,_,f)|f).or_else(||if is_home{frame(h,l,e.click.pos,"",i32::MIN)}else{None});
    let msg=if let Some((origin,axis))=target_frame{
        let target=if axis==0{"minecraft:nether_portal[axis=x]"}else{"minecraft:nether_portal[axis=z]"};
        let mut lit=false;
        if let Some(state)=h.block_state_id(target){
            lit=true;
            for x in 0..2{for y in 0..3{
                let at=add(origin,axis,x,y);
                if id(h,l,at).as_deref()!=Some(LIT)&&l.set_block(h,at,state,BlockUpdateFlags::CLIENTS).ok()!=Some(true){lit=false;}
            }}
        }
        if lit{if is_home{"回城传送门已点亮，站进门里即可返回复活点"}else{"门已点亮，站进门里即可传送"}}else{"未能点亮传送门"}
    }else{
        match current.as_str(){OVER=>"用黑曜石搭 2×3 门洞：普通门是回城传送门，底框贴底部基岩则通往地下世界",
            UNDER=>"去下界：底框贴地幔；回主世界：在地底较高处搭门；普通门可回城",
            _=>"用黑曜石搭 2×3 门洞"}
    };
    let _=p.action_bar(h,Text::literal(msg));
    *e.cancellation_result=InteractionResult::Consume;
    Flow::Cancel
}

fn route(h:&dyn Host,l:LevelRef,current:&str,on:[i32;3],base:i32)->Option<(i32,i32,([i32;3],usize))>{
    match current{
        OVER=>frame(h,l,on,BEDROCK,base).map(|f|(0,1,f)),
        UNDER=>frame(h,l,on,MANTLE,base).map(|f|(1,2,f))
             .or_else(||if on[1]>base+13{frame(h,l,on,"",base).map(|f|(1,0,f))}else{None}),
        NETHER=>frame(h,l,on,"",base).map(|f|(2,1,f)),
        _=>None,
    }
}
type Wait=(String,[i32;3],i64);
static WAIT:std::sync::Mutex<std::collections::BTreeMap<u128,Wait>>=std::sync::Mutex::new(std::collections::BTreeMap::new());
pub fn walk(h:&mut dyn ServerHost,p:PlayerRef){
    let dim=h.dimension().to_string();
    if !matches!(dim.as_str(),OVER|UNDER|NETHER){return}
    let Some(l)=p.level(h)else{return};
    let Some(pos)=p.entity().block_position(h)else{return};
    let in_portal=id(h,l,pos).as_deref()==Some(LIT);
    if !in_portal{
        if let Ok(mut m)=WAIT.lock(){m.remove(&p.uuid());}
        return
    }
    let now=l.game_time(h).unwrap_or(0);
    let ready=if let Ok(mut m)=WAIT.lock(){
        if m.len()>1024 {m.clear();}
        let slot=m.entry(p.uuid()).or_insert_with(||(dim.clone(),pos,now));
        if slot.0!=dim||slot.1!=pos||slot.2>now{*slot=(dim.clone(),pos,now);}
        if now.saturating_sub(slot.2)>=30{m.remove(&p.uuid());true}else{false}
    }else{false};
    if !ready{return}
    let base=if dim==NETHER{0}else{-64};
    // Find the bottom edge under the player's portal cell and recheck all
    // obsidian and the support. Old or broken frames cannot bypass routing.
    for dy in 1..=3{
        let on=[pos[0],pos[1]-dy,pos[2]];
        if id(h,l,on).as_deref()==Some(OBSIDIAN){
            if let Some((src,dst,(root,axis)))=route(h,l,&dim,on,base){
                let _=travel(h,p,src,dst,root,axis);
            }else if frame(h,l,on,"",i32::MIN).is_some(){
                home_teleport(h,p);
            }
            break
        }
    }
}
pub fn home_teleport(h:&mut dyn ServerHost,p:PlayerRef)->bool{
    let cur=h.dimension().to_string();
    let (dim,pos)=match p.respawn_config(h){
        Some(Some(cfg))=>{
            let q=cfg.position.pos();
            (cfg.position.dimension().to_string(),[q.x,q.y,q.z])
        },
        Some(None)=>{
            let Some(ow)=h.level(OVER)else{return false};
            let Some(rd)=ow.respawn_data(h)else{return false};
            (OVER.to_string(),rd.pos)
        },
        None=>return false,
    };
    let at=[pos[0] as f64+0.5,pos[1] as f64,pos[2] as f64+0.5];
    let _=p.entity().set_velocity(h,[0.;3]);
    let _=p.entity().reset_fall_distance(h);
    let ok=if dim==cur{
        p.entity().teleport_to(h,at,None)
    }else{
        p.entity().teleport_to_level(h,&dim,at,None)
    };
    if ok{let _=p.action_bar(h,Text::literal("回城传送门：已返回复活点"));}
    ok
}
/// Block old vanilla shortcuts (including portals lit before installing).
pub fn vanilla(h:&mut dyn ServerHost,e:&mut EntityTravelToDimensionEvent<'_>)->Flow{
    if e.cause=="nether_portal"&&matches!(h.dimension().to_string().as_str(),OVER|UNDER|NETHER){Flow::Cancel}else{Flow::Continue}
}
