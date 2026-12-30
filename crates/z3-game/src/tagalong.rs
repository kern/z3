//! Native follower logic.
use crate::fields as at;
use crate::swim_state::SwimAxis;
use crate::{cel, game::Game, position::SplitCoordinate};

const FLAGS: [u8; 4] = [0x20, 0x10, 0x30, 0x20];
const HISTORY_X: SplitCoordinate = SplitCoordinate::new(at::FOLLOWER_X_LO, at::FOLLOWER_X_HI);
const HISTORY_Y: SplitCoordinate = SplitCoordinate::new(at::FOLLOWER_Y_LO, at::FOLLOWER_Y_HI);
const ANCILLA_X: SplitCoordinate = SplitCoordinate::new(at::ANCILLA_X_LO, at::ANCILLA_X_HI);
const ANCILLA_Y: SplitCoordinate = SplitCoordinate::new(at::ANCILLA_Y_LO, at::ANCILLA_Y_HI);
const SPRITE_X: SplitCoordinate = SplitCoordinate::new(at::SPRITE_X_LO, at::SPRITE_X_HI);
const SPRITE_Y: SplitCoordinate = SplitCoordinate::new(at::SPRITE_Y_LO, at::SPRITE_Y_HI);

const TAB5: [u8; 15] = [0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const TAB4: [u8; 15] = [0, 0, 3, 3, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
const TIMED_TYPES: [u8; 3] = [5, 9, 10];
const TIMED_DELAYS: [u16; 3] = [0xdf3, 0x6f9, 0xdf3];
const TIMED_MESSAGES: [u16; 3] = [0x20, 0x108, 0x11d];
const INDOOR_INFOS: [TagalongMessageInfo; 12] = [
    TagalongMessageInfo::new(0x1ef0, 0x288, 1, 0x99, 4),
    TagalongMessageInfo::new(0x1e58, 0x2f0, 2, 0x9a, 4),
    TagalongMessageInfo::new(0x1ea8, 0x3b8, 4, 0x9b, 4),
    TagalongMessageInfo::new(0xcf8, 0x25b, 1, 0x21, 1),
    TagalongMessageInfo::new(0xcf8, 0x39d, 2, 0x21, 1),
    TagalongMessageInfo::new(0xc78, 0x238, 4, 0x21, 1),
    TagalongMessageInfo::new(0xa30, 0x2f8, 1, 0x22, 1),
    TagalongMessageInfo::new(0x178, 0x550, 1, 0x23, 1),
    TagalongMessageInfo::new(0x168, 0x4f8, 2, 0x2a, 1),
    TagalongMessageInfo::new(0x1bd8, 0x16fc, 1, 0x124, 6),
    TagalongMessageInfo::new(0x1520, 0x167c, 1, 0x124, 6),
    TagalongMessageInfo::new(0x5ac, 0x4fc, 1, 0x29, 1),
];
const OUTDOOR_INFOS: [TagalongMessageInfo; 5] = [
    TagalongMessageInfo::new(0x3c0, 0x730, 1, 0x9d, 4),
    TagalongMessageInfo::new(0x648, 0xf50, 0, 0xffff, 10),
    TagalongMessageInfo::new(0x6c8, 0xd78, 1, 0xffff, 10),
    TagalongMessageInfo::new(0x688, 0xc78, 2, 0xffff, 10),
    TagalongMessageInfo::new(0xe8, 0x90, 0, 0x28, 14),
];
const INDOOR_OFFSETS: [usize; 8] = [0, 3, 6, 7, 9, 10, 11, 12];
const OUTDOOR_OFFSETS: [usize; 4] = [0, 1, 4, 5];
const INDOOR_ROOMS: [u16; 7] = [0xf1, 0x61, 0x51, 2, 0xdb, 0xab, 0x22];
const OUTDOOR_ROOMS: [u16; 3] = [3, 0x5e, 0];
#[derive(Clone, Copy)]
struct SprXy {
    y1: i8,
    x1: i8,
    y2: i8,
    x2: i8,
}
const fn xy(y1: i8, x1: i8, y2: i8, x2: i8) -> SprXy {
    SprXy { y1, x1, y2, x2 }
}
const SPR_XY: [SprXy; 56] = [
    xy(-2, 0, 0, 0),
    xy(-2, 0, 0, 0),
    xy(-2, 0, 0, 0),
    xy(-2, 0, 0, 0),
    xy(-1, 0, 1, 0),
    xy(-1, 0, 1, 0),
    xy(-1, 0, 1, 0),
    xy(-1, 0, 1, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(1, 0, 0, 0),
    xy(1, 0, 0, 0),
    xy(1, 0, 0, 0),
    xy(1, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, -3, 0, 0),
    xy(0, 3, 0, 0),
    xy(1, 0, 0, 0),
    xy(1, 0, 0, 0),
    xy(1, -3, 1, 0),
    xy(1, 3, 1, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 1, 0),
    xy(0, 0, 1, 0),
    xy(0, 0, 1, 0),
    xy(0, 0, 1, 0),
    xy(-1, 0, 0, 0),
    xy(-1, 0, 0, 0),
    xy(-1, 0, 0, 0),
    xy(-1, 0, 0, 0),
    xy(0, 0, 1, 0),
    xy(0, 0, 1, 0),
    xy(0, 0, 1, 0),
    xy(0, 0, 1, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(0, 0, 0, 0),
    xy(2, 0, 0, 0),
    xy(2, 0, 0, 0),
    xy(2, -1, 0, 0),
    xy(2, 1, 0, 0),
    xy(3, 0, 1, 0),
    xy(3, 0, 1, 0),
    xy(3, -1, 1, 0),
    xy(3, 1, 1, 0),
];
#[derive(Clone, Copy)]
struct TransferFlags {
    upper: u8,
    lower: u8,
    flags: u8,
}
const fn df(upper: u8, lower: u8, flags: u8) -> TransferFlags {
    TransferFlags {
        upper,
        lower,
        flags,
    }
}
const TRANSFER_FLAGS: [TransferFlags; 16] = [
    df(0x20, 0xc0, 0),
    df(0, 0xa0, 0),
    df(0x40, 0x60, 0),
    df(0x40, 0x60, 0x44),
    df(0x20, 0xc0, 4),
    df(0, 0xa0, 4),
    df(0x40, 0x80, 0),
    df(0x40, 0x80, 0x44),
    df(0x20, 0xe0, 0),
    df(0, 0xe0, 0),
    df(0x40, 0xe0, 0),
    df(0x40, 0xe0, 0x44),
    df(0x20, 0xe0, 4),
    df(0, 0xe0, 4),
    df(0x40, 0xe0, 4),
    df(0x40, 0xe0, 0x40),
];
const DRAW_PALS: [u8; 14] = [0, 4, 4, 4, 4, 0, 7, 4, 4, 3, 4, 4, 4, 4];
const DRAW_OFFS: [u16; 14] = [
    0, 0, 0x80, 0x80, 0x80, 0, 0, 0xc0, 0xc0, 0x100, 0x180, 0x180, 0x140, 0x140,
];
const SPR_INFO: [u8; 24] = [
    0xd8, 0x24, 0xd8, 0x64, 0xd9, 0x24, 0xd9, 0x64, 0xda, 0x24, 0xda, 0x64, 0xc8, 0x22, 0xc8, 0x62,
    0xc9, 0x22, 0xc9, 0x62, 0xca, 0x22, 0xca, 0x62,
];
const SPR_OFFS0: [u16; 2] = [0x170, 0xc0];
const SPR_OFFS1: [u16; 2] = [0x1c0, 0x110];

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ProjectSpeed {
    pub x: u8,
    pub y: u8,
}
pub trait TagalongHooks {
    fn enhanced_features0(&self) -> u32;
    fn project_speed_towards_player(
        &mut self,
        game: &mut Game<'_>,
        ancilla: usize,
        speed: u8,
    ) -> ProjectSpeed;
    fn ancilla_move_y(&mut self, game: &mut Game<'_>, ancilla: usize);
    fn ancilla_move_x(&mut self, game: &mut Game<'_>, ancilla: usize);
    fn show_text_message(&mut self, game: &mut Game<'_>);
    fn add_super_bomb_explosion(&mut self, game: &mut Game<'_>, kind: u8, arg: u8) -> i32;
    fn old_man_revert_to_sprite(&mut self, game: &mut Game<'_>, history: usize);
    fn sprite_spawn_dynamically(&mut self, game: &mut Game<'_>, source: usize, kind: u8) -> i32;
    fn sprite_prep_load_properties(&mut self, game: &mut Game<'_>, sprite: usize);
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TagalongMessageInfo {
    pub y: u16,
    pub x: u16,
    pub bit: u16,
    pub message: u16,
    pub tagalong: u16,
}
impl TagalongMessageInfo {
    const fn new(y: u16, x: u16, bit: u16, message: u16, tagalong: u16) -> Self {
        Self {
            y,
            x,
            bit,
            message,
            tagalong,
        }
    }
}

#[must_use]
pub fn is_following(r: &Game<'_>) -> bool {
    r.get_u8(at::FLAG_IS_LINK_IMMOBILIZED) == 0
        && r.get_u8(at::SUBMODULE_INDEX) != 10
        && !(r.get_u8(at::MAIN_MODULE_INDEX) == 9 && r.get_u8(at::SUBMODULE_INDEX) == 0x23)
        && !(r.get_u8(at::MAIN_MODULE_INDEX) == 14
            && matches!(r.get_u8(at::SUBMODULE_INDEX), 1 | 2))
}
#[must_use]
pub fn validate_message_freedom(r: &Game<'_>) -> bool {
    matches!(r.get_u8(at::LINK_PLAYER_HANDLER_STATE), 0 | 4 | 17)
        && (r.get_u8(at::BUTTON_MASK_B_Y) & 0x80
            | r.get_u8(at::SWORD_RAISED_POSE)
            | r.get_u8(at::LINK_ITEM_IN_HAND)
            | r.get_u8(at::LINK_POSITION_MODE)
            | r.get_u8(at::FLAG_IS_ANCILLA_TO_PICK_UP)
            | r.get_u8(at::FLAG_IS_SPRITE_TO_PICK_UP)
            | r.get_u8(at::LINK_STATE_BITS)
            | r.get_u8(at::LINK_GRABBING_WALL))
            == 0
}

pub fn initialize<H: TagalongHooks>(r: &mut Game<'_>, hooks: &H) {
    let y = r.get_u16(at::LINK_Y_COORD);
    let x = r.get_u16(at::LINK_X_COORD);
    HISTORY_Y.set_pixels(r, 0, y);
    HISTORY_X.set_pixels(r, 0, x);
    r.set_u8(
        at::FOLLOWER_LAYERBITS,
        FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2
            | r.get_u8(at::LINK_DIRECTION_FACING) >> 1,
    );
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 64);
    for a in [
        at::FOLLOWER_VAR2,
        at::FOLLOWER_VAR1,
        at::FOLLOWER_VAR3,
        at::FOLLOWER_VAR4,
        at::LINK_SPEED_SETTING,
    ] {
        r.set_u8(a, 0)
    }
    if hooks.enhanced_features0() & 4 != 0 {
        r.set_u8(at::LINK_PLAYER_HANDLER_STATE, 0);
        r.set_u8(at::LINK_IS_RUNNING, 0);
    }
}

pub fn move_towards_link<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    loop {
        let j = usize::from(r.get_u8(at::FOLLOWER_VAR1));
        for (dst, src) in [
            (at::ANCILLA_Y_LO, at::FOLLOWER_Y_LO),
            (at::ANCILLA_Y_HI, at::FOLLOWER_Y_HI),
            (at::ANCILLA_X_LO, at::FOLLOWER_X_LO),
            (at::ANCILLA_X_HI, at::FOLLOWER_X_HI),
        ] {
            r.set_u8(dst + 9, r.get_u8(src + j));
        }
        let speed = hooks.project_speed_towards_player(r, 9, 24);
        r.set_u8(at::ANCILLA_X_VEL + 9, speed.x);
        r.set_u8(at::ANCILLA_Y_VEL + 9, speed.y);
        hooks.ancilla_move_y(r, 9);
        hooks.ancilla_move_x(r, 9);
        let x = ANCILLA_X.pixels(r, 9);
        let y = ANCILLA_Y.pixels(r, 9);
        if ad(x, r.get_u16(at::LINK_X_COORD)) < 2 && ad(y, r.get_u16(at::LINK_Y_COORD)) < 2 {
            return;
        }
        let k = r.get_u8(at::FOLLOWER_VAR1).wrapping_add(1);
        r.set_u8(at::FOLLOWER_VAR1, k);
        if k == 18 {
            return;
        }
        let k = usize::from(k);
        HISTORY_Y.set_pixels(r, k, y);
        HISTORY_X.set_pixels(r, k, x);
        r.set_u8(
            at::FOLLOWER_LAYERBITS + k,
            FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2 | 1,
        );
    }
}

pub fn sprite_become_follower<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H, k: usize) {
    r.set_u8(at::FOLLOWER_VAR5, 0);
    let y = SPRITE_Y.pixels(r, k).wrapping_sub(6);
    let x = SPRITE_X.pixels(r, k).wrapping_add(1);
    HISTORY_Y.set_pixels(r, 0, y);
    HISTORY_X.set_pixels(r, 0, x);
    r.set_u8(
        at::FOLLOWER_LAYERBITS,
        FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2 | 1,
    );
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 64);
    for a in [
        at::FOLLOWER_VAR1,
        at::FOLLOWER_VAR2,
        at::FOLLOWER_VAR3,
        at::FOLLOWER_VAR4,
        at::LINK_SPEED_SETTING,
        at::FOLLOWER_VAR5,
        at::FOLLOWER_DROPPED,
    ] {
        r.set_u8(a, 0);
    }
    move_towards_link(r, hooks);
}

pub fn main<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    let follower = r.get_u8(at::FOLLOWER_INDICATOR);
    if follower == 0 {
        return;
    }
    if follower == 14 {
        handle_trigger(r, hooks);
        return;
    }
    let j = TIMED_TYPES.iter().position(|&v| v == follower);
    if let Some(j) = j
        && r.get_u8(at::SUBMODULE_INDEX) == 0
        && !(j == 2 && r.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0)
    {
        let timer = r.get_u16(at::MESSAGE_TIMER).wrapping_sub(1);
        r.set_u16(at::MESSAGE_TIMER, timer);
        if (timer as i16) < 0 {
            if !validate_message_freedom(r) {
                r.set_u16(at::MESSAGE_TIMER, 0);
            } else {
                r.set_u16(at::MESSAGE_TIMER, TIMED_DELAYS[j]);
                r.set_u16(at::DIALOGUE_MESSAGE_INDEX, TIMED_MESSAGES[j]);
                hooks.show_text_message(r);
            }
        }
    }
    if j != Some(0) {
        no_timed_message(r, hooks);
    }
}

pub fn no_timed_message<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if r.get_u8(at::FOLLOWER_DROPPED) != 0 {
        not_following(r, hooks);
        return;
    }
    let follower = r.get_u8(at::FOLLOWER_INDICATOR);
    let aux = r.get_u8(at::LINK_AUXILIARY_STATE);
    let may_drop = if follower == 12 {
        aux == 0
    } else if follower == 13 {
        !(aux == 2 || r.get_u8(at::PLAYER_NEAR_PIT_STATE) == 2)
    } else {
        false
    };
    let input_drop = may_drop
        && r.get_u8(at::SUBMODULE_INDEX) == 0
        && aux != 1
        && r.get_u8(at::LINK_STATE_BITS) & 0x80 == 0
        && r.get_u8(at::FOLLOWER_VAR5) == 0
        && r.get_u8(at::FOLLOWER_VAR3) == 0
        && r.get_i8(at::FOLLOWER_Z + usize::from(r.get_u8(at::FOLLOWER_VAR2))) <= 0
        && r.get_u8(at::BUTTONS_PRESSED_2) & 0x80 != 0;
    let forced_bomb_drop = follower == 13 && (aux == 2 || r.get_u8(at::PLAYER_NEAR_PIT_STATE) == 2);
    if input_drop || forced_bomb_drop {
        drop_follower(r, hooks);
    } else {
        check_game_mode(r, hooks);
    }
}

fn drop_follower<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if r.get_u8(at::FOLLOWER_INDICATOR) == 13 && r.get_u8(at::PLAYER_IS_INDOORS) == 0 {
        if matches!(r.get_u8(at::LINK_PLAYER_HANDLER_STATE), 8..=10) {
            check_game_mode(r, hooks);
            return;
        }
        r.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, 3);
        r.set_u8(at::SUPER_BOMB_INDICATOR_UNK1, 0xbb);
    }
    r.set_u8(at::FOLLOWER_DROPPED, 128);
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 64);
    drop_snapshot(r);
    not_following(r, hooks);
}
#[must_use]
pub fn check_blind_trigger(r: &Game<'_>) -> bool {
    let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
    let x = HISTORY_X.pixels(r, k).wrapping_add(8);
    let y = HISTORY_Y
        .pixels(r, k)
        .wrapping_add(i16::from(r.get_i8(at::FOLLOWER_Z + k)) as u16)
        .wrapping_add(12);
    ad(0x1568, y) < 24 && ad(0x1980, x) < 24
}
#[must_use]
pub fn check_for_trigger(r: &Game<'_>, i: &TagalongMessageInfo) -> bool {
    let x = r
        .get_u16(at::LINK_X_COORD)
        .wrapping_add(12)
        .wrapping_sub(i.x.wrapping_add(8));
    let y = r
        .get_u16(at::LINK_Y_COORD)
        .wrapping_add(12)
        .wrapping_sub(i.y.wrapping_add(8));
    abs(x) < 24 && abs(y) < 28
}
#[must_use]
pub fn check_proximity_to_link(r: &mut Game<'_>) -> bool {
    let t = r.get_u8(at::TIMER_FOLLOWER_REACQUIRE).wrapping_sub(1);
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, t);
    if (t as i8) >= 0 {
        return true;
    }
    r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 0);
    let y = r.get_u16(at::SAVED_FOLLOWER_Y);
    let x = r.get_u16(at::SAVED_FOLLOWER_X);
    y.wrapping_sub(1) >= r.get_u16(at::LINK_Y_COORD)
        || y.wrapping_add(19) < r.get_u16(at::LINK_Y_COORD)
        || x.wrapping_sub(1) >= r.get_u16(at::LINK_X_COORD)
        || x.wrapping_add(19) < r.get_u16(at::LINK_X_COORD)
}
pub fn check_game_mode<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if is_following(r) && (r.get_u8(at::LINK_X_VEL) | r.get_u8(at::LINK_Y_VEL)) != 0 {
        let mut k = r.get_u8(at::FOLLOWER_VAR1).wrapping_add(1);
        if k == 20 {
            k = 0
        }
        r.set_u8(at::FOLLOWER_VAR1, k);
        let mut z = r.get_u8(at::LINK_Z_COORD);
        if z >= 0xf0 {
            z = 0
        }
        let i = usize::from(k);
        r.set_u8(at::FOLLOWER_Z + i, z);
        HISTORY_Y.set_pixels(r, i, r.get_u16(at::LINK_Y_COORD).wrapping_sub(u16::from(z)));
        HISTORY_X.set_pixels(r, i, r.get_u16(at::LINK_X_COORD));
        let mut l = r.get_u8(at::LINK_DIRECTION_FACING) >> 1
            | FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))] >> 2;
        if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 4 {
            l |= 0x20
        } else {
            if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 19
                && r.get_u8(at::RELATED_TO_HOOKSHOT) != 0
            {
                l |= 0x10
            }
            let q = r.get_u8(at::DRAW_WATER_RIPPLES_OR_GRASS);
            if q != 0 {
                l |= if q == 1 { 0x80 } else { 0x40 }
            }
        }
        r.set_u8(at::FOLLOWER_LAYERBITS + i, l)
    }
    match r.get_u8(at::FOLLOWER_INDICATOR) {
        2 | 4 => old_man(r, hooks),
        3 | 11 => old_man_unused(r, hooks),
        5 | 14 => panic!("C port asserts for follower type with unknown Y"),
        _ => basic_mover(r, hooks),
    }
}
pub fn disable(r: &mut Game<'_>) {
    if matches!(r.get_u8(at::FOLLOWER_INDICATOR), 9 | 10) {
        r.set_u8(at::FOLLOWER_INDICATOR, 0)
    }
}
pub fn drop_snapshot(r: &mut Game<'_>) {
    let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
    r.set_u16(at::SAVED_FOLLOWER_Y, HISTORY_Y.pixels(r, k));
    r.set_u16(at::SAVED_FOLLOWER_X, HISTORY_X.pixels(r, k));
    r.set_u8(
        at::SAVED_FOLLOWER_FLOOR,
        r.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
    );
    r.set_u8(at::SAVED_FOLLOWER_INDOORS, r.get_u8(at::PLAYER_IS_INDOORS));
    r.set_u8(at::FOLLOWER_DROPPED, 128)
}
pub fn old_man_unused_state(r: &mut Game<'_>) {
    r.set_u8(at::LINK_SPEED_SETTING, 16);
    if r.get_u8(at::LINK_IS_RUNNING) == 0 {
        r.set_u8(at::LINK_SPEED_SETTING, 0)
    }
}

