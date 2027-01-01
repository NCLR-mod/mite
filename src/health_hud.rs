//! 自定义生命/饱食 HUD：饱食格数读取 NCLR 同步的真实 FoodRules，不自行伪造上限。
//! 生命上限扩到
//! 40 点（20 颗心）时同样由这里绘制多行心形、护甲、氧气与坐骑血条。
use mod_api::*;
use mod_api::client::hud_layout::{Blend,HeartKind};
use std::borrow::Cow;
use std::sync::Mutex;

#[derive(Clone,Copy)]
struct State{last_health:i32,display_health:i32,last_health_time:i64,health_blink_time:i64}
static STATE:Mutex<State>=Mutex::new(State{last_health:0,display_health:0,last_health_time:0,health_blink_time:0});

fn ceil(x:f32)->i32{x.ceil() as i32}
fn sprite(s:&'static str,x:i32,y:i32,w:i32,h:i32)->GuiDraw{
    GuiDraw::Sprite{sprite:Cow::Borrowed(s),x,y,w,h,region:None,color:0xFFFF_FFFF,blend:Blend::Textured}
}
fn rnd(seed:i64,bound:i32)->i32{
    if bound<=1{return 0;}
    let mut state=(seed as u64^0x5DEECE66D)&((1u64<<48)-1);
    let mut step=||{state=(state.wrapping_mul(0x5DEECE66D).wrapping_add(0xB))&((1u64<<48)-1);(state>>17) as i32};
    loop{let bits=step();let v=bits%bound;if bits.wrapping_sub(v).wrapping_add(bound-1)>=0{return v;}}
}
fn heart(kind:Option<HeartKind>,absorbing:bool,hardcore:bool,half:bool,blink:bool)->&'static str{
    let table:[&'static str;8]=match(kind,absorbing){
        (None,_)=>["hud/heart/container","hud/heart/container_blinking","hud/heart/container","hud/heart/container_blinking","hud/heart/container_hardcore","hud/heart/container_hardcore_blinking","hud/heart/container_hardcore","hud/heart/container_hardcore_blinking"],
        (_,true)=>["hud/heart/absorbing_full","hud/heart/absorbing_full_blinking","hud/heart/absorbing_half","hud/heart/absorbing_half_blinking","hud/heart/absorbing_hardcore_full","hud/heart/absorbing_hardcore_full_blinking","hud/heart/absorbing_hardcore_half","hud/heart/absorbing_hardcore_half_blinking"],
        (Some(HeartKind::Normal),_)=>["hud/heart/full","hud/heart/full_blinking","hud/heart/half","hud/heart/half_blinking","hud/heart/hardcore_full","hud/heart/hardcore_full_blinking","hud/heart/hardcore_half","hud/heart/hardcore_half_blinking"],
        (Some(HeartKind::Poisoned),_)=>["hud/heart/poisoned_full","hud/heart/poisoned_full_blinking","hud/heart/poisoned_half","hud/heart/poisoned_half_blinking","hud/heart/poisoned_hardcore_full","hud/heart/poisoned_hardcore_full_blinking","hud/heart/poisoned_hardcore_half","hud/heart/poisoned_hardcore_half_blinking"],
        (Some(HeartKind::Withered),_)=>["hud/heart/withered_full","hud/heart/withered_full_blinking","hud/heart/withered_half","hud/heart/withered_half_blinking","hud/heart/withered_hardcore_full","hud/heart/withered_hardcore_full_blinking","hud/heart/withered_hardcore_half","hud/heart/withered_hardcore_half_blinking"],
        (Some(HeartKind::Frozen),_)=>["hud/heart/frozen_full","hud/heart/frozen_full_blinking","hud/heart/frozen_half","hud/heart/frozen_half_blinking","hud/heart/frozen_hardcore_full","hud/heart/frozen_hardcore_full_blinking","hud/heart/frozen_hardcore_half","hud/heart/frozen_hardcore_half_blinking"],
    };
    table[usize::from(hardcore)*4+usize::from(half)*2+usize::from(blink)]
}

