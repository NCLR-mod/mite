// 僵尸模板的渲染分支不会读取内容包实体贴图；亡魂/食尸鬼等仍由本模组换皮。
// 0.4.41: 恢复 0.4.35 验证过的 post 阶段绘制，避免 2.1.0 pre 阶段画出的模型不显示。
use mod_api::*;
use std::sync::Mutex;

#[derive(Default)]
pub struct Skins(Mutex<(Option<ModelPart>,Option<ModelPart>,Option<ModelPart>,Option<ModelPart>)>);
fn sprite(kind:&str)->Option<&'static str>{
    Some(match kind {
        "mite:revenant"=>"mite:entity/revenant",
        "mite:ghoul"=>"mite:entity/ghoul",
        "mite:wight"=>"mite:entity/wight",
        "mite:shadow"=>"mite:entity/shadow",
        "mite:zombie_lord"=>"mite:entity/zombie_lord",
        "mite:zombie_pigman_lord"=>"mite:entity/zombie_pigman_lord",
        _=>return None,
    })
}
fn pose_parts(part:&mut ModelPart,poses:&PosedParts){
    for (name,child) in part.children_mut(){
        if let Some(slot)=HumanoidPart::ALL.into_iter().find(|h|h.model_name()==name){
            if let Some(p)=poses.get(slot){child.load_pose(p.pose);}
        }
        pose_parts(child,poses);
    }
}
fn hide_existing(model:&ModelPart,mask:&mut HiddenParts){
    for (name,child) in model.children(){
        if let Some(slot)=HumanoidPart::ALL.into_iter().find(|h|h.model_name()==name){mask.hide(slot);}
        hide_existing(child,mask);
    }
}
impl Skins {
    pub fn reload(&self,h:&dyn ClientHost){
        let adult=h.bake_layer("minecraft:zombie#main");
        let baby=h.bake_layer("minecraft:zombie_baby#main");
        if let Ok(mut v)=self.0.lock(){*v=(adult,baby,h.bake_layer("minecraft:wolf#main"),h.bake_layer("minecraft:wolf_baby#main"));}
    }
    pub fn pre(&self,e:&mut RenderLivingPreEvent){
        let Some(asset)=sprite(e.entity.kind)else{return};
        if e.entity.death_time>0{return}
        let Ok(v)=self.0.lock()else{return};
        let Some(base)=(if e.entity.baby{&v.1}else{&v.0}).as_ref()else{return};
        let empty=ModelPart::new(vec![],vec![],PartPose::ZERO);
        if e.draw.model_part(&empty,asset,0xffffff){
            hide_existing(base,e.hidden);
        }
    }
    pub fn post(&self,e:&mut RenderLivingPostEvent){
        let Some(asset)=sprite(e.entity.kind)else{return};
        let Some(poses)=e.parts else{return};
        if e.entity.death_time>0||poses.get(HumanoidPart::Body).is_none_or(|p|p.visible){return}
        let Ok(v)=self.0.lock()else{return};
        let Some(mut tree)=(if e.entity.baby{&v.1}else{&v.0}).clone()else{return};
        pose_parts(&mut tree,poses);
        e.draw.push();
        e.draw.scale([1.,-1.,-1.]);
        e.draw.translate([0.,-1.501,0.]);
        let _=e.draw.model_part(&tree,asset,if e.entity.hurt_time>0{0xff8c8c}else{0xffffff});
        e.draw.pop();
    }
}

/// WolfRenderer does not look at the custom entity type's base texture.
fn wolf_sprite(kind:&str)->Option<&'static str>{
    Some(match kind{
        "mite:hellhound"=>"mite:entity/hellhound",
        "mite:dire_wolf"=>"mite:entity/dire_wolf",
        _=>return None,
    })
}
fn wolf_pose(tree:&mut ModelPart,w:f32,speed:f32,yaw:f32,pitch:f32){
    for (name,part) in tree.children_mut(){
        let mut pose=part.store_pose();
        if name=="head"{pose.y_rot+=yaw.to_radians();pose.x_rot+=pitch.to_radians();}
        if name.ends_with("_leg"){
            let phase=if name=="left_hind_leg"||name=="right_front_leg"{std::f32::consts::PI}else{0.};
            pose.x_rot+=(w*0.6662+phase).cos()*1.4*speed;
        }
        if name=="tail"{pose.y_rot+=(w*0.6662).cos()*speed;}
        part.load_pose(pose);
        wolf_pose(part,w,speed,yaw,pitch);
    }
}
impl Skins{
    pub fn wolf_pre(&self,e:&mut RenderLivingPreEvent)->Flow{
        let Some(asset)=wolf_sprite(e.entity.kind)else{return Flow::Continue};
        let Ok(models)=self.0.lock()else{return Flow::Continue};
        let Some(mut wolf)=(if e.entity.baby{models.3.clone()}else{models.2.clone()})else{return Flow::Continue};
        let ent=e.entity;
        wolf_pose(&mut wolf,ent.walk_position,ent.walk_speed,ent.head_yaw,ent.pitch);
        e.draw.push();
        let unit=if ent.kind=="mite:dire_wolf"{1.10}else{1.};
        e.draw.scale([unit,-unit,-unit]);
        e.draw.translate([0.,-1.501,0.]);
        let ok=e.draw.model_part(&wolf,asset,if ent.hurt_time>0{0xff8c8c}else{0xffffff});
        e.draw.pop();
        if ok{Flow::Cancel}else{Flow::Continue}
    }
}