pub fn handle_trigger<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if r.get_u8(at::SUBMODULE_INDEX) != 0 {
        return;
    }
    let (infos, start, end): (&[TagalongMessageInfo], usize, usize) =
        if r.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            let Some(j) = INDOOR_ROOMS
                .iter()
                .position(|&v| v == r.get_u16(at::DUNGEON_ROOM_INDEX))
            else {
                return;
            };
            (&INDOOR_INFOS, INDOOR_OFFSETS[j], INDOOR_OFFSETS[j + 1])
        } else {
            let Some(j) = OUTDOOR_ROOMS
                .iter()
                .position(|&v| v == r.get_u16(at::OVERWORLD_SCREEN_INDEX))
            else {
                return;
            };
            (&OUTDOOR_INFOS, OUTDOOR_OFFSETS[j], OUTDOOR_OFFSETS[j + 1])
        };
    let st = usize::from(next_history(r.get_u8(at::FOLLOWER_VAR2)));
    for info in &infos[start..end] {
        if info.tagalong != u16::from(r.get_u8(at::FOLLOWER_INDICATOR))
            || !check_for_trigger(r, info)
        {
            continue;
        }
        if info.bit as u8 & r.get_u8(at::FOLLOWER_EVENT_FLAGS) != 0 {
            return;
        }
        r.set_u8(
            at::FOLLOWER_EVENT_FLAGS,
            r.get_u8(at::FOLLOWER_EVENT_FLAGS) | info.bit as u8,
        );
        r.set_u16(at::DIALOGUE_MESSAGE_INDEX, info.message);
        if info.message == 0xffff {
            if info.bit & 3 == 0 {
                kiki_revert_to_sprite(r, hooks, st);
            } else if r
                .get_u8(at::SAVE_OW_EVENT_INFO + usize::from(r.get_u8(at::OVERWORLD_SCREEN_INDEX)))
                & 1
                == 0
            {
                kiki_spawn_handler_a(r, hooks, st);
            }
            return;
        }
        if info.message == 0x9d {
            hooks.old_man_revert_to_sprite(r, st);
        } else if info.message == 0x28 {
            r.set_u8(at::FOLLOWER_INDICATOR, 0);
        }
        hooks.show_text_message(r);
        return;
    }
}

