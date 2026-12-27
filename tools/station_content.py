# Original R196 BlockWorkbench/RecipesMITE and BlockFurnace*; B0.3.13 adds
# vibranium. Preserve placed IDs; stage variants have their own placeable IDs.
from PIL import Image
station_names={}
benches=[
 ('flint','燧石','Flint','minecraft:flint',1),
 ('copper','铜','Copper','minecraft:copper_ingot',2),
 ('silver','银','Silver',ident('silver_ingot'),3),
 ('gold','金','Gold','minecraft:gold_ingot',4),
 ('iron','铁','Iron','minecraft:iron_ingot',5),
 ('ancient_metal','远古金属','Ancient Metal',ident('ancient_metal_ingot'),6),
 ('mithril','秘银','Mithril',ident('mithril_ingot'),7),
 ('adamantium','艾德曼','Adamantium',ident('adamantium_ingot'),8),
]
# The R196 metal benches share their top art. Color the tray and add
# material inlays to make tiers identifiable in a hotbar and from overhead.
bench_colors={
 'flint':((93,102,108),(166,172,173)),
 'copper':((164,86,47),(236,155,92)), 'silver':((123,143,154),(214,236,243)),
 'gold':((177,125,32),(254,210,81)), 'iron':((103,101,101),(184,178,173)),
 'ancient_metal':((86,117,79),(168,189,109)), 'mithril':((31,122,145),(93,228,242)),
 'adamantium':((117,49,108),(232,129,195)), 'vibranium':((59,73,163),(133,162,247)),
}
def bench_finish(path,m,face):
    img=Image.open(path).convert('RGBA')
    assert img.size==(16,16)
    mid,highlight=bench_colors[m]
    for y in range(16):
        for x in range(16):
            rr,g,b,a=img.getpixel((x,y))
            if not a:continue
            if face=='top':
                # Preserve the grid's luminance; distinguish the entire top face.
                lum=(rr*3+g*6+b)/10
                c=tuple(round(min(255,v*lum/127)) for v in mid)
                img.putpixel((x,y),(*c,a))
            if (face=='top' and (x,y) in {(1,1),(2,1),(1,2),(14,1),(13,1),(14,2),(1,14),(2,14),(1,13),(14,14),(13,14),(14,13)}) or (
                    face in ('front','side') and y in (1,2,3) and x in (1,2,13,14)):
                img.putpixel((x,y),(*(highlight if y in (1,13) else mid),255))
    img.save(path)
for m,zh,en,ingot,rank in benches:
    k='workbench_'+m
    # The flint tool variant in 1.6.4 uses a log base; metal tables use a
    # neutral table top with their original side/front tool art.
    if m=='flint':
        exact_tex(f'blocks/crafting_table/{m}/top',f'block/{k}_top')
        exact_tex('blocks/log_oak',f'block/{k}_side')
        exact_tex('blocks/log_oak_top',f'block/{k}_bottom')
        front=ident('block/'+k+'_side')
    else:
        for face in ('front','side'):
            exact_tex(f'blocks/crafting_table/{m}/{face}',f'block/{k}_{face}')
        exact_tex('blocks/crafting_table_top',f'block/{k}_top')
        exact_tex('blocks/log_oak_top',f'block/{k}_bottom')
        front=ident('block/'+k+'_front')
    for face in ('top','side') if m=='flint' else ('top','side','front'):
        bench_finish(p/'pack'/asset(f'textures/block/{k}_{face}.png'),m,face)
    model=explicit_table(k,ident('block/'+k+'_top'),ident('block/'+k+'_side'),ident('block/'+k+'_bottom'),front)
    placeable(k,'crafting_table',model)
    self_drop(k)
    put(data('horizon/menu/'+k),{'slots':10,'data_slots':1})
    station_names[k]=(zh+'工作台',en+' Workbench')

