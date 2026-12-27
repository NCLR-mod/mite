use std::{collections::{BTreeMap,BTreeSet},fs,path::PathBuf};
use horizon_core::{nbt::Tag,random::LegacyRandom,noise::DensityVolume};
use horizon_world::{heightmap::HeightmapType, registry::{BlockRegistry,BlockStateId},worldgen::{
    anchor::WorldGenerationContext,block_feature::FeatureBlockBindings,feature::{FeatureBlocks,FeatureWorld},
    feature_catalog::FeatureCatalog,feature_sort::FeatureIdentity,
    placement::{FeaturePlacer,PlacementContext,PlacementQueryError},tags::TagDefinitions,
}};
struct Rock {
    block:BlockStateId,
    out:BTreeMap<[i32;3],BlockStateId>,
    accepts:bool,
}
impl FeatureWorld for Rock {
    type Error=PlacementQueryError;
    fn block(&mut self,p:[i32;3])->Result<BlockStateId,Self::Error>{Ok(*self.out.get(&p).unwrap_or(&self.block))}
    fn set_block(&mut self,p:[i32;3],s:BlockStateId,_:i32)->Result<bool,Self::Error>{self.out.insert(p,s);Ok(true)}
}
impl PlacementContext for Rock {
    fn generation(&self)->WorldGenerationContext{WorldGenerationContext::new(-64,384,63)}
    fn min_y(&mut self)->Result<i32,PlacementQueryError>{Ok(-64)}
    fn max_y(&mut self)->Result<i32,PlacementQueryError>{Ok(319)}
    fn height(&mut self,_:HeightmapType,_:i32,_:i32)->Result<i32,PlacementQueryError>{Ok(70)}
    fn block_state(&mut self,p:[i32;3])->Result<BlockStateId,PlacementQueryError>{self.block(p)}
    fn set_section_block(&mut self,p:[i32;3],s:BlockStateId)->Result<(),PlacementQueryError>{self.out.insert(p,s);Ok(())}
    fn top_feature(&self)->Option<FeatureIdentity>{Some(FeatureIdentity(0))}
    fn biome_allows_feature(&mut self,_:[i32;3],_:FeatureIdentity)->Result<bool,PlacementQueryError>{Ok(self.accepts)}
}
fn main(){
    let root=PathBuf::from(std::env::args_os().nth(1).expect("path to mod's unpacked data/mite"));
    let mut names=vec!["minecraft:air","minecraft:cave_air","minecraft:void_air","minecraft:stone","minecraft:deepslate","minecraft:mycelium","minecraft:cobweb","minecraft:brown_mushroom","minecraft:red_mushroom",
       "minecraft:cobblestone","minecraft:bedrock","minecraft:end_stone","minecraft:obsidian","minecraft:dirt","mite:mithril_ore","mite:adamantium_ore","mite:deepslate_mithril_ore","mite:deepslate_adamantium_ore","mite:mantle","mite:silver_ore","mite:deepslate_silver_ore"];
    let vanilla=["coal","copper","iron","gold","redstone","lapis","diamond","emerald"];
    let names_owned:Vec<_>=vanilla.iter().flat_map(|m|[format!("minecraft:{m}_ore"),format!("minecraft:deepslate_{m}_ore")]).collect();
    names.extend(names_owned.iter().map(String::as_str));
    let reg=BlockRegistry::from_nbt(&Tag::compound([
        ("DataVersion",Tag::Int(horizon_world::DATA_VERSION)),
        ("states",Tag::List(names.iter().map(|s|Tag::compound([("id",Tag::String((*s).into()))])).collect())),
        ("defaults",Tag::compound(names.iter().enumerate().map(|(i,s)|(*s,Tag::Int(i as i32))))),
    ])).unwrap();
    let text=|file:&str|fs::read_to_string(root.join("worldgen").join(file)).unwrap();
    let settings:serde_json::Value=serde_json::from_str(&text("noise_settings/underworld_stone.json")).unwrap();
    let noises=BTreeMap::from([("mite:underworld_chambers".into(),text("noise/underworld_chambers.json"))]);
    let mut densities=horizon_world::worldgen::density::DensityRegistry::from_json(&noises,&BTreeMap::new()).unwrap();
    let r=horizon_world::worldgen::router::NoiseRouter::from_json(&settings["noise_router"].to_string(),&mut densities).unwrap();
    let integer=BTreeSet::new();
    let codec=horizon_world::registry::BlockStateJsonCodec::new(&reg,integer).unwrap();
    let mut lib=horizon_world::worldgen::material_condition::MaterialRuleLibrary::from_json(
       &BTreeMap::from([("mite:underworld_stone".into(),text("material_rule/underworld_stone.json"))]),
       &horizon_world::worldgen::material_condition::MaterialConditionRegistry::from_json(&BTreeMap::new()).unwrap(),&codec,densities,41,false).unwrap();
    let router=lib.compile_router(r).unwrap();
    let _rule=lib.rule("mite:underworld_stone").unwrap();
    let vol=DensityVolume::new([16,384,16],[0,-64,0],[1,1,1]).unwrap();
    let mut sampled=vec![0.;vol.size()];
    let clock=std::time::Instant::now();
    router.get(horizon_world::worldgen::router::RouterField::FinalDensity)
        .sample_volume(&mut horizon_core::density::SamplerContext::default(),&mut sampled,vol).unwrap();
    assert!(sampled.iter().all(|n|n.is_finite()));
    println!("PASS native bulk noise chunk: {} finite samples in {:?}",vol.size(),clock.elapsed());
    let cave=router.get(horizon_world::worldgen::router::RouterField::FinalDensity);
    let mut cx=horizon_core::density::SamplerContext::default();
    let mut air=0;
    let mut stone=0;
    for x in (-128..128).step_by(4){for z in (-128..128).step_by(4){
        assert!(cave.sample_value(&mut cx,[x,-64,z]).unwrap()>0.0);
        assert!(cave.sample_value(&mut cx,[x,319,z]).unwrap()>0.0);
        for y in (-54..280).step_by(4){
            if cave.sample_value(&mut cx,[x,y,z]).unwrap()>0.0{stone+=1}else{air+=1};
        }
    }}
    assert!(air>10000&&stone>air);
    println!("PASS closed roof and floor, dry cave density: {air} open vs {stone} solid samples");
    let tags=BTreeMap::from([
       ("minecraft:stone_ore_replaceables".into(),vec!["minecraft:stone".into()]),
       ("minecraft:deepslate_ore_replaceables".into(),vec!["minecraft:deepslate".into()]),
    ]);
    let binding=FeatureBlockBindings::with_tags(&reg,BTreeSet::new(),&tags).unwrap();
    let basic=FeatureBlocks::from_registry(&reg).unwrap();
    let mut features=BTreeMap::new();
    let mut placements=BTreeMap::new();
    let placed_ids:Vec<_>=["mithril_ore","adamantium_ore","deepslate_mithril_ore","deepslate_adamantium_ore","mantle","silver_ore","deepslate_silver_ore"].into_iter().map(str::to_owned)
        .chain(vanilla.iter().map(|m|format!("underworld_ore_{m}"))).collect();
    for k in placed_ids {
        let id=format!("mite:{k}");
        features.insert(id.clone(),fs::read_to_string(root.join("worldgen/feature").join(format!("{k}.json"))).unwrap());
        placements.insert(id,fs::read_to_string(root.join("worldgen/placed_feature").join(format!("{k}.json"))).unwrap());
    }
    let decor=["mycelium","cobweb","brown_mushroom","red_mushroom"];
    for k in decor{
        let name=format!("underworld_{k}");let id=format!("mite:{name}");
        features.insert(id.clone(),text(&format!("feature/{name}.json")));
        placements.insert(id,text(&format!("placed_feature/{name}.json")));
    }
    let catalog=FeatureCatalog::from_resources(&features,&placements,&TagDefinitions::default()).unwrap();
    for k in decor{
        let id=format!("mite:underworld_{k}");
        let _stage=catalog.placed_feature_with_blocks(&serde_json::to_string(&id).unwrap(),&binding).unwrap();
    }
    println!("PASS all four native cave ecology feature configs decode");
    let mod_cases=[
         ("mithril_ore","minecraft:stone",-4,31),("deepslate_mithril_ore","minecraft:deepslate",-63,2),
         ("adamantium_ore","minecraft:stone",-4,43),("deepslate_adamantium_ore","minecraft:deepslate",-63,-10),
         ("mantle","minecraft:deepslate",-64,-56),
         ("silver_ore","minecraft:stone",-5,70),("deepslate_silver_ore","minecraft:deepslate",-62,6),
    ];
    let vanilla_cases:Vec<_>=vanilla.iter().flat_map(|m|[
       (format!("underworld_ore_{m}"),"minecraft:stone",format!("minecraft:{m}_ore"),-64,200),
       (format!("underworld_ore_{m}"),"minecraft:deepslate",format!("minecraft:deepslate_{m}_ore"),-64,200)]).collect();
    for (k,substrate,expected_name,low,high) in mod_cases.into_iter().map(|(k,r,lo,hi)|(k.to_owned(),r,format!("mite:{k}"),lo,hi)).chain(vanilla_cases){
        let id=format!("mite:{k}");
        let stage=catalog.placed_feature_with_blocks(&serde_json::to_string(&id).unwrap(),&binding).unwrap();
        let expected=reg.default_state(&expected_name).unwrap();
        let dry=reg.default_state(substrate).unwrap();
        let dirt=reg.default_state("minecraft:dirt").unwrap();
        let mut veins=0;
        for seed in 0..48{
            let mut positive=Rock{block:dry,out:BTreeMap::new(),accepts:true};
            FeaturePlacer::new().place_with_biome_check(&stage.placement,&mut positive,&mut LegacyRandom::new(seed),[0,0,0],FeatureIdentity(0),|w,r,p|stage.feature.place(w,r,p,basic)).unwrap();
            assert!(positive.out.iter().all(|(p,&s)|s==expected&&p[1]>=low&&p[1]<=high+3),"unexpected ore position or state");
            veins+=positive.out.len();
            for mut negative in [Rock{block:dry,out:BTreeMap::new(),accepts:false},Rock{block:dirt,out:BTreeMap::new(),accepts:true}]{
                FeaturePlacer::new().place_with_biome_check(&stage.placement,&mut negative,&mut LegacyRandom::new(seed),[0,0,0],FeatureIdentity(0),|w,r,p|stage.feature.place(w,r,p,basic)).unwrap();
                assert!(negative.out.is_empty(),"placed in invalid biome or replacement block");
            }
        }
        assert!(veins>0,"no blocks placed for {id} on {substrate}");
        println!("PASS {id} on {substrate}: {veins} ore writes over 48 seeds; denied biome and wrong substrate give zero");
    }
}
