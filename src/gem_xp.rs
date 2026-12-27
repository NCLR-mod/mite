use mod_api::*;
pub const fn points(name:&str)->u32{
    // R196 ItemRock.getExperienceValueWhenSacrificed; values are XP points, not levels.
    match name.as_bytes(){
        b"minecraft:lapis_lazuli"=>25,
        b"minecraft:quartz"=>50,
        b"minecraft:emerald"=>250,
        b"minecraft:diamond"=>500,
        _=>0,
    }
}
pub fn use_item(h:&mut dyn ServerHost,e:&mut RightClickItemEvent<'_>)->Flow{
    if !matches!(e.click.hand,Hand::Main){return Flow::Continue}
    let xp=points(&e.click.stack.item().id(h));
    if xp==0{return Flow::Continue}
    let Some(p)=h.player(e.click.player)else{return Flow::Continue};
    if !matches!(p.game_mode(h),Some(GameMode::Survival|GameMode::Adventure)){return Flow::Continue}
    let result=h.transaction(|h,_|{
        let slot=u32::try_from(p.selected_slot(h).ok_or(())?).map_err(|_|())?;
        if slot>8{return Err(())}
        let current=h.living(p.entity()).and_then(|l|l.hand_item(h,Hand::Main)).ok_or(())?;
        if &current!=e.click.stack||points(&current.item().id(h))!=xp{return Err(())}
        p.set_inventory_slot(h,slot,current.shrink(1)).map_err(|_|())?;
        if !p.give_experience_points(h,xp){return Err(())}
        Ok(())
    });
    if result.is_ok(){
        let _=p.action_bar(h,Text::literal(format!("获得 {xp} 点经验")));
        *e.cancellation_result=InteractionResult::Consume;
        Flow::Cancel
    }else{Flow::Continue}
}