# 0.4.26 workbench progression: 线 + 木棍 + 核心材料 + 原木/上一级工作台。
# 燧石台用原木；之后每级把燧石换为该级材料、原木换为上一级工作台。
# 黑曜石没有工作台（工具由铁工作台解锁），因此升级链直接铁→远古金属。
bench_chain=[
    ('workbench_flint','workbench_flint','minecraft:flint','#minecraft:logs'),
    ('workbench_copper','workbench_copper','minecraft:copper_ingot','mite:workbench_flint'),
    ('workbench_silver','workbench_silver',ident('silver_ingot'),'mite:workbench_copper'),
    ('workbench_gold','workbench_gold','minecraft:gold_ingot','mite:workbench_silver'),
    ('workbench_iron','workbench_iron','minecraft:iron_ingot','mite:workbench_gold'),
    ('workbench_ancient_metal','workbench_ancient_metal',ident('ancient_metal_ingot'),'mite:workbench_iron'),
    ('workbench_mithril','workbench_mithril',ident('mithril_ingot'),'mite:workbench_ancient_metal'),
    ('workbench_adamantium','workbench_adamantium',ident('adamantium_ingot'),'mite:workbench_mithril'),
    ('vibranium_workbench','timed_workbench',ident('vibranium'),'mite:workbench_adamantium'),
]
for recipe_name,result,core,base in bench_chain:
    recipe(recipe_name,result,pat=['AB','CD'],mapping={
        'A':'minecraft:string','B':'minecraft:stick','C':core,'D':base})
# 删除早期脚本留下的重复燧石台配方文件（timed_workbench 是振金台的旧方块 ID）。
(p/'pack'/(data('recipe/timed_workbench')+'.json')).unlink(missing_ok=True)
# 0.4.26: 黑曜石工作台已移除；清理旧版本生成的方块/物品/菜单/贴图/配方残留。
for _old in [
    'assets/mite/blockstates/workbench_obsidian.json',
    'assets/mite/items/workbench_obsidian.json',
    'assets/mite/models/block/workbench_obsidian.json',
    'assets/mite/textures/block/workbench_obsidian_top.png',
    'assets/mite/textures/block/workbench_obsidian_side.png',
    'assets/mite/textures/block/workbench_obsidian_bottom.png',
    'data/mite/horizon/block/workbench_obsidian.json',
    'data/mite/horizon/item/workbench_obsidian.json',
    'data/mite/horizon/menu/workbench_obsidian.json',
    'data/mite/loot_table/blocks/workbench_obsidian.json',
    'data/mite/recipe/workbench_obsidian.json',
    'data/mite/advancement/recipes/misc/workbench_obsidian.json',
]: (p/'pack'/_old).unlink(missing_ok=True)

# Reuse true B0.3.13 side/front artwork, but keep wood, top and trim in the
# same blue steel ramp. The top uses the original table's visible grid, not
# a solid storage block face. No random pixels or new models.
def vib_ramp(img):
    ramp=((17,25,45),(32,48,76),(57,81,119),(96,133,173),(163,199,223))
    out=img.convert('RGBA')
    for y in range(out.height):
        for x in range(out.width):
            r,g,b,a=out.getpixel((x,y))
            v=min(3.999,max(0,((r*3+g*5+b*2)/10)/255*4))
            i=int(v);t=v-i
            c=tuple(round(ramp[i][j]*(1-t)+ramp[i+1][j]*t) for j in range(3))
            out.putpixel((x,y),(*c,a))
    return out
for face in ('front','side'):
    path=p/'pack'/asset(f'textures/block/timed_workbench_{face}.png')
    vib_ramp(Image.open(path)).save(path)
top=p/'pack'/asset('textures/block/timed_workbench_top.png')
vib_ramp(Image.open(r196/'blocks/crafting_table_top.png')).save(top)
for face in ('top','side','front'):
    bench_finish(p/'pack'/asset(f'textures/block/timed_workbench_{face}.png'),'vibranium',face)
# Old placed vibranium tables keep the timed_workbench block ID.
station_names['timed_workbench']=('振金工作台','Vibranium Workbench')
put(data('horizon/menu/timed_workbench'),{'slots':10,'data_slots':1})

