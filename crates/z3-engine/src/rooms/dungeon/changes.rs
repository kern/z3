//! Single tiles of a room that change while the hero is there.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_prep_sprite_induced_transfer(&mut self, x: u16, y: u16, value: u8) {
        let position = ((y.wrapping_add(1) & 0x1f8) << 3) | ((x & 0x1f8) >> 3);
        let source = self.object_data::<4>(usize::from(
            PREP_SPRITE_INDUCED_TRANSFER_SRCS[usize::from(value >> 1)],
        ));
        let attribute = self
            .hooks
            .dungeon_tile_attribute(&self.game, usize::from(source[3] & 0x3ff));
        self.show_2x2(usize::from(position), source);
        for (index, delta) in [0u16, 64, 1, 65].into_iter().enumerate() {
            let position = position.wrapping_add(delta);
            self.set_bg2_tile(TileWordIndex::new(usize::from(position)), source[index]);
            DungeonAttributes::write(
                &mut self.game,
                TileWordIndex::new(usize::from(position)),
                attribute,
            );
        }
    }

    /// Shows a new block of four tiles, in the order of [`TWO_BY_TWO`].
    pub(super) fn show_2x2(&mut self, position: usize, tiles: [u16; 4]) {
        let changes: [_; 4] = core::array::from_fn(|index| {
            let place = (position + TWO_BY_TWO[index]) as u16;
            (Self::dungeon_map_canvas_addr_no_swap(place), tiles[index])
        });
        self.game.edits_mut().add_tiles(changes);
    }

    pub fn dungeon_update_tile_map_with_common_tile(&mut self, x: u16, y: u16, value: u8) {
        if value == 8 {
            self.dungeon_prep_sprite_induced_transfer(x.wrapping_add(16), y, value.wrapping_add(2));
        }
        self.dungeon_prep_sprite_induced_transfer(x, y, value);
        self.game.display_mut().pending_map_stripes = 1;
    }

    pub fn dungeon_delete_rupee_tile(&mut self, x: u16, y: u16) {
        let position = (y & 0x1f8).wrapping_mul(8) | ((x & 0x1f8) >> 3);
        let attribute = u16::from(
            self.hooks
                .dungeon_tile_attribute(&self.game, 0x190f & 0x3ff),
        ) * 0x101;
        for delta in [0u16, 64] {
            let position = position.wrapping_add(delta);
            self.set_bg2_tile(TileWordIndex::new(usize::from(position)), 0x190f);
            self.set_collision_attribute_pair(TileWordIndex::new(usize::from(position)), attribute);
        }
        let changes = [0u16, 64].map(|delta| {
            let place = position.wrapping_add(delta);
            (Self::dungeon_map_canvas_addr_no_swap(place), 0x190f)
        });
        self.game.edits_mut().add_tiles(changes);
        self.game.room_mut().progress |= 0x1000;
        self.game.display_mut().pending_map_stripes = 1;
    }

    #[must_use]
    pub fn dungeon_map_canvas_addr_no_swap(mut position: u16) -> u16 {
        position = position.wrapping_mul(2);
        ((position & 0x40) << 4) | ((position & 0x303f) >> 1) | ((position & 0x0f80) >> 2)
    }

    #[must_use]
    pub fn dungeon_map_canvas_addr(position: u16) -> u16 {
        Self::dungeon_map_canvas_addr_no_swap(position).swap_bytes()
    }

    pub fn dungeon_store_2x2(&mut self, position: u16, tiles: [u16; 4], attribute: u8) {
        self.show_2x2(usize::from(position), tiles);
        for (delta, tile) in [0u16, 64, 1, 65].into_iter().zip(tiles) {
            let position = position.wrapping_add(delta);
            self.set_bg2_tile(TileWordIndex::new(usize::from(position)), tile);
            self.set_collision_attribute(TileWordIndex::new(usize::from(position)), attribute);
        }
        self.game.display_mut().pending_map_stripes = 1;
    }
}
