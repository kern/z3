//! The pictures that change from turn to turn.

use crate::fields::store::stored;

/// Which picture is shown of everything that moves.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Motion {
    /// Where the pictures of what moves are: the upper and the lower half.
    pub head: [u16; 2],
    pub body: [u16; 2],
    pub hands: [u16; 2],
    pub sword: [u16; 2],
    pub shield: [u16; 2],
    pub item: [u16; 2],
    pub pushed_block: [u16; 2],
    /// A rupee that turns, for example.
    pub trinket: [u16; 2],
    pub companion: [u16; 2],
    pub companion_below: [u16; 2],
    pub bird: [u16; 2],
    /// Water and other tiles that move.
    pub tiles: u16,
    pub tiles_target: u16,
    pub tiles_delay: u16,
    pub tiles_offset: u16,
    pub trinket_delay: u16,
    pub trinket_step: u16,
    /// Which picture of a companion is shown.
    pub companion_picture: u16,
    pub companion_picture_below: u16,
    pub bird_picture: u16,
}

stored! { Motion, "motion";
    TRANSFER_SOURCE_ADDR_3: head, [u16; 2];
    TRANSFER_SOURCE_ADDR_4: body, [u16; 2];
    TRANSFER_SOURCE_ADDR_5: hands, [u16; 2];
    TRANSFER_SOURCE_ADDR_6: sword, [u16; 2];
    TRANSFER_SOURCE_ADDR_7: shield, [u16; 2];
    TRANSFER_SOURCE_ADDR_8: item, [u16; 2];
    TRANSFER_SOURCE_ADDR_10: pushed_block, [u16; 2];
    TRANSFER_SOURCE_ADDR_9: trinket, [u16; 2];
    TRANSFER_SOURCE_ADDR_16: companion, [u16; 2];
    TRANSFER_SOURCE_ADDR_17: companion_below, [u16; 2];
    TRANSFER_SOURCE_ADDR_20: bird, [u16; 2];
    ANIMATED_TILE_DATA_SRC: tiles, u16;
    ANIMATED_TILE_TARGET: tiles_target, u16;
    BG_TILE_ANIMATION_COUNTDOWN: tiles_delay, u16;
    TILE_ANIMATION_OFFSET: tiles_offset, u16;
    SECOND_TILE_ANIMATION_TIMER: trinket_delay, u16;
    SECOND_TILE_ANIMATION_STEP: trinket_step, u16;
    TRANSFER_VAR6: companion_picture, u16;
    TRANSFER_VAR7: companion_picture_below, u16;
    FLAG_TRAVEL_BIRD: bird_picture, u16;
}
