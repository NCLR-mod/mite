// B0.3.13 ItemToolTrans and EntityHumanTrans, plus the inherited R196
// EnumMaterialHardness/BlockHardness and uf.getDamageVsBlock. 512 is the
// original progress divisor, NOT the modern engine's 30 or 100.
pub const DIVISOR:f32=512.;
pub fn material(tool:&str)->Option<f32>{
    let (ns,k)=tool.split_once(':')?;
    if !matches!(ns,"minecraft"|"mite"){return None}
    let key=k.split('_').next()?;
    Some(if k=="shears"{2.}else if k.starts_with("ancient_metal_"){2.}else if k.starts_with("rusted_iron_"){1.25}else{
        match key{"wooden"=>1.,"flint"=>1.25,"obsidian"|"stone"=>1.5,
        "copper"|"silver"|"golden"=>1.75,"iron"=>2.,"diamond"|"mithril"=>2.5,
        "adamantium"|"netherite"=>3.,"vibranium"=>3.5,_=>return None}
    })
}
// From the R196 block registrations and the modern equivalents' hardness.
// Port-only blocks / modern-only blocks use the host hardness on both sides.
pub fn hardness_ratio(name:&str,leaves:bool,logs:bool)->f32{
    if leaves{return 1.}
    if logs{
        // Wood and log share R196 hardness. Modern stems/logs are 2.0.
        return 2./1.2
    }
    match name{
        "minecraft:dirt"|"minecraft:coarse_dirt"=>1.,
        "minecraft:grass_block"|"minecraft:podzol"|"minecraft:mycelium"=>0.6/0.5,
        "minecraft:sand"|"minecraft:red_sand"=>0.5/0.4,
        "minecraft:gravel"=>1., // aqz.<clinit> assigns 0.6 to block K
        "minecraft:stone"|"minecraft:granite"|"minecraft:andesite"|"minecraft:diorite"=>1.5/2.4,
        "minecraft:cobblestone"|"minecraft:mossy_cobblestone"=>2./1.5,
        "minecraft:sandstone"|"minecraft:red_sandstone"=>0.8,
        "minecraft:netherrack"=>0.4/1.6,
        "minecraft:obsidian"|"minecraft:crying_obsidian"=>50./8.,
        "minecraft:coal_ore"=>3./1.5,
        "minecraft:iron_ore"=>1.,
        "minecraft:gold_ore"|"minecraft:diamond_ore"|"minecraft:emerald_ore"|"minecraft:copper_ore"=>3./2.5,
        "minecraft:nether_quartz_ore"=>3./2.5,
        "minecraft:lapis_ore"|"minecraft:redstone_ore"=>3./2.,
        "minecraft:cobweb"=>4./0.1,
        _=>1.,
    }
}
pub fn strength(tool:&str,effective:bool,leaves:bool,web:bool,efficiency:u32)->f32{
    strength_with_bonus(tool,effective,leaves,web,efficiency,0.)
}
pub fn strength_with_bonus(tool:&str,effective:bool,leaves:bool,web:bool,efficiency:u32,bonus:f32)->f32{
    if !effective {return if web{0.2}else{1.}}
    let Some(material)=material(tool) else{return 1.};
    let base=if tool.ends_with("_hatchet"){if leaves{1.}else{2.}}
        else if tool.ends_with("_battle_axe"){if leaves{1.5}else{3.}}
        else if tool.ends_with("_war_hammer"){3.}
        else if tool.ends_with("_axe")&&leaves{2.}
        else if tool.ends_with("_hoe"){2.}
        else {4.};
    base*(material+bonus.max(0.))+if efficiency==0{0.}else{(efficiency*efficiency+1) as f32}
}
pub fn speed(strength:f32,env:f32,rank:i32,food:bool,ratio:f32,harvest:bool)->f32{
    strength*env*(1.+0.02*(rank as f32)).max(0.)*(if food{1.}else{0.2})*
        ratio*(if harvest{30.}else{100.})/DIVISOR
}
#[cfg(test)]
mod tests{
    use super::*;
    fn ticks(h:f32,s:f32)->f32{(30.*h/s).ceil()}
    #[test] fn unfed_and_starting_blocks(){
        assert_eq!(ticks(0.2,speed(1.,1.,0,true,1.,true)),103.);
        assert_eq!(ticks(0.5,speed(1.,1.,0,true,1.,true)),256.);
        assert_eq!(ticks(0.5,speed(1.,1.,0,true,hardness_ratio("minecraft:sand",false,false),true)),205.);
        assert_eq!(ticks(0.6,speed(1.,1.,0,true,1.,true)),308.);
        assert_eq!(ticks(0.5,speed(1.,1.,0,false,1.,true)),1280.);
    }
    #[test] fn material_and_effective_tools(){
        assert_eq!(strength("mite:flint_hatchet",true,false,false,0),2.5);
        assert_eq!(strength("mite:copper_pickaxe",true,false,false,0),7.);
        assert_eq!(strength("mite:iron_pickaxe",true,false,false,0),8.);
        assert_eq!(strength("mite:mithril_pickaxe",true,false,false,0),10.);
        assert_eq!(strength("mite:vibranium_pickaxe",true,false,false,2),19.);
        assert_eq!(strength("mite:copper_pickaxe",false,false,false,3),1.);
        assert_eq!(strength_with_bonus("mite:iron_pickaxe",true,false,false,0,0.25),9.);
        assert_eq!(strength_with_bonus("mite:iron_pickaxe",false,false,false,0,5.),1.);
    }
}
