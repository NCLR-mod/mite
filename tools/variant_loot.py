"""Variant death tables, from MITE R196's death methods as retained by B0.3.13.

The target has separate registered entity IDs: it rolls its own loot table
without touching the vanilla template's table, equipment or experience.
"""
from collections import defaultdict
from fractions import Fraction as F
from functools import reduce
from math import lcm

NS='mite'
def mc(k):return 'minecraft:'+k
def own(k):return f'{NS}:{k}'
def t(k,**args):return {'type':mc(k),**args}
def f(k,**args):return {'type':mc(k),**args}
def c(k,**args):return {'type':mc(k),**args}
PLAYER=c('killed_by_player')
ENV=c('inverted',term=PLAYER)
LOOTING=mc('looting')
def entry(k,**args):return t('item',name=k,**args)
def pool(entries,*conditions):return {'rolls':1,'entries':entries,**({'condition':list(conditions)} if conditions else {})}
def level_case(level):
    # Looting 1-3; unexpected larger command levels safely use the III curve.
    return c('random_chance_with_enchanted_bonus',enchantment=LOOTING,
             unenchanted_chance=int(level==0),
             enchanted_chance=t('lookup',values=[int(i==level) for i in (1,2,3)],fallback=int(level==3)))
def bonus_chance(base,first,slope):
    return c('random_chance_with_enchanted_bonus',enchantment=LOOTING,
        unenchanted_chance=base,
        enchanted_chance=t('linear',base=first,per_level_above_first=slope))
def random_chance(p):return c('random_chance',chance=float(p))
def uniform(hi):return {i:F(1,hi+1) for i in range(hi+1)}
def after_cut(v):
    out=defaultdict(F)
    for n,weight in v.items():
        for i,p in uniform(n).items():out[i]+=p*weight
    return out
def mix_empty(v,p):
    out={n:w*p for n,w in v.items()}
    out[0]=out.get(0,F())+(1-p)
    return out
def shift_bonus(v,level):
    out=defaultdict(F)
    for n,weight in v.items():
        for b,p in uniform(level).items():out[n+b]+=p*weight
    return out
def gunpowder_environment(v):
    # tf.s() checks recent player hit. Otherwise each proposed piece rolls 1/3.
    from math import comb
    out=defaultdict(F)
    for n,w in after_cut(v).items():
        for j in range(n+1):out[j]+=w*comb(n,j)*F(1,3)**j*F(2,3)**(n-j)
    return out
def distribution(id,values,*conditions):
    assert sum(values.values())==1
    mul=reduce(lcm,(p.denominator for p in values.values()),1)
    entries=[]
    for n,w in sorted(values.items()):
        if not w:continue
        weight=int(mul*w)
        if n==0:entries.append(t('empty',weight=weight));continue
        functions=[f('set_count',count=n)] if n!=1 else []
        entries.append(entry(id,weight=weight,**({'modifier':functions} if functions else {})))
    return pool(entries,*conditions)

