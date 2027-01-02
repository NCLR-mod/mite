from pathlib import Path
import json, re, shutil
p=Path(__file__).resolve().parents[1]
pin='971a991bc88955318a3d692c16b6a03433e43f5a'
up=p/'upstream'/f'MITE-ITE-{pin}'/'src'
assets=up/'assets/minecraft'
java=up/'net/xiaoyu233/mitemod/miteite/item/Items.java'
ns='mite'
def put(path,value):
    f=p/'pack'/(path+'.json')
    f.parent.mkdir(parents=True,exist_ok=True)
    f.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n')
def copy_texture(old,new,animation=True):
    src=assets/'textures'/(old+'.png')
    assert src.read_bytes().startswith(b'\x89PNG\r\n\x1a\n')
    f=p/'pack'/f'assets/{ns}/textures'/(new+'.png')
    f.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(src,f)
    meta=Path(str(src)+'.mcmeta')
    if animation and meta.is_file():
        # The targeted model builder may use only the first frame in some views.
        shutil.copyfile(meta,Path(str(f)+'.mcmeta'))
def ident(k):return f'{ns}:{k}'
def asset(k):return f'assets/{ns}/{k}'
def data(k):return f'data/{ns}/{k}'
def item(k,template,src=None,model='generated',stack=None,components=None):
    value={'template':'minecraft:'+template}
    if stack is not None:value['max_stack_size']=stack
    if components:value['components']=components
    put(data('horizon/item/'+k),value)
    put(asset('models/item/'+k),{'parent':'minecraft:item/'+model,'textures':{'layer0':ident('item/'+k)}})
    put(asset('items/'+k),{'model':{'type':'minecraft:model','model':ident('item/'+k)}})
    copy_texture('items/'+(src or k),'item/'+k)

for k,template,t,stack in [
    ('obsidian_stick','stick','obsidian_stick',None),
    ('vibranium','iron_ingot','ingots/vibranium',None),
    ('vibranium_nugget','iron_nugget','ingots/vibranium_nugget',None),
    ('diamond_chunk','amethyst_shard','diamond_chunk',None),
    ('blaze_coal','coal','blaze_coal',16),
]: item(k,template,t,stack=stack)
tools=['sword','shovel','pickaxe','axe','dagger','war_hammer','battle_axe']
# B0.3.13 Materials/ItemToolTrans + R196 ItemWarHammer/ItemBattleAxe:
# metal +9 attack, 512 durability multiplier, speed 3.5 * 4 * .75.
def heavy_weapon(kind):
    hammer=kind=='war_hammer'
    speed=10.5
    rules=([{'blocks':['minecraft:pumpkin','minecraft:carved_pumpkin','minecraft:jack_o_lantern','minecraft:cake'],'speed':speed,'correct_for_drops':True},
            {'blocks':'#minecraft:mineable/pickaxe','speed':speed,'correct_for_drops':True}] if hammer else
           [{'blocks':['minecraft:sandstone','minecraft:cut_sandstone','minecraft:chiseled_sandstone','minecraft:smooth_sandstone'],'speed':5.25,'correct_for_drops':True},
            {'blocks':'#minecraft:mineable/axe','speed':speed,'correct_for_drops':True}])
    attrs=[('attack_damage',11 if hammer else 13),('attack_speed',-2.8 if hammer else -3.0),
           ('entity_interaction_range',.75)]
    return {'minecraft:max_damage':4*(5 if hammer else 4)*512*100,
            'minecraft:enchantable':{'value':120},
            'minecraft:tool':{'rules':rules,'default_mining_speed':1,'damage_per_block':1},
            'minecraft:attribute_modifiers':[{'type':'minecraft:'+a,'id':ident(kind+'_'+a),
                'amount':v,'operation':'add_value','slot':'mainhand'} for a,v in attrs]}
for k in tools:
    category={'dagger':'sword','war_hammer':'pickaxe','battle_axe':'axe'}.get(k,k)
    item('vibranium_'+k,'netherite_'+category,model='handheld',stack=1,
         components=heavy_weapon(k) if k in ('war_hammer','battle_axe') else None)
armor={'helmet':'head','chestplate':'chest','leggings':'legs','boots':'feet'}
for gear,slot in armor.items():
    item('vibranium_'+gear,'netherite_'+gear,stack=1,components={'minecraft:equippable':{
        'slot':slot,'asset_id':ident('vibranium'),'equip_sound':'minecraft:item.armor.equip_diamond',
    }})
layers={}
for group,ix in (('humanoid',1),('humanoid_leggings',2)):
    copy_texture(f'models/armor/vibranium_layer_{ix}',f'entity/equipment/{group}/vibranium')
    layers[group]=[{'texture':ident('vibranium')}]
put(asset('equipment/vibranium'),{'layers':layers})
item('vibranium_bow','bow','bows/vibranium/standby',stack=1)
# Idle and three flint-arrow draw frames. Other ammo types are not wired here.
for i in range(3):
    k=f'vibranium_bow_pulling_{i}'
    copy_texture(f'items/bows/vibranium/flint_arrow_{i}',f'item/{k}')
    put(asset(f'models/item/{k}'),{'parent':'minecraft:item/bow_pulling_'+str(i),'textures':{'layer0':ident('item/'+k)}})
def ref(k):return {'type':'minecraft:model','model':ident('item/'+k)}
put(asset('items/vibranium_bow'),{'model':{
    'type':'minecraft:condition','property':'minecraft:using_item','on_false':ref('vibranium_bow'),
    'on_true':{'type':'minecraft:range_dispatch','property':'minecraft:use_duration','scale':0.05,
        'fallback':ref('vibranium_bow_pulling_0'),'entries':[
            {'threshold':0.65,'model':ref('vibranium_bow_pulling_1')},
            {'threshold':0.9,'model':ref('vibranium_bow_pulling_2')}]}}})

block='block_vibranium'
put(data('horizon/block/'+block),{'template':'minecraft:iron_block','item':True})
put(asset('models/block/'+block),{'parent':'minecraft:block/cube_all','textures':{'all':ident('block/'+block)}})
put(asset('blockstates/'+block),{'variants':{'':{'model':ident('block/'+block)}}})
put(asset('items/'+block),{'model':{'type':'minecraft:model','model':ident('block/'+block)}})
copy_texture('blocks/'+block,'block/'+block)
keys=['obsidian_stick','vibranium','vibranium_nugget','blaze_coal','diamond_chunk','vibranium_bow',
      *('vibranium_'+k for k in [*tools,*armor])]
for orig,modern in [('zh_CN','zh_cn'),('en_US','en_us')]:
    lang=dict(l.split('=',1) for l in (assets/'lang'/f'{orig}.lang').read_text(encoding='utf-8-sig').splitlines() if '=' in l)
    put(asset('lang/'+modern),{**{f'item.{ns}.{k}':lang[f'item.{k}.name'] for k in keys},
                                f'block.{ns}.{block}':lang[f'tile.{block}.name']})
def recipe(key,result,*,count=1,pat=None,ingredients=None,mapping=None):
    r={'result':{'id':result if ':' in result else ident(result),'count':count}}
    if pat:r.update(type='minecraft:crafting_shaped',pattern=pat,key=mapping)
    else:r.update(type='minecraft:crafting_shapeless',ingredients=ingredients)
    put(data('recipe/'+key),r)
java_text=java.read_text()
# Port shaped recipe layouts directly from the exact source tag. Skip original
# recipes using other items not yet restored and special workstation restrictions.
selected={'OBSIDIAN_STICK':('obsidian_stick',{'Block.au':'minecraft:obsidian'}),
          'BLAZE_COAL':('blaze_coal',{'Item.by':'minecraft:blaze_powder','Item.o':'minecraft:coal'})}
vars={k:ident(v) for k,v in [('VIBRANIUM_INGOT','vibranium'),('VIBRANIUM_NUGGET','vibranium_nugget'),('OBSIDIAN_STICK','obsidian_stick')]}
for k in [*tools,*armor,'bow']:
    selected['VIBRANIUM_'+k.upper()]=('vibranium_'+k,{'Item.M':'minecraft:string'})
blocks=re.findall(r'registerShapedRecipe\(new ItemStack\((?:Items\.)?(\w+)\),(true|false),\s*(.*?)\s*\);',java_text,re.S)
seen=set()
for name,flag,raw in blocks:
    if name not in selected:continue
    assert name not in seen and flag=='true',name
    seen.add(name)
    key, vanilla=selected[name]
    pattern=re.findall(r'"([A-Z# ]+)"',raw)
    mapping={}
    for ch,token in re.findall(r"'([A-Z#])'\s*,\s*([\w.]+)",raw):
        if token in vanilla:mapping[ch]=vanilla[token]
        else: mapping[ch]=vars[token.removeprefix('Items.')]
    assert pattern and set(''.join(pattern).replace(' ',''))==set(mapping), (name,pattern,mapping)
    recipe(key,key,pat=pattern,mapping=mapping)
assert seen==selected.keys(),selected.keys()-seen
recipe('vibranium_nugget_from_ingot','vibranium_nugget',count=9,ingredients=[ident('vibranium')])
recipe('vibranium_ingot_from_nuggets','vibranium',ingredients=[ident('vibranium_nugget')]*9)
recipe('vibranium_block_from_ingots',block,ingredients=[ident('vibranium')]*9)
recipe('vibranium_ingots_from_block','vibranium',count=9,ingredients=[ident(block)])

# Same-facing furnace model with the verified original casing; lit texture is
# included for a later engine-integrated state change (not toggled by swapping
# block IDs, which could delete the contents).
furnace='furnace_vibranium'
put(data('horizon/block/'+furnace),{'template':'minecraft:furnace','properties':{'hardness':8.0,'explosion_resistance':0.875},'item':True})
for visible,layer in [('top','top'),('front','front_off'),('front_on','front_on'),('side','side')]:
    copy_texture('blocks/furnace/vibranium/'+layer,'block/'+furnace+'_'+visible)
for suffix,front in [('', 'front'),('_lit','front_on')]:
    put(asset('models/block/'+furnace+suffix),{'parent':'minecraft:block/orientable',
        'textures':{k:ident('block/'+furnace+'_'+(front if k=='front' else k)) for k in ('top','front','side')}})
put(asset('blockstates/'+furnace),{'variants':{
    f'facing={facing},lit={lit}':{'model':ident('block/'+furnace+('_lit' if lit=='true' else '')),**({'y':y} if y else {})}
    for facing,y in [('north',0),('east',90),('south',180),('west',270)] for lit in ('false','true')}})
put(asset('items/'+furnace),{'model':{'type':'minecraft:model','model':ident('block/'+furnace)}})
for lang,title in [('zh_cn','振金熔炉'),('en_us','Vibranium Furnace')]:
    key=asset('lang/'+lang)
    put(key,{**json.loads((p/'pack'/(key+'.json')).read_text()),f'block.{ns}.{furnace}':title})

# Simplified progression uses the stock engine for recipe grids, food and worldgen.
def vanilla_item(k,template,display):
    put(data('horizon/item/'+k),{'template':'minecraft:'+template})
    put(asset('items/'+k),{'model':{'type':'minecraft:model','model':'minecraft:item/'+display}})
for args in [
    ('flint_hatchet','stone_axe','stone_axe'),
    ('flint_pickaxe','stone_pickaxe','stone_pickaxe'),
    ('mithril_ingot','iron_ingot','iron_ingot'),
    ('mithril_nugget','iron_nugget','iron_nugget'),
    ('adamantium_ingot','netherite_ingot','netherite_ingot'),
]:vanilla_item(*args)

