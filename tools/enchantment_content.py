# Executed by content.py after all gear IDs are generated.
# R196 Enchantment*.class and aau registration: item class, rarity, difficulty and max.
van=lambda s:'minecraft:'+s
all_items=[x.stem for x in (p/'pack'/data('horizon/item')).glob('*.json')]
def gear(*suffixes):
    return [ident(i) for i in all_items if i.endswith(suffixes) and not i.startswith('rusted_iron_')]
def vanilla_gear(*suffixes):
    return [van(m+s) for m in ('wooden','stone','copper','iron','golden','diamond','netherite') for s in suffixes]
swords=vanilla_gear('_sword')+gear('_sword','_dagger')
axes=vanilla_gear('_axe')+gear('_axe','_battle_axe')
bows=[van('bow'),ident('vibranium_bow')]
knives=swords+gear('_scythe','_battle_axe')
hoes=vanilla_gear('_hoe')+gear('_hoe','_scythe','_mattock')
chests=[van(t+'_chestplate') for t in ('leather','copper','chainmail','iron','golden','diamond','netherite')]+gear('_chestplate')
legs=[i.replace('_chestplate','_leggings') for i in chests]
boots=[i.replace('_chestplate','_boots') for i in chests]
def value(base,step):
    return {'type':'minecraft:linear','base':base,'per_level_above_first':step}
def attr(k,id,n,op='add_multiplied_total'):
    return {'minecraft:attributes':[{'id':ident(k),'attribute':van(id),'amount':value(n,n),'operation':op}]}
def num(kind,op,base,step):
    return {van(kind):[{'effect':{'type':van(op),'value':value(base,step)}}]}
def post(name,affected='victim'):
    return {'minecraft:post_attack':[{'enchanted':'attacker','affected':affected,'effect':{'type':ident(name)}}]}
def modrow(k,zh,en,supported,slot,cap,weight,difficulty,fx=None,table=True):
    base=max(0,difficulty-10)+1
    (pool if table else excluded).append((k,zh,en,cap,weight,base,difficulty,supported))
    put(data('enchantment/'+k),{'description':{'translate':f'enchantment.{ns}.{k}'},
         'supported_items':supported,'primary_items':supported,
         'weight':weight,'max_level':cap,'min_cost':{'base':base,'per_level_above_first':difficulty},
         'max_cost':{'base':base+50,'per_level_above_first':difficulty},'anvil_cost':2,'slots':[slot],'effects':fx or {}})
pool=[]; excluded=[]
modrow('arrow_recovery','箭矢回收','Recovery',bows,'mainhand',5,5,10)
modrow('stun','眩晕','Stun',gear('_war_hammer'),'mainhand',5,5,15,post('stun_hit'))
modrow('fishing_fortune','垂钓','Luring',[van('fishing_rod')],'mainhand',5,10,10)
modrow('fertility','肥沃','Fertility',hoes,'mainhand',5,5,10)
modrow('tree_felling','伐木','Tree Felling',axes,'mainhand',5,5,10)
modrow('vampiric','吸血','Vampiric',[s for s in knives if not any(x in s for x in ('silver','mithril','battle_axe'))],'mainhand',5,1,20,post('vampiric_hit'))
modrow('speed','迅捷','Speed',boots,'feet',5,2,10,attr('boot_speed','movement_speed',.05))
modrow('regeneration','再生','Regeneration',chests,'chest',5,2,20)
modrow('free_action','行动自如','Free Action',legs,'legs',4,5,10)
modrow('quickness','快弓','Quickness',bows,'mainhand',5,5,10)
modrow('true_flight','精准','Accuracy',bows,'mainhand',5,10,10)
modrow('poison','剧毒','Poison',bows,'mainhand',5,2,10)
modrow('disarming','缴械','Disarming',swords,'mainhand',5,2,10,post('disarming_hit'))
modrow('piercing','穿刺','Piercing',knives,'mainhand',5,2,10,{'minecraft:damage':[{'effect':{'type':ident('piercing_damage')}}]})
modrow('harvesting','收割','Harvesting',hoes,'mainhand',5,5,10)
modrow('butchering','屠宰','Butchering',knives,'mainhand',3,5,10)
modrow('endurance','耐力','Endurance',chests,'chest',4,5,10)
# Super enchant variants are used only for vibranium at the MITE tables. Their
# effects are material-specific, leaving the stock IDs/curves elsewhere intact.
vibr=lambda a:[i for i in a if i.startswith(ident('vibranium_'))]
suffixes=('sword','dagger','axe','battle_axe','war_hammer')
v_weapons=vibr(gear(*('_'+s for s in suffixes)))
v_armor=vibr(gear('_helmet','_chestplate','_leggings','_boots'))
v_tools=vibr(gear('_shovel','_pickaxe','_axe','_battle_axe','_war_hammer'))
def mob_damage(base,step,tag):
    return {'minecraft:damage':[{'requirements':{'condition':'minecraft:entity_properties','entity':'this','predicate':{'type':'#minecraft:'+tag}},
           'effect':{'type':'minecraft:add','value':value(base,step)}}]}
