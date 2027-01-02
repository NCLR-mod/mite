use mod_api::*;
use std::collections::{BTreeMap, HashSet};
use std::sync::Mutex;
use crate::recipe_match::centered;

struct BookEntry {
    result: ItemKey,
    button: i32,
    result_id: String,
    name: String,
    slots: [Option<Vec<String>>; 9],
    rank: i32,
    cat: u8, // 1 装备, 2 建筑, 3 杂项, 4 红石
}

/// 稳定配方标识跨客户端/服务端，不能使用各自配方数组的下标。
#[derive(Clone)]
pub struct RecipeSpec {
    pub recipe_id: String,
    pub button: i32,
    pub result_id: String,
    pub slots: [Option<Vec<String>>; 9],
    pub rank: i32,
    pub cat: u8,
}
struct Book {
    open: bool,
    in_world: bool,
    mod_loaded: bool,
    vanilla_loaded: bool,
    entries: Vec<BookEntry>,
    counts: BTreeMap<String, u32>,
    visible: Vec<(usize, bool)>,
    visible_rank: i32,
    dirty: bool,
    tab: usize,
    page: usize,
    filtering: bool,
    query: String,
    searching: bool,
    selected: Option<usize>,
    last_menu_state: Option<i32>,
}
static BOOK: Mutex<Book> = Mutex::new(Book {
    open: true,
    in_world: false,
    mod_loaded: false,
    vanilla_loaded: false,
    entries: Vec::new(),
    counts: BTreeMap::new(),
    visible: Vec::new(),
    visible_rank: -1,
    dirty: true,
    tab: 0,
    page: 0,
    filtering: false,
    query: String::new(),
    searching: false,
    selected: None,
    last_menu_state: None,
});
const PAGE_SIZE: usize = 20;
const BOOK_W: f32 = 147.0;
const BOOK_DX: f32 = 149.0;

fn item(h: &dyn Host, id: &str) -> Option<ItemKey> {
    let id = normalize(id);
    h.item_key(&Identifier::parse(&id).ok()?)
}

fn normalize(id: &str) -> String {
    if id.contains(':') { id.to_owned() } else { format!("minecraft:{id}") }
}

pub fn reset() {
    if let Ok(mut b) = BOOK.lock() {
        b.tab = 0;
        b.page = 0;
        b.query.clear();
        b.searching = false;
        b.selected = None;
        b.dirty = true;
        b.last_menu_state=None;
    }
}

fn item_g<H: Host + ?Sized>(h: &H, id: &str) -> Option<ItemKey> {
    let id = normalize(id);
    h.item_key(&Identifier::parse(&id).ok()?)
}

