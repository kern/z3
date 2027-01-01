//! The menu and the numbers on the screen.

use crate::fields::store::stored;

/// What is chosen, and how far its animations are.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Menu {
    /// The chosen tool, counted from 1.
    pub item: u8,
    pub bottle_row: u8,
    pub blink_timer: u8,
    pub heart_countdown: u8,
    pub heart_frame: u8,
    pub heart_is_filling: u8,
    pub map_step: u8,
    pub map_floor: u16,
    pub is_blocked: u8,
}

stored! { Menu, "menu";
    HUD_CUR_ITEM: item, u8;
    BOTTLE_MENU_EXPAND_ROW: bottle_row, u8;
    TIMER_FOR_FLASHING_CIRCLE: blink_timer, u8;
    ANIMATE_HEART_REFILL_COUNTDOWN: heart_countdown, u8;
    ANIMATE_HEART_REFILL_COUNTDOWN_SUBPOS: heart_frame, u8;
    IS_DOING_HEART_ANIMATION: heart_is_filling, u8;
    DUNGMAP_INIT_STATE: map_step, u8;
    DUNGMAP_CUR_FLOOR: map_floor, u16;
    FLAG_BLOCK_LINK_MENU: is_blocked, u8;
}
