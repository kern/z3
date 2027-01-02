//! Rooms that are flooded and drained.

use super::names::*;
use super::*;
use crate::words::{blend, ground};

/// Tiles across the gate of a dam.
const GATE_WIDE: usize = 10;
/// Rooms are drawn in so many steps for each of their quarters.
const QUARTER_STEPS: u8 = 4;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    /// The next part of the room is drawn in the next turn.
    fn next_quadrant(&mut self) {
        let room = self.game.room_mut();
        room.quadrant_to_draw = room.quadrant_to_draw.wrapping_add(QUARTER_STEPS);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    fn write_both(&mut self, destination: usize, kind: u8) {
        self.write_attr2(destination + xy(1, 1), ground::both(kind));
        self.write_attr2(destination + xy(1, 2), ground::both(kind));
    }

    pub fn dungeon_set_attr_for_activated_water_off(&mut self) {
        self.game.display_mut().blend_control = blend::LAYERS;
        self.game.display_mut().blend_mode = blend::BACKDROP | blend::CAST | blend::BACK;
        self.game.display_mut().blend_layers = 0;
        self.game.display_mut().scenery_window = 0;
        self.game.room_mut().collision = 0;
        self.game.set_u16(at::WINDOWED_VISIBLE_LAYERS, 0);

        let count = usize::from(self.game.room().wet_stairs_up_north >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.inner_place(index));
            self.write_both(destination, ground::WATER_STAIRS);
        }
        let count = usize::from(self.game.room().wet_stairs_up_south >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.stairs().step_places[index]);
            self.write_both(destination, ground::WATER_STAIRS);
        }
        self.game.display_mut().colors_changed = self.game.display().colors_changed.wrapping_add(1);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_adjust_water_vomit(&mut self, source: &[u16], depth: usize) {
        /// Rows that the screen gets anew, in strips for each column: its place, how many bytes
        /// follow in a column, and the tiles.
        const TALL: usize = 5;
        const IN_COLUMN: u16 = 0x0980;
        const HEAD: usize = 4;
        assert!(depth != 0 && source.len() >= depth * BLOCK);
        let mut destination = usize::from(self.game.room().water_basin >> 1) + xy(0, 2);
        for row in source.as_chunks::<BLOCK>().0.iter().take(depth) {
            for (column, &tile) in row.iter().enumerate() {
                self.set_bg2(destination + column, tile);
            }
            destination += DOWN;
        }

        destination = usize::from(self.game.room().water_basin >> 1) + xy(0, 2);
        let mut upload = 0;
        for _ in 0..BLOCK {
            let tiles: [u16; TALL] = core::array::from_fn(|row| {
                self.bg2_tile(TileWordIndex::new(destination + xy(0, row)))
            });
            let edits = self.game.edits_mut();
            edits.set_word(upload, Self::dungeon_map_canvas_addr(destination as u16));
            edits.set_word(upload + 2, IN_COLUMN);
            for (row, tile) in tiles.into_iter().enumerate() {
                edits.set_word(upload + HEAD + row * 2, tile);
            }
            upload += HEAD + TALL * 2;
            destination += 1;
        }
        self.game.edits_mut().end_at(upload);
        self.game.display_mut().pending_map_stripes = 1;
    }

    pub fn dungeon_set_attr_for_activated_water(&mut self) {
        let deep = ground::both(ground::DEEP_WATER);
        self.game.set_u16(at::WINDOWED_VISIBLE_LAYERS, 0);
        let count = usize::from(self.game.stairs().dry_end >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.inner_place(index));
            self.write_steps_end(destination);
            self.write_attr2(destination + xy(0, 1), deep);
            self.write_attr2(destination + xy(2, 1), deep);
            for row in 1..=TRIO {
                self.write_attr1(destination + xy(0, row), deep);
                self.write_attr1(destination + xy(2, row), deep);
            }
        }

        let count = usize::from(self.game.room().wet_stairs >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.stairs().step_places[index]);
            self.write_steps_end(destination + xy(0, TRIO));
            self.write_attr2(destination + xy(0, 2), deep);
            self.write_attr2(destination + xy(2, 2), deep);
            for row in 0..=2 {
                self.write_attr1(destination + xy(0, row), deep);
                self.write_attr1(destination + xy(2, row), deep);
            }
        }
        self.game.scene_mut().step = 0;
        self.game.scene_mut().turn_finished = 0;
        self.game.scene_mut().substep = 0;
    }

    pub fn flood_dam_fill(&mut self) {
        /// The line below the picture.
        const LAST_LINE: u8 = 225;
        let water = self.game.window().pool_half_height.to_le_bytes()[0].wrapping_add(1);
        at::put_low(water, &mut self.game.window_mut().pool_half_height);
        if water.wrapping_add(self.game.window().bottom.to_le_bytes()[0]) >= LAST_LINE {
            self.game.room_mut().quadrant_to_draw = 0;
            self.game.scene_mut().step = 0;
            self.game.scene_mut().substep = 0;
            self.game.display_mut().windowed_visible_layers = 0;
            self.game.display_mut().windowed_blend_layers = 0;
            self.hooks.iris_spotlight_reset_table(&mut self.game);
        }
    }

    pub fn flood_dam_expand(&mut self) {
        /// Steps until the water is as wide as it gets, and how often the gate looks another way.
        const STEPS: u8 = 64;
        const EVERY: u8 = 16;
        /// The edge of the water is so many lines high.
        const EDGE: u8 = 8;
        /// The gate is shown in parts of three columns: where the next one is, and how they are
        /// laid out.
        const PARTS: usize = 3;
        const PART_WIDE: u16 = 6;
        const IN_COLUMNS: u16 = 0x881;
        let watergate = self.game.room().water_gate_step.wrapping_add(1);
        self.game.room_mut().water_gate_step = watergate;
        self.game.window_mut().pool_half_width = u16::from(watergate >> 1);
        let offset = (watergate >> 1).wrapping_sub(EDGE);
        at::put_low(
            self.game.window().flood_rows.to_le_bytes()[0],
            &mut self.game.window_mut().bottom,
        );
        let spotlight = self.game.window().row.to_le_bytes()[0].wrapping_add(1);
        at::put_low(spotlight, &mut self.game.window_mut().row);
        at::put_low(
            spotlight.wrapping_add(offset),
            &mut self.game.window_mut().pool_half_height,
        );
        if !watergate.is_multiple_of(EVERY) {
            return;
        }
        if watergate == STEPS {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        }
        let source_offset = WATERGATE_SRCS1[usize::from((watergate / EVERY).wrapping_sub(1))];
        let source = self.object_data::<{ GATE_WIDE * BLOCK }>(usize::from(source_offset));
        let watergate_position = self.game.room().water_gate;
        self.room_draw_object_nx4(GATE_WIDE, &source, usize::from(watergate_position / 2));
        let mut position = watergate_position;
        let mut transfer = 0;
        for _ in 0..PARTS {
            transfer = self.hooks.dungeon_prep_overlay_transfer_watergate(
                &mut self.game,
                transfer,
                position,
                IN_COLUMNS,
                BLOCK,
            );
            position = position.wrapping_add(PART_WIDE);
        }
        self.game.display_mut().pending_tile_edits = 1;
    }

    pub fn dungeon_flood_prep_tile_map(&mut self) {
        /// Steps in which the room fills.
        const STEPS: u8 = 6;
        self.water_flood_build_one_quadrant_for_canvas();
        self.next_quadrant();
        if self.game.scene().substep == STEPS {
            self.game.room_mut().quadrant_to_draw = 0;
            self.game.scene_mut().substep = 0;
            self.game.scene_mut().step = 0;
        }
    }

    pub fn flood_dam_prep_tiles_init(&mut self) {
        self.game.room_mut().quadrant_to_draw = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.water_flood_build_one_quadrant_for_canvas();
        self.next_quadrant();
    }

    pub fn watergate_main_state1(&mut self) {
        at::put_low(0, &mut self.game.area_mut().transition);
        self.water_flood_build_one_quadrant_for_canvas();
        self.next_quadrant();
    }
}