/// 31 位按钮 id 中留一位表示 Shift 批量填料。发生哈希冲突时服务端拒绝，
/// 不会因为两端列表顺序不同而把其他配方材料放入格子。
pub fn button_id(recipe_id: &str) -> i32 {
    let hash=recipe_id.bytes().fold(0x811c9dc5u32,|h,b|(h^u32::from(b)).wrapping_mul(0x01000193));
    crate::workbench::AUTOFILL_BASE+(hash % (0x4000_0000-crate::workbench::AUTOFILL_BASE as u32)) as i32
}
/// 模组工具配方 + 当前实际生效的原版配方，稳定标识供服务端校验。
pub fn specs(h: &dyn Host) -> Vec<RecipeSpec> {
    let mut out = Vec::new();
    for r in crate::workbench::tool_recipes_all() {
        let mut slots: [Option<Vec<String>>; 9] = std::array::from_fn(|_| None);
        for (i, cell) in r.cells.iter().enumerate() {
            if let Some(id) = cell {
                let cands = if id == "minecraft:stick" {
                    vec!["minecraft:stick".to_owned(), "mite:obsidian_stick".to_owned()]
                } else {
                    vec![id.clone()]
                };
                slots[i] = Some(cands);
            }
        }
        if item_g(h,&r.result).is_none()||slots.iter().flatten().any(|ids|!ids.iter().any(|id|item_g(h,id).is_some())){continue}
        let recipe_id=format!("tool:{}",r.result);
        out.push(RecipeSpec { button:button_id(&recipe_id),recipe_id,result_id: r.result, slots:centered(slots), rank: r.rank, cat: 1 });
    }
    let tool_ids: HashSet<String> = out.iter().map(|e| e.result_id.clone()).collect();
    for r in h.recipes_of_type("minecraft:crafting").iter() {
        if r.ingredients.is_empty() || r.ingredients.len() > 9 { continue; }
        let Some(result_id) = r.results.first().map(|s|s.item().id(h)) else { continue };
        if result_id == "minecraft:air" || tool_ids.contains(&result_id)
            || !matches!(r.id.split(':').next(),Some("minecraft"|"mite"))
            || !matches!(result_id.split(':').next(),Some("minecraft"|"mite")) { continue; }
        if item_g(h, &result_id).is_none() { continue; }
        let mut cells: Vec<Vec<String>> = Vec::new();
        let mut valid = true;
        for ing in r.ingredients.iter() {
            if ing.custom.is_some()||ing.children.is_some()||ing.rule.is_some(){valid=false;break}
            let mut cand: Vec<String> = if !ing.order.is_empty() {
                ing.order.iter().map(|s| normalize(s)).collect()
            } else {
                let mut v: Vec<String> = ing.items.iter().map(|s| normalize(s)).collect();
                v.sort();
                v
            };
            cand.dedup();
            if cand.is_empty() { valid = false; break; }
            cells.push(cand);
        }
        if !valid { continue; }
        let cat = category_from_json(r, &result_id);
        let mut slots: [Option<Vec<String>>; 9] = std::array::from_fn(|_| None);
        if let Some(pat) = r.json.get("pattern").and_then(|v| v.as_array()) {
            let mut idx = 0usize;
            for (row, line) in pat.iter().take(3).enumerate() {
                let text = line.as_str().unwrap_or("");
                for (col, ch) in text.chars().take(3).enumerate() {
                    if ch == ' ' { continue; }
                    if let Some(cell) = cells.get(idx) { slots[row * 3 + col] = Some(cell.clone()); }
                    idx += 1;
                }
            }
        } else {
            for (i, cell) in cells.iter().take(9).enumerate() { slots[i] = Some(cell.clone()); }
        }
        // For shaped patterns preserve the game's parsed ingredient order.
        if let Some(pattern)=r.json.get("pattern").and_then(|v|v.as_array()){
            let n=pattern.iter().filter_map(|row|row.as_str()).flat_map(|row|row.chars()).filter(|c|*c!=' ').count();
            if n!=cells.len(){continue}
            slots=centered(slots);
        }
        let recipe_id=r.id.clone();
        let rank=crate::workbench::required_tool_rank(&result_id);
        out.push(RecipeSpec {button:button_id(&recipe_id),recipe_id,result_id,slots,rank,cat});
    }
    out.sort_by(|a,b|a.recipe_id.cmp(&b.recipe_id));
    out
}

fn translated_name(h: &dyn ClientHost, id: &str) -> String {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    let key=format!("item.{ns}.{path}");
    h.translate(&key).filter(|n|n!=&key).or_else(||{
        let key=format!("block.{ns}.{path}");h.translate(&key).filter(|n|n!=&key)
    }).unwrap_or_else(||id.to_owned())
}

fn load_all(h: &dyn ClientHost, b: &mut Book) {
    if b.mod_loaded && b.vanilla_loaded { return; }
    b.entries.clear();
    for spec in specs(h) {
        let Some(result) = item_g(h, &spec.result_id) else { continue };
        let name = translated_name(h, &spec.result_id).to_lowercase();
        b.entries.push(BookEntry {
            result,
            button:spec.button,
            result_id: spec.result_id,
            name,
            slots: spec.slots,
            rank: spec.rank,
            cat: spec.cat,
        });
    }
    b.mod_loaded = true;
    b.vanilla_loaded = true;
}

