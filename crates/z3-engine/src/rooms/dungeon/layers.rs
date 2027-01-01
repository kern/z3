//! What a room's second layer does: water, scrolling, overlays and light.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn layer_effect_nothing(&mut self) {}

    pub fn dungeon_handle_layer_effect(&mut self) {
        match self.game.room().second_collision {
            0 | 1 => self.layer_effect_nothing(),
            2 => self.layer_effect_scroll(),
            3 => self.layer_effect_water_rapids(),
            6 => self.layer_effect_invisible_floor(),
            effect @ (4 | 5 | 7) => self.hooks.run_scene_layer_effect(&mut self.game, effect),
            _ => panic!("null dungeon layer-effect handler"),
        }
    }

    pub fn layer_effect_scroll(&mut self) {
        if self.game.room().progress & 0x8000 != 0 {
            self.game.room_mut().second_collision = 0;
            return;
        }
        self.game.room_mut().floor_speed_x = 0;
        self.game.room_mut().floor_speed_y = 0;
        let flags = self.game.room().floor_moves;
        if flags & 1 != 0 {
            return;
        }
        let accumulated = u16::from(self.game.room().floor_fraction[0x1]) + 0x80;
        self.game.room_mut().floor_fraction[0x1] = accumulated as u8;
        let movement = if flags & 2 != 0 {
            (0u16).wrapping_sub(accumulated >> 8)
        } else {
            accumulated >> 8
        };
        if flags < 4 {
            self.game.room_mut().floor_speed_x = movement;
            let offset = self.game.room().floor_x.wrapping_sub(movement);
            self.game.room_mut().floor_x = offset;
            self.game.camera_mut().front_x = self.game.camera().back_x.wrapping_add(offset);
        } else {
            self.game.room_mut().floor_speed_y = movement;
            let offset = self.game.room().floor_y.wrapping_sub(movement);
            self.game.room_mut().floor_y = offset;
            self.game.camera_mut().front_y = self.game.camera().back_y.wrapping_add(offset);
        }
    }

    pub fn layer_effect_invisible_floor(&mut self) {
        let count = (0..16)
            .filter(|&index| self.game.movables().places[index] & 0x8000 != 0)
            .count();
        let (color1, color2) = if count == 0 { (0, 0) } else { (0x2940, 0x4e60) };
        if self.game.colors().goal[0x7b] != color1 {
            self.game.colors_mut().goal[0x7b] = color1;
            self.game.colors_mut().shown[0x7b] = color1;
            self.game.colors_mut().goal[0x7c] = color2;
            self.game.colors_mut().shown[0x7c] = color2;
            self.game.display_mut().colors_changed =
                self.game.display().colors_changed.wrapping_add(1);
        }
        self.game.display_mut().blend_layers = 2;
    }

    pub fn layer_effect_water_rapids(&mut self) {
        let accumulated = u16::from(self.game.room().floor_fraction[0x1]) + 0x80;
        self.game.room_mut().floor_fraction[0x1] = accumulated as u8;
        self.game.room_mut().floor_speed_x = (0u16).wrapping_sub(accumulated >> 8);
    }

    pub fn dungeon_draw_room_overlay_apply(&mut self, mut position: usize) {
        for _ in 0..4 {
            for column in 0..4 {
                let tile = self.bg2_tile(TileWordIndex::new(position + column)) & 0x3fe;
                self.set_collision_attribute(
                    TileWordIndex::new(position + column),
                    if tile == 0xee || tile == 0xfe {
                        0
                    } else {
                        0x20
                    },
                );
            }
            position += 64;
        }
    }

    pub fn apply_grayscale_fixed_incremental(&mut self) {
        let value = self.game.display().tint_red & 0x1f;
        let target = self.game.look().tint_change;
        if value != target {
            self.dungeon_approach_fixed_color_variable(if value < target {
                value.wrapping_add(1)
            } else {
                value.wrapping_sub(1)
            });
        }
    }

    pub fn dungeon_approach_fixed_color_variable(&mut self, value: u8) {
        self.game.display_mut().tint_red = value | 0x20;
        self.game.display_mut().tint_green = value | 0x40;
        self.game.display_mut().tint_blue = value | 0x80;
    }

    pub fn dungeon_draw_room_overlay(&mut self, source: &[u8]) {
        let mut source = source;
        loop {
            assert!(source.len() >= 2);
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            if u16::from_le_bytes([source[0], source[1]]) == 0xffff {
                return;
            }
            assert!(source.len() >= 3);
            let position = usize::from(source[0] >> 2) | (usize::from(source[1] >> 2) << 6);
            if source[2] == 0xa4 {
                let middle = self.object_data::<1>(0x5aa)[0];
                let top = self.object_data::<2>(0x63c)[1];
                let bottom = self.object_data::<2>(0x642)[1];
                for column in 0..4 {
                    self.set_bg2(position + xy(column, 0), top);
                    self.set_bg2(position + xy(column, 1), middle);
                    self.set_bg2(position + xy(column, 2), middle);
                    self.set_bg2(position + xy(column, 3), bottom);
                }
            } else {
                let filler =
                    self.object_data::<6>(usize::from(self.game.room().second_floor_tiles));
                for row in 0..4 {
                    for column in 0..4 {
                        let tile = filler[(row & 1) * 4 + (column & 1)];
                        self.set_bg2(position + xy(column, row), tile);
                    }
                }
            }
            source = &source[3..];
        }
    }
}
