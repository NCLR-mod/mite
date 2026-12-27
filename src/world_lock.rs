use mod_api::*;
use std::sync::atomic::{AtomicI32,Ordering};

/// 0 = 尚未判定，1 = 生存世界（困难锁定/禁作弊/禁创造），2 = 创造世界（不限制）。
static STATE:AtomicI32=AtomicI32::new(0);

/// 写在世界（主世界）存档里的锁定状态，跨重启保留。
static LOCK:AttachmentType<i32>=AttachmentType{
    namespace:"mite",name:"survival_lock",default:||0,
    codec:Some(AttachmentCodec{
        encode:|v|{
            let mut c=Compound::new();
            c.insert("v".into(),Tag::Int(*v));
            Ok(c)
        },
        decode:|c:&Compound|match c.get(&"v".into()){
            Some(Tag::Int(v))=>Ok(*v),
            _=>Err(AttachmentError::Decode),
        },
    }),
    copy_on_death:false,sync:false,
};

pub fn reset(){STATE.store(0,Ordering::Relaxed);}
fn locked()->bool{STATE.load(Ordering::Relaxed)==1}

/// 首次进入主世界时按世界创建时的游戏模式确定规则：生存/冒险锁定，创造不限制。
fn ensure(h:&mut dyn ServerHost,uuid:u128)->i32{
    let cur=STATE.load(Ordering::Relaxed);
    if cur!=0{return cur}
    if h.dimension()!="minecraft:overworld"{return 0}
    let Some(p)=h.player(uuid)else{return 0};
    let stored=LOCK.get_existing(h,Holder::Level).ok().flatten().unwrap_or(0);
    let state=if stored==1||stored==2{stored}else{
        let state=match p.game_mode(h){
            Some(GameMode::Creative)=>2,
            Some(GameMode::Survival|GameMode::Adventure|GameMode::Spectator)=>1,
            None=>return 0,
        };
        let _=LOCK.set(h,Holder::Level,state);
        state
    };
    STATE.store(state,Ordering::Relaxed);
    state
}

fn force_hard(h:&mut dyn ServerHost,p:PlayerRef){
    let hard=p.level(h).and_then(|l|l.difficulty(h)).is_some_and(|d|d=="hard");
    if !hard{let _=h.commands().run_command("difficulty hard");}
}

/// 每 tick 维持困难难度；若被外部改成创造/旁观则拉回生存。
pub fn player_tick(h:&mut dyn ServerHost,p:PlayerRef){
    let before=STATE.load(Ordering::Relaxed);
    if ensure(h,p.uuid())!=1{return}
    if before==0{let _=h.player_resend_command_tree(p);}
    force_hard(h,p);
    if matches!(p.game_mode(h),Some(GameMode::Creative|GameMode::Spectator)){
        let _=p.set_game_mode(h,GameMode::Survival);
    }
}

/// 生存锁定世界禁止玩家输入任何作弊指令。
pub fn command(h:&mut dyn ServerHost,e:&mut PlayerCommandEvent<'_>)->Flow{
    if ensure(h,e.player)!=1{return Flow::Continue}
    e.replies.push(Text::literal("生存模式已锁定：无法使用作弊指令"));
    Flow::Cancel
}

/// 生存锁定世界清空客户端命令树，避免玩家看到/补全作弊指令。
pub fn commands_sent(h:&mut dyn ServerHost,e:&mut PlayerCommandsSentEvent<'_>){
    if ensure(h,e.player)==1{e.names.clear();}
}

/// 生存锁定世界禁止切换到创造或旁观模式。
pub fn game_mode_changed(h:&mut dyn ServerHost,e:&mut PlayerGameModeChangedEvent<'_>)->Flow{
    if ensure(h,e.player)==1&&matches!(*e.to,GameMode::Creative|GameMode::Spectator){
        e.cancelled=true;
        return Flow::Cancel
    }
    Flow::Continue
}

/// 玩家/菜单把难度改离困难时立刻改回困难。
pub fn difficulty_changed(h:&mut dyn ServerHost,e:&mut DifficultyChangedEvent<'_>){
    if locked()&&e.to!="hard"{
        let _=h.commands().run_command("difficulty hard");
    }
}

/// 锁定世界像极限模式一样在界面上禁止打开世界选项（难度/模式/作弊/LAN）与 F3+F4 模式切换。
pub fn screen_opening(_h:&dyn ClientHost,e:&mut ScreenOpeningEvent<'_>)->Option<ScreenOpening>{
    if locked()&&matches!(e.new.id,"world_options"|"game_mode_switcher"){
        return Some(ScreenOpening::Cancel)
    }
    None
}

/// 暂停菜单直接移除“世界选项”按钮，避免玩家在锁定世界看到可点击的难度/模式入口。
pub fn screen_init_post_v2(_h:&dyn ClientHost,e:&mut ScreenInitPostV2Event<'_>){
    if locked()&&e.screen.id=="paused"{
        e.children.retain(|c|c.id!="world-options");
    }
}
