const fs = require('node:fs'), assert=require('node:assert/strict');
const load = p => new WebAssembly.Module(fs.readFileSync(p));
const mods = process.argv.slice(2).map(load);
const align = (x,n) => Math.ceil(x/n)*n;
let dataEnd=256*1024,tableEnd=1;
const layout=mods.map(m=>{
  const b=new Uint8Array(WebAssembly.Module.customSections(m,'dylink.0')[0]);let i=0;
  const leb=()=>{let x=0,s=0;while(i<b.length){let c=b[i++];x|=(c&127)<<s;if(!(c&128))return x>>>0;s+=7;}throw Error('truncated dylink');};
  while(i<b.length){
    const id=leb(),size=leb(),end=i+size;
    if(id===1){const mem=leb(),ma=leb(),tab=leb(),ta=leb();
       const mb=align(dataEnd,2**ma), tb=align(tableEnd,2**ta);
       dataEnd=mb+mem;tableEnd=tb+tab;return {mb,tb};}
    i=end;
  }
  throw Error('no dylink memory info');
});
const memory = new WebAssembly.Memory({initial:Math.ceil(dataEnd/65536), maximum:2048});
const table = new WebAssembly.Table({initial:tableEnd+4096,element:'anyfunc'});
const g = (value,mutable) => new WebAssembly.Global({value:'i32',mutable},value);
const stack=g(256*1024,true);
const symbols = new Map(), instances=[];
const oldWire=JSON.parse(fs.readFileSync('buildenv/horizon/crates/horizon-mod-wasm/src/legacy_abi1.json'));
const cat=(...x)=>Buffer.concat(x);
const u=n=>{const b=Buffer.alloc(4);b.writeInt32LE(n);return b};
const q=n=>{const b=Buffer.alloc(8);b.writeBigUInt64LE(BigInt(n));return b};
const b=n=>Buffer.from([n]);
const s=v=>cat(u(Buffer.byteLength(v)),Buffer.from(v));
const j=v=>cat(u(v.length),Buffer.from(v,'utf16le'));
const yes=x=>cat(b(1),x);
const no=b(0);
const ok=x=>cat(b(0),x??Buffer.alloc(0));
const word=(v,off=0)=>v.toString('utf8',off+4,off+4+v.readInt32LE(off));
const furnace='mite:furnace_vibranium',nether='mite:furnace_netherrack',bench='mite:timed_workbench', em='mite:emerald_enchanting_table', di='mite:diamond_enchanting_table', dis='mite:disassembly_table';
const newBenches=['flint','obsidian','copper','silver','gold','iron','ancient_metal','mithril','adamantium'].map(m=>'mite:workbench_'+m);
const newFurnaces=['clay','hardened_clay','sandstone','cobblestone','obsidian'].map(m=>'mite:furnace_'+m);
const anvilMenu='mite:metal_anvil';
const anvilBlocks=['copper','iron','ancient_metal','mithril','adamantium','vibranium'].flatMap(m=>['','_chipped','_damaged'].map(d=>'mite:anvil_'+m+d));
const allStations=[furnace,nether,bench,em,di,dis,anvilMenu,...newBenches,...newFurnaces];
const menuWidth=id=>[bench,dis,...newBenches].includes(id)?10:[em,di].includes(id)?1:3;
const pos=cat(u(0),u(64),u(0)), level=cat(q(7),u(0),u(0));
const uuid=cat(q(41),q(0)), player=cat(q(7),u(41),uuid);
const names=['#','minecraft:stone',furnace,'minecraft:coal_block','mite:blaze_coal','mite:diamond_chunk','minecraft:coal',nether,'minecraft:ancient_debris','minecraft:netherite_scrap','minecraft:blaze_rod','minecraft:oak_log','mite:flint_hatchet',bench,'minecraft:oak_planks','minecraft:chainmail_chestplate','minecraft:iron_shovel','minecraft:gravel','minecraft:oak_leaves','minecraft:stick','mite:flint_chip','minecraft:sand','minecraft:dirt','minecraft:iron_pickaxe','minecraft:cobblestone','minecraft:flint','mite:mithril_ore','mite:adamantium_ore','mite:raw_mithril','mite:raw_adamantium','mite:mithril_ingot','mite:adamantium_ingot','mite:mithril_pickaxe','mite:adamantium_pickaxe','minecraft:stone_pickaxe','minecraft:gold_nugget','mite:copper_nugget','mite:silver_nugget','mite:mithril_nugget','mite:adamantium_nugget','minecraft:lava_bucket','minecraft:bucket','minecraft:lapis_lazuli','minecraft:quartz','minecraft:emerald','minecraft:diamond','minecraft:zombie','minecraft:cow','mite:vibranium_chestplate','mite:vibranium_war_hammer','mite:vibranium_battle_axe','minecraft:sandstone','mite:anvil_copper','mite:anvil_mithril','mite:copper_pickaxe','mite:mithril_axe','mite:ancient_metal_pickaxe','minecraft:obsidian','minecraft:bedrock','minecraft:air','minecraft:flint_and_steel','mite:mantle','mite:ancient_metal_nugget','mite:ancient_metal_ingot','minecraft:nether_portal','minecraft:skeleton','minecraft:arrow'];
names.push(em,di,dis,'minecraft:iron_ingot','mite:vibranium','minecraft:stone_slab','minecraft:bookshelf','minecraft:golden_apple','minecraft:enchanted_golden_apple','minecraft:potion','minecraft:experience_bottle','minecraft:book','minecraft:enchanted_book','mite:vibranium_sword');
names.push('minecraft:netherrack','minecraft:player','mite:ghoul','mite:wight','mite:shadow','mite:demon_spider','mite:wood_spider','mite:phase_spider','mite:longdead_guardian','minecraft:bow','mite:ancient_metal_sword');
for(const tier of ['leather','chainmail','iron','diamond','netherite'])for(const slot of ['helmet','chestplate','leggings','boots'])names.push('minecraft:'+tier+'_'+slot);
for(const tier of ['rusted_iron','ancient_metal_chainmail','ancient_metal'])for(const slot of ['helmet','chestplate','leggings','boots'])names.push('mite:'+tier+'_'+slot);
for(const t of ['leather','copper','golden','chainmail','iron','diamond','netherite'])for(const a of ['helmet','chestplate','leggings','boots']){
 const key='minecraft:'+t+'_'+a;if(!names.includes(key))names.push(key);
}
for(const a of ['helmet','chestplate','leggings','boots']){
 const key='mite:vibranium_'+a;if(!names.includes(key))names.push(key);
}
for(const metal of ['iron','copper'])for(const a of ['helmet','chestplate','leggings','boots'])names.push('mite:'+metal+'_'+a);
names.push('mite:iron_pickaxe','mite:deepslate_mithril_ore','mite:deepslate_adamantium_ore');
names.push('mite:ghoul_spawn_egg','minecraft:zombie_spawn_egg','minecraft:spawner','minecraft:trial_spawner');
names.push(...newBenches,...newFurnaces,'minecraft:raw_iron','minecraft:clay_ball','minecraft:brick');
names.push('minecraft:copper_ingot','minecraft:wooden_shovel','minecraft:wooden_pickaxe','minecraft:lava','mite:silver_sword','mite:silver_ore','mite:deepslate_silver_ore','mite:silver_ingot',
 'mite:nightwing','mite:vampire_bat','mite:fire_elemental','mite:black_widow_spider');