furnaces=[
    ('clay','黏土炉','Clay Oven','minecraft:clay',1,0.6),
    ('hardened_clay','陶瓦炉','Hardened Clay Oven','minecraft:terracotta',1,0.9),
    ('sandstone','砂岩炉','Sandstone Oven','minecraft:sandstone',1,0.8),
    ('cobblestone','圆石熔炉','Cobblestone Furnace','minecraft:furnace',2,3.5),
    ('obsidian','黑曜石熔炉','Obsidian Furnace','minecraft:obsidian',3,8.0),
]
for m,zh,en,material,heat,hardness in furnaces:
    k='furnace_'+m
    put(data('horizon/block/'+k),{'template':'minecraft:furnace','properties':{'hardness':hardness},'item':True})
    for face in ('side','top','front_off','front_on'):
        exact_tex(f'blocks/furnace/{m}/{face}',f'block/{k}_{face}')
    for suffix,front in [('', 'front_off'),('_lit','front_on')]:
        put(asset('models/block/'+k+suffix),{'parent':'minecraft:block/orientable',
            'textures':{f:ident('block/'+k+'_'+(front if f=='front' else f)) for f in ('top','side','front')}})
    put(asset('blockstates/'+k),{'variants':{
        f'facing={facing},lit={lit}':{'model':ident('block/'+k+('_lit' if lit=='true' else '')),**({'y':angle} if angle else {})}
        for facing,angle in [('north',0),('east',90),('south',180),('west',270)] for lit in ('false','true')}})
    put(asset('items/'+k),{'model':{'type':'minecraft:model','model':ident('block/'+k)}})
    self_drop(k)
    put(data('horizon/menu/'+k),{'slots':3,'data_slots':3})
    if m=='cobblestone':
        recipe(k,k,ingredients=[material])
    else:
        recipe(k,k,pat=['MM','MM'] if m=='clay' else ['MMM','M M','MMM'],mapping={'M':material})
    station_names[k]=(zh,en)
# Match R196's eight-block ring, retain former upgrade recipe as compatible.
recipe('furnace_netherrack_ring','furnace_netherrack',pat=['NNN','N N','NNN'],mapping={'N':'minecraft:netherrack'})
station_names['furnace_netherrack']=('下界岩熔炉','Netherrack Furnace')
station_names['furnace_vibranium']=('振金熔炉','Vibranium Furnace')
# 四级/五级熔炉同样需要菜单声明，否则 open_menu 找不到菜单，右键打不开。
for k in ('furnace_netherrack','furnace_vibranium'):
    put(data('horizon/menu/'+k),{'slots':3,'data_slots':3})
station_names['disassembly_table']=('贝爷拆解台','MITE Disassembly Table')

# Merge armour and equipment without duplicating any registered item. The
# redstone block was a stack on the requested old variant page: move it,
# preserving its actual Minecraft ID.
def tabfile(k):return data('horizon/creative_tab/'+k)
def readgen(k):return json.loads((p/'pack'/(k+'.json')).read_text())
cat=readgen(tabfile('catalog'))
tiers=readgen(tabfile('tiers'))
var=readgen(tabfile('variant_armor'))
mat=readgen(tabfile('materials'))
all_stations={ident(k) for k in station_names}
showcase={ident('furnace_vibranium_burning')}
gear=list(dict.fromkeys(tiers['items']+var['items']+[
    i for i in cat['items'] if i.startswith(ident('vibranium_')) or i.startswith(ident('anvil_vibranium'))
]+[ident('flint_hatchet'),ident('flint_pickaxe'),'minecraft:redstone_block']))
gear=[i for i in gear if i not in all_stations|showcase and i!=ident('vibranium_nugget')]
(p/'pack'/(tabfile('variant_armor')+'.json')).unlink(missing_ok=True)
# 振金材料（原“贝爷生存 · 振金材料”整页）并入“贝爷生存 · 移植材料”，
# 不再保留单独的振金材料页。装备页按材质等级与类别排序。
catalog_materials=[i for i in cat['items'] if i not in set(gear)|all_stations|showcase]
other={i for k in ('variant_eggs','enchantments') for i in readgen(tabfile(k))['items']}
mat['items']=list(dict.fromkeys(mat['items']+catalog_materials))
mat['items']=[i for i in mat['items'] if i not in set(gear)|all_stations|showcase|other]
put(tabfile('materials'),mat)
put(tabfile('stations'),{'title':'itemGroup.mite.stations','icon':ident('workbench_flint'),
    'items':[ident(k) for k in station_names]})
