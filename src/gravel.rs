// Avernite R196 BlockGravel: select only the metal nugget branches.
// Failed rolls and non-metal branches preserve NCLR's ordinary gravel/flint.
use mod_api::*;
const COPPER:&str="mite:copper_nugget";
const SILVER:&str="mite:silver_nugget";
const GOLD:&str="minecraft:gold_nugget";
const MITHRIL:&str="mite:mithril_nugget";
const ADAMANTIUM:&str="mite:adamantium_nugget";
fn nugget(mut rand:impl FnMut(u64)->u64,fortune:u32,nether:bool)->Option<&'static str>{
    if rand(12-u64::from(fortune.min(3))*2)>2 || rand(3)>0 {return None;}
    // Each branch succeeds on 1 or 2 out of 0/1/2, as in R196.
    let k=if rand(3)>0{COPPER}else if rand(3)>0{SILVER}else if rand(3)>0{GOLD}
        else if rand(3)>0||rand(3)>0||rand(3)>0{return None}
        else if rand(3)>0{MITHRIL}else{ADAMANTIUM};
    Some(if nether{GOLD}else{k})
}
fn ench(s:&ItemStack,id:&str)->u32{
    let Some(patch)=s.components().map(Compound::from) else{return 0};
    let Some(Tag::Compound(enchants))=patch.get(&"minecraft:enchantments".into()) else{return 0};
    let enchants=match enchants.get(&"levels".into()){Some(Tag::Compound(l))=>l,_=>enchants};
    match enchants.get(&id.into()){
        Some(Tag::Int(n))=>(*n).max(0) as u32,
        Some(Tag::Short(n))=>(*n).max(0) as u32,_=>0,
    }
}
fn mix(mut x:u64)->u64{
    x=(x^(x>>30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x=(x^(x>>27)).wrapping_mul(0x94d049bb133111eb);
    x^(x>>31)
}
pub fn drop_nugget(h:&dyn Host,e:&mut LootDropsEvent<'_>){
    let ctx=e.context;
    if ctx.tool.is_some_and(|s|ench(s,"minecraft:silk_touch")!=0){return}
    let Some((p,_))=ctx.block else{return};
    let Some(l)=h.level(ctx.dimension) else{return};
    let time=l.game_time(h).unwrap_or(0) as u64;
    let seed=l.seed(h).unwrap_or(0) as u64;
    let mut state=mix(seed^time.rotate_left(17)^(p[0] as u64).rotate_left(5)^(p[1] as u64).rotate_left(29)^(p[2] as u64).rotate_left(43));
    let rand=|n:u64|{state=mix(state.wrapping_add(0x9e3779b97f4a7c15));state%n};
    let fortune=ctx.tool.map_or(0,|s|ench(s,"minecraft:fortune"));
    let Some(id)=nugget(rand,fortune,ctx.dimension=="minecraft:the_nether") else{return};
    let Ok(k)=Identifier::parse(id)else{return};
    let Some(s)=h.item_key(&k).and_then(|k|ItemStack::new(k,1))else{return};
    e.drops.clear();
    e.drops.push(s);
}
