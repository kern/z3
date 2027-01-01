//! Typed access to live tile maps and their collision attributes.
//!
//! Word indices and byte offsets are distinct because legacy map16 callers
//! sometimes deliberately read unaligned words. The dungeon BG2 and overworld
//! map16 layouts alias the same bytes; neither view owns or caches a map.

use crate::fields as at;
use crate::fields::store::stored;
use crate::game::Game;

/// The tiles of the room or area that the hero is in, and what each is like.
/// A room has two layers of 64 by 64 tiles. An area has one such layer, of
/// blocks of four tiles.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Tiles {
    /// The back layer, then the front one.
    pub words: Box<[u16; Tiles::COUNT]>,
    /// How each tile behaves, in the same order. Outdoors this is room for the
    /// tiles that are about to be shown.
    pub kinds: Box<[u8; Tiles::COUNT]>,
}

impl Tiles {
    /// Where the front layer begins.
    pub const FRONT: usize = 0x1000;
    pub const COUNT: usize = 0x2000;
}

impl Default for Tiles {
    fn default() -> Self {
        Self {
            words: Box::new([0; Self::COUNT]),
            kinds: Box::new([0; Self::COUNT]),
        }
    }
}

stored! { Tiles, "tiles";
    DUNG_BG2: words, [u16; Tiles::COUNT];
    DUNG_BG2_ATTR_TABLE: kinds, [u8; Tiles::COUNT];
}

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

/// A view of the tiles from one of the layers on. The original sometimes runs
/// past the end of a layer, or even of both, into what follows.
#[derive(Clone, Copy, Debug)]
pub struct TileMap {
    first: usize,
}

pub const DUNGEON_BG2: TileMap = TileMap { first: 0 };
pub const DUNGEON_BG1: TileMap = TileMap {
    first: Tiles::FRONT,
};
pub const OVERWORLD_MAP16: TileMap = DUNGEON_BG2;

impl TileMap {
    #[must_use]
    pub fn read(self, game: &Game<'_>, index: TileWordIndex) -> u16 {
        match game.tiles().words.get(self.first + index.0) {
            Some(&tile) => tile,
            None => self.read_bytes(game, index.0 * 2),
        }
    }

    pub fn write(self, game: &mut Game<'_>, index: TileWordIndex, tile: u16) {
        match game.tiles_mut().words.get_mut(self.first + index.0) {
            Some(place) => *place = tile,
            None => self.write_bytes(game, index.0 * 2, tile),
        }
    }

    #[must_use]
    pub fn read_at_byte(self, game: &Game<'_>, offset: TileByteOffset) -> u16 {
        if offset.0.is_multiple_of(2) {
            self.read(game, TileWordIndex(offset.0 / 2))
        } else {
            self.read_bytes(game, offset.0)
        }
    }

    pub fn write_at_byte(self, game: &mut Game<'_>, offset: TileByteOffset, tile: u16) {
        if offset.0.is_multiple_of(2) {
            self.write(game, TileWordIndex(offset.0 / 2), tile);
        } else {
            self.write_bytes(game, offset.0, tile);
        }
    }

    fn read_bytes(self, game: &Game<'_>, offset: usize) -> u16 {
        game.get_u16(at::DUNG_BG2.unbounded() + self.first * 2 + offset)
    }

    fn write_bytes(self, game: &mut Game<'_>, offset: usize, tile: u16) {
        game.set_u16(at::DUNG_BG2.unbounded() + self.first * 2 + offset, tile);
    }
}

/// How the tiles of a room behave, by the same numbers as the tiles. Like the
/// maps, read and written past the end where the original does.
#[derive(Clone, Copy, Debug)]
pub struct DungeonAttributes;

impl DungeonAttributes {
    #[must_use]
    pub fn read(game: &Game<'_>, index: TileWordIndex) -> u8 {
        match game.tiles().kinds.get(index.0) {
            Some(&kind) => kind,
            None => game.get_u8(at::DUNG_BG2_ATTR_TABLE.unbounded() + index.0),
        }
    }

    /// Reads a tile that may lie just before the first or behind the last.
    #[must_use]
    pub fn read_near(game: &Game<'_>, index: i32) -> u8 {
        let start = at::DUNG_BG2_ATTR_TABLE.unbounded();
        game.get_u8(start.offset_by(index as isize))
    }

    pub fn write(game: &mut Game<'_>, index: TileWordIndex, attribute: u8) {
        match game.tiles_mut().kinds.get_mut(index.0) {
            Some(kind) => *kind = attribute,
            None => game.set_u8(at::DUNG_BG2_ATTR_TABLE.unbounded() + index.0, attribute),
        }
    }

    /// Reads a tile and the next one.
    #[must_use]
    pub fn read_pair(game: &Game<'_>, index: TileWordIndex) -> u16 {
        let next = TileWordIndex(index.0 + 1);
        u16::from_le_bytes([Self::read(game, index), Self::read(game, next)])
    }

    /// Writes a tile and the next one.
    pub fn write_pair(game: &mut Game<'_>, index: TileWordIndex, attributes: u16) {
        let [kind, next_kind] = attributes.to_le_bytes();
        Self::write(game, index, kind);
        Self::write(game, TileWordIndex(index.0 + 1), next_kind);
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
        game.tiles_mut().words[..2].copy_from_slice(&[0x2211, 0x4433]);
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
