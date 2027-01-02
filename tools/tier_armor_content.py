"""Add the two missing armour tiers; use stock visual references provisionally.
Idempotent, does not generate or replace existing pixel artwork.
Run before enchantment_content.py so native tags and custom pools include them.
"""
from pathlib import Path
import json

root = Path(__file__).resolve().parents[1] / "pack"
def read(path):
    return json.loads((root / path).read_text())
def write(path, value):
    file = root / path
    file.parent.mkdir(parents=True, exist_ok=True)
    file.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")
def extend(doc, key, values):
    for value in values:
        if value not in doc[key]:
            doc[key].append(value)

parts = [
    ("helmet", "头盔", "Helmet", "head", "head", 5, ["###", "# #"]),
    ("chestplate", "胸甲", "Chestplate", "chest", "chest", 8, ["# #", "###", "###"]),
    ("leggings", "护腿", "Leggings", "legs", "leg", 7, ["###", "# #", "# #"]),
    ("boots", "靴子", "Boots", "feet", "foot", 4, ["# #", "# #"]),
]
tiers = [
    ("mithril", "秘银", "Mithril", "diamond", 9, 64, 60),
    ("adamantium", "艾德曼", "Adamantium", "netherite", 10, 128, 80),
]
names = {"zh_cn": {}, "en_us": {}}
all_ids = []
for tier, zh, en, base, protection, durability, enchantable in tiers:
    for part, zh_part, en_part, slot, tag, weight, pattern in parts:
        name = f"{tier}_{part}"
        item = f"mite:{name}"
        all_ids.append(item)
        write(f"data/mite/horizon/item/{name}.json", {
            "template": f"minecraft:{base}_{part}",
            "max_stack_size": 1,
            "components": {
                "minecraft:max_damage": durability * weight,
                "minecraft:damage": 0,
                "minecraft:enchantable": {"value": enchantable},
                "minecraft:equippable": {
                    "slot": slot, "asset_id": f"minecraft:{base}",
                    "equip_sound": f"minecraft:item.armor.equip_{base}",
                },
                "minecraft:attribute_modifiers": [{
                    "type": "minecraft:armor", "id": f"mite:{name}_armor",
                    "amount": protection * weight / 24, "operation": "add_value", "slot": slot,
                }],
            },
        })
        write(f"data/mite/recipe/{name}.json", {
            "type": "minecraft:crafting_shaped",
            "result": {"id": item, "count": 1},
            "pattern": pattern, "key": {"#": f"mite:{tier}_ingot"},
        })
        # Refer to already installed vanilla visuals without copying assets.
        write(f"assets/mite/items/{name}.json", {
            "model": {"type": "minecraft:model", "model": f"minecraft:item/{base}_{part}"},
        })
        path = f"data/minecraft/tags/item/{tag}_armor.json"
        doc = read(path); extend(doc, "values", [item]); write(path, doc)
        names["zh_cn"][f"item.mite.{name}"] = zh + zh_part
        names["en_us"][f"item.mite.{name}"] = en + " " + en_part

for tag in ["enchantable/armor", "trimmable_armor"]:
    path = f"data/minecraft/tags/item/{tag}.json"
    doc = read(path); extend(doc, "values", all_ids); write(path, doc)
for lang, values in names.items():
    path = f"assets/mite/lang/{lang}.json"
    doc = read(path); doc.update(values); write(path, doc)
path = "data/mite/horizon/creative_tab/tiers.json"
doc = read(path); extend(doc, "items", all_ids); write(path, doc)


# Village shard currency. Reference an installed item model until a dedicated
# original shard icon exists. Keep both conversions lossless (9:1).
shard = "mite:emerald_shard"
write("data/mite/horizon/item/emerald_shard.json", {
    "template": "minecraft:emerald", "max_stack_size": 32,
})
write("assets/mite/items/emerald_shard.json", {
    "model": {"type": "minecraft:model", "model": "minecraft:item/emerald"},
})
write("data/mite/recipe/emerald_shards_from_gem.json", {
    "type": "minecraft:crafting_shapeless", "ingredients": ["minecraft:emerald"],
    "result": {"id": shard, "count": 9},
})
write("data/mite/recipe/emerald_from_shards.json", {
    "type": "minecraft:crafting_shaped", "pattern": ["###", "###", "###"],
    "key": {"#": shard}, "result": {"id": "minecraft:emerald", "count": 1},
})
for lang, label in [("zh_cn", "绿宝石碎片"), ("en_us", "Emerald Shard")]:
    path = f"assets/mite/lang/{lang}.json"
    doc = read(path); doc["item.mite.emerald_shard"] = label; write(path, doc)
path = "data/mite/horizon/creative_tab/materials.json"
doc = read(path); extend(doc, "items", [shard]); write(path, doc)

# Match the existing native recipe-unlock wiring in the committed pack.
for recipe_id, ingredient in [
    *( (f"{tier}_{part}", f"mite:{tier}_ingot") for tier, *_ in tiers for part, *_ in parts ),
    ("emerald_shards_from_gem", "minecraft:emerald"),
    ("emerald_from_shards", shard),
]:
    write(f"data/mite/advancement/recipes/misc/{recipe_id}.json", {
        "parent": "minecraft:recipes/root",
        "criteria": {"has_ingredient_0": {
            "trigger": "minecraft:inventory_changed", "conditions": {"items": [{"items": ingredient}]},
        }},
        "requirements": [["has_ingredient_0"]], "rewards": {"recipes": [f"mite:{recipe_id}"]},
    })

def progress(name, parent, icon, title, description, key, criteria):
    write(f"data/mite/advancement/progress/{name}.json", {
        "parent": f"mite:progress/{parent}",
        "display": {"icon": {"id": icon}, "title": {"text": title},
                    "description": {"text": description}, "frame": "goal",
                    "show_toast": True, "announce_to_chat": True, "hidden": False},
        "criteria": {key: criteria}, "requirements": [[key]],
    })
for tier, zh, *_ in tiers:
    progress(f"{tier}_armor", f"{tier}_ingot", f"mite:{tier}_chestplate",
             zh+"战甲", "同时穿戴全套"+zh+"护甲。", "wear",
             {"trigger": "minecraft:tick", "conditions": {"player": [{
                 "condition": "minecraft:entity_properties", "entity": "this",
                 "predicate": {"equipment": {
                     slot: {"items": f"mite:{tier}_{part}"} for part, _, _, slot, *_ in parts
                 }},
             }]}})
progress("plant_doctor", "root", "minecraft:bone_meal", "植物医生",
         "用骨粉治愈真实枯病作物，而不是普通催熟。", "cure", {"trigger": "minecraft:impossible"})
progress("wool_trade", "root", shard, "羊毛商人", "通过牧羊人的羊毛报价获得绿宝石碎片。",
         "trade", {"trigger": "minecraft:impossible"})