pub fn draw<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if r.get_u8(at::FOLLOWER_VAR5) != 0 {
        return;
    }
    let raw_k = r.get_u8(at::FOLLOWER_VAR2);
    // The original computes priority with the raw unsigned history index and
    // only then treats a negative index as zero for coordinates/animation.
    let priority_k = usize::from(raw_k);
    let k = if (raw_k as i8) < 0 { 0 } else { priority_k };
    let priority =
        if r.get_u8(at::FOLLOWER_Z + priority_k) != 0 && r.get_u8(at::PLAYER_IS_INDOORS) == 0 {
            0x20
        } else if r.get_u8(at::SUBMODULE_INDEX) == 14 {
            FLAGS[usize::from(r.get_u8(at::LINK_IS_ON_LOWER_LEVEL))]
        } else {
            (r.get_u8(at::FOLLOWER_LAYERBITS + priority_k) & 0xc) << 2
        };
    r.set_u16(at::CEL_PRIORITY_VALUE, u16::from(priority) << 8);
    let x = HISTORY_X.pixels(r, k);
    let y = HISTORY_Y.pixels(r, k);
    animate_movement(r, hooks, r.get_u8(at::FOLLOWER_LAYERBITS + k), x, y);
}

pub fn animate_movement<H: TagalongHooks>(
    r: &mut Game<'_>,
    _hooks: &mut H,
    ain: u8,
    xin: u16,
    yin: u16,
) {
    let follower = r.get_u8(at::FOLLOWER_INDICATOR);
    let mut yt = 0;
    let av;
    let mut sc = 0;
    if ain >> 2 & 8 != 0 && matches!(follower, 1 | 6) {
        yt = 8;
        av = if r.swim_axis(SwimAxis::Vertical).speed() | r.swim_axis(SwimAxis::Horizontal).speed()
            != 0
        {
            r.get_u8(at::FRAME_COUNTER) >> 1 & 4
        } else {
            r.get_u8(at::FRAME_COUNTER) >> 2 & 4
        };
    } else if matches!(r.get_u8(at::SUBMODULE_INDEX), 8 | 14 | 16) {
        av = if r.get_u8(at::LINK_IS_RUNNING) != 0 {
            r.get_u8(at::FRAME_COUNTER) & 4
        } else {
            r.get_u8(at::FRAME_COUNTER) >> 1 & 4
        };
    } else if follower == 11 {
        av = r.get_u8(at::FRAME_COUNTER) >> 1 & 4;
    } else if (matches!(follower, 12 | 13) && r.get_u8(at::FOLLOWER_DROPPED) != 0)
        || r.get_u8(at::FLAG_IS_LINK_IMMOBILIZED) != 0
        || r.get_u8(at::SUBMODULE_INDEX) == 10
        || (r.get_u8(at::MAIN_MODULE_INDEX) == 9 && r.get_u8(at::SUBMODULE_INDEX) == 0x23)
        || (r.get_u8(at::MAIN_MODULE_INDEX) == 14 && matches!(r.get_u8(at::SUBMODULE_INDEX), 1 | 2))
        || r.get_u8(at::LINK_Y_VEL) | r.get_u8(at::LINK_X_VEL) == 0
    {
        av = 4;
        sc = 4;
    } else {
        av = if r.get_u8(at::LINK_IS_RUNNING) != 0 {
            r.get_u8(at::FRAME_COUNTER) & 4
        } else {
            r.get_u8(at::FRAME_COUNTER) >> 1 & 4
        };
    }
    let frame = usize::from((ain & 3).wrapping_add(av).wrapping_add(yt));
    let sort = usize::from(r.get_u8(at::SORT_SPRITES_SETTING));
    let spr_offs = if (r.get_u16(at::LINK_Y_COORD) == yin && ain & 3 == 0)
        || r.get_u16(at::LINK_Y_COORD) < yin
    {
        SPR_OFFS0[sort] >> 2
    } else {
        SPR_OFFS1[sort] >> 2
    };
    r.set_u16(at::CEL_EXT_CUR_PTR, 0xa20 + spr_offs);
    r.set_u16(at::CEL_CUR_PTR, 0x800 + spr_offs * 4);
    let mut oi = usize::from(spr_offs);
    let scrolly = yin.wrapping_sub(r.get_u16(at::BACK_SCROLL_Y));
    let scrollx = xin.wrapping_sub(r.get_u16(at::BACK_SCROLL_X));
    let mut sk = 0usize;
    let mut draw_extra = true;
    if follower == 1 || follower == 6 || ain & 0x20 == 0 {
        if ain & 0xc0 == 0 {
            draw_extra = false;
        } else {
            if ain & 0x80 == 0 {
                sk += 12;
            }
            if ain & 0x80 == 0 && sc != 0 {
                r.set_u8(at::DRAW_STATE, 0);
            } else {
                bump_draw_state(r);
            }
        }
    } else {
        bump_draw_state(r);
    }
    if draw_extra {
        sk += usize::from(r.get_u8(at::DRAW_STATE)) * 4;
        set_cel_follower(
            r,
            oi,
            scrollx,
            scrolly.wrapping_add(16),
            SPR_INFO[sk],
            SPR_INFO[sk + 1],
            0,
        );
        set_cel_follower(
            r,
            oi + 1,
            scrollx.wrapping_add(8),
            scrolly.wrapping_add(16),
            SPR_INFO[sk + 2],
            SPR_INFO[sk + 3],
            0,
        );
        oi += 2;
    }
    let mut pal = DRAW_PALS[usize::from(follower)];
    if pal == 7 && r.get_u8(at::PALETTE_SWAP_FLAG) != 0 {
        pal = 0;
    }
    if follower == 13 {
        let bomb = r.get_u8(at::SUPER_BOMB_INDICATOR_UNK2);
        let colorful = if _hooks.enhanced_features0() & 4096 != 0 {
            bomb <= 1
        } else {
            bomb == 1
        };
        if colorful {
            pal = r.get_u8(at::FRAME_COUNTER) & 7;
        }
    }
    let si = frame + usize::from(DRAW_OFFS[usize::from(follower)] >> 3);
    let sprd = SPR_XY[si];
    let sprf = TRANSFER_FLAGS[frame];
    if !matches!(follower, 12 | 13) {
        set_cel_follower(
            r,
            oi,
            add_i8(scrollx, sprd.x1),
            add_i8(scrolly, sprd.y1),
            0x20,
            sprf.flags & 0xf0 | pal << 1 | r.get_u8(at::CEL_PRIORITY_VALUE + 1),
            2,
        );
        oi += 1;
        r.set_u8(at::TRANSFER_VAR6, sprf.upper);
    }
    set_cel_follower(
        r,
        oi,
        add_i8(scrollx, sprd.x2),
        add_i8(scrolly, sprd.y2).wrapping_add(8),
        0x22,
        (sprf.flags & 0xf) << 4 | pal << 1 | r.get_u8(at::CEL_PRIORITY_VALUE + 1),
        2,
    );
    r.set_u8(at::TRANSFER_VAR7, sprf.lower);
}