names.push(anvilMenu,...anvilBlocks.filter(k=>!names.includes(k)));
for(const id of JSON.parse(fs.readFileSync('mite/src/tool_wear_ids.rs','utf8')))if(!names.includes(id))names.push(id);
const armorParts=new Map(), wornSlots=new Map();
let checkArmor=false;
const keys=new Map(names.map((v,i)=>[v,i]));
let disRecipes=false,disReads=0;
const itemId=k=>{assert(keys.has(k),k);return keys.get(k)};
const stackWire=(k,count)=>cat(u(itemId(k)),u(count),no,no);
let declared=new Map(),parts=new Map(),declaredSlots=new Map(),menuParts=new Map(),opens=0,worldBlock=furnace,crouch=false,available=true;
let delayed;
let portalFill='minecraft:air',portalWorld=null,portalDim='minecraft:overworld',portalPlayer=[0,-60,1],portalMoves=[];
let gameTime=0, gameSeed=1,forcedHeld=null,regenChest=null,entityTicks=0;
let repairInv=null,priorRepair=null,denyDeathWrite=false,denySetLevel=false,priorData=null;
let drawnText=[],actionText=[];
let gemHeld=null,xpGain=0,closedTx=[],priorGem=null,bookReads=0,drawItems=[],fx=[],healed=[],targetMob='minecraft:cow',denyXp=false;
let front='dry',dimension,allowRecipe=true,rectangles=[],healthWrites=[],equipmentWrites=[],currentHealth=[],fuses=[],arrowDamage=[],mobNbt=null,nbtMerges=[];
let mode=0,xp=0,hatchet=false,mod,writes=0,foodLevel=20,playerData=u(0),inventory=[];
let progression=false, tagsById=new Map(), equipIds=[], kitWear=[], xpSetPoints=null;
let artificialCombat=false, teleportSucceeds=true, teleports=[];
let artificialAi=false, nearPlayer=2, spawnCalls=[], handSwaps=[], observedTargets=[];
let timed=false, hazard=false, darkSky=15, cannotLand=false;
let nativeSpawnerWire=null,spawnerPatches=[];
let newFire=[],newWear=[],lavaContact=false,waterContact=false,newRemovals=[];
let limits=[70,10,15,5,5,5,20], limitWrites=[], weatherWrites=[], damageWrites=[];
const fl=x=>{const d=Buffer.alloc(4);d.writeFloatLE(x);return d;};
const fd=x=>{const d=Buffer.alloc(8);d.writeDoubleLE(x);return d;};
const north=cat(u(0),u(64),u(-1));
const skinPose={x:0,y:0,z:0,x_rot:0,y_rot:0,z_rot:0,x_scale:1,y_scale:1,z_scale:1};
const modelChild={...skinPose,visible:true,skip_draw:false,polygons:[],children:[],initial_pose:skinPose};
const modelRoot={...modelChild,children:[['head',modelChild],['body',modelChild]]};
let skinAvailable=false;const skinDraw=[];
let caveMode=null; const caveSpawn=[];
const diagnosticChat=[];
let perfProbe;
let enchantAtlas=true; const enchantDraw=[];
const host={
  host(id,ptr,len,out,cap){
    const [owner,method]=oldWire.imports[id]??[],x=Buffer.from(memory.buffer,ptr,len);
    const r=y=>{if(y.length>cap)delayed=y;else y.copy(Buffer.from(memory.buffer),out);return y.length;};
    if(perfProbe)perfProbe.push(method);
    switch(method){
      case 'bake_layer':{
        assert(['minecraft:zombie#main','minecraft:zombie_baby#main','minecraft:wolf#main','minecraft:wolf_baby#main'].includes(word(x)));
        return r(yes(s(JSON.stringify(modelRoot))));
      }
      case 'model_part':{
        const model=JSON.parse(word(x)),asset=word(x,4+x.readUInt32LE(0));
        skinDraw.push({model,asset});
        return r(b(Number(skinAvailable)));
      }
      case 'push':
      case 'pop':
      case 'scale':
      case 'translate':
        if(owner==='BlockEntityDrawContext')return 0;
        throw Error('unexpected '+owner+'.'+method);
      case 'declare_block_entity_type': {
         const name='mite:'+word(x);
         assert(allStations.includes(name));
         const k=12+declared.size;
         declared.set(k,name);
         return r(u(k));
      }
      case 'attach_block_entity_part': {
         const name=declared.get(x.readUInt32LE(0));
         assert(name);
         parts.set(name,Buffer.from(x.subarray(-8)));return r(ok());
      }
      case 'block_key':
         assert.equal(owner,'Registrar');
         return r(u(itemId(word(x))));
      case 'block_container': {
         assert.equal(owner,'Registrar');
         const name=names[x.readUInt32LE()];
         assert(allStations.includes(name)||anvilBlocks.includes(name));
         if(anvilBlocks.includes(name))assert.equal(Number(x.readBigUInt64LE(4)),3);
         declaredSlots.set(anvilBlocks.includes(name)?anvilMenu:name,Number(x.readBigUInt64LE(4)));
         assert(x.includes(Buffer.from(anvilBlocks.includes(name)?anvilMenu:name)));return 0;
      }
      case 'attach_item_part':armorParts.set(names[x.readUInt32LE()],Buffer.from(x.subarray(-8)));return 0;
      case 'attach_menu_part':
         assert(allStations.includes(word(x)));menuParts.set(word(x),Buffer.from(x.subarray(-8)));return 0;
      case 'add_dimension':dimension=word(x);assert(x.includes(Buffer.from('minecraft:overworld')));assert(x.includes(Buffer.from('mite:underworld_caverns')));assert(x.includes(Buffer.from('mite:underworld_stone')));return 0;
      case 'level_recipe_for':{
         assert(x.includes(Buffer.from('crafting')));
         if(!allowRecipe)return r(ok(no));
         return r(ok(yes(cat(s('minecraft'),s('oak_planks'),stackWire('minecraft:oak_planks',4),u(9),Buffer.alloc(9),fl(0),u(0)))));
      }
      case 'local_player':
      case 'player':return r(yes(player));
      case 'entity':return r(yes(cat(q(7),u(x.readUInt32LE(0)))));
      case 'entity_tags':return r(yes(cat(u((tagsById.get(x.readUInt32LE(8))??[]).length),...(tagsById.get(x.readUInt32LE(8))??[]).map(s))));
      case 'entity_add_tag':{const id=x.readUInt32LE(8),tags=tagsById.get(id)??[];tags.push(word(x,12));tagsById.set(id,tags);return r(b(1));}
      case 'entity_level':return r(yes(level));
      case 'entity_position':if(timed)return r(yes(cat(fd(0.5),fd(44),fd(0.5))));return r(yes(x.readUInt32LE(8)===(artificialAi?41:43)?cat(fd(nearPlayer),fd(64),fd(0)):cat(fd(0),fd(64),fd(0))));
      case 'mob':return r(yes(x));
      case 'mob_target':return r(no); // cover the real single-player no-target read fallback
      case 'level_online_players':return r(yes(cat(u(1),player)));
      case 'living_has_line_of_sight':return r(yes(b(1)));
      case 'level_entities_in':return r(yes(caveMode?.crowd?cat(u(3),cat(q(7),u(98)),cat(q(7),u(99)),cat(q(7),u(100))):u(0)));
      case 'level_spawn_flags':return r(yes(cat(b(1),b(1))));
      case 'level_game_rule':return r(ok(yes(cat(u(0),b(Number(caveMode?.rules!==false))))));
      case 'level_can_spawn_entities_in_chunk':return r(yes(b(Number(caveMode?.loaded!==false))));
      case 'level_spawn_mob':{
        const name=word(x,16),j=20+Buffer.byteLength(name);
        if(caveMode)caveSpawn.push([name,x.readDoubleLE(j),x.readDoubleLE(j+8),x.readDoubleLE(j+16)]);
        spawnCalls.push(name);return r(yes(cat(q(7),u(99))));
      }
      case 'mob_set_target':observedTargets.push(x.readUInt32LE(8));return r(b(1));
      case 'level_is_loaded':return r(b(Number(!cannotLand)));
      case 'level_has_collisions':if(timed)return r(yes(b(0)));return r(yes(b(Number(x.readDoubleLE(48)-x.readDoubleLE(24)<.2))));
      case 'living_random_teleport':teleports.push(x.readUInt32LE(8));return r(b(Number(teleportSucceeds)));
      case 'entity_play_sound':return r(b(1));
      case 'entity_set_remaining_fire_ticks':newFire.push([x.readUInt32LE(8),x.readInt32LE(12)]);return r(b(1));
      case 'entity_fire_ticks':return r(yes(u(0)));
      case 'entity_is_in_lava':return r(yes(b(Number(lavaContact))));
      case 'entity_is_in_water':return r(yes(b(Number(waterContact))));
      case 'entity_discard':newRemovals.push(x.readUInt32LE(8));return r(b(1));
      case 'mob_set_can_pick_up_loot':case 'mob_move_to':case 'mob_look_at':return r(b(1));
      case 'level_difficulty':return r(yes(s(caveMode?.difficulty??'normal')));
      case 'living_hurt_and_break':newWear.push(x.readInt32LE(x.length-4));return r(no);
      case 'player_tell':return r(ok(b(1)));
      case 'living_is_sleeping':case 'entity_is_passenger':return r(yes(b(0)));
      case 'level_brightness':return r(yes(u(caveMode?.light??darkSky)));
      case 'level_set_weather':weatherWrites.push([x.readInt32LE(16),x.readInt32LE(20),x[24],x[25]]);return r(b(1));
      case 'level_spawn_limits':return r(yes(cat(...limits.map(u))));
      case 'level_set_spawn_limits':limits=Array.from({length:7},(_,i)=>x.readUInt32LE(16+i*4));limitWrites.push(limits);return r(b(1));
      case 'level_dimension_shape':return r(yes(cat(u(-64),u(384),u(384),no,no)));
      case 'level_world_border':return r(yes(cat(fd(-300),fd(-300),fd(300),fd(300))));
      case 'entity_hurt':damageWrites.push(word(x,12));return r(yes(b(1)));
      case 'living_set_attribute_base':healthWrites.push([word(x,12),x.readDoubleLE(x.length-8)]);return r(b(1));
      case 'living_set_health':currentHealth.push(x.readFloatLE(x.length-4));return r(b(1));
      case 'entity_nbt':return r(mobNbt?yes(mobNbt):no);
      case 'entity_merge_nbt':{
         nbtMerges.push(Buffer.from(x.subarray(12)));
         return r(b(1));
      }
      case 'projectile':return r(yes(x));
      case 'projectile_owner':return r(yes(cat(q(7),u(41))));
      case 'projectile_base_damage':return r(yes(fd(2)));
      case 'projectile_set_base_damage':arrowDamage.push(x.readDoubleLE(x.length-8));return r(b(1));
      case 'living_set_equipment':
        if(checkArmor&&x.readUInt32LE(8)===41){const slot=x.readUInt32LE(12);wornSlots.set(slot,Buffer.from(x.subarray(17)));return r(ok(b(1)));}
      case 'living_set_hand_item':if(artificialAi&&method==='living_set_hand_item')handSwaps.push(names[x.readUInt32LE(17)]);equipmentWrites.push(method);if(progression){equipIds.push(names[x.readUInt32LE(17)]);if(x[25])kitWear.push(x.readUInt32LE(26));}return r(ok(b(1)));
      case 'player_food':return r(yes(cat(u(foodLevel),fl(5),fl(0))));
      case 'player_set_food_level':foodLevel=x.readInt32LE(28);return r(b(1));
      case 'player_set_saturation':return r(b(1));
      case 'size':return r(cat(fl(400),fl(300)));
      case 'fill':rectangles.push(x.readUInt32LE(16));return 0;
      case 'enchantments_compatible': return r(b(1));
      case 'item_default_component': {
         const component=word(x,4),item=names[x.readUInt32LE(0)];
         if(component==='minecraft:enchantable')return r(yes(cat(u(3),u(12))));
         const speed={'minecraft:stone_pickaxe':4,'minecraft:iron_pickaxe':6,'mite:iron_pickaxe':6,
                      'mite:mithril_pickaxe':8,'mite:adamantium_pickaxe':9,'mite:flint_hatchet':3,'minecraft:iron_shovel':6,'minecraft:wooden_shovel':2}[item];
         if(component!=='minecraft:tool'||!speed)return r(no);
         const tag='#minecraft:mineable/'+(item.endsWith('hatchet')?'axe':item.endsWith('shovel')?'shovel':'pickaxe');
         return r(yes(cat(u(10),u(2),j('default_mining_speed'),u(3),u(1),j('rules'),u(9),u(1),
            u(10),u(3),j('blocks'),u(8),j(tag),j('speed'),u(5),fl(speed),j('correct_for_drops'),u(1),b(1))));
      }
      case 'living_attribute_value':return r(yes(fd(4)));
      case 'acting_player':return r(yes(player));
      case 'player_game_mode':return r(yes(u(mode)));
      case 'player_experience':return r(yes(cat(u(xp),fl(0),u(0))));
      case 'living':return r(yes(x));
      case 'block_in_tag':{
        const tag=word(x,4),id=names[x.readUInt32LE()];
        return r(yes(b(Number(tag==='minecraft:logs'&&id==='minecraft:oak_log'||tag==='minecraft:leaves'&&id==='minecraft:oak_leaves'||tag==='minecraft:mineable/pickaxe'&&(id==='minecraft:stone'||id==='minecraft:sandstone'||id.endsWith('_ore'))||tag==='minecraft:mineable/axe'&&id==='minecraft:oak_log'||tag==='minecraft:mineable/shovel'&&['minecraft:dirt','minecraft:sand','minecraft:gravel'].includes(id)))));
      }
      case 'player_persistent_data':return r(yes(playerData));
      case 'player_set_persistent_data':if(denyDeathWrite)return r(cat(b(1),u(2)));playerData=Buffer.from(x.subarray(28));return r(ok());
      case 'player_set_experience_levels':if(denySetLevel)return r(b(0));xp=x.readInt32LE(28);return r(b(1));
      case 'player_inventory_slots':{const rows=repairInv?Array.from(repairInv):inventory.map((s,i)=>[i,s]);return r(yes(cat(u(rows.length),...rows.map(([slot,s])=>cat(u(slot),s)))));}
      case 'living_equipment':{
         if(checkArmor&&x.readUInt32LE(8)===41){const entry=wornSlots.get(x.readUInt32LE(12));return r(entry?yes(entry):no);}
         return r(regenChest?yes(regenChest):no);
      }
      case 'player_set_experience_points':xpSetPoints=x.readInt32LE(28);return r(b(1));
      case 'entity_tick_count':return r(yes(u(entityTicks)));
      case 'living_health':return r(yes(fl(progression?20:2)));
      case 'living_max_health':return r(yes(fl(progression?(healthWrites.at(-1)?.[1]??20):6)));
      case 'living_weapon_item':return r(no);
      case 'living_hand_item':return r(gemHeld?yes(gemHeld):forcedHeld?yes(stackWire(forcedHeld,1)):hatchet?yes(stackWire('mite:flint_hatchet',1)):no);
      case 'living_attribute_base':return r(yes(fd(20)));
      case 'living_attribute_modifiers':return r(yes(mod?cat(u(1),mod):u(0)));
      case 'living_replace_attribute_modifier':{const off=16+x.readUInt32LE(12);mod=Buffer.from(x.subarray(off,x.length-4));writes++;return r(b(1));}
      case 'living_remove_attribute_modifier':mod=undefined;return r(b(1));
      case 'player_level':return r(yes(level));
      case 'dimension':return r(cat(b(1),u(portalDim==='minecraft:overworld'?0:portalDim==='mite:underworld'?1:2),s(portalDim)));
      case 'level':return r(yes(level));
      case 'level_game_time':return r(yes(q(gameTime)));
      case 'level_day_time':return r(yes(q(gameTime)));
      case 'level_seed':return r(yes(q(gameSeed)));
      case 'block_metadata_property':
        assert.equal(word(x,6),'facing');
        return r(ok(yes(s('north'))));
      case 'level_fluid_state':
        if(artificialCombat)return r(yes(cat(u(0),b(0),no,no)));
        assert.deepEqual(x,cat(level,north));
        return r(front==='water'?yes(cat(u(9),b(8),no,b(1))):no);
      case 'fluid_key_id':assert.equal(x.readUInt32LE(),9);return r(s('minecraft:water'));
      case 'fluid_in_tag':assert.equal(word(x),'minecraft:water');return r(yes(b(1)));
      case 'level_block_face_sturdy':
        if(timed)return r(yes(b(Number(x.readInt32LE(20)===43))));
        if(portalWorld)return r(yes(b(Number(!['minecraft:air','minecraft:lava','minecraft:nether_portal'].includes(portalWorld.get([x.readInt32LE(16),x.readInt32LE(20),x.readInt32LE(24)].join(','))||portalFill)))));
        assert.deepEqual(x,cat(level,north,u(3),u(0)));
        return r(yes(b(Number(front==='solid'))));
      case 'level_block_state': {
         const key=timed?(x.readInt32LE(20)===43?(hazard?'minecraft:netherrack':'minecraft:stone'):'minecraft:air'):portalWorld?portalWorld.get([x.readInt32LE(16),x.readInt32LE(20),x.readInt32LE(24)].join(','))||portalFill:worldBlock;
         return r(yes(cat(u(itemId(key)),Buffer.alloc(2))));
      }
      case 'block_state_id':{
         const name=word(x).split('[')[0];
         return r(yes(cat(u(itemId(name)),Buffer.alloc(2))));
      }
      case 'level_set_block':{
         assert(portalWorld);
         const key=[x.readInt32LE(16),x.readInt32LE(20),x.readInt32LE(24)].join(',');
         portalWorld.set(key,names[x.readUInt32LE(28)]);
         return r(ok(b(1)));
      }
      case 'entity_block_position':return r(yes(cat(...portalPlayer.map(u))));
      case 'entity_set_velocity':case 'entity_reset_fall_distance':return r(b(1));
      case 'entity_teleport_to_level':{
          const target=word(x,12),start=16+Buffer.byteLength(target);
          portalMoves.push([target,x.readDoubleLE(start+8)]);
          return r(b(1));
      }
      case 'entity_teleport_to':portalMoves.push(['land',x.readDoubleLE(20)]);return r(b(1));
      case 'block_key_id':return r(s(names[x.readUInt32LE()]));
      case 'block_entity':return r(available?yes(cat(level,pos,q(17))):no);
      case 'block_entity_data':return r(nativeSpawnerWire?yes(nativeSpawnerWire):no);
      case 'block_entity_merge_data':spawnerPatches.push(x);return r(ok(b(1)));
      case 'entity_is_shift_key_down':return r(yes(b(Number(crouch))));
      case 'player_open_menu':
         assert.deepEqual(x,cat(player,level,pos,q(17)));
         opens++;
         return r(ok(b(1)));
      case 'item_key_id':return r(s(names[x.readUInt32LE(0)]));
      case 'item_key':{
         if(owner==='Registrar')return r(u(itemId(word(x))));
         const k=word(x)+':'+word(x,4+x.readUInt32LE(0));
         return r(keys.has(k)?yes(u(itemId(k))):no);
      }
      case 'player_selected_slot':return r(yes(q(0)));
      case 'transaction_open':priorGem=gemHeld;priorRepair=repairInv?new Map(repairInv):null;priorData=playerData;return r(cat(q(7),q(9)));
      case 'transaction_close':
         closedTx.push(x[16]);
         if(!x[16]){gemHeld=priorGem;repairInv=priorRepair;playerData=priorData;}
         return 0;
      case 'player_set_inventory_slot':
         const index=x.readUInt32LE(28),newStack=x[32]?Buffer.from(x.subarray(33)):null;
         if(repairInv&&index!==0){if(newStack)repairInv.set(index,newStack);else repairInv.delete(index);}
         else gemHeld=newStack;
         return r(ok());
      case 'player_give_experience_points':
         if(denyXp)return r(b(0));
         xpGain+=x.readUInt32LE(28);return r(b(1));
      case 'client_frame_stats':return r(yes(cat(fl(42),q(1200),yes(q(24000000)))));
      case 'chat_line':diagnosticChat.push(x.toString('utf8'));return r(ok());
      case 'player_action_bar':actionText.push(Buffer.from(x));return r(ok(b(1)));
      case 'item_crafting_remainder':return r(no);
      case 'recipes_of_type':{
         assert.equal(word(x),'minecraft:crafting');
         if(disRecipes){
           disReads++;
           const ing=(...candidates)=>cat(u(candidates.length),...candidates.map(s),u(candidates.length),...candidates.map(s),no,no,no,no);
           const rec=(name,result,batch,ins,json={type:'minecraft:crafting_shaped'})=>
             cat(s(name),s('minecraft:crafting'),s(''),u(ins.length),...ins.map(i=>ing(...[].concat(i))),u(1),stackWire(result,batch),no,no,no,s(JSON.stringify(json)));
           const all=[
            rec('minecraft:iron_pickaxe','minecraft:iron_pickaxe',1,[...Array(3).fill('minecraft:iron_ingot'),...Array(2).fill('minecraft:stick')]),
            rec('mite:vibranium_sword','mite:vibranium_sword',1,['mite:vibranium','mite:vibranium','minecraft:stick']),
            rec('minecraft:slab_test','minecraft:stone_slab',6,['minecraft:stone','minecraft:stone','minecraft:stone']),
            rec('minecraft:plank_a','minecraft:oak_planks',4,['minecraft:oak_log']),
            rec('minecraft:plank_b','minecraft:oak_planks',4,['minecraft:stick']),
            rec('minecraft:bowl_test','minecraft:bucket',1,['minecraft:iron_ingot']),
            rec('minecraft:alternative','minecraft:stone_pickaxe',1,[['minecraft:cobblestone','minecraft:stone'],'minecraft:stick'])
           ];
           return r(cat(u(all.length),...all));
         }
         bookReads++;
         const i=cat(u(1),s('minecraft:oak_log'),u(1),s('minecraft:oak_log'),no,no,no,no);
         return r(cat(u(1),s('minecraft:oak_planks'),s('minecraft:crafting_shapeless'),s('wood'),u(1),i,u(1),stackWire('minecraft:oak_planks',4),no,no,no,s('{}')));
      }
      case 'sprite':if(owner==='DrawContext'){enchantDraw.push(word(x));return r(b(Number(enchantAtlas)));}return r(b(0));
      case 'quad':return 0;
      case 'text_width':return r(fl(6*[...word(x)].length));
      case 'cursor':return r(cat(fl(90),fl(60)));
      case 'text':drawnText.push(word(x));return 0;
      case 'item':drawItems.push(names[x.readUInt32LE(0)]);return r(b(1));
      case 'entity_kind':return r(yes(u(itemId(caveMode?.crowd?'minecraft:zombie':(artificialAi||checkArmor)&&x.readUInt32LE(8)===41?'minecraft:player':targetMob))));
      case 'entity_type_key_id':return r(s(names[x.readUInt32LE(0)]));
      case 'entity_type_in_tag':return r(b(Number(targetMob==='minecraft:zombie')));
      case 'effect_key':return r(yes(u(({'minecraft:slowness':20,'minecraft:poison':22,'minecraft:darkness':23})[word(x)]??21)));
      case 'living_add_effect':fx.push(Buffer.from(x));return r(b(1));
      case 'living_heal':healed.push(x.readFloatLE(12));return r(b(1));
      case 'max_stack_size':return r(yes(u(64)));
      case 'max_damage':{
        const name=names[x.readUInt32LE()];
        const m=/^mite:(rusted_iron|ancient_metal_chainmail|ancient_metal)_(helmet|chestplate|leggings|boots)$/.exec(name??'');
        if(name==='mite:mithril_pickaxe')return r(yes(u(76800)));
        return r(yes(u(m?({'rusted_iron':8,'ancient_metal_chainmail':16,'ancient_metal':32})[m[1]]*({helmet:5,chestplate:8,leggings:7,boots:4})[m[2]]:200)));
      }
    }
    if(id>>>0===0xffffff02)return 0;
    if(id>>>0===0xffffff03)throw Error('guest panic: '+x.subarray(4).toString());
    throw Error('unexpected import '+id+' '+owner+'::'+method);
  },
  host_reply(ptr){assert(delayed);delayed.copy(Buffer.from(memory.buffer),ptr);delayed=undefined;}
};

