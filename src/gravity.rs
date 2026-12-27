//! 沙土类方块的重力：下方没有支撑时转为原版 FallingBlock 实体自然下落。
use mod_api::*;
use std::sync::Mutex;
const FALLING:&[&str]=&[
    "minecraft:sand","minecraft:red_sand","minecraft:gravel",
    "minecraft:dirt","minecraft:coarse_dirt","minecraft:rooted_dirt",
];
const DIMS:&[&str]=&["minecraft:overworld","mite:underworld","minecraft:the_nether","minecraft:the_end"];
static QUEUE:Mutex<Vec<((i32,i32,i32),String)>>=Mutex::new(Vec::new());
fn free_name(id:&str)->bool{
    matches!(id,
        "minecraft:air"|"minecraft:cave_air"|"minecraft:void_air"|
        "minecraft:water"|"minecraft:lava"|
        "minecraft:short_grass"|"minecraft:grass"|"minecraft:tall_grass"|"minecraft:fern"|"minecraft:large_fern"|
        "minecraft:dead_bush"|"minecraft:seagrass"|"minecraft:tall_seagrass"|"minecraft:fire"|"minecraft:soul_fire"|
        "minecraft:snow"|"minecraft:vine"|"minecraft:light"|"minecraft:structure_void")
}
struct FallingPart(BlockKey,&'static str);
#[mod_api::horizon_part]
impl BlockPart for FallingPart{
    fn neighbor_changed(&self,level:&mut dyn LevelTicksHost,_event:&mut NeighborChangedEvent){
        // 邻居变化（下方被挖开、侧向更新等）时安排一次方块 tick 检查支撑。
        let _=level.schedule_block_tick([_event.pos.x,_event.pos.y,_event.pos.z],self.0,1);
    }
    fn on_place(&self,level:&mut dyn LevelWriteHost,event:&mut OnPlaceEvent)->Flow{
        let _=level.schedule_block_tick([event.pos.x,event.pos.y,event.pos.z],self.0,1);
        Flow::Continue
    }
    fn tick_block(&self,level:&mut dyn LevelWriteHost,event:&mut TickBlockEvent)->Flow{
        let pos=[event.pos.x,event.pos.y,event.pos.z];
        let current=level.block_state(pos).and_then(|s|level.state_block(s).map(str::to_owned));
        if current.as_deref()!=Some(self.1){return Flow::Continue}
        let below=[pos[0],pos[1]-1,pos[2]];
        let free=level.block_state(below).and_then(|s|level.state_block(s).map(str::to_owned)).is_some_and(|id|free_name(&id));
        if !free{return Flow::Continue}
        let Some(air)=level.block_state_id("minecraft:air")else{return Flow::Continue};
        if level.set_block(pos,air,BlockUpdateFlags::CLIENTS|BlockUpdateFlags::NEIGHBORS){
            if let Ok(mut q)=QUEUE.lock(){
                if q.len()<1024{q.push(((pos[0],pos[1],pos[2]),self.1.to_owned()));}
            }
        }
        Flow::Cancel
    }
}
pub fn register(r:&mut dyn Registrar){
    for id in FALLING{
        let key=r.block_key(id);
        r.block_part(key,FallingPart(key,id));
    }
}
pub fn pump(h:&mut dyn ServerHost){
    let pending=QUEUE.lock().ok().map(|mut q|std::mem::take(&mut *q)).unwrap_or_default();
    for ((x,y,z),id) in pending{
        let mut best:Option<(f64,&'static str)>=None;
        for &dim in DIMS{
            let Some(l)=h.level(dim)else{continue};
            let Some(players)=l.online_players(h)else{continue};
            for p in players{
                let Some([px,py,pz])=p.entity().position(h)else{continue};
                let d=(px-(x as f64+0.5)).powi(2)+(py-y as f64).powi(2)+(pz-(z as f64+0.5)).powi(2);
                if best.is_none_or(|(bd,_)|d<bd){best=Some((d,dim));}
            }
        }
        let Some((_,dim))=best else{continue};
        let mut n=Compound::new();
        n.insert("BlockState".into(),Tag::String(id.as_str().into()));
        n.insert("Time".into(),Tag::Int(0));
        n.insert("DropItem".into(),Tag::Byte(1));
        let fx=x as f64+0.5;let fy=y as f64;let fz=z as f64+0.5;
        n.insert("Pos".into(),Tag::List(vec![
            Tag::Double(fx.to_bits()),Tag::Double(fy.to_bits()),Tag::Double(fz.to_bits())]));
        n.insert("Motion".into(),Tag::List(vec![
            Tag::Double(0f64.to_bits()),Tag::Double(0f64.to_bits()),Tag::Double(0f64.to_bits())]));
        let _=h.summon(dim,"minecraft:falling_block",[fx,fy,fz],n);
    }
}
