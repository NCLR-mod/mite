# Exact average-quality B0.3.13 / inherited R196 durability units.
materials={'flint':1,'copper':4,'silver':4,'iron':8,'obsidian':12,'ancient_metal':16,'mithril':64,'adamantium':256,'vibranium':512}
units={k:v[1] for k,v in tool_specs.items()}
out=[]
for k in sorted((p/'pack'/data('horizon/item')).glob('*.json')):
    name=k.stem
    for material,coef in materials.items():
        prefix=material+'_'
        if not name.startswith(prefix):continue
        shape=name[len(prefix):]
        if shape not in units:continue
        source=json.loads(k.read_text())
        # 0.4.0 still carries a retired flint pick ID as an inert stick.
        if source.get('template')=='minecraft:stick':continue
        cp=source.setdefault('components',{})
        cp['minecraft:max_damage']=400*coef*units[shape]
        put(data('horizon/item/'+name),source)
        out.append(ident(name))
        break
(p/'src/tool_wear_ids.rs').write_text(json.dumps(out,indent=2)+'\n')
