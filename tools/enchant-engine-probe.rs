use std::{path::PathBuf,sync::Arc};
use horizon_items::{enchant::Enchantments,items::ItemStack};
fn main(){
 let root=PathBuf::from(std::env::args_os().nth(1).unwrap());
 let defaults=horizon_world::item_defaults::read(&root).unwrap();
 horizon_items::enchant::register_damage_effects(vec!["mite:piercing_damage".into()]);
 let registry=Enchantments::load(&root,&defaults).unwrap();
 for (id,item,slot) in [
     ("stun","vibranium_war_hammer","mainhand"),("vampiric","vibranium_sword","mainhand"),
     ("regeneration","vibranium_chestplate","chest"),("speed","vibranium_boots","feet"),
 ] {
  let id=format!("mite:{id}");
  let e=registry.get(&id).expect("loaded native enchantment");
  assert_eq!(e.max_level,5);
  assert!(registry.in_tag("minecraft:in_enchanting_table",&id));
  assert!(e.supported.contains(&format!("mite:{item}")));
  assert_eq!(&e.slots,&[slot]);
 }
 for (name,n) in [("arrow_recovery",5),("stun",5),("fishing_fortune",5),("fertility",5),("tree_felling",5),("vampiric",5),("speed",5),("regeneration",5),("free_action",4),("quickness",5),("true_flight",5),("poison",5),("disarming",5),("piercing",5),("harvesting",5),("butchering",3),("endurance",4),("vibranium_looting",5),("vibranium_fortune",5),("vibranium_protection",5),("vibranium_thorns",5),("vibranium_fire_protection",5),("vibranium_feather_falling",5),("armor_unbreaking",5),("vibranium_sharpness",7)]{
     assert_eq!(registry.get(&format!("mite:{name}")).unwrap_or_else(||panic!("missing {name}")).max_level,n);
 }
 let thorns=registry.get("mite:vibranium_thorns").unwrap();
 assert_eq!(thorns.max_level,5);
 assert_eq!(&thorns.slots,&["chest"]);
 assert_eq!(thorns.supported,vec!["mite:vibranium_chestplate"]);
 let unbreaking=registry.get("mite:armor_unbreaking").unwrap();
 assert!(unbreaking.supported.contains(&"minecraft:iron_chestplate".to_string()));
 assert!(!unbreaking.supported.contains(&"minecraft:chainmail_chestplate".to_string()));
 assert!(!unbreaking.supported.contains(&"mite:vibranium_chestplate".to_string()));
 let mut boots=ItemStack::new("mite:vibranium_boots",1);
 boots.data_mut().enchantments = vec![(Arc::from("mite:speed"),3)];
 let rows=registry.attributes(&boots);
 assert!(rows.iter().any(|a|a.0=="minecraft:movement_speed"&&a.3=="add_multiplied_total"&&(a.2-0.15).abs()<1e-6));
 assert_eq!(registry.get("mite:vampiric").unwrap().native_post_attack.len(),1);
 assert_eq!(registry.get("mite:stun").unwrap().native_post_attack.len(),1);
 println!("PASS: native enchantment registry/tag loader and 0.15 movement modifier for boots III.");
}