nf='furnace_netherrack'
put(data('horizon/block/'+nf),{'template':'minecraft:furnace','properties':{'hardness':8.0,'explosion_resistance':0.875},'item':True})
for suffix,front in [('', 'block/furnace_front'),('_lit','block/furnace_front_on')]:
    put(asset('models/block/'+nf+suffix),{'parent':'minecraft:block/orientable','textures':{
        'top':'minecraft:block/netherrack','front':'minecraft:'+front,'side':'minecraft:block/netherrack'}})
put(asset('blockstates/'+nf),{'variants':{
    f'facing={facing},lit={lit}':{'model':ident('block/'+nf+('_lit' if lit=='true' else '')),**({'y':y} if y else {})}
    for facing,y in [('north',0),('east',90),('south',180),('west',270)] for lit in ('false','true')}})
put(asset('items/'+nf),{'model':{'type':'minecraft:model','model':ident('block/'+nf)}})
for name in (nf,furnace,block):
    put(data('loot_table/blocks/'+name),{'type':'minecraft:block','pools':[{'rolls':1,'entries':[
        {'type':'minecraft:item','name':ident(name)}],'conditions':[{'condition':'minecraft:survives_explosion'}]}]})
put(data('recipe_filter/replace_wooden_tools'),{'filters':[{'output':'minecraft:'+item,'remove':True} for item in ('wooden_axe','wooden_pickaxe')]})

recipe('flint_hatchet','flint_hatchet',pat=['SF','S '],mapping={'S':'minecraft:stick','F':'minecraft:flint'})
recipe('flint_pickaxe','flint_pickaxe',pat=['FFF',' S ',' S '],mapping={'S':'minecraft:stick','F':'minecraft:flint'})
recipe('mithril_ingot','mithril_ingot',ingredients=['minecraft:iron_ingot','minecraft:lapis_lazuli','minecraft:amethyst_shard'])
recipe('mithril_nuggets','mithril_nugget',count=9,ingredients=[ident('mithril_ingot')])
recipe('mithril_ingot_from_nuggets','mithril_ingot',ingredients=[ident('mithril_nugget')]*9)
recipe('adamantium_ingot','adamantium_ingot',ingredients=['minecraft:netherite_scrap','minecraft:diamond',ident('mithril_ingot')])
recipe('vibranium_ingot_from_alloy','vibranium',pat=['NIN','IDI','NIN'],
       mapping={'N':ident('mithril_nugget'),'I':ident('adamantium_ingot'),'D':'minecraft:diamond'})
recipe(nf,nf,pat=['NNN','NFN','NNN'],mapping={'F':'minecraft:furnace','N':'minecraft:netherrack'})
recipe(furnace,furnace,pat=['VOV','DND','VOV'],mapping={'V':ident('vibranium'),'O':'minecraft:obsidian','D':'minecraft:diamond','N':ident(nf)})
put(data('recipe/diamond_from_chunks'),{'type':'minecraft:crafting_shapeless','ingredients':[ident('diamond_chunk')]*4,
           'result':{'id':'minecraft:diamond','count':1}})

for lang,labels in [
    ('zh_cn',['燧石手斧','燧石镐','秘银锭','秘银粒','艾德曼锭','下界岩熔炉']),
    ('en_us',['Flint Hatchet','Flint Pickaxe','Mithril Ingot','Mithril Nugget','Adamantium Ingot','Netherrack Furnace']),
]:
    path=asset('lang/'+lang)
    current=json.loads((p/'pack'/(path+'.json')).read_text())
    for key,label in zip(['item.flint_hatchet','item.flint_pickaxe','item.mithril_ingot','item.mithril_nugget','item.adamantium_ingot','block.furnace_netherrack'],labels):
        kind,k=key.split('.');current[f'{kind}.{ns}.{k}']=label
    put(path,current)

# This opt-in workstation reuses NCLR's live crafting matcher and has a separate
# results slot. Stock tables stay available so importing won't break a world.
bench='timed_workbench'
put(data('horizon/block/'+bench),{'template':'minecraft:crafting_table','properties':{'hardness':2.5},'item':True})
def explicit_table(key,top,side,bottom,front=None,height=16):
    # An explicit textured cuboid; do not depend on an inherited Java model's
    # texture variable names. Full UVs for the workbench, 12px for enchanting.
    tex={'top':top,'side':side,'front':front or side,'bottom':bottom,'particle':side}
    faces={d:{'texture':'#'+k,'uv':[0,16-height,16,16] if d in ('north','south','east','west') else [0,0,16,16],
              **({'cullface':d} if height==16 or d=='down' else {})}
           for d,k in [('up','top'),('down','bottom'),('north','front'),('south','front'),('east','side'),('west','side')]}
    stem=ident('block/'+key)
    put(asset('models/block/'+key),{'textures':tex,
         'elements':[{'from':[0,0,0],'to':[16,height,16],'faces':faces}],
         'display':{'gui':{'rotation':[30,225,0],'scale':[.625,.625,.625]},
             'ground':{'translation':[0,3,0],'scale':[.25,.25,.25]},
             'fixed':{'scale':[.5,.5,.5]},
             'firstperson_righthand':{'rotation':[0,45,0],'scale':[.4,.4,.4]},
             'thirdperson_righthand':{'rotation':[75,45,0],'translation':[0,2.5,0],'scale':[.375,.375,.375]}}})
    return stem

for face in ('front','side'):
    copy_texture('blocks/crafting_table/vibranium/'+face,'block/timed_workbench_'+face)
# The upstream vibranium workstation ships only front/side art. Its own
# vibranium block surface fills the remaining faces instead of oak.
copy_texture('blocks/block_vibranium','block/timed_workbench_top')
explicit_table(bench,ident('block/timed_workbench_top'),ident('block/timed_workbench_side'),
               ident('block/timed_workbench_top'),ident('block/timed_workbench_front'))
put(asset('blockstates/'+bench),{'variants':{'':{'model':ident('block/'+bench)}}})
put(asset('items/'+bench),{'model':{'type':'minecraft:model','model':ident('block/'+bench)}})
put(data('loot_table/blocks/'+bench),{'type':'minecraft:block','pools':[{'rolls':1,'entries':[
    {'type':'minecraft:item','name':ident(bench)}],'conditions':[{'condition':'minecraft:survives_explosion'}]}]})
recipe(bench,bench,pat=['S','L'],mapping={'S':'minecraft:flint','L':'#minecraft:logs'})
for lang,title in [('zh_cn','贝爷工作台'),('en_us','MITE Workbench')]:
    k=asset('lang/'+lang)
    put(k,{**json.loads((p/'pack'/(k+'.json')).read_text()),f'block.{ns}.{bench}':title})

# A new original 16px icon; only follow the board shape from Avernite's chart.
import struct, zlib
chip='flint_chip'
put(data('horizon/item/'+chip),{'template':'minecraft:flint'})
put(asset('models/item/'+chip),{'parent':'minecraft:item/generated','textures':{'layer0':ident('item/'+chip)}})
put(asset('items/'+chip),{'model':{'type':'minecraft:model','model':ident('item/'+chip)}})
pixels=[
    '................','................','................','................',
    '.........##.....','.......##oo#....','......#oooo#....','.....#o**oo#....',
    '....#o*o-oo#....','...#oo-o-o#.....','...#o-oob#......','....##bb#.......',
    '......##........','................','................','................']
rgba={'.':(0,0,0,0),'#':(36,36,44,255),'o':(97,106,117,255),'*':(158,168,178,255),'-':(72,81,93,255),'b':(55,61,70,255)}
def png_chunk(typ,v):return struct.pack('>I',len(v))+typ+v+struct.pack('>I',zlib.crc32(typ+v))
raw=b''.join(b'\x00'+bytes(c for k in row for c in rgba[k]) for row in pixels)
dest=p/'pack'/asset('textures/item/flint_chip.png')
dest.parent.mkdir(parents=True,exist_ok=True)
dest.write_bytes(b'\x89PNG\r\n\x1a\n'+png_chunk(b'IHDR',struct.pack('>IIBBBBB',16,16,8,6,0,0,0))+png_chunk(b'IDAT',zlib.compress(raw))+png_chunk(b'IEND',b''))
recipe('flint_from_chips','minecraft:flint',ingredients=[ident(chip),ident(chip)])
for lang,title in [('zh_cn','燧石碎片'),('en_us','Flint Chip')]:
    k=asset('lang/'+lang)
    put(k,{**json.loads((p/'pack'/(k+'.json')).read_text()),f'item.{ns}.{chip}':title})

# Phase two: isolate adamantium generation with an owned biome.
# Reuse the native noise generator; our own graph makes the caves.
put(data('worldgen/biome/underworld_caverns'),{
    'has_precipitation':False,'temperature':0.8,'downfall':0.0,
    'effects':{'water_color':0x375288},
    'attributes':{'minecraft:visual/fog_color':'#242436',
                  'minecraft:gameplay/natural_mob_spawns':{'spawns_by_category':{
                    'monster':[{'type':'minecraft:zombie','weight':100,'count':{'type':'minecraft:uniform','min_inclusive':2,'max_inclusive':4}}]},'spawn_costs':{}}},
    'carvers':[],
    'features':[[] for _ in range(11)],
})
for k,template,display in [
    ('raw_mithril','raw_iron','raw_iron'),
    ('raw_adamantium','raw_gold','raw_gold'),
    ('mithril_pickaxe','diamond_pickaxe','diamond_pickaxe'),
    ('adamantium_pickaxe','netherite_pickaxe','netherite_pickaxe'),
]:vanilla_item(k,template,display)
for material in ['mithril','adamantium']:
    ore=f'{material}_ore'
    put(data('horizon/block/'+ore),{'template':'minecraft:iron_ore','properties':{
        'hardness':3.5 if material=='mithril' else 4.0,'explosion_resistance':3.0},'item':True})
    put(asset('models/block/'+ore),{'parent':'minecraft:block/cube_all','textures':{'all':ident('block/'+ore)}})
    put(asset('blockstates/'+ore),{'variants':{'':{'model':ident('block/'+ore)}}})
    put(asset('items/'+ore),{'model':{'type':'minecraft:model','model':ident('block/'+ore)}})
    put(data('loot_table/blocks/'+ore),{'type':'minecraft:block','pools':[{'rolls':1,'entries':[
        {'type':'minecraft:item','name':ident(ore)}],'conditions':[{'condition':'minecraft:survives_explosion'}]}]})
    pal=([(18,105,105),(33,159,154),(102,219,203)] if material=='mithril' else
        [(104,28,64),(161,42,92),(240,111,142)])
    centers=[(3,3),(11,4),(7,8),(13,11),(3,12)]
    def rgb(x,y):
        rng=(x*577+y*251+x*y*123+int(material=='mithril')*123)&31
        if any((x-a)**2+2*(y-b)**2<=5 for a,b in centers):return pal[rng%3]
        t=(62 if material=='adamantium' else 108)+rng
        return (t,t+1,t+4)
    raw=b''.join(b'\x00'+bytes(c for x in range(16) for c in rgb(x,y)) for y in range(16))
    dest=p/'pack'/asset('textures/block/'+ore+'.png')
    dest.parent.mkdir(parents=True,exist_ok=True)
    dest.write_bytes(b'\x89PNG\r\n\x1a\n'+png_chunk(b'IHDR',struct.pack('>IIBBBBB',16,16,8,2,0,0,0))+png_chunk(b'IDAT',zlib.compress(raw))+png_chunk(b'IEND',b''))
    target={'predicate_type':'minecraft:tag_match',
            'tag':'minecraft:stone_ore_replaceables' if material=='mithril' else 'minecraft:deepslate_ore_replaceables'}
    put(data('worldgen/feature/'+ore),{'type':'minecraft:ore','size':3,
        'discard_chance_on_air_exposure':0.5,'targets':[{'target':target,'state':ident(ore)}]})
    # Also find mithril in deepslate in modern worlds.
    if material=='mithril':
        f=data('worldgen/feature/'+ore)
        d=json.loads((p/'pack'/(f+'.json')).read_text())
        d['targets'].append({'target':{'predicate_type':'minecraft:tag_match','tag':'minecraft:deepslate_ore_replaceables'},'state':ident(ore)})
        put(f,d)
    lo,hi,count=(0,31,10) if material=='mithril' else (-58,-43,5)
    put(data('worldgen/placed_feature/'+ore),{'feature':ident(ore),'placement':[
        {'type':'minecraft:count','count':count},{'type':'minecraft:in_square'},
        {'type':'minecraft:height_range','height':{'type':'minecraft:uniform','min_inclusive':{'absolute':lo},'max_inclusive':{'absolute':hi}}},
        {'type':'minecraft:biome'}]})
    put(data('neoforge/biome_modifier/add_'+ore),{'type':'neoforge:add_features',
        'biomes':'#minecraft:is_overworld' if material=='mithril' else 'mite:underworld_caverns',
        'features':ident(ore),'step':'underground_ores'})
    if material=='mithril':
        put(data('neoforge/biome_modifier/add_mithril_underworld'),{'type':'neoforge:add_features',
            'biomes':'mite:underworld_caverns','features':ident(ore),'step':'underground_ores'})
    recipe(material+'_pickaxe',material+'_pickaxe',pat=['III',' S ',' S '],
        mapping={'I':ident(material+'_ingot'),'S':'minecraft:stick'})