def tables():
    out={}
    # EntityRevenant inherits tw; Wight uses the same nugget set but not the
    # Revenant's denominator 50 (base of 200 from of.getBaseChanceOfRareDrop).
    # The original suppresses rare nuggets on massive falls; no safe fall
    # distance is present in the loot context, so exclude fatal falls.
    without_fall=c('inverted',term=c('damage_source_properties',predicate={
        'tags':[{'id':'#minecraft:is_fall','expected':True}]}))
    for id,denom in [('revenant',50),('wight',200)]:
        out[id]=[pool([entry(mc('rotten_flesh'))],PLAYER,random_chance(F(1,2))),
                 pool([entry(mc('rotten_flesh'))],ENV,random_chance(F(1,4))),
                 pool([entry(x) for x in (own('copper_nugget'),own('silver_nugget'),mc('gold_nugget'),mc('iron_nugget'))],
                      PLAYER,without_fall,bonus_chance(5/denom,7/denom,2/denom))]
    # tr.dropFewItems: 0..2 bones. MITE's visually separate ranged/melee
    # skeleton modes are not stored on modern variants. Fold their original
    # non-Nether spawn odds (1/2 longdead, 3/4 other) into the ammunition roll.
    for id in ('longdead','longdead_guardian','bone_lord','ancient_bone_lord'):
        ancient=id.startswith('longdead')
        arrow=own('ancient_metal_arrow' if ancient else 'rusted_iron_arrow')
        ranged=F(1,2) if ancient else F(3,4)
        rows=[distribution(mc('bone'),uniform(2),PLAYER),distribution(mc('bone'),after_cut(uniform(2)),ENV)]
        for level in range(4):
            for credit in (PLAYER,ENV):
                counts=uniform(1+level)
                if credit==ENV:counts=after_cut(counts)
                if ancient:
                    p=(1-counts[0])*ranged/3
                    counts={0:1-p,1:p}
                else:counts=mix_empty(counts,ranged)
                rows.append(distribution(arrow,counts,credit,level_case(level)))
        out[id]=rows
    # InfernalCreeper.dropFewItems: reroll zero, then apply Looting. getFragParticle
    # is an explosion visual, not an item reward. Keep gunpowder as in tf.s().
    out['infernal_creeper']=[]
    base={0:F(1,12),1:F(4,12),2:F(4,12),3:F(3,12)}
    for level in range(4):
        v=shift_bonus(base,level)
        for credit in (PLAYER,ENV):
            out['infernal_creeper'].append(distribution(mc('gunpowder'),v if credit==PLAYER else gunpowder_environment(v),credit,level_case(level)))
    # Inherited disc drop when killed by a skeleton; no drops on self-detonation
    # since the game removes a detonated creeper without running normal death loot.
    out['infernal_creeper'].append(pool(
        [entry(mc('music_disc_'+k)) for k in ('13','cat','blocks','chirp','far','mall','mellohi','stal','strad','ward','11','wait')],
        c('entity_properties',entity='attacker',predicate={'minecraft:entity_type':[
             mc('skeleton'),mc('stray'),mc('wither_skeleton'),mc('bogged'),
             own('longdead'),own('longdead_guardian'),own('bone_lord'),own('ancient_bone_lord')]})))
    # R196 Arachnid only yields silk from remaining webs. This port does not
    # store thrown webs, so use the original spawn distribution. Phase has no webs.
    for id,strings in [
        ('wood_spider',{0:F(3,4),1:F(1,4)}),
        ('demon_spider',{0:F(1,2),1:F(1,4),2:F(1,4)}),
        ('phase_spider',{0:F(1)})]:
        out[id]=[pool([entry(mc('spider_eye'))],PLAYER,random_chance(F(1,3)))]
        if len(strings)>1:out[id].append(distribution(mc('string'),strings,PLAYER))
    # No intrinsic death item in their R196 classes. Native equipment/XP is separate.
    out.update({'ghoul':[],'shadow':[]})
    from extra_mob_data import EXTRA,FORMS,SPHERES,BOSS
    empty_mobs=set(q[0] for q in EXTRA)
    for key in empty_mobs:out[key]=[]
    out[BOSS[0]]=[] # B0.3.13 class has no dedicated item drop.
    out['black_widow_spider']=out['wood_spider'].copy()
    for k,item in [('earth_elemental','cobblestone'),('clay_golem','clay'),*((r[0],r[-1]) for r in FORMS)]:
        out[k]=[pool([entry(mc(item))])]
    # Only size 1 gelatinous cubes yield spheres. The 26.3 native loot
    # predicate reads the real size, including saved mobs and split children.
    for k in SPHERES:
        small=c('entity_properties',entity='this',predicate={
            'minecraft:type_specific/cube_mob':{'size':1}})
        out[k]=[pool([entry(own(k+'_sphere'))],small)]
    # MITE-ITE v2.0.30 additions (non-boss only).
    # ZombieLord/ZombiePigmanLord.dropFewItems: three diamonds when a player made the kill.
    for k in ('zombie_lord','zombie_pigman_lord'):
        out[k]=[distribution(mc('diamond'),{3:F(1)},PLAYER)]
    # WanderingWitch.dropFewItems: 1..3 adamantium nuggets and 4 nether wart.
    out['wandering_witch']=[distribution(own('adamantium_nugget'),{1:F(1,3),2:F(1,3),3:F(1,3)},PLAYER),
                            distribution(mc('nether_wart'),{4:F(1)},PLAYER)]
    # CompressedSkeleton is an ordinary skeleton that splits on death: skeleton loot.
    out['compressed_skeleton']=out['bone_lord']
    return {key:t('entity',pools=rows,random_sequence=own('entities/'+key)) for key,rows in out.items()}
