# 0.4.18: 贝爷营养系统与新增食物/水果/可食用种子内容。
# 物品数据、贴图、语言、配方和创造分页统一由这里生成；Rust 端 src/nutrition.rs
# 维护同一套 item id -> (蛋白质, 维生素) 数值表。
from PIL import Image, ImageDraw

FOODS = {
    # key: (zh, en, nutrition, saturation, protein, vitamin, template, icon_model)
    'edible_wheat_seeds': ('可食用小麦种子', 'Edible Wheat Seeds', 1, 0.2, 2, 1, 'minecraft:apple'),
    'orange': ('橙子', 'Orange', 4, 0.6, 0, 8, 'minecraft:apple'),
    'pear': ('梨', 'Pear', 4, 0.6, 0, 7, 'minecraft:apple'),
    'peach': ('桃子', 'Peach', 4, 0.6, 1, 7, 'minecraft:apple'),
    'cherry': ('樱桃', 'Cherry', 2, 0.3, 0, 5, 'minecraft:apple'),
    'plum': ('李子', 'Plum', 4, 0.5, 0, 8, 'minecraft:apple'),
    'wild_grapes': ('野葡萄', 'Wild Grapes', 3, 0.5, 0, 9, 'minecraft:apple'),
    'meat_skewer': ('烤肉串', 'Meat Skewer', 8, 1.2, 18, 2, 'minecraft:apple'),
    'fruit_salad': ('水果沙拉', 'Fruit Salad', 6, 1.0, 2, 20, 'minecraft:apple'),
}

def _img():
    return Image.new('RGBA', (16, 16), (0, 0, 0, 0))

def _outlined_ellipse(d, box, fill, outline, hi=None):
    d.ellipse(box, fill=outline)
    inner = (box[0] + 1, box[1] + 1, box[2] - 1, box[3] - 1)
    d.ellipse(inner, fill=fill)
    if hi:
        hx, hy = inner[0] + 2, inner[1] + 2
        d.rectangle((hx, hy, hx + 1, hy + 1), fill=hi)

def draw_food(key, img):
    d = ImageDraw.Draw(img)
    if key == 'orange':
        _outlined_ellipse(d, (2, 4, 13, 14), (243, 156, 18), (122, 62, 0), (255, 210, 127))
        d.rectangle((6, 2, 8, 3), fill=(74, 140, 36)); d.point((5, 2), fill=(74, 140, 36))
        d.line((8, 3, 9, 5), fill=(74, 140, 36))
    elif key == 'pear':
        _outlined_ellipse(d, (4, 7, 12, 15), (176, 190, 60), (74, 82, 20), (224, 235, 130))
        _outlined_ellipse(d, (5, 3, 10, 9), (188, 202, 70), (74, 82, 20), (232, 240, 150))
        d.line((7, 1, 7, 3), fill=(90, 62, 30))
    elif key == 'peach':
        _outlined_ellipse(d, (2, 4, 13, 14), (244, 143, 130), (123, 42, 48), (255, 198, 180))
        d.line((8, 5, 8, 12), fill=(200, 95, 92))
        d.rectangle((7, 2, 9, 3), fill=(74, 140, 36))
    elif key == 'cherry':
        for box in [(2, 8, 8, 14), (7, 9, 13, 15)]:
            _outlined_ellipse(d, box, (196, 30, 42), (96, 8, 18), (255, 120, 120))
        d.line((5, 8, 8, 2), fill=(74, 140, 36)); d.line((10, 9, 8, 2), fill=(74, 140, 36))
        d.point((8, 2), fill=(120, 190, 70))
    elif key == 'plum':
        _outlined_ellipse(d, (3, 4, 12, 14), (123, 63, 152), (56, 24, 80), (201, 146, 224))
        d.line((8, 2, 8, 5), fill=(90, 62, 30)); d.rectangle((8, 4, 10, 5), fill=(74, 140, 36))
    elif key == 'wild_grapes':
        for (cx, cy) in [(4, 7), (8, 6), (11, 8), (6, 10), (10, 11), (7, 13)]:
            d.ellipse((cx - 2, cy - 2, cx + 1, cy + 1), fill=(88, 40, 120))
            d.ellipse((cx - 1, cy - 1, cx, cy), fill=(154, 88, 190))
            d.point((cx - 1, cy - 1), fill=(220, 180, 240))
        d.rectangle((8, 2, 11, 3), fill=(74, 140, 36)); d.line((9, 3, 9, 5), fill=(74, 140, 36))
    elif key == 'edible_wheat_seeds':
        for (x, y) in [(2, 4), (6, 7), (9, 3), (11, 8), (4, 10), (8, 12), (12, 12)]:
            d.rectangle((x, y, x + 2, y + 1), fill=(198, 164, 86))
            d.point((x, y), fill=(238, 214, 140))
            d.point((x + 2, y + 1), fill=(126, 96, 42))
    elif key == 'meat_skewer':
        d.line((3, 13, 12, 3), fill=(120, 84, 42))
        for (x, y) in [(4, 10), (7, 7), (10, 4)]:
            d.rectangle((x - 1, y - 1, x + 2, y + 2), fill=(126, 62, 34))
            d.rectangle((x, y, x + 1, y + 1), fill=(190, 104, 56))
            d.point((x, y), fill=(236, 160, 100))
        d.point((13, 2), fill=(200, 170, 120))
    elif key == 'fruit_salad':
        # bowl
        d.polygon([(2, 9), (13, 9), (11, 14), (4, 14)], fill=(132, 92, 54), outline=(72, 44, 22))
        d.line((3, 10, 12, 10), fill=(186, 140, 86))
        for (x, y, c) in [(3, 6, (243, 156, 18)), (6, 5, (244, 143, 130)), (9, 6, (123, 63, 152)), (11, 7, (196, 30, 42)), (6, 8, (176, 190, 60))]:
            d.rectangle((x, y, x + 2, y + 1), fill=c)
    else:
        raise AssertionError(key)

