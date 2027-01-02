// Blood-moon crop disease: sparse per-chunk persistent state. No player scans,
// no custom block IDs, no replacement of vanilla farming block states.
use mod_api::*;
use crate::restoration_rules as rules;
const CROPS:[&str;4]=["minecraft:wheat","minecraft:carrots","minecraft:potatoes","minecraft:beetroots"];
static BLIGHT:AttachmentType<Vec<i32>>=AttachmentType{
    namespace:"mite",name:"crop_blight_v1",default:Vec::new,
    codec:Some(AttachmentCodec{
        encode:|marks|{let mut c=Compound::new();c.insert("positions".into(),Tag::IntArray(marks.clone()));Ok(c)},
        decode:|c:&Compound|match c.get(&"positions".into()){
            Some(Tag::IntArray(v)) if v.len()<=2048=>{let mut v=v.clone();v.sort_unstable();v.dedup();Ok(v)},
            _=>Err(AttachmentError::Decode)
        }
    }),copy_on_death:false,sync:false,
};
fn crop(id:&str)->bool{CROPS.contains(&id)}
fn record(store:&mut dyn AttachmentStore,pos:[i32;3])->bool{
    let (chunk,key)=rules::crop_key(pos);
    let Ok(existing)=BLIGHT.get_existing(store,Holder::Chunk(chunk))else{return false};
    let mut marks=existing.unwrap_or_default();
    if !rules::insert_mark(&mut marks,key){return marks.binary_search(&key).is_ok()}
    BLIGHT.set(store,Holder::Chunk(chunk),marks).is_ok()
}
fn marked(store:&mut dyn AttachmentStore,pos:[i32;3])->bool{
    let (chunk,key)=rules::crop_key(pos);
    // with_decoded intentionally does not decode a loaded attachment. Fall
    // back to get_existing on the first read so disease survives reload.
    match BLIGHT.with_decoded(store,Holder::Chunk(chunk),|marks|marks.map(|v|v.binary_search(&key).is_ok())){
        Ok(Some(value))=>value,
        Ok(None)=>BLIGHT.get_existing(store,Holder::Chunk(chunk)).ok().flatten().is_some_and(|v|v.binary_search(&key).is_ok()),
        Err(_)=>false
    }
}
fn cure(store:&mut dyn AttachmentStore,pos:[i32;3])->bool{
    let (chunk,key)=rules::crop_key(pos);
    let Ok(Some(mut marks))=BLIGHT.get_existing(store,Holder::Chunk(chunk))else{return false};
    if !rules::remove_mark(&mut marks,key){return false}
    if marks.is_empty(){BLIGHT.remove(store,Holder::Chunk(chunk)).is_ok()}
    else{BLIGHT.set(store,Holder::Chunk(chunk),marks).is_ok()}
}
pub fn grow(h:&mut dyn LevelRandomHost,e:&mut CropGrowPreEvent,blood:bool){
    if !matches!(e.dimension,LevelDimension::Overworld)||!matches!(*e.result,TriState::Default){return}
    let Some(id)=h.state_block(e.state)else{return};if !crop(id){return}
    let pos=[e.pos.x,e.pos.y,e.pos.z];
    if marked(h.attachments(),pos){*e.result=TriState::False;return}
    if !blood||h.brightness(LightLayer::Sky,pos)<15{return}
    if let Some(mut rng)=h.random(){
        if rng.next_int_bound(4)==Ok(0){
            *e.result=TriState::False;
            // If the host refuses storage, keep the former one-roll stop,
            // never change a crop to a broken state that can't be cured.
            let _=record(h.attachments(),pos);
        }
        let _=h.set_random(rng);
    }
}
struct CropPart;
#[mod_api::horizon_part]
impl BlockPart for CropPart{
    fn on_place(&self,h:&mut dyn LevelWriteHost,e:&mut OnPlaceEvent)->Flow{
        // Replanting or replacing with another crop clears disease; changing
        // age alone does not. Applies to command/automation placement too.
        if matches!(e.dimension,LevelDimension::Overworld)&&e.old.block()!=e.state.block(){
            let _=cure(h.attachments(),[e.pos.x,e.pos.y,e.pos.z]);
        }
        Flow::Continue
    }
}
pub fn register(r:&mut dyn Registrar){
    for id in CROPS{let key=r.block_key(id);r.block_part(key,CropPart);}
}
pub fn destroyed(h:&mut dyn ServerHost,e:&PlayerDestroyedBlockEvent){
    if h.dimension()=="minecraft:overworld"&&crop(&e.state.block().id(h)){
        let _=cure(h.attachments(),e.pos);
    }
}
pub fn meal(side:HostSide<'_>,e:&mut BonemealEvent<'_>)->Flow{
    let HostSide::Server(h)=side else{return Flow::Continue};
    if e.cancelled||!matches!(e.dimension,LevelDimension::Overworld)||!crop(&e.state.block().id(h)){return Flow::Continue}
    let Some(stack)=e.stack.as_ref().filter(|s|s.count()>0&&s.item().id(h)=="minecraft:bone_meal")else{return Flow::Continue};
    let pos=[e.pos.x,e.pos.y,e.pos.z];
    if !marked(h.attachments(),pos){return Flow::Continue}
    let player=e.player.and_then(|uuid|h.player(uuid));
    let creative=player.is_some_and(|p|p.game_mode(h)==Some(GameMode::Creative));
    let remaining=if creative{Some(stack.clone())}else{stack.clone().shrink(1)};
    if !cure(h.attachments(),pos){return Flow::Continue}
    *e.stack=remaining;
    e.successful=true;e.cancelled=true;
    if let Some(level)=h.level("minecraft:overworld"){let _=level.level_event(h,2005,pos,0);}
    if let Some(p)=player{
        let _=p.action_bar(h,Text::literal("作物枯病已治愈"));
        if let Ok(id)=Identifier::parse("mite:progress/plant_doctor"){let _=p.award_advancement(h,&id,Some("cure"));}
    }
    Flow::Cancel
}
pub fn inspect(h:&mut dyn ServerHost,e:&RightClickBlockEvent<'_>){
    if h.dimension()!="minecraft:overworld"{return}
    let Some(p)=h.player(e.click.player)else{return};
    let Some(l)=p.level(h)else{return};
    let Some(state)=l.block_state(h,e.click.pos)else{return};
    if !crop(&state.block().id(h)){return}
    if marked(h.attachments(),e.click.pos){
        let _=p.action_bar(h,Text::literal("作物感染枯病，可以用骨粉治愈"));
    }
}