for lang,labels in [
    ('zh_cn',['秘银矿石','艾德曼矿石','粗秘银','粗艾德曼','秘银镐','艾德曼镐']),
    ('en_us',['Mithril Ore','Adamantium Ore','Raw Mithril','Raw Adamantium','Mithril Pickaxe','Adamantium Pickaxe']),
]:
    path=asset('lang/'+lang)
    d=json.loads((p/'pack'/(path+'.json')).read_text())
    for label,k in zip(labels,['block.mithril_ore','block.adamantium_ore','item.raw_mithril','item.raw_adamantium','item.mithril_pickaxe','item.adamantium_pickaxe']):
        kind,k=k.split('.');d[f'{kind}.{ns}.{k}']=label
    put(path,d)

# Recover the metal-grain outputs from R196 gravel without a new item API.
for k,t,display in [
    ('copper_nugget','iron_nugget','gold_nugget'),('silver_nugget','iron_nugget','iron_nugget'),
    ('silver_ingot','iron_ingot','iron_ingot'),('adamantium_nugget','iron_nugget','iron_nugget'),
]:vanilla_item(k,t,display)
put(data('recipe/copper_from_nuggets'),{'type':'minecraft:crafting_shapeless',
    'ingredients':[ident('copper_nugget')]*9,'result':{'id':'minecraft:copper_ingot','count':1}})
for key in ('silver','adamantium'):
    recipe(key+'_from_nuggets',key+'_ingot',ingredients=[ident(key+'_nugget')]*9)
    recipe(key+'_nuggets',key+'_nugget',count=9,ingredients=[ident(key+'_ingot')])
for lang,labels in [('zh_cn',['铜粒','银粒','银锭','艾德曼粒']),('en_us',['Copper Nugget','Silver Nugget','Silver Ingot','Adamantium Nugget'])]:
    path=asset('lang/'+lang)
    d=json.loads((p/'pack'/(path+'.json')).read_text())
    d.update({f'item.{ns}.{k}':label for k,label in zip(('copper_nugget','silver_nugget','silver_ingot','adamantium_nugget'),labels)})
    put(path,d)

# Copper: preserve the stock ore configured features and the triangular height
# distribution, but replace the two placed entries with lower attempt counts.
put(data('neoforge/biome_modifier/remove_stock_copper'),{
    'type':'neoforge:remove_features','biomes':'#minecraft:is_overworld',
    'features':['minecraft:ore_copper','minecraft:ore_copper_large'],'steps':['underground_ores']})
for suffix,configured,count,biomes in [
    ('small','minecraft:ore_copper_small',8,'#minecraft:is_overworld'),
    ('large','minecraft:ore_copper_large',4,'minecraft:dripstone_caves'),
]:
    copper=f'reduced_copper_{suffix}'
    put(data('worldgen/placed_feature/'+copper),{'feature':configured,'placement':[
        {'type':'minecraft:count','count':count},{'type':'minecraft:in_square'},
        {'type':'minecraft:height_range','height':{'type':'minecraft:trapezoid','min_inclusive':{'absolute':-16},'max_inclusive':{'absolute':112}}},
        {'type':'minecraft:biome'}]})
    put(data('neoforge/biome_modifier/add_'+copper),{'type':'neoforge:add_features','biomes':biomes,
        'features':ident(copper),'step':'underground_ores'})

# Stage: catalog completeness for the pinned B0.3.13 registries, not an
# attempt to reimplement the R196 dependency or workstation rules.
catalog_lang={lang:dict(line.split('=',1) for line in (assets/'lang'/f'{source}.lang')
                    .read_text(encoding='utf-8-sig').splitlines() if '=' in line)
              for lang,source in [('zh_cn','zh_CN'),('en_us','en_US')]}
labels={}
def label(k,zh,en):
    labels[k]=(zh,en)
def block_label(k,source):
    label(k,*(catalog_lang[lang][source] for lang in ('zh_cn','en_us')))
def placeable(k,template,model,variants=None):
    put(data('horizon/block/'+k),{'template':'minecraft:'+template,'item':True})
    put(asset('blockstates/'+k),{'variants':variants or {'':{'model':model}}})
    put(asset('items/'+k),{'model':{'type':'minecraft:model','model':model}})
def self_drop(k):
    put(data('loot_table/blocks/'+k),{'type':'minecraft:block','pools':[{'rolls':1,
         'entries':[{'type':'minecraft:item','name':ident(k)}],
         'conditions':[{'condition':'minecraft:survives_explosion'}]}]})

for i,(k,template,suffix) in enumerate([
    ('anvil_vibranium','anvil','intact'),
    ('anvil_vibranium_chipped','chipped_anvil','slightlyDamaged'),
    ('anvil_vibranium_damaged','damaged_anvil','veryDamaged')]):
    bmodel=ident('block/'+k)
    copy_texture('blocks/anvil/vibranium/'+f'top_damaged_{i}','block/'+k+'_top')
    copy_texture('blocks/anvil/vibranium/base','block/anvil_vibranium_base')
    put(asset('models/block/'+k),{'parent':'minecraft:block/template_anvil','textures':{
        'body':ident('block/anvil_vibranium_base'),'particle':ident('block/anvil_vibranium_base'),
        'top':ident('block/'+k+'_top')}})
    placeable(k,template,bmodel,{f'facing={facing}':{'model':bmodel,'y':angle}
              for facing,angle in [('north',0),('east',90),('south',180),('west',270)]})
    self_drop(k)
    block_label(k,'tile.anvil_vibranium.'+suffix+'.name')

# Standalone catalog form for the separately registered legacy lit block.
# Existing functional furnace keeps its ID and existing rules unchanged.
lit='furnace_vibranium_burning'
placeable(lit,'furnace',ident('block/furnace_vibranium_lit'),{
    f'facing={facing},lit={state}':{'model':ident('block/furnace_vibranium_lit'),'y':angle}
    for facing,angle in [('north',0),('east',90),('south',180),('west',270)]
    for state in ('false','true')})
self_drop(lit)
label(lit,'振金熔炉（燃烧外观）','Vibranium Furnace (Lit Appearance)')
block_label('timed_workbench','tile.toolbench.vibranium.name')

# R196 ingredient for the exact B0.3.13 anvil recipe. Its visual is a
# clearly documented stand-in until the base R196 material catalog is ported.
adamblock='block_adamantium'
placeable(adamblock,'netherite_block','minecraft:block/netherite_block')
self_drop(adamblock)
label(adamblock,'艾德曼块','Adamantium Block')
recipe(adamblock,adamblock,ingredients=[ident('adamantium_ingot')]*9)
recipe('adamantium_ingots_from_block','adamantium_ingot',count=9,ingredients=[ident(adamblock)])
block_java=(java.parent.parent/'block/Blocks.java').read_text()
a_recipe=re.search(r'registerShapedRecipe\(new ItemStack\(anvilVibranium\),true,(.*?)\);',block_java,re.S).group(1)
a_pat=re.findall(r'"([A-Z ]+)"',a_recipe)
a_src={ch:token for ch,token in re.findall(r"'([A-Z])'\s*,\s*([\w.]+)",a_recipe)}
a_map={'Block.blockAdamantium':ident(adamblock),'blockVibranium':ident('block_vibranium'),
       'Items.VIBRANIUM_INGOT':ident('vibranium'),'Item.bU':'minecraft:nether_star'}
recipe('anvil_vibranium','anvil_vibranium',pat=a_pat,mapping={ch:a_map[token] for ch,token in a_src.items()})

# Assert coverage against registration code; assets with no registry entry
# (e.g. unused mattock textures and alternate bow frames) are not new items.
up_items={k for k in re.findall(r'\bregister\("([^"]+)"',java_text) if '/' not in k}
assert 'register("bows/vibranium/",VIBRANIUM_BOW).b("vibranium_bow")' in java_text
up_items.add('vibranium_bow')
registered_blocks=set(re.findall(r'\bregister(?:Item)?Block\(\w+,\s*"([^"]+)"',block_java))
block_alias={'furnace_vibranium_idle':'furnace_vibranium'}
block_ids={block_alias.get(k,k) for k in registered_blocks}|{'timed_workbench'}
assert len(up_items)==17 and len(registered_blocks)==4
ordered=[*keys,'block_vibranium','timed_workbench','anvil_vibranium','anvil_vibranium_chipped',
         'anvil_vibranium_damaged','furnace_vibranium',lit,adamblock]
assert set(ordered)==up_items|block_ids|{'anvil_vibranium_chipped','anvil_vibranium_damaged',adamblock}
for lang,ix in [('zh_cn',0),('en_us',1)]:
    k=asset('lang/'+lang)
    current=json.loads((p/'pack'/(k+'.json')).read_text())
    current.update({f'block.{ns}.{key}':val[ix] for key,val in labels.items()})
    current['itemGroup.mite.catalog']=('贝爷生存 · 振金' if lang=='zh_cn' else 'MITE · Vibranium')
    put(k,current)
put(data('horizon/creative_tab/catalog'),{'title':'itemGroup.mite.catalog',
    'icon':ident('vibranium_war_hammer'),'items':[ident(k) for k in ordered]})