fn bump_draw_state(r: &mut Game<'_>) {
    if r.get_u8(at::FRAME_COUNTER) & 7 == 0 {
        let v = r.get_u8(at::DRAW_STATE).wrapping_add(1);
        r.set_u8(at::DRAW_STATE, if v == 3 { 0 } else { v });
    }
}

fn set_cel_follower(
    r: &mut Game<'_>,
    index: usize,
    x: u16,
    y: u16,
    charnum: u8,
    flags: u8,
    mut big: u8,
) {
    let visible = x.wrapping_add(0x80) < 0x180 && {
        big |= (x >> 8) as u8 & 1;
        y.wrapping_add(0x10) < 0x100
    };
    cel::write(
        r,
        index,
        z3_core::c_types::CelEnt {
            x: x as u8,
            y: if visible { y as u8 } else { 0xf0 },
            charnum,
            flags,
        },
    );
    r.set_u8(at::BYTEWISE_EXTENDED_CEL + index, big);
}

pub fn blind_spawn_from_maiden<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H, x: u16, y: u16) {
    r.set_u8(at::SPRITE_STATE, 9);
    r.set_u8(at::SPRITE_TYPE, 206);
    SPRITE_X.set_pixels(r, 0, x);
    SPRITE_Y.set_pixels(r, 0, y.wrapping_sub(16));
    hooks.sprite_prep_load_properties(r, 0);
    r.set_u8(at::SPRITE_DELAY_AUX2, 192);
    r.set_u8(at::SPRITE_GRAPHICS, 21);
    r.set_u8(at::SPRITE_D, 2);
    r.set_u8(at::SPRITE_IGNORE_PROJECTILE, 2);
    r.set_u16(
        at::DUNG_SAVEGAME_STATE_BITS,
        r.get_u16(at::DUNG_SAVEGAME_STATE_BITS) | 0x2000,
    );
    r.set_u8(at::BLIND_MAIDEN_STATE, 0);
}

