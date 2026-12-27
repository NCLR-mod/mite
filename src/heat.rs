// B0.3.13 TileEntityFurnaceTrans and ItemBlazeCoal.
// Machine advancement is independent of menu state and uses server game ticks.
pub const HEAT_MAX: u8 = 5;
pub const BLAZE_COAL_TICKS: u32 = 6_800;
pub const COAL_BLOCK_BASE_TICKS: u32 = 2_000;
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct HeatState {
    pub fuel: u32,
    pub heat: u8,
    pub progress: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Work {
    pub required: u8,
    pub base_ticks: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Fuel {
    pub heat: u8,
    pub ticks: u32,
}
pub const BLAZE_COAL: Fuel = Fuel { heat: HEAT_MAX, ticks: BLAZE_COAL_TICKS };
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default)]
pub struct Effect { pub consume_fuel: bool, pub smelt_one: bool }
pub fn tick(s: &mut HeatState, work: Option<Work>, fuel: Option<Fuel>, obstructed: bool) -> Effect {
    if obstructed && s.fuel != 1 {
        *s = HeatState::default();
        return Effect::default();
    }
    s.fuel = s.fuel.saturating_sub(1);
    let mut effect = Effect::default();
    if s.fuel == 0 {
        s.heat = 0;
        if let (Some(w), Some(f)) = (work, fuel)
            && (w.required..=HEAT_MAX).contains(&f.heat) && f.ticks > 0
        {
            s.fuel = f.ticks;
            s.heat = f.heat;
            effect.consume_fuel = true;
        }
    }
    if let Some(w) = work && s.fuel > 0 && s.heat >= w.required && s.heat > 0 {
        let limit = (w.base_ticks / u32::from(s.heat)).max(1);
        s.progress = s.progress.saturating_add(1);
        if s.progress >= limit {
            s.progress = 0;
            effect.smelt_one = true;
        }
    } else {
        s.progress = 0;
    }
    effect
}
#[cfg(test)]
mod tests {
    use super::*;
    const COAL_BLOCK: Work=Work{required:5,base_ticks:COAL_BLOCK_BASE_TICKS};
    #[test] fn heat_five_advances_at_five_x_and_consumes_once() {
        let mut s=HeatState::default();
        assert_eq!(tick(&mut s,Some(COAL_BLOCK),Some(BLAZE_COAL),false),Effect{consume_fuel:true,smelt_one:false});
        assert_eq!(s.fuel,6800);
        for _ in 1..399 { assert!(!tick(&mut s,Some(COAL_BLOCK),Some(BLAZE_COAL),false).smelt_one); }
        assert_eq!(tick(&mut s,Some(COAL_BLOCK),Some(BLAZE_COAL),false),Effect{consume_fuel:false,smelt_one:true});
        assert_eq!(s.fuel,6401);
    }
    #[test] fn lesser_fuel_is_not_consumed() {
        let mut s=HeatState::default();
        assert_eq!(tick(&mut s,Some(COAL_BLOCK),Some(Fuel{heat:4,ticks:50}),false),Effect::default());
        assert_eq!(s,HeatState::default());
    }
    #[test] fn full_output_or_no_recipe_clears_progress() {
        let mut s=HeatState{fuel:100,heat:5,progress:398};
        assert_eq!(tick(&mut s,None,Some(BLAZE_COAL),false),Effect::default());
        assert_eq!(s,HeatState{fuel:99,heat:5,progress:0});
        assert_eq!(tick(&mut s,Some(COAL_BLOCK),None,false),Effect::default());
        assert_eq!(s.progress,1);
    }
    #[test] fn no_reload_refund_and_obstruction_extinguishes() {
        let mut s=HeatState{fuel:42,heat:5,progress:20};
        let saved=s;
        assert!(!tick(&mut s,Some(COAL_BLOCK),None,false).consume_fuel);
        assert_eq!(s.fuel,saved.fuel-1);
        assert_eq!(tick(&mut s,Some(COAL_BLOCK),Some(BLAZE_COAL),true),Effect::default());
        assert_eq!(s,HeatState::default());
    }
}