# The audit tab above only covers upstream and its direct recipe dependency.
# Put the already-shipped NCLR progression aids in a separate tab for inspection.
hdir=p/'pack'/data('horizon')
registered={f.stem for f in (hdir/'item').glob('*.json')}
registered|={f.stem for f in (hdir/'block').glob('*.json')
             if json.loads(f.read_text()).get('item') is True}
extra=sorted(registered-set(ordered))
for lang,title in [('zh_cn','贝爷生存 · 移植材料'),('en_us','MITE · Port Materials')]:
    k=asset('lang/'+lang)
    payload=json.loads((p/'pack'/(k+'.json')).read_text())
    payload['itemGroup.mite.materials']=title
    put(k,payload)
put(data('horizon/creative_tab/materials'),{'title':'itemGroup.mite.materials',
    'icon':ident('raw_mithril'),'items':[ident(k) for k in extra]})

# Use the original sprites for R196 items inherited by B0.3.13.
# No vanilla item models remain as visual stand-ins.
r196=p/'assets-r196'
def exact_tex(src,dst):
    f=p/'pack'/asset('textures/'+dst+'.png')
    f.parent.mkdir(parents=True,exist_ok=True)
    shutil.copyfile(r196/(src+'.png'),f)
def dedicated_item(k,handheld=False):
    put(asset('models/item/'+k),{'parent':'minecraft:item/'+('handheld' if handheld else 'generated'),
        'textures':{'layer0':ident('item/'+k)}})
    put(asset('items/'+k),{'model':{'type':'minecraft:model','model':ident('item/'+k)}})
for kind, pairs in [('tools',[(k,k) for k in ('flint_hatchet','mithril_pickaxe','adamantium_pickaxe')]),
     ('ingots',[(k+'_ingot',k) for k in ('mithril','adamantium','silver')]),
     ('nuggets',[(k+'_nugget',k) for k in ('mithril','adamantium','silver','copper')])]:
    for name, original in pairs:
        dedicated_item(name,kind=='tools')
        exact_tex('items/'+kind+'/'+original,'item/'+name)
for original,key in [('adamantium_block','block_adamantium'),('mithril_ore','mithril_ore'),('adamantium_ore','adamantium_ore')]:
    exact_tex('blocks/'+original,'block/'+key)
put(asset('models/block/'+adamblock),{'parent':'minecraft:block/cube_all','textures':{'all':ident('block/'+adamblock)}})
placeable(adamblock,'netherite_block',ident('block/'+adamblock))
for suffix,face in [('','front_off'),('_lit','front_on')]:
    put(asset('models/block/'+nf+suffix),{'parent':'minecraft:block/orientable','textures':{
        'top':ident('block/'+nf+'_top'),'side':ident('block/'+nf+'_side'),'front':ident('block/'+nf+'_'+face)}})
for face in ('front_off','front_on','side','top'):
    exact_tex('blocks/furnace/netherrack/'+face,'block/'+nf+'_'+face)

# Three port-only objects were never present in R196. Their distinct 16×16
# sprites are authored here, not stock raw iron / gold / stone tools.
def sprite(name,px):
    data=b''.join(b'\x00'+bytes(c for x in range(16) for c in px(x,y)) for y in range(16))
    (p/'pack'/asset('textures/item/'+name+'.png')).write_bytes(b'\x89PNG\r\n\x1a\n'+
        png_chunk(b'IHDR',struct.pack('>IIBBBBB',16,16,8,6,0,0,0))+png_chunk(b'IDAT',zlib.compress(data))+png_chunk(b'IEND',b''))
