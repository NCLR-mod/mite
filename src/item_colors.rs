//! 物品名称颜色：按材质等级着色；带附魔的物品颜色会流动变化。
use mod_api::*;

/// 材质前缀 → 名称颜色（ARGB）。长度越长的前缀优先匹配。
fn tier_color(id:&str)->u32{
    let path=id.strip_prefix("mite:").or_else(||id.strip_prefix("minecraft:")).unwrap_or(id);
    const TIERS:[(&str,u32);12]=[
        ("vibranium",0xFFFF66FF),("adamantium",0xFFFF5555),("mithril",0xFF66FFFF),
        ("ancient_metal",0xFF55FF88),("obsidian",0xFFB377FF),("diamond",0xFF55FFFF),
        ("silver",0xFFE6F2FF),("iron",0xFFFFFFFF),("gold",0xFFFFE055),
        ("copper",0xFFFF9955),("flint",0xFFB8B8B8),("stone",0xFFB8B8B8),
    ];
    for (name,color) in TIERS { if path.contains(name){return color;} }
    0xFFFFFFFF
}

/// 附魔物品的流动色：每 180ms 在金色、亮紫、青蓝之间切换，一眼区别于未附魔物品。
fn enchanted_color(ms:u64)->u32{
    match (ms/180)%3 {0=>0xFFFFCC44,1=>0xFFCC66FF,_=>0xFF66DDFF}
}

pub fn tooltip(host:&dyn ClientHost,e:&mut ItemTooltipEvent<'_>){
    let id=e.stack.item().id(host);
    let enchanted=crate::mite_enchant::any_enchantment(e.stack);
    let color=if enchanted{enchanted_color(host.millis())}else{tier_color(&id)};
    if let Some(first)=e.lines.first_mut(){ first.1=color; }
}
