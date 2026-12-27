# Executed inside content.py after the original 12 variants are declared.
from extra_mob_data import EXTRA,FORMS,BOSS,SPHERES
from original_mob_models import humanoid,ancient_dragon,bat_r196,fire_elemental
from PIL import Image
extra_eggs={row[0]:row[-1] for row in EXTRA}
modelled={'invisible_stalker','fire_elemental','earth_elemental','clay_golem',BOSS[0],*(q[0] for q in FORMS)}
# The husk's texture is hard-coded. Skeleton exposes the type's texture;
# these carriers are set up for melee without ever receiving a vanilla bow.
rows=[(*[r[0],('skeleton' if r[0] in modelled else r[1])],*r[2:-1]) for r in EXTRA]
forms=[(k,'skeleton','earth_elemental/'+skin,zh,en,30,.2,6 if k.startswith('clay_') else 12,20) for k,skin,zh,en,_ in FORMS]
boss=(BOSS[0],'skeleton',*BOSS[2:])
all_extra=rows+forms+[boss]
variants.extend(all_extra)
# Community continuation (MITE-ITE v2.0.30) additions. Boss-class mobs
# (annihilation skeleton, wandering witch curses, time lords) are left out.
# Only the plain variants are ported: zombie lords, wandering witch, compressed skeleton.
NEW_ROWS=[
 ('zombie_lord','zombie','zombie_lord','僵尸领主','Zombie Lord',42,.28,12,40),
 ('zombie_pigman_lord','zombie','zombie_pigman_lord','僵尸猪人领主','Zombie Pigman Lord',42,.28,12,40),
 ('wandering_witch','witch','wandering_witch','流浪女巫','Wandering Witch',67,.28,None,40),
 ('compressed_skeleton','skeleton','skeleton/longdead','压缩骷髅','Compressed Skeleton',None,None,None,40),
]
variants.extend(NEW_ROWS)
new_mobs={row[0] for row in NEW_ROWS}
# These keep their carrier's vanilla renderer: no explicit texture override.
no_texture={'compressed_skeleton'}
original_body=ident('elemental#main')
dragon_body=ident('ancient_dragon#main')
bat_body=ident('r196_bat#main')
fire_body=ident('r196_fire_elemental#main')
bat_types={'vampire_bat','giant_vampire_bat','nightwing'}
put(data('horizon_entity_model/mite_original'),{
 original_body:humanoid(),
 bat_body:bat_r196(),
 fire_body:fire_elemental(),
 dragon_body:ancient_dragon((r196/'models/ModelAncientDragon.java').read_text())})

def add_extra_row(k,value):
    if k in no_texture:
        # Zombie/husk, zombified piglin and skeleton species render their own
        # vanilla skin; an empty override would request a missing sprite.
        value.pop('texture',None)
    if k in ('zombie_lord','zombie_pigman_lord'):
        value['fire_immune']=True
    if k in bat_types:
        value['model']=bat_body
        value['animation']={'parts':[
            {'name':'r196_body','axis':'x','base':.7853982,'frequency':.1,'amplitude':.15,'phase':1.5707963},
            *({'name':'r196_'+side+'_'+part,'axis':'y','frequency':1.3,
                'amplitude':amp,'phase':1.5707963 if side=='right' else -1.5707963}
              for side in ('right','left') for part,amp in [('wing',.7853982),('tip',.3926991)])]}
    if k in modelled:
        value['model']=dragon_body if k==BOSS[0] else fire_body if k=='fire_elemental' else original_body
        value['sounds']={'ambient':'none','step':'none'}
        if k == BOSS[0]:
            value['shadow_radius']=3.
            value['attributes']['minecraft:scale']=2.25
            value['animation']={'parts':[
                {'name':name,'base':.75 if 'Leg' in name else -1.0, 'frequency':.6662,
                 'phase':(0 if name.startswith('right') else 3.14159265),'amplitude':1.4 if 'Leg' in name else .28,
                 'use_walk':True} for name in ('rightLeg','leftLeg','leftArm','rightArm')]}
        elif k=='fire_elemental':
            value['animation']={'parts':[{'name':f'flame_{i}','axis':'y','frequency':.23,'amplitude':.18,'phase':i*1.7} for i in range(3)]}
        else:
            value['animation']={'parts':[{'name':x,'base':-1.57,'swing':1.2}
                                        for x in ('left_arm','right_arm')]}
    if k in {'fire_elemental','hellhound','nightwing','netherspawn','invisible_stalker',BOSS[0]} or (
        k in modelled and k!='earth_elemental_wood'):
        value['fire_immune']=True
    if k in ('dire_wolf','giant_vampire_bat'):
        value['attributes']['minecraft:scale']=1.1 if k=='dire_wolf' else 1.75
    sounds={'hellhound':'hellhound','invisible_stalker':'invisiblestalker'}
    if k in sounds:
        value.setdefault('sounds',{}).update({s:ident('mob.'+sounds[k]+'.'+s) for s in ('ambient','hurt','death')})
    # 受击/死亡音效按族群区分（原版 sound event id）。
    def vsnd(base,ambient=True):
        d={s:f'minecraft:entity.{base}.{s}' for s in ('hurt','death')}
        if ambient:d['ambient']=f'minecraft:entity.{base}.ambient'
        return d
    if k in ('earth_elemental','clay_golem','clay_golem_hardened') or k.startswith('earth_elemental_'):
        value.setdefault('sounds',{}).update({'hurt':'minecraft:entity.iron_golem.hurt','death':'minecraft:entity.iron_golem.death','ambient':'none'})
    elif k=='fire_elemental':
        value.setdefault('sounds',{}).update(vsnd('blaze'))
    elif k in ('revenant',): value.setdefault('sounds',{}).update(vsnd('zombie'))
    elif k in ('ghoul',): value.setdefault('sounds',{}).update(vsnd('husk'))
    elif k in ('wight',): value.setdefault('sounds',{}).update(vsnd('drowned'))
    elif k in ('shadow',): value.setdefault('sounds',{}).update(vsnd('zombie_villager'))
    elif k=='zombie_lord': value.setdefault('sounds',{}).update(vsnd('zombie'))
    elif k=='zombie_pigman_lord': value.setdefault('sounds',{}).update(vsnd('zombified_piglin'))
    elif k in ('longdead','compressed_skeleton'): value.setdefault('sounds',{}).update(vsnd('skeleton'))
    elif k=='longdead_guardian': value.setdefault('sounds',{}).update(vsnd('stray'))
    elif k in ('bone_lord','ancient_bone_lord'): value.setdefault('sounds',{}).update(vsnd('wither_skeleton'))

