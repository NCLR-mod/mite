use std::{fs,path::{Path,PathBuf}};
use horizon_items::recipe_sources::{qualified,sources};
use horizon_world::loot::PackOverlay;
fn seed(root:&Path,id:&str,output:&str,kind:&str){
 let path=root.join("data/minecraft/recipe");
 fs::create_dir_all(&path).unwrap();
 fs::write(path.join(format!("{id}.json")),format!(
   r#"{{"type":"minecraft:{kind}","ingredients":["minecraft:iron_ingot"],"result":{{"id":"{output}","count":1}}}}"#
 )).unwrap();
}
fn main(){
 let root=PathBuf::from(std::env::args_os().nth(1).unwrap());
 fs::write(root.join(horizon_items::content_namespaces::MARKER),br#"["mite"]"#).unwrap();
 for m in ["wooden","stone","copper","iron","golden","diamond","netherite"] {
   for t in ["sword","pickaxe","axe","hoe","shovel","spear","helmet","chestplate","leggings","boots"] {
     let id=format!("{m}_{t}");
     seed(&root,&id,&format!("minecraft:{id}"),"crafting_shaped");
   }
 }
 // Exercise output based filtering of a differently named recipe, including
 // variants within another serializer (smithing is filtered before parsing).
 seed(&root,"an_alternate_diamond","minecraft:diamond_pickaxe","smithing_transform");
 seed(&root,"turtle_helmet","minecraft:turtle_helmet","crafting_shaped");
 seed(&root,"enchanting_table","minecraft:enchanting_table","crafting_shaped");
 for id in ["flint_and_steel","torch","crafting_table","stone_slab","spyglass","shield"]{
   seed(&root,id,&format!("minecraft:{id}"),"crafting_shapeless");
 }
 let rows=sources(&root,&PackOverlay::NONE).unwrap();
 let result=|name:&str|rows.iter().find(|(i,_)|qualified(i)==name)
    .and_then(|(_,r)|r["result"]["id"].as_str());
 for m in ["wooden","stone","copper","iron","golden","diamond","netherite"]{
    for t in ["sword","pickaxe","axe","hoe","shovel","spear"]{assert_eq!(result(&format!("minecraft:{m}_{t}")),None);}
 }
 for m in ["copper","iron","golden","diamond","netherite"]{
    for t in ["helmet","chestplate","leggings","boots"]{assert_eq!(result(&format!("minecraft:{m}_{t}")),None);}
 }
 assert_eq!(result("minecraft:an_alternate_diamond"),None);
 assert_eq!(result("minecraft:turtle_helmet"),None);
 assert_eq!(result("minecraft:enchanting_table"),Some("mite:diamond_enchanting_table"));
 for id in ["emerald_enchanting_table","legacy_enchanting_table","flint_pickaxe","copper_pickaxe","iron_pickaxe",
            "iron_chestplate","copper_chestplate","mithril_pickaxe","disassembly_table","timed_workbench"]{
   let id=format!("mite:{id}");
   let output=if id=="mite:legacy_enchanting_table"{"mite:diamond_enchanting_table"}else{&id};
   assert_eq!(result(&id),Some(output));
 }
 for id in ["flint_and_steel","torch","crafting_table","stone_slab","spyglass","shield"]{
   let id=format!("minecraft:{id}");assert_eq!(result(&id),Some(id.as_str()));
 }
 println!("PASS: real recipe-source loader suppresses native gear, replaces the diamond table recipe, keeps MITE progression and unrelated recipes.");
}
