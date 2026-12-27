# R196 BiomeDecorator + ChunkProviderUnderworld. The terrain is re-authored
# for Horizon's density engine; the old Java generator is not shipped.
from copy import deepcopy
u=data('worldgen/biome/underworld_caverns')
biome=json.loads((p/'pack'/(u+'.json')).read_text())
def bstate(name):return {'type':'minecraft:block','result_state':'minecraft:'+name}
def above(y):return {'type':'minecraft:y_above','anchor':{'absolute':y},'surface_depth_multiplier':0,'add_stone_depth':False}
def when(cond,rule):return {'type':'minecraft:condition','if_true':cond,'then_run':rule}
def alt(left,right):return {'type':'minecraft:max','left':left,'right':right}
def add(left,right):return {'type':'minecraft:add','left':left,'right':right}
def ramp(lo,hi,a,b):return {'type':'minecraft:gradient','axis':'y','from_coordinate':lo,'to_coordinate':hi,'from_value':a,'to_value':b}
# Only this density graph may open caves. The old owned biome also ran all
# three Overworld carvers (normal/deep caves and canyon) after our terrain.
biome['carvers']=[]
def smaller(left,right):return {'type':'minecraft:min','left':left,'right':right}
def noise(name,octave,amps,xz,y):
    put(data('worldgen/noise/'+name),{'base_octave':octave,'octave_count':len(amps),'amplitude_modifiers':amps})
    return {'type':'minecraft:noise','noise':ident(name),'xz_scale':xz,'y_scale':y}
def band(floor,ceiling,open_depth=-0.32):
    return alt(ramp(*floor,1.4,open_depth),ramp(*ceiling,open_depth,1.4))
# A deepslate mining tier at the bottom and a tall stone cave system above.
# R196's underworld caves occupy 120..247 out of 256 in the old height; mapped
# onto this world's -64..320 range that is 116..307, so the stone layer must
# carry caves through its full height instead of one thin band at 140..171.
# A mild noise warp breaks up ceilings/floors without stacking random voids.
# 3D cave noise through the whole stone layer, with solid floors/ceilings.
# The old graph intersected this with a 2D noise field (`underworld_shafts`)
# that opened whole 16x16 columns from floor to ceiling, leaving giant empty
# shafts and 100%-air sections beside completely solid stone. A single 3D
# graph at a higher frequency gives evenly distributed 20-30% cave space in
# every 16-block band from y=16 to y=287 (and -50..-24 in deepslate).
# 降低噪声振幅并拉大水平/垂直波长，让洞穴顶底板成更宽的缓坡，
# 避免高振幅噪声在洞壁上切出密集尖峰与陡坎；开口量同步下调偏移保持约 20% 洞穴空间。
warp=noise('underworld_chambers',-7,[0.5,0.16],2.6,2.5)
# 在洞室噪声之外叠加两组互相交叉的“近零等值面”长隧道：
# abs(noise) 贴近 0 的细长区域变成空气，两组不同相位/朝向的隧道交叉，
# 把原本孤立的洞室串成一张连通的地下矿道网络。
# 通过 min(..., 0) 让远离等值面的地方不影响原洞室地形。
def const(v):return {'type':'minecraft:constant','value':v}
def absn(v):return {'type':'minecraft:abs','input':v}
def mul(a,b):return {'type':'minecraft:mul','left':a,'right':b}
def tunnel(name,amp,xz,y):
    n=noise(name,-6,amp,xz,y)
    return smaller(mul(add(absn(n),const(-0.0015)),const(2500.0)),const(0.0))
tunnel_a=tunnel('underworld_tunnels_a',[0.5,0.22],1.35,1.4)
tunnel_b=tunnel('underworld_tunnels_b',[0.5,0.22],1.35,1.4)
# 隧道只在深板岩到高层洞穴之间生效，避免捅破顶层基岩和底部边界。
tunnel_gate=smaller(ramp(-32,-12,0.,1.),ramp(270,288,1.,0.))
tunnels=mul(smaller(tunnel_a,tunnel_b),tunnel_gate)
rooms=add(add(warp,tunnels),smaller(band((-64,-52),(-20,-4),0.07),band((-8,20),(278,314),0.07)))
interpolated={'type':'minecraft:interpolated','cell_size_xz':8,'cell_size_y':16,
    'input':rooms}