def flint_pick_pixel(x,y):
    if 2<=x<=11 and 5<=y<=14 and abs(x+y-16)<=1:
        return (114,76,41,255) if x+y<=16 else (78,49,32,255)
    if (4<=x<=12 and 2<=y<=5 and abs(y-abs(x-8)//3-2)<=2) or (11<=x<=13 and 4<=y<=7):
        t=[(43,48,56,255),(74,85,99,255),(113,129,147,255)]
        return t[(x+y*2)%3]
    if 5<=x<=11 and 5<=y<=7 and abs(x+y-14)<=1:
        return (172,145,95,255)
    return (0,0,0,0)
sprite('flint_pickaxe',flint_pick_pixel)
dedicated_item('flint_pickaxe',True)
for n,tones in [('raw_mithril',((26,50,66),(37,111,129),(83,192,202))),
                ('raw_adamantium',((34,27,43),(106,60,125),(182,113,196)))]:
    def ore_piece(x,y):
        if not any((x-a)**2+(y-b)**2*2<=r for a,b,r in [(5,9,22),(10,10,20),(9,5,13)]):
            return (0,0,0,0)
        col=tones[(x*13+y*23+x*y)%3]
        return (*col,255)
    sprite(n,ore_piece)
    dedicated_item(n)

# Tool families from R196, with modern workstation / interaction templates.
# The legacy raw-metal IDs remain valid on existing saves but unlisted.
tool_specs={
 'sword':(['I','I','S'],2,'sword','剑'),
 'shovel':(['I','S','S'],1,'shovel','锹'),
 'pickaxe':(['III',' S ',' S '],3,'pickaxe','镐'),
 'axe':(['II','IS',' S'],3,'axe','斧'),
 'hoe':(['II',' S',' S'],2,'hoe','锄'),
 'hatchet':(['SI','S '],1,'axe','手斧'),
 'knife':(['IS'],1,'sword','小刀'),
 'dagger':(['I','S'],1,'sword','短剑'),
 'battle_axe':(['I I','ISI',' S '],4,'axe','战斧'),
 'war_hammer':(['III','ISI',' S '],5,'pickaxe','战锤'),
 'mattock':(['III','IS ',' S '],4,'hoe','鹤嘴锄'),
 'scythe':(['III','  S','  S'],3,'hoe','镰刀'),
 'shears':([' I','I '],2,'shears','剪刀'),
}
metals={
 'copper':('铜','Copper','minecraft:copper_ingot','minecraft:copper_block',2,640,7),
 'iron':('铁','Iron','minecraft:iron_ingot','minecraft:iron_block',3,1280,8),
 'ancient_metal':('远古金属','Ancient Metal',ident('ancient_metal_ingot'),ident('block_ancient_metal'),4,2560,8),
 'mithril':('秘银','Mithril',ident('mithril_ingot'),ident('block_mithril'),4,10240,10),
 'adamantium':('艾德曼','Adamantium',ident('adamantium_ingot'),ident(adamblock),5,102400,12),
}
def catalog_item(key,template,src):
    put(data('horizon/item/'+key),{'template':'minecraft:'+template})
    dedicated_item(key)
    exact_tex(src,'item/'+key)
catalog_item('ancient_metal_ingot','iron_ingot','items/ingots/ancient_metal')
catalog_item('ancient_metal_nugget','iron_nugget','items/nuggets/ancient_metal')
recipe('ancient_metal_alloy','ancient_metal_ingot',ingredients=['minecraft:iron_ingot','minecraft:gold_ingot',ident('silver_ingot')])
recipe('ancient_nuggets','ancient_metal_nugget',count=9,ingredients=[ident('ancient_metal_ingot')])
recipe('ancient_from_nuggets','ancient_metal_ingot',ingredients=[ident('ancient_metal_nugget')]*9)
for metal in ('ancient_metal','mithril'):
    k='block_'+metal
    exact_tex('blocks/'+metal+'_block','block/'+k)
    put(asset('models/block/'+k),{'parent':'minecraft:block/cube_all','textures':{'all':ident('block/'+k)}})
    placeable(k,'iron_block',ident('block/'+k));self_drop(k)
    recipe(k,k,ingredients=[ident(metal+'_ingot')]*9)
    recipe(metal+'_ingots_from_block',metal+'_ingot',count=9,ingredients=[ident(k)])
extra_labels={'ancient_metal_ingot':('远古金属锭','Ancient Metal Ingot'),
 'ancient_metal_nugget':('远古金属粒','Ancient Metal Nugget'),
 'block_ancient_metal':('远古金属块','Ancient Metal Block'),'block_mithril':('秘银块','Mithril Block')}
tierlist=[]
for metal,(zh,en,ingot,metalblock,level,durability,speed) in metals.items():
    tiers_items=[]
    # Make base copper/iron tools with the existing vanilla item IDs; register
    # distinct MITE variants where the vanilla form has a different model.
    for name,(pattern,units,tool,zh_tool) in tool_specs.items():
        source='items/tools/'+metal+'_'+name
        k=metal+'_'+name
        if not (r196/(source+'.png')).is_file():
            assert metal=='iron' and name in ('sword','shovel','pickaxe','axe','hoe','shears'),source
            tiers_items.append('minecraft:'+('shears' if name=='shears' else k))
            continue
        effective_speed=speed*(.75 if name in ('hatchet','battle_axe','war_hammer','mattock') else 1.)
        modern='shears' if tool=='shears' else ('iron_' if level<=3 else 'diamond_' if level==4 else 'netherite_')+tool
        cp={'minecraft:max_damage':durability*units,'minecraft:enchantable':{'value':12+level}}
        if tool in ('pickaxe','axe','shovel','hoe'):
            tags=[tool]+(['shovel'] if name=='mattock' else [])
            cp['minecraft:tool']={'default_mining_speed':1,'damage_per_block':1,'rules':([{'blocks':'#minecraft:incorrect_for_'+('stone' if level==2 else 'iron' if level==3 else 'diamond' if level==4 else 'netherite')+'_tool','correct_for_drops':False}] if tool=='pickaxe' else [])+ [
              {'blocks':'#minecraft:mineable/'+t,'speed':effective_speed,'correct_for_drops':True}
              for t in tags]}
        if name in ('war_hammer','battle_axe','dagger','scythe','knife','hatchet'):
            attack=level+{'war_hammer':2,'battle_axe':4,'dagger':1,'scythe':2,'knife':0,'hatchet':2}[name]
            cp['minecraft:attribute_modifiers']=[{'type':'minecraft:'+a,'id':ident(k+'_'+a),'amount':value,
                'operation':'add_value','slot':'mainhand'} for a,value in [('attack_damage',attack),('attack_speed',-2.8)]]
        put(data('horizon/item/'+k),{'template':'minecraft:'+modern,'max_stack_size':1,'components':cp})
        dedicated_item(k,True);exact_tex(source,'item/'+k)
        recipe(k,k,pat=pattern,mapping={a:{'I':ingot,'S':'minecraft:stick'}[a] for a in set(''.join(pattern))-{' '}})
        extra_labels[k]=(zh+zh_tool,en+' '+name.replace('_',' ').title())
        tiers_items.append(ident(k))
    for ix,(suffix,base) in enumerate([('','anvil'),('_chipped','chipped_anvil'),('_damaged','damaged_anvil')]):
        k='anvil_'+metal+suffix;bmodel=ident('block/'+k)
        exact_tex('blocks/anvil/'+metal+'/base','block/anvil_'+metal+'_base')
        exact_tex('blocks/anvil/'+metal+'/top_damaged_'+str(ix),'block/'+k+'_top')
        put(asset('models/block/'+k),{'parent':'minecraft:block/template_anvil','textures':{
            'body':ident('block/anvil_'+metal+'_base'),'particle':ident('block/anvil_'+metal+'_base'),
            'top':ident('block/'+k+'_top')}})
        placeable(k,base,bmodel,{f'facing={facing}':{'model':bmodel,'y':angle}
                 for facing,angle in [('north',0),('east',90),('south',180),('west',270)]})
        self_drop(k)
        extra_labels[k]=(['','轻微受损的','严重受损的'][ix]+zh+'砧',
            ['','Chipped ','Damaged '][ix]+en+' Anvil')
        tiers_items.append(ident(k))
    recipe('anvil_'+metal,'anvil_'+metal,pat=['BBB',' I ','III'],mapping={'B':metalblock,'I':ingot})
    tierlist+=tiers_items

# 0.4.26: 黑曜石位于铁与远古金属之间；没有黑曜石工作台，只恢复 R196 的
# 四件黑曜石工具（锹、小刀、短斧、斧）。配方由铁工作台按等级匹配。
from PIL import Image
def obsidian_texture(src_name,dst_name):
    img=Image.open(r196/'items/tools'/f'{src_name}.png').convert('RGBA')
    iron_pal={(68,68,68):(24,17,34),(193,193,193):(126,94,164),(255,255,255):(205,176,232),
              (150,150,150):(70,48,98),(216,216,216):(160,130,200),(73,73,73):(40,30,58)}
    copper_pal={(68,4,0):(18,13,26),(193,129,0):(84,60,112),(255,191,0):(190,154,224),
                (216,152,0):(145,108,178),(150,86,0):(61,42,84)}
    pal=iron_pal if src_name.startswith('iron_') else copper_pal
    out=Image.new('RGBA',img.size)
    for y in range(img.height):
        for x in range(img.width):
            r,g,b,a=img.getpixel((x,y))
            if a==0: continue
            c=pal.get((r,g,b),(r,g,b))
            out.putpixel((x,y),(*c,a))
    dest=p/'pack'/asset('textures/'+dst_name+'.png')
    dest.parent.mkdir(parents=True,exist_ok=True)
    out.save(dest)
obsidian_specs=[
 ('shovel','minecraft:diamond_shovel',None,'shovel','锹','Shovel','copper_shovel'),
 ('knife','minecraft:iron_sword',[('attack_damage',3.5),('attack_speed',-2.8)],None,'小刀','Knife','iron_knife'),
 ('hatchet','minecraft:iron_axe',[('attack_damage',5.5),('attack_speed',-2.8)],'axe','短斧','Hatchet','iron_hatchet'),
 ('axe','minecraft:diamond_axe',None,'axe','斧','Axe','copper_axe'),
]
for kind,template,attrs,mine_kind,zh_tool,en_tool,src in obsidian_specs:
    k='obsidian_'+kind
    cp={'minecraft:enchantable':{'value':15}}
    if mine_kind:
        cp['minecraft:tool']={'default_mining_speed':1,'damage_per_block':1,'rules':[
            {'blocks':'#minecraft:mineable/'+mine_kind,'speed':8.,'correct_for_drops':True}]}
    if attrs:
        cp['minecraft:attribute_modifiers']=[{'type':'minecraft:'+a,'id':ident(k+'_'+a),
            'amount':v,'operation':'add_value','slot':'mainhand'} for a,v in attrs]
    put(data('horizon/item/'+k),{'template':template,'max_stack_size':1,'components':cp})
    dedicated_item(k,True)
    obsidian_texture(src,'item/'+k)
    extra_labels[k]=('黑曜石'+zh_tool,'Obsidian '+en_tool)
    tierlist.append(ident(k))

# 0.4.73: 铜及以上各金属档的桶与熔岩桶（装熔岩时按金属档位有不同融毁概率）。
# 0.4.75: 全部档位统一用原版桶/熔岩桶贴图改金属色，保留原版造型与明暗层次。
bucket_tiers=[('copper','铜','Copper',(196,120,68)),('silver','银','Silver',(198,205,214)),
 ('iron','铁','Iron',(168,170,174)),('obsidian','黑曜石','Obsidian',(78,54,106)),
 ('ancient_metal','远古金属','Ancient Metal',(150,124,86)),('mithril','秘银','Mithril',(82,174,192)),
 ('adamantium','艾德曼','Adamantium',(164,102,186)),('vibranium','振金','Vibranium',(120,230,222))]
def tier_bucket_tex(src,dst,base):
    img=Image.open(src).convert('RGBA');out=Image.new('RGBA',img.size)
    dark=tuple(int(c*0.34) for c in base)
    light=tuple(min(255,int(c*1.15+30)) for c in base)
    for y in range(img.height):
        for x in range(img.width):
            r,g,b,a=img.getpixel((x,y))
            if a==0:continue
            sat=max(r,g,b)-min(r,g,b)
            if sat<50 and max(r,g,b)>45:
                t=max(0.,min(1.,(max(r,g,b)-53)/202.))
                out.putpixel((x,y),(*[int(dark[i]+(light[i]-dark[i])*t) for i in range(3)],a))
            else:
                out.putpixel((x,y),(r,g,b,a))
    out.save(dst)
for prefix,zh,en,col in bucket_tiers:
    for suffix,zhs,ens in [('', '桶','Bucket'),('_lava','熔岩桶','Lava Bucket')]:
        k=f'{prefix}_bucket{suffix}'
        put(data('horizon/item/'+k),{'template':'minecraft:iron_ingot','max_stack_size':1})
        dedicated_item(k)
        extra_labels[k]=(zh+zhs,en+' '+ens)
        tierlist.append(ident(k))
    for suf,src in [('',r196/'items/bucket.png'),('_lava',r196/'items/lava_bucket.png')]:
        tier_bucket_tex(src,p/'pack'/asset(f'textures/item/{prefix}_bucket{suf}.png'),col)

for lang,ix in [('zh_cn',0),('en_us',1)]:
    k=asset('lang/'+lang);payload=json.loads((p/'pack'/(k+'.json')).read_text())
    for key,words in extra_labels.items():
        typ='block' if key.startswith(('anvil_','block_')) else 'item'
        payload[f'{typ}.{ns}.{key}']=words[ix]
    payload['itemGroup.mite.tiers']=('贝爷生存 · 金属装备与铁砧' if ix==0 else 'MITE · Metal Gear and Anvils')
    put(k,payload)
put(data('horizon/creative_tab/tiers'),{'title':'itemGroup.mite.tiers','icon':ident('anvil_mithril'),'items':tierlist})
extra={*extra,'ancient_metal_ingot','ancient_metal_nugget','block_ancient_metal','block_mithril'}
extra-= {'raw_mithril','raw_adamantium','mithril_pickaxe','adamantium_pickaxe'}
extra-={k.split(':')[1] for k in tierlist if k.startswith(ns+':')}
put(data('horizon/creative_tab/materials'),{'title':'itemGroup.mite.materials',
    'icon':ident('mithril_ore'),'items':[ident(k) for k in sorted(extra)]})

put(data('recipe_filter/mite_copper_tools'),{'filters':[{'output':'minecraft:copper_'+k,'remove':True}
    for k in ('axe','hoe','pickaxe','shovel','sword')]})

# MITE mantle. Use patches directly above bedrock, not modern bedrock
# replacement: this prevents the bottom of the world from being opened.
k='mantle'
exact_tex('blocks/mantle','block/mantle')
put(asset('models/block/mantle'),{'parent':'minecraft:block/cube_all','textures':{'all':ident('block/mantle')}})
placeable(k,'obsidian',ident('block/mantle'))
put(data('loot_table/blocks/mantle'),{'type':'minecraft:block','pools':[{'rolls':1,'entries':[
    {'type':'minecraft:item','name':ident('mantle')}],'conditions':[{'condition':'minecraft:survives_explosion'}]}]})
put(data('worldgen/feature/mantle'),{'type':'minecraft:ore','size':16,'discard_chance_on_air_exposure':0,
    'targets':[{'target':{'predicate_type':'minecraft:tag_match','tag':'minecraft:deepslate_ore_replaceables'},'state':ident('mantle')}]})
put(data('worldgen/placed_feature/mantle'),{'feature':ident('mantle'),'placement':[
    {'type':'minecraft:count','count':17},{'type':'minecraft:in_square'},
    {'type':'minecraft:height_range','height':{'type':'minecraft:uniform','min_inclusive':{'absolute':-60},
        'max_inclusive':{'absolute':-56}}},{'type':'minecraft:biome'}]})
put(data('neoforge/biome_modifier/add_mantle'),{'type':'neoforge:add_features','step':'underground_ores',
    'biomes':ident('underworld_caverns'),'features':ident('mantle')})
for lang,label in [('zh_cn','地幔'),('en_us','Mantle')]:
    k=asset('lang/'+lang)
    new=json.loads((p/'pack'/(k+'.json')).read_text())
    new[f'block.{ns}.mantle']=label;put(k,new)
tab=data('horizon/creative_tab/materials')
items=json.loads((p/'pack'/(tab+'.json')).read_text())
if ident('mantle') not in items['items']: items['items'].append(ident('mantle'))
put(tab,items)
# Remove the temporary above-ground alloy recipe. Legacy ingots remain valid
# and new nuggets can be compressed with the previously supplied 3×3 recipe.
(p/'pack'/(data('recipe/ancient_metal_alloy')+'.json')).unlink(missing_ok=True)

# Let the vanilla monster-room feature produce genuine spawners and pending
# simple_dungeon chest tables, in this single owned biome only.
put(data('worldgen/feature/underworld_dungeon'),{'type':'minecraft:monster_room','config':{}})
put(data('worldgen/placed_feature/underworld_dungeon'),{'feature':ident('underworld_dungeon'),'placement':[
    {'type':'minecraft:count','count':18},{'type':'minecraft:in_square'},
    {'type':'minecraft:height_range','height':{'type':'minecraft:uniform','min_inclusive':{'absolute':-48},
        'max_inclusive':{'absolute':45}}},{'type':'minecraft:biome'}]})
put(data('neoforge/biome_modifier/add_underworld_dungeon'),{'type':'neoforge:add_features',
    'step':'underground_structures','biomes':ident('underworld_caverns'),'features':ident('underworld_dungeon')})

# Import distinct R196/B0.3.13 hostile variants without touching any vanilla
# entity row. Base templates supply AI; mob_skills.rs attaches variant abilities.
variants=[
 # id, template, source texture, Chinese, English, HP, movement, attack, follow
 ('revenant','zombie','zombie/revenant','亡魂','Revenant',38,.28,12,64),
 ('ghoul','zombie','ghoul_modern','食尸鬼','Ghoul',40,.28,5,40),
 ('wight','zombie','wight_modern','尸妖','Wight',40,.25,5,40),
 ('shadow','zombie','shadow_modern','暗影','Shadow',40,.23,5,40),
 ('longdead','skeleton','skeleton/longdead','远古骷髅','Longdead',12,.29,6,40),
 ('longdead_guardian','skeleton','skeleton/longdead_guardian','远古骷髅守卫','Longdead Guardian',24,.29,8,40),
 ('bone_lord','skeleton','skeleton/bone_lord','骷髅领主','Bone Lord',20,.26,5,40),
 ('ancient_bone_lord','wither_skeleton','skeleton/bone_lord','远古骷髅领主','Ancient Bone Lord',24,.27,8,40),
 ('wood_spider','spider','spider/wood_spider','林地蜘蛛','Wood Spider',6,.32,1,28),
 ('demon_spider','cave_spider','spider/demon_spider','恶魔蜘蛛','Demon Spider',18,.34,5,28),
 ('phase_spider','spider','spider/phase_spider','相位蜘蛛','Phase Spider',6,.34,3,28),
 ('infernal_creeper','creeper','creeper/infernal_creeper','地狱苦力怕','Infernal Creeper',18,.25,None,64),
]
exec((p/'tools/extra_mobs_content.py').read_text())
for key,base,skin,zh,en,hp,spd,atk,follow in variants:
    # Moderately stronger MITE variants from day one, without globally
    # changing any vanilla registry row or making the dragon stronger.
    if key!='ancient_dragon':
        if hp is not None:hp=max(10,round(hp*1.20))
        if spd is not None:spd=round(min(.43,spd*1.08),4)
        if base=='silverfish':hp,spd=12,.27
    stats={f'minecraft:{k}':v for k,v in [('max_health',hp),('movement_speed',spd),('attack_damage',atk),('follow_range',follow)] if v is not None}
    armor_by_key={
        'revenant':3,'ghoul':1,'wight':2,'shadow':2,'longdead':1,'longdead_guardian':2,
        'bone_lord':3,'ancient_bone_lord':5,'wood_spider':1,'demon_spider':2,'phase_spider':1,
        'infernal_creeper':2,'invisible_stalker':1,'hellhound':2,'dire_wolf':2,'fire_elemental':2,
        'black_widow_spider':1,'earth_elemental':8,'jelly':1,'blob':1,'ooze':1,'pudding':1,
        'giant_vampire_bat':1,'netherspawn':1,'copperspine':1,'hoary_silverfish':1,
        'clay_golem':4,'clay_golem_hardened':6,'earth_elemental_wood':5,'earth_elemental_obsidian':10,
        'earth_elemental_netherrack':8,'earth_elemental_end_stone':8,'earth_elemental_stone_magma':8,
        'earth_elemental_obsidian_magma':10,'earth_elemental_netherrack_magma':8,
        'earth_elemental_end_stone_magma':8,'ancient_dragon':12,'zombie_lord':7,
        'zombie_pigman_lord':6,'wandering_witch':3,'compressed_skeleton':3,
    }
    if key in armor_by_key:
        stats['minecraft:armor']=armor_by_key[key]
    value={'template':'minecraft:'+base,'texture':ident('entity/'+key),'attributes':stats}
    add_extra_row(key,value)
    put(data('horizon/entity_type/'+key),value)
    exact_tex('entity/'+skin,'entity/'+key)
finish_extra_assets()
for lang,ix in [('zh_cn',3),('en_us',4)]:
    k=asset('lang/'+lang);names=json.loads((p/'pack'/(k+'.json')).read_text())
    names.update({f'entity.{ns}.{row[0]}':row[ix] for row in variants})
    put(k,names)
def spawn_variant_biomes(key,biomes,entries):
    put(data('neoforge/biome_modifier/'+key),{'type':'neoforge:add_spawns','biomes':biomes,
        'spawners':[{'type':ident(name),'weight':weight,'minCount':1,'maxCount':size}
                    for name,weight,size in entries]})
spawn_variant_biomes('overworld_mite_variants','#minecraft:is_overworld',
    [('revenant',7,1),('ghoul',5,2),('wight',3,1),('bone_lord',2,1),('phase_spider',4,1),
     ('zombie_lord',2,1)])
spawn_variant_biomes('forest_mite_variants',['minecraft:forest','minecraft:birch_forest','minecraft:dark_forest','minecraft:flower_forest','minecraft:old_growth_birch_forest','minecraft:taiga'],
    [('wood_spider',12,2),('black_widow_spider',4,1),('dire_wolf',5,2)])
spawn_variant_biomes('cold_mite_variants','#minecraft:is_taiga',[('dire_wolf',6,3),('hoary_silverfish',5,2)])
spawn_variant_biomes('nether_mite_variants','#minecraft:is_nether',[
    ('hellhound',9,2),('fire_elemental',8,1),('netherspawn',10,3),('nightwing',3,1),
    ('earth_elemental_netherrack',5,1),('earth_elemental_netherrack_magma',4,1),
    ('zombie_pigman_lord',1,1)])
spawn_variant_biomes('end_mite_forms','#minecraft:is_end',[('earth_elemental_end_stone',6,1),('earth_elemental_end_stone_magma',2,1)])
spawn_variant_biomes('cave_mite_variants',['minecraft:dripstone_caves','minecraft:lush_caves'],[
    ('copperspine',8,2),('vampire_bat',8,2),('jelly',4,1),('blob',3,1),('earth_elemental',3,1),('clay_golem',3,1)])
spawn_variant_biomes('stalker_mite_variants','#minecraft:is_overworld',[('invisible_stalker',2,1)])
# The owned dimension's JSON can name its custom types directly.
uw=data('worldgen/biome/underworld_caverns')
b=json.loads((p/'pack'/(uw+'.json')).read_text())
spawns=b['attributes']['minecraft:gameplay/natural_mob_spawns']['spawns_by_category']['monster']
spawns.append({'type':'minecraft:skeleton','weight':62,'count':2})
spawns.extend({'type':ident(k),'weight':w,'count':1} for k,w in [
    ('longdead',37),('longdead_guardian',9),('ancient_bone_lord',4),('shadow',12),
    ('demon_spider',14),('infernal_creeper',8),('revenant',12),('wight',6),
    ('invisible_stalker',5),('fire_elemental',5),('earth_elemental',7),('earth_elemental_obsidian',4),
    ('earth_elemental_stone_magma',4),('earth_elemental_obsidian_magma',2),('earth_elemental_wood',3),
    ('clay_golem',4),('clay_golem_hardened',2),('black_widow_spider',5),('jelly',6),('blob',5),
    ('ooze',5),('pudding',4),('vampire_bat',6),('giant_vampire_bat',3),('nightwing',4),('copperspine',6),
    ('zombie_lord',2)])
put(uw,b)

# 0.2.7: loot belongs to the custom entity's own ID rather than the vanilla template.
from variant_loot import tables as variant_loot_tables
variant_tables=variant_loot_tables()
assert set(variant_tables)=={row[0] for row in variants}
for k,table in variant_tables.items():
    put(data('loot_table/entities/'+k),table)
add_sphere_items()
variant_arrows={'ancient_metal_arrow':('远古金属箭','Ancient Metal Arrow'),
                'rusted_iron_arrow':('锈铁箭','Rusted Iron Arrow')}
for k in variant_arrows:
    put(data('horizon/item/'+k),{'template':'minecraft:arrow'})
    dedicated_item(k)
    exact_tex('items/arrows/'+k,'item/'+k)
put('data/minecraft/tags/item/arrows',{'replace':False,'values':[ident(k) for k in variant_arrows]})
mat_tab=data('horizon/creative_tab/materials')
tab=json.loads((p/'pack'/(mat_tab+'.json')).read_text())
# Generator also sees these files during incremental rebuilds.
tab['items']=list(dict.fromkeys(tab['items']+[ident(k) for k in variant_arrows]))
put(mat_tab,tab)
for lang,i in [('zh_cn',0),('en_us',1)]:
    k=asset('lang/'+lang)
    payload=json.loads((p/'pack'/(k+'.json')).read_text())
    payload.update({f'item.{ns}.{key}':names[i] for key,names in variant_arrows.items()})
    put(k,payload)

# B0.3.13 ItemArmorTrans + R196 ItemArmor and its 4 subclasses.
# Protection units are the old equipment's per-piece weights (5,8,7,4)/24;
# NCLR will apply them using modern damage reduction rather than MITE flat reduction.
variant_armor_sets=[
    ('rusted_iron','锈铁','Rusted Iron',6,8,0,'iron'),
    ('ancient_metal_chainmail','远古金属锁甲','Ancient Metal Chainmail',6,16,40,'chainmail'),
    ('ancient_metal','远古金属板甲','Ancient Metal Plate',8,32,40,'iron'),
]
variant_parts=[
    ('helmet','头盔','Helmet','head',5,['III','I I']),
    ('chestplate','胸甲','Chestplate','chest',8,['I I','III','III']),
    ('leggings','护腿','Leggings','legs',7,['III','I I','I I']),
    ('boots','靴子','Boots','feet',4,['I I','I I']),
]
set_entries={}
for set_id,zh,en,protection,durability,enchant,template in variant_armor_sets:
    layers={}
    for layer,group in [(1,'humanoid'),(2,'humanoid_leggings')]:
        exact_tex(f'models/armor/{set_id}_layer_{layer}',f'entity/equipment/{group}/{set_id}')
        layers[group]=[{'texture':ident(set_id)}]
    put(asset('equipment/'+set_id),{'layers':layers})
    for suffix,part_zh,part_en,slot,n,pat in variant_parts:
        k=set_id+'_'+suffix
        cp={'minecraft:max_damage':durability*n,'minecraft:damage':0,
            'minecraft:equippable':{'slot':slot,'asset_id':ident(set_id),'equip_sound':'minecraft:item.armor.equip_'+template},
            'minecraft:attribute_modifiers':[{'type':'minecraft:armor','id':ident(k+'_armor'),
                'amount':protection*n/24,'operation':'add_value','slot':slot}]}
        if enchant:cp['minecraft:enchantable']={'value':enchant}
        base=template+'_'+suffix if enchant else 'paper'
        put(data('horizon/item/'+k),{'template':'minecraft:'+base,'max_stack_size':1,'components':cp})
        dedicated_item(k)
        exact_tex('items/armor/'+k,'item/'+k)
        set_entries[k]=(zh+part_zh,en+' '+part_en)
        if set_id!='rusted_iron':
            material='ancient_metal_chain' if template=='chainmail' else 'ancient_metal_ingot'
            recipe(k,k,pat=pat,mapping={'I':ident(material)})

chain='ancient_metal_chain'
put(data('horizon/item/'+chain),{'template':'minecraft:iron_nugget'})
dedicated_item(chain)
exact_tex('items/chains/ancient_metal','item/'+chain)
recipe(chain,chain,pat=[' I ','I I',' I '],mapping={'I':ident('ancient_metal_nugget')})
set_entries[chain]=('远古金属链','Ancient Metal Chain')

# Extend existing vanilla tags additively for native equipping, enchantments and decorations.
for tag,slots in [('head_armor',('helmet',)),('chest_armor',('chestplate',)),('leg_armor',('leggings',)),('foot_armor',('boots',))]:
    items=[ident(k) for k in set_entries if k.endswith(slots)]
    assert len(items)==3
    put('data/minecraft/tags/item/'+tag,{'replace':False,'values':items})
put('data/minecraft/tags/item/enchantable/armor',{'replace':False,'values':[ident(k) for k in set_entries if k.startswith('ancient_metal') and k!=chain]})
put('data/minecraft/tags/item/trimmable_armor',{'replace':False,'values':[ident(k) for k in set_entries if k!=chain]})
mat=data('horizon/creative_tab/materials')
mt=json.loads((p/'pack'/(mat+'.json')).read_text())
mt['items']=[id for id in mt['items'] if id not in {ident(x) for x in set_entries}]
put(mat,mt)
put(data('horizon/creative_tab/variant_armor'),{'title':'itemGroup.mite.variant_armor',
    'icon':ident('ancient_metal_chestplate'),'items':[ident(k) for k in set_entries]})
for lang,i in [('zh_cn',0),('en_us',1)]:
    k=asset('lang/'+lang)
    lp=json.loads((p/'pack'/(k+'.json')).read_text())
    lp['itemGroup.mite.variant_armor']=('贝爷生存 · 变种套装','MITE · Variant Armor')[i]
    lp.update({f'item.{ns}.{a}':names[i] for a,names in set_entries.items()})
    put(k,lp)

# Inherited R196 workstations; B0.3.13 SlotArmorTrans supplies the updated
# library geometry and power. Use separate IDs so existing modern worlds keep
# their old block data rather than changing block-entity types underfoot.
for material in ('emerald','diamond'):
    table=material+'_enchanting_table'
    put(data('horizon/block/'+table),{'template':'minecraft:enchanting_table','item':True})
    if material=='emerald':
        for face in ('side','top'): exact_tex('blocks/emerald_enchanting_table_'+face,'block/emerald_enchanting_table_'+face)
        side=ident('block/emerald_enchanting_table_side')
        top=ident('block/emerald_enchanting_table_top')
    else:
        side='minecraft:block/enchanting_table_side'
        top='minecraft:block/enchanting_table_top'
    b=explicit_table(table,top,side,'minecraft:block/enchanting_table_bottom',height=12)
    put(asset('blockstates/'+table),{'variants':{'':{'model':b}}})
    put(asset('items/'+table),{'model':{'type':'minecraft:model','model':b}})
    self_drop(table)
    if material=='diamond': continue
    path=data('recipe/'+table)
    put(path,{'type':'minecraft:crafting_shaped','pattern':[' B ','MOM','OOO'],
       'key':{'B':'minecraft:book','M':'minecraft:'+material,'O':'minecraft:obsidian'},'result':{'id':ident(table),'count':1}})
recipe('legacy_enchanting_table','diamond_enchanting_table',ingredients=['minecraft:enchanting_table'])

# Recipes are filtered after all recipe files are merged, on client and
# server. Removal is by output (including smithing), never by item registry.
blocked=['minecraft:'+m+'_'+t for m in ('wooden','stone','copper','iron','golden','diamond','netherite') for t in ('pickaxe','axe','shovel','hoe','sword','spear')]
blocked += ['minecraft:'+m+'_'+a for m in ('leather','chainmail','copper','iron','golden','diamond','netherite') for a in armor]
blocked += ['minecraft:turtle_helmet']
blocked.append('minecraft:crafting_table')
filters=[{'output':i,'remove':True} for i in blocked]
filters.append({'id':'minecraft:enchanting_table','output':'minecraft:enchanting_table',
       'replace_output':{'from':'minecraft:enchanting_table','to':ident('diamond_enchanting_table')}})
put(data('recipe_filter/mite_gear_gate'),{'filters':filters})
recipe_path=p/'pack'/data('recipe_filter/mite_copper_tools.json')
recipe_path.unlink(missing_ok=True)
# Blocking native equipment must not break the flint / copper / iron
# progression. The new recipes make separate MITE items, never native ones.
new_tier={}
tier_parts={'helmet':['III','I I'],'chestplate':['I I','III','III'],
            'leggings':['III','I I','I I'],'boots':['I I','I I']}
for name in ('pickaxe','axe','shovel','hoe','sword'):
    k='iron_'+name; texture='minecraft:item/'+k
    pattern,units,_,zh_tool=tool_specs[name]
    put(data('horizon/item/'+k),{'template':'minecraft:'+k,'max_stack_size':1,
         'components':{'minecraft:max_damage':1280*units,'minecraft:enchantable':{'value':15}}})
    put(asset('models/item/'+k),{'parent':'minecraft:item/handheld','textures':{'layer0':texture}})
    put(asset('items/'+k),{'model':{'type':'minecraft:model','model':ident('item/'+k)}})
    recipe(k,k,pat=pattern,mapping={'I':'minecraft:iron_ingot','S':'minecraft:stick'})
    new_tier[k]=('贝爷铁'+zh_tool,'MITE Iron '+name.title())
# Copper plate now has an independent item and armor asset, not a borrowed
# modern copper template. Use iron as the stable wearable class and supply
# all four original values ourselves.
copper_set='copper_plate'
put(asset('equipment/'+copper_set),{'layers':{
    group:[{'texture':ident(copper_set)}] for group in ('humanoid','humanoid_leggings')}})
for layer,group in [(1,'humanoid'),(2,'humanoid_leggings')]:
    exact_tex(f'models/armor/copper_layer_{layer}',f'entity/equipment/{group}/{copper_set}')
for metal,label in [('iron','铁'),('copper','铜')]:
    for (j,(part,ptrn)) in enumerate(tier_parts.items()):
        k=metal+'_'+part
        components={'minecraft:enchantable':{'value':15 if metal=='iron' else 14}}
        if metal=='copper':
            slot=('head','chest','legs','feet')[j]
            weight=(5,8,7,4)[j]
            components.update({'minecraft:max_damage':weight*8,'minecraft:damage':0,
                'minecraft:equippable':{'slot':slot,'asset_id':ident(copper_set),'equip_sound':'minecraft:item.armor.equip_iron'},
                'minecraft:attribute_modifiers':[{'type':'minecraft:armor','id':ident(k+'_armor'),
                    'amount':6*weight/24,'operation':'add_value','slot':slot}]})
            dedicated_item(k)
            exact_tex('items/armor/'+k,'item/'+k)
        else:
            put(asset('models/item/'+k),{'parent':'minecraft:item/generated','textures':{'layer0':'minecraft:item/'+k}})
            put(asset('items/'+k),{'model':{'type':'minecraft:model','model':ident('item/'+k)}})
        put(data('horizon/item/'+k),{'template':'minecraft:iron_'+part,'max_stack_size':1,
                                   'components':components})
        recipe(k,k,pat=ptrn,mapping={'I':'minecraft:'+metal+'_ingot'})
        new_tier[k]=(label+['头盔','胸甲','护腿','靴子'][j] if metal=='copper' else '贝爷铁'+['头盔','胸甲','护腿','靴子'][j],'MITE '+metal.title()+' '+part.title())
for lang,ix in [('zh_cn',0),('en_us',1)]:
    k=asset('lang/'+lang)
    value=json.loads((p/'pack'/(k+'.json')).read_text())
    value.update({f'item.{ns}.{i}':labels[ix] for i,labels in new_tier.items()})
    put(k,value)
for tab in ('tiers','materials'):
    key=data('horizon/creative_tab/'+tab)
    doc=json.loads((p/'pack'/(key+'.json')).read_text())
    doc['items']=[j for j in doc['items'] if j not in {ident(k) for k in new_tier}
                 and not (tab=='tiers' and j in {'minecraft:iron_'+t for t in ('pickaxe','axe','shovel','hoe','sword')})]
    if tab=='tiers':doc['items'] += [ident(k) for k in new_tier]
    put(key,doc)

exec(compile((p/'tools/tier_armor_content.py').read_text(), str(p/'tools/tier_armor_content.py'), 'exec'), {'__name__':'__main__','__file__':str(p/'tools/tier_armor_content.py')})
exec((p/'tools/enchantment_content.py').read_text())
# 护甲熟练度强化的真实附魔条目（不进附魔台/附魔池，仅由装备升级写入，提供附魔光效）。
_up_armor=[ident(x.stem) for x in (p/'pack'/data('horizon/item')).glob('*.json') if x.stem.endswith(('_helmet','_chestplate','_leggings','_boots')) and not x.stem.startswith('rusted_iron_')]
_upgrade_ench=[('armor_sturdy','持久强化','Sturdy'),('armor_projectile','弹射物保护强化','Projectile Guard'),('armor_blast','爆炸保护强化','Blast Guard'),('armor_fire','火焰保护强化','Fire Guard'),('armor_protection','保护强化','Guard'),('armor_stability','稳定强化','Stability'),('armor_holy','神圣强化','Holy Guard')]
for _k,_zh,_en in _upgrade_ench:
    put(data('enchantment/'+_k),{'description':{'translate':'enchantment.mite.'+_k},
        'supported_items':_up_armor,'primary_items':_up_armor,'weight':1,'max_level':18,
        'min_cost':{'base':1,'per_level_above_first':1},'max_cost':{'base':51,'per_level_above_first':1},
        'anvil_cost':2,'slots':['armor'],'effects':{}})
    for _lang,_name in [('zh_cn',_zh),('en_us',_en)]:
        _lp=asset('lang/'+_lang); _ld=json.loads((p/'pack'/(_lp+'.json')).read_text()); _ld['enchantment.mite.'+_k]=_name; put(_lp,_ld)

# 独立的拆解台，没有改写原版工作台或任何原版配方。
disasm='disassembly_table'
# 拆解台把预览/报错码写入菜单数据槽（src/disassembly.rs 的 e.data），
# 必须声明足够的数据槽，否则客户端会被引擎裁成空数组而无法显示预览与启用按钮。
put(data('horizon/menu/'+disasm),{'slots':10,'data_slots':256})
put(data('tags/item/workbenches'),{'replace':False,'values':[ident(k) for k in (
    'workbench_flint','workbench_copper','workbench_silver','workbench_gold',
    'workbench_iron','workbench_ancient_metal','workbench_mithril','workbench_adamantium',
    'timed_workbench')]})
put(data('horizon/block/'+disasm),{'template':'minecraft:crafting_table','item':True})
put(asset('models/block/'+disasm),{'parent':'minecraft:block/cube','textures':{
    'particle':'minecraft:block/polished_andesite','down':'minecraft:block/stripped_spruce_log_top',
    'up':ident('block/disassembly_table_top'),
    'north':ident('block/disassembly_table_side'),'south':ident('block/disassembly_table_side'),
    'west':ident('block/disassembly_table_side'),'east':ident('block/disassembly_table_side')}})
put(asset('blockstates/'+disasm),{'variants':{'':{'model':ident('block/'+disasm)}}})
put(asset('items/'+disasm),{'model':{'type':'minecraft:model','model':ident('block/'+disasm)}})
recipe(disasm,disasm,pat=[' I ','OWO',' S '],mapping={'I':'minecraft:iron_ingot','O':'minecraft:obsidian',
    'W':'#mite:workbenches','S':'minecraft:stone_slab'})
for lang,value in [('zh_cn','贝爷拆解台'),('en_us','MITE Disassembly Table')]:
    path=asset('lang/'+lang)
    payload=json.loads((p/'pack'/(path+'.json')).read_text())
    payload['block.'+ns+'.'+disasm]=value
    put(path,payload)
tab_path=data('horizon/creative_tab/materials')
tab=json.loads((p/'pack'/(tab_path+'.json')).read_text())
tab['items']=list(dict.fromkeys(tab['items']+[ident(disasm)]))
put(tab_path,tab)
for face in ('top','side'):
    f=p/'pack'/asset(f'textures/block/disassembly_table_{face}.png')
    shutil.copyfile(p/'assets-disassembly'/f'{face}.png',f)

exec((p/'tools/underground_content.py').read_text())

# Debug eggs. NCLR resolves use-on-ground from the complete item's namespace
# and name minus "_spawn_egg", so no vanilla entity-data override or cheat path.
# Original 1.6.4 two-pass egg sprites and the exact per-entity tint colors
# from R196 EntityList's register(Class, name, id, baseRgb, overlayRgb).
from PIL import Image, ImageChops
egg_colors={
 'revenant':(44975,7969893),'ghoul':(6127744,5199946),'wight':(5789784,16777215),
 'shadow':(592137,2894892),'longdead':(13422277,7699821),'longdead_guardian':(13422277,7699821),
 'bone_lord':(12698049,4802889),'ancient_bone_lord':(13422277,7699821),
 'wood_spider':(4733734,11013646),'demon_spider':(4066304,11013646),'phase_spider':(1922130,512600),
 'infernal_creeper':(11599885,0),
 # v2.0.30 additions: lords share the upstream 0xffffff/0xcccccc ring.
 'zombie_lord':(16777215,13421773),'zombie_pigman_lord':(16777215,13421773),
 'wandering_witch':(6579300,3355443),'compressed_skeleton':(14474460,9079434),
}
egg_sprites=[Image.open(r196/'items'/name).convert('RGBA') for name in ('spawn_egg.png','spawn_egg_overlay.png')]
def tinted(img,n):
    color=((n>>16)&255,(n>>8)&255,n&255)
    out=ImageChops.multiply(img.convert('RGB'),Image.new('RGB',img.size,color))
    out.putalpha(img.getchannel('A'))
    return out
egg_colors.update(extra_eggs)
assert len(egg_colors)==33
egg_names=[]
for key,base,skin,zh,en,*_ in variants:
    if key not in egg_colors:continue
    k=key+'_spawn_egg'
    put(data('horizon/item/'+k),{'template':'minecraft:'+base+'_spawn_egg','max_stack_size':16})
    dedicated_item(k)
    im=Image.alpha_composite(*(tinted(sprite,c) for sprite,c in zip(egg_sprites,egg_colors[key])))
    im.save(p/'pack'/asset('textures/item/'+k+'.png'))
    egg_names.append((k,zh+'刷怪蛋',en+' Spawn Egg'))
put(data('horizon/creative_tab/variant_eggs'),{'title':'itemGroup.mite.variant_eggs',
    'icon':ident(egg_names[0][0]),'items':[ident(k) for k,*_ in egg_names]})
for lang,index in [('zh_cn',1),('en_us',2)]:
    k=asset('lang/'+lang)
    names=json.loads((p/'pack'/(k+'.json')).read_text())
    names.update({f'item.{ns}.{entry[0]}':entry[index] for entry in egg_names})
    names['itemGroup.mite.variant_eggs']='贝爷生存 · 变种刷怪蛋' if index==1 else 'MITE · Variant Spawn Eggs'
    put(k,names)

exec((p/'tools/food_content.py').read_text())

# 独立调试台方块：仅创造分页获取，不写配方。
dbg='debug_console'
put(data('horizon/menu/'+dbg),{'slots':1,'data_slots':0})
put(data('horizon/block/'+dbg),{'template':'minecraft:crafting_table','item':True})
put(asset('models/block/'+dbg),{'parent':'minecraft:block/cube','textures':{
    'particle':'minecraft:block/smithing_table_side','down':'minecraft:block/smithing_table_bottom',
    'up':'minecraft:block/smithing_table_top',
    'north':'minecraft:block/smithing_table_side','south':'minecraft:block/smithing_table_side',
    'west':'minecraft:block/smithing_table_side','east':'minecraft:block/smithing_table_side'}})
put(asset('blockstates/'+dbg),{'variants':{'':{'model':ident('block/'+dbg)}}})
put(asset('items/'+dbg),{'model':{'type':'minecraft:model','model':ident('block/'+dbg)}})
for lang,value in [('zh_cn','贝爷调试台'),('en_us','MITE Debug Console')]:
    path=asset('lang/'+lang)
    payload=json.loads((p/'pack'/(path+'.json')).read_text())
    payload['block.'+ns+'.'+dbg]=value
    payload['item.'+ns+'.'+dbg]=value
    payload['itemGroup.mite.debug']='贝爷生存 · 调试工具' if lang=='zh_cn' else 'MITE · Debug Tools'
    put(path,payload)
# 主材料页保留调试台（extra 扫描本来就会加入），独立调试分页也保留。
_matp=data('horizon/creative_tab/materials')
if (p/'pack'/(_matp+'.json')).exists():
    _md=json.loads((p/'pack'/(_matp+'.json')).read_text())
    if ident(dbg) not in _md['items']: _md['items'].append(ident(dbg))
    _md['items']=list(dict.fromkeys(_md['items']))
    put(_matp,_md)
exec((p/'tools/station_content.py').read_text())
gtp=data('horizon/creative_tab/tiers')
gt=json.loads((p/'pack'/(gtp+'.json')).read_text())
if ident('silver_sword') not in gt['items']:gt['items'].append(ident('silver_sword'))
gt['items']=sort_gear_by_tier(gt['items'])
put(gtp,gt)
tabpath=data('horizon/creative_tab/materials')
tabdoc=json.loads((p/'pack'/(tabpath+'.json')).read_text())
tabdoc['items']=[x for x in tabdoc['items'] if x!=ident('silver_sword')]
put(tabpath,tabdoc)

# The opening route is flint axe -> wood shovel -> copper bench -> copper
# pickaxe. The pickaxe pattern is matched only by the staged MITE bench,
# never exported as a globally usable Minecraft crafting recipe.
for disabled in ('flint_pickaxe','copper_pickaxe'):
    (p/'pack'/(data('recipe/'+disabled)+'.json')).unlink(missing_ok=True)
put(data('horizon/item/flint_pickaxe'),{'template':'minecraft:stick','max_stack_size':1})
# This key stays registered solely to read existing saves; new players can't
# craft it or find it in the creative catalogue.
for f in (p/'pack'/data('horizon/creative_tab')).glob('*.json'):
    tbl=json.loads(f.read_text())
    tbl['items']=[i for i in tbl['items'] if i!=ident('flint_pickaxe') and not (
        i.startswith(ident('anvil_')) and i.endswith(('_chipped','_damaged')))]
    put(data('horizon/creative_tab/'+f.stem),tbl)
ff=data('recipe_filter/mite_gear_gate')
old=json.loads((p/'pack'/(ff+'.json')).read_text())
old['filters']=[rule for rule in old['filters'] if rule.get('output')!='minecraft:wooden_shovel']
put(ff,old)
for lang,t in [('zh_cn','碎石斧'),('en_us','Flint Axe')]:
    key=asset('lang/'+lang);d=json.loads((p/'pack'/(key+'.json')).read_text())
    d[f'item.{ns}.flint_hatchet']=t
    d[f'item.{ns}.flint_pickaxe']=('旧版燧石镐（存档保留）' if lang=='zh_cn' else 'Retired Flint Pickaxe')
    put(key,d)

put(data('horizon/menu/metal_anvil'),{'slots':3,'data_slots':4})
exec((p/'tools/wear_content.py').read_text())

# 0.4.25: all MITE tools/weapons are crafted only inside a tier-matched
# workbench (src/workbench.rs). Remove their global recipe JSON so they
# cannot be crafted in the inventory 2x2 or a vanilla crafting table, and
# will not appear as unrestricted recipe-book entries.
import re as _re
_tool_re=_re.compile(r'^mite:[a-z_]+_(?:sword|pickaxe|axe|shovel|hoe|hatchet|knife|dagger|war_hammer|mattock|scythe|shears)$')
for _rf in sorted((p/'pack'/data('recipe')).glob('*.json')):
    _rid=json.loads(_rf.read_text()).get('result',{}).get('id','')
    # 燧石手斧(碎石斧)保留随身 2x2 配方：否则拿不到原木，会卡死碎石工作台。
    if _tool_re.match(_rid) and _rid!='mite:flint_hatchet':
        _rf.unlink()

# Recipe-book unlocks: NCLR/vanilla only show recipes in the recipe book once
# an advancement grants them. Each crafting recipe gets a single
# inventory_changed criterion so carrying its main ingredient unlocks it.
adv_root=p/'pack'/data('advancement/recipes')
shutil.rmtree(adv_root,ignore_errors=True)
for rf in sorted((p/'pack'/data('recipe')).glob('*.json')):
    r=json.loads(rf.read_text())
    def collect(x):
        if isinstance(x,str):return [x] if not x.startswith('#') else []
        if isinstance(x,dict):
            out=[]
            if isinstance(x.get('item'),str):out.append(x['item'])
            if isinstance(x.get('items'),str):out.extend(collect(x['items']))
            return out
        if isinstance(x,list):
            return [z for y in x for z in collect(y)]
        return []
    ings=[]
    if r.get('type')=='minecraft:crafting_shaped':
        for v in r.get('key',{}).values(): ings.extend(collect(v))
    elif r.get('type')=='minecraft:crafting_shapeless':
        for v in r.get('ingredients',[]): ings.extend(collect(v))
    ings=list(dict.fromkeys(ings))
    if not ings:continue
    # Any one main ingredient unlocks the recipe in the book (OR semantics),
    # so early recipes such as the flint workbench show up on picking up flint.
    criteria={}
    for idx,ing in enumerate(ings):
        criteria[f'has_ingredient_{idx}']={'trigger':'minecraft:inventory_changed',
            'conditions':{'items':[{'items':ing}]}}
    put(data('advancement/recipes/misc/'+rf.stem),{
        'parent':'minecraft:recipes/root',
        'criteria':criteria,
        'requirements':[list(criteria.keys())],
        'rewards':{'recipes':[ident(rf.stem)]}})


# 0.4.44: stack limits follow the reference MITE client (B0.3.13).
# MITE stack rules: ingots 8, nuggets 64, arrows/eggs 16, generic items/foods 16,
# rocks/raw chunks 32, chains/bricks 8, tools/armor 1, blocks 4 (anvils 1).
_stack_fixed={'emerald_shard':32,'obsidian_stick':16,'diamond_chunk':16,'ancient_metal_chain':8,
    'ancient_metal_arrow':16,'rusted_iron_arrow':16,'raw_mithril':32,'raw_adamantium':32,
    'edible_wheat_seeds':64,'flint_hatchet':1,'silver_sword':1}
_stack_one=('_sword','_pickaxe','_axe','_shovel','_hoe','_hatchet','_knife','_dagger',
    '_war_hammer','_mattock','_scythe','_shears','_helmet','_chestplate','_leggings','_boots',
    '_bow','_shield')
_foods={'cherry','orange','peach','pear','plum','wild_grapes','fruit_salad','meat_skewer',
    'blob_sphere','jelly_sphere','ooze_sphere','pudding_sphere'}
for _f in sorted((p/'pack'/data('horizon/item')).glob('*.json')):
    _k=_f.stem; _d=json.loads(_f.read_text())
    if _k.endswith('_spawn_egg'): _n=16
    elif _k in _stack_fixed: _n=_stack_fixed[_k]
    elif _k.endswith('_ingot') or _k=='vibranium': _n=8
    elif _k.endswith('_nugget'): _n=64
    elif _k in _foods: _n=16
    elif _k.endswith(_stack_one): _n=1
    elif _d.get('max_stack_size') is None: _n=16
    else: _n=_d['max_stack_size']
    _d['max_stack_size']=_n
    _f.write_text(json.dumps(_d,ensure_ascii=False,indent=2)+'\n')
# MITE blocks stack to 4; anvils are single-stack like vanilla/MITE.
for _f in sorted((p/'pack'/data('horizon/block')).glob('*.json')):
    _d=json.loads(_f.read_text())
    if _d.get('item') is False: continue
    _n=1 if _f.stem.startswith('anvil_') or _f.stem.endswith('_anvil') else 4
    _c=_d.setdefault('components',{})
    _c['minecraft:max_stack_size']=_n
    _f.write_text(json.dumps(_d,ensure_ascii=False,indent=2)+'\n')

# Original exploration content is generated after the main biome and language assets.
from exploration_content import generate_structures
generate_structures(p/'pack')
