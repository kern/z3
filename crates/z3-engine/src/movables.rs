//! The blocks, pots and torches of a room.

use crate::fields::store::stored;

/// What can be pushed, lifted or lit, and its state.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Movables {
    pub states: [u16; 16],
    /// Where each is in the list of all rooms.
    pub sources: [u16; 16],
    /// Where each is, with the highest bit for a torch that is lit.
    pub places: [u16; 16],
    /// The blocks that are being pushed, counted from 1.
    pub held: [u8; 2],
    pub torch_timers: [u8; 16],
    /// The torch that is lit or goes out.
    pub torch: u8,
}

stored! { Movables, "movables";
    DUNG_REPLACEMENT_TILE_STATE: states, [u16; 16];
    DUNG_OBJECT_POS_IN_OBJDATA: sources, [u16; 16];
    DUNG_OBJECT_TILEMAP_POS: places, [u16; 16];
    INDEX_OF_CHANGABLE_DUNGEON_OBJS: held, [u8; 2];
    DUNG_TORCH_TIMERS: torch_timers, [u8; 16];
    TORCH_ATTRIBUTE: torch, u8;
}
