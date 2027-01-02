mod extra_mobs;
mod new_mobs;
use mod_api::*;
mod furnace;
mod heat;
mod gravel;
mod gem_xp;
mod mining;
mod mining_rules;
mod tool_wear;
mod tool_progress;
mod tool_progress_rules;
mod dragon;
mod dragon_rules;
mod restoration_rules;
mod blight;
mod nether_restore;
mod village;
mod mobs;
mod mob_skins;
mod moon_calendar;
mod timed_events;
mod mob_progress;
mod variant_armor;
mod mob_skills;
mod xp_debt;
mod portals;
mod dungeon_loot;
mod metal_anvil;
mod mite_enchant;
mod enchant_table;
mod armor_rules;
mod armor_upgrade;
mod spawn_eggs;
mod disassembly;
mod item_colors;
mod survival;
mod workbench;
mod recipe_book;
mod recipe_match;
mod buckets;
mod world_rules;
mod health_hud;
mod nutrition;
mod debug_console;
mod stack_limits;
mod mob_sounds;
mod gravity;
mod world_lock;

#[derive(Default)]
struct MitePort { skills:mob_skills::Skills, events:timed_events::Events, skins:mob_skins::Skins }
static FALLBACK_CLOCK:std::sync::atomic::AtomicI64=std::sync::atomic::AtomicI64::new(1);
/// 每 tick 采样调度用的时钟：优先实体自身 tick_count；宿主读不到时退回进程内自增计数。
/// 只在需要“每 N tick 做一次”的节流点使用，不参与任何玩法计时。
pub fn clock(h:&dyn Host,ent:EntityRef)->i64{
    ent.tick_count(h).map(i64::from).unwrap_or_else(||FALLBACK_CLOCK.fetch_add(1,std::sync::atomic::Ordering::Relaxed))
}