fn category_from_json(r: &Recipe, result_id: &str) -> u8 {
    if let Some(c) = r.json.get("category").and_then(|v| v.as_str()) {
        match c {
            "equipment" => return 1,
            "building" | "colored" | "building_blocks" => return 2,
            "redstone" => return 4,
            "misc" => return 3,
            _ => {}
        }
    }
    let id = result_id.strip_prefix("minecraft:").unwrap_or(result_id);
    let equip = ["sword", "pickaxe", "axe", "shovel", "hoe", "helmet", "chestplate", "leggings", "boots", "bow", "crossbow", "arrow", "shield", "fishing_rod", "shears", "flint_and_steel", "mace", "trident"];
    let build = ["planks", "log", "wood", "stairs", "slab", "wall", "fence", "gate", "door", "trapdoor", "brick", "bricks", "stone", "cobble", "sandstone", "quartz", "copper", "glass", "concrete", "terracotta", "wool", "carpet", "glass_pane", "ladder", "scaffolding", "torch", "lantern"];
    if equip.iter().any(|k| id.ends_with(k) || id.contains(&format!("_{k}")) || id.contains(&format!("{k}_"))) {
        return 1;
    }
    if build.iter().any(|k| id.ends_with(k) || id.contains(&format!("_{k}")) || id.contains(&format!("{k}_"))) {
        return 2;
    }
    3
}

fn bench_menu(h:&dyn ClientHost)->Option<MenuRef>{
    let m=h.screen_menu()?;
    let kind=m.kind(h)??;
    (crate::workbench::bench_rank(&kind)>0).then_some(m)
}
fn read_counts(h: &dyn ClientHost) -> BTreeMap<String, u32> {
    let mut counts = BTreeMap::new();
    // Menu slots 0..8 are the crafting grid; slot 9 is the result (never an ingredient).
    // The following 36 slots are the actual player inventory; no armor/offhand.
    let Some(m)=bench_menu(h)else{return counts};
    let total=m.slot_count(h).unwrap_or(0).min(46);
    for i in 0..total{
        if i==9{continue}
        if let Some(Some(s))=m.slot(h,i){
            let id=s.item().id(h);
            if s.count()>0&&!id.is_empty(){*counts.entry(normalize(&id)).or_insert(0)+=s.count();}
        }
    }
    counts
}
pub fn tick(h: &dyn ClientHost) {
    let in_world=h.local_player().is_some();
    let Ok(mut b)=BOOK.lock()else{return};
    if !in_world{
        b.in_world=false;b.entries.clear();b.counts.clear();b.visible.clear();b.mod_loaded=false;b.vanilla_loaded=false;b.dirty=true;
        return
    }
    if !b.in_world{b.in_world=true;b.mod_loaded=false;b.vanilla_loaded=false;b.dirty=true;}
    if !b.open{return}
    let Some(menu)=bench_menu(h)else{b.last_menu_state=None;return};
    if !b.mod_loaded||!b.vanilla_loaded{load_all(h,&mut b);b.selected=None;b.dirty=true;}
    let state=menu.state_id(h);
    if state.is_none()||state!=b.last_menu_state||b.dirty{
        let counts=read_counts(h);
        if b.counts!=counts{b.counts=counts;b.dirty=true;}
        b.last_menu_state=state;
    }
}
pub fn invalidate(){
    if let Ok(mut b)=BOOK.lock(){b.mod_loaded=false;b.vanilla_loaded=false;b.selected=None;b.last_menu_state=None;b.dirty=true;}
}

pub use crate::recipe_match::solve_slots;
fn can_craft(slots:&[Option<Vec<String>>;9],counts:&BTreeMap<String,u32>)->bool{
    solve_slots(slots,counts).is_some()
}