for k,zh,en,eff in [('sharpness','锋利','Sharpness',num('damage','add',1,.5)),
    ('smite','亡灵杀手','Smite',mob_damage(2.5,2.5,'sensitive_to_smite')),
    ('bane_of_arthropods','节肢杀手','Bane of Arthropods',mob_damage(2.5,2.5,'sensitive_to_bane_of_arthropods'))]:
    modrow('vibranium_'+k,zh,en,v_weapons,'mainhand',7,6,11,eff,False)
modrow('vibranium_looting','抢夺','Looting',v_weapons,'mainhand',5,2,10,None,False)
modrow('vibranium_fortune','时运','Fortune',v_tools,'mainhand',5,2,10,None,False)
def protection(n,tag=None):
    tags=[{'expected':False,'id':'#minecraft:bypasses_invulnerability'}]
    if tag:tags.insert(0,{'expected':True,'id':'#minecraft:'+tag})
    return {'minecraft:damage_protection':[{'requirements':{'type':'minecraft:damage_source_properties','predicate':{'tags':tags}},
         'effect':{'type':'minecraft:add','value':value(n,n)}}]}
modrow('vibranium_protection','保护','Protection',v_armor,'armor',5,6,11,protection(1),False)
modrow('vibranium_fire_protection','火焰保护','Fire Protection',v_armor,'armor',5,5,8,protection(2,'is_fire'),False)
modrow('vibranium_feather_falling','摔落保护','Feather Falling',vibr(boots),'feet',5,5,6,protection(3,'is_fall'),False)
thorns={'minecraft:post_attack':[{'enchanted':'victim','affected':'attacker',
    'requirements':{'condition':'minecraft:random_chance','chance':value(.15,.15)},
    'effect':{'type':'minecraft:all_of','effects':[
      {'type':'minecraft:damage_entity','damage_type':'minecraft:thorns','min_damage':1,'max_damage':4},
      {'type':'minecraft:change_item_damage','amount':2}]}}]}
modrow('vibranium_thorns','荆棘','Thorns',vibr(chests),'chest',5,2,15,thorns,False)
# R196 Material.isMetal && !isChainMail (gold and vibranium are
# false in that code, despite their names). Keep NCLR-only analogues small.
solid_prefix=('minecraft:iron_','minecraft:copper_','mite:iron_','mite:copper_','mite:silver_','mite:ancient_metal_','mite:mithril_','mite:adamantium_')
solid_armor=[i for i in chests+legs+boots+[i.replace('_chestplate','_helmet') for i in chests]
             if i.startswith(solid_prefix) and 'chainmail' not in i]
unbreaking={'minecraft:item_damage':[{'effect':{'type':'minecraft:remove_binomial',
    'chance':{'type':'minecraft:fraction','numerator':value(1,1),'denominator':value(2,1)}}}]}
modrow('armor_unbreaking','耐久','Unbreaking',solid_armor,'armor',5,5,8,unbreaking,False)
put('data/minecraft/tags/enchantment/in_enchanting_table',{'replace':False,'values':[ident(k) for k,*_ in pool]})
tables=['emerald_enchanting_table','diamond_enchanting_table']
# Rust MenuPart only installs behaviour. NCLR will not open the block's
# menu unless this separate protocol/menu type is also in the content pack.
for table in tables:
    put(data('horizon/menu/'+table),{'slots':1,'data_slots':4})
materials=data('horizon/creative_tab/materials')
material_tab=json.loads((p/'pack'/(materials+'.json')).read_text())
material_tab['items']=[i for i in material_tab['items'] if i not in [ident(t) for t in tables]]
put(materials,material_tab)
put(data('horizon/creative_tab/enchantments'),{'title':'itemGroup.mite.enchantments',
    'icon':ident(tables[0]),'items':[ident(i) for i in tables]+[van('enchanted_golden_apple')]})
for lang,idx in [('zh_cn',0),('en_us',1)]:
    path=asset('lang/'+lang)
    names=json.loads((p/'pack'/(path+'.json')).read_text())
    names.update({f'enchantment.{ns}.{k}':(zh,en)[idx] for k,zh,en,*_ in pool+excluded})
    names.update({f'block.{ns}.{k}':nameset[idx] for k,nameset in zip(tables,[('绿宝石附魔台','Emerald Enchanting Table'),('钻石附魔台','Diamond Enchanting Table')])})
    names['itemGroup.mite.enchantments']=('贝爷生存 · 附魔','MITE · Enchanting')[idx]
    put(path,names)
# Compiled pool used by both table tiers; stock items are grouped in Rust.
rows=[]
for k,_,_,cap,weight,base,diff,items in pool+excluded:
    rows.append(f'Custom{{id:"{ident(k)}",max:{cap},weight:{weight},min:{base},step:{diff},items:&[{",".join(json.dumps(i) for i in sorted(set(items)))}]}},')
(p/'src'/'enchant_pool_data.rs').write_text('pub const CUSTOM:&[Custom]=&[\n'+'\n'.join(rows)+'\n];\n')