def finish_extra_assets():
    # R196 draws several monster eyes (and magma cracks) as a separate glow
    # layer over textures whose base pixels are transparent. Composite those
    # glow layers back into the single modern entity texture.
    glow_jobs=[
        ('entity/hellhound','entity/hellhound/hellhound_glow'),
        ('entity/nightwing','entity/bat/nightwing_glow'),
        ('entity/vampire_bat','entity/bat/vampire_glow'),
        ('entity/giant_vampire_bat','entity/bat/vampire_glow'),
        ('entity/black_widow_spider','entity/spider/black_widow_glow'),
    ]
    for base,glow in glow_jobs:
        bi=p/'pack'/asset('textures/'+base+'.png')
        gi=r196/(glow+'.png')
        if bi.exists() and gi.exists():
            Image.alpha_composite(Image.open(bi).convert('RGBA'),Image.open(gi).convert('RGBA')).save(bi)
    for bi in sorted((p/'pack'/asset('textures/entity')).glob('earth_elemental*.png')) + sorted((p/'pack'/asset('textures/entity')).glob('clay_golem*.png')):
        glow='earth_elemental/earth_elemental_magma_glow' if '_magma' in bi.stem else 'earth_elemental/earth_elemental_glow'
        gi=r196/(glow+'.png')
        if gi.exists():
            Image.alpha_composite(Image.open(bi).convert('RGBA'),Image.open(gi).convert('RGBA')).save(bi)
    # The carriers that keep their vanilla renderer got a copied placeholder
    # from the shared loop; drop it so the pack only ships used sprites.
    for k in no_texture:
        f=p/'pack'/asset('textures/entity/'+k+'.png')
        if f.exists():f.unlink()
    # The legacy Revenant PNG has an empty lower half: the old biped mirrored
    # one set of limbs. Repack the exact same pixels into modern left-limb UVs.
    rv=p/'pack'/asset('textures/entity/revenant.png')
    image=Image.open(rv).convert('RGBA')
    if image.crop((0,32,64,64)).getchannel('A').getbbox() is None:
        mirror=Image.Transpose.FLIP_LEFT_RIGHT
        for src,dst in [
            # right leg -> left leg (swap the two lateral faces as well)
            ((4,16,8,20),(20,48)),((8,16,12,20),(24,48)),
            ((8,20,12,32),(16,52)),((4,20,8,32),(20,52)),
            ((0,20,4,32),(24,52)),((12,20,16,32),(28,52)),
            # right arm -> left arm
            ((44,16,48,20),(36,48)),((48,16,52,20),(40,48)),
            ((48,20,52,32),(32,52)),((44,20,48,32),(36,52)),
            ((40,20,44,32),(40,52)),((52,20,56,32),(44,52)),
        ]:
            image.paste(image.crop(src).transpose(mirror),dst)
        image.save(rv)
    # R196 humanoid sheets leave the eye pixels transparent (the old renderer
    # drew a separate opaque face layer). Modern rendering shows the inside of
    # the head, so fill transparent eye pixels with dark opaque ink.
    for tex in ['revenant','longdead_guardian','bone_lord','ancient_bone_lord',
                'clay_golem','clay_golem_hardened','earth_elemental','earth_elemental_wood',
                'earth_elemental_stone','earth_elemental_stone_magma','earth_elemental_obsidian',
                'earth_elemental_obsidian_magma','earth_elemental_netherrack','earth_elemental_netherrack_magma',
                'earth_elemental_end_stone','earth_elemental_end_stone_magma']:
        fp=p/'pack'/asset('textures/entity/'+tex+'.png')
        if not fp.exists(): continue
        im=Image.open(fp).convert('RGBA')
        changed=False
        for (ex,ey) in [(9,12),(10,12),(13,12),(14,12)]:
            r,g,b,a=im.getpixel((ex,ey))
            if a==0:
                im.putpixel((ex,ey),(24,20,20,255) if r==g==b==0 else (r,g,b,255))
                changed=True
        if changed: im.save(fp)
    # 强力僵尸/骷髅变种：红色眼睛（覆盖头部正面四个眼睛像素）。
    for tex in ['revenant','longdead_guardian','bone_lord','ancient_bone_lord','zombie_lord','zombie_pigman_lord']:
        fp=p/'pack'/asset('textures/entity/'+tex+'.png')
        if not fp.exists(): continue
        im=Image.open(fp).convert('RGBA')
        for (ex,ey) in [(9,12),(10,12),(13,12),(14,12)]:
            im.putpixel((ex,ey),(210,24,24,255))
        im.save(fp)
    # Direct extract of the first vanilla 1.6.4 fire frame, as the old engine
    # applied fire over a fully transparent original Fire Elemental texture.
    exact_tex('entity/fire_layer_0','entity/fire_elemental')
    path=p/'pack'/asset('textures/entity/invisible_stalker.png')
    original=Image.open(path).convert('RGBA')
    # 真隐身：整张贴图完全透明，模型不再留下任何轮廓（配合渲染钩子取消绘制）。
    original=Image.new('RGBA',original.size,(0,0,0,0))
    original.save(path)
    src=r196/'sound/imported/mob'
    sounds={}
    for mob in ('hellhound','invisiblestalker'):
        for key,globpat in [('ambient','say*'),('hurt','hurt*'),('death','death'),('breath','breath')]:
            files=sorted(src.joinpath(mob).glob(globpat+'.ogg'))
            if not files:continue
            names=[]
            for file in files:
                name=f'mob/{mob}/{file.stem}'
                d=p/'pack'/asset('sounds/'+name+'.ogg')
                d.parent.mkdir(parents=True,exist_ok=True)
                shutil.copyfile(file,d);names.append(ident(name))
            sounds['mob.'+mob+'.'+key]={'sounds':names}
    put(asset('sounds'),sounds)