# 把 beardifier 接进 final_density，结构的地形适配（远古城市挖空/试炼密室）才会生效。
density=add(interpolated,{'type':'minecraft:beardifier'})
put(data('worldgen/material_rule/underworld_stone'),{'type':'minecraft:sequence','sequence':[
    when({'type':'minecraft:not','invert':above(-60)},bstate('bedrock')),
    when(above(315),bstate('bedrock')),
    when({'type':'minecraft:not','invert':above(-8)},bstate('deepslate')),
    bstate('stone'),
]})
put(data('worldgen/noise_settings/underworld_stone'),{
 'noise':{'min_y':-64,'height':384},'default_block':'minecraft:stone','default_fluid':'minecraft:air',
 'noise_router':dict.fromkeys(('temperature','vegetation','continents','erosion','depth','ridges'),0)
    |{'chunk_surface_level':314,'final_density':density},
 'material_rule':ident('underworld_stone'),'spawn_target':[],'sea_level':-64,
 'disable_mob_generation':False,'legacy_random_source':False,
})
def readloc(path):return json.loads((p/'pack'/(path+'.json')).read_text())
def made_feature(k,lo,hi,count,feature=None):
    put(data('worldgen/placed_feature/'+k),{'feature':ident(feature or k),'placement':[
        {'type':'minecraft:count','count':count},{'type':'minecraft:in_square'},
        {'type':'minecraft:height_range','height':{'type':'minecraft:uniform','min_inclusive':{'absolute':lo},'max_inclusive':{'absolute':hi}}},
        {'type':'minecraft:biome'}]})
# Distinct ore blocks, each drops itself and retains its tool and heat gate.
ore_names=[]
# R196 has a real silver ore sprite and ore block, not only gravel nuggets.
placeable('silver_ore','iron_ore',ident('block/silver_ore'))
put(asset('models/block/silver_ore'),{'parent':'minecraft:block/cube_all','textures':{'all':ident('block/silver_ore')}})
exact_tex('blocks/silver_ore','block/silver_ore')
self_drop('silver_ore')
for lang,label in [('zh_cn','银矿石'),('en_us','Silver Ore')]:
    f=asset('lang/'+lang);lg=readloc(f);lg[f'block.{ns}.silver_ore']=label;put(f,lg)
