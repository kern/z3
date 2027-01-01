//! The doors of a room.

use crate::fields::store::stored;

/// What doors there are and where.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Doors {
    /// The kind of each door, with its number in the high half.
    pub kinds: [u16; 16],
    pub places: [u16; 16],
    pub directions: [u16; 16],
    pub exits_end: u16,
    /// Where the doors are that lead outdoors.
    pub exits: [u16; 4],
}

stored! { Doors, "doors";
    DOOR_TYPE_AND_SLOT: kinds, [u16; 16];
    DUNG_DOOR_TILEMAP_ADDRESS: places, [u16; 16];
    DUNG_DOOR_DIRECTION: directions, [u16; 16];
    DUNG_EXIT_DOOR_COUNT: exits_end, u16;
    DUNG_EXIT_DOOR_ADDRESSES: exits, [u16; 4];
}