#[mod_api::horizon_mod]
impl Hooks for MitePort {
    fn client_setup(&self,h:&mut dyn ClientHost,_:&mut ClientSetupEvent){self.skins.reload(h);}
    fn modify_default_components(&self,h:&dyn DataLoadContext,e:&mut ModifyDefaultComponentsEvent<'_>){stack_limits::apply(h,e);}
    fn client_tick_pre(&self,h:&mut dyn ClientHost,_:&mut ClientTickPreEvent){recipe_book::tick(h);}
    fn screen_key_pressed_pre(&self,_:&dyn ClientHost,e:&mut ScreenKeyPressedPreEvent<'_>)->Flow{recipe_book::key_pressed_pre(e)}
    fn screen_char_typed_pre(&self,_:&dyn ClientHost,e:&mut ScreenCharTypedPreEvent<'_>)->Flow{recipe_book::char_typed_pre(e)}
    fn screen_closing(&self,_:&dyn ClientHost,_:&mut ScreenClosingEvent<'_>){recipe_book::screen_closing();}
    fn client_resources_reloaded(&self,h:&mut dyn ClientHost,_:&mut ClientResourcesReloadedEvent){self.skins.reload(h);recipe_book::invalidate();}
    fn datapack_sync(&self,_:&mut dyn ServerHost,e:&mut DatapackSyncEvent<'_>){
        if !e.recipe_types.iter().any(|x|x=="minecraft:crafting"){e.recipe_types.push("minecraft:crafting".to_owned());}
    }
    fn recipes_received(&self,_:&mut dyn ClientHost,_:&mut RecipesReceivedEvent<'_>){recipe_book::invalidate();}
    fn render_living_pre(&self,_:&dyn ClientHost,e:&mut RenderLivingPreEvent)->Flow{
        // 隐身潜伏者：按原版完全隐形，不画模型、名字、阴影或发光轮廓。
        if e.entity.kind=="mite:invisible_stalker"{e.cancelled=true;return Flow::Cancel}
        self.skins.pre(e);self.skins.wolf_pre(e)
    }
    fn render_living_post(&self,_:&dyn ClientHost,e:&mut RenderLivingPostEvent){self.skins.post(e);}
    fn build_creative_mode_tab_contents(&self,h:&mut dyn ClientHost,e:&mut BuildCreativeModeTabContentsEvent<'_>){enchant_table::creative_books(h,e);}
    fn player_harvest_check(&self,side:HostSide<'_>,e:&mut PlayerHarvestCheckEvent){mining::harvest(side,e);}
    fn break_block(&self,h:&mut dyn ServerHost,e:&mut BreakBlockEvent<'_>)->Flow{
        mining::deny_ore_break(h,e)
    }
    fn player_break_speed(&self,side:HostSide<'_>,e:&mut PlayerBreakSpeedEvent)->Flow{mining::speed(side,e)}
    fn living_drops(&self,h:&mut dyn ServerHost,e:&mut LivingDropsEvent<'_>)->Flow{debug_console::dragon_drops(h,e);Flow::Continue}
    fn loot_drops(&self,h:&mut dyn ServerHost,e:&mut LootDropsEvent<'_>){survival::starter_drops(h,e);mite_enchant::loot(h,e);nutrition::loot(h,e);mining::obsidian_loot(h,e);mining::ore_loot(h,e);mining::copper_loot(h,e);}
    fn container_click(&self,h:&mut dyn ServerHost,e:&mut ContainerClickEvent<'_>)->Flow{let f=workbench::container_click(h,e);if f==Flow::Cancel{return f}metal_anvil::container_click(h,e)}
    fn player_container_close(&self,h:&mut dyn ServerHost,e:&mut PlayerContainerCloseEvent<'_>){workbench::on_container_close(h,e);disassembly::on_container_close(h,e);}
    fn player_tick_pre(&self,mut side:HostSide<'_>,e:&mut PlayerTickPreEvent){
        if let HostSide::Server(h)=&mut side{
            if clock(*h,e.player.entity()).rem_euclid(5)==0{mite_enchant::pre(*h,e.player);}
        }
        world_rules::food_pre(side,e);
    }
    fn player_tick_post(&self,side:HostSide<'_>,e:&mut PlayerTickPostEvent){
        match side {
            HostSide::Server(h)=>{
                let tick=clock(h,e.player.entity());
                let due=|n:i64|tick.rem_euclid(n)==0;
                // 每 tick 的轻量状态：定时事件（血月/地底传送）、受击转发、传送门落地、饱食上限。
                self.events.player(h,e.player);
                self.skills.apply(h,e.player.entity().id(),Some(e.player));
                extra_mobs::flush_hint(h,e.player);
                portals::land(h,e.player);
                world_rules::food_tick(h,e.player);
                world_lock::player_tick(h,e.player);
                tool_progress::tick(h,e.player);
                dragon::player(h,e.player);
                // 宿主调用较重的检查按错峰节流（40–200 ms 一次）。所有玩法计时都按
                // tick_count / game_time 判定，节流只改变采样频率，不改变累计结果。
                if due(10){dungeon_loot::observe(h,e.player);}
                if due(10){xp_debt::tick(h,e.player);}
                if due(2){portals::walk(h,e.player);}
                if due(5){nutrition::tick(h,e.player,tick);}
                if due(5){mite_enchant::regen(h,e.player,tick);}
                if due(5){armor_upgrade::tick(h,e.player);}
                survival::player_tick(HostSide::Server(h),e);
            }
            HostSide::Client(h)=>survival::player_tick(HostSide::Client(h),e),
        }
    }
    fn register(&self,r:&mut dyn Registrar,_:&RegistrationContext){
        spawn_eggs::register(r);disassembly::register(r);debug_console::register(r);metal_anvil::register(r);armor_upgrade::register(r);tool_wear::register(r);blight::register(r);enchant_table::register(r);gravity::register(r);furnace::register(r);workbench::register(r);world_rules::register(r);dungeon_loot::register(r);
    }
    fn register_enchantment_damage_effects(&self,_:&RegistrationContext,e:&mut RegisterEnchantmentDamageEffectsEvent<'_>){mite_enchant::register_damage(e);}
    fn item_attribute_modifier(&self,e:&mut ItemAttributeModifierEvent<'_>){tool_progress::attributes(e);}
    fn get_enchantment_level(&self,e:&mut GetEnchantmentLevelEvent<'_>){mite_enchant::aliases(e);}
    fn enchanted_block_loot(&self,_:&dyn LevelHost,e:&mut EnchantedBlockLootEvent<'_>){
        if e.enchantment.to_string()=="minecraft:fortune"&&let Some(s)=e.tool{
            e.level=e.level.max(mite_enchant::stack_level(s,"mite:vibranium_fortune").min(5));
        }
    }
    fn enchanted_entity_loot(&self,h:&mut dyn ServerHost,e:&mut EnchantedEntityLootEvent<'_>){
        if e.enchantment.to_string()=="minecraft:looting"&&e.source.damage_type=="minecraft:player_attack"
            &&let Some(w)=e.attacker.and_then(|a|h.living(a)).and_then(|a|a.hand_item(h,Hand::Main)){
            e.level=e.level.max(mite_enchant::stack_level(&w,"mite:vibranium_looting").min(5));
        }
    }
    fn arrow_loose(&self,_:&mut dyn ServerHost,e:&mut ArrowLooseEvent<'_>)->Flow{mite_enchant::loose(e)}
    fn projectile_launch(&self,h:&mut dyn ServerHost,e:&mut ProjectileLaunchEvent<'_>){mob_skills::launched(h,e);}
    fn living_get_projectile(&self,side:HostSide<'_>,e:&mut LivingGetProjectileEvent<'_>){if let HostSide::Server(h)=side{mite_enchant::ammo(h,e);}}
    fn entity_shoot_bow(&self,h:&mut dyn ServerHost,e:&mut EntityShootBowEvent<'_>){mite_enchant::shot(h,e);}
    fn attack_entity(&self,h:&mut dyn ServerHost,e:&mut AttackEntityEvent<'_>)->Flow{
        // If Unbreaking absorbed the entire last mining debit before ItemPart
        // was called, do not carry its quote into a subsequent attack.
        if let Some(p)=h.players().acting_player(){tool_wear::leave(p.entity().id());extra_mobs::attack_hint(h,p,e.kind);}
        tool_progress::attack(h,e);
        Flow::Continue
    }
    fn player_destroyed_block(&self,h:&mut dyn ServerHost,e:&mut PlayerDestroyedBlockEvent){blight::destroyed(h,e);mite_enchant::felled(h,e);tool_wear::removed(h,e);}
    fn enchant_effect(&self,h:&mut dyn ServerHost,e:&mut EnchantEffectEvent<'_>){mite_enchant::post_attack(h,e);}
    fn right_click_item(&self,side:HostSide<'_>,e:&mut RightClickItemEvent<'_>)->Flow{
        match side {HostSide::Server(h)=>gem_xp::use_item(h,e),HostSide::Client(_)=>Flow::Continue}
    }
    fn screen_opening(&self,h:&dyn ClientHost,e:&mut ScreenOpeningEvent<'_>)->Option<ScreenOpening>{world_lock::screen_opening(h,e)}
    fn screen_init_post_v2(&self,h:&dyn ClientHost,e:&mut ScreenInitPostV2Event<'_>){world_lock::screen_init_post_v2(h,e);}
    fn living_heal(&self,context:&dyn LoopContext,e:&mut LivingHealEvent)->Flow{dragon::heal(context,e);world_rules::living_heal(context,e)}
    fn gui_layer_post(&self,h:&dyn ClientHost,e:&mut GuiLayerPostEvent<'_>){xp_debt::hud(h,e);}
    fn health_hud(&self,h:&mut dyn ClientHost,e:&mut HealthHudEvent<'_>)->Option<Vec<GuiDraw>>{health_hud::health_hud(h,e)}
    fn item_tooltip(&self,h:&dyn ClientHost,e:&mut ItemTooltipEvent<'_>){item_colors::tooltip(h,e);nutrition::tooltip(h,e)}
    fn living_entity_use_item_finish(&self,side:HostSide<'_>,e:&mut LivingEntityUseItemFinishEvent<'_>){if let HostSide::Server(h)=side{nutrition::eaten(h,e);}}
    fn player_xp_change(&self,h:&mut dyn ServerHost,e:&mut PlayerXpChangeEvent<'_>)->Flow{xp_debt::gain(h,e)}
    fn player_xp_level_change(&self,h:&mut dyn ServerHost,e:&mut PlayerXpLevelChangeEvent<'_>)->Flow{xp_debt::levels(h,e)}
    fn player_died(&self,h:&mut dyn ServerHost,e:&mut PlayerDiedEvent<'_>){tool_progress::leave_uuid(e.player);xp_debt::died(h,e.player);survival::forget(0);nutrition::reset_applied();}
    fn player_respawned(&self,h:&mut dyn ServerHost,e:&mut PlayerRespawnedEvent<'_>){tool_progress::leave_uuid(e.player);xp_debt::respawned(h,e.player);survival::forget(0);nutrition::reset_applied();}
    fn container_loot_filled(&self,_:&dyn LevelHost,e:&mut ContainerLootFilledEvent<'_>){dungeon_loot::fill(e);}
    fn player_command(&self,h:&mut dyn ServerHost,e:&mut PlayerCommandEvent<'_>)->Flow{world_lock::command(h,e)}
    fn player_commands_sent(&self,h:&mut dyn ServerHost,e:&mut PlayerCommandsSentEvent<'_>){world_lock::commands_sent(h,e);}
    fn player_game_mode_changed(&self,h:&mut dyn ServerHost,e:&mut PlayerGameModeChangedEvent<'_>)->Flow{world_lock::game_mode_changed(h,e)}
    fn difficulty_changed(&self,h:&mut dyn ServerHost,e:&mut DifficultyChangedEvent<'_>){world_lock::difficulty_changed(h,e);}
    fn entity_travel_to_dimension(&self,h:&mut dyn ServerHost,e:&mut EntityTravelToDimensionEvent<'_>)->Flow{portals::vanilla(h,e)}
    fn right_click_block(&self,side:HostSide<'_>,e:&mut RightClickBlockEvent<'_>)->Flow{
        let HostSide::Server(h)=side else{return Flow::Continue};
        blight::inspect(h,e);
        // In this engine build the spawner's egg handler assumes minecraft:
        // when there is no explicit entity-data patch. Don't write a bad id.
        if e.click.stack.is_some_and(|s|{
            let id=s.item().id(h);
            id.starts_with("mite:")&&id.ends_with("_spawn_egg")
        })&& let Some(p)=h.player(e.click.player)
          && let Some(l)=p.level(h)
          && matches!(l.block_state(h,e.click.pos).map(|s|s.block().id(h)).as_deref(),
                       Some("minecraft:spawner"|"minecraft:trial_spawner")){
            let _=p.action_bar(h,Text::literal("变种刷怪蛋请点地面，不能改写刷怪笼"));
            *e.cancellation_result=InteractionResult::Consume;
            return Flow::Cancel
        }
        // 原版工作台已禁用：提示改用贝爷/燧石工作台，潜行时仍可正常垫方块。
        if let Some(p)=h.player(e.click.player)
          && p.entity().is_shift_key_down(h)!=Some(true)
          && let Some(l)=p.level(h)
          && matches!(l.block_state(h,e.click.pos).map(|s|s.block().id(h)).as_deref(),
                       Some("minecraft:crafting_table")){
            let _=p.tell(h,Text::literal("原版工作台已禁用，请合成贝爷工作台（如燧石工作台）"));
            *e.cancellation_result=InteractionResult::Consume;
            return Flow::Cancel
        }
        if matches!(buckets::right_click(h,e),Flow::Cancel){return Flow::Cancel}
        if matches!(portals::activate(h,e),Flow::Cancel){return Flow::Cancel}
        if matches!(metal_anvil::open(h,e),Flow::Cancel){return Flow::Cancel}
        if matches!(disassembly::open(h,e),Flow::Cancel){return Flow::Cancel}
        if matches!(debug_console::open(h,e),Flow::Cancel){return Flow::Cancel}
        if matches!(enchant_table::open(h,e),Flow::Cancel){return Flow::Cancel}
        if matches!(workbench::open(h,e),Flow::Cancel){return Flow::Cancel}
        if matches!(furnace::open(h,e),Flow::Cancel){return Flow::Cancel}
        mite_enchant::till(h,e);Flow::Continue
    }
    fn level_tick_pre(&self,side:HostSide<'_>,e:&mut LevelTickPreEvent){
        if let HostSide::Server(h)=side {self.events.world(h,e.level);dungeon_loot::patch_spawners(h);mob_skills::explosion_fire(h,e.level);mob_sounds::flush(h);}
    }
    fn explosion_start(&self,h:&mut dyn ServerHost,e:&mut ExplosionStartEvent<'_>)->Flow{mob_skills::explosion_start(h,e)}
    fn level_unload(&self,_:&mut dyn ServerHost,e:&mut LevelUnloadEvent<'_>){if e.dimension=="minecraft:the_end"{dragon::clear();}armor_upgrade::clear(e.dimension);disassembly::reset();if e.dimension=="minecraft:overworld"{tool_progress::clear();self.events.reset();dungeon_loot::reset_spawners();dungeon_loot::reset_stages();mob_skills::reset_fire();world_lock::reset();world_rules::reset();}}
    fn can_player_sleep(&self,h:&mut dyn ServerHost,e:&mut CanPlayerSleepEvent<'_>){self.events.bed(h,e);}
    fn sleep_finished_time(&self,_:&mut dyn ServerHost,e:&mut SleepFinishedTimeEvent<'_>)->Flow{
        if e.dimension=="minecraft:overworld" && moon_calendar::blood(moon_calendar::date(e.current).0){Flow::Cancel}
        else{Flow::Continue}
    }
    fn potential_spawns(&self,h:&dyn Host,e:&mut PotentialSpawnsEvent<'_>)->Flow{self.events.potential(h,e)}
    fn crop_grow_pre(&self,h:&mut dyn LevelRandomHost,e:&mut CropGrowPreEvent<'_>){self.events.crop(h,e);}
    fn bonemeal(&self,side:HostSide<'_>,e:&mut BonemealEvent<'_>)->Flow{blight::meal(side,e)}
    fn compute_fog_color(&self,h:&dyn ClientHost,e:&mut ComputeFogColorEvent<'_>){timed_events::fog(h,e);}
    fn render_level_stage(&self,h:&dyn ClientHost,e:&mut RenderLevelStageEvent<'_>){timed_events::moon_tint(h,e);}
    fn register_configs(&self,_:HostSide<'_>,e:&mut RegisterConfigsEvent<'_>){
        e.configs.push(Config::new("mite",ConfigKind::Server,
            "underworld_random_teleport = false\nunderworld_random_teleport_seconds = 1800\nnetherrack_damage = true\n"));
    }
    fn config_loading(&self,_:HostSide<'_>,e:&mut ConfigLoadingEvent<'_>){self.events.config(e.config);}
    fn config_reloading(&self,_:HostSide<'_>,e:&mut ConfigReloadingEvent<'_>){self.events.config(e.config);}
    fn tags_updated(&self,side:HostSide<'_>,_:&mut TagsUpdatedEvent){
        if matches!(side,HostSide::Server(_)){disassembly::reset();}
        recipe_book::invalidate();
    }
    fn register_client_commands(&self,_:&mut dyn ClientHost,e:&mut RegisterClientCommandsEvent<'_>){
        e.commands.push(Command::new("mitefps"));
    }
    fn command(&self,h:&mut dyn ClientHost,e:&mut CommandEvent<'_>)->Flow{
        if e.command.trim()!="mitefps"{return Flow::Continue}
        let line=h.client_session().client_frame_stats().map_or_else(
            || "[MITE性能] 客户端目前无帧率数据。".to_owned(), |s| {
                let elapsed=s.frame_time_ns.map_or("无样本".to_owned(),|n|format!("{:.1} ms",n as f64/1e6));
                format!("[MITE性能] 客户端 {:.0} FPS | 最近一帧 {elapsed}",s.fps)
            });
        let _=h.chat_line(Text::literal(line));
        Flow::Cancel
    }
    fn register_commands(&self,_:&mut dyn ServerHost,e:&mut RegisterCommandsEvent<'_>){
        for usage in ["miteperf","miteevent","miteevent teleport on","miteevent teleport off","mitefood"]{e.commands.push(Command::new(usage));}
    }
    fn run_mod_command(&self,h:&mut dyn ServerHost,e:&mut RunModCommandEvent<'_>)->Flow{
        if e.command.literals.first().is_some_and(|s|s=="mitefood"){nutrition::command(h);return Flow::Cancel}
        if e.command.literals.first().is_some_and(|s|s=="miteperf"){
            let (tps,mean)=h.tick_stats();
            let mut samples:Vec<u64>=h.tick_times().into_iter().filter(|n|*n>0).collect();
            samples.sort_unstable();
            let tail=samples.len().checked_sub(1).map(|n|samples[n*95/100] as f64/1e6);
            let view=h.server_view_distance().map_or("未知".to_owned(),|v|v.to_string());
            let sim=h.server_simulation_distance().map_or("未知".to_owned(),|v|v.to_string());
            let line=format!("[MITE性能] 服务端目标 {:.0} TPS | 平均 {:.1} ms/t | P95 {} | 视距 {} | 模拟距离 {}",
                tps,mean,tail.map_or("无样本".to_owned(),|v|format!("{v:.1} ms")),view,sim);
            let _=h.commands().feedback(Text::literal(line));
            return Flow::Cancel
        }
        self.events.command(h,e)
    }
    fn entity_tick_post(&self,h:&mut dyn ServerHost,e:&mut EntityTickPostEvent<'_>){dragon::tick(h,e);nether_restore::tick(h,e);self.skills.tick(h,e);extra_mobs::tick(h,e);new_mobs::tick(h,e);}
    fn entity_leave_level(&self,_:&mut dyn ServerHost,e:&mut EntityLeaveLevelEvent<'_>){if e.dimension=="minecraft:the_end"&&matches!(e.kind,"minecraft:ender_dragon"|"minecraft:player"){dragon::leave(e.entity);}self.skills.leave(e.entity);tool_wear::leave(e.entity);tool_progress::leave(e.entity);extra_mobs::leave(e.entity);new_mobs::leave(e.entity);mite_enchant::leave(e.entity);armor_upgrade::leave(e.dimension,e.entity);}
    fn hears_projectile_impacts(&self,_:&dyn Host,e:&mut HearsProjectileImpactsEvent){e.hears=true;}
    fn projectile_impact(&self,h:&mut dyn ServerHost,e:&mut ProjectileImpactEvent<'_>)->Flow{
        extra_mobs::snowball(h,e);Flow::Continue
    }
    fn living_damage_post(&self,l:&mut dyn LevelRandomHost,e:&mut LivingDamagePostEvent<'_>){dragon::damage(e);self.skills.damage(e);tool_progress::hurt(e);mite_enchant::hit(l,e);armor_upgrade::took_damage(l,e);mob_sounds::damaged(e);}
    fn living_damage_pre(&self,l:&mut dyn LevelRandomHost,e:&mut LivingDamagePreEvent<'_>){armor_upgrade::mitigate(l,e);}
    fn living_knockback(&self,l:&mut dyn LevelRandomHost,e:&mut LivingKnockbackEvent<'_>)->Flow{armor_upgrade::knock(l,e)}
    fn living_incoming_damage(&self,_:&mut dyn LevelRandomHost,e:&mut LivingIncomingDamageEvent<'_>)->Flow{
        if matches!(dragon::incoming(e),Flow::Cancel){return Flow::Cancel}
        if matches!(mob_skills::incoming(e),Flow::Cancel){Flow::Cancel}else{extra_mobs::incoming(e)}
    }
    fn entity_interact(&self,side:HostSide<'_>,e:&mut EntityInteractEvent<'_>)->Option<InteractionResult>{
        if let HostSide::Server(h)=side{village::interact(h,e);}
        (e.kind==extra_mobs::HOUND).then_some(InteractionResult::Consume)
    }
    fn trade_with_villager(&self,h:&mut dyn ServerHost,e:&mut TradeWithVillagerEvent<'_>){village::traded(h,e);}
    fn get_equipment_drop_chance(&self,h:&mut dyn ServerHost,e:&mut GetEquipmentDropChanceEvent<'_>){
        variant_armor::drop_chance(h,e);
    }
    fn entity_join_level(&self,h:&mut dyn ServerHost,e:&mut EntityJoinLevelEvent<'_>)->Flow{
        dragon::join(h,e);nether_restore::join(h,e);mob_progress::adult_only(h,e);armor_upgrade::entity_join(h,e);mob_skills::join(h,e);extra_mobs::join(h,e);new_mobs::join(h,e);mobs::join(h,e)
    }
    fn living_death(&self,h:&mut dyn ServerHost,e:&mut LivingDeathEvent<'_>)->Flow{
        extra_mobs::death(h,e);new_mobs::death(h,e);Flow::Continue
    }
}