pub fn kiki_revert_to_sprite<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H, k: usize) {
    let j = kiki_spawn_handler_monke(r, hooks, k);
    assert!(j >= 0, "C caller requires a free sprite slot");
    r.set_u8(at::SPRITE_SUBTYPE2 + j as usize, 1);
    r.set_u8(at::FOLLOWER_INDICATOR, 0);
}

pub fn kiki_spawn_handler_monke<H: TagalongHooks>(
    r: &mut Game<'_>,
    hooks: &mut H,
    k: usize,
) -> i32 {
    let j = hooks.sprite_spawn_dynamically(r, k, 0xb6);
    if j >= 0 {
        let j = j as usize;
        let dir = r.get_u8(at::FOLLOWER_LAYERBITS + k) & 3;
        r.set_u8(at::SPRITE_HEAD_DIR + j, dir);
        r.set_u8(at::SPRITE_D + j, dir);
        SPRITE_X.set_pixels(r, j, HISTORY_X.pixels(r, k).wrapping_add(2));
        SPRITE_Y.set_pixels(r, j, HISTORY_Y.pixels(r, k).wrapping_add(2));
        r.set_u8(at::SPRITE_FLOOR + j, r.get_u8(at::LINK_IS_ON_LOWER_LEVEL));
        r.set_u8(at::SPRITE_IGNORE_PROJECTILE + j, 1);
        r.set_u8(at::SPRITE_FLOOR + j, 2);
        r.set_u8(at::LINK_SPEED_SETTING, 0);
    }
    j
}

