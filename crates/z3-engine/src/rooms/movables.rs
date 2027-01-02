//! The blocks, pots and torches of a room.

use crate::fields as at;
use crate::fields::store::stored;

/// The last of the tiles below something.
const LAST: usize = Movables::TILES - 1;
/// Parts of a dot.
const DOT: u32 = 256;

/// What can be pushed, lifted or lit, and its state.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Movables {
    pub states: [u16; Movables::COUNT],
    /// Where each is in the list of all rooms.
    pub sources: [u16; Movables::COUNT],
    /// Where each is, with the highest bit for a torch that is lit.
    pub places: [u16; Movables::COUNT],
    /// The blocks that are being pushed, counted from 1.
    pub held: [u8; 2],
    pub torch_timers: [u8; Movables::COUNT],
    /// The torch that is lit or goes out.
    pub torch: u8,
    /// How far a pushed block has fallen into a hole.
    pub fall_step: u8,
    pub fall_timer: u8,
    pub push_direction: u8,
    pub was_pushed: u8,
    /// The tiles below each, in the order of [`Movables::tiles_below`].
    below: [[u16; Movables::COUNT]; Movables::TILES],
    pub(crate) pushed_x: Pushed,
    pub(crate) pushed_y: Pushed,
    /// 1/256 of a pixel, in the low half.
    pub(crate) fractions: [u16; 2],
    /// Where in a tile each pushed block stops.
    pub push_ends: [u16; 2],
    pub push_facings: [u16; 2],
}

/// Where the two pushed blocks are. The halves of a number lie apart.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct Pushed {
    low: [u16; 2],
    high: [u16; 2],
}

impl Pushed {
    fn place(&self, index: usize) -> u16 {
        u16::from_le_bytes([self.low[index] as u8, self.high[index] as u8])
    }

    /// Moves one by 1/256 of pixels and says where it is then.
    pub(crate) fn advance(&mut self, index: usize, by: i32, fractions: &mut [u16; 2]) -> u16 {
        let [fraction, _] = fractions[index].to_le_bytes();
        let place = u32::from(self.place(index)) * DOT + u32::from(fraction);
        let [fraction, low, high, _] = place.wrapping_add_signed(by).to_le_bytes();
        at::put_low(fraction, &mut fractions[index]);
        at::put_low(low, &mut self.low[index]);
        at::put_low(high, &mut self.high[index]);
        self.place(index)
    }
}

impl Movables {
    /// The most that a room has of them together.
    pub const COUNT: usize = 16;
    /// Each covers so many tiles.
    const TILES: usize = 4;

    /// The tiles below a block, pot or peg: the left ones from the top, then the right ones.
    #[must_use]
    pub fn tiles_below(&self, index: usize) -> [u16; Self::TILES] {
        self.below.map(|tiles| tiles[index])
    }

    pub fn set_tiles_below(&mut self, index: usize, below: [u16; Self::TILES]) {
        for (tiles, tile) in self.below.iter_mut().zip(below) {
            tiles[index] = tile;
        }
    }

    #[must_use]
    pub fn pushed_x(&self, index: usize) -> u16 {
        self.pushed_x.place(index)
    }

    #[must_use]
    pub fn pushed_y(&self, index: usize) -> u16 {
        self.pushed_y.place(index)
    }

    pub fn start_push(&mut self, index: usize, x: u16, y: u16) {
        for (pushed, place) in [(&mut self.pushed_x, x), (&mut self.pushed_y, y)] {
            let [low, high] = place.to_le_bytes();
            pushed.low[index] = low.into();
            pushed.high[index] = high.into();
        }
        self.push_ends[index] = 0;
        self.fractions[index] = 0;
    }
}

stored! { Movables, "movables";
    DUNG_REPLACEMENT_TILE_STATE: states, [u16; Movables::COUNT];
    DUNG_OBJECT_POS_IN_OBJDATA: sources, [u16; Movables::COUNT];
    DUNG_OBJECT_TILEMAP_POS: places, [u16; Movables::COUNT];
    INDEX_OF_CHANGABLE_DUNGEON_OBJS: held, [u8; 2];
    DUNG_TORCH_TIMERS: torch_timers, [u8; Movables::COUNT];
    TORCH_ATTRIBUTE: torch, u8;
    PUSHEDBLOCKS_SOME_INDEX: fall_step, u8;
    PUSHEDBLOCKS_MAYBE_TIMEOUT: fall_timer, u8;
    PUSH_BLOCK_DIRECTION: push_direction, u8;
    DUNG_FLAG_MOVABLE_BLOCK_WAS_PUSHED: was_pushed, u8;
    REPLACEMENT_TILEMAP_UL: below[0], [u16; Movables::COUNT];
    REPLACEMENT_TILEMAP_LL: below[1], [u16; Movables::COUNT];
    REPLACEMENT_TILEMAP_UR: below[2], [u16; Movables::COUNT];
    REPLACEMENT_TILEMAP_LR: below[LAST], [u16; Movables::COUNT];
    PUSHEDBLOCKS_X_LO: pushed_x.low, [u16; 2];
    PUSHEDBLOCKS_X_HI: pushed_x.high, [u16; 2];
    PUSHEDBLOCKS_Y_LO: pushed_y.low, [u16; 2];
    PUSHEDBLOCKS_Y_HI: pushed_y.high, [u16; 2];
    PUSHEDBLOCKS_SUBPIXEL: fractions, [u16; 2];
    PUSHEDBLOCKS_TARGET: push_ends, [u16; 2];
    PUSHEDBLOCK_FACING: push_facings, [u16; 2];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pushed_block_moves_by_parts_of_a_pixel() {
        let mut movables = Movables::default();
        movables.start_push(1, 0x1ff, 0x80);
        let back = movables.pushed_x.advance(1, -192, &mut movables.fractions);
        assert_eq!((back, movables.fractions[1]), (0x1fe, 0x40));
        let on = movables.pushed_x.advance(1, 0x1c0, &mut movables.fractions);
        assert_eq!((on, movables.fractions[1]), (0x200, 0));
        assert_eq!((movables.pushed_x(0), movables.pushed_y(1)), (0, 0x80));
    }

    #[test]
    fn each_block_has_its_own_tiles_below() {
        let mut movables = Movables::default();
        movables.set_tiles_below(3, [1, 2, 3, 4]);
        assert_eq!(movables.tiles_below(3), [1, 2, 3, 4]);
        assert_eq!(movables.tiles_below(2), [0; 4]);
    }
}
