from pathlib import Path
import hashlib,json,tomllib,zipfile
p=Path(__file__).resolve().parents[1]
ns='mite'
# 0.4.81 针对支持 FoodRules 的 NCLR 2.5.2；不再固守旧宿主回退路径。
_wr=(p/'src/world_rules.rs').read_text()
_hud=(p/'src/health_hud.rs').read_text()
assert 'p.set_food_rules(h,rules)' in _wr and 'ensure_food_rules(h,p,cap)' in _wr
assert 'p.food_rules(h)' in _hud and 'let icons=(cap+1)/2;' in _hud
assets=next((p/'upstream').glob('MITE-ITE-*'))/'src/assets/minecraft'
with zipfile.ZipFile(p/'output/贝爷生存.hmod') as z:
    assert z.testzip() is None
    m=tomllib.loads(z.read('horizon-mod.toml').decode())
    assert m['id']==ns and m.get('name')=='贝爷生存' and not m.get('requires') and m['version']==tomllib.loads((p/'horizon-mod.toml').read_text())['version']
    registered=json.loads(z.read('src/tool_wear_ids.rs'))
    assert len(registered)==len(set(registered)) and len(registered)>=70
    for k,dur in [('flint_hatchet',400),('copper_pickaxe',4800),('iron_pickaxe',9600),('mithril_pickaxe',76800),('adamantium_pickaxe',307200),('vibranium_pickaxe',614400)]:
        assert f'{ns}:{k}' in registered
        assert json.loads(z.read(f'data/{ns}/horizon/item/{k}.json'))['components']['minecraft:max_damage']==dur
    for k,dur in [('obsidian_shovel',4800),('obsidian_knife',4800),('obsidian_hatchet',4800),('obsidian_axe',14400)]:
        assert f'{ns}:{k}' in registered,k
        obj=json.loads(z.read(f'data/{ns}/horizon/item/{k}.json'))
        assert obj['components']['minecraft:max_damage']==dur,(k,obj)
        assert f'assets/{ns}/textures/item/{k}.png' in z.namelist(),k
    assert not any('workbench_obsidian' in n for n in z.namelist()),'stale workbench_obsidian file'
    for k in [n for n in z.namelist() if n.startswith(f'data/{ns}/horizon/creative_tab/') and n.endswith('.json')]:
        assert f'{ns}:workbench_obsidian' not in json.loads(z.read(k))['items'],k
    assert m['wasm']['sha512']==hashlib.sha512(z.read('mod.wasm')).hexdigest()
    assert all(k.startswith((f'assets/{ns}/',f'data/{ns}/')) for k in z.namelist() if k.startswith(('assets/','data/')) and k not in {'data/minecraft/tags/enchantment/in_enchanting_table.json','data/minecraft/tags/item/arrows.json','data/minecraft/tags/block/mineable/pickaxe.json',*(f'data/minecraft/tags/item/{k}.json' for k in ('head_armor','chest_armor','leg_armor','foot_armor','enchantable/armor','trimmable_armor'))})
    assert not any(k.endswith(('.exe','.jar','.class')) for k in z.namelist())
    pre=f'data/{ns}/recipe/'
    recipes={k[len(pre):-5]:json.loads(z.read(k)) for k in z.namelist() if k.startswith(pre) and k.endswith('.json')}
    assert len(recipes)>0,recipes.keys()
    assert recipes['vibranium_chestplate']['pattern']==['# #','###','###']
    for key,pattern,template,damage,durability,tag in [
        ('war_hammer',['III','ISI',' S '],'pickaxe',11,1024000,'pickaxe'),
        ('battle_axe',['I I','ISI',' S '],'axe',13,819200,'axe'),
    ]:
        k='vibranium_'+key
        obj=json.loads(z.read(f'data/{ns}/horizon/item/{k}.json'))
        assert obj['template']=='minecraft:netherite_'+template
        c=obj['components']
        assert c['minecraft:max_damage']==durability
        assert c['minecraft:enchantable']['value']==120
        mods={a['type']:a for a in c['minecraft:attribute_modifiers']}
        assert mods['minecraft:attack_damage']['amount']==damage
        assert mods['minecraft:entity_interaction_range']['amount']==.75
        assert all(a['slot']=='mainhand' for a in mods.values())
        assert c['minecraft:tool']['rules'][-1]=={'blocks':'#minecraft:mineable/'+tag,'speed':10.5,'correct_for_drops':True}
        assert z.read(f'assets/{ns}/textures/item/{k}.png')==(assets/f'textures/items/{k}.png').read_bytes()
    assert recipes['vibranium_bow']['pattern']==['NSL','SVL','NSL']
    assert recipes['obsidian_stick']['pattern']==['#','#']
    assert recipes['flint_hatchet']['pattern']==['SF','S ']
    assert recipes['flint_hatchet']['key']=={'S':'minecraft:stick','F':'minecraft:flint'}
    fa=json.loads(z.read(f'data/{ns}/advancement/recipes/misc/workbench_flint.json'))
    assert fa['rewards']['recipes']==[f'{ns}:workbench_flint'] and len(fa['requirements'][0])>=3
    assert len(recipes['vibranium_block_from_ingots']['ingredients'])==9
    assert recipes['vibranium_ingots_from_block']['result']['count']==9
    assert recipes['vibranium_nugget_from_ingot']['result']['count']==9
    assert recipes['vibranium_ingot_from_alloy']['pattern']==['NIN','IDI','NIN']
    assert recipes['furnace_vibranium']['key']['N']==f'{ns}:furnace_netherrack'
    for k in ('furnace_netherrack','furnace_vibranium'):
        assert json.loads(z.read(f'data/{ns}/horizon/menu/{k}.json'))['slots']==3
    assert recipes['diamond_from_chunks']['ingredients']==[f'{ns}:diamond_chunk']*4
    # Start from ordinary world drops + ordinary crafted materials, then walk the
    # real JSON dependency graph. Netherite scrap is deliberately NOT a seed.
    available={'minecraft:'+x for x in 'stick flint obsidian netherrack furnace iron_ingot lapis_lazuli amethyst_shard diamond coal coal_block blaze_powder blaze_rod string ancient_debris nether_star gold_ingot copper_ingot copper_block iron_block leather clay terracotta sandstone stone_slab'.split()}
    available.update({f'{ns}:silver_nugget',f'{ns}:ancient_metal_nugget'})
    available.update({'#minecraft:logs','#minecraft:planks'})
    def tag_ok(dep):
        if dep in available:return True
        if not dep.startswith('#'):return False
        name=dep[1:];path='data/'+name.replace(':','/tags/item/',1)+'.json'
        vals=json.loads(z.read(path))['values']
        return any(v in available for v in vals)
    todo=list(recipes.values()); used=set()
    while True:
        before=set(available)
        for r in todo:
            deps=set(r['ingredients'] if 'ingredients' in r else r['key'].values())
            if all(tag_ok(d) for d in deps):available.add(r['result']['id'])
        if {f'{ns}:furnace_netherrack','minecraft:ancient_debris','minecraft:blaze_rod'}<=available:
            available.add('minecraft:netherite_scrap')
        if {f'{ns}:furnace_vibranium',f'{ns}:blaze_coal','minecraft:coal_block'}<=available:
            available.add(f'{ns}:diamond_chunk')
        if available==before:break
    assert {f'{ns}:'+k for k in ['workbench_flint','workbench_iron','mithril_ingot','adamantium_ingot','vibranium','vibranium_chestplate','vibranium_bow','furnace_vibranium','diamond_chunk','disassembly_table']}<=available
    for metal in ('copper','iron','ancient_metal','mithril','adamantium'):
        for key in ('war_hammer','battle_axe','dagger'):
            assert z.read(f'data/{ns}/horizon/item/{metal}_{key}.json')
        for suffix in ('','_chipped','_damaged'):
            assert z.read(f'assets/{ns}/items/anvil_{metal}{suffix}.json')
        assert ns+':anvil_'+metal in available
    # 除燧石手斧(碎石斧)可在随身 2x2 制作外，其余模组工具/武器仅限工作台。
    for r in recipes.values():
        rid=r.get('result',{}).get('id','')
        assert not (rid!=ns+':flint_hatchet' and rid.startswith(ns+':') and rid.rsplit('_',1)[-1] in
            {'sword','pickaxe','axe','shovel','hoe','hatchet','knife','dagger','war_hammer','mattock','scythe','shears'}),rid
    for t in ('copper','silver','iron','obsidian','ancient_metal','mithril','adamantium','vibranium'):
        for suf in ('_bucket','_bucket_lava'):
            k=t+suf
            assert f'data/{ns}/horizon/item/{k}.json' in z.namelist(),k
            assert f'assets/{ns}/textures/item/{k}.png' in z.namelist(),k
    _bzh=json.loads(z.read(f'assets/{ns}/lang/zh_cn.json'))
    assert all(f'item.{ns}.{t}{suf}' in _bzh for t in ('copper','silver','iron','obsidian','ancient_metal','mithril','adamantium','vibranium') for suf in ('_bucket','_bucket_lava'))
    for k in ('copper_pickaxe','iron_pickaxe','mithril_pickaxe','adamantium_pickaxe','vibranium_pickaxe','silver_sword','flint_hatchet'):
        assert f'data/{ns}/horizon/item/{k}.json' in z.namelist(),k
    for k,tries in [('mithril_ore',10),('adamantium_ore',5),('deepslate_mithril_ore',10),('deepslate_adamantium_ore',5)]:
        prefix=f'data/{ns}/'
        block=json.loads(z.read(prefix+f'horizon/block/{k}.json'))
        ore=json.loads(z.read(prefix+f'worldgen/feature/{k}.json'))
        placed=json.loads(z.read(prefix+f'worldgen/placed_feature/{k}.json'))
        drops=json.loads(z.read(prefix+f'loot_table/blocks/{k}.json'))['pools'][0]['entries']
        assert all(e['name']==f'{ns}:{k}' for e in drops)
        assert block['item'] and ore['type']=='minecraft:ore' and ore['size']==3
        assert all(t['state']==f'{ns}:{k}' for t in ore['targets'])
        assert placed['feature']==f'{ns}:{k}' and placed['placement'][0]['count']==tries
        assert z.read(f'assets/{ns}/textures/block/{k}.png').startswith(b'\x89PNG')
    # Every inventory item is discoverable in exactly one creative tab and
    # has a model and both translations. Catalog covers exact upstream ids.
    tab_dir=f'data/{ns}/horizon/creative_tab/'
    t={k:json.loads(z.read(tab_dir+k+'.json')) for k in ('materials','tiers','stations','enchantments','variant_eggs','foods')}
    assert f'{tab_dir}variant_armor.json' not in z.namelist()
    assert f'{tab_dir}catalog.json' not in z.namelist()
    # 原“振金材料”页并入“移植材料”页，且不再混在装备页。
    for k in ('obsidian_stick','vibranium','vibranium_nugget','blaze_coal','diamond_chunk','block_vibranium','block_adamantium'):
        assert f'{ns}:{k}' in t['materials']['items'],k
        assert f'{ns}:{k}' not in t['tiers']['items'],k
    assert 'minecraft:redstone_block' in t['materials']['items']
    assert 'minecraft:redstone_block' not in t['tiers']['items']
    gear=t['tiers']['items']
    tier_marks=['flint_hatchet','copper_sword','rusted_iron_helmet','iron_pickaxe',
        'silver_sword','obsidian_axe','ancient_metal_sword','mithril_sword','adamantium_sword','vibranium_bow']
    positions=[gear.index(f'{ns}:{k}') for k in tier_marks]
    assert positions==sorted(positions),positions
    assert len(t['stations']['items'])==17
    for k in t['stations']['items']:
        assert k in available,k
    assert all(f'{ns}:{a}_{i}' in t['tiers']['items'] for a in ('rusted_iron','ancient_metal_chainmail','vibranium') for i in ('helmet','chestplate','leggings','boots'))
    assert t['enchantments']['items']==[f'{ns}:emerald_enchanting_table',f'{ns}:diamond_enchanting_table','minecraft:enchanted_golden_apple']
    foods=['edible_wheat_seeds','orange','pear','peach','cherry','plum','wild_grapes','meat_skewer','fruit_salad']
    assert t['foods']['items']==[f'{ns}:{k}' for k in foods]
    assert t['foods']['title']=='itemGroup.mite.foods' and t['foods']['icon']==f'{ns}:orange'
    assert f'{ns}:debug_console' in t['materials']['items']
    assert json.loads(z.read(f'data/{ns}/horizon/menu/debug_console.json'))=={'slots':1,'data_slots':0}
    assert json.loads(z.read(f'data/{ns}/horizon/menu/disassembly_table.json'))=={'slots':10,'data_slots':256}
    assert recipes['disassembly_table']['key']['W']=='#mite:workbenches'
    assert set(json.loads(z.read(f'data/{ns}/tags/item/workbenches.json'))['values'])=={f'{ns}:'+k for k in ('workbench_flint','workbench_copper','workbench_silver','workbench_gold','workbench_iron','workbench_ancient_metal','workbench_mithril','workbench_adamantium','timed_workbench')}
    zh=json.loads(z.read(f'assets/{ns}/lang/zh_cn.json')); en=json.loads(z.read(f'assets/{ns}/lang/en_us.json'))
    assert zh['item.mite.orange']=='橙子' and en['item.mite.orange']=='Orange'
    assert zh['item.mite.wild_grapes']=='野葡萄' and en['item.mite.wild_grapes']=='Wild Grapes'
    assert zh['item.mite.edible_wheat_seeds']=='可食用小麦种子' and en['item.mite.edible_wheat_seeds']=='Edible Wheat Seeds'
    assert all(f'{ns}:{k}' not in t['materials']['items'] and f'{ns}:{k}' not in t['tiers']['items'] for k in foods)
    for k,nutr,sat in [('edible_wheat_seeds',1,0.2),('orange',4,0.6),('wild_grapes',3,0.5),('meat_skewer',8,1.2),('fruit_salad',6,1.0)]:
        obj=json.loads(z.read(f'data/{ns}/horizon/item/{k}.json'))
        assert obj['template']=='minecraft:apple' and obj['components']['minecraft:food']=={'nutrition':nutr,'saturation':sat},k
        assert z.read(f'assets/{ns}/textures/item/{k}.png').startswith(b'\x89PNG')
    assert 'fruit_salad' in recipes and 'meat_skewer' in recipes
    assert recipes['ancient_metal_chain']['pattern']==[' I ','I I',' I ']
    assert recipes['ancient_metal_chain']['key']['I']==f'{ns}:ancient_metal_nugget'
    for armor,prot,dur,enchanted in [('rusted_iron',6,8,False),('ancient_metal_chainmail',6,16,True),('ancient_metal',8,32,True)]:
        equipment=json.loads(z.read(f'assets/{ns}/equipment/{armor}.json'))
        for grou,ix in [('humanoid',1),('humanoid_leggings',2)]:
            assert equipment['layers'][grou]==[{'texture':f'{ns}:{armor}'}]
            assert z.read(f'assets/{ns}/textures/entity/equipment/{grou}/{armor}.png')==(p/f'assets-r196/models/armor/{armor}_layer_{ix}.png').read_bytes()
        for piece,slot,n in [('helmet','head',5),('chestplate','chest',8),('leggings','legs',7),('boots','feet',4)]:
            k=armor+'_'+piece
            cp=json.loads(z.read(f'data/{ns}/horizon/item/{k}.json'))['components']
            assert cp['minecraft:max_damage']==dur*n and cp['minecraft:damage']==0
            assert cp['minecraft:equippable']['asset_id']==f'{ns}:{armor}' and cp['minecraft:equippable']['slot']==slot
            assert cp['minecraft:attribute_modifiers'][0]['amount']==prot*n/24
            assert ('minecraft:enchantable' in cp)==enchanted
            assert (k in recipes)==enchanted
            if enchanted:
                assert recipes[k]['key']=={'I':f'{ns}:'+('ancient_metal_chain' if armor.endswith('chainmail') else 'ancient_metal_ingot')}
            assert z.read(f'assets/{ns}/textures/item/{k}.png')==(p/f'assets-r196/items/armor/{k}.png').read_bytes()

    ids=[x for tab in t.values() for x in tab['items'] if x.startswith(ns+':')]
    assert len(ids)==len(set(ids))
    assert not any(k.startswith(ns+':anvil_') and k.endswith(('_chipped','_damaged')) for k in ids)
    assert sum(k.startswith(ns+':anvil_') for k in ids)==6
    assert json.loads(z.read(f'data/{ns}/horizon/menu/metal_anvil.json'))=={'slots':3,'data_slots':4}
    item_prefix=f'data/{ns}/horizon/item/'
    block_prefix=f'data/{ns}/horizon/block/'
    expected={ns+':'+k[len(item_prefix):-5] for k in z.namelist() if k.startswith(item_prefix)}
    expected|={ns+':'+k[len(block_prefix):-5] for k in z.namelist()
               if k.startswith(block_prefix) and json.loads(z.read(k)).get('item') is True}
    expected-={ns+':raw_mithril',ns+':raw_adamantium',ns+':furnace_vibranium_burning',ns+':flint_pickaxe'}
    expected={k for k in expected if not (k.startswith(ns+':anvil_') and k.endswith(('_chipped','_damaged')))}
    assert set(ids)==expected,(set(ids)^expected)
    for lang in ('zh_cn','en_us'):
        lg=json.loads(z.read(f'assets/{ns}/lang/{lang}.json'))
        assert all(tab['title'] in lg and tab['icon'] in expected for tab in t.values())
        for identifier in ids:
            suffix='.'+identifier.replace(':','.')
            assert any(lg.get(typ+suffix) for typ in ('item','block')), (lang,identifier)
    for identifier in ids:
        json.loads(z.read(f"assets/{ns}/items/{identifier.split(':')[1]}.json"))
    for k in ('flint_hatchet','flint_pickaxe','raw_mithril','raw_adamantium',
              'mithril_ingot','mithril_nugget','adamantium_ingot','adamantium_nugget',
              'mithril_pickaxe','adamantium_pickaxe','copper_nugget','silver_nugget','silver_ingot'):
        model=json.loads(z.read(f'assets/{ns}/items/{k}.json'))['model']['model']
        assert model==f'{ns}:item/{k}'
        assert z.read(f'assets/{ns}/textures/item/{k}.png').startswith(b'\x89PNG')
    assert z.read(f'assets/{ns}/textures/block/block_adamantium.png')==(p/'assets-r196/blocks/adamantium_block.png').read_bytes()
    for k in ('mithril_ore','adamantium_ore'):
        assert z.read(f'assets/{ns}/textures/block/{k}.png')==(p/f'assets-r196/blocks/{k}.png').read_bytes()
    anvil=recipes['anvil_vibranium']
    assert anvil['pattern']==['AVA',' I ','ISI']
    assert anvil['key']['S']=='minecraft:nether_star' and anvil['key']['A']==ns+':block_adamantium'
    assert ns+':anvil_vibranium' in available
    for damage,suf in enumerate(('', '_chipped', '_damaged')):
        key='anvil_vibranium'+suf
        assert z.read(f'assets/{ns}/textures/block/{key}_top.png') == (
            assets/f'textures/blocks/anvil/vibranium/top_damaged_{damage}.png').read_bytes()
        assert len(json.loads(z.read(f'assets/{ns}/blockstates/{key}.json'))['variants'])==4
    assert 'ancient_metal_alloy' not in recipes
    biome=json.loads(z.read(f'data/{ns}/worldgen/biome/underworld_caverns.json'))
    assert biome['carvers']==[], 'underworld cannot run the overworld carvers on top of its own caves'
    under_ores=('coal','copper','iron','gold','redstone','lapis','diamond','emerald')
    assert set(biome['features'][6])=={f'{ns}:{k}' for k in ('mithril_ore','deepslate_mithril_ore','adamantium_ore','deepslate_adamantium_ore','silver_ore','deepslate_silver_ore','mantle')}|{f'{ns}:underworld_ore_{m}' for m in under_ores}
    for ore in under_ores:
        f=json.loads(z.read(f'data/{ns}/worldgen/feature/underworld_ore_{ore}.json'))
        assert {x['state'] for x in f['targets']}=={f'minecraft:{ore}_ore',f'minecraft:deepslate_{ore}_ore'}
        assert {x['target']['tag'] for x in f['targets']}=={'minecraft:stone_ore_replaceables','minecraft:deepslate_ore_replaceables'}
        pl=json.loads(z.read(f'data/{ns}/worldgen/placed_feature/underworld_ore_{ore}.json'))
        hr=pl['placement'][2]['height']
        assert hr['min_inclusive']['absolute']<-8<0<=hr['max_inclusive']['absolute']
    assert z.read(f'assets/{ns}/textures/block/silver_ore.png')==(p/'assets-r196/blocks/silver_ore.png').read_bytes()
    n=json.loads(z.read(f'data/{ns}/worldgen/noise_settings/underworld_stone.json'))
    final=n['noise_router']['final_density']
    assert final['type']=='minecraft:add' and final['right']=={'type':'minecraft:beardifier'}
    interp=final['left']
    assert (interp['type'],interp['cell_size_xz'],interp['cell_size_y'])==('minecraft:interpolated',8,16)
    assert set(biome['features'][3])=={f'{ns}:underworld_dungeon',f'{ns}:mid_underworld_dungeon',f'{ns}:upper_underworld_dungeon',f'{ns}:high_underworld_dungeon'}
    for k,lo,hi in [('underworld_dungeon',-44,-13),('mid_underworld_dungeon',20,95),('upper_underworld_dungeon',140,171),('high_underworld_dungeon',210,280)]:
        pl=json.loads(z.read(f'data/{ns}/worldgen/placed_feature/{k}.json'))
        assert pl['placement'][2]['height']=={'type':'minecraft:uniform','min_inclusive':{'absolute':lo},'max_inclusive':{'absolute':hi}}
    for sid,pool in [('underworld_trial_chambers','minecraft:trial_chambers/chamber/end'),('underworld_ancient_city','minecraft:ancient_city/city_center')]:
        st=json.loads(z.read(f'data/{ns}/worldgen/structure/{sid}.json'))
        assert st['type']=='minecraft:jigsaw' and st['start_pool']==pool and st['use_expansion_hack'] is False
        assert st['biomes']==f'#mite:has_structure/{sid}'
        assert json.loads(z.read(f'data/{ns}/tags/worldgen/biome/has_structure/{sid}.json'))=={'replace':False,'values':['mite:underworld_caverns']}
        ss=json.loads(z.read(f'data/{ns}/worldgen/structure_set/{sid}.json'))
        assert ss['structures']==[{'structure':f'{ns}:{sid}','weight':1}] and ss['placement']['type']=='minecraft:random_spread'
    trial=json.loads(z.read(f'data/{ns}/worldgen/structure/underworld_trial_chambers.json'))
    assert trial['start_height']['min_inclusive']['absolute']==168 and trial['start_height']['max_inclusive']['absolute']==232
    assert json.loads(z.read(f'data/{ns}/worldgen/structure_set/underworld_trial_chambers.json'))['placement']['spacing']==12
    assert json.loads(z.read(f'data/{ns}/worldgen/structure_set/underworld_trial_chambers.json'))['placement']['separation']==4
    assert any(a.get('alias')=='minecraft:trial_chambers/spawner/contents/melee' for a in trial['pool_aliases'])
    city=json.loads(z.read(f'data/{ns}/worldgen/structure/underworld_ancient_city.json'))
    assert city['start_height']['min_inclusive']['absolute']==-22 and city['start_height']['max_inclusive']['absolute']==-12 and city['start_jigsaw_name']=='minecraft:city_anchor'
    assert city['terrain_adaptation']=='beard_thin' and city['horizon:enhanced_terrain_adaptation']['top']=='carve'
    assert city['horizon:enhanced_terrain_adaptation']['padding']['top']>=16 and city['horizon:enhanced_terrain_adaptation']['bottom']=='bury'
    ore_mod=json.loads(z.read(f'data/{ns}/neoforge/biome_modifier/add_mithril_ore.json'))
    assert ore_mod['biomes']=='#minecraft:is_overworld' and ore_mod['features']==[f'{ns}:mithril_ore',f'{ns}:deepslate_mithril_ore']
    assert f'data/{ns}/neoforge/biome_modifier/add_adamantium_ore.json' not in z.namelist()
    mantle=json.loads(z.read(f'data/{ns}/worldgen/feature/mantle.json'))
    assert mantle['targets'][0]['target']['tag']=='minecraft:deepslate_ore_replaceables'
    assert z.read(f'assets/{ns}/textures/block/mantle.png')==(p/'assets-r196/blocks/mantle.png').read_bytes()
    for k in ('underworld_dungeon','mid_underworld_dungeon','upper_underworld_dungeon','high_underworld_dungeon'):
        dp=json.loads(z.read(f'data/{ns}/worldgen/placed_feature/{k}.json'))
        assert dp['feature']==f'{ns}:underworld_dungeon' and dp['placement'][-1]=={'type':'minecraft:biome'} and dp['placement'][0]['count']==96
    assert set(biome['features'][9]) >= {f'{ns}:underworld_{k}' for k in ('cobweb','mycelium','brown_mushroom','red_mushroom')}
    for k,slot in [('helmet','head'),('chestplate','chest'),('leggings','legs'),('boots','feet')]:
        cp=json.loads(z.read(f'data/{ns}/horizon/item/copper_{k}.json'))['components']
        assert cp['minecraft:equippable']['asset_id']==f'{ns}:copper_plate' and cp['minecraft:equippable']['slot']==slot
        assert z.read(f'assets/{ns}/textures/item/copper_{k}.png')==(p/f'assets-r196/items/armor/copper_{k}.png').read_bytes()
    for n,group in [(1,'humanoid'),(2,'humanoid_leggings')]:
        assert z.read(f'assets/{ns}/textures/entity/equipment/{group}/copper_plate.png')==(p/f'assets-r196/models/armor/copper_layer_{n}.png').read_bytes()
    assert json.loads(z.read(f'data/{ns}/worldgen/feature/underworld_dungeon.json'))['type']=='minecraft:monster_room'
    # Exploration structures must ship both a valid template and its own pool/set/rewards.
    import gzip
    from exploration_content import STRUCTURES
    for key,(make,biomes,spacing,separation,salt,surface,_) in STRUCTURES.items():
        stem=f'data/{ns}/worldgen/'
        st=json.loads(z.read(stem+'structure/'+key+'.json'))
        stset=json.loads(z.read(stem+'structure_set/'+key+'.json'))
        pool=json.loads(z.read(stem+'template_pool/'+key+'.json'))
        assert st['start_pool']==f'{ns}:{key}' and st['size']==0
        assert stset['placement']['spacing']==spacing and spacing>separation>=1
        assert stset['placement']['salt']==salt
        assert pool['elements'][0]['element']['location']==f'{ns}:{key}'
        payload=gzip.decompress(z.read(f'data/{ns}/structure/{key}.nbt'))
        assert payload.startswith(b'\x0a\x00\x00') and payload==gzip.decompress(make().nbt())
        assert json.loads(z.read(f'data/{ns}/loot_table/chests/{key}.json'))['pools']
    entity_prefix=f'data/{ns}/horizon/entity_type/'
    variants={k[len(entity_prefix):-5]:json.loads(z.read(k)) for k in z.namelist() if k.startswith(entity_prefix)}
    from extra_mob_data import EXTRA,FORMS,BOSS,SPHERES
    original={'revenant','ghoul','wight','shadow','longdead','longdead_guardian',
              'bone_lord','ancient_bone_lord','wood_spider','demon_spider','phase_spider','infernal_creeper'}
    # 0.4.7: MITE-ITE v2.0.30 non-boss additions (zombie lords, wandering witch, compressed skeleton).
    community={'zombie_lord','zombie_pigman_lord','wandering_witch','compressed_skeleton'}
    egg_keys=original|{row[0] for row in EXTRA}|community
    assert len(variants)==44 and set(variants)==egg_keys|{row[0] for row in FORMS}|{BOSS[0],'spider_chain'}
    rows=json.loads(z.read(f'data/{ns}/horizon_entity_model/mite_original.json'))
    def polycount(node):return len(node['polygons'])+sum(map(polycount,node['children'].values()))
    assert polycount(rows[f'{ns}:ancient_dragon#main'])>250
    assert variants['ancient_dragon']['attributes']['minecraft:max_health']==600
    # 0.4.11: these textures include R196 glow-layer eyes/cracks composited in.
    glow_for={'hellhound':'hellhound/hellhound_glow','nightwing':'bat/nightwing_glow',
              'vampire_bat':'bat/vampire_glow','giant_vampire_bat':'bat/vampire_glow',
              'black_widow_spider':'spider/black_widow_glow'}
    for k,_,skin,*_ in [*EXTRA,BOSS]:
        if k in {'invisible_stalker','fire_elemental'}:continue
        if k in glow_for:
            from PIL import Image
            import io
            gen=Image.open(io.BytesIO(z.read(f'assets/{ns}/textures/entity/{k}.png'))).convert('RGBA')
            glow=Image.open(p/f'assets-r196/entity/{glow_for[k]}.png').convert('RGBA')
            for y in range(glow.height):
                for x in range(glow.width):
                    if glow.getpixel((x,y))[3]>0:assert gen.getpixel((x,y))[3]>0
        elif k in {'revenant','longdead_guardian','bone_lord','ancient_bone_lord','clay_golem','clay_golem_hardened','earth_elemental','earth_elemental_wood','earth_elemental_stone','earth_elemental_stone_magma','earth_elemental_obsidian','earth_elemental_obsidian_magma','earth_elemental_netherrack','earth_elemental_netherrack_magma','earth_elemental_end_stone','earth_elemental_end_stone_magma'}:
            from PIL import Image
            import io
            gen=Image.open(io.BytesIO(z.read(f'assets/{ns}/textures/entity/{k}.png'))).convert('RGBA')
            orig=Image.open(p/f'assets-r196/entity/{skin}.png').convert('RGBA')
            assert gen.size==orig.size
            for yy in range(gen.height):
                for xx in range(gen.width):
                    g=gen.getpixel((xx,yy)); o=orig.getpixel((xx,yy))
                    if (xx,yy) in {(9,12),(10,12),(13,12),(14,12)} and o[3]==0:
                        assert g[3]==255
                    elif k=='revenant' and yy>=32 and o[3]==0 and g[3]!=0:
                        pass  # repacked modern left-limb UVs
                    else:
                        assert g==o,(k,xx,yy,g,o)
        else:
            assert z.read(f'assets/{ns}/textures/entity/{k}.png')==(p/f'assets-r196/entity/{skin}.png').read_bytes()
    for k in SPHERES:
        assert f'{ns}:{k}_sphere' in t['materials']['items']
    eggs=t['variant_eggs']['items']
    assert len(eggs)==33 and {egg.removeprefix(ns+':').removesuffix('_spawn_egg') for egg in eggs}==egg_keys
    files=[]
    for egg in eggs:
        key=egg.removeprefix(ns+':')
        mob=key.removesuffix('_spawn_egg')
        assert key==mob+'_spawn_egg'
        obj=json.loads(z.read(f'data/{ns}/horizon/item/{key}.json'))
        assert obj['template']==variants[mob]['template']+'_spawn_egg'
        assert obj['max_stack_size']==16 and key not in recipes
        files.append(z.read(f'assets/{ns}/textures/item/{key}.png'))
    assert 20<len(set(files))<33
    from PIL import Image
    from io import BytesIO
    alpha=lambda k: Image.open(BytesIO(z.read(f'assets/{ns}/textures/entity/{k}.png'))).convert('RGBA').getchannel('A')
    assert alpha('revenant').crop((16,48,48,64)).getbbox(), 'Revenant needs modern left-limb UV pixels'
    assert alpha('fire_elemental').getbbox(), 'Fire elemental cannot be invisible'
    assert variants['fire_elemental']['model']==f'{ns}:r196_fire_elemental#main'
    assert polycount(rows[f'{ns}:r196_fire_elemental#main'])==12
    from io import BytesIO
    base=Image.open(p/'assets-r196/items/spawn_egg.png').convert('RGBA')
    overlay=Image.open(p/'assets-r196/items/spawn_egg_overlay.png').convert('RGBA')
    egg_img=Image.open(BytesIO(files[eggs.index(ns+':ghoul_spawn_egg')])).convert('RGBA')
    assert egg_img.size==base.size==overlay.size
    sample=next((x,y) for x in range(base.width) for y in range(base.height)
                if base.getpixel((x,y))[3]==255 and overlay.getpixel((x,y))[3]==0)
    source=base.getpixel(sample)
    c=tuple((6127744>>shift)&255 for shift in (16,8,0))
    assert egg_img.getpixel(sample)==tuple(a*b//255 for a,b in zip(source,c))+(255,)
    assert not any(k.startswith('data/minecraft/horizon/entity_type/') for k in z.namelist())
    lt=f'data/{ns}/loot_table/entities/'
    tables={k[len(lt):-5]:json.loads(z.read(k)) for k in z.namelist() if k.startswith(lt)}
    assert set(tables)==set(variants)
    assert all(v['type']=='minecraft:entity' and v['random_sequence']==f'{ns}:entities/{k}' for k,v in tables.items())
    assert not any(k.startswith('data/minecraft/loot_table/entities/') for k in z.namelist())
    assert not tables['ghoul']['pools'] and not tables['shadow']['pools']
    arrow_names={f'{ns}:ancient_metal_arrow',f'{ns}:rusted_iron_arrow'}
    tag=json.loads(z.read('data/minecraft/tags/item/arrows.json'))
    assert tag['replace'] is False and set(tag['values'])==arrow_names
    for key in ('ancient_metal_arrow','rusted_iron_arrow'):
        assert json.loads(z.read(f'data/{ns}/horizon/item/{key}.json'))['template']=='minecraft:arrow'
        assert z.read(f'assets/{ns}/textures/item/{key}.png')==(p/f'assets-r196/items/arrows/{key}.png').read_bytes()
    for k in ('longdead','longdead_guardian','bone_lord','ancient_bone_lord'):
        ids={e.get('name') for pool in tables[k]['pools'] for e in pool['entries'] if e['type']=='minecraft:item'}
        assert ids=={'minecraft:bone',f'{ns}:'+('ancient_metal_arrow' if k.startswith('longdead') else 'rusted_iron_arrow')}
    for k in ('wight','revenant'):
        ids={e.get('name') for pool in tables[k]['pools'] for e in pool['entries'] if e['type']=='minecraft:item'}
        assert ids=={'minecraft:rotten_flesh','minecraft:iron_nugget','minecraft:gold_nugget',f'{ns}:silver_nugget',f'{ns}:copper_nugget'}

    # The three carriers that use their vanilla species renderer carry no texture
    # override and must not ship an unused sprite; the witch keeps its v2.0.30 skin.
    vanilla_skin={'compressed_skeleton','spider_chain'}
    for k,v in variants.items():
        assert v['template'].startswith('minecraft:')
        if k in vanilla_skin:
            assert 'texture' not in v and f'assets/{ns}/textures/entity/{k}.png' not in z.namelist(),k
        else:
            assert v['texture']==f'{ns}:entity/{k}'
            assert z.read(f'assets/{ns}/textures/entity/{k}.png').startswith(b'\x89PNG')
    assert z.read(f'assets/{ns}/textures/entity/wandering_witch.png')==(p/'assets-r196/entity/wandering_witch.png').read_bytes()
    assert variants['zombie_lord']['fire_immune'] and variants['zombie_pigman_lord']['fire_immune']
    assert variants['wandering_witch']['template']=='minecraft:witch'
    assert variants['zombie_lord']['template']=='minecraft:zombie' and variants['zombie_pigman_lord']['template']=='minecraft:zombie'
    assert {e['name'] for e in tables['zombie_lord']['pools'][0]['entries']}=={'minecraft:diamond'}
    assert {e['name'] for e in tables['zombie_pigman_lord']['pools'][0]['entries']}=={'minecraft:diamond'}
    assert {e['name'] for pool in tables['wandering_witch']['pools'] for e in pool['entries']}=={'mite:adamantium_nugget','minecraft:nether_wart'}
    spawn_files=[json.loads(z.read(f'data/{ns}/neoforge/biome_modifier/{k}.json'))
                 for k in ('overworld_mite_variants','forest_mite_variants','cold_mite_variants','nether_mite_variants','end_mite_forms','cave_mite_variants','stalker_mite_variants')]
    assert all(x['type']=='neoforge:add_spawns' for x in spawn_files)
    u=json.loads(z.read(f'data/{ns}/worldgen/biome/underworld_caverns.json'))
    assert len(u['features'])==11 and u['attributes']['minecraft:gameplay/natural_mob_spawns']['spawns_by_category']['monster'][0]['type']=='minecraft:zombie'
    underground=u['attributes']['minecraft:gameplay/natural_mob_spawns']['spawns_by_category']['monster']
    all_spawned={x['type'] for v in spawn_files for x in v['spawners']}|{x['type'] for x in underground}
    # Wandering witch and compressed skeleton are added per spawn attempt by potential_spawns.
    dynamic={'wandering_witch','compressed_skeleton'}
    assert {f'{ns}:{k}' for k in variants if k!=BOSS[0] and k not in dynamic}<=all_spawned
    assert {f'{ns}:{k}' for k in dynamic}&all_spawned==set()
    assert {x['type'] for x in underground} >= {'minecraft:zombie','minecraft:skeleton'}
    # A MenuPart hook alone cannot open a menu; check the packaged protocol types too.
    for table in ('emerald_enchanting_table','diamond_enchanting_table'):
        menu=json.loads(z.read(f'data/{ns}/horizon/menu/{table}.json'))
        assert menu=={'slots':1,'data_slots':4}, (table,menu)
    enc_tag=json.loads(z.read('data/minecraft/tags/enchantment/in_enchanting_table.json'))
    assert enc_tag['replace'] is False and len(enc_tag['values'])==17
    for k in ['stun','vampiric','speed','regeneration']:
        enchant=json.loads(z.read(f'data/{ns}/enchantment/{k}.json'))
        assert enchant['max_level']==5 and enchant['primary_items']==enchant['supported_items']
        assert f'{ns}:{k}' in enc_tag['values']
    filters=json.loads(z.read(f'data/{ns}/recipe_filter/mite_gear_gate.json'))['filters']
    assert 'flint_pickaxe' not in recipes and 'copper_pickaxe' not in recipes
    assert {'output':'minecraft:wooden_shovel','remove':True} not in filters
    assert recipes['copper_from_nuggets']['ingredients']==[ns+':copper_nugget']*9
    assert ns+':workbench_copper' in available
    assert json.loads(z.read(f'data/{ns}/horizon/item/flint_pickaxe.json'))['template']=='minecraft:stick'
    for k in ['wooden_pickaxe','stone_pickaxe','diamond_pickaxe','iron_pickaxe','iron_chestplate','diamond_boots','netherite_helmet']:
        assert {'output':'minecraft:'+k,'remove':True} in filters
    for k in ['copper_chestplate','iron_chestplate']:
        assert recipes[k]['result']['id']==ns+':'+k
    for k,h in [('timed_workbench',16),('diamond_enchanting_table',12),('emerald_enchanting_table',12)]:
        model=json.loads(z.read(f'assets/{ns}/models/block/{k}.json'))
        cuboid,=model['elements']
        assert cuboid['to']==[16,h,16] and len(cuboid['faces'])==6
        for d in ('north','south','east','west'):
            key=cuboid['faces'][d]['texture'][1:]
            assert key in model['textures']
        if k=='timed_workbench':
            assert all(v.startswith(ns+':') for v in model['textures'].values())
            from PIL import Image
            from io import BytesIO
            for face in ('front','side','top'):
                pic=Image.open(BytesIO(z.read(f'assets/{ns}/textures/block/timed_workbench_{face}.png'))).convert('RGB')
                assert pic.size==(16,16)
    import hashlib
    tables=['timed_workbench',*('workbench_'+k for k in ('flint','copper','silver','gold','iron','ancient_metal','mithril','adamantium'))]
    for face in ('top','side'):
        assert len({hashlib.sha256(z.read(f'assets/{ns}/textures/block/{k}_{face}.png')).digest() for k in tables})==9
    for k in ('vampire_bat','giant_vampire_bat','nightwing'):
        assert variants[k]['model']==f'{ns}:r196_bat#main'
        assert polycount(rows[variants[k]['model']])==54
        assert len(variants[k]['animation']['parts'])==5
    assert {'id':'minecraft:enchanting_table','output':'minecraft:enchanting_table',
           'replace_output':{'from':'minecraft:enchanting_table','to':ns+':diamond_enchanting_table'}} in filters
    chain=[
        ('workbench_flint','workbench_flint','minecraft:flint','#minecraft:logs'),
        ('workbench_copper','workbench_copper','minecraft:copper_ingot',ns+':workbench_flint'),
        ('workbench_silver','workbench_silver',ns+':silver_ingot',ns+':workbench_copper'),
        ('workbench_gold','workbench_gold','minecraft:gold_ingot',ns+':workbench_silver'),
        ('workbench_iron','workbench_iron','minecraft:iron_ingot',ns+':workbench_gold'),
        ('workbench_ancient_metal','workbench_ancient_metal',ns+':ancient_metal_ingot',ns+':workbench_iron'),
        ('workbench_mithril','workbench_mithril',ns+':mithril_ingot',ns+':workbench_ancient_metal'),
        ('workbench_adamantium','workbench_adamantium',ns+':adamantium_ingot',ns+':workbench_mithril'),
        ('vibranium_workbench','timed_workbench',ns+':vibranium',ns+':workbench_adamantium'),
    ]
    for recipe_name,result,core,base in chain:
        r=recipes[recipe_name]
        assert r['result']['id']==ns+':'+result,recipe_name
        assert r['pattern']==['AB','CD'],recipe_name
        assert r['key']=={'A':'minecraft:string','B':'minecraft:stick','C':core,'D':base},(recipe_name,r['key'])
    assert 'timed_workbench' not in recipes
    assert json.loads(z.read(f'data/{ns}/horizon/menu/timed_workbench.json'))=={'slots':10,'data_slots':1}
    for k in ('flint','copper','silver','gold','iron','ancient_metal','mithril','adamantium'):
        assert json.loads(z.read(f'data/{ns}/horizon/menu/workbench_{k}.json'))['slots']==10
    for k in ('clay','hardened_clay','sandstone','cobblestone','obsidian'):
        assert json.loads(z.read(f'data/{ns}/horizon/menu/furnace_{k}.json'))['slots']==3
        for to,src in [('front_off','front_off'),('side','side'),('top','top')]:
            assert z.read(f'assets/{ns}/textures/block/furnace_{k}_{to}.png')==(p/f'assets-r196/blocks/furnace/{k}/{src}.png').read_bytes()
    assert recipes["emerald_enchanting_table"]["key"]["M"]=="minecraft:emerald"
    assert recipes['legacy_enchanting_table']['result']['id']==ns+':diamond_enchanting_table'
    for k,n in [("looting",5),("fortune",5),("protection",5),("thorns",5),("fire_protection",5),("feather_falling",5),("sharpness",7)]:
        assert json.loads(z.read(f"data/{ns}/enchantment/vibranium_{k}.json"))["max_level"]==n
    copper_off=json.loads(z.read(f'data/{ns}/neoforge/biome_modifier/remove_stock_copper.json'))
    assert copper_off['features']==['minecraft:ore_copper','minecraft:ore_copper_large']
    for k,count in [('small',8),('large',4)]:
        copper=json.loads(z.read(f'data/{ns}/worldgen/placed_feature/reduced_copper_{k}.json'))
        assert copper['placement'][0]['count']==count and copper['feature']==f'minecraft:ore_copper_{k}'
    known={'block/block_vibranium':'blocks/block_vibranium','item/vibranium':'items/ingots/vibranium','item/vibranium_bow':'items/bows/vibranium/standby','item/vibranium_sword':'items/vibranium_sword','entity/equipment/humanoid/vibranium':'models/armor/vibranium_layer_1','entity/equipment/humanoid_leggings/vibranium':'models/armor/vibranium_layer_2'}
    for to,src in known.items():assert z.read(f'assets/{ns}/textures/{to}.png')==(assets/f'textures/{src}.png').read_bytes()
    equip=json.loads(z.read(f'assets/{ns}/equipment/vibranium.json'))
    assert set(equip['layers'])=={'humanoid','humanoid_leggings'}
    for slot,k in [('head','helmet'),('chest','chestplate'),('legs','leggings'),('feet','boots')]:
        obj=json.loads(z.read(f'data/{ns}/horizon/item/vibranium_{k}.json'))
        assert obj['components']['minecraft:equippable']['slot']==slot
        assert obj['components']['minecraft:equippable']['asset_id']==f'{ns}:vibranium'
print('PASS: standalone package / tier recipes / source texture samples / 4 armor slots / progression reachability')

