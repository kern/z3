//! The doors of a room.

use crate::fields::store::stored;

/// What doors there are and where.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Doors {
    /// The kind of each door, with its number in the high half.
    pub kinds: [u16; Doors::COUNT],
    pub places: [u16; Doors::COUNT],
    pub directions: [u16; Doors::COUNT],
    pub exits_end: u16,
    /// Where the doors are that lead outdoors.
    pub exits: [u16; Doors::EXITS],
    pub debris_x: [u16; Doors::DEBRIS],
    pub debris_y: [u16; Doors::DEBRIS],
    pub debris_directions: [u8; Doors::DEBRIS],
}

stored! { Doors, "doors";
    DOOR_TYPE_AND_SLOT: kinds, [u16; Doors::COUNT];
    DUNG_DOOR_TILEMAP_ADDRESS: places, [u16; Doors::COUNT];
    DUNG_DOOR_DIRECTION: directions, [u16; Doors::COUNT];
    DUNG_EXIT_DOOR_COUNT: exits_end, u16;
    DUNG_EXIT_DOOR_ADDRESSES: exits, [u16; Doors::EXITS];
    DOOR_DEBRIS_X: debris_x, [u16; Doors::DEBRIS];
    DOOR_DEBRIS_Y: debris_y, [u16; Doors::DEBRIS];
    DOOR_DEBRIS_DIRECTION: debris_directions, [u8; Doors::DEBRIS];
}

impl Doors {
    /// The most doors that a room has, and how many of them lead outdoors.
    pub const COUNT: usize = 16;
    const EXITS: usize = 4;
    /// Effects that can leave pieces of a door.
    const DEBRIS: usize = 5;

    /// Where the grave that an effect moves is on the map. It is kept in place of debris.
    #[must_use]
    pub fn grave(&self, effect: usize) -> u16 {
        let half = |words: &[u16; Doors::DEBRIS]| words[effect / 2].to_le_bytes()[effect % 2];
        u16::from_le_bytes([half(&self.debris_y), half(&self.debris_x)])
    }

    pub fn set_grave(&mut self, effect: usize, place: u16) {
        for (words, half) in [&mut self.debris_y, &mut self.debris_x]
            .into_iter()
            .zip(place.to_le_bytes())
        {
            let mut halves = words[effect / 2].to_le_bytes();
            halves[effect % 2] = half;
            words[effect / 2] = u16::from_le_bytes(halves);
        }
    }
}