pub fn kiki_spawn_handler_a<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H, k: usize) {
    let j = kiki_spawn_handler_monke(r, hooks, k);
    assert!(j >= 0, "C caller requires a free sprite slot");
    r.set_u8(at::SPRITE_SUBTYPE2 + j as usize, 2);
}

pub fn kiki_spawn_handler_b<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H, k: usize) {
    let j = kiki_spawn_handler_monke(r, hooks, k);
    assert!(j >= 0, "C caller requires a free sprite slot");
    let j = j as usize;
    r.set_u8(at::SPRITE_Z + j, 1);
    r.set_u8(at::SPRITE_Z_VEL + j, 16);
    r.set_u8(at::SPRITE_SUBTYPE2 + j, 3);
    r.set_u8(at::FOLLOWER_INDICATOR, 0);
}

pub fn basic_mover<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if !is_following(r) {
        draw(r, hooks);
        return;
    }
    handle_trigger(r, hooks);
    if r.get_u8(at::FOLLOWER_INDICATOR) == 10
        && r.get_u8(at::LINK_AUXILIARY_STATE) != 0
        && r.get_u8(at::COUNTDOWN_FOR_BLINK) != 0
    {
        let k = next_history(r.get_u8(at::FOLLOWER_VAR2));
        kiki_spawn_handler_b(r, hooks, usize::from(k));
        r.set_u8(at::FOLLOWER_INDICATOR, 0);
        return;
    }
    if r.get_u8(at::FOLLOWER_INDICATOR) == 6
        && r.get_u16(at::DUNGEON_ROOM_INDEX) == 0xac
        && r.get_u16(at::SAVE_DUNG_INFO + 101 * 2) & 0x100 != 0
        && check_blind_trigger(r)
    {
        let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
        let x = HISTORY_X.pixels(r, k);
        let y = HISTORY_Y.pixels(r, k);
        r.set_u8(at::FOLLOWER_INDICATOR, 0);
        blind_spawn_from_maiden(r, hooks, x, y);
        r.set_u8(
            at::DUNG_FLAG_TRAPDOORS_DOWN,
            r.get_u8(at::DUNG_FLAG_TRAPDOORS_DOWN).wrapping_add(1),
        );
        r.set_u8(at::DUNG_CUR_DOOR_POS, 0);
        r.set_u8(at::DOOR_ANIMATION_STEP_INDICATOR, 0);
        r.set_u8(at::SUBMODULE_INDEX, 5);
        r.set_u8(at::MUSIC_CONTROL, 21);
        return;
    }
    // C has two distinct labels here: `label_e` performs the 15-entry lag
    // check, while `label_d` advances unconditionally.  In particular,
    // entering or remaining in the hookshot state jumps to `label_e` and must
    // not itself advance the follower history cursor.
    let mut check_lag = false;
    let mut advance = false;
    if r.get_u8(at::FOLLOWER_VAR3) == 0 {
        if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 19 && r.get_u8(at::RELATED_TO_HOOKSHOT) != 0 {
            r.set_u8(at::FOLLOWER_VAR3, 1);
            check_lag = true;
        }
    } else if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 19 {
        check_lag = true;
    } else if r.get_u8(at::FOLLOWER_VAR7) != r.get_u8(at::FOLLOWER_VAR2) {
        advance = true;
    } else {
        r.set_u8(at::FOLLOWER_VAR3, 0);
    }
    let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
    if !check_lag && !advance && r.get_i8(at::FOLLOWER_Z + k) > 0 {
        if r.get_u8(at::FOLLOWER_VAR1) != r.get_u8(at::FOLLOWER_VAR2) {
            advance = true;
        } else {
            r.set_u8(at::FOLLOWER_Z + k, 0);
            HISTORY_Y.set_pixels(r, k, r.get_u16(at::LINK_Y_COORD));
            HISTORY_X.set_pixels(r, k, r.get_u16(at::LINK_X_COORD));
        }
    }
    if advance
        || ((check_lag || (r.get_u8(at::LINK_X_VEL) | r.get_u8(at::LINK_Y_VEL)) != 0)
            && history_minus(r.get_u8(at::FOLLOWER_VAR1), 15) == r.get_u8(at::FOLLOWER_VAR2))
    {
        r.set_u8(at::FOLLOWER_VAR2, next_history(r.get_u8(at::FOLLOWER_VAR2)));
    }
    draw(r, hooks);
}

pub fn not_following<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if r.get_u8(at::SAVED_FOLLOWER_INDOORS) != r.get_u8(at::PLAYER_IS_INDOORS) {
        return;
    }
    if r.get_u8(at::LINK_IS_RUNNING) == 0 && !check_proximity_to_link(r) {
        initialize(r, hooks);
        r.set_u8(at::SAVED_FOLLOWER_INDOORS, r.get_u8(at::PLAYER_IS_INDOORS));
        if r.get_u8(at::FOLLOWER_INDICATOR) == 13 {
            r.set_u8(at::SUPER_BOMB_INDICATOR_UNK2, 254);
            r.set_u8(at::SUPER_BOMB_INDICATOR_UNK1, 0);
        }
        r.set_u8(at::FOLLOWER_DROPPED, 0);
        draw(r, hooks);
    } else {
        if r.get_u8(at::FOLLOWER_INDICATOR) == 13
            && r.get_u8(at::PLAYER_IS_INDOORS) == 0
            && r.get_u8(at::SUPER_BOMB_INDICATOR_UNK2) == 0
        {
            if hooks.add_super_bomb_explosion(r, 0x3a, 0) >= 0 {
                r.set_u8(at::FOLLOWER_DROPPED, 0);
                if hooks.enhanced_features0() & 4096 != 0 {
                    r.set_u8(at::FOLLOWER_INDICATOR, 0);
                    return;
                }
            } else {
                r.set_u8(at::SUPER_BOMB_INDICATOR_UNK1, 1);
            }
        }
        do_layers(r, hooks);
    }
}

