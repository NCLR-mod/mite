"""Validate MITE's native advancement graph without building the engine."""
from pathlib import Path
import json

root = Path(__file__).resolve().parents[1] / "pack"
data = root / "data" / "mite"
directory = data / "advancement" / "progress"
nodes = {p.stem: json.loads(p.read_text(encoding="utf-8")) for p in directory.glob("*.json")}
assert len(nodes) == 32, "missing or unexpected progression entries"
assert "root" in nodes and "parent" not in nodes["root"]
assert set(["vibranium_ingot", "vibranium_armor", "vibranium_anvil", "vibranium_furnace", "mithril_armor", "adamantium_armor", "plant_doctor", "wool_trade"]) <= nodes.keys()
items = {"mite:" + p.stem for folder in ("item", "block") for p in (data / "horizon" / folder).glob("*.json")}
entities = {"mite:" + p.stem for p in (data / "horizon" / "entity_type").glob("*.json")}
prefix = "mite:progress/"
triggers = {"minecraft:tick", "minecraft:inventory_changed", "minecraft:changed_dimension", "minecraft:player_killed_entity", "minecraft:impossible"}

def item(value):
    assert isinstance(value, str) and (value.startswith("minecraft:") or value in items), value

for key, obj in nodes.items():
    display = obj["display"]
    item(display["icon"]["id"])
    assert display["title"]["text"] and display["description"]["text"]
    assert display["show_toast"] == (key != "root")
    assert display["announce_to_chat"] == (key != "root")
    assert "rewards" not in obj, key
    criteria = obj["criteria"]
    assert criteria and obj["requirements"]
    assert all(group and all(name in criteria for name in group) for group in obj["requirements"])
    assert {name for group in obj["requirements"] for name in group} == criteria.keys()
    seen = {key}
    cursor = key
    while cursor != "root":
        parent = nodes[cursor]["parent"]
        assert parent.startswith(prefix), parent
        cursor = parent.removeprefix(prefix)
        assert cursor in nodes and cursor not in seen, f"invalid parent chain for {key}"
        seen.add(cursor)
    for criterion in criteria.values():
        trigger = criterion["trigger"]
        assert trigger in triggers, trigger
        conditions = criterion.get("conditions", {})
        if trigger == "minecraft:impossible":
            assert key in {"plant_doctor", "wool_trade"} and not conditions
        elif trigger == "minecraft:inventory_changed":
            for predicate in conditions["items"]:
                item(predicate["items"])
        elif trigger == "minecraft:tick" and key != "root":
            pred = conditions["player"][0]
            assert pred["condition"] == "minecraft:entity_properties" and pred["entity"] == "this"
            equipment = pred["predicate"]["equipment"]
            assert set(equipment) == {"head", "chest", "legs", "feet"}
            for slot, suffix in (("head","helmet"),("chest","chestplate"),("legs","leggings"),("feet","boots")):
                value = equipment[slot]["items"]
                item(value)
                assert value.endswith("_" + suffix), value
        elif trigger == "minecraft:player_killed_entity":
            pred = conditions["entity"][0]
            assert pred["condition"] == "minecraft:entity_properties" and pred["entity"] == "this"
            entity = pred["predicate"]["type"]
            assert entity.startswith("minecraft:") or entity in entities, entity
        elif trigger == "minecraft:changed_dimension":
            assert conditions["to"] in {"mite:underworld", "minecraft:the_nether"}
assert nodes["vibranium_armor"]["criteria"]["wear"]["trigger"] == "minecraft:tick"
assert nodes["vibranium_armor"]["criteria"]["wear"]["conditions"]["player"][0]["predicate"]["equipment"]["chest"]["items"] == "mite:vibranium_chestplate"
print(f"Validated {len(nodes)} MITE advancement entries and their registry references.")

