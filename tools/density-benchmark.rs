// Native density-only benchmark. The candidate is loaded from the generated
// pack's JSON, while the baseline is the 0.4.3 graph (excluding its carvers).
use horizon_core::{
    density::{DensitySampler,SamplerContext,TilingMode,graph::{DensityCompiler,DensityGraph,FunctionId,GraphBinary,GraphUnary,GraphNode,NoiseId}},
    geometry::Axis,noise::{DensityVolume,NormalNoise},
};
use serde_json::{json,Value};
use std::{collections::BTreeMap,fs,path::Path,sync::Arc,time::{Duration,Instant}};
fn tree(g:&mut DensityGraph,noises:&BTreeMap<String,NoiseId>,v:&Value)->FunctionId{
    if let Some(n)=v.as_f64(){return g.insert(GraphNode::Constant(n as f32)).unwrap()}
    let ty=v["type"].as_str().unwrap();
    let node=match ty {
        "minecraft:gradient" => {
            assert_eq!(v["axis"],"y");
            GraphNode::Gradient{axis:Axis::Y,tiling:TilingMode::ClampToEdge,
                from:v["from_coordinate"].as_i64().unwrap() as i32,to:v["to_coordinate"].as_i64().unwrap() as i32,
                low:v["from_value"].as_f64().unwrap() as f32,high:v["to_value"].as_f64().unwrap() as f32}
        },
        "minecraft:noise" => {
            let z=g.insert(GraphNode::Constant(0.)).unwrap();
            GraphNode::Noise{noise:noises[v["noise"].as_str().unwrap()],xz_scale:v["xz_scale"].as_f64().unwrap(),
                y_scale:v["y_scale"].as_f64().unwrap(),shift_x:z,shift_y:z,shift_z:z}
        },
        "minecraft:interpolated"=>GraphNode::Interpolated{input:tree(g,noises,&v["input"]),
            xz:v["cell_size_xz"].as_i64().unwrap() as i32,y:v["cell_size_y"].as_i64().unwrap() as i32},
        "minecraft:constant"=>GraphNode::Constant(v["value"].as_f64().unwrap() as f32),
        "minecraft:beardifier"=>GraphNode::Constant(0.),
        "minecraft:abs"=>GraphNode::Unary{kind:GraphUnary::Abs,input:tree(g,noises,&v["input"])},
        "minecraft:max"|"minecraft:min"|"minecraft:add"|"minecraft:mul"=>GraphNode::Binary{kind:match ty{
            "minecraft:max"=>GraphBinary::Maximum,"minecraft:min"=>GraphBinary::Minimum,
            "minecraft:mul"=>GraphBinary::Multiply,_=>GraphBinary::Add},
            left:tree(g,noises,&v["left"]),right:tree(g,noises,&v["right"])},
        _=>panic!("unsupported density node {ty}"),
    };
    g.insert(node).unwrap()
}
fn sampler(shape:&Value,specs:&[(String,Value)],seed:i64)->Arc<dyn DensitySampler>{
    let mut g=DensityGraph::new();
    let mut noises=BTreeMap::new();
    for (name,data) in specs{
        let mut p=NormalNoise::builder();
        p.set_base_octave(data["base_octave"].as_i64().unwrap() as i32);
        p.set_octave_count(data["octave_count"].as_i64().unwrap() as i32).unwrap();
        for (i,v) in data["amplitude_modifiers"].as_array().unwrap().iter().enumerate(){
            p.set_amplitude_modifier(i as i32,v.as_f64().unwrap()).unwrap();
        }
        noises.insert(name.clone(),g.register_noise(name.clone(),p.build().unwrap()).unwrap());
    }
    let shape=tree(&mut g,&noises,shape);
    DensityCompiler::new_seeded(g,seed,false).get_sampler(shape).unwrap()
}
#[derive(Default)]
struct Counts { time:Duration, faces:usize, sections:usize, deep:usize, upper:usize, top:usize, mid:usize, air:usize, dungeon:[usize;2] }
fn sample(density:&dyn DensitySampler,x:i32,z:i32,m:&mut Counts,check_seal:bool){
    let vol=DensityVolume::new([16,384,16],[x,-64,z],[1,1,1]).unwrap();
    let mut data=vec![0.;vol.size()];
    let mut ctx=SamplerContext::default();
    let start=Instant::now();
    density.sample_volume(&mut ctx,&mut data,vol).unwrap();
    m.time+=start.elapsed();
    assert!(data.iter().all(|v|v.is_finite()));
    let mut active=[false;24];
    let air=|x,y,z|data[vol.index([x,y,z]).unwrap()]<=0.;
    for x in 0..16{for z in 0..16{for y in 0..384{
        let open=air(x,y,z);
        if open && check_seal {assert!(y>3&&y<380,"bedrock enclosure opened");}
        if open {m.air+=1;}
        if open && (204..236).contains(&y){m.upper+=1;}
        if open && (274..350).contains(&y){m.top+=1;}
        if open && (8..54).contains(&y){m.deep+=1;}
        if open && (80..159).contains(&y){m.mid+=1;}
        for (nx,ny,nz) in [(x+1,y,z),(x,y+1,z),(x,y,z+1)]{
            if nx<16&&ny<384&&nz<16&&air(nx,ny,nz)!=open{
                m.faces+=1;
                active[y/16]=true;active[ny/16]=true;
            }
        }
    }}}
    // Probe geometrically valid anchors for native MonsterRoomFeature:
    // one to five two-block entrances, with a solid floor and ceiling.
    // This is an opportunity count, not a count of actually placed dungeons.
    for (tier,(first,last)) in [(20,51),(204,235)].into_iter().enumerate(){
        for x in 4..12{for z in 4..12{for y in first..=last{
            let mut candidate=false;
            for (rx,rz) in [(3,3),(3,4),(4,3),(4,4)]{
                let mut holes=0;
                let mut solid=true;
                'room:for nx in x-rx..=x+rx{for nz in z-rz..=z+rz{
                    if air(nx,y-1,nz)||air(nx,y+4,nz){solid=false;break 'room}
                    if (nx==x-rx||nx==x+rx||nz==z-rz||nz==z+rz)&&air(nx,y,nz)&&air(nx,y+1,nz){holes+=1;}
                }}
                if solid&&(1..=5).contains(&holes){candidate=true;break}
            }
            m.dungeon[tier]+=usize::from(candidate);
        }}}
    }
    m.sections+=active.iter().filter(|&&v|v).count();
}
fn main(){
    let read=|path:&str|->Value{serde_json::from_slice(&fs::read(Path::new("mite/pack/data/mite/worldgen").join(path)).unwrap()).unwrap()};
    let newer=read("noise_settings/underworld_stone.json");
    let biome=read("biome/underworld_caverns.json");
    assert_eq!(biome["carvers"],json!([]));
    let old=json!({"type":"minecraft:interpolated","cell_size_xz":8,"cell_size_y":16,"input":{"type":"minecraft:max",
        "left":{"type":"minecraft:add","left":0.09,"right":{"type":"minecraft:noise","noise":"mite:underworld_chambers","xz_scale":3.1,"y_scale":4.1}},
        "right":{"type":"minecraft:max","left":{"type":"minecraft:gradient","axis":"y","from_coordinate":-64,"to_coordinate":-48,"from_value":1,"to_value":-1},
        "right":{"type":"minecraft:gradient","axis":"y","from_coordinate":192,"to_coordinate":240,"from_value":-1,"to_value":1}}}});
    let old_noise=[("mite:underworld_chambers".into(),json!({"base_octave":-7,"octave_count":3,"amplitude_modifiers":[1.,0.48,0.12]}))];
    let new_noise=[("mite:underworld_chambers".into(),read("noise/underworld_chambers.json")),
        ("mite:underworld_tunnels_a".into(),read("noise/underworld_tunnels_a.json")),
        ("mite:underworld_tunnels_b".into(),read("noise/underworld_tunnels_b.json"))];
    let mut totals:[Counts;2]=Default::default();
    for (trial,seed) in [41,2026,781267].into_iter().enumerate(){
       let engines=[sampler(&old,&old_noise,seed),sampler(&newer["noise_router"]["final_density"],&new_noise,seed)];
       let before=[totals[1].deep,totals[1].upper];
       for n in 0..49 {
           let x=(n%7-3)*16+trial as i32*224;
           let z=(n/7-3)*16-trial as i32*112;
           for j in 0..2{
              let i=(n as usize+j)%2;
              sample(&*engines[i],x,z,&mut totals[i],i==1);
           }
       }
       assert!(totals[1].deep-before[0]>15_000&&totals[1].upper-before[1]>15_000,
           "seed {seed} no workable natural openings in the deep/upper gameplay bands");
       assert!(totals[1].top>15_000 && totals[1].mid>50_000,
           "seed {seed} stone layer is still blank: top={} mid={}", totals[1].top, totals[1].mid);
    }
    let [a,b]=totals;
    println!("147 chunks, native density only: faces {} -> {}, sections with geometry {} -> {}, density sampling {:?} -> {:?}",
      a.faces,b.faces,a.sections,b.sections,a.time,b.time);
    let cells=147u64*16*16*384;
    let air_pct=100.0*b.air as f64/cells as f64;
    println!("total air {:.1}% (old {}), stone mid air {}, stone top air {}, deep air {}, upper cave air {}",
      air_pct,a.air,b.mid,b.top,b.deep,b.upper);
    println!("native dungeon anchor geometry: {:?} -> {:?}",a.dungeon,b.dungeon);
    assert!((15.0..=25.0).contains(&air_pct),"cave density out of budget: {:.1}%",air_pct);
    assert!(b.dungeon[0]>100 && b.dungeon[1]>100,"dungeon anchor geometry too rare: {:?}",b.dungeon);
    assert!(b.sections<147*21,"too many carved sections: {}",b.sections);
    assert!(b.faces<147*6000,"too many surface faces: {}",b.faces);
}