pub fn old_man<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    if !is_following(r) {
        draw(r, hooks);
        return;
    }
    if r.get_u8(at::LINK_SPEED_SETTING) != 4 {
        r.set_u8(at::LINK_SPEED_SETTING, 12);
    }
    handle_trigger(r, hooks);
    match r.get_u8(at::FOLLOWER_INDICATOR) {
        0 => return,
        4 => {
            let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
            if r.get_i8(at::FOLLOWER_Z + k) > 0
                && r.get_u8(at::FOLLOWER_VAR1) != r.get_u8(at::FOLLOWER_VAR2)
            {
                r.set_u8(at::FOLLOWER_VAR2, next_history(r.get_u8(at::FOLLOWER_VAR2)));
                draw(r, hooks);
                return;
            }
        }
        _ => {
            let aux = r.get_u8(at::LINK_AUXILIARY_STATE);
            let recoil = aux & 1 != 0 && r.get_u8(at::LINK_PLAYER_HANDLER_STATE) == 6;
            if recoil && r.get_u8(at::FOLLOWER_VAR1) == r.get_u8(at::FOLLOWER_VAR2) {
                panic!("C port asserts because the transform X value is undefined");
            }
            if (recoil && r.get_u8(at::FOLLOWER_VAR1) != r.get_u8(at::FOLLOWER_VAR2))
                || aux & 2 != 0
            {
                let follower = usize::from(r.get_u8(at::FOLLOWER_INDICATOR));
                r.set_u8(at::FOLLOWER_INDICATOR, TAB4[follower]);
                r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 64);
                let k = usize::from(r.get_u8(at::FOLLOWER_VAR2));
                r.set_u16(at::SAVED_FOLLOWER_Y, HISTORY_Y.pixels(r, k));
                r.set_u16(at::SAVED_FOLLOWER_X, HISTORY_X.pixels(r, k));
                r.set_u8(
                    at::SAVED_FOLLOWER_FLOOR,
                    r.get_u8(at::LINK_IS_ON_LOWER_LEVEL),
                );
                old_man_unused(r, hooks);
                return;
            }
        }
    }
    if r.get_u8(at::LINK_X_VEL) | r.get_u8(at::LINK_Y_VEL) != 0 {
        if history_minus(r.get_u8(at::FOLLOWER_VAR1), 20) == r.get_u8(at::FOLLOWER_VAR2) {
            r.set_u8(at::FOLLOWER_VAR2, next_history(r.get_u8(at::FOLLOWER_VAR2)));
        }
    } else if r.get_u8(at::FRAME_COUNTER) & 3 == 0
        && r.get_u8(at::FOLLOWER_VAR1) != r.get_u8(at::FOLLOWER_VAR2)
        && history_minus(r.get_u8(at::FOLLOWER_VAR1), 9) != r.get_u8(at::FOLLOWER_VAR2)
    {
        r.set_u8(at::FOLLOWER_VAR2, next_history(r.get_u8(at::FOLLOWER_VAR2)));
    }
    draw(r, hooks);
}

pub fn old_man_unused<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    r.set_u8(at::LINK_SPEED_SETTING, 16);
    if r.get_u8(at::LINK_IS_RUNNING) == 0
        && r.get_u8(at::LINK_AUXILIARY_STATE) == 0
        && r.get_u8(at::LINK_PLAYER_HANDLER_STATE) != 4
    {
        r.set_u8(at::LINK_SPEED_SETTING, 0);
        if r.get_u8(at::LINK_PLAYER_HANDLER_STATE) != 19 && !check_proximity_to_link(r) {
            initialize(r, hooks);
            let follower = usize::from(r.get_u8(at::FOLLOWER_INDICATOR));
            r.set_u8(at::FOLLOWER_INDICATOR, TAB5[follower]);
            return;
        }
    }
    do_layers(r, hooks);
}

