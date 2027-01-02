//! Single tiles of a room that change while the hero is there.

use super::names::*;
use super::*;
use crate::words::{ROOM_DOTS, TILE, ground};

/// What a creature that lies on two places leaves: the tiles to its right come next.
const WIDE_CHANGE: u8 = 8;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    /// Which tile of a room is at a place.
    pub(super) fn tile_at(x: u16, y: u16) -> u16 {
        (y % ROOM_DOTS / TILE * DOWN as u16) | (x % ROOM_DOTS / TILE)
    }

    pub fn dungeon_prep_sprite_induced_transfer(&mut self, x: u16, y: u16, value: u8) {
        let position = Self::tile_at(x, y.wrapping_add(1));
        let source = self.object_data::<BLOCK>(usize::from(
            PREP_SPRITE_INDUCED_TRANSFER_SRCS[usize::from(value >> 1)],
        ));
        let attribute = self
            .hooks
            .dungeon_tile_attribute(&self.game, usize::from(source[BLOCK - 1] & PICTURE));
        self.show_2x2(usize::from(position), source);
        for (index, delta) in TWO_BY_TWO.into_iter().enumerate() {
            let position = position.wrapping_add(delta as u16);
            self.set_bg2_tile(TileWordIndex::new(usize::from(position)), source[index]);
            DungeonAttributes::write(
                &mut self.game,
                TileWordIndex::new(usize::from(position)),
                attribute,
            );
        }
    }

    /// Shows a new block of four tiles, in the order of [`TWO_BY_TWO`].
    pub(super) fn show_2x2(&mut self, position: usize, tiles: [u16; BLOCK]) {
        let changes: [_; BLOCK] = core::array::from_fn(|index| {
            let place = (position + TWO_BY_TWO[index]) as u16;
            (Self::dungeon_map_canvas_addr_no_swap(place), tiles[index])
        });
        self.game.edits_mut().add_tiles(changes);
    }

    pub fn dungeon_update_tile_map_with_common_tile(&mut self, x: u16, y: u16, value: u8) {
        if value == WIDE_CHANGE {
            self.dungeon_prep_sprite_induced_transfer(
                x.wrapping_add(TILE * 2),
                y,
                value.wrapping_add(2),
            );
        }
        self.dungeon_prep_sprite_induced_transfer(x, y, value);
        self.game.display_mut().pending_map_stripes = 1;
    }

    pub fn dungeon_delete_rupee_tile(&mut self, x: u16, y: u16) {
        /// The bare floor below coins.
        const FLOOR: u16 = 0x190f;
        let position = Self::tile_at(x, y);
        let kind = self
            .hooks
            .dungeon_tile_attribute(&self.game, usize::from(FLOOR & PICTURE));
        for delta in [0, DOWN as u16] {
            let position = position.wrapping_add(delta);
            self.set_bg2_tile(TileWordIndex::new(usize::from(position)), FLOOR);
            self.set_collision_attribute_pair(
                TileWordIndex::new(usize::from(position)),
                ground::both(kind),
            );
        }
        let changes = [0, DOWN as u16].map(|delta| {
            let place = position.wrapping_add(delta);
            (Self::dungeon_map_canvas_addr_no_swap(place), FLOOR)
        });
        self.game.edits_mut().add_tiles(changes);
        self.game.room_mut().progress |= SOLVED;
        self.game.display_mut().pending_map_stripes = 1;
    }

    #[must_use]
    pub fn dungeon_map_canvas_addr_no_swap(position: u16) -> u16 {
        /// The screen keeps rows of half a room, one quarter of the room after the other.
        const WIDE: u16 = 32;
        const QUARTER: u16 = WIDE * WIDE;
        const ROWS: u16 = 64;
        let (column, row) = (position % DOWN as u16, position / DOWN as u16 % ROWS);
        let front = position & Tiles::FRONT as u16;
        let quarter = column / WIDE + row / WIDE * 2;
        front | (quarter * QUARTER) | (row % WIDE * WIDE) | (column % WIDE)
    }

    #[must_use]
    pub fn dungeon_map_canvas_addr(position: u16) -> u16 {
        Self::dungeon_map_canvas_addr_no_swap(position).swap_bytes()
    }

    pub fn dungeon_store_2x2(&mut self, position: u16, tiles: [u16; BLOCK], attribute: u8) {
        self.show_2x2(usize::from(position), tiles);
        for (delta, tile) in TWO_BY_TWO.into_iter().zip(tiles) {
            let position = position.wrapping_add(delta as u16);
            self.set_bg2_tile(TileWordIndex::new(usize::from(position)), tile);
            self.set_collision_attribute(TileWordIndex::new(usize::from(position)), attribute);
        }
        self.game.display_mut().pending_map_stripes = 1;
    }
}