for(const [i,m] of mods.entries()){
   const own=new Set(WebAssembly.Module.exports(m).map(x=>x.name));
   const links={},resolved=[];
   for(const {module:mod,name} of WebAssembly.Module.imports(m)){
      const sym=symbols.get(name); let value;
      if(mod==='horizon') value=host[name];
      else if(mod==='env'){
        value=({memory,__indirect_function_table:table,__stack_pointer:stack,__memory_base:g(layout[i].mb,false),__table_base:g(layout[i].tb,false),
          __heap_base:g(align(dataEnd,16),false),__data_end:g(align(dataEnd,16),false),__heap_end:g(memory.buffer.byteLength,false)})[name]??sym?.v;
      }else if(mod==='GOT.mem'){
        if(name==='__heap_base'||name==='__data_end') value=g(align(dataEnd,16),true);
        else if(name==='__heap_end') value=g(memory.buffer.byteLength,true);
        else if(sym)value=g(sym.base+sym.v.value,true);
        else {assert(own.has(name), name);value=g(0,true);resolved.push(e=>{value.value=layout[i].mb+e[name].value;});}
      }else if(mod==='GOT.func'){
        const slot=tableEnd++;value=g(slot,true);
        if(sym)table.set(slot,sym.v);
        else {assert(own.has(name),name);resolved.push(e=>table.set(slot,e[name]));}
      }
      assert(value,mod+'.'+name+' unresolved');
      (links[mod]??={})[name]=value;
   }
   const e=new WebAssembly.Instance(m,links).exports;instances.push(e);
   resolved.forEach(f=>f(e));
   for(const [name,v] of Object.entries(e)){
      if(name.startsWith('__wasm_') || name==='memory')continue;
      if(!symbols.has(name))symbols.set(name,{v,base:layout[i].mb});
   }
}
for(const name of ['__wasm_start','__wasm_apply_data_relocs','__wasm_call_ctors']){
   for(const e of instances)e[name]?.();
}
const e=instances.at(-1);
assert.equal(e.horizon_mod_abi(),1);
const layoutHash=BigInt.asUintN(64,e.horizon_layout());
assert(layoutHash>0n);
const init=e.horizon_in(4);
new DataView(memory.buffer).setUint32(init,0,true);
const initResult=BigInt.asUintN(64,e.horizon_hook(0xffffff00));
assert.equal(Number(initResult&0xffffffffn),0,"initialize hook failed");
const ptr=e.horizon_in(64);
assert(Number.isInteger(ptr)&&ptr>0&&ptr<memory.buffer.byteLength);
console.log('WASM instantiated with NCLR stock standard library; constructors, ABI and input-buffer smoke test passed; guest layout '+ layoutHash);

function legacyCall(id, bytes) {
    const p=e.horizon_in(bytes.length);
    new Uint8Array(memory.buffer,p,bytes.length).set(bytes);
    const wire=BigInt.asUintN(64,e.horizon_hook(id));
    const ptr=Number(wire>>32n),len=Number(wire&0xffffffffn);
    if(len===0xffffffff){
        const error=new DataView(memory.buffer).getUint32(ptr,true);
        throw Error('hook '+id+' refused: '+Buffer.from(memory.buffer,ptr+4,error).toString());
    }
    return Buffer.from(new Uint8Array(memory.buffer,ptr,len));
}
assert.equal(layoutHash,7170628247135325645n);
assert(legacyCall(15,u(0)).includes(Buffer.from('mitefps')),'local performance command is registered');
legacyCall(14,cat(s('mitefps'),no));
assert.equal(diagnosticChat.length,1);
assert(diagnosticChat[0].includes('42 FPS') && diagnosticChat[0].includes('24.0 ms'));
console.log('PASS: local /mitefps reports native frame statistics without sending chat to the server.');
const bookTab=tab=>legacyCall(327,cat(s(tab),no,u(0)));
const tabWire=bookTab('mite:enchantments');
assert.equal(tabWire.readUInt32LE(1),27,'17 MITE enchants and ten special variants, once each');
assert.deepEqual(bookTab('mite:materials'),cat(no,u(0)));
assert.deepEqual(bookTab('minecraft:ingredients'),cat(no,u(0)));
const sampleBook=cat(u(itemId('minecraft:enchanted_book')),u(1),no,yes(cat(u(1),j('minecraft:stored_enchantments'),u(10),u(1),j('mite:stun'),u(3),u(5))));
assert(tabWire.includes(sampleBook),'real maximum-level Stun V book');
console.log('PASS: 27 real creative enchanted books only in the MITE enchantments tab.');
const mobFrame=k=>cat(u(84),s(k),no,no,Buffer.alloc(7*4),u(0),u(0),b(1));
const skinPre=k=>legacyCall(546,cat(mobFrame(k),Buffer.alloc(204)));
const defaultMask=skinPre('minecraft:zombie');
assert.deepEqual(skinPre('mite:ghoul'),defaultMask);
legacyCall(357,Buffer.alloc(0));
assert.deepEqual(skinPre('mite:ghoul'),defaultMask,'missing texture keeps default model');
skinAvailable=true;
for(const k of ['ghoul','revenant','wight','shadow']){
 assert.notDeepEqual(skinPre('mite:'+k),defaultMask);
 assert.equal(skinDraw.at(-1).asset,'mite:entity/'+k);
}
assert.deepEqual(skinPre('minecraft:zombie'),defaultMask);
const fpSkin=(x=0)=>[x,0,0,0,0,0,1,1,1].map(fl);
const posed=cat(...Array.from({length:12},(_,i)=>i===0||i===2?yes(cat(u(i),...fpSkin(5+i),no)):no));
legacyCall(545,cat(mobFrame('mite:ghoul'),yes(posed)));
assert.equal(skinDraw.at(-1).model.children[0][1].x,5);
assert.equal(skinDraw.at(-1).model.children[1][1].x,7);
for(const k of ['hellhound','dire_wolf']){
 assert.notDeepEqual(skinPre('mite:'+k),defaultMask);
 assert.equal(skinDraw.at(-1).asset,'mite:entity/'+k);
}
console.log('PASS: actual guest texture hooks use only variant sprites and copy exact posed parts; missing sprites never hide zombies.');
legacyCall(1,Buffer.alloc(3));
assert.equal(declared.size,allStations.length);assert.equal(dimension,"underworld");
for(const name of allStations) {
 assert.equal(declaredSlots.get(name),menuWidth(name));
 const part=parts.get(name);
 assert(menuParts.has(name)&&part);
 assert.equal(legacyCall(693,cat(part,s(name),no))[0],1);
 const screen=legacyCall(696,cat(part,s(name)));
 assert.equal(screen[0],1);
 assert.equal(screen.readUInt32LE(9),menuWidth(name));
}

// Screen ABI regression for both tables: actual vanilla atlas and precise
// option hit boxes; the decorative left panel does not buy an enchantment.
for(const name of [em,di]){
  const data=cat(u(4),u(100),u(0),u(300),u(15)), meta=cat(parts.get(name),s(name),data);
  enchantDraw.length=0;
  legacyCall(697,cat(meta,fl(10),fl(20)));
  assert(enchantDraw.includes('gui/container/enchanting_table'));
  assert(enchantDraw.some(k=>k.endsWith('/enchantment_slot_highlighted'))===false);
  assert(enchantDraw.some(k=>k.endsWith('/enchantment_slot_disabled')));
  assert(enchantDraw.some(k=>k.endsWith('/level_3')));
  assert(enchantDraw.includes('font/ascii_sga'));
  enchantAtlas=false;legacyCall(697,cat(meta,fl(0),fl(0)));enchantAtlas=true;
  const tap=(x,y)=>legacyCall(698,cat(meta,fl(x),fl(y),no));
  assert.equal(tap(60,14).readInt32LE(1),370);
  assert.equal(tap(167.9,70.9).readInt32LE(1),372);
  for(const at of [[59,14],[65,34],[35,47],[65,71],[8,84]])assert.equal(tap(...at)[0],0);
}
console.log('PASS: both MITE enchant screens draw the vanilla atlas and hit only enabled option rectangles.');

const use=(hand=0,at=[0,0,0])=>legacyCall(25,cat(u(0),u(1),u(0),cat(...at.map(u)),Buffer.alloc(24+12+1),u(hand),no,uuid,u(41),u(0),u(0),u(0),no));
const eggClick=(k)=>legacyCall(25,cat(u(0),u(1),u(0),pos,Buffer.alloc(24+12+1),u(0),yes(stackWire(k,1)),uuid,u(41),u(0),u(0),u(0),no));
{
 const prior=worldBlock;
 for(const block of ['minecraft:spawner','minecraft:trial_spawner']){
    worldBlock=block;
    assert.equal(eggClick('mite:ghoul_spawn_egg')[0],1);
    assert.equal(eggClick('minecraft:zombie_spawn_egg')[0],0);
 }
 worldBlock='minecraft:stone';
 assert.equal(eggClick('mite:ghoul_spawn_egg')[0],0,'ground passes through to native egg spawn');
 worldBlock=prior;
 console.log('PASS: variant eggs reach native ground use; protect both spawner types without changing vanilla eggs.');
}

use();assert.equal(opens,1);
use(1);assert.equal(opens,1);
crouch=true;use();assert.equal(opens,1);crouch=false;
available=false;use();assert.equal(opens,1);available=true;
worldBlock='minecraft:stone';use();assert.equal(opens,1);worldBlock=nether;use();assert.equal(opens,2);worldBlock=furnace;

{
 const prior=opens;
 for(const station of [...newBenches,...newFurnaces]){worldBlock=station;use();}
 assert.equal(opens-prior,14,'all new tiered stations open real menus');
 worldBlock=furnace;
}
let beforeTables=opens;
worldBlock=em;use();assert.equal(opens,beforeTables+1);
worldBlock=di;use();assert.equal(opens,beforeTables+2);
worldBlock=bench;use();assert.equal(opens,beforeTables+3);
worldBlock=furnace;
const compound=(v)=>cat(u(Object.keys(v).length),...Object.entries(v).map(([k,n])=>cat(j(k),typeof n==='string'?cat(u(8),j(n)):cat(u(3),u(n)))));
const optSlots=(items)=>cat(u(items.length),...items.map(s=>s?yes(s):no));
const state=(kind,nbt,items,data=[0,0,0])=>cat(s(kind),compound(nbt),optSlots(items),u(data.length),...data.map(u),q(7),q(0),no);
const counts=(bytes,expected)=>assert(bytes.includes(optSlots(expected)),'wrong slot contents: '+bytes.toString('hex'));
function intIn(raw,key){const k=raw.indexOf(j(key));assert(k>=0,key);const off=k+j(key).length;assert.equal(raw.readUInt32LE(off),3);return raw.readInt32LE(off+4);}
const coal=stackWire('minecraft:coal_block',2),heatFuel=stackWire('mite:blaze_coal',2);
const lowFuel=stackWire('minecraft:coal',2),empty=[coal,heatFuel,null];
const tick=(nbt,items,kind=furnace)=>legacyCall(694,cat(parts.get(kind),u(0),pos,state(kind,nbt,items)));