pub fn do_layers<H: TagalongHooks>(r: &mut Game<'_>, hooks: &mut H) {
    r.set_u16(
        at::CEL_PRIORITY_VALUE,
        u16::from(FLAGS[usize::from(r.get_u8(at::SAVED_FOLLOWER_FLOOR))]) << 8,
    );
    let a = if matches!(r.get_u8(at::FOLLOWER_INDICATOR), 12 | 13) {
        2
    } else {
        1
    };
    animate_movement(
        r,
        hooks,
        a,
        r.get_u16(at::SAVED_FOLLOWER_X),
        r.get_u16(at::SAVED_FOLLOWER_Y),
    );
}
fn abs(v: u16) -> u16 {
    if (v as i16) < 0 { v.wrapping_neg() } else { v }
}
fn ad(a: u16, b: u16) -> u16 {
    abs(a.wrapping_sub(b))
}
fn next_history(v: u8) -> u8 {
    if v.wrapping_add(1) == 20 {
        0
    } else {
        v.wrapping_add(1)
    }
}
fn history_minus(v: u8, amount: u8) -> u8 {
    let t = v.wrapping_sub(amount);
    if (t as i8) < 0 { t.wrapping_add(20) } else { t }
}
fn add_i8(v: u16, delta: i8) -> u16 {
    v.wrapping_add(i16::from(delta) as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOOKSHOT: usize = 0x37e;

    #[test]
    fn history_coordinate_updates_preserve_neighbors_and_other_history_fields() {
        let mut bytes = crate::filled_memory(0xa5);
        let mut game = Game::new(&mut bytes);
        for slot in [0, 19] {
            let mut expected = game.memory().to_image();
            HISTORY_X.set_pixels(&mut game, slot, 0xffff);
            HISTORY_Y.set_pixels(&mut game, slot, 0x100);
            expected[0x1a28 + slot] = 0xff;
            expected[0x1a3c + slot] = 0xff;
            expected[0x1a00 + slot] = 0;
            expected[0x1a14 + slot] = 1;
            assert_eq!(HISTORY_X.pixels(&game, slot), 0xffff);
            assert_eq!(HISTORY_Y.pixels(&game, slot), 0x100);
            assert_eq!(game.memory().to_image(), expected);
        }
    }
    struct Hooks {
        features: u32,
        spawn: i32,
        messages: usize,
        preps: usize,
    }
    impl Default for Hooks {
        fn default() -> Self {
            Self {
                features: 0,
                spawn: -1,
                messages: 0,
                preps: 0,
            }
        }
    }
    impl TagalongHooks for Hooks {
        fn enhanced_features0(&self) -> u32 {
            self.features
        }
        fn project_speed_towards_player(
            &mut self,
            _: &mut Game<'_>,
            _: usize,
            _: u8,
        ) -> ProjectSpeed {
            ProjectSpeed::default()
        }
        fn ancilla_move_y(&mut self, _: &mut Game<'_>, _: usize) {}
        fn ancilla_move_x(&mut self, _: &mut Game<'_>, _: usize) {}
        fn show_text_message(&mut self, _: &mut Game<'_>) {
            self.messages += 1;
        }
        fn add_super_bomb_explosion(&mut self, _: &mut Game<'_>, _: u8, _: u8) -> i32 {
            -1
        }
        fn old_man_revert_to_sprite(&mut self, _: &mut Game<'_>, _: usize) {}
        fn sprite_spawn_dynamically(&mut self, _: &mut Game<'_>, _: usize, _: u8) -> i32 {
            self.spawn
        }
        fn sprite_prep_load_properties(&mut self, _: &mut Game<'_>, _: usize) {
            self.preps += 1;
        }
    }
    #[test]
    fn initializes_exact_history() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        r.set_u16(at::LINK_X_COORD, 0x1234);
        r.set_u16(at::LINK_Y_COORD, 0xabcd);
        r.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
        r.set_u8(at::LINK_DIRECTION_FACING, 6);
        initialize(&mut r, &Hooks::default());
        assert_eq!(HISTORY_X.pixels(&r, 0), 0x1234);
        assert_eq!(HISTORY_Y.pixels(&r, 0), 0xabcd);
        assert_eq!(r.get_u8(at::FOLLOWER_LAYERBITS), 7);
        assert_eq!(r.get_u8(at::TIMER_FOLLOWER_REACQUIRE), 64)
    }
    #[test]
    fn proximity_countdown_matches_signed_branch() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        r.set_u16(at::SAVED_FOLLOWER_X, 100);
        r.set_u16(at::SAVED_FOLLOWER_Y, 200);
        r.set_u16(at::LINK_X_COORD, 100);
        r.set_u16(at::LINK_Y_COORD, 200);
        r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 1);
        assert!(check_proximity_to_link(&mut r));
        r.set_u8(at::TIMER_FOLLOWER_REACQUIRE, 0);
        assert!(!check_proximity_to_link(&mut r))
    }

    #[test]
    fn trigger_dispatch_sets_event_and_message() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut hooks = Hooks::default();
        r.set_u8(at::PLAYER_IS_INDOORS, 1);
        r.set_u16(at::DUNGEON_ROOM_INDEX, 0xf1);
        r.set_u8(at::FOLLOWER_INDICATOR, 4);
        r.set_u16(at::LINK_Y_COORD, 0x1ef0 - 4);
        r.set_u16(at::LINK_X_COORD, 0x288 - 4);
        handle_trigger(&mut r, &mut hooks);
        assert_eq!(r.get_u8(at::FOLLOWER_EVENT_FLAGS), 1);
        assert_eq!(r.get_u16(at::DIALOGUE_MESSAGE_INDEX), 0x99);
        assert_eq!(hooks.messages, 1);
    }

    #[test]
    fn blind_conversion_writes_exact_sprite_slot_zero_fields() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut hooks = Hooks::default();
        blind_spawn_from_maiden(&mut r, &mut hooks, 0x345, 0x678);
        assert_eq!(r.get_u8(at::SPRITE_STATE), 9);
        assert_eq!(r.get_u8(at::SPRITE_TYPE), 206);
        assert_eq!(SPRITE_X.pixels(&r, 0), 0x345);
        assert_eq!(SPRITE_Y.pixels(&r, 0), 0x668);
        assert_eq!(r.get_u8(at::SPRITE_DELAY_AUX2), 192);
        assert_eq!(r.get_u16(at::DUNG_SAVEGAME_STATE_BITS), 0x2000);
        assert_eq!(hooks.preps, 1);
    }

    #[test]
    fn kiki_spawn_preserves_double_floor_write_quirk() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut hooks = Hooks {
            spawn: 3,
            ..Hooks::default()
        };
        HISTORY_X.set_pixels(&mut r, 7, 0x1111);
        HISTORY_Y.set_pixels(&mut r, 7, 0x2222);
        r.set_u8(at::FOLLOWER_LAYERBITS + 7, 0x23);
        r.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
        assert_eq!(kiki_spawn_handler_monke(&mut r, &mut hooks, 7), 3);
        assert_eq!(SPRITE_X.pixels(&r, 3), 0x1113);
        assert_eq!(SPRITE_Y.pixels(&r, 3), 0x2224);
        assert_eq!(r.get_u8(at::SPRITE_HEAD_DIR + 3), 3);
        assert_eq!(r.get_u8(at::SPRITE_FLOOR + 3), 2);
    }

    #[test]
    fn stationary_draw_uses_c_cel_offsets_and_transfer() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut hooks = Hooks::default();
        r.set_u8(at::FOLLOWER_INDICATOR, 1);
        r.set_u16(at::LINK_Y_COORD, 0x80);
        animate_movement(&mut r, &mut hooks, 0, 0x40, 0x80);
        let head = cel::read(&r, 92);
        let body = cel::read(&r, 93);
        assert_eq!(
            (head.x, head.y, head.charnum, head.flags),
            (0x40, 0x7f, 0x20, 8)
        );
        assert_eq!(
            (body.x, body.y, body.charnum, body.flags),
            (0x40, 0x89, 0x22, 0x48)
        );
        assert_eq!(r.get_u8(at::TRANSFER_VAR6), 0x20);
        assert_eq!(r.get_u8(at::TRANSFER_VAR7), 0xc0);
    }

    #[test]
    fn hookshot_uses_lag_gate_before_advancing_history() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut hooks = Hooks::default();
        r.set_u8(at::FOLLOWER_INDICATOR, 1);
        r.set_u8(at::LINK_PLAYER_HANDLER_STATE, 19);
        r.set_u8(at::Field::original(HOOKSHOT), 1);
        r.set_u8(at::FOLLOWER_VAR1, 0);
        r.set_u8(at::FOLLOWER_VAR2, 2);

        basic_mover(&mut r, &mut hooks);

        assert_eq!(r.get_u8(at::FOLLOWER_VAR3), 1);
        assert_eq!(r.get_u8(at::FOLLOWER_VAR2), 2);

        // history_minus(17, 15) == 2, so the same hookshot branch now reaches
        // C's label_d and advances exactly once.
        r.set_u8(at::FOLLOWER_VAR1, 17);
        basic_mover(&mut r, &mut hooks);
        assert_eq!(r.get_u8(at::FOLLOWER_VAR2), 3);
    }

    #[test]
    fn negative_history_sentinel_only_normalizes_draw_coordinates() {
        let mut b = crate::new_memory();
        let mut r = Game::new(&mut b);
        let mut hooks = Hooks::default();
        r.set_u8(at::FOLLOWER_INDICATOR, 1);
        r.set_u8(at::FOLLOWER_VAR2, 0x80);
        r.set_u8(at::FOLLOWER_Z + 0x80, 1);
        HISTORY_X.set_pixels(&mut r, 0, 0x40);
        HISTORY_Y.set_pixels(&mut r, 0, 0x80);
        r.set_u16(at::LINK_Y_COORD, 0x80);

        draw(&mut r, &mut hooks);

        assert_eq!(r.get_u16(at::CEL_PRIORITY_VALUE), 0x2000);
        assert_eq!(cel::read(&r, 92).x, 0x40);
    }
}
