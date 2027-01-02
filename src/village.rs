// Adapt the vanilla shepherd's wool purchases to the port's shard currency.
// No replacement merchant UI, no per-tick villager scans.
use mod_api::*;
const SHARD:&str="mite:emerald_shard";
const WOOL:&str="minecraft:white_wool";
fn stack(h:&dyn Host,id:&str,count:u32)->Option<ItemStack>{
    ItemStack::new(h.item_key(&Identifier::parse(id).ok()?)?,count)
}
pub fn interact(h:&mut dyn ServerHost,e:&EntityInteractEvent<'_>){
    if e.kind!="minecraft:villager"||e.entity<=0||e.hand!=Hand::Main{return}
    let Some(ent)=h.entity(e.entity as u32)else{return};
    let Some(m)=h.merchant(ent)else{return};
    if m.profession(h).as_deref()!=Some("minecraft:shepherd")||m.trading_player(h).is_some(){return}
    let Some(shard)=stack(h,SHARD,1)else{return};
    let Some(mut offers)=m.offers(h)else{return};
    let mut bootstrap=false;
    if offers.is_empty(){
        // The host only rolls its native offers on getOffers() through add_offer
        // or on a normal first trade. This small white-wool fallback initializes
        // them before the trading menu is sent. Remove it if redundant below.
        let Some(wool)=stack(h,WOOL,4)else{return};
        if m.add_offer(h,MerchantOffer::new(ItemCost::new(wool),None,shard.clone(),16,2,0.)).ok()!=Some(true){return}
        let Some(loaded)=m.offers(h)else{return};offers=loaded;
        bootstrap=true;
    }
    let last=offers.len().saturating_sub(1);
    let mut white_converted=false;
    for (i,mut offer) in offers.into_iter().enumerate(){
        let id=offer.base_cost_a.stack.item().id(h);
        if !id.starts_with("minecraft:")||!id.ends_with("_wool")||offer.cost_b.is_some()
            ||offer.result.item().id(h)!="minecraft:emerald"{continue}
        let Some(cost)=stack(h,&id,4)else{continue};
        // Keep uses, max uses, XP and existing restock state; adjust the
        // old emerald-denominated demand to the new four-wool offer.
        offer.base_cost_a=ItemCost::new(cost);
        offer.result=shard.clone();offer.demand=0;offer.special_price_diff=0;offer.price_multiplier=0.;
        if m.set_offer(h,i as u32,offer).ok()==Some(true)&&id==WOOL{white_converted=true;}
    }
    if bootstrap&&white_converted{
        // Confirm the last offer is exactly the bootstrap entry. Never
        // remove a native or another mod's unrelated trade.
        if m.offers(h).and_then(|v|v.into_iter().last()).is_some_and(|o|
            o.result.item().id(h)==SHARD&&o.base_cost_a.stack.item().id(h)==WOOL&&o.uses==0&&o.max_uses==16){
            let _=m.remove_offer(h,last as u32);
        }
    }
}

pub fn traded(h:&mut dyn ServerHost,e:&TradeWithVillagerEvent<'_>){
    if e.kind!="minecraft:villager"||e.offer.result.item().id(h)!=SHARD||
        !e.offer.base_cost_a.stack.item().id(h).ends_with("_wool"){return}
    let player=h.entity(e.merchant).and_then(|ent|h.merchant(ent)).and_then(|m|m.trading_player(h))
        .or_else(||h.players().acting_player());
    if let Some(p)=player{if let Ok(id)=Identifier::parse("mite:progress/wool_trade"){let _=p.award_advancement(h,&id,Some("trade"));}}
}
