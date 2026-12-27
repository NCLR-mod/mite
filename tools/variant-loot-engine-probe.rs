use std::{collections::BTreeSet,path::PathBuf};
use horizon_core::random::LegacyRandom;
use horizon_world::loot::{EntityLootParams,LootData,LootDamage,LootEntity,LootStack,PackOverlay};

fn roll(d:&LootData,r:&mut LegacyRandom,id:&str,player:bool,source:&str,kind:&str,looting:i32)->Vec<LootStack>{
    let a=LootEntity::new(source);
    let params=EntityLootParams{this:LootEntity::new(&format!("mite:{id}")),
        player:player.then(||LootEntity::new("minecraft:player")),
        damage:Some(LootDamage{kind:kind.into(),source:Some(a.clone()),direct:Some(a)}),luck:0.};
    d.roll_death_entity(&format!("mite:entities/{id}"),r,&params,&mut |_,name,_|{
        assert_eq!(name,"minecraft:looting");looting
    })
}
fn total(rows:&[LootStack],id:&str)->i32{
    rows.iter().filter(|s|s.item==id).map(LootStack::get_count).sum()
}
fn main(){
    let root=PathBuf::from(std::env::args_os().nth(1).expect("unpacked .hmod path"));
    let defaults=horizon_world::item_defaults::read(&root).unwrap();
    // Read the real packed loot files using the target's loot parser/evaluator.
    let d=LootData::load(&root,&PackOverlay::NONE,&defaults).unwrap();
    for k in ["revenant","ghoul","wight","shadow","longdead","longdead_guardian","bone_lord","ancient_bone_lord",
              "wood_spider","demon_spider","phase_spider","infernal_creeper"]{
        assert!(d.has_table(&format!("mite:entities/{k}")),"missing {k}");
    }
    assert!(!d.has_table("minecraft:entities/zombie"));
    assert!(!d.has_table("minecraft:entities/skeleton"));
    assert!(!d.has_table("minecraft:entities/creeper"));
    let mut rng=LegacyRandom::new(49213);
    for (id,baseline,bonus) in [("revenant",0.10,0.22),("wight",0.025,0.055)]{
        for (lv,expected) in [(0,baseline),(3,bonus)]{
            let mut count=0;
            let mut seen=BTreeSet::new();
            for _ in 0..24000{
                let rows=roll(&d,&mut rng,id,true,"minecraft:player","minecraft:player_attack",lv);
                let rare:Vec<_>=rows.iter().filter(|st|st.item.ends_with("_nugget")).collect();
                assert!(rare.len()<=1 && rare.iter().all(|st|st.get_count()==1));
                for st in rare{count+=1;seen.insert(st.item.clone());}
            }
            assert_eq!(seen.len(),4);
            let p=count as f64/24000.0;
            assert!((p-expected).abs()<0.012,"{id} looting {lv}: {p} != {expected}");
        }
        for _ in 0..2000{
            for (p,src,kind) in [(true,"minecraft:player","minecraft:fall"),(false,"minecraft:zombie","minecraft:mob_attack")]{
                assert!(roll(&d,&mut rng,id,p,src,kind,3).iter().all(|st|st.item=="minecraft:rotten_flesh"));
            }
        }
    }
    for (id,ammo,max) in [("longdead","ancient_metal_arrow",1),("longdead_guardian","ancient_metal_arrow",1),
                            ("bone_lord","rusted_iron_arrow",4),("ancient_bone_lord","rusted_iron_arrow",4)]{
        let ammo=format!("mite:{ammo}");
        let mut arrows=0;
        for _ in 0..3000{
            let rows=roll(&d,&mut rng,id,true,"minecraft:player","minecraft:player_attack",3);
            assert!(rows.iter().all(|s|s.item=="minecraft:bone"||s.item==ammo));
            let n=total(&rows,&ammo);assert!((0..=max).contains(&n));arrows+=n;
        }
        assert!(arrows>0);
    }
    let mut max0=0;
    let mut max3=0;
    for _ in 0..4000{
        let shots=roll(&d,&mut rng,"infernal_creeper",false,"minecraft:skeleton","minecraft:arrow",0);
        assert_eq!(shots.iter().filter(|s|s.item.starts_with("minecraft:music_disc_")).count(),1);
        for (level,max) in [(0,&mut max0),(3,&mut max3)]{
            let rows=roll(&d,&mut rng,"infernal_creeper",true,"minecraft:player","minecraft:player_attack",level);
            assert!(rows.iter().all(|s|s.item=="minecraft:gunpowder"));
            *max=(*max).max(total(&rows,"minecraft:gunpowder"));
        }
    }
    assert_eq!((max0,max3),(3,6));
    for _ in 0..1000{
        for id in ["ghoul","shadow"]{
            assert!(roll(&d,&mut rng,id,true,"minecraft:player","minecraft:player_attack",0).is_empty());
        }
        for (id,max) in [("wood_spider",1),("demon_spider",2),("phase_spider",0)]{
            let rows=roll(&d,&mut rng,id,true,"minecraft:player","minecraft:player_attack",0);
            assert!(total(&rows,"minecraft:spider_eye")<=1 && total(&rows,"minecraft:string")<=max);
            assert!(roll(&d,&mut rng,id,false,"minecraft:zombie","minecraft:mob_attack",0).is_empty());
        }
    }
    for k in ["jelly","blob","ooze","pudding"]{
        for size in [1,2,4]{
            let params=EntityLootParams{this:LootEntity{cube_size:Some(size),..LootEntity::new(&format!("mite:{k}"))},..Default::default()};
            let r=d.roll_death_entity(&format!("mite:entities/{k}"),&mut rng,&params,&mut |_,_,_|0);
            assert_eq!(total(&r,&format!("mite:{k}_sphere")),i32::from(size==1),"{k} size {size}");
        }
    }
    for (kind,item) in [("clay_golem","clay"),("clay_golem_hardened","terracotta"),("earth_elemental_obsidian","obsidian"),("earth_elemental_stone_magma","cobblestone")]{
        assert_eq!(total(&roll(&d,&mut rng,kind,true,"minecraft:player","minecraft:player_attack",0),&format!("minecraft:{item}")),1);
    }
    println!("PASS: NCLR native loot evaluator: gelatinous size gates, elemental form drops and previous 12 tables, rare nugget probabilities + Looting, fall/no-player exclusions, metal arrows, Infernal powder + skeleton-only records, spider distributions; vanilla tables not overridden");
}