{
 const clayAsh='mite:furnace_clay', obs='mite:furnace_obsidian';
 const brick=stackWire('minecraft:brick',1), cl=stackWire('minecraft:clay_ball',1);
 const rawFe=stackWire('minecraft:raw_iron',1);
 const simple=tick({mite_input:'minecraft:clay_ball',mite_burn:100,mite_heat:1,mite_cook:199},[cl,null,null],clayAsh);
 counts(simple,[null,null,brick]);
 const rejected=tick({mite_input:'minecraft:raw_iron'},[rawFe,heatFuel,null],clayAsh);
 counts(rejected,[rawFe,heatFuel,null]);
 const needed=stackWire('mite:deepslate_mithril_ore',1);
 const finished=tick({mite_input:'mite:deepslate_mithril_ore',mite_burn:100,mite_heat:3,mite_cook:265},[needed,null,null],obs);
 counts(finished,[null,null,stackWire('mite:mithril_ingot',1)]);
 const high=stackWire('mite:deepslate_adamantium_ore',1);
 counts(tick({mite_input:'mite:deepslate_adamantium_ore'},[high,heatFuel,null],obs),[high,heatFuel,null]);
 console.log('PASS: active new ovens and obsidian furnace obey the original one/three heat caps.');
}

// Exercise the same mutable WASM hook the touchscreen enchanting menu calls.
const enchantMenu=(table,item,row=2)=>legacyCall(700,cat(parts.get(table),uuid,u(41),pos,u(370+row),state(table,{},[item],[0,0,0,0]),no));
let apple=stackWire('minecraft:golden_apple',1), enchantedApple=stackWire('minecraft:enchanted_golden_apple',1);
let appleMenu=tick({},[apple],di);
assert(appleMenu.includes(cat(u(4),u(200),u(200),u(200),u(0))));
mode=0;xp=10;xpSetPoints=null;
counts(enchantMenu(em,apple),[apple]);assert.equal(xp,10);assert.equal(xpSetPoints,null);
xp=20; xpSetPoints=null;
counts(enchantMenu(di,apple),[enchantedApple]);assert.equal(xp,15);assert.equal(xpSetPoints,35);
xp=20;denySetLevel=true;
counts(enchantMenu(em,apple),[apple]);assert.equal(xp,20);denySetLevel=false;
mode=1;xp=0;counts(enchantMenu(em,apple,0),[enchantedApple]);assert.equal(xp,0);
counts(enchantMenu(em,stackWire('minecraft:potion',1)),[stackWire('minecraft:experience_bottle',1)]);
counts(enchantMenu(em,stackWire('minecraft:golden_apple',2)),[stackWire('minecraft:golden_apple',2)]);
let lib=new Map();
for(let y=64;y<=67;y++){
  for(let x=-2;x<=2;x++) for(let z=-2;z<=2;z++)
   if(Math.abs(x)+Math.abs(z)===3|| Math.max(Math.abs(x),Math.abs(z))===2&&Math.min(Math.abs(x),Math.abs(z))===0)
    lib.set([x,y,z].join(','),'minecraft:bookshelf');
}
portalWorld=lib;
let sword=stackWire('mite:vibranium_sword',1);
let offers=tick({},[sword],di);
assert(offers.includes(cat(u(15800),u(48))), 'four rows give 15800 XP last offer');
let result=enchantMenu(di,sword);
assert(result.includes(j('minecraft:enchantments')) && result.includes(j('mite_enchant_roll')));
lib.set('0,65,0','minecraft:stone');
assert(tick({},[sword],di).includes(cat(u(13400),u(36))), 'table top obstruction blocks fourth row');
portalWorld=null;mode=0;xp=0;
console.log('PASS: two MITE menus, exact gold apple XP charge/denial/creative/idempotence, water bottle, 15800 max and four-shelf clearance.');

// Actual packed table button / tick with mocked recipe snapshots.
disRecipes=true;
const insert=(s,ready=null)=>[s,ready,...Array(8).fill(null)];
const response=(s)=>tick({},insert(s),dis);
const packId=id=>{let o=[];for(let i=0;i<id.length;i+=2)o.push(u(id.charCodeAt(i)+128*(id.charCodeAt(i+1)||0)));return o;};
const quote=(charge,batch,materials)=>[1,charge,batch,materials.length,...materials.flatMap(([key,n])=>[n,key.length,...packId(key).map(v=>v.readInt32LE())])];
const hasQuote=(r,q)=>assert(r.includes(cat(u(q.length),...q.map(u))));
const press=(items,data)=>legacyCall(700,cat(parts.get(dis),uuid,u(41),pos,u(620),state(dis,{},items,data),no));
const pick=stackWire('minecraft:iron_pickaxe',1);
const qPick=quote(15,1,[['minecraft:iron_ingot',3],['minecraft:stick',2]]);
hasQuote(response(pick),qPick);
const originalXp=xp;
mode=0;xp=0;xpSetPoints=null;
counts(press(insert(pick),qPick),insert(pick));assert.equal(xpSetPoints,null,'no debit with insufficient xp');
mode=1;counts(press(insert(pick),qPick),insert(pick));assert.equal(xp,0,'creative still charged');
mode=0;xp=10;denySetLevel=true;
counts(press(insert(pick),qPick),insert(pick));assert.equal(xp,10);
denySetLevel=false;
counts(press(insert(pick),[0]),insert(pick));assert.equal(xp,10,'stale quote only refreshes');
const disPrior=stackWire('minecraft:stick',1);
counts(press(insert(pick,disPrior),qPick),insert(pick,disPrior));assert.equal(xp,10);
const made=[null,stackWire('minecraft:iron_ingot',3),stackWire('minecraft:stick',2),...Array(7).fill(null)];
counts(press(insert(pick),qPick),made);
assert.equal(xp,9);assert.equal(xpSetPoints,10);
counts(press(made,qPick),made);assert.equal(xp,9,'duplicate press consumes nothing');
const damaged=cat(u(itemId('minecraft:iron_pickaxe')),u(1),yes(u(100)),no);
hasQuote(response(damaged),quote(9,1,[['minecraft:iron_ingot',1],['minecraft:stick',1]]));
hasQuote(response(stackWire('minecraft:stone_slab',5)),[3]);
const slabs=stackWire('minecraft:stone_slab',8),qSlab=quote(11,6,[['minecraft:stone',3]]);
hasQuote(response(slabs),qSlab);
counts(press(insert(slabs),qSlab),insert(stackWire('minecraft:stone_slab',2),stackWire('minecraft:stone',3)));
hasQuote(response(stackWire('minecraft:oak_planks',4)),[2]);
hasQuote(response(stackWire('minecraft:stone_pickaxe',1)),[2]);
const enchantedPick=cat(u(itemId('minecraft:iron_pickaxe')),u(1),no,yes(cat(u(1),j('minecraft:enchantments'),u(10),compound({'minecraft:efficiency':3,'minecraft:vanishing_curse':1}))));
const quoteBook=quote(25,1,[['minecraft:iron_ingot',3],['minecraft:stick',2],['minecraft:enchanted_book',1]]);
hasQuote(response(enchantedPick),quoteBook);
xp=15;
const outBook=cat(u(itemId('minecraft:enchanted_book')),u(1),no,yes(cat(u(1),j('minecraft:stored_enchantments'),u(10),compound({'minecraft:efficiency':3,'minecraft:vanishing_curse':1}))));
counts(press(insert(enchantedPick),quoteBook),[null,stackWire('minecraft:iron_ingot',3),stackWire('minecraft:stick',2),outBook,...Array(6).fill(null)]);
const special=cat(u(itemId('minecraft:iron_pickaxe')),u(1),no,yes(compound({'minecraft:custom_name':'protected'})));
hasQuote(response(special),[5]);assert.equal(disReads,1,'the reverse index queries exactly once');
assert.equal(disReads+bookReads,1,'ordinary inventory/book untouched');
disRecipes=false;mode=0;xp=originalXp;xpSetPoints=null;
console.log('PASS: dismantle uses live recipes, shows exact XP and ingredients, keeps partial batches, refuses ambiguous/special or shifted input, charges creative and never double-pays.');
const base={mite_input:'minecraft:coal_block',mite_burn:6800,mite_heat:5,mite_cook:399};
let raw=tick({},empty);
assert.equal(intIn(raw,'mite_burn'),6800);
assert.equal(intIn(raw,'mite_heat'),5);
assert.equal(intIn(raw,'mite_cook'),1);
counts(raw,[coal,stackWire('mite:blaze_coal',1),null]);
raw=tick(base,[coal,stackWire('mite:blaze_coal',1),null]);
assert.equal(intIn(raw,'mite_burn'),6799);
assert.equal(intIn(raw,'mite_cook'),0);
counts(raw,[stackWire('minecraft:coal_block',1),stackWire('mite:blaze_coal',1),stackWire('mite:diamond_chunk',1)]);
raw=tick({},[coal,lowFuel,null]);
assert.equal(intIn(raw,'mite_burn'),0);counts(raw,[coal,lowFuel,null]);
const full=stackWire('mite:diamond_chunk',64);
raw=tick({},[coal,heatFuel,full]);
assert.equal(intIn(raw,'mite_burn'),0);counts(raw,[coal,heatFuel,full]);
raw=tick(base,[coal,heatFuel,full]);
assert.equal(intIn(raw,'mite_cook'),0);counts(raw,[coal,heatFuel,full]);
for(const hazard of ['solid','water']){
 front=hazard;
 raw=tick({mite_input:'minecraft:coal_block',mite_burn:6000,mite_heat:5,mite_cook:12},empty);
 assert.equal(intIn(raw,'mite_burn'),0);
 assert.equal(intIn(raw,'mite_cook'),0);
 counts(raw,empty);
}
front='dry';
worldBlock=nether;
raw=tick({},[coal,heatFuel,null],nether);
assert.equal(intIn(raw,'mite_heat'),0);
counts(raw,[coal,heatFuel,null]);
const debris=stackWire('minecraft:ancient_debris',1),rod=stackWire('minecraft:blaze_rod',1);
raw=tick({},[debris,rod,null],nether);
assert.equal(intIn(raw,'mite_heat'),4);
assert.equal(intIn(raw,'mite_burn'),2400);
counts(raw,[debris,null,null]);
raw=tick({mite_input:'minecraft:ancient_debris',mite_burn:2201,mite_heat:4,mite_cook:199},[debris,null,null],nether);
counts(raw,[null,null,stackWire('minecraft:netherite_scrap',1)]);
console.log('PASS: packed WASM registers furnace and 3-slot menu; correct block opens it; one fuel debit; strict heat-5 recipe; blocked output does not consume input or fuel; loaded burn/progress preserved; front water and full face extinguish.');

const post=side=>legacyCall(41,cat(u(side),player));
const mine=key=>legacyCall(24,cat(Buffer.alloc(12),u(itemId(key)),Buffer.alloc(2),no,no)).at(-1);
post(0);
assert.equal(writes,1);assert.equal(mod.readDoubleLE(mod.length-12),-14,'3 heart cap at level 0');
post(0);assert.equal(writes,1,'skip unchanged state');
xp=5;post(0);assert.equal(writes,2);assert.equal(mod.readDoubleLE(mod.length-12),-12,'4 heart cap at level 5');
post(1);assert.equal(writes,2,'server only');
const subscriptions=legacyCall(0,Buffer.alloc(0));
assert(subscriptions.includes(Buffer.from('break_block')), 'custom-ore-only cancellation hook installed');
const loot=(kind,actual,fromPlayer=true,tool=null,blast=null,dim='minecraft:overworld')=>legacyCall(57,cat(s('minecraft:blocks/'+kind.split(':')[1]),
 s(dim),Buffer.alloc(24),yes(cat(pos,u(itemId(kind)),Buffer.alloc(2))),no,fromPlayer?yes(uuid):no,
 no,no,tool?yes(tool):no,blast?yes(fl(blast)):no,no,u(actual.length),...actual));
const stickOne=stackWire('minecraft:stick',1),gravel=stackWire('minecraft:gravel',1),flint=stackWire('minecraft:flint',1);
const sand=stackWire('minecraft:sand',1),dirt=stackWire('minecraft:dirt',1),cobble=stackWire('minecraft:cobblestone',1),log=stackWire('minecraft:oak_log',1);
assert.deepEqual(loot('minecraft:sand',[sand]),cat(u(1),sand));
assert.deepEqual(loot('minecraft:dirt',[dirt]),cat(u(1),dirt));
const mask=(1n<<64n)-1n;
const m64=n=>n&mask;
function mix(x) {
 x=m64((x^(x>>30n))*0xbf58476d1ce4e5b9n);
 x=m64((x^(x>>27n))*0x94d049bb133111ebn);
 return x^(x>>31n);
}
function grainAt(t){
 let state=mix(BigInt(gameSeed)^(BigInt(t)<<17n)^(64n<<29n));
 let next=n=>Number((state=mix(m64(state+0x9e3779b97f4a7c15n)))%BigInt(n));
 if(next(12)>2||next(3)>0)return null;
 if(next(3)>0)return 'mite:copper_nugget';
 if(next(3)>0)return 'mite:silver_nugget';
 if(next(3)>0)return 'minecraft:gold_nugget';
 if(next(3)>0||next(3)>0||next(3)>0)return null;
 return next(3)>0?'mite:mithril_nugget':'mite:adamantium_nugget';
}
while(grainAt(gameTime))gameTime++;
assert.deepEqual(loot('minecraft:gravel',[gravel]),cat(u(1),gravel));
assert.deepEqual(loot('minecraft:gravel',[flint]),cat(u(1),flint));
assert.deepEqual(loot('minecraft:oak_leaves',[]),cat(u(1),stickOne));
assert.deepEqual(loot('minecraft:oak_leaves',[stickOne]),cat(u(1),stickOne));
assert.deepEqual(loot('minecraft:stone',[cobble]),u(0),'bare hand no stone drops');
assert.deepEqual(loot('minecraft:oak_log',[log]),u(0),'bare hand no log drops');
assert.deepEqual(loot('minecraft:stone',[cobble],true,stackWire('mite:flint_hatchet',1)),u(0),'axe not a pick');
assert.deepEqual(loot('minecraft:oak_log',[log],true,stackWire('minecraft:iron_pickaxe',1)),u(0),'pick not an axe');
assert.deepEqual(loot('minecraft:stone',[cobble],true,stackWire('minecraft:iron_pickaxe',1)),cat(u(1),cobble));
assert.deepEqual(loot('minecraft:oak_log',[log],true,stackWire('mite:flint_hatchet',1)),cat(u(1),log));
assert.deepEqual(loot('minecraft:oak_log',[log],false),cat(u(1),log));
assert.deepEqual(loot('minecraft:oak_log',[log],true,null,4),cat(u(1),log));
mode=1;
assert.deepEqual(loot('minecraft:oak_log',[log]),cat(u(1),log));
post(0);assert.equal(mod,undefined,'creative world modifier cleanup');
assert.equal(mine('minecraft:stone'),0);
assert.equal(mine('minecraft:oak_log'),0);
console.log('PASS: no starter-block mining cancellation; sand, dirt and gravel normal drops; leaves stick fallback; bare hand and wrong tools yield no log/stone drops; proper tools and non-player loot unchanged.');

