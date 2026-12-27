use mod_api::*;
use crate::heat::{self,HeatState,Work};
const ID: &str="mite:furnace_vibranium";
const FURNACES:[(&str,&str,&str,u8);7]=[
    ("furnace_vibranium",ID,"振金熔炉",5),
    ("furnace_netherrack","mite:furnace_netherrack","下界岩熔炉",4),
    ("furnace_clay","mite:furnace_clay","黏土炉",1),
    ("furnace_hardened_clay","mite:furnace_hardened_clay","陶瓦炉",1),
    ("furnace_sandstone","mite:furnace_sandstone","砂岩炉",1),
    ("furnace_cobblestone","mite:furnace_cobblestone","圆石熔炉",2),
    ("furnace_obsidian","mite:furnace_obsidian","黑曜石熔炉",3),
];
fn furnace(id:&str)->Option<&'static (&'static str,&'static str,&'static str,u8)>{
    FURNACES.iter().find(|f|f.1==id)
}
const INPUT:usize=0;
const FUEL:usize=1;
const OUTPUT:usize=2;

pub fn register(r:&mut dyn Registrar) {
    for (short,id,_,_) in FURNACES {
        let kind=r.block_entity_type(short).blocks(&[short]).build();
        r.block_entity_part(&kind,Furnace).expect("mite furnace block entity");
        let block=r.block_key(id);
        let faces=[vec![OUTPUT],vec![INPUT],vec![FUEL],vec![FUEL],vec![FUEL],vec![FUEL]];
        r.block_container(&block,ModContainer{slots:3,faces,inputs:vec![INPUT,FUEL],outputs:vec![OUTPUT],menu:Some(id.into()),facing:None});
        r.menu_part(id,FurnaceSlots);
    }
}
pub fn open(h:&mut dyn ServerHost,e:&mut RightClickBlockEvent<'_>)->Flow {
    if !matches!(e.click.hand,Hand::Main){return Flow::Continue}
    let Some(p)=h.player(e.click.player) else {return Flow::Continue};
    let Some(l)=p.level(h) else {return Flow::Continue};
    if !l.block_state(h,e.click.pos).is_some_and(|s|furnace(&s.block().id(h)).is_some()){return Flow::Continue}
    let Some(ent)=h.block_entity(l,e.click.pos) else {return Flow::Continue};
    if p.entity().is_shift_key_down(h)==Some(true){return Flow::Continue}
    if p.open_menu(h,ent).ok()!=Some(true){return Flow::Continue}
    *e.cancellation_result=InteractionResult::Consume;
    Flow::Cancel
}
fn int(data:&Compound,key:&str)->u32{
    match data.get(&key.into()) {Some(Tag::Int(n))=>(*n).max(0) as u32,_=>0}
}
fn set(data:&mut Compound,key:&str,v:u32){data.insert(key.into(),Tag::Int(v.min(i32::MAX as u32) as i32));}
fn string(data:&Compound,key:&str)->String{
    match data.get(&key.into()) {Some(Tag::String(x))=>x.to_string_lossy(),_=>String::new()}
}
const WOODS:[&str;12]=["oak","spruce","birch","jungle","acacia","dark_oak","mangrove","cherry","pale_oak","bamboo","crimson","warped"];
fn wood_fuel(id:&str)->Option<u32>{
    let p=id.strip_prefix("minecraft:")?;
    for wood in WOODS{
        let Some(stem)=p.strip_prefix(wood).and_then(|x|x.strip_prefix('_')) else{continue};
        let ticks=match stem{
            "planks"|"log"|"wood"|"stem"|"hyphae"|"stairs"|"fence"|"fence_gate"|"pressure_plate"|"mosaic"|"mosaic_stairs"|"mosaic_slab"=>300,
            "slab"=>150,
            "sapling"|"button"|"sign"|"hanging_sign"|"bamboo_sapling"=>100,
            "trapdoor"|"door"=>200,
            "boat"|"chest_boat"|"raft"|"chest_raft"=>1_200,
            _=>return None,
        };
        return Some(ticks);
    }
    Some(match p{
        "bowl"=>200,
        "stick"|"dead_bush"|"ladder"|"bow"|"fishing_rod"|"scaffolding"|"bamboo"=>100,
        "wooden_pickaxe"|"wooden_axe"|"wooden_shovel"|"wooden_hoe"|"wooden_sword"=>200,
        "wool"=>100,"carpet"=>67,
        "chest"|"trapped_chest"|"crafting_table"|"barrel"|"composter"|"lectern"|"bookshelf"|"chiseled_bookshelf"=>300,
        _=>return None,
    })
}
fn extension_fuel(id:&str)->Option<heat::Fuel>{
    match id {
        "mite:blaze_coal"=>Some(heat::BLAZE_COAL),
        "minecraft:coal"=>Some(heat::Fuel{heat:2,ticks:1_600}),
        "minecraft:charcoal"=>Some(heat::Fuel{heat:1,ticks:1_600}),
        "minecraft:lava_bucket"=>Some(heat::Fuel{heat:3,ticks:3_200}),
        id if crate::buckets::is_lava_bucket(id)=>Some(heat::Fuel{heat:3,ticks:3_200}),
        "minecraft:blaze_rod"=>Some(heat::Fuel{heat:4,ticks:2_400}),
        "minecraft:coal_block"=>Some(heat::Fuel{heat:2,ticks:16_000}),
        _=>wood_fuel(id).map(|ticks|heat::Fuel{heat:1,ticks}),
    }
}
fn result(h:&dyn Host,s:&ItemStack,kind:&str)->Option<(Work,ItemStack)>{
    let input=s.item().id(h);
    let cap=furnace(kind)?.3;
    let (output,required,base_ticks)=match input.as_str() {
        "minecraft:coal_block" if kind==ID=>("mite:diamond_chunk",5,heat::COAL_BLOCK_BASE_TICKS),
        "mite:silver_ore"|"mite:deepslate_silver_ore"=>("mite:silver_ingot",2,500),
        "mite:mithril_ore"|"mite:deepslate_mithril_ore"|"mite:raw_mithril"=>("mite:mithril_ingot",3,800),
        "mite:adamantium_ore"|"mite:deepslate_adamantium_ore"|"mite:raw_adamantium"=>("mite:adamantium_ingot",4,1000),
        "minecraft:ancient_debris"=>("minecraft:netherite_scrap",4,800),
        "minecraft:raw_iron"|"minecraft:iron_ore"|"minecraft:deepslate_iron_ore"=>("minecraft:iron_ingot",2,400),
        "minecraft:raw_copper"|"minecraft:copper_ore"|"minecraft:deepslate_copper_ore"=>("minecraft:copper_ingot",2,400),
        "minecraft:raw_gold"|"minecraft:gold_ore"|"minecraft:deepslate_gold_ore"|"minecraft:nether_gold_ore"=>("minecraft:gold_ingot",2,400),
        "minecraft:coal_ore"|"minecraft:deepslate_coal_ore"=>("minecraft:coal",2,200),
        "minecraft:nether_quartz_ore"=>("minecraft:quartz",2,200),
        "minecraft:clay_ball"=>("minecraft:brick",1,200),
        "minecraft:clay"=>("minecraft:terracotta",1,200),
        "minecraft:sand"|"minecraft:red_sand"=>("minecraft:glass",1,200),
        "minecraft:cobblestone"=>("minecraft:stone",2,200),
        "minecraft:beef"=>("minecraft:cooked_beef",1,200),
        "minecraft:porkchop"=>("minecraft:cooked_porkchop",1,200),
        "minecraft:chicken"=>("minecraft:cooked_chicken",1,200),
        "minecraft:mutton"=>("minecraft:cooked_mutton",1,200),
        "minecraft:rabbit"=>("minecraft:cooked_rabbit",1,200),
        "minecraft:cod"=>("minecraft:cooked_cod",1,200),
        "minecraft:salmon"=>("minecraft:cooked_salmon",1,200),
        "minecraft:potato"=>("minecraft:baked_potato",1,200),
        _=>return None,
    };
    if required>cap{return None}
    let out=ItemStack::new(h.item_key(&Identifier::parse(output).ok()?)?,1)?;
    Some((Work{required,base_ticks},out))
}
fn usable_fuel(kind:&str,id:&str)->Option<heat::Fuel>{
    let cap=furnace(kind)?.3;
    extension_fuel(id).map(|mut f|{f.heat=f.heat.min(cap);f})
}
// The original checks the block directly in front of the furnace, not its top.
fn face_obstructed(h:&dyn ServerHost,p:[i32;3])->bool{
    let Some(level)=h.level(&h.dimension().to_string()) else {return false};
    let Some(state)=level.block_state(h,p) else {return false};
    let metadata=h.block_states();
    let Ok(Some(facing))=state.property(&metadata,"facing") else {return false};
    let [x,y,z]=p;
    let (front,towards_furnace)=match facing {
        "north"=>([x,y,z.saturating_sub(1)],BlockFace::South),
        "south"=>([x,y,z.saturating_add(1)],BlockFace::North),
        "west"=>([x.saturating_sub(1),y,z],BlockFace::East),
        "east"=>([x.saturating_add(1),y,z],BlockFace::West),
        _=>return false
    };
    let flooded=level.fluid_state(h,front).is_some_and(|f|!f.is_empty() &&
        h.fluid_in_tag(&f.fluid.id(h),"minecraft:water")==Some(true));
    flooded || level.block_face_sturdy(h,front,towards_furnace,SupportType::Full)==Some(true)
}
fn can_accept(h:&dyn Host,out:&ItemStack,slot:&Option<ItemStack>)->bool{
    let max=h.max_stack_size(out.item()).unwrap_or(0);
    slot.as_ref().map_or(max>=out.count(),|s|s.is_stackable_with(out)&&s.count().saturating_add(out.count())<=max)
}
struct FurnaceSlots;
#[mod_api::horizon_part]
impl MenuPart for FurnaceSlots {
    fn menu_slot_rules(&self,h:&dyn Host,e:&mut MenuSlotRulesEvent<'_>){
        if !e.may_place{return}
        match e.slot {
            INPUT=>e.may_place=result(h,e.stack,e.menu).is_some(),
            FUEL=>e.may_place=usable_fuel(e.menu,&e.stack.item().id(h)).is_some(),
            OUTPUT=>e.may_place=false,
            _=>{}
        }
    }
}
struct Furnace;
#[mod_api::horizon_part]
impl BlockPart for Furnace {}
#[mod_api::horizon_part]
impl BlockEntityPart for Furnace {
    fn block_entity_ticks(&self,_:&dyn Host,e:&mut BlockEntityTicksEvent<'_>){e.ticks=true;}
    fn screen(&self,_:&dyn Host,_:&mut ScreenEvent<'_>)->Option<Screen>{
        Some(Screen{width:176.,height:166.,slots:vec![Some(ScreenSlot{position:[56.,17.],no_item_icon:None}),Some(ScreenSlot{position:[56.,53.],no_item_icon:None}),Some(ScreenSlot{position:[116.,35.],no_item_icon:None})],
            inventory_x:8.,inventory_y:84.,own_background:true,own_labels:true,..Default::default()})
    }
    fn screen_draw(&self,h:&dyn ClientHost,e:&mut ScreenDrawEvent<'_>){
        let [x,y]=e.origin;
        // 与工作台一致：直接使用原版熔炉 GUI 贴图，槽位、燃烧火焰与进度箭头保持原版布局。
        let bg=e.draw.sprite("gui/container/furnace",[0.,0.,176.,166.],[x,y,176.,166.],None)
            || e.draw.sprite("gui/sprites/container/furnace",[0.,0.,176.,166.],[x,y,176.,166.],None);
        if !bg{
            e.draw.fill([x,y,176.,166.],0xffc6c6c6);
            for [sx,sy] in [[56.,17.],[56.,53.],[116.,35.]] {e.draw.fill([x+sx-1.,y+sy-1.,18.,18.],0xff777777);}
        }
        let title_key=if e.block.starts_with("mite:"){format!("block.{}",e.block)}else{format!("block.minecraft.{}",e.block)};
        let title=h.translate(&title_key).unwrap_or_else(||furnace(e.block).map_or("贝爷熔炉",|f|f.2).to_owned());
        e.draw.text(&title,[x+8.,y+6.],0xff404040,false);
        let inv=h.translate("container.inventory").unwrap_or_else(||"物品栏".to_owned());
        e.draw.text(&inv,[x+8.,y+73.],0xff404040,false);
        let fill=e.data.first().copied().unwrap_or(0).clamp(0,24) as f32;
        let burn=e.data.get(1).copied().unwrap_or(0).clamp(0,13) as f32;
        if fill>0. {
            // 原版熔炉进度箭头贴图。
            if !e.draw.sprite("gui/sprites/container/furnace/burn_progress",[0.,0.,fill,16.],[x+79.,y+34.,fill,16.],None){
                e.draw.fill([x+80.,y+40.,fill,4.],0xffd98a32);
            }
        }
        if burn>0. {
            // 原版火焰贴图自下而上点亮。
            let h=burn+1.;
            let sy=y+36.+14.-h;
            if !e.draw.sprite("gui/sprites/container/furnace/lit_progress",[0.,14.-h,14.,h],[x+56.,sy,14.,h],None){
                e.draw.fill([x+57.,sy,12.,h],0xffe78a27);
            }
        }
        let heat=e.data.get(2).copied().unwrap_or(0);
        let need=e.data.get(3).copied().unwrap_or(0);
        e.draw.text(&if need>0{format!("热值 {heat}（需{need}）")}else{format!("热值 {heat}")},[x+94.,y+56.],0xff404040,false);
    }
    fn block_entity_tick(&self,h:&mut dyn ServerHost,e:&mut BlockEntityTickEvent<'_>){
        *e.reply=BlockEntityTickReply::Unchanged;
        if e.entity.items.len()!=3{return}
        let mut n=e.entity.nbt.clone();
        let mut items=e.entity.items.clone();
        let mut state=HeatState{fuel:int(&n,"mite_burn").min(16_000),heat:int(&n,"mite_heat").min(5) as u8,progress:int(&n,"mite_cook").min(20_000)};
        let current=items[INPUT].as_ref().map(|s|s.item().id(h)).unwrap_or_default();
        if string(&n,"mite_input")!=current {
            state.progress=0;
            n.insert("mite_input".into(),Tag::String(current.as_str().into()));
        }
        let kind=e.entity.id().to_owned();
        let candidate=items[INPUT].as_ref().and_then(|s|result(h,s,&kind))
            .filter(|(_,s)|can_accept(h,s,&items[OUTPUT]));
        let work=candidate.as_ref().map(|(w,_)|*w);
        let fuel=items[FUEL].as_ref().and_then(|s|{
            let id=s.item().id(h);
            if (id=="minecraft:lava_bucket"||crate::buckets::is_lava_bucket(&id))&&s.count()!=1{return None}
            usable_fuel(&kind,&id)
        });
        let obstructed=(state.fuel>0 || work.is_some()) && face_obstructed(h,e.pos);
        let effect=heat::tick(&mut state,work,fuel,obstructed);
        if effect.consume_fuel {
            let Some(old)=items[FUEL].take() else{return};
            let old_id=old.item().id(h);
            if old_id=="minecraft:lava_bucket"||crate::buckets::is_lava_bucket(&old_id) {
                let empty_id=if old_id=="minecraft:lava_bucket"{"minecraft:bucket".to_owned()}else{crate::buckets::empty_of(&old_id).unwrap_or_else(||"minecraft:bucket".to_owned())};
                let Ok(id)=Identifier::parse(&empty_id) else {return};
                let Some(bucket)=h.item_key(&id).and_then(|k|ItemStack::new(k,1))else{return};
                items[FUEL]=Some(bucket);
            }else{items[FUEL]=old.shrink(1);}

        }
        if effect.smelt_one {
            let Some((_,out))=candidate else{return};
            let Some(old)=items[INPUT].take() else{return};
            let mut target=items[OUTPUT].take().unwrap_or_else(||out.clone());
            if e.entity.items[OUTPUT].is_some() && target.set_count(target.count().saturating_add(out.count())).is_err(){return}
            items[OUTPUT]=Some(target);
            items[INPUT]=old.shrink(1);
        }
        set(&mut n,"mite_burn",state.fuel);
        set(&mut n,"mite_heat",state.heat.into());
        set(&mut n,"mite_cook",state.progress);
        let cap=work.map_or(1,|w|(w.base_ticks/u32::from(state.heat.max(1))).max(1));
        let data=vec![(24*state.progress/cap) as i32,(13*state.fuel/heat::BLAZE_COAL_TICKS).min(13) as i32,i32::from(state.heat),work.map_or(0,|w|i32::from(w.required))];
        if n!=e.entity.nbt||items!=e.entity.items||data!=e.entity.data{
            e.entity.nbt=n;e.entity.items=items;e.entity.data=data;*e.reply=BlockEntityTickReply::Changed;
        }
    }
}