fn rebuild_visible(b: &mut Book, rank: i32) {
    b.visible.clear();
    let tokens: Vec<String> = b.query.to_lowercase().split_whitespace().map(|s| s.to_owned()).collect();
    let mut craftable = Vec::new();
    let mut expected = Vec::new();
    for (idx, entry) in b.entries.iter().enumerate() {
        if entry.rank > rank { continue; }
        if b.tab != 0 && entry.cat != b.tab as u8 { continue; }
        if !tokens.is_empty() {
            let id = entry.result_id.to_lowercase();
            if !tokens.iter().all(|t| entry.name.contains(t) || id.contains(t)) { continue; }
        }
        let ok = can_craft(&entry.slots, &b.counts);
        if ok {
            craftable.push((idx, true));
        } else if !b.filtering {
            expected.push((idx, false));
        }
    }
    // 原版筛选：开启仅可合成，关闭则列出本等级工作台全部配方。
    b.visible.extend(craftable);
    b.visible.extend(expected);
    b.visible_rank = rank;
    b.dirty = false;
}

fn book_button(x: f32, y: f32) -> [f32; 4] {
    [x + 5., y + 49., 20., 18.]
}

pub fn draw(h: &dyn ClientHost, e: &mut ScreenDrawEvent<'_>) {
    let [x, y] = e.origin;
    let mut b = match BOOK.lock() { Ok(b) => b, Err(_) => return };
    if b.open{
        if !b.mod_loaded||!b.vanilla_loaded{load_all(h,&mut b);b.selected=None;b.dirty=true;}
        // 首帧/分类变化同步一次，平时 tick 维护，避免每帧遍历 45 个槽。
        if b.dirty{let counts=read_counts(h);if b.counts!=counts{b.counts=counts;}}
    }
    // 原版合成台的配方书按钮（书图标，位于合成格左侧）。
    let [bx, by, bw, bh] = book_button(x, y);
    if !e.draw.sprite("gui/sprites/recipe_book/button", [0., 0., 20., 18.], [bx, by, bw, bh], None) {
        e.draw.fill([bx, by, bw, bh], 0xff4c8b3f);
        e.draw.fill([bx + 2., by + 2., bw - 4., bh - 4.], 0xffa7d18c);
    }
    if !b.open { return; }
    let x0 = x - BOOK_DX;
    // 原版配方书底图 textures/gui/recipe_book.png。
    if !e.draw.sprite("gui/recipe_book", [0., 0., BOOK_W, 166.], [x0, y, BOOK_W, 166.], None) {
        e.draw.fill([x0, y, BOOK_W, 166.], 0xffc6c6c6);
        e.draw.fill([x0 + 1., y + 1., BOOK_W - 2., 164.], 0xffdadada);
    }
    // 搜索框。
    if !e.draw.sprite("gui/sprites/widget/text_field", [0., 0., 81., 14.], [x0 + 25., y + 13., 81., 14.], None) {
        e.draw.fill([x0 + 25., y + 13., 81., 14.], 0xff1f1f1f);
    }
    let hint = h.translate("gui.recipebook.search_hint").unwrap_or_else(|| "搜索...".to_owned());
    if b.query.is_empty() && !b.searching {
        e.draw.text(&hint, [x0 + 29., y + 16.], 0xffaaaaaa, true);
    } else {
        let caret = if b.searching { "_" } else { "" };
        let mut text = String::new();
        for ch in b.query.chars().rev() {
            let mut trial = String::new();
            trial.push(ch);
            trial.push_str(&text);
            if e.draw.text_width(&trial) + e.draw.text_width(caret) > 72. { break; }
            text = trial;
        }
        text.push_str(caret);
        e.draw.text(&text, [x0 + 29., y + 16.], 0xffffffff, true);
        if b.searching {
            let w = e.draw.text_width(&text).min(74.);
            e.draw.fill([x0 + 29. + w + 1., y + 15., 2., 10.], 0xff404040);
        }
    }
    // 左侧分类页签。
    let icons: [&[&str]; 5] = [
        &["minecraft:compass"],
        &["minecraft:iron_axe", "minecraft:iron_sword"],
        &["minecraft:bricks"],
        &["minecraft:apple", "minecraft:lava_bucket"],
        &["minecraft:redstone"],
    ];
    for i in 0..5usize {
        let tx = x0 - 30.;
        let ty = y + 3. + 27. * i as f32;
        let selected = b.tab == i;
        let left = if selected { -2. } else { 0. };
        let key = if selected { "gui/sprites/recipe_book/tab_selected" } else { "gui/sprites/recipe_book/tab" };
        if !e.draw.sprite(key, [0., 0., 35., 27.], [tx + left, ty, 35., 27.], None) {
            e.draw.fill([tx + left, ty, 35., 27.], if selected { 0xffe6e6e6 } else { 0xffbdbdbd });
        }
        match icons[i] {
            [one] => { if let Some(it) = item(h, one) { e.draw.item(it, [tx + 9. + left, ty + 5.], 16.); } }
            [a, c] => {
                if let Some(it) = item(h, a) { e.draw.item(it, [tx + 3. + left, ty + 5.], 16.); }
                if let Some(it) = item(h, c) { e.draw.item(it, [tx + 14. + left, ty + 5.], 16.); }
            }
            _ => {}
        }
    }
    // 过滤模式标签：可合成配方 / 全部配方。
    let mode = if b.filtering { "可合成配方" } else { "全部配方" };
    e.draw.text(mode, [x0 + 25., y + 1.], if b.filtering { 0xff2f6b2f } else { 0xff9a5a1e }, false);
    let fx = x0 + 110.;
    let fy = y + 12.;
    let filter_sprite = if b.filtering {
        "gui/sprites/recipe_book/filter_enabled"
    } else {
        "gui/sprites/recipe_book/filter_disabled"
    };
    if !e.draw.sprite(filter_sprite, [0., 0., 26., 16.], [fx, fy, 26., 16.], None) {
        e.draw.fill([fx, fy, 26., 16.], if b.filtering { 0xff3f7a35 } else { 0xffb8722a });
    }
    // 当前工作台可制作等级、库存和分类过滤。
    let rank = crate::workbench::bench_rank(e.block);
    if b.dirty || b.visible_rank != rank { rebuild_visible(&mut b, rank); }
    let pages = b.visible.len().div_ceil(PAGE_SIZE).max(1);
    let page = b.page.min(pages - 1);
    b.page = page;
    if b.visible.is_empty() {
        let none = h.translate("mite.recipe_book.empty").unwrap_or_else(|| "暂无可制作配方".to_owned());
        let text = if !b.query.is_empty() {
            if b.filtering { "没有匹配的可合成配方".to_owned() } else { "没有匹配的配方".to_owned() }
        } else if b.filtering {
            none
        } else {
            "暂无可用配方".to_owned()
        };
        e.draw.text(&text, [x0 + 12., y + 72.], 0xff404040, false);
    } else {
        for (i, (idx, craftable)) in b.visible.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE).enumerate() {
            let entry = &b.entries[*idx];
            let sx = x0 + 11. + 25. * (i % 5) as f32;
            let sy = y + 31. + 25. * (i / 5) as f32;
            let spr = if *craftable { "gui/sprites/recipe_book/slot_craftable" } else { "gui/sprites/recipe_book/slot_uncraftable" };
            if !e.draw.sprite(spr, [0., 0., 25., 25.], [sx, sy, 25., 25.], None) {
                e.draw.fill([sx, sy, 25., 25.], if *craftable { 0xffb08a8a } else { 0xff8f8f8f });
            }
            if b.selected == Some(*idx) {
                let c = 0xff4caf50;
                e.draw.fill([sx - 2., sy - 2., 29., 2.], c);
                e.draw.fill([sx - 2., sy + 25., 29., 2.], c);
                e.draw.fill([sx - 2., sy - 2., 2., 29.], c);
                e.draw.fill([sx + 25., sy - 2., 2., 29.], c);
            }
            e.draw.item(entry.result, [sx + 4., sy + 4.], 17.);
        }
    }
    // 翻页箭头和页码（图2 的原版横排页码）。
    if pages > 1 {
        if page > 0 {
            if !e.draw.sprite("gui/sprites/recipe_book/page_backward", [0., 0., 12., 17.], [x0 + 38., y + 137., 12., 17.], None) {
                e.draw.fill([x0 + 38., y + 137., 12., 17.], 0xff8f8f8f);
            }
        }
        if page + 1 < pages {
            if !e.draw.sprite("gui/sprites/recipe_book/page_forward", [0., 0., 12., 17.], [x0 + 93., y + 137., 12., 17.], None) {
                e.draw.fill([x0 + 93., y + 137., 12., 17.], 0xff8f8f8f);
            }
        }
        let ptxt = format!("{}/{}", page + 1, pages);
        let pw = e.draw.text_width(&ptxt);
        e.draw.text(&ptxt, [x0 + 73. - pw / 2., y + 141.], 0xffffffff, true);
    }
}

