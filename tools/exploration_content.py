"""Original small exploration structures and a bounded spider stack.
Uses ordinary size-0 jigsaw pools, not a per-tick world scanner.
"""
import gzip
import json
import struct
from pathlib import Path

def _str(s):
    b=s.encode('utf-8')
    return struct.pack('>H',len(b))+b

class Short(int):
    pass

def _tag(v):
    if isinstance(v,str): return 8,_str(v)
    if isinstance(v,Short): return 2,struct.pack('>h',v)
    if isinstance(v,int): return 3,struct.pack('>i',v)
    if isinstance(v,dict):
        data=b''
        for k,val in v.items():
            t,p=_tag(val)
            data+=bytes([t])+_str(k)+p
        return 10,data+b'\0'
    if isinstance(v,list):
        tags=[_tag(i) for i in v]
        kind=tags[0][0] if tags else 10
        assert all(t==kind for t,_ in tags)
        return 9,bytes([kind])+struct.pack('>i',len(tags))+b''.join(p for _,p in tags)
    raise TypeError(v)

class Template:
    def __init__(self,size):
        self.size=size
        self.blocks={}
    def block(self,x,y,z,name,props=None,nbt=None):
        assert all(0<=v<n for v,n in zip((x,y,z),self.size))
        state={'Name':'minecraft:'+name}
        if props: state['Properties']=props
        self.blocks[x,y,z]=(state,nbt)
    def box(self,x0,y0,z0,x1,y1,z1,name):
        for x in range(x0,x1+1):
            for z in range(z0,z1+1):
                for y in range(y0,y1+1): self.block(x,y,z,name)
    def chest(self,x,y,z,table):
        self.block(x,y,z,'chest',{'facing':'south','type':'single','waterlogged':'false'},
                   {'id':'minecraft:chest','LootTable':'mite:chests/'+table})
    def nbt(self):
        palette=[]
        blocks=[]
        for pos,(state,nbt) in sorted(self.blocks.items(), key=lambda row:(row[0][1],row[0][0],row[0][2])):
            if state not in palette: palette.append(state)
            row={'pos':list(pos),'state':palette.index(state)}
            if nbt is not None:row['nbt']=nbt
            blocks.append(row)
        _,payload=_tag({'DataVersion':4189,'size':list(self.size),'palette':palette,'blocks':blocks,'entities':[]})
        return gzip.compress(b'\x0a\0\0'+payload,mtime=0)

def camp():
    t=Template((9,6,9))
    t.box(0,0,0,8,0,8,'gravel')
    t.box(1,0,1,7,0,5,'cobblestone')
    t.box(1,1,1,7,3,5,'air')
    for x in range(1,8):
        for z in range(1,6):
            if x in (1,7) or z==1:
                t.block(x,1,z,'cobblestone')
                if (x+z)%3:t.block(x,2,z,'mossy_cobblestone')
            if (x+2*z)%5!=0:t.block(x,4,z,'spruce_planks')
    for x,z in [(1,1),(7,1),(1,5),(7,5)]:
        for y in range(1,4):t.block(x,y,z,'spruce_log',{'axis':'y'})
    t.chest(3,1,2,'lost_camp')
    t.block(5,1,2,'crafting_table')
    t.block(4,1,7,'campfire',{'facing':'north','lit':'false','signal_fire':'false','waterlogged':'false'})
    return t

def tower():
    t=Template((7,11,7))
    t.box(0,0,0,6,0,6,'cobblestone')
    t.box(1,1,1,5,9,5,'air')
    for y in range(1,10):
        for x in range(7):
            for z in range(7):
                if x not in (0,6) and z not in (0,6):continue
                if z==0 and x==3 and y<=2:continue
                if y in (4,7) and (x,z) in [(3,0),(3,6),(0,3),(6,3)]:continue
                if y>=8 and (x*3+z+y)%4==0:continue
                t.block(x,y,z,'mossy_stone_bricks' if (x+z+y)%5==0 else 'stone_bricks')
    t.box(1,5,1,5,5,5,'spruce_planks')
    t.block(1,5,3,'air')
    for y in range(1,6):t.block(1,y,3,'ladder',{'facing':'east','waterlogged':'false'})
    t.chest(4,6,4,'broken_watchtower')
    t.block(2,6,4,'torch')
    return t