mode=0;xp=0;
rectangles=[];
for(const xpValue of [0,5,99]){
 xp=xpValue; legacyCall(110,s('minecraft:player_health'));
}
assert(!rectangles.some(c=>c===0xff392821||c===0xffe68d42),'only the stock HUD draws hunger');
xp=0;
const join=(dim,id,fromDisk,kind='minecraft:zombie')=>legacyCall(42,cat(s(dim),u(id),s(kind),Buffer.alloc(24),b(Number(fromDisk)),no));
const ov='minecraft:overworld';
for(const kind of ['minecraft:zombie','minecraft:skeleton','minecraft:creeper','minecraft:spider','minecraft:blaze','minecraft:cow']){
 join(ov,41,false,kind);
}
assert.deepEqual(healthWrites,[]); assert.deepEqual(currentHealth,[]);assert.deepEqual(nbtMerges,[]);
join('mite:underworld',41,false,'mite:infernal_creeper');
assert.equal(nbtMerges.length,1);
const label=j('ExplosionRadius'),off=nbtMerges[0].indexOf(label)+label.length;
assert.equal(nbtMerges[0].readUInt32LE(off),1);assert.equal(nbtMerges[0][off+4],6);
join('mite:underworld',41,true,'mite:infernal_creeper');
assert.equal(nbtMerges.length,1,'do not overwrite saved variant blast');
const attr=(id,base)=>cat(u(10),u(2),j('id'),u(8),j('minecraft:'+id),j('base'),u(6),fd(base));
const attrs=(rows)=>cat(u(1),j('attributes'),u(9),u(rows.length),...rows.map(x=>attr(...x)));
mobNbt=attrs([['max_health',20],['attack_damage',3],['follow_range',35],['movement_speed',.23]]);
join(ov,41,true,'minecraft:zombie');assert.equal(nbtMerges.length,1);
mobNbt=attrs([['max_health',50],['attack_damage',10],['follow_range',64],['movement_speed',.23],['knockback_resistance',.02],['armor',5]]);
join(ov,41,true,'minecraft:zombie');assert.equal(nbtMerges.length,2);
assert(nbtMerges[1].includes(j('minecraft:armor')),'keep unrelated saved armor');
assert(!nbtMerges[1].includes(j('minecraft:attack_damage')),'remove recognized previous override');
mobNbt=null;
assert.deepEqual(equipmentWrites,[]);
assert(!subscriptions.includes(Buffer.from('projectile_launch')),'ordinary arrows no longer boosted');
console.log('PASS: ordinary mobs untouched, variant blast isolated, and identifiable old zombie overrides removed.');
const material=stackWire('minecraft:oak_log',2),product=stackWire('minecraft:oak_planks',4);
const grid=[material,...Array(9).fill(null)];
let tickBench=tick({},grid,bench);
counts(tickBench,grid);
assert.equal(intIn(tickBench,'mite_elapsed'),1);
const signature=(()=>{
 const field=j('mite_sig'),off=tickBench.indexOf(field)+field.length;
 assert.equal(tickBench.readUInt32LE(off),4);return tickBench.readBigInt64LE(off+4);
})();
const mono=(hash,elapsed,slots,kind=bench)=>{
 const nbt=cat(u(2),j('mite_sig'),u(4),(()=>{const r=Buffer.alloc(8);r.writeBigInt64LE(hash);return r;})(),
 j('mite_elapsed'),u(3),u(elapsed));
 const snap=cat(s(kind),nbt,optSlots(slots),u(1),u(0),q(7),q(0),no);
 return legacyCall(694,cat(parts.get(kind),u(0),pos,snap));
};
let last=mono(signature,28,grid);
counts(last,grid);
assert.equal(intIn(last,'mite_elapsed'),29);
last=mono(signature,29,grid);
counts(last,[stackWire('minecraft:oak_log',1),...Array(8).fill(null),product]);
const changed=grid.slice();changed[0]=stackWire('minecraft:oak_log',1);
last=mono(signature,29,changed);
assert.equal(intIn(last,'mite_elapsed'),1);
counts(last,changed);
const flintBench='mite:workbench_flint',ironBench='mite:workbench_iron';
counts(mono(signature,29,grid,flintBench),grid);
counts(mono(signature,58,grid,ironBench),grid);
counts(mono(signature,59,grid,ironBench),[stackWire('minecraft:oak_log',1),...Array(8).fill(null),product]);
counts(mono(signature,119,grid,flintBench),[stackWire('minecraft:oak_log',1),...Array(8).fill(null),product]);
{
 const copper='mite:workbench_copper';
 const ingot=stackWire('minecraft:copper_ingot',2), stick=stackWire('minecraft:stick',2);
 const toolsGrid=[ingot,ingot,ingot,null,stick,null,null,stick,null,null];
 // In this test the vanilla recipe index has no matching copper recipe,
 // as in the shipped data. Only the own matching station may return it.
 allowRecipe=false;
 const none=tick({},toolsGrid,flintBench);
 assert.equal(intIn(none,'mite_elapsed'),0);
 const init=tick({},toolsGrid,copper);
 assert.equal(intIn(init,'mite_elapsed'),1);
 const field=j('mite_sig'),offset=init.indexOf(field)+field.length;
 assert.equal(init.readUInt32LE(offset),4);
 const hash=init.readBigInt64LE(offset+4);
 const complete=mono(hash,159,toolsGrid,copper);
 counts(complete,[stackWire('minecraft:copper_ingot',1),stackWire('minecraft:copper_ingot',1),stackWire('minecraft:copper_ingot',1),
   null,stackWire('minecraft:stick',1),null,null,stackWire('minecraft:stick',1),null,stackWire('mite:copper_pickaxe',1)]);
 const bad=toolsGrid.slice();bad[4]=null;
 assert.equal(intIn(tick({},bad,copper),'mite_elapsed'),0);
 allowRecipe=true;
 console.log('PASS: copper picks are bench-only; 3 copper ingots + 2 sticks debit once on the copper bench, rejected on flint.');
}
console.log('PASS: the same recipe completes in 120 ticks at the flint bench, 60 at iron and 30 at vibranium.');
console.log('PASS: no extra hunger/saturation HUD; mob spawn attribute tests; data-driven dimension registered; workbench waits 30 ticks, consumes one item at completion, and resets on grid change.');

mode=0;xp=0;foodLevel=10;
legacyCall(40,cat(u(0),player));
foodLevel=11;post(0);
assert.equal(foodLevel,13,'level 0: one food point expands to a roughly one-sixth move on the normalized gauge');
xp=35;foodLevel=10;
legacyCall(40,cat(u(0),player));
foodLevel=11;post(0);
assert.equal(foodLevel,11,'ten-slot cap uses the vanilla delta at level 35');
console.log('PASS: normalized server hunger gains scale against the level-dependent capacity, at levels 0 and 35.');

const mineralOre='mite:mithril_ore',highOre='mite:adamantium_ore';
const harvest=(before=0,side=0,broken=worldBlock)=>legacyCall(486,cat(u(side),u(41),pos,u(itemId(broken)),b(before))).at(-1);
const dig=(before=3,side=0)=>{
 const buf=legacyCall(481,cat(u(side),u(41),pos,u(itemId(worldBlock)),fl(before),fl(before),no));
 return buf.readFloatLE(buf.length-5);
};
xp=0;foodLevel=20;worldBlock=mineralOre;
forcedHeld='minecraft:stone_pickaxe';
assert.equal(harvest(1),0);
assert.deepEqual(loot(mineralOre,[stackWire('mite:mithril_ore',1)],true,stackWire(forcedHeld,1)),u(0));
assert.equal(dig(4),0,'client-side wrong pick cannot break mithril');
assert.equal(dig(4,1),0,'server-side wrong pick cannot break mithril');
const breakHookId=Number(Object.entries(oldWire.exports).find(([_,v])=>v[2]==='break_block')[0]);
const tryBreak=()=>legacyCall(breakHookId,cat(pos,cat(u(itemId(worldBlock)),Buffer.alloc(2)),no,no))[0];
assert.equal(tryBreak(),1,'server denies an already-completed weak swing');
mode=1;assert.equal(tryBreak(),0,'creative may still remove ores');mode=0;
forcedHeld='minecraft:iron_pickaxe';
assert.equal(harvest(0),1);
assert.equal(tryBreak(),0);
forcedHeld='mite:iron_pickaxe';
assert.equal(harvest(0),1,'new MITE iron pick mines mithril after vanilla recipe removal');
assert.equal(harvest(0),1);
assert.equal(harvest(0,1),1);
assert.deepEqual(loot(mineralOre,[stackWire('mite:mithril_ore',1)],true,stackWire(forcedHeld,1)),cat(u(1),stackWire('mite:mithril_ore',1)));
assert(Math.abs(dig(6)-8*30/512)<.001);
worldBlock=highOre;
assert.equal(harvest(1),0);
assert.equal(tryBreak(),1);
forcedHeld='mite:ancient_metal_pickaxe';assert.equal(tryBreak(),1,'ancient metal is not a shortcut');
forcedHeld='mite:mithril_pickaxe';
assert.equal(harvest(0),1);
assert.equal(tryBreak(),0);
forcedHeld='mite:adamantium_pickaxe';
assert(Math.abs(dig(9)-12*30/512)<.001);
forcedHeld=null;
const chosen=new Map();
for(let i=0;i<100000&&chosen.size<5;i++){const grain=grainAt(i);if(grain&&!chosen.has(grain))chosen.set(grain,i);}
assert.equal(chosen.size,5);
for(const [grain,fixed] of chosen){
 gameTime=fixed;
 assert.deepEqual(loot('minecraft:gravel',[gravel]),cat(u(1),stackWire(grain,1)));
 assert.deepEqual(loot('minecraft:gravel',[gravel],true,null,null,'minecraft:the_nether'),cat(u(1),stackWire('minecraft:gold_nugget',1)));
 assert.deepEqual(loot('minecraft:gravel',[gravel],false),cat(u(1),gravel));
}
console.log('PASS: iron/mithril ore harvest requirements and speed modifiers; all five gravel nugget branches, no duplicate gravel, Nether gold and non-player bypass.');

worldBlock=nether;
const mithRaw=stackWire('mite:mithril_ore',1),admRaw=stackWire('mite:adamantium_ore',1);
const blazeRod=stackWire('minecraft:blaze_rod',1);
let alloy=tick({mite_input:'mite:mithril_ore',mite_burn:100,mite_heat:3,mite_cook:265},[mithRaw,null,null],nether);
counts(alloy,[null,null,stackWire('mite:mithril_ingot',1)]);
alloy=tick({mite_input:'mite:adamantium_ore',mite_burn:100,mite_heat:3,mite_cook:249},[admRaw,blazeRod,null],nether);
counts(alloy,[admRaw,blazeRod,null]);
alloy=tick({mite_input:'mite:adamantium_ore',mite_burn:100,mite_heat:4,mite_cook:249},[admRaw,null,null],nether);
counts(alloy,[null,null,stackWire('mite:adamantium_ingot',1)]);
for(const [ore,weak,strong,metal,heat,t] of [
 ['mite:deepslate_silver_ore','minecraft:wooden_pickaxe','mite:copper_pickaxe','mite:silver_ingot',2,249],
 ['mite:deepslate_mithril_ore','minecraft:stone_pickaxe','mite:iron_pickaxe','mite:mithril_ingot',3,265],
 ['mite:deepslate_adamantium_ore','mite:iron_pickaxe','mite:mithril_pickaxe','mite:adamantium_ingot',4,249],
]){
 worldBlock=ore;forcedHeld=weak;assert.equal(harvest(1),0);
 assert.deepEqual(loot(ore,[stackWire(ore,1)],true,stackWire(weak,1)),u(0));
 forcedHeld=strong;assert.equal(harvest(0),1);
 assert.deepEqual(loot(ore,[stackWire(ore,1)],true,stackWire(strong,1)),cat(u(1),stackWire(ore,1)));
 const smelt=tick({mite_input:ore,mite_burn:100,mite_heat:heat,mite_cook:t},[stackWire(ore,1),null,null],nether);
 counts(smelt,[null,null,stackWire(metal,1)]);
}
// Native singleplayer removal has already replaced this block with air.
for (const ore of ['mite:deepslate_mithril_ore','mite:deepslate_adamantium_ore']){
 for (const tool of ['mite:mithril_pickaxe','mite:vibranium_war_hammer']){
  worldBlock=ore; forcedHeld=tool;
  assert.equal(tryBreak(),0);
  worldBlock='minecraft:air';
  assert.equal(harvest(0,0,ore),1,tool+' harvests '+ore+' after removal');
  assert.deepEqual(loot(ore,[stackWire(ore,1)],true,stackWire(tool,1),null,'mite:underworld'),cat(u(1),stackWire(ore,1)));
  assert.equal(harvest(0,0,ore),0,'remembered block is consumed only once');
 }
 worldBlock=ore; forcedHeld='minecraft:wooden_pickaxe';assert.equal(tryBreak(),1);
 worldBlock='minecraft:air';assert.equal(harvest(0,0,ore),0);
}
forcedHeld=null;
console.log('PASS: deep ores drop themselves, preserve the pickaxe gate and smelt into their metal.');
console.log('PASS: mithril cook 800 base ticks at heat 3; adamantium needs heat 4 and takes 1000 base ticks.');