pub fn click(h: &dyn ClientHost, e: &mut ScreenClickEvent<'_>) -> Option<i32> {
    let [x, y] = e.at;
    let mut b = BOOK.lock().ok()?;
    // 配方书开关保留上次筛选状态。
    if (5.0..25.0).contains(&x) && (49.0..67.0).contains(&y) {
        b.open = !b.open;
        if b.open {
            b.tab = 0;
            b.page = 0;
            b.query.clear();
            b.searching = false;
            b.selected = None;
        } else {
            b.searching = false;
        }
        b.dirty = true;
        return Some(330);
    }
    if !b.open {
        b.searching = false;
        return None;
    }
    let x0 = -BOOK_DX;
    // 搜索框：点一下聚焦，右侧小区域清空输入。
    if (x0 + 25.0..x0 + 106.0).contains(&x) && (13.0..27.0).contains(&y) {
        if (x0 + 96.0..x0 + 106.0).contains(&x) && !b.query.is_empty() {
            b.query.clear();
            b.page = 0;
            b.selected = None;
            b.dirty = true;
        }
        b.searching = true;
        return Some(330);
    }
    b.searching = false;
    // 分类页签。
    for i in 0..5usize {
        let ty = 3. + 27. * i as f32;
        if (x0 - 32.0..x0 + 5.0).contains(&x) && (ty..ty + 27.0).contains(&y) {
            b.tab = i;
            b.page = 0;
            b.selected = None;
            b.dirty = true;
            return Some(330);
        }
    }
    // 切换 可合成配方 / 全部配方。
    if (x0 + 110.0..x0 + 136.0).contains(&x) && (12.0..28.0).contains(&y) {
        b.filtering = !b.filtering;
        b.page = 0;
        b.selected = None;
        b.dirty = true;
        return Some(330);
    }
    // 翻页箭头。
    if (137.0..154.0).contains(&y) {
        if (x0 + 38.0..x0 + 50.0).contains(&x) {
            b.page = b.page.saturating_sub(1);
            b.selected = None;
            return Some(330);
        }
        if (x0 + 93.0..x0 + 105.0).contains(&x) {
            let pages = b.visible.len().div_ceil(PAGE_SIZE).max(1);
            b.page = (b.page + 1).min(pages.saturating_sub(1));
            b.selected = None;
            return Some(330);
        }
    }
    // 配方格：材料不足时点击在合成格里显示所需材料预览；
    // 材料足够时由服务端放置真实材料；保留贝爷点击成品后计时的玩法。
    let pages = b.visible.len().div_ceil(PAGE_SIZE).max(1);
    let page = b.page.min(pages - 1);
    for (i, (idx, craftable)) in b.visible.iter().skip(page * PAGE_SIZE).take(PAGE_SIZE).enumerate() {
        let sx = x0 + 11. + 25. * (i % 5) as f32;
        let sy = 31. + 25. * (i / 5) as f32;
        if (sx..sx + 25.).contains(&x) && (sy..sy + 25.).contains(&y) {
            let idx = *idx;
            let craftable = *craftable;
            b.selected = if craftable { None } else { Some(idx) };
            let button=b.entries[idx].button;
            let all=h.is_key_down("key.keyboard.left.shift")||h.is_key_down("key.keyboard.right.shift");
            return Some(if all{button|crate::workbench::AUTOFILL_ALL_MASK}else{button});
        }
    }
    None
}

