//! What the rules of all characters share.

use crate::fields::store::stored;

/// Whose turn it is, and what holds for everyone.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Cast {
    /// Where the character whose turn it is stands.
    pub x: u16,
    pub y: u16,
    /// Whose turn it is.
    pub slot: u8,
    /// Whether all characters stand still.
    pub are_paused: u8,
    pub counter: u8,
    pub temporary: u8,
    pub are_alert: u8,
    /// The part of the world whose tiles characters bump into.
    pub region_x: u16,
    pub region_y: u16,
    pub region_width: u16,
    pub region_height: u16,
    pub room_x_high: u8,
    pub room_y_high: u8,
}

stored! { Cast, "cast";
    CUR_SPRITE_X: x, u16;
    CUR_SPRITE_Y: y, u16;
    CUR_OBJECT_INDEX: slot, u8;
    FLAG_UNK1: are_paused, u8;
    TMP_COUNTER: counter, u8;
    CHARACTER_TEMP: temporary, u8;
    SPRITE_ALERT_FLAG: are_alert, u8;
    SPRCOLL_X_BASE: region_x, u16;
    SPRCOLL_Y_BASE: region_y, u16;
    SPRCOLL_X_SIZE: region_width, u16;
    SPRCOLL_Y_SIZE: region_height, u16;
    ROOM_ORIGIN_X_HIGH: room_x_high, u8;
    ROOM_ORIGIN_Y_HIGH: room_y_high, u8;
}