fn layout(i:&HealthInputs,food_icons:i32,food_points:i32,w:i32,h:i32)->Vec<GuiDraw>{
    let mut out=Vec::new();
    let tick=i64::from(i.tick);
    let current=ceil(i.health);
    let mut st=STATE.lock().unwrap_or_else(|e|e.into_inner());
    let blink=st.health_blink_time>tick && (st.health_blink_time-tick)/3%2==1;
    if current<st.last_health && i.damage_cooldown{st.last_health_time=i.millis;st.health_blink_time=tick+20;}
    else if current>st.last_health && i.damage_cooldown{st.last_health_time=i.millis;st.health_blink_time=tick+10;}
    if i.millis-st.last_health_time>1000{st.display_health=current;st.last_health_time=i.millis;}
    st.last_health=current;
    let old=st.display_health;
    drop(st);
    let (x_left,x_right,y_base)=(w/2-91,w/2+91,h-39);
    let max_health=i.max_health.max(old.max(current) as f32);
    let absorption=ceil(i.absorption);
    let rows=ceil((max_health+absorption as f32)/2.0/10.0);
    let row_height=(10-(rows-2)).max(3);
    let y_air=y_base-10;
    let offset_index=if i.regeneration{i.tick%ceil(max_health+5.0)}else{-1};
    if i.armor>0{
        let y=y_base-(rows-1)*row_height-10;
        for n in 0..10{
            let x=x_left+n*8;
            if n*2+1<i.armor{out.push(sprite("hud/armor_full",x,y,9,9));}
            if n*2+1==i.armor{out.push(sprite("hud/armor_half",x,y,9,9));}
            if n*2+1>i.armor{out.push(sprite("hud/armor_empty",x,y,9,9));}
        }
    }
    let containers=(max_health/2.0).ceil() as i32;
    let absorb_containers=(absorption as f32/2.0).ceil() as i32;
    for c in (0..containers+absorb_containers).rev(){
        let (row,column)=(c/10,c%10);
        let x=x_left+column*8;
        let mut y=y_base-row*row_height;
        if current+absorption<=4{y+=rnd(tick.wrapping_mul(312_871),2);}
        if c<containers && c==offset_index{y-=2;}
        out.push(sprite(heart(None,false,i.hardcore,false,blink),x,y,9,9));
        let halves=c*2;
        if c>=containers{
            let ah=halves-containers*2;
            if ah<absorption{
                let withered=i.kind==HeartKind::Withered;
                let name=heart(Some(i.kind),!withered,i.hardcore,ah+1==absorption,false);
                out.push(sprite(name,x,y,9,9));
            }
        }
        if blink && halves<old{
            let name=heart(Some(i.kind),false,i.hardcore,halves+1==old,true);
            out.push(sprite(name,x,y,9,9));
        }
        if halves<current{
            let name=heart(Some(i.kind),false,i.hardcore,halves+1==current,false);
            out.push(sprite(name,x,y,9,9));
        }
    }
    if i.vehicle_hearts==0{
        let icons=food_icons.clamp(1,10);
        let food=food_points.clamp(0,icons*2);
        let(empty,half,full)=if i.hunger{("hud/food_empty_hunger","hud/food_half_hunger","hud/food_full_hunger")}else{("hud/food_empty","hud/food_half","hud/food_full")};
        for n in 0..icons{
            let mut y=y_base;
            if i.saturation<=0.0 && i.tick%(food*3+1)==0{y+=rnd(tick.wrapping_mul(312_871),3)-1;}
            let x=x_right-n*8-9;
            out.push(sprite(empty,x,y,9,9));
            if n*2+1<food{out.push(sprite(full,x,y,9,9));}
            if n*2+1==food{out.push(sprite(half,x,y,9,9));}
        }
    }
    let max_air=i.max_air.max(1);
    let air=i.air.clamp(0,max_air);
    if i.under_water || air<max_air{
        let rows=(i.vehicle_hearts as f32/10.0).ceil() as i32;
        let y=y_air-(rows-1)*10;
        let bubble=|offset:i32|ceil(((air+offset)*10) as f32/max_air as f32);
        let full=bubble(-2);
        let popping=bubble(0);
        let delay=i32::from(air!=0 && i.under_water);
        let empty=10-bubble(delay);
        for b in 1..=10{
            let x=x_right-(b-1)*8-9;
            if b<=full{out.push(sprite("hud/air",x,y,9,9));}
            else if full!=popping && b==popping && i.under_water{out.push(sprite("hud/air_bursting",x,y,9,9));}
            else if b>10-empty{
                let wobble=if empty==10 && i.tick%2==0{rnd(tick.wrapping_mul(312_871),2)}else{0};
                out.push(sprite("hud/air_empty",x,y+wobble,9,9));
            }
        }
    }
    out
}

pub fn health_hud(h:&dyn ClientHost,e:&mut HealthHudEvent<'_>)->Option<Vec<GuiDraw>>{
    // HealthInputs 不含容量字段；读取服务端同步的原生规则，而非固定 10 格。
    let cap=h.local_player().and_then(|p|p.food_rules(h))
        .map_or(20,|r|r.max_level.clamp(1,20));
    let icons=(cap+1)/2;
    let points=i32::from(e.inputs.food).clamp(0,cap);
    Some(layout(e.inputs,icons,points,e.wi,e.hi))
}