/// 材料不足时，把选中配方所需的材料以预览图标画在合成格上（不写入真实槽位）。
pub fn draw_preview(h: &dyn ClientHost, e: &mut ScreenDrawEvent<'_>) {
    let bar = e.data.first().copied().unwrap_or(0);
    let (preview,result) = {
        let mut b = match BOOK.lock() { Ok(b) => b, Err(_) => return };
        if bar > 0 { b.selected = None; return; }
        let Some(idx) = b.selected else { return };
        let Some(entry) = b.entries.get(idx) else { b.selected = None; return };
        let mut left=b.counts.clone();
        let mut out: [Option<(String,bool)>; 9] = std::array::from_fn(|_| None);
        for (i, cell) in entry.slots.iter().enumerate() {
            if let Some(cands) = cell {
                if let Some(id)=cands.iter().find(|id|left.get(*id).copied().unwrap_or(0)>0){
                    *left.get_mut(id).unwrap()-=1;
                    out[i]=Some((id.clone(),false));
                }else if let Some(id)=cands.first(){out[i]=Some((id.clone(),true));}
            }
        }
        (out,entry.result)
    };
    let [x, y] = e.origin;
    let Some(menu)=bench_menu(h)else{return};
    for (i, cell) in preview.iter().enumerate() {
        let Some((id,missing)) = cell else { continue };
        let Some(it) = item(h, id) else { continue };
        let sx = x + 30. + 18. * (i % 3) as f32 + 1.;
        let sy = y + 17. + 18. * (i / 3) as f32 + 1.;
        // Native slots are drawn afterwards. Don't paint a ghost over a real input stack.
        if menu.slot(h,i).flatten().is_some(){continue}
        e.draw.fill([sx,sy,16.,16.],if *missing{0x88aa3333}else{0x44555555});
        e.draw.item(it, [sx, sy], 16.);
    }
    if menu.slot(h,9).flatten().is_none(){
        e.draw.fill([x+124.,y+35.,16.,16.],0x44555555);
        e.draw.item(result,[x+124.,y+35.],16.);
    }
}


