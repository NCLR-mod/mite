use mod_api::*;

/// 各金属档桶装熔岩时的融毁概率（千分比）。
pub const TIERS: &[(&str, u32)] = &[
    ("copper", 450), ("silver", 350), ("iron", 250), ("obsidian", 120),
    ("ancient_metal", 80), ("mithril", 40), ("adamantium", 15), ("vibranium", 0),
];

fn tier_of<'a>(id: &'a str, lava: bool) -> Option<&'a str> {
    let rest = id.strip_prefix("mite:")?;
    let rest = if lava { rest.strip_suffix("_lava_bucket")? } else { rest.strip_suffix("_bucket")? };
    TIERS.iter().find(|(t, _)| *t == rest).map(|(t, _)| *t)
}
pub fn is_lava_bucket(id: &str) -> bool { tier_of(id, true).is_some() }
pub fn empty_of(lava_id: &str) -> Option<String> {
    let tier = tier_of(lava_id, true)?;
    Some(format!("mite:{tier}_bucket"))
}
fn melt_permille(tier: &str) -> u32 {
    TIERS.iter().find(|(t, _)| *t == tier).map_or(1000, |(_, p)| *p)
}
fn replace_hand(h: &mut dyn ServerHost, p: PlayerRef, old: &ItemStack, new_id: Option<&str>) -> bool {
    let Some(sel) = p.selected_slot(h) else { return false };
    let Ok(slot) = u32::try_from(sel) else { return false };
    if slot > 8 { return false; }
    let new = match new_id {
        Some(id) => {
            let Ok(ident) = Identifier::parse(id) else { return false };
            let Some(key) = h.item_key(&ident) else { return false };
            match ItemStack::new(key, 1) { Some(s) => Some(s), None => return false }
        }
        None => None,
    };
    h.transaction(|h, _| {
        let current = h.living(p.entity()).and_then(|l| l.hand_item(h, Hand::Main)).ok_or(())?;
        if &current != old { return Err(()); }
        p.set_inventory_slot(h, slot, new).map_err(|_| ())?;
        Ok(())
    }).is_ok()
}
pub fn right_click(h: &mut dyn ServerHost, e: &mut RightClickBlockEvent<'_>) -> Flow {
    if !matches!(e.click.hand, Hand::Main) { return Flow::Continue; }
    let Some(stack) = e.click.stack else { return Flow::Continue };
    let id = stack.item().id(h);
    let pos = e.click.pos;
    let Some(p) = h.player(e.click.player) else { return Flow::Continue };
    let Some(l) = p.level(h) else { return Flow::Continue };
    if let Some(tier) = tier_of(&id, false) {
        // 空桶：只从熔岩源方块取一桶熔岩。
        let Some(state) = l.block_state(h, pos) else { return Flow::Continue };
        if state.block().id(h) != "minecraft:lava" { return Flow::Continue; }
        if let Some(text) = h.block_state_string(state)
            && !text.contains("level=0") { return Flow::Continue; }
        let survival = matches!(p.game_mode(h), Some(GameMode::Survival | GameMode::Adventure));
        let mut melted = false;
        if survival {
            let mut x = (l.game_time(h).unwrap_or(0) as u64)
                ^ (p.uuid() as u64).rotate_left(17)
                ^ ((pos[0] as u32 as u64) << 32) ^ ((pos[1] as u32 as u64) << 16) ^ (pos[2] as u32 as u64);
            x = x.wrapping_add(0x9e3779b97f4a7c15);
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
            melted = (((x ^ (x >> 31)) % 1000) as u32) < melt_permille(tier);
        }
        let Some(air) = h.block_state_id("minecraft:air") else { return Flow::Continue };
        if !matches!(l.set_block(h, pos, air, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS), Ok(true)) {
            return Flow::Continue;
        }
        let new_id = if melted { None } else { Some(format!("mite:{tier}_lava_bucket")) };
        if !replace_hand(h, p, stack, new_id.as_deref()) { return Flow::Continue; }
        let msg = if melted {
            "桶被熔岩融毁了".to_owned()
        } else {
            format!("盛了一桶熔岩（{}档）", tier)
        };
        let _ = p.action_bar(h, Text::literal(msg));
        *e.cancellation_result = InteractionResult::Consume;
        return Flow::Cancel;
    }
    if let Some(tier) = tier_of(&id, true) {
        // 熔岩桶：把熔岩放到点击面上的相邻空气/可替换方块。
        let face = e.click.hit.face;
        let at = [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]];
        let Some(cur) = l.block_state(h, at) else { return Flow::Continue };
        let cur_id = cur.block().id(h);
        if !matches!(cur_id.as_str(), "minecraft:air" | "minecraft:cave_air" | "minecraft:water" | "minecraft:short_grass" | "minecraft:grass") {
            return Flow::Continue;
        }
        let Some(lava) = h.block_state_id("minecraft:lava[level=0]").or_else(|| h.block_state_id("minecraft:lava")) else { return Flow::Continue };
        if !matches!(l.set_block(h, at, lava, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS), Ok(true)) {
            return Flow::Continue;
        }
        let empty = format!("mite:{tier}_bucket");
        let _ = replace_hand(h, p, stack, Some(&empty));
        *e.cancellation_result = InteractionResult::Consume;
        return Flow::Cancel;
    }
    Flow::Continue
}