food_items = []
for key, (zh, en, nutr, sat, protein, vitamin, template) in FOODS.items():
    put(data('horizon/item/' + key), {
        'template': template,
        'components': {'minecraft:food': {'nutrition': nutr, 'saturation': sat}},
    })
    put(asset('models/item/' + key), {
        'parent': 'minecraft:item/generated',
        'textures': {'layer0': ident('item/' + key)},
    })
    put(asset('items/' + key), {'model': {'type': 'minecraft:model', 'model': ident('item/' + key)}})
    img = _img()
    draw_food(key, img)
    out = p / 'pack' / asset('textures/item/' + key + '.png')
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out)
    food_items.append(key)

# 清理早先生成器把新食物误并入“移植材料”页的情况（pack 跨构建复用）。
_mat = data('horizon/creative_tab/materials')
if (p / 'pack' / (_mat + '.json')).exists():
    _md = json.loads((p / 'pack' / (_mat + '.json')).read_text())
    _food_ids = {ident(k) for k in FOODS}
    _md['items'] = [x for x in _md['items'] if x not in _food_ids]
    put(_mat, _md)

put(data('horizon/creative_tab/foods'), {
    'title': 'itemGroup.mite.foods',
    'icon': ident('orange'),
    'items': [ident(k) for k in food_items],
})

# 水果沙拉和烤肉串配方：让采集到的水果和肉类有稳定消耗渠道。
recipe('fruit_salad', 'fruit_salad', ingredients=[ident('orange'), ident('pear'), ident('peach'), ident('wild_grapes')])
recipe('meat_skewer', 'meat_skewer', ingredients=['minecraft:cooked_beef', 'minecraft:stick'])

for lang, index in [('zh_cn', 0), ('en_us', 1)]:
    k = asset('lang/' + lang)
    names = json.loads((p / 'pack' / (k + '.json')).read_text())
    names.update({f'item.{ns}.{key}': entry[index] for key, entry in FOODS.items()})
    names['itemGroup.mite.foods'] = '贝爷生存 · 食物与水果' if lang == 'zh_cn' else 'MITE · Fruit & Food'
    put(k, names)