for material,zh,en,hi,deep_freq in [('silver','银','Silver',260,6),('mithril','秘银','Mithril',240,10),('adamantium','艾德曼','Adamantium',180,5)]:
    normal=material+'_ore'
    deep='deepslate_'+normal
    ore_names.extend([ident(normal),ident(deep)])
    put(data('horizon/block/'+deep),{'template':'minecraft:deepslate_iron_ore','properties':{
        'hardness':{'silver':4.5,'mithril':5.25,'adamantium':6.0}[material],'explosion_resistance':3.0},'item':True})
    put(asset('models/block/'+deep),{'parent':'minecraft:block/cube_all','textures':{'all':ident('block/'+deep)}})
    put(asset('blockstates/'+deep),{'variants':{'':{'model':ident('block/'+deep)}}})
    put(asset('items/'+deep),{'model':{'type':'minecraft:model','model':ident('block/'+deep)}})
    self_drop(deep)
    # Keep the old ore's original pixels where the veins run; replace only
    # the neutral host stone with shaded deep rock.
    from PIL import Image
    source=Image.open(p/'pack'/asset('textures/block/'+normal+'.png')).convert('RGBA')
    assert source.size==(16,16)
    dst=source.copy()
    for y in range(16):
        for x in range(16):
            r,g,b,a=source.getpixel((x,y))
            if max(r,g,b)-min(r,g,b)<=18:
                t=max(28,min(107,round((r+g+b)/3*.63)+(5 if (x+y//2)%6==0 else -3)))
                dst.putpixel((x,y),(t,t,t+5,a))
    dst.save(p/'pack'/asset('textures/block/'+deep+'.png'))
    for lang,label in [('zh_cn','深层'+zh+'矿石'),('en_us','Deepslate '+en+' Ore')]:
        f=asset('lang/'+lang); lg=readloc(f);lg[f'block.{ns}.{deep}']=label;put(f,lg)
    for key,substrate in [(normal,'stone'),(deep,'deepslate')]:
        put(data('worldgen/feature/'+key),{'type':'minecraft:ore','size':3,
            'discard_chance_on_air_exposure':0.15 if material!='adamantium' else 0.25,
            'targets':[{'target':{'predicate_type':'minecraft:tag_match','tag':'minecraft:'+substrate+'_ore_replaceables'},'state':ident(key)}]})
    made_feature(normal,0,hi,{'silver':6,'mithril':10,'adamantium':5}[material])
    made_feature(deep,-60,-10 if material=='adamantium' else -2,deep_freq)
    # Link the owned biome directly; use the modifier only for stock biomes.
    biome['features'][6]+=[ident(normal),ident(deep)]
    (p/'pack'/(data('neoforge/biome_modifier/add_'+normal)+'.json')).unlink(missing_ok=True)
    if material=='mithril':
        put(data('neoforge/biome_modifier/add_mithril_ore'),{'type':'neoforge:add_features',
           'biomes':'#minecraft:is_overworld','features':[ident(normal),ident(deep)],'step':'underground_ores'})
        (p/'pack'/(data('neoforge/biome_modifier/add_mithril_underworld')+'.json')).unlink(missing_ok=True)
# The single owned biome had no inherited vanilla ore placements.
# Use ordinary/deepslate block pairs at realistic depths and keep the
# Nether ores and ancient-metal chest progression in their own sources.
UNDER_ORES={
 'coal':(-48,300,8,14,.0),
 'copper':(-48,260,8,10,.0),
 'iron':(-58,290,10,9,.0),
 'gold':(-60,200,5,8,.30),
 'redstone':(-62,240,5,8,.05),
 'lapis':(-60,190,4,7,.10),
 'diamond':(-62,250,3,5,.45),
 'emerald':(-58,300,2,3,.15),
}
for material,(low,high,attempts,size,discard) in UNDER_ORES.items():
    key='underworld_ore_'+material
    targets=[{'target':{'predicate_type':'minecraft:tag_match','tag':'minecraft:'+rock+'_ore_replaceables'},
              'state':'minecraft:'+prefix+material+'_ore'} for rock,prefix in [('stone',''),('deepslate','deepslate_')]]
    put(data('worldgen/feature/'+key),{'type':'minecraft:ore','size':size,'discard_chance_on_air_exposure':discard,'targets':targets})
    made_feature(key,low,high,attempts)
    biome['features'][6].append(ident(key))

# R196 ChunkProviderUnderworld places Dungeons at 120+(20..51) in the old
# height, i.e. 140..171 here. Vanilla monster_room rejects almost every
# random probe in wide smooth caverns (~0.1%), so 4 attempts/tier produced
# barely one room per hundred chunks. Keep the tiers and raise attempts per
# chunk so spawner rooms remain a regular encounter after terrain smoothing.
made_feature('underworld_dungeon',-44,-13,96)
made_feature('mid_underworld_dungeon',20,95,96,'underworld_dungeon')
made_feature('upper_underworld_dungeon',140,171,96,'underworld_dungeon')
made_feature('high_underworld_dungeon',210,280,96,'underworld_dungeon')

def blocks_allowed(ids,offset=None):
    return {'type':'minecraft:matching_blocks','blocks':['minecraft:'+k for k in ids],
            **({'offset':offset} if offset else {})}
def replace_decor(key,result,targets,condition,attempts):
    put(data('worldgen/feature/'+key),{'type':'minecraft:replace_single_block',
       'targets':[{'target':{'predicate_type':'minecraft:block_match','block':'minecraft:'+old},'state':'minecraft:'+result} for old in targets]})
    f=data('worldgen/placed_feature/'+key)
    made_feature(key,-55,296,attempts)
    row=readloc(f)
    row['placement'].insert(-1,{'type':'minecraft:block_predicate_filter','predicate':condition})
    put(f,row)
    biome['features'][9].append(ident(key))
air=['air','cave_air']
floor=['stone','deepslate','mycelium']
replace_decor('underworld_mycelium','mycelium',floor[:2],
    blocks_allowed(air,[0,1,0]),6)
replace_decor('underworld_cobweb','cobweb',air,
    blocks_allowed(floor,[0,1,0]),4)
for color in ('brown','red'):
    replace_decor('underworld_'+color+'_mushroom',color+'_mushroom',air,
        blocks_allowed(floor,[0,-1,0]),2)
biome['features'][3]+=[ident('underworld_dungeon'),ident('mid_underworld_dungeon'),ident('upper_underworld_dungeon'),ident('high_underworld_dungeon')]
biome['features'][6]+=[ident('mantle')]
for k in ('add_underworld_dungeon','add_mantle'):
    (p/'pack'/(data('neoforge/biome_modifier/'+k)+'.json')).unlink(missing_ok=True)

# Structures. MITE: Modern's port adds vanilla Trial Chambers inside the stone
# cave band and Ancient Cities in the lower deepslate layer; both are jigsaw
# structures whose pools/templates live in the vanilla data pack. Only the
# placement, biome selector and start height are ours.
put(data('tags/worldgen/biome/has_structure/underworld_trial_chambers'),{'replace':False,'values':['mite:underworld_caverns']})
put(data('tags/worldgen/biome/has_structure/underworld_ancient_city'),{'replace':False,'values':['mite:underworld_caverns']})
clear_overrides={cat:{'bounding_box':'piece','spawns':[]} for cat in (
    'ambient','axolotls','creature','misc','monster','underground_water_creature','water_ambient','water_creature')}
put(data('worldgen/structure/underworld_trial_chambers'),{
    'type':'minecraft:jigsaw','biomes':'#mite:has_structure/underworld_trial_chambers',
    'dimension_padding':{'bottom':10,'top':10},'liquid_settings':'ignore_waterlogging',
    'max_distance_from_center':116,'size':20,'step':'underground_structures',
    'terrain_adaptation':'encapsulate','use_expansion_hack':False,
    'start_height':{'type':'minecraft:uniform','min_inclusive':{'absolute':168},'max_inclusive':{'absolute':232}},
    'start_pool':'minecraft:trial_chambers/chamber/end','spawn_overrides':clear_overrides,
    'pool_aliases':[
      {'type':'minecraft:random_group','groups':[
        {'weight':1,'data':[
          {'type':'minecraft:direct','alias':'minecraft:trial_chambers/spawner/contents/ranged','target':'minecraft:trial_chambers/spawner/ranged/skeleton'},
          {'type':'minecraft:direct','alias':'minecraft:trial_chambers/spawner/contents/slow_ranged','target':'minecraft:trial_chambers/spawner/slow_ranged/skeleton'}]},
        {'weight':1,'data':[
          {'type':'minecraft:direct','alias':'minecraft:trial_chambers/spawner/contents/ranged','target':'minecraft:trial_chambers/spawner/ranged/stray'},
          {'type':'minecraft:direct','alias':'minecraft:trial_chambers/spawner/contents/slow_ranged','target':'minecraft:trial_chambers/spawner/slow_ranged/stray'}]},
        {'weight':1,'data':[
          {'type':'minecraft:direct','alias':'minecraft:trial_chambers/spawner/contents/ranged','target':'minecraft:trial_chambers/spawner/ranged/poison_skeleton'},
          {'type':'minecraft:direct','alias':'minecraft:trial_chambers/spawner/contents/slow_ranged','target':'minecraft:trial_chambers/spawner/slow_ranged/poison_skeleton'}]}]},
      {'type':'minecraft:random','alias':'minecraft:trial_chambers/spawner/contents/melee','targets':[
        {'data':'minecraft:trial_chambers/spawner/melee/zombie','weight':1},
        {'data':'minecraft:trial_chambers/spawner/melee/husk','weight':1},
        {'data':'minecraft:trial_chambers/spawner/melee/spider','weight':1}]},
      {'type':'minecraft:random','alias':'minecraft:trial_chambers/spawner/contents/small_melee','targets':[
        {'data':'minecraft:trial_chambers/spawner/small_melee/slime','weight':1},
        {'data':'minecraft:trial_chambers/spawner/small_melee/cave_spider','weight':1},
        {'data':'minecraft:trial_chambers/spawner/small_melee/silverfish','weight':1},
        {'data':'minecraft:trial_chambers/spawner/small_melee/baby_zombie','weight':1}]},
    ]})
put(data('worldgen/structure/underworld_ancient_city'),{
    'type':'minecraft:jigsaw','biomes':'#mite:has_structure/underworld_ancient_city',
    'max_distance_from_center':116,'size':7,'step':'underground_decoration',
    'terrain_adaptation':'beard_thin','use_expansion_hack':False,
    'start_height':{'type':'minecraft:uniform','min_inclusive':{'absolute':-22},'max_inclusive':{'absolute':-12}},
    'start_jigsaw_name':'minecraft:city_anchor',
    'start_pool':'minecraft:ancient_city/city_center',
    'horizon:enhanced_terrain_adaptation':{'kernel_size':24,'kernel_distance':16,
        'top':'carve','bottom':'bury','rigid_junctions':True,'inflate':True,'padding':{'x':16,'top':18,'bottom':6,'z':16}},
    'spawn_overrides':{cat:{'bounding_box':'full','spawns':[]} for cat in (
        'ambient','axolotls','creature','misc','monster','underground_water_creature','water_ambient','water_creature')}})
put(data('worldgen/structure_set/underworld_trial_chambers'),{'placement':{
    'type':'minecraft:random_spread','salt':94251327,'separation':4,'spacing':12},
    'structures':[{'structure':'mite:underworld_trial_chambers','weight':1}]})
put(data('worldgen/structure_set/underworld_ancient_city'),{'placement':{
    'type':'minecraft:random_spread','salt':20083232,'separation':8,'spacing':32},
    'structures':[{'structure':'mite:underworld_ancient_city','weight':1}]})
put(u,biome)
put('data/minecraft/tags/block/mineable/pickaxe',{'replace':False,'values':ore_names+[ident('mantle')]})
mat=data('horizon/creative_tab/materials'); doc=readloc(mat)
doc['items']+= [o for o in ore_names if (o.split(':')[1].startswith('deepslate_') or o==ident('silver_ore')) and o not in doc['items']]
put(mat,doc)

