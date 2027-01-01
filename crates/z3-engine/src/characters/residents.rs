//! Who lives in the rooms and in the area.

use crate::fields as at;
use crate::fields::store::{Row, stored};
use crate::game::Game;

const BLOCKS: usize = 0x1000;
/// How many rooms have a list of who was defeated.
pub(crate) const ROOMS: usize = 0x140;

/// Who was defeated in each room, or who lives where in the area. The two
/// share their memory, as the hero is only ever in one of them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Residents {
    /// Indoors two bytes for each room, with one bit for each of its
    /// characters that was defeated. Outdoors one byte for each block of the
    /// area: one more than the kind that lives there.
    places: Box<[u8; BLOCKS]>,
    /// One bit for each block of the area whose character is there by now.
    are_here: Row<u8, 0x880>,
}

impl Default for Residents {
    fn default() -> Self {
        Self {
            places: Box::new([0; BLOCKS]),
            are_here: Row::default(),
        }
    }
}

stored! { Residents, "residents";
    SPRITE_WHERE_IN_ROOM: places, [u8; BLOCKS];
    OVERWORLD_SPRITE_WAS_LOADED: are_here, [u8; 0x880];
}

impl Residents {
    /// Forgets who was defeated in the rooms and who lives in the area.
    pub fn forget_places(&mut self) {
        self.places.fill(0);
    }

    /// Lets everyone in the area appear again.
    pub fn forget_who_is_here(&mut self) {
        self.are_here.0[..BLOCKS / 8].fill(0);
    }

    /// The lists of all rooms, two bytes each.
    pub(crate) fn room_lists(&mut self) -> &mut [u8] {
        &mut self.places[..ROOMS * 2]
    }

    /// Which characters of a room were defeated, one bit each.
    #[must_use]
    pub fn defeated(&self, room: u16) -> u16 {
        let at = usize::from(room) * 2;
        u16::from_le_bytes([self.places[at], self.places[at + 1]])
    }

    pub fn set_defeated(&mut self, room: u16, defeated: u16) {
        let at = usize::from(room) * 2;
        self.places[at..at + 2].copy_from_slice(&defeated.to_le_bytes());
    }

    /// Who lives in a block of the area: one more than their kind, or 0.
    #[must_use]
    pub fn living_at(&self, block: u16) -> u8 {
        self.places[usize::from(block)]
    }

    pub fn set_living_at(&mut self, block: u16, number: u8) {
        self.places[usize::from(block)] = number;
    }
}

/// Where the bit of a block is. Numbers that are no blocks go on through what
/// follows the list, as in the original.
const fn bit(block: u16) -> (usize, u8) {
    ((block >> 3) as usize, 0x80 >> (block & 7))
}

impl Game<'_> {
    /// Whether the character of a block has come already.
    #[must_use]
    pub fn is_here(&self, block: u16) -> bool {
        let (at, bit) = bit(block);
        let byte = match self.residents().are_here.0.get(at) {
            Some(&byte) => byte,
            None => self.get_u8(beyond(at)),
        };
        byte & bit != 0
    }

    pub fn set_is_here(&mut self, block: u16, is_here: bool) {
        let (at, bit) = bit(block);
        let change = |byte: u8| if is_here { byte | bit } else { byte & !bit };
        if let Some(byte) = self.residents_mut().are_here.0.get_mut(at) {
            *byte = change(*byte);
        } else {
            let place = beyond(at);
            self.set_u8(place, change(self.get_u8(place)));
        }
    }
}

/// What follows the list, and then the tiles waiting to be shown.
fn beyond(at: usize) -> at::Field {
    const TO_THE_END: usize = 0x1080;
    match at.checked_sub(TO_THE_END) {
        None => at::OVERWORLD_SPRITE_WAS_LOADED.unbounded() + at,
        Some(rest) => at::TILE_STAGING + rest,
    }
}
