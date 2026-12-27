//! MITE 参考客户端（B0.3.13）的物品堆叠上限。
//! 原生物品以参考版 Item.getMaxStackSize 为准：普通物品默认 16、方块 4、
//! 锭 8、粒 64、箭 16、工具/护甲 1；这里覆盖仍容易被原版默认 64 带偏的条目。
use mod_api::*;

pub fn apply(_h:&dyn DataLoadContext,e:&mut ModifyDefaultComponentsEvent<'_>){
    let id=e.item;
    // 本模组自定义物品 / 方块已在数据包里写明上限。
    if !id.starts_with("minecraft:"){return;}
    let p=&id["minecraft:".len()..];
    let size:Option<i64>=match p {
        // 锭、砖、链 8
        "iron_ingot"|"gold_ingot"|"copper_ingot"|"netherite_ingot"|"brick"|"nether_brick"|"resin_brick"|"trial_key"|"ominous_trial_key"=>Some(8),
        // 粒 64
        "iron_nugget"|"gold_nugget"=>Some(64),
        // 箭、种子、纸 等按参考版可大组堆叠
        "arrow"|"spectral_arrow"=>Some(16),
        "wheat_seeds"|"pumpkin_seeds"|"melon_seeds"|"beetroot_seeds"|"torchflower_seeds"|"pitcher_pod"|"nether_wart"|"paper"=>Some(64),
        // 棒 32；燧石/岩类 16/32
        "stick"|"bamboo"|"blaze_rod"|"bone"=>Some(32),
        "diamond"|"emerald"|"quartz"|"amethyst_shard"|"flint"=>Some(16),
        "coal"|"charcoal"|"redstone"|"glowstone_dust"|"clay_ball"|"gunpowder"|"string"|"feather"|"leather"|"egg"|"snowball"|"slime_ball"|"ender_pearl"|"ender_eye"|"ghast_tear"|"blaze_powder"|"magma_cream"|"fermented_spider_eye"|"spider_eye"|"sugar"|"wheat"|"melon_slice"|"glistering_melon_slice"|"firework_star"|"firework_rocket"=>Some(16),
        // 原版桶、药水、鞍、马铠等单件物品
        "bucket"|"water_bucket"|"lava_bucket"|"milk_bucket"|"potion"|"splash_potion"|"lingering_potion"|"experience_bottle"|"saddle"|"enchanted_book"|"written_book"|"writable_book"|"map"|"filled_map"|"nether_star"|"totem_of_undying"|"elytra"|"shield"|"shears"|"flint_and_steel"|"fishing_rod"|"carrot_on_a_stick"|"warped_fungus_on_a_stick"|"brush"|"spyglass"|"saddle"|"iron_horse_armor"|"golden_horse_armor"|"diamond_horse_armor"|"wolf_armor"|"minecart"|"chest_minecart"|"furnace_minecart"|"tnt_minecart"|"hopper_minecart"|"command_block_minecart"|"campfire"|"soul_campfire"=>Some(1),
        // 工具 / 武器 / 护甲 1
        _ if p.ends_with("_pickaxe")||p.ends_with("_axe")||p.ends_with("_shovel")||p.ends_with("_hoe")||p.ends_with("_sword")||p.ends_with("_helmet")||p.ends_with("_chestplate")||p.ends_with("_leggings")||p.ends_with("_boots")||p=="bow"||p=="crossbow"||p=="trident"||p=="mace"||p=="turtle_helmet"||p=="wolf_armor"=>Some(1),
        // 木板、台阶、羊毛、地毯、梯子、栅栏、墙、玻璃板：8/16
        _ if p.ends_with("_planks")||p.ends_with("_slab")||p.ends_with("_wool")||p.ends_with("_carpet")||p=="ladder"||p.ends_with("_fence")||p.ends_with("_wall")=>Some(8),
        "glass_pane"|"iron_bars"|"torch"|"soul_torch"|"redstone_torch"|"snow_block"|"snow"|"moss_carpet"|"pale_moss_carpet"|"oak_sapling"|"spruce_sapling"|"birch_sapling"|"jungle_sapling"|"acacia_sapling"|"dark_oak_sapling"|"cherry_sapling"|"pale_oak_sapling"|"mangrove_propagule"=>Some(16),
        // 常见建筑方块按 MITE 默认 4
        "dirt"|"coarse_dirt"|"grass_block"|"podzol"|"mycelium"|"stone"|"cobblestone"|"granite"|"diorite"|"andesite"|"deepslate"|"cobbled_deepslate"|"sand"|"red_sand"|"gravel"|"clay"|"obsidian"|"crying_obsidian"|"netherrack"|"soul_sand"|"soul_soil"|"basalt"|"blackstone"|"end_stone"|"bedrock"|"glass"|"tinted_glass"|"sponge"|"wet_sponge"|"ice"|"packed_ice"|"blue_ice"|"moss_block"|"glowstone"|"sea_lantern"|"prismarine"|"nether_bricks"|"stone_bricks"|"mossy_cobblestone"|"obsidian"=>Some(4),
        // 食物、多数普通材料沿用参考版默认 16
        _=>Some(16),
    };
    if let Some(n)=size {
        // 有耐久度的物品（含模组工具/武器）必须保持 1。
        if e.components.contains_key("minecraft:max_damage") {
            e.components.insert("minecraft:max_stack_size".into(),mod_api::serde_json::Value::from(1));
            return;
        }
        e.components.insert("minecraft:max_stack_size".into(),mod_api::serde_json::Value::from(n));
    }
}