const lava=stackWire('minecraft:lava_bucket',1),bucket=stackWire('minecraft:bucket',1);
let lavaStep=tick({},[mithRaw,lava,null],nether);
assert.equal(intIn(lavaStep,'mite_heat'),3);
assert.equal(intIn(lavaStep,'mite_burn'),3200);
counts(lavaStep,[mithRaw,bucket,null]);
lavaStep=tick({},[admRaw,lava,null],nether);
assert.equal(intIn(lavaStep,'mite_burn'),0);
counts(lavaStep,[admRaw,lava,null]);
console.log('PASS: R196 lava bucket gives heat 3 / 3200 ticks, returns empty bucket, never ignites adamantium.');

const clickItem=(hand=0,side=0)=>legacyCall(554,cat(u(side),u(side),u(0),pos,u(hand),gemHeld,uuid,u(41),u(0),no));
for(const [id,xp] of [['minecraft:lapis_lazuli',25],['minecraft:quartz',50],['minecraft:emerald',250],['minecraft:diamond',500]]){
 gemHeld=stackWire(id,2);const previous=xpGain;
 clickItem();assert.equal(xpGain,previous+xp);
 assert.deepEqual(gemHeld,stackWire(id,1));assert.equal(closedTx.at(-1),1);
}
gemHeld=stackWire('minecraft:diamond',1);denyXp=true;
clickItem();assert.deepEqual(gemHeld,stackWire('minecraft:diamond',1));assert.equal(closedTx.at(-1),0);denyXp=false;
const earned=xpGain;clickItem(1);assert.equal(xpGain,earned);
mode=1;clickItem();assert.equal(xpGain,earned);mode=0;
console.log('PASS: R196 mineral sacrifice costs exactly one gem and gives 25/50/250/500 XP; off-hand/creative ignored, failed grant rolls back.');
const bookPart=parts.get(bench);
legacyCall(696,cat(bookPart,s(bench)));
const touchBook=(x,y)=>legacyCall(698,cat(bookPart,s(bench),u(0),fl(x),fl(y),no));
assert(bookReads===0);
touchBook(192,30);
assert(bookReads===1);
legacyCall(697,cat(bookPart,s(bench),u(0),fl(0),fl(0)));
assert(drawItems.includes('minecraft:oak_planks'));
touchBook(184,25);
legacyCall(697,cat(bookPart,s(bench),u(0),fl(0),fl(0)));
assert(drawItems.includes("minecraft:copper_ingot"),"Copper bench recipe is visible in the book");
touchBook(206,25);
legacyCall(697,cat(bookPart,s(bench),u(0),fl(0),fl(0)));
assert(drawItems.includes('minecraft:oak_log'));
assert(bookReads===1,'cache queried once, not once per draw');
console.log('PASS: tap recipe book -> engine vanilla oak plank recipe -> material and result icons; one query per opening.');
const enc=(kind,target=45)=>legacyCall(58,cat(s(kind.replace('_hit','')),s(kind),u(10),u(0),u(5),u(target)));
for(let i=0;i<13&&!healed.length;i++){gameTime=i;enc('mite:vampiric_hit');}
assert(healed.length>0&&healed.every(x=>x===1));
const count=healed.length;targetMob='minecraft:zombie';
for(let t=0;t<13;t++){gameTime=t;enc('mite:vampiric_hit');}
assert.equal(healed.length,count,'undead do not yield lifesteal');
for(let t=0;t<13&&!fx.length;t++){gameTime=t;enc('mite:stun_hit');}
assert(fx.length===1,'stun applies severe slowness');
console.log('PASS: custom on-hit effects actually run, enemy stun and restricted vampirism.');

regenChest=cat(u(itemId('mite:vibranium_chestplate')),u(1),no,
 yes(cat(u(1),j('minecraft:enchantments'),u(10),compound({'mite:regeneration':1}))));
mode=0; foodLevel=20; entityTicks=159;
let before=healed.length;
post(0);assert.equal(healed.length,before);
entityTicks=160;foodLevel=20;
post(0);assert.equal(healed.length,before+1);assert.equal(healed.at(-1),1);
entityTicks=320;foodLevel=10;
post(0);assert.equal(healed.length,before+1);
console.log('PASS: equipped regeneration chestplate heals only at its period and adequate food.');

const hammer=stackWire('mite:vibranium_war_hammer',1),baxe=stackWire('mite:vibranium_battle_axe',1),sandstone=stackWire('minecraft:sandstone',1);
assert.deepEqual(loot('minecraft:stone',[cobble],true,hammer),cat(u(1),cobble));
assert.deepEqual(loot('minecraft:stone',[cobble],true,baxe),u(0));
assert.deepEqual(loot('minecraft:oak_log',[log],true,baxe),cat(u(1),log));
assert.deepEqual(loot('minecraft:oak_log',[log],true,hammer),u(0));
assert.deepEqual(loot('minecraft:sandstone',[sandstone],true,baxe),cat(u(1),sandstone));
gemHeld=null;worldBlock=highOre;forcedHeld='mite:vibranium_war_hammer';
assert.equal(harvest(0),1);
assert.deepEqual(loot(highOre,[admRaw],true,hammer),cat(u(1),admRaw));
forcedHeld='mite:vibranium_battle_axe';assert.equal(harvest(1),0);
console.log('PASS: war hammer keeps stone and tier-6 ore drops; axe keeps logs and sandstone but not stone.');

const near=(actual,expected)=>assert(Math.abs(actual-expected)<.001,[actual,expected].join(' vs '));
gemHeld=null;forcedHeld=null;worldBlock='minecraft:oak_log';
xp=0;foodLevel=20;
near(dig(1,0),(2/1.2)*30/512);near(dig(1,1),(2/1.2)*30/512);
forcedHeld='mite:flint_hatchet';near(dig(3),2.5*(2/1.2)*30/512);
worldBlock='minecraft:stone';near(dig(1),(1.5/2.4)*100/512);
forcedHeld='minecraft:iron_pickaxe';near(dig(6),8*(1.5/2.4)*30/512);
forcedHeld=null;worldBlock='minecraft:dirt';near(dig(1),30/512);
forcedHeld='minecraft:iron_shovel';near(dig(6),8*30/512);
console.log('PASS: client and server slow normal logs/stone, preserve correct tool advantage, and slow dirt only mildly.');

const worn=(kind,damage)=>cat(u(itemId(kind)),u(1),yes(u(damage)),no);
const anvilFiller=stackWire('mite:mithril_nugget',4);
const mx=[worn('mite:mithril_pickaxe',20000),anvilFiller,null];
const pressAnvil=(data,items=mx)=>legacyCall(700,cat(parts.get(anvilMenu),uuid,u(41),pos,u(670),state(anvilMenu,{},items,data),no));
const pastOpens=opens;
for(const a of anvilBlocks){worldBlock=a;use();}
assert.equal(opens-pastOpens,18,'every pristine and damaged state opens the repair menu');
mode=0;xp=10;worldBlock='mite:anvil_copper';
counts(pressAnvil([0,3,0,0]),mx);assert.equal(xp,10);
worldBlock='mite:anvil_mithril_chipped';xp=0;
hasQuote(tick({},mx,anvilMenu),[3,1,1,3]);
counts(pressAnvil([3,1,1,3]),mx);assert.equal(xp,0,'no material spent with no levels');
xp=2;
counts(pressAnvil([3,1,1,3]),[null,stackWire('mite:mithril_nugget',1),worn('mite:mithril_pickaxe',800)]);
assert.equal(xp,1);
counts(pressAnvil([3,1,1,3],[null,stackWire('mite:mithril_nugget',1),worn('mite:mithril_pickaxe',800)]),
 [null,stackWire('mite:mithril_nugget',1),worn('mite:mithril_pickaxe',800)]);
assert.equal(xp,1,'cannot spend again on a taken input');
console.log('PASS: all anvil states open, same-tier repairs preserve tool and debit only one level; wrong-tier and insufficient XP unchanged.');

const door=(y,floor)=> {
 const blocks=new Map();
 for(const x of [0,1])for(const v of [0,4])blocks.set([x,y+v,0].join(','),'minecraft:obsidian');
 for(const x of [-1,2])for(const v of [1,2,3])blocks.set([x,y+v,0].join(','),'minecraft:obsidian');
 if(floor)blocks.set([0,y-1,0].join(','),floor);
 return blocks;
};
gemHeld=stackWire('minecraft:flint_and_steel',1);
portalWorld=door(-60,null);
use(0,[0,-60,0]);assert.equal(portalMoves.length,0,'bedrock support required');
assert.notEqual(portalWorld.get('0,-59,0'),'minecraft:nether_portal');
portalWorld=door(-60,'minecraft:bedrock');
use(0,[0,-60,0]);assert.equal(portalWorld.get('0,-59,0'),'minecraft:nether_portal');
assert.equal(portalMoves.length,0,'ignition alone does not move a player');
portalPlayer=[0,-59,0];
gameTime=100;post(0);gameTime=129;post(0);assert.equal(portalMoves.length,0);
gameTime=130;post(0);assert.deepEqual(portalMoves.at(-1),['mite:underworld',322]);
post(0);assert.equal(portalMoves.length,1,'queued transfer survives source tick');
portalDim='mite:underworld';
const overHome=portalWorld;
overHome.set('0,-60,1','minecraft:stone');
portalWorld=new Map([['0,44,0','minecraft:stone'],['12,44,12','minecraft:cobblestone']]);
portalPlayer=[0,322,0];
for(let i=0;i<9;i++)post(0);
assert.deepEqual(portalMoves.at(-1),['land',45]);
const underExit=portalWorld;
assert.equal(underExit.get('0,45,0'),'minecraft:nether_portal','arrival made a live return portal');
assert.equal(underExit.get('1,47,0'),'minecraft:nether_portal');
assert.equal(underExit.get('12,44,12'),'minecraft:cobblestone');
assert.equal(overHome.get('0,-59,0'),'minecraft:nether_portal');
portalPlayer=[0,45,0];gameTime=150;post(0);gameTime=180;post(0);
assert.deepEqual(portalMoves.at(-1),['minecraft:overworld',322]);
portalDim='minecraft:overworld';portalWorld=overHome;portalPlayer=[0,322,0];post(0);
assert.deepEqual(portalMoves.at(-1),['land',-59]);
portalPlayer=[0,-59,0];gameTime=181;post(0);gameTime=211;post(0);
assert.deepEqual(portalMoves.at(-1),['mite:underworld',322]);
portalDim='mite:underworld';portalWorld=underExit;portalPlayer=[0,322,0];
const beforeReuse=portalWorld.size;post(0);
assert.deepEqual(portalMoves.at(-1),['land',45]);
assert.equal(portalWorld.size,beforeReuse,'re-use the paired return portal without rebuilding');
portalWorld=door(-60,'minecraft:bedrock');
use(0,[0,-60,0]);assert.notEqual(portalWorld.get('0,-59,0'),'minecraft:nether_portal','underworld needs mantle, not bedrock');
portalWorld=door(-60,'mite:mantle');
use(0,[0,-60,0]);assert.equal(portalWorld.get('0,-59,0'),'minecraft:nether_portal');
portalPlayer=[0,-59,0];
gameTime=250;post(0);gameTime=280;post(0);
assert.deepEqual(portalMoves.at(-1),['minecraft:the_nether',250]);
console.log('PASS: real guest validates bedrock/mantle frames, queues two destinations, and resolves safe terrain landing.');
const ancientRoll=(dim,kill=true,target='minecraft:zombie')=>legacyCall(57,cat(
 s('minecraft:entities/zombie'),s(dim),Buffer.alloc(24),no,yes(cat(u(45),s(target))),kill?yes(uuid):no,
 yes(cat(s('minecraft:player_attack'),u(41),u(41),no)),no,no,no,no,u(0)));
assert.deepEqual(ancientRoll('mite:underworld'),u(0),'mob kill no longer grants metal');
const chestFill=(x,dimension='mite:underworld',table='minecraft:chests/simple_dungeon',person=true,block=true)=>legacyCall(307,cat(
 s(table),s(dimension),Buffer.alloc(24),block?yes(cat(u(x),u(-24),u(17))):no,block?no:yes(u(12)),person?yes(uuid):no,u(1),stickOne));