def add_sphere_items():
    # Nightwing's R196 resistance specifically checks the silver material.
    # Restore the original silver sword and its ingot pattern as a counter.
    sword='silver_sword'
    put(data('horizon/item/'+sword),{'template':'minecraft:iron_sword'})
    exact_tex('items/tools/'+sword,'item/'+sword);dedicated_item(sword,True)
    recipe(sword,sword,pat=['I','I','S'],mapping={'I':ident('silver_ingot'),'S':'minecraft:stick'})
    for lang,name in [('zh_cn','银剑'),('en_us','Silver Sword')]:
        f=asset('lang/'+lang)
        d=json.loads((p/'pack'/(f+'.json')).read_text());d[f'item.{ns}.{sword}']=name;put(f,d)
    for mob,(skin,zh,en) in SPHERES.items():
        k=mob+'_sphere'
        put(data('horizon/item/'+k),{'template':'minecraft:slime_ball'})
        dedicated_item(k);exact_tex('items/gelatinous_sphere/'+skin,'item/'+k)
        m=data('horizon/creative_tab/materials')
        tab=json.loads((p/'pack'/(m+'.json')).read_text())
        if ident(k) not in tab['items']:tab['items'].append(ident(k))
        put(m,tab)
        for lang,name in [('zh_cn',zh),('en_us',en)]:
            f=asset('lang/'+lang)
            d=json.loads((p/'pack'/(f+'.json')).read_text())
            d[f'item.{ns}.{k}']=name
            put(f,d)