fn is_our_screen(screen: &ScreenView<'_>) -> bool {
    screen.menu.is_some_and(|m| m == "mite:timed_workbench" || m.starts_with("mite:workbench_"))
}

/// 配方书搜索框的键盘输入（Backspace 删除、Enter 结束输入）。
pub fn key_pressed_pre(e: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if !is_our_screen(e.screen) { return Flow::Continue; }
    let Ok(mut b) = BOOK.lock() else { return Flow::Continue };
    if !b.open || !b.searching { return Flow::Continue; }
    match e.key {
        "key.keyboard.backspace" => {
            if b.query.pop().is_some() {
                b.page = 0;
                b.selected = None;
                b.dirty = true;
            }
            Flow::Cancel
        }
        "key.keyboard.delete" => {
            if !b.query.is_empty() {
                b.query.clear();
                b.page = 0;
                b.selected = None;
                b.dirty = true;
            }
            Flow::Cancel
        }
        _ => Flow::Continue,
    }
}

/// 配方书搜索框的字符输入（支持中文输入法提交的字符）。
pub fn char_typed_pre(e: &mut ScreenCharTypedPreEvent<'_>) -> Flow {
    if !is_our_screen(e.screen) || e.c.is_control() { return Flow::Continue; }
    let Ok(mut b) = BOOK.lock() else { return Flow::Continue };
    if !b.open || !b.searching { return Flow::Continue; }
    if b.query.chars().count() >= 32 { return Flow::Cancel; }
    b.query.push(e.c);
    b.page = 0;
    b.selected = None;
    b.dirty = true;
    Flow::Cancel
}

pub fn screen_closing() {
    if let Ok(mut b) = BOOK.lock() {
        b.searching = false;
        b.last_menu_state=None;
    }
}