const unchanged=cat(u(1),stickOne);
let nuggets=0,ingots=0,helmets=0;
for(let i=0;i<48;i++){
 const out=chestFill(i);
 assert(out.subarray(4,4+stickOne.length).equals(stickOne),'preserve existing loot');
 assert.deepEqual(out,chestFill(i),'deterministic rolls by dungeon chest position');
 for(let at=4+stickOne.length;at<out.length;){
   const kind=names[out.readUInt32LE(at)],n=out.readUInt32LE(at+4);
   assert(n>=1&&n<=32);
   if(kind==='mite:ancient_metal_nugget')nuggets+=n;
   else if(kind==='mite:ancient_metal_ingot')ingots+=n;
   else if(kind==='mite:ancient_metal_chainmail_helmet'){assert.equal(n,1);assert.equal(out[at+8],1);assert(out.readUInt32LE(at+9)<80);helmets++;}
   else assert.fail(kind);
   at+=out[at+8]?14:10;
 }
}
assert(nuggets>0&&ingots>0&&helmets>0);
assert.deepEqual(chestFill(0,'minecraft:overworld'),unchanged);
assert.deepEqual(chestFill(0,'mite:underworld','minecraft:chests/abandoned_mineshaft'),unchanged);
assert.deepEqual(chestFill(0,'mite:underworld','minecraft:chests/simple_dungeon',false),unchanged);
assert.deepEqual(chestFill(0,'mite:underworld','minecraft:chests/simple_dungeon',true,false),unchanged);
portalDim='minecraft:overworld';
assert.equal(legacyCall(397,cat(q(7),u(41),s('minecraft:the_nether'),s('nether_portal'),no))[0],1);
assert.equal(legacyCall(397,cat(q(7),u(41),s('minecraft:the_end'),s('end_portal'),no))[0],0);
console.log('PASS: ancient metal only in player-opened underworld monster-room chests; standard Nether shortcuts blocked, End unchanged.');
const mantleHome=portalWorld;
mantleHome.set('0,-60,1','minecraft:stone');
portalDim='minecraft:the_nether';portalPlayer=[0,250,0];
portalWorld=new Map([['0,63,0','minecraft:stone']]);post(0);
assert.deepEqual(portalMoves.at(-1),['land',64]);
assert.equal(portalWorld.get('0,64,0'),'minecraft:nether_portal');
portalPlayer=[0,64,0];gameTime=310;post(0);gameTime=340;post(0);
assert.deepEqual(portalMoves.at(-1),['mite:underworld',322]);
portalDim='mite:underworld';portalPlayer=[0,322,0];
portalWorld=mantleHome;post(0);
assert.deepEqual(portalMoves.at(-1),['land',-59]);
// There is no natural place in a lava-filled destination. It must not
// create a one-way landing, replace lava or close the source portal.
portalDim='minecraft:overworld';portalWorld=overHome;portalPlayer=[0,-59,0];
gameTime=380;post(0);gameTime=410;post(0);
assert.deepEqual(portalMoves.at(-1),['mite:underworld',322]);
portalDim='mite:underworld';portalWorld=new Map();portalFill='minecraft:lava';portalPlayer=[0,322,0];
for(let elapsed=0;elapsed<=321;elapsed++)post(0);
assert.deepEqual(portalMoves.at(-1),['minecraft:overworld',-59]);
assert.equal(portalWorld.size,0,'no return frame is written into lava');
assert.equal(overHome.get('0,-59,0'),'minecraft:nether_portal');
portalFill='minecraft:air';
console.log('PASS: round trips in both pairs, generated linked return portals, reuse, and no unsafe one-way landing.');
portalWorld=null;portalDim='minecraft:overworld';playerData=u(0);mode=0;xp=0;
const death=()=>legacyCall(32,cat(uuid,no));
const respawn=()=>legacyCall(83,cat(uuid,s('zz')));
const debt=()=>playerData.includes(j('mite_xp_debt'))?intIn(playerData,'mite_xp_debt'):0;
denyDeathWrite=true;death();denyDeathWrite=false;respawn();assert.equal(debt(),1);assert.equal(xp,-1);
assert(playerData.includes(j('PlayerPersisted')));
respawn();assert.equal(debt(),1,'unrelated or duplicate respawn does not charge');
death();death();xp=0;respawn();assert.equal(debt(),2);assert.equal(xp,-2,'actual server level changes');
drawnText=[];legacyCall(110,s('minecraft:contextual_info_bar'));
assert.deepEqual(drawnText,Array(5).fill('-2'),'negative number is drawn in the actual XP slot');
const grantXp=(amount)=>legacyCall(498,cat(uuid,u(41),s('zz'),u(amount),b(0)));
const outAmount=(result)=>result.readInt32LE(result.length-5);
assert.equal(outAmount(grantXp(6)),0);assert.equal(xp,-2);
assert.equal(outAmount(grantXp(1)),0);assert.equal(xp,-1);
assert.equal(outAmount(grantXp(9)),2);assert.equal(xp,0);assert.equal(debt(),0);
for(let i=1;i<=5;i++){death();xp=0;respawn();assert.equal(xp,-i);}
assert.equal(outAmount(grantXp(35)),0);assert.equal(xp,0,'deep debt avoids vanilla negative XP denominator');
death();respawn();assert.equal(xp,-1);
xp=1;denySetLevel=true;post(0);assert.equal(debt(),1);assert.equal(xp,1,'failed debit rolls back');
denySetLevel=false;post(0);assert.equal(debt(),0);assert.equal(xp,0);
xp=2;death();xp=0;respawn();assert.equal(debt(),0,'positive death uses normal game rules');
mode=1;death();mode=0;respawn();assert.equal(debt(),0,'creative death exempt');
forcedHeld=null;gemHeld=null;worldBlock='minecraft:oak_leaves';xp=0;foodLevel=20;near(dig(1,0),30/512);near(dig(1,1),30/512);
worldBlock='minecraft:gravel';near(dig(1),30/512);
worldBlock='minecraft:sand';near(dig(1),1.25*30/512);
forcedHeld='minecraft:wooden_shovel';near(dig(2),4*1.25*30/512);forcedHeld=null;
xp=10;near(dig(1),1.2*1.25*30/512);xp=0;
near(dig(0.2),0.2*1.25*30/512);
console.log('PASS: game-tick mining normalization, hand digging and level scaling on both sides.');
console.log('PASS: deaths write native levels -1 through -5, HUD uses the signed level, and points repay with safe carry.');

// Exercise the actual packed guest callback surface, not a separate copy of the formulas.
progression=true;regenChest=null;
gameTime=29*24000-1;
healthWrites=[];currentHealth=[];equipmentWrites=[];
for(let id=60;id<76;id++)join(ov,id,false);
assert.equal(healthWrites.length,0);assert.equal(equipmentWrites.length,0);
gameTime++;
join(ov,60,false);
assert.equal(healthWrites.length,1);
assert.equal(healthWrites[0][0],'minecraft:max_health');
assert(Math.abs(healthWrites[0][1]-(20+1/14))<1e-6);
const hpAt30=healthWrites[0][1];
join(ov,60,false);assert.equal(healthWrites.length,1,'rejoin must not stack');
join(ov,93,true);assert.equal(healthWrites.length,1,'saved mob must not be retroactively buffed');
join(ov,94,false,'minecraft:cow');assert.equal(healthWrites.length,1);
gameTime=160*24000;
for(let id=100;id<120;id++)join(ov,id,false);
assert(healthWrites.at(-1)[1]>hpAt30);
assert(healthWrites.every(([key])=>key==='minecraft:max_health'));
assert(equipIds.length>0 && equipIds.every(s=>/^minecraft:(leather|chainmail|iron|diamond|netherite)_(helmet|chestplate|leggings|boots)$/.test(s)));
assert(equipIds.some(s=>s.includes('diamond')||s.includes('netherite')));
const priorGear=equipmentWrites.length;
join(ov,125,false,'minecraft:spider');assert.equal(equipmentWrites.length,priorGear,'spiders cannot gain human armor');
progression=false;
console.log('PASS: no day-29 scaling, day-30 gate, late scaling changes only HP and humanoid armor, no stacking or farm-animal effects.');

const dmgBox=(value)=>cat(fl(value),fl(value),fl(0),fl(0),u(20),b(1),Buffer.alloc(24),u(0),fl(value),fl(value),fl(value));
const damage=(kind='minecraft:player',victim=41,type='minecraft:mob_attack',amount=2,direct=43,causing=43)=>legacyCall(442,cat(u(victim),s(kind),s(type),u(causing),u(direct),no,dmgBox(amount)));

// Drive production hook ABI 442 with a combat hit and absorbed damage.
assert(armorParts.has('minecraft:iron_chestplate'));
const armorTag=(level,xp,perks)=>cat(u(itemId('minecraft:iron_chestplate')),u(1),no,yes(cat(u(1),
 j('minecraft:custom_data'),u(10),u(2),j('keep_this'),u(8),j('left intact'),
 j('mite_armor_upgrade'),u(10),compound({level,xp,...perks}))));
checkArmor=true; mode=0;
const wornArmor=(key)=>wornSlots.get(key);
const CHEST=4;
const setChest=(value)=>wornSlots.set(CHEST,value);
const damageWire=(type,causing,amount,absorbed)=>{
 let box=dmgBox(amount);box.writeFloatLE(absorbed,25);
 return cat(u(41),s('minecraft:player'),s(type),u(causing),u(causing),no,box);
};
const startChest=armorTag(0,75,{});
setChest(startChest);post(0);
legacyCall(442,damageWire('minecraft:fall',0,2,6));post(0);
assert.deepEqual(wornArmor(CHEST),startChest,'fall did not award armor XP');
legacyCall(442,damageWire('minecraft:mob_attack',43,2,6));post(0);
assert.equal(intIn(wornArmor(CHEST),'level'),1);assert.equal(intIn(wornArmor(CHEST),'xp'),0);
assert(wornArmor(CHEST).includes(j('keep_this')),'leave other custom NBT intact');
assert(wornArmor(CHEST).includes(j('left intact')));
setChest(armorTag(4,0,{fire_protection_modifier:4}));post(0);
const fireBlock=legacyCall(443,damageWire('minecraft:in_fire',43,5,1));
assert.equal(fireBlock.readFloatLE(8),3,'fire perk reduces fire damage only');
assert.equal(legacyCall(443,damageWire('minecraft:arrow',43,5,1)).readFloatLE(8),5);
assert.equal(legacyCall(443,damageWire('minecraft:magic',43,5,1)).readFloatLE(8),5);
setChest(armorTag(4,0,{blessed_modifier:4}));post(0);
targetMob='minecraft:zombie';
join('minecraft:overworld',43,true,'minecraft:zombie');
assert.equal(legacyCall(443,damageWire('minecraft:mob_attack',43,5,1)).readFloatLE(8),1);
assert.equal(legacyCall(443,damageWire('minecraft:mob_attack',56,5,1)).readFloatLE(8),5);
const wearTest=legacyCall(735,cat(armorParts.get('minecraft:iron_chestplate'),armorTag(4,0,{durability_modifier:4}),yes(cat(q(7),u(41))),u(10),b(0)));
assert(wearTest.includes(u(6)),'持久 IV should decrease ten wear points to six');
checkArmor=false;wornSlots.clear();post(0);
console.log('PASS: packed armor hooks grant and persist one combat upgrade, preserve other components, skip falling XP and magic, apply fire/blessed and durability effects.');
const effectSummary=()=>fx.map(a=>[a.readUInt32LE(12),a.readInt32LE(16),a.readInt32LE(20)]);
gameTime=0;xp=0;mode=0;fx=[];
targetMob='minecraft:zombie';damage();post(0);assert.equal(fx.length,0);
targetMob='mite:ghoul';damage('minecraft:player',41,'minecraft:mob_attack',0);post(0);assert.equal(fx.length,0);
damage();post(0);assert.deepEqual(effectSummary(),[[20,50,5]]);
post(0);assert.equal(fx.length,1,'consume each landed hit once');
fx=[];targetMob='mite:wood_spider';damage();post(0);assert.deepEqual(effectSummary(),[[22,240,0]]);
fx=[];targetMob='mite:demon_spider';damage();post(0);assert.deepEqual(effectSummary(),[[22,480,0],[20,50,5]]);
fx=[];targetMob='mite:shadow';damage();post(0);assert.deepEqual(effectSummary(),[[21,600,0],[23,60,0]]);
const fireHook=Object.entries(oldWire.exports).find(([_,v])=>v[2]==='living_incoming_damage');
assert(fireHook);
const fireCheck=(kind,type)=>legacyCall(Number(fireHook[0]),cat(u(41),s(kind),s(type),u(0),u(0),no,Buffer.alloc(48),no,dmgBox(2),no)).at(0);
assert.equal(fireCheck('mite:demon_spider','minecraft:lava'),1);
assert.equal(fireCheck('mite:infernal_creeper','minecraft:on_fire'),1);
assert.equal(fireCheck('minecraft:creeper','minecraft:lava'),0);
assert.equal(fireCheck('mite:infernal_creeper','minecraft:fall'),0);
console.log('PASS: variant bite effects and fire immunity do not affect ordinary mobs; zero-health-damage attacks apply no bite effects.');

artificialCombat=true;healed=[];teleports=[];
const phaseTick=()=>legacyCall(119,cat(s(ov),u(41),s('mite:phase_spider')));
damage('mite:phase_spider',41,'minecraft:fall',2);phaseTick();assert.equal(teleports.length,0);
damage('mite:phase_spider',41,'minecraft:player_attack',2);phaseTick();
assert.deepEqual(teleports,[41]);assert.deepEqual(healed,[2]);
teleportSucceeds=false;damage('mite:phase_spider',41,'minecraft:player_attack',2);phaseTick();
assert.deepEqual(healed,[2],'do not refund when native teleport fails');
artificialCombat=false;
console.log('PASS: phase evasion refunds damage only after a checked successful teleport, never for fall damage.');

targetMob='mite:wight';let wightHit=false;
for(let id=1000;id<1050;id++){
 xp=10;xpSetPoints=null;
 damage('minecraft:player',41,'minecraft:mob_attack',2,id,id);post(0);
 if(xp===4&&xpSetPoints===10){wightHit=true;break;}
}
assert(wightHit,'wight drains 110 XP points from exactly level 10');
artificialAi=true;artificialCombat=true;entityTicks=0;xp=0;
const mobTick=(kind,id=40)=>legacyCall(119,cat(s(ov),u(id),s(kind)));
forcedHeld='minecraft:bow';
mobTick('mite:longdead_guardian');
forcedHeld='mite:ancient_metal_sword';nearPlayer=5.5;
mobTick('mite:longdead_guardian');
nearPlayer=8;
mobTick('mite:longdead_guardian');
assert.deepEqual(handSwaps,['mite:ancient_metal_sword','minecraft:bow']);
forcedHeld=null;
for(let i=1;i<180;i++){gameTime=i*20;mobTick('mite:bone_lord');mobTick('mite:ancient_bone_lord',60);}
assert.equal(spawnCalls.filter(s=>s==='minecraft:skeleton').length,6);
assert.equal(spawnCalls.filter(s=>s==='mite:longdead').length,6);
assert.equal(observedTargets.length,12);
console.log('PASS: wight XP-point drain; single-player visible-target fallback, near/far guardian switch, and both persistent six-troop caps.');

