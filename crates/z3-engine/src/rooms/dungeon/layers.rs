//! What a room's second layer does: water, scrolling, overlays and light.

use super::names::*;
use super::shapes::tiles;
use super::*;
use crate::words::{NOWHERE, ground, layer};

/// How fast a floor moves in a turn, in parts of a dot.
const SPEED: u16 = 0x80;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_handle_layer_effect(&mut self) {
        /// What the second layer does.
        const SCROLLS: u8 = 2;
        const FLOWS: u8 = 3;
        const BY_THE_QUEST: [u8; 3] = [4, 5, 7];
        const IS_HIDDEN_FLOOR: u8 = 6;
        match self.game.room().second_collision {
            0 | 1 => {}
            SCROLLS => self.layer_effect_scroll(),
            FLOWS => self.layer_effect_water_rapids(),
            IS_HIDDEN_FLOOR => self.layer_effect_invisible_floor(),
            effect if BY_THE_QUEST.contains(&effect) => {
                self.hooks.run_scene_layer_effect(&mut self.game, effect);
            }
            _ => panic!("null dungeon layer-effect handler"),
        }
    }

    /// How many dots the floor moves in this turn.
    fn floor_movement(&mut self) -> u16 {
        let accumulated = u16::from(self.game.room().floor_fraction[0x1]) + SPEED;
        let [fraction, dots] = accumulated.to_le_bytes();
        self.game.room_mut().floor_fraction[0x1] = fraction;
        dots.into()
    }

    pub fn layer_effect_scroll(&mut self) {
        /// Which way the floor moves: from this number on it goes up or down.
        const DOWN_OR_UP: u16 = 4;
        if self.game.room().progress & RULER_GONE != 0 {
            self.game.room_mut().second_collision = 0;
            return;
        }
        self.game.room_mut().floor_speed_x = 0;
        self.game.room_mut().floor_speed_y = 0;
        let flags = self.game.room().floor_moves;
        if flags & 1 != 0 {
            return;
        }
        let dots = self.floor_movement();
        let movement = if flags & 2 != 0 {
            dots.wrapping_neg()
        } else {
            dots
        };
        if flags < DOWN_OR_UP {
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
        /// Two colors of the floor, which can be seen while a torch burns.
        const COLORS: [usize; 2] = [0x7b, 0x7c];
        const SEEN: [u16; 2] = [0x2940, 0x4e60];
        let colors = if self.lit_torches() == 0 {
            [0; COLORS.len()]
        } else {
            SEEN
        };
        if self.game.colors().goal[COLORS[0]] != colors[0] {
            for (index, color) in COLORS.into_iter().zip(colors) {
                self.game.colors_mut().goal[index] = color;
                self.game.colors_mut().shown[index] = color;
            }
            self.game.display_mut().colors_changed =
                self.game.display().colors_changed.wrapping_add(1);
        }
        self.game.display_mut().blend_layers = layer::BACK;
    }

    pub fn layer_effect_water_rapids(&mut self) {
        self.game.room_mut().floor_speed_x = self.floor_movement().wrapping_neg();
    }

    pub fn dungeon_draw_room_overlay_apply(&mut self, mut position: usize) {
        /// A picture of the floor, and its other half in another place.
        const KIND: u16 = PICTURE - 1;
        const FLOOR: [u16; 2] = [0xee, 0xfe];
        for _ in 0..BLOCK {
            for column in 0..BLOCK {
                let tile = self.bg2_tile(TileWordIndex::new(position + column)) & KIND;
                self.set_collision_attribute(
                    TileWordIndex::new(position + column),
                    if FLOOR.contains(&tile) {
                        ground::FLOOR
                    } else {
                        ground::PIT
                    },
                );
            }
            position += DOWN;
        }
    }

    pub fn apply_grayscale_fixed_incremental(&mut self) {
        /// The brightest that a color can be.
        const BRIGHTEST: u8 = 31;
        let value = self.game.display().tint_red & BRIGHTEST;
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
        /// The bit of each color.
        const RED: u8 = 0x20;
        const GREEN: u8 = 0x40;
        const BLUE: u8 = 0x80;
        self.game.display_mut().tint_red = value | RED;
        self.game.display_mut().tint_green = value | GREEN;
        self.game.display_mut().tint_blue = value | BLUE;
    }

    pub fn dungeon_draw_room_overlay(&mut self, source: &[u8]) {
        /// Each part has three bytes: its place, and whether it is a pit. Else it is floor.
        const PART: usize = 3;
        const SIZES: u8 = 4;
        const PIT: u8 = 0xa4;
        for part in source.chunks(PART) {
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            if part[..2] == NOWHERE.to_le_bytes() {
                return;
            }
            let position = xy((part[0] / SIZES).into(), (part[1] / SIZES).into());
            if part[2] == PIT {
                let middle = self.object_data::<1>(tiles::HOLE)[0];
                let edges = self.object_data::<{ TRIO * 2 }>(tiles::HOLE_EDGES);
                let (top, bottom) = (edges[1], edges[TRIO + 1]);
                for (row, tile) in [top, middle, middle, bottom].into_iter().enumerate() {
                    for column in 0..BLOCK {
                        self.set_bg2(position + xy(column, row), tile);
                    }
                }
            } else {
                let filler = self.tiles(self.game.room().second_floor_tiles.into());
                for row in 0..BLOCK {
                    for column in 0..BLOCK {
                        let tile = filler[row % 2 * BLOCK + column % 2];
                        self.set_bg2(position + xy(column, row), tile);
                    }
                }
            }
        }
    }
}