def nest():
    t=Template((11,9,11))
    t.box(0,0,0,10,8,10,'deepslate_bricks')
    t.box(1,1,1,9,7,9,'air')
    t.box(4,1,0,6,4,1,'air')
    for x in range(1,10):
        for z in range(1,10):
            if (x*7+z*11)%9==0:t.block(x,0,z,'mossy_cobblestone')
            if (x*13+z*3)%8==0:t.block(x,7,z,'cobweb')
            if (x in (1,9) or z in (1,9)) and (x+z)%3==0:t.block(x,2,z,'cobweb')
    t.block(5,1,5,'spawner',nbt={'id':'minecraft:mob_spawner',
        'SpawnData':{'entity':{'id':'mite:spider_chain'}},
        'Delay':Short(80),'MinSpawnDelay':Short(800),'MaxSpawnDelay':Short(1600),'SpawnCount':Short(1),
        'MaxNearbyEntities':Short(2),'RequiredPlayerRange':Short(16),'SpawnRange':Short(3)})
    t.chest(2,1,8,'silk_nest')
    t.chest(8,1,8,'silk_nest')
    return t

STRUCTURES={
    'lost_camp':(camp, ['minecraft:plains','minecraft:forest','minecraft:birch_forest','minecraft:taiga','minecraft:meadow'], 36, 12, 7215990, True,
                 [('string',3),('flint',4),('bone',3),('copper_nugget',1)]),
    'broken_watchtower':(tower, ['minecraft:plains','minecraft:forest','minecraft:birch_forest','minecraft:taiga','minecraft:meadow'], 48, 16, 7215991, True,
                 [('arrow',5),('coal',4),('iron_nugget',2),('string',4)]),
    'silk_nest':(nest, 'mite:underworld_caverns', 26, 9, 7215992, False,
                 [('string',8),('spider_eye',4),('coal',3),('iron_nugget',2)]),
}
def generate_structures(root):
    base=root/'data/mite'
    def write(path,value):
        f=base/(path+'.json'); f.parent.mkdir(parents=True,exist_ok=True)
        f.write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n')
    for key,(create,biomes,spacing,separation,salt,surface,loot) in STRUCTURES.items():
        tpl=base/'structure'/(key+'.nbt')
        tpl.parent.mkdir(parents=True,exist_ok=True)
        tpl.write_bytes(create().nbt())
        write('worldgen/template_pool/'+key,{'fallback':'minecraft:empty','elements':[{
            'weight':1,'element':{'element_type':'minecraft:single_pool_element',
            'location':'mite:'+key,'processors':'minecraft:empty','projection':'rigid'}}]})
        config={'type':'minecraft:jigsaw','biomes':biomes,'step':'surface_structures' if surface else 'underground_structures',
            'terrain_adaptation':'beard_thin' if surface else 'encapsulate',
            'start_pool':'mite:'+key,'size':0,'max_distance_from_center':16,
            'use_expansion_hack':False,'spawn_overrides':{},
            'start_height':{'absolute':0} if surface else {'type':'minecraft:uniform',
                'min_inclusive':{'absolute':140},'max_inclusive':{'absolute':200}}}
        if surface: config['project_start_to_heightmap']='WORLD_SURFACE_WG'
        write('worldgen/structure/'+key,config)
        write('worldgen/structure_set/'+key,{'placement':{'type':'minecraft:random_spread',
            'spacing':spacing,'separation':separation,'salt':salt},
            'structures':[{'structure':'mite:'+key,'weight':1}]})
        entries=[{'type':'minecraft:item','name':('mite:' if name=='copper_nugget' else 'minecraft:')+name,'weight':weight} for name,weight in loot]
        write('loot_table/chests/'+key,{'type':'minecraft:chest','random_sequence':'mite:chests/'+key,
            'pools':[{'rolls':{'type':'minecraft:uniform','min':2,'max':4},'entries':entries}]})
    # Reuse the native spider model without a second texture or custom renderer.
    write('horizon/entity_type/spider_chain',{'template':'minecraft:spider','attributes':{
        'minecraft:max_health':22,'minecraft:attack_damage':4,'minecraft:movement_speed':0.27,
        'minecraft:follow_range':32}})
    write('loot_table/entities/spider_chain',{'type':'minecraft:entity','random_sequence':'mite:entities/spider_chain',
        'pools':[{'rolls':1,'entries':[{'type':'minecraft:item','name':'minecraft:string'}]}]})
    for lang,name in [('zh_cn','蜘蛛串'),('en_us','Spider Stack')]:
        f=root/'assets/mite/lang'/(lang+'.json')
        values=json.loads(f.read_text());values['entity.mite.spider_chain']=name
        f.write_text(json.dumps(values,ensure_ascii=False,indent=2)+'\n')
    f=base/'worldgen/biome/underworld_caverns.json'
    data=json.loads(f.read_text());spawns=data['attributes']['minecraft:gameplay/natural_mob_spawns']['spawns_by_category']['monster']
    if not any(row['type']=='mite:spider_chain' for row in spawns):
        spawns.append({'type':'mite:spider_chain','weight':2,'count':1})
    f.write_text(json.dumps(data,ensure_ascii=False,indent=2)+'\n')

if __name__=='__main__':
    generate_structures(Path(__file__).resolve().parents[1]/'pack')