progression=true;kitWear=[];entityTicks=0;regenChest=null;
const armors=(tier)=>['helmet','chestplate','leggings','boots'].map(k=>tier+'_'+k);
const testKit=(id,kind,expected)=>{
 const before=equipIds.length;
 join(ov,id,false,'mite:'+kind);
 assert.deepEqual(equipIds.slice(before),expected);
};
gameTime=29*24000-1;
testKit(321,'revenant',[]);
gameTime++;
testKit(322,'revenant',armors('mite:rusted_iron'));
testKit(323,'bone_lord',armors('mite:rusted_iron'));
testKit(324,'longdead',armors('mite:ancient_metal_chainmail'));
testKit(325,'longdead_guardian',armors('mite:ancient_metal_chainmail'));
testKit(326,'ancient_bone_lord',armors('mite:ancient_metal'));
assert.equal(kitWear.length,20);
testKit(326,'ancient_bone_lord',[]);
gameTime=127*24000;
let indexBefore=equipIds.length;
join(ov,327,false,'mite:revenant');
assert(equipIds.slice(indexBefore).length===4 && equipIds.slice(indexBefore).every(it=>/^minecraft:(iron|diamond)_/.test(it)));
gameTime=190*24000;
testKit(328,'bone_lord',armors('mite:rusted_iron'));
gameTime+=24000;
indexBefore=equipIds.length;
join(ov,329,false,'mite:bone_lord');
assert(equipIds.slice(indexBefore).length===4 && equipIds.slice(indexBefore).every(it=>/^minecraft:(iron|diamond)_/.test(it)));
const srcWire=cat(s('minecraft:player_attack'),u(41),u(41),no);
const wear=(kind,amt)=>cat(u(itemId(kind)),u(1),yes(u(amt)),no);
const atDrop=(kind,item,slot,preserved,damage,chance=.085)=>{
 const response=legacyCall(449,cat(u(501),s(kind),u(slot),srcWire,b(1),wear(item,damage),fl(preserved?2:.085),b(Number(preserved)),fl(chance)));
 return response.readFloatLE(response.length-4);
};
assert.equal(atDrop('mite:revenant','mite:rusted_iron_helmet',5,false,1,.9),0);
assert.equal(atDrop('mite:longdead','mite:ancient_metal_chainmail_helmet',5,true,59,.7),1);
assert.equal(atDrop('mite:longdead','mite:ancient_metal_chainmail_helmet',5,true,60,.7),0);
assert(Math.abs(atDrop('minecraft:skeleton','minecraft:diamond_helmet',5,false,10)-.085)<1e-6);
assert(Math.abs(atDrop('mite:ancient_bone_lord','minecraft:bow',0,false,10)-.085)<1e-6);
console.log('PASS: three distinct full armor kits after day 30, late transition, worn items, no duplication, original picked-up/25%-durability gate, vanilla gear unchanged.');

const eventId=n=>Number(Object.entries(oldWire.exports).find(([_,e])=>e[2]===n)[0]);
const daytick=(day,hr=0)=>gameTime=(day-1)*24000+hr;
const worldPre=()=>legacyCall(eventId('level_tick_pre'),cat(u(0),level));
const bed=()=>legacyCall(eventId('can_player_sleep'),cat(uuid,s('Host'),pos,no));
const makeSpawns=(dim)=>legacyCall(eventId('potential_spawns'),cat(s(dim),s('monster'),pos,u(1),s('minecraft:zombie'),u(10),u(1),u(1),b(1),no));
portalDim='minecraft:overworld'; timed=true; artificialAi=false; artificialCombat=false; progression=false;
daytick(29,13000);worldPre();assert.deepEqual(weatherWrites.at(-1),[11000,0,0,0]);
assert.equal(limits[0],70);
daytick(32,0);worldPre();assert.deepEqual(weatherWrites.at(-1),[0,13000,1,1]);
daytick(32,13000);worldPre();assert.deepEqual(weatherWrites.at(-1),[11000,0,0,0]);
assert.equal(limits[0],105);
assert(bed().includes(Buffer.from('other_problem')));
assert(makeSpawns(ov).includes(Buffer.from('mite:demon_spider')));
assert(!makeSpawns('mite:underworld').includes(Buffer.from('mite:demon_spider')));
const wrote=weatherWrites.length;worldPre();assert.equal(weatherWrites.length,wrote,'weather not rewritten at same phase');
daytick(33,0);worldPre();assert.equal(limits[0],70);assert(!bed().includes(Buffer.from('other_problem')));
daytick(128,13000);worldPre();assert.equal(limits[1],20);assert.equal(limits[0],70);
assert(!makeSpawns(ov).includes(Buffer.from('minecraft:zombie')),'blue blocks skylit monster spawns');
darkSky=0;assert(makeSpawns(ov).includes(Buffer.from('minecraft:zombie')),'blue leaves cave monsters');
daytick(129,0);worldPre();assert.equal(limits[1],10);
daytick(144,13000);worldPre();assert.equal(limits[0],105);
portalDim='mite:underworld';limits=[70,10,15,5,5,5,20];gameTime=40;
worldPre();assert.deepEqual(limits,[26,10,4,5,5,5,20]);
const capWrites=limitWrites.length;worldPre();assert.equal(limitWrites.length,capWrites);
gameTime=73;caveMode={};worldPre();assert.equal(caveSpawn.length,1);
assert.match(caveSpawn[0][0],/^(mite|minecraft):/);
assert.equal(caveSpawn[0][2],44);
const caveDist=Math.hypot(caveSpawn[0][1]-.5,caveSpawn[0][3]-.5);
assert(caveDist>24 && caveDist<36);
for(const bad of [{rules:false},{difficulty:'peaceful'},{light:1},{loaded:false},{crowd:true}]){
  caveMode=bad;worldPre();assert.equal(caveSpawn.length,1,JSON.stringify(bad));
}
caveMode={};gameTime=74;worldPre();assert.equal(caveSpawn.length,1,'rate limited');
caveMode=null;gameTime=40;
console.log('PASS: empty caves repopulate at a safe distance, without lighting up, loading new chunks or overriding spawn rules and cap.');
portalDim='minecraft:the_nether';limits=[70,10,15,5,5,5,20];worldPre();assert.equal(limits[0],70);
console.log('PASS: world tick changes storm/clear, prevents Blood Moon sleep, adjusts/reverts caps, limits Blue Moon enemies only above ground; normal dimensions unchanged.');

portalDim='mite:underworld';portalWorld=null;portalPlayer=[0,44,0];entityTicks=200;xp=0;mode=0;
const pref=(s,retry=0)=>cat(u(retry?3:2),
 j('mite_underworld_teleport_enabled'),u(1),b(1),
 j('mite_underworld_exposure_s'),u(3),u(s),
 ...(retry?[j('mite_underworld_retry_s'),u(3),u(retry)]:[]));
let ecount=portalMoves.length;
playerData=u(0);post(0);assert.equal(portalMoves.length,ecount,'default off');
playerData=pref(1799);cannotLand=true;post(0);assert.equal(portalMoves.length,ecount,'no unsafe teleport');
assert.equal(intIn(playerData,'mite_underworld_retry_s'),10);
playerData=pref(1799);cannotLand=false;post(0);
assert.equal(portalMoves.length,ecount+1);assert.deepEqual(portalMoves.at(-1),['land',44]);
assert(!playerData.includes(j('mite_underworld_exposure_s')),'success clears persisted timer');
playerData=pref(160);portalDim='minecraft:overworld';post(0);assert.equal(intIn(playerData,'mite_underworld_exposure_s'),159);
playerData=u(0);portalDim='minecraft:the_nether';hazard=true;
for(let t=1;t<=21;t++){entityTicks=t;post(0);}
assert.deepEqual(damageWrites,['minecraft:in_fire']);
portalDim='minecraft:overworld';for(let t=22;t<=45;t++){entityTicks=t;post(0);}
assert.equal(damageWrites.length,1,'netherrack is not hot in the overworld');
console.log('PASS: persisted underground timer, default off, safe teleport/retry, surface decay, Nether-only fire every 21 contact ticks.');

gameTime=0;mode=0;newFire=[];fx=[];healed=[];
const newMobTick=(entity,kind)=>legacyCall(119,cat(s(ov),u(entity),s('mite:'+kind)));
join(ov,64,false,'mite:fire_elemental'); // initializes resistance lookup from the runtime registry.
assert.equal(fireCheck('mite:fire_elemental','minecraft:player_attack'),1);
assert.equal(fireCheck('mite:fire_elemental','minecraft:dry_out'),0);
assert.equal(fireCheck('mite:pudding','minecraft:arrow'),1);
assert.equal(fireCheck('mite:pudding','minecraft:lava'),0);
const swing=(kind,weapon)=>legacyCall(Number(fireHook[0]),cat(u(64),s('mite:'+kind),s('minecraft:player_attack'),
 u(41),u(41),no,Buffer.alloc(48),yes(stackWire(weapon,1)),dmgBox(2),no)).at(0);
assert.equal(swing('nightwing','mite:silver_sword'),0);
assert.equal(swing('nightwing','minecraft:iron_pickaxe'),1);
assert.equal(swing('earth_elemental','minecraft:iron_pickaxe'),0);
assert.equal(swing('earth_elemental','mite:silver_sword'),1);
targetMob='mite:fire_elemental';damage();post(0);
assert.deepEqual(newFire,[[41,120]]);
targetMob='mite:black_widow_spider';damage();post(0);
assert.deepEqual(effectSummary(),[[22,240,0]]);
targetMob='mite:vampire_bat';damage();post(0);
assert.deepEqual(healed,[2]);
targetMob='mite:nightwing';fx=[];damage();post(0);
assert.deepEqual(effectSummary(),[[23,80,0]]);
mobNbt=cat(u(1),j('Size'),u(3),u(1));
healthWrites=[];
join(ov,65,false,'mite:pudding');
assert.deepEqual(healthWrites,[['minecraft:attack_damage',8],['minecraft:max_health',8],['minecraft:movement_speed',0.65]],'size 2 keeps Pudding attack and has stronger size-scaled HP/speed');
mobNbt=null;
lavaContact=true;spawnCalls=[];newRemovals=[];mode=1;
for(let n=0;n<20;n++){ entityTicks=n*5;newMobTick(65,'earth_elemental'); }
assert.deepEqual(spawnCalls,['mite:earth_elemental_stone_magma']);
assert.deepEqual(newRemovals,[65], 'conversion removes old body without a second death/drop');
lavaContact=false;
console.log('PASS: guest verifies new wolf texture routing, spells/resistances/corrosion bases, and thermal body conversion.');
// Probe the packed guest: idle cave pursuits avoid native health/level/position
// lookups, but active pursuits and independent thermal handling are retained.
entityTicks=5;perfProbe=[];
legacyCall(119,cat(s('mite:underworld'),u(40),s('mite:hellhound')));
assert(!perfProbe.includes('living_health') && !perfProbe.includes('entity_position'));
assert(perfProbe.includes('entity_tick_count'));
entityTicks=20;perfProbe=[];
legacyCall(119,cat(s('mite:underworld'),u(40),s('mite:hellhound')));
assert(perfProbe.includes('living_health') && perfProbe.includes('entity_position'));
entityTicks=5;perfProbe=[];
legacyCall(119,cat(s('mite:underworld'),u(40),s('mite:earth_elemental')));
assert(perfProbe.includes('living_health') && perfProbe.includes('entity_position'));
perfProbe=null;
console.log('PASS: cave AI skips native lookups off-cadence, while movement and independent elemental temperature still execute.');


// Success-only destroyed block -> replace the engine's next wear, never touch
// drops or melee. Both hooks use the actual packed guest.
function miningWear(tool,block,prev=0,record=true){
  const stack=prev?worn(tool,prev):stackWire(tool,1);
  gemHeld=stack;
  if(record)legacyCall(483,cat(pos,u(itemId(block)),Buffer.alloc(2),no));
  const buf=legacyCall(735,cat(armorParts.get(tool),stack,yes(cat(q(7),u(41))),u(1),no));
  gemHeld=null;
  return buf;
}
portalDim=ov;mode=0;
assert(miningWear('mite:iron_pickaxe','minecraft:stone').includes(u(240)),'R196 stone wears a pick 240');
assert(miningWear('mite:vibranium_war_hammer','minecraft:stone').includes(u(160)),'R196 stone wears a war hammer 160');
assert(!miningWear('mite:iron_pickaxe','minecraft:stone',0,false).includes(u(240)),'mining charge consumed once');
mode=1;
assert(!miningWear('mite:iron_pickaxe','minecraft:stone').includes(u(240)),'creative is untouched');
// Retest the safe dungeon rewrite after an authenticated chest-open signal.
portalDim='mite:underworld';timed=false;portalWorld=new Map();portalFill='minecraft:air';
for(let n=0;n<55;n++)worldPre();
portalWorld.set('1001,-24,17','minecraft:spawner');portalWorld.set('1001,-25,17','minecraft:cobblestone');
chestFill(1000);
nativeSpawnerWire=cat(u(1),j('SpawnData'),u(10),u(1),j('entity'),u(10),u(1),j('id'),u(8),j('minecraft:zombie'));
for(let i=0;i<5;i++)worldPre();
assert.equal(spawnerPatches.length,1,'one room is changed once, no duplicate rewrites');
assert(['revenant','ghoul','wight','shadow','zombie_lord','longdead','longdead_guardian','bone_lord','ancient_bone_lord','compressed_skeleton'].some(k=>spawnerPatches[0].includes(j('mite:'+k))));
assert(spawnerPatches[0].includes(j('SpawnPotentials')));
nativeSpawnerWire=null;portalWorld=null;
console.log('PASS: an authenticated Underworld dungeon chest queues one persistent old-MITE spawner rewrite.');
console.log('PASS: authentic R196 stone wear 240/pick, 160/war hammer; only completed noncreative mining is charged once.');
// Real production damage and projectile hook bytes. Weakness help is per
// attacker and coalesced, and player's snowball never hurts a stock skeleton.
mode=0;entityTicks=600;actionText=[];
assert.equal(swing('nightwing','minecraft:iron_pickaxe'),1);
post(0);
assert(actionText.some(x=>x.includes(Buffer.from('用银剑或魔法'))));
const alreadyHinted=actionText.length;
assert.equal(swing('nightwing','minecraft:iron_pickaxe'),1);
post(0);
assert.equal(actionText.length,alreadyHinted,'repeated blocked hit is throttled');
assert.equal(swing('nightwing','mite:silver_sword'),0);
assert.equal(swing('earth_elemental_wood','minecraft:iron_pickaxe'),1);
post(0);
assert(actionText.some(x=>x.includes(Buffer.from('用斧头'))));
assert.equal(fireCheck('mite:ooze','minecraft:thrown'),0);
assert.equal(fireCheck('mite:clay_golem','minecraft:player_attack'),0);
const snowHit=(kind)=>legacyCall(106,cat(s(ov),u(90),s('minecraft:snowball'),u(41),yes(u(65)),s(kind),
    Buffer.alloc(24),Buffer.alloc(24),no));
assert.equal(legacyCall(105,no)[0],1,'projectile impact hooks enabled');
artificialAi=true;const beforeSnow=damageWrites.length;
for(const mob of ['fire_elemental','ooze','pudding','netherspawn'])snowHit('mite:'+mob);
snowHit('minecraft:skeleton');
assert.deepEqual(damageWrites.slice(beforeSnow),Array(4).fill('minecraft:thrown'));
artificialAi=false;
console.log('PASS: blocked hits give rate-limited player tips, silver/pick/fire remain effective, and snowball impact routes real damage only to the four vulnerable variants.');
