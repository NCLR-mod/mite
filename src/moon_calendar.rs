#[repr(u8)]
#[derive(Clone,Copy,PartialEq,Eq,Debug)]
pub enum Moon { Normal, Blood, Harvest, Blue, Dog }
pub const DAY:i64=24_000;
pub fn date(t:i64)->(i64,i64){(t.max(0)/DAY+1,t.max(0)%DAY)}
pub fn night(t:i64)->bool {let hour=date(t).1; hour>=13_000 && hour<=23_000}
pub fn blood(d:i64)->bool{d>0&&d!=64&& d%(if d<64{16}else{8})==0}
pub fn moon(d:i64)->Moon{
    if d==64 {Moon::Blue}
    else if blood(d){Moon::Blood}
    else if blood(d.saturating_add(3)){Moon::Harvest}
    else if d==60{Moon::Dog}
    else{Moon::Normal}
}
impl Moon {
    pub fn label(self)->&'static str{
        match self {Self::Normal=>"普通月相",Self::Blood=>"血月",Self::Harvest=>"丰收月",Self::Blue=>"蓝月",Self::Dog=>"月晕（蓝月前兆）"}
    }
    pub fn from(v:u8)->Self{match v{1=>Self::Blood,2=>Self::Harvest,3=>Self::Blue,4=>Self::Dog,_=>Self::Normal}}
}
pub fn weather(m:Moon,t:i64)->Option<(bool,i32)>{
    let hour=date(t).1;
    match m{
        Moon::Blood if hour<13_000=>Some((true,(13_000-hour) as i32)),
        Moon::Blood|Moon::Blue=>Some((false,(24_000-hour) as i32)),
        Moon::Harvest if night(t)=>Some((false,(24_000-hour) as i32)),
        _=>None
    }
}
pub fn exposure(active:bool,count:i32,seconds:i32)->i32{
    let count=count.clamp(0,seconds+1);
    if active{(count+1).min(seconds+1)}else{(count-1).max(0)}
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]fn dates(){
        assert_eq!(date(0),(1,0));
        for d in [16,32,48,72,80,88,96,104,112,120,136,160,256]{assert_eq!(moon(d),Moon::Blood);}
        for d in [13,29,45,69,77,85,93,101,109,117,133,157,253]{assert_eq!(moon(d),Moon::Harvest);}
        assert_eq!(moon(61),Moon::Normal);
        assert_eq!(moon(64),Moon::Blue);
        assert_eq!(moon(60),Moon::Dog);
        for d in [1,15,17,31,33,59,62,63,65,127,129]{assert_eq!(moon(d),Moon::Normal);}
        assert!(!night(12999));assert!(night(13000));assert!(night(23000));assert!(!night(0));
        assert_eq!(weather(Moon::Blood,12000),Some((true,1000)));
        assert_eq!(weather(Moon::Harvest,12000),None);
        assert_eq!(weather(Moon::Blue,13000),Some((false,11000)));
    }
    #[test]fn timer(){
        assert_eq!(exposure(false,0,1800),0);
        assert_eq!(exposure(true,1799,1800),1800);
        assert_eq!(exposure(false,1400,1800),1399);
    }
}
