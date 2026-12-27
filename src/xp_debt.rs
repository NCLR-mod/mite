// Keep the penalty as a real signed player level. Negative XP gain is handled
// before the engine's vanilla curve (whose denominator goes below zero at -4).
use mod_api::*;
use std::{collections::BTreeMap,sync::Mutex};
const PERSIST:&str="PlayerPersisted";
const DEBT:&str="mite_xp_debt";
const BANK:&str="mite_xp_debt_points";
const DIED:&str="mite_death_pending";
const POINTS:i32=7; // same number of points as gaining the first vanilla level
static PENDING:Mutex<BTreeMap<u128,i32>>=Mutex::new(BTreeMap::new());
fn survival(h:&dyn Host,p:PlayerRef)->bool{
    matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure))
}
fn nested(d:&Compound)->Compound{
    match d.get(&PERSIST.into()){Some(Tag::Compound(c))=>c.clone(),_=>Compound::new()}
}
fn number(d:&Compound,k:&str)->i32{
    match d.get(&k.into()){Some(Tag::Int(n))=>*n,_=>0}
}
fn save(h:&mut dyn ServerHost,p:PlayerRef,mut d:Compound,c:Compound)->Result<(),PlayerDataRefusal>{
    if c.is_empty(){d.remove(&PERSIST.into());}else{d.insert(PERSIST.into(),Tag::Compound(c));}
    p.set_persistent_data(h,d)
}
fn active(c:&Compound,level:i32)->i32{
    number(c,DEBT).max(0).max(level.saturating_neg())
}
fn write(h:&mut dyn ServerHost,p:PlayerRef,d:Compound,mut c:Compound,level:i32,bank:i32)->bool{
    for k in [DEBT,BANK,DIED]{c.remove(&k.into());}
    if level<0{
        c.insert(DEBT.into(),Tag::Int(level.saturating_neg()));
        if bank>0{c.insert(BANK.into(),Tag::Int(bank));}
    }
    h.transaction(|h,_|{
        save(h,p,d,c).map_err(|_|())?;
        // Setting points at the native zero level avoids a negative XP denominator.
        if level<=0 && !(p.set_experience_levels(h,0)&&p.set_experience_points(h,0)){return Err(())}
        if !p.set_experience_levels(h,level){return Err(())}
        Ok(())
    }).is_ok()
}
pub fn died(h:&mut dyn ServerHost,who:u128){
    let Some(p)=h.player(who)else{return};
    if !survival(h,p){return}
    let Some(xp)=p.experience(h)else{return};
    let d=p.persistent_data(h).unwrap_or_default();
    let mut c=nested(&d);
    let debt=active(&c,xp.level);
    if xp.level>debt{return}
    let due=debt.saturating_sub(xp.level.max(0)).saturating_add(1);
    if let Ok(mut set)=PENDING.lock(){set.insert(who,due);}
    c.insert(DIED.into(),Tag::Int(due));
    let _=save(h,p,d,c);
}
pub fn respawned(h:&mut dyn ServerHost,who:u128){
    let Some(p)=h.player(who)else{return};
    let Some(d)=p.persistent_data(h)else{return};
    let c=nested(&d);
    let pending=PENDING.lock().ok().and_then(|mut set|set.remove(&who));
    let debt=pending.unwrap_or_else(||number(&c,DIED));
    if debt<=0{return}
    if !write(h,p,d,c,-debt,0) && let Ok(mut set)=PENDING.lock(){set.insert(who,debt);}
}
pub fn tick(h:&mut dyn ServerHost,p:PlayerRef){
    if !survival(h,p){return}
    let Some(xp)=p.experience(h)else{return};
    let Some(d)=p.persistent_data(h)else{return};
    let c=nested(&d);
    let due=active(&c,xp.level);
    if due==0 || xp.level==-due || number(&c,DIED)>0{return}
    // Migrate older saves and account for direct vanilla level setters.
    let bank=if xp.level>0{0}else{number(&c,BANK).clamp(0,POINTS-1)};
    let _=write(h,p,d,c,xp.level.max(0)-due,bank);
}
pub fn gain(h:&mut dyn ServerHost,e:&mut PlayerXpChangeEvent<'_>)->Flow{
    let Some(p)=h.player(e.player)else{return Flow::Continue};
    if !survival(h,p){return Flow::Continue}
    let Some(xp)=p.experience(h)else{return Flow::Continue};
    // Normal XP gains overwhelmingly take this cheap path.
    if xp.level>=0{return Flow::Continue}
    if e.amount<=0{return Flow::Cancel}
    let Some(d)=p.persistent_data(h)else{return Flow::Cancel};
    let c=nested(&d);
    let due=active(&c,xp.level);
    let points=i64::from(e.amount)+i64::from(number(&c,BANK).clamp(0,POINTS-1));
    let left=points-i64::from(due)*i64::from(POINTS);
    let (lv,bank,extra)=if left>=0{(0,0,left as i32)}else{
        (-due+(points/i64::from(POINTS)) as i32,(points%i64::from(POINTS)) as i32,0)
    };
    if !write(h,p,d,c,lv,bank){return Flow::Cancel}
    e.amount=extra;
    if extra>0{Flow::Continue}else{Flow::Cancel}
}
pub fn levels(h:&mut dyn ServerHost,e:&mut PlayerXpLevelChangeEvent<'_>)->Flow{
    let Some(p)=h.player(e.player)else{return Flow::Continue};
    if !survival(h,p){return Flow::Continue}
    let Some(xp)=p.experience(h)else{return Flow::Continue};
    if xp.level>=0{return Flow::Continue}
    if e.levels<=0{return Flow::Cancel}
    let Some(d)=p.persistent_data(h)else{return Flow::Cancel};
    let c=nested(&d);
    let left=e.levels-active(&c,xp.level);
    let bank=number(&c,BANK).clamp(0,POINTS-1);
    if !write(h,p,d,c,left.min(0),bank){return Flow::Cancel}
    e.levels=left.max(0);
    if e.levels>0{Flow::Continue}else{Flow::Cancel}
}
pub fn hud(h:&dyn ClientHost,e:&mut GuiLayerPostEvent<'_>){
    if e.layer!="minecraft:contextual_info_bar"{return}
    let Some(p)=h.local_player()else{return};
    if !survival(h,p){return}
    let Some(x)=p.experience(h)else{return};
    if x.level>=0{return}
    // Vanilla doesn't paint non-positive levels. Draw the actual synced value
    // in that same slot without replacing the experience bar or other layers.
    let n=x.level.to_string();
    let [w,h]=e.draw.size();
    let x=((w-e.draw.text_width(&n))/2.).floor();
    let y=h-35.;
    for (dx,dy) in [(1.,0.),(-1.,0.),(0.,1.),(0.,-1.)]{e.draw.text(&n,[x+dx,y+dy],0xff000000,false);}
    e.draw.text(&n,[x,y],0xffff3020,false);
}