(p/'pack'/(tabfile('catalog')+'.json')).unlink(missing_ok=True)
for lang,i in [('zh_cn',0),('en_us',1)]:
    k=asset('lang/'+lang);v=readgen(k)
    v.pop('itemGroup.mite.variant_armor',None)
    v.pop('itemGroup.mite.catalog',None)
    v['itemGroup.mite.tiers']=('贝爷生存 · 装备','MITE · Equipment')[i]
    v['itemGroup.mite.stations']=('贝爷生存 · 工作台与熔炉','MITE · Workbenches & Furnaces')[i]
    v[f'item.{ns}.flint_pickaxe']=('燧石镐（移植补充）','Flint Pickaxe (Port Addition)')[i]
    v.update({f'block.{ns}.{k}':l[i] for k,l in station_names.items()})
    put(k,v)

# 装备等级顺序：燧石 → 铜 → 锈铁 → 铁 → 银 → 黑曜石 → 远古金属 → 秘银 → 艾德曼 → 振金。
# 同级内先武器/工具，再四件护甲，再锁链与铁砧。
_gear_tiers=[
    ('flint',('flint_',)),
    ('copper',('copper_','anvil_copper')),
    ('rusted_iron',('rusted_iron_',)),
    ('iron',('iron_','anvil_iron')),
    ('silver',('silver_',)),
    ('obsidian',('obsidian_',)),
    ('ancient_metal',('ancient_metal_chainmail_','ancient_metal_','anvil_ancient_metal')),
    ('mithril',('mithril_','anvil_mithril')),
    ('adamantium',('adamantium_','anvil_adamantium')),
    ('vibranium',('vibranium_','anvil_vibranium')),
]
_gear_kind_order=['bow','sword','battle_axe','war_hammer','dagger','knife',
    'pickaxe','axe','shovel','hoe','mattock','hatchet','scythe','shears',
    'helmet','chestplate','leggings','boots','chain','anvil']
def _gear_key(item):
    if item=='minecraft:shears':return (3,0,13,'',item)
    if item=='minecraft:redstone_block':return (99,0,99,'',item)
    name=item.split(':',1)[-1]
    for ti,(tier,patterns) in enumerate(_gear_tiers):
        for pat in patterns:
            if name.startswith(pat):
                suffix=name
                if pat.startswith('anvil_'):
                    kind='anvil';tail=''
                else:
                    tail=name[len(pat):]
                    kind=tail.rsplit('_',1)[0] if tail.endswith(('helmet','chestplate','leggings','boots')) else tail
                    if kind.startswith(('ancient_metal_','chainmail_')):
                        kind=kind.rsplit('_',1)[-1]
                # 同级内：武器/工具 → 板甲四件 → 锁甲四件 → 锁链 → 铁砧。
                if kind=='anvil':variant=2
                elif kind in ('helmet','chestplate','leggings','boots'):
                    variant=2 if pat=='ancient_metal_chainmail_' else 1
                elif kind=='chain':variant=3
                else:variant=0
                ki=_gear_kind_order.index(kind) if kind in _gear_kind_order else len(_gear_kind_order)
                return (ti,variant,ki,tail,item)
    return (98,0,98,'',item)
def sort_gear_by_tier(items):
    # 红石块不再放在装备页，转到移植材料页。
    return sorted([i for i in items if i!='minecraft:redstone_block'],key=_gear_key)
put(tabfile('tiers'),{'title':'itemGroup.mite.tiers','icon':ident('copper_chestplate'),
    'items':sort_gear_by_tier(gear)})
red='minecraft:redstone_block'
mt=readgen(tabfile('materials'));mt['items']=list(dict.fromkeys(mt['items']+[red]));put(tabfile('materials'),mt)

# 防止旧包残留把已移除的黑曜石工作台重新带回创造分页。
for _f in (p/'pack'/data('horizon/creative_tab')).glob('*.json'):
    _doc=json.loads(_f.read_text())
    _new=[i for i in _doc.get('items',[]) if i!=ident('workbench_obsidian')]
    if _new!=_doc.get('items'):
        _doc['items']=_new; put(data('horizon/creative_tab/'+_f.stem),_doc)
