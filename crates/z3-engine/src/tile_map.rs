//! Typed access to live tile maps and their collision attributes.
//!
//! Word indices and byte offsets are distinct because legacy map16 callers
//! sometimes deliberately read unaligned words. The dungeon BG2 and overworld
//! map16 layouts alias the same bytes; neither view owns or caches a map.

use crate::fields::{self as at, Field};
use crate::game::Game;

/// An index measured in tile words, not a memory address or byte count.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TileWordIndex(usize);

impl TileWordIndex {
    #[must_use]
    pub const fn new(index: usize) -> Self {
        Self(index)
    }

    #[must_use]
    pub const fn value(self) -> usize {
        self.0
    }
}

/// A byte offset relative to a tile map. Odd offsets remain odd unless the
/// caller explicitly requests alignment; arithmetic is not implicitly narrowed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TileByteOffset(usize);

impl TileByteOffset {
    #[must_use]
    pub const fn new(offset: usize) -> Self {
        Self(offset)
    }

    #[must_use]
    pub const fn aligned(self) -> Self {
        Self(self.0 & !1)
    }

    #[must_use]
    pub const fn value(self) -> usize {
        self.0
    }
}

/// A live layout view, retaining historical accesses beyond a logical row or
/// layer boundary when they still address the live game state.
#[derive(Clone, Copy, Debug)]
pub struct TileMap {
    base: Field,
}

pub const DUNGEON_BG2: TileMap = TileMap {
    base: at::DUNG_BG2.unbounded(),
};
pub const DUNGEON_BG1: TileMap = TileMap {
    base: at::DUNG_BG1.unbounded(),
};
pub const OVERWORLD_MAP16: TileMap = DUNGEON_BG2;

impl TileMap {
    #[must_use]
    pub fn read(self, game: &Game<'_>, index: TileWordIndex) -> u16 {
        self.read_at_byte(game, TileByteOffset::new(index.0 * 2))
    }

    pub fn write(self, game: &mut Game<'_>, index: TileWordIndex, tile: u16) {
        self.write_at_byte(game, TileByteOffset::new(index.0 * 2), tile);
    }

    #[must_use]
    pub fn read_at_byte(self, game: &Game<'_>, offset: TileByteOffset) -> u16 {
        game.get_u16(self.base + offset.0)
    }

    pub fn write_at_byte(self, game: &mut Game<'_>, offset: TileByteOffset, tile: u16) {
        game.set_u16(self.base + offset.0, tile);
    }
}

/// Like the maps, read and written past its end where the original does.
const ATTRIBUTES: Field = at::DUNG_BG2_ATTR_TABLE.unbounded();

/// Collision bytes use the same cell index as the corresponding tile word.
/// The lower dungeon floor is an explicit index offset, not another allocation.
#[derive(Clone, Copy, Debug)]
pub struct DungeonAttributes;

impl DungeonAttributes {
    #[must_use]
    pub fn read(game: &Game<'_>, index: TileWordIndex) -> u8 {
        game.get_u8(ATTRIBUTES + index.0)
    }

    /// Reads a tile that may lie just before the first or behind the last.
    #[must_use]
    pub fn read_near(game: &Game<'_>, index: i32) -> u8 {
        game.get_u8(ATTRIBUTES.offset_by(index as isize))
    }

    pub fn write(game: &mut Game<'_>, index: TileWordIndex, attribute: u8) {
        game.set_u8(ATTRIBUTES + index.0, attribute);
    }

    /// Reads two adjacent attributes without aligning their cell index.
    #[must_use]
    pub fn read_pair(game: &Game<'_>, index: TileWordIndex) -> u16 {
        game.get_u16(ATTRIBUTES + index.0)
    }

    /// Preserves legacy paired writes and their overlap with neighboring cells.
    pub fn write_pair(game: &mut Game<'_>, index: TileWordIndex, attributes: u16) {
        game.set_u16(ATTRIBUTES + index.0, attributes);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;
    use crate::z3_mapping::OriginalImage;

    #[test]
    fn shared_map_views_and_raw_patches_are_live() {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        DUNGEON_BG2.write(&mut game, TileWordIndex::new(63), 0x1234);
        assert_eq!(
            OVERWORLD_MAP16.read_at_byte(&game, TileByteOffset::new(126)),
            0x1234
        );
        game.set_u8(at::DUNG_BG2 + 127, 0xab);
        assert_eq!(DUNGEON_BG2.read(&game, TileWordIndex::new(63)), 0xab34);
        assert_eq!(DUNGEON_BG1.read(&game, TileWordIndex::new(63)), 0xa5a5);
    }

    #[test]
    fn byte_offsets_preserve_unaligned_reads_and_explicit_alignment() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.bytes_at_mut(at::DUNG_BG2, 4)
            .copy_from_slice(&[0x11, 0x22, 0x33, 0x44]);
        assert_eq!(
            OVERWORLD_MAP16.read_at_byte(&game, TileByteOffset::new(1)),
            0x3322
        );
        assert_eq!(
            OVERWORLD_MAP16.read_at_byte(&game, TileByteOffset::new(1).aligned()),
            0x2211
        );
    }

    #[test]
    fn edge_and_lower_floor_writes_preserve_the_entire_remaining_image() {
        let mut bytes = GameState::filled(0xa5);
        let mut expected = bytes.to_image();
        let mut game = Game::new(&mut bytes);
        DUNGEON_BG2.write(&mut game, TileWordIndex::new(0x1000), 0x1234);
        DungeonAttributes::write(&mut game, TileWordIndex::new(0x1000), 0x56);
        DungeonAttributes::write_pair(&mut game, TileWordIndex::new(0x1001), 0xbcde);
        OVERWORLD_MAP16.write_at_byte(&mut game, TileByteOffset::new(1), 0x789a);
        expected[0x4000..0x4002].copy_from_slice(&[0x34, 0x12]);
        expected[0x13000] = 0x56;
        expected[0x13001..0x13003].copy_from_slice(&[0xde, 0xbc]);
        expected[0x2001..0x2003].copy_from_slice(&[0x9a, 0x78]);
        assert_eq!(DUNGEON_BG1.read(&game, TileWordIndex::new(0)), 0x1234);
        assert_eq!(
            DungeonAttributes::read_pair(&game, TileWordIndex::new(0x1001)),
            0xbcde
        );
        assert_eq!(game.memory().to_image(), expected);
    }
}
