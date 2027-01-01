//! Rooms that are flooded and drained.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_set_attr_for_activated_water_off(&mut self) {
        self.game.display_mut().blend_control = 2;
        self.game.display_mut().blend_mode = 0x32;
        self.game.display_mut().blend_layers = 0;
        self.game.display_mut().scenery_window = 0;
        self.game.room_mut().collision = 0;
        self.game.set_u16(at::WINDOWED_VISIBLE_LAYERS, 0);

        let count = usize::from(self.game.room().wet_stairs_up_north >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.inner_place(index));
            self.write_attr2(destination + xy(1, 1), 0x1d1d);
            self.write_attr2(destination + xy(1, 2), 0x1d1d);
        }
        let count = usize::from(self.game.room().wet_stairs_up_south >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.stairs().step_places[index]);
            self.write_attr2(destination + xy(1, 1), 0x1d1d);
            self.write_attr2(destination + xy(1, 2), 0x1d1d);
        }
        self.game.display_mut().colors_changed = self.game.display().colors_changed.wrapping_add(1);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_adjust_water_vomit(&mut self, source: &[u16], depth: usize) {
        assert!(depth != 0 && source.len() >= depth * 4);
        let mut destination = usize::from(self.game.room().water_basin >> 1) + xy(0, 2);
        for row in source.as_chunks::<4>().0.iter().take(depth) {
            for (column, &tile) in row.iter().enumerate() {
                self.set_bg2(destination + column, tile);
            }
            destination += xy(0, 1);
        }

        destination = usize::from(self.game.room().water_basin >> 1) + xy(0, 2);
        let mut upload = 0;
        for _ in 0..4 {
            let tiles: [u16; 5] = core::array::from_fn(|row| {
                self.bg2_tile(TileWordIndex::new(destination + xy(0, row)))
            });
            let edits = self.game.edits_mut();
            edits.set_word(upload, Self::dungeon_map_canvas_addr(destination as u16));
            edits.set_word(upload + 2, 0x980);
            for (row, tile) in tiles.into_iter().enumerate() {
                edits.set_word(upload + 4 + row * 2, tile);
            }
            upload += 14;
            destination += 1;
        }
        self.game.edits_mut().end_at(upload);
        self.game.display_mut().pending_map_stripes = 1;
    }

    pub fn dungeon_set_attr_for_activated_water(&mut self) {
        self.game.set_u16(at::WINDOWED_VISIBLE_LAYERS, 0);
        let count = usize::from(self.game.stairs().dry_end >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.inner_place(index));
            self.write_attr2(destination, 0x003);
            self.write_attr2(destination + 2, 0x300);
            self.write_attr1(destination, 0xa03);
            self.write_attr1(destination + 2, 0x30a);
            self.write_attr2(destination + xy(0, 1), 0x808);
            self.write_attr2(destination + xy(2, 1), 0x808);
            for row in 1..=3 {
                self.write_attr1(destination + xy(0, row), 0x808);
                self.write_attr1(destination + xy(2, row), 0x808);
            }
        }

        let count = usize::from(self.game.room().wet_stairs >> 1);
        for index in 0..count {
            let destination = usize::from(self.game.stairs().step_places[index]);
            self.write_attr2(destination + xy(0, 3), 0x003);
            self.write_attr2(destination + xy(2, 3), 0x300);
            self.write_attr1(destination + xy(0, 3), 0xa03);
            self.write_attr1(destination + xy(2, 3), 0x30a);
            self.write_attr2(destination + xy(0, 2), 0x808);
            self.write_attr2(destination + xy(2, 2), 0x808);
            for row in 0..=2 {
                self.write_attr1(destination + xy(0, row), 0x808);
                self.write_attr1(destination + xy(2, row), 0x808);
            }
        }
        self.game.scene_mut().step = 0;
        self.game.scene_mut().turn_finished = 0;
        self.game.scene_mut().substep = 0;
    }

    pub fn flood_dam_fill(&mut self) {
        let water = self.game.window().pool_half_height.to_le_bytes()[0].wrapping_add(1);
        at::put_low(water, &mut self.game.window_mut().pool_half_height);
        if water.wrapping_add(self.game.window().bottom.to_le_bytes()[0]) >= 225 {
            self.game.room_mut().quadrant_to_draw = 0;
            self.game.scene_mut().step = 0;
            self.game.scene_mut().substep = 0;
            self.game.display_mut().windowed_visible_layers = 0;
            self.game.display_mut().windowed_blend_layers = 0;
            self.hooks.iris_spotlight_reset_table(&mut self.game);
        }
    }

    pub fn flood_dam_expand(&mut self) {
        let watergate = self.game.room().water_gate_step.wrapping_add(1);
        self.game.room_mut().water_gate_step = watergate;
        self.game.window_mut().pool_half_width = u16::from(watergate >> 1);
        let offset = (watergate >> 1).wrapping_sub(8);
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
        if watergate & 0xf != 0 {
            return;
        }
        if watergate == 64 {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        }
        let source_offset = WATERGATE_SRCS1[usize::from((watergate >> 4).wrapping_sub(1))];
        let source = self.object_data::<40>(usize::from(source_offset));
        let watergate_position = self.game.room().water_gate;
        self.room_draw_object_nx4(10, &source, usize::from(watergate_position / 2));
        let mut position = watergate_position;
        let mut transfer = 0;
        for _ in 0..3 {
            transfer = self.hooks.dungeon_prep_overlay_transfer_watergate(
                &mut self.game,
                transfer,
                position,
                0x881,
                4,
            );
            position = position.wrapping_add(6);
        }
        self.game.display_mut().pending_tile_edits = 1;
    }

    pub fn dungeon_flood_prep_tile_map(&mut self) {
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.room_mut().quadrant_to_draw = self.game.room().quadrant_to_draw.wrapping_add(4);
        let state = self.game.scene().substep.wrapping_add(1);
        self.game.scene_mut().substep = state;
        if state == 6 {
            self.game.room_mut().quadrant_to_draw = 0;
            self.game.scene_mut().substep = 0;
            self.game.scene_mut().step = 0;
        }
    }

    pub fn flood_dam_prep_tiles_init(&mut self) {
        self.game.room_mut().quadrant_to_draw = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.room_mut().quadrant_to_draw = self.game.room().quadrant_to_draw.wrapping_add(4);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn watergate_main_state1(&mut self) {
        at::put_low(0, &mut self.game.area_mut().transition);
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.room_mut().quadrant_to_draw = self.game.room().quadrant_to_draw.wrapping_add(4);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }
}
