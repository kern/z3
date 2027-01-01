//! Characters and the tiles that they touch.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_check_tile_collision(&mut self, slot: usize) -> u8 {
        self.sprite_check_tile_collision2(slot);
        self.game.sprite(slot).wall_collision()
    }

    pub fn sprite_bounce_from_tile_collision(&mut self, slot: usize) -> u8 {
        let collision = self.sprite_check_tile_collision(slot);
        if collision & 3 != 0 {
            self.game.set_sprite_velocity_x(
                slot,
                (0u8).wrapping_sub(self.game.sprite(slot).velocity_x()),
            );
            self.game
                .set_sprite_scratch_g(slot, self.game.sprite(slot).scratch_g().wrapping_add(1));
        }
        if collision & 12 != 0 {
            self.game.set_sprite_velocity_y(
                slot,
                (0u8).wrapping_sub(self.game.sprite(slot).velocity_y()),
            );
            self.game
                .set_sprite_scratch_g(slot, self.game.sprite(slot).scratch_g().wrapping_add(1));
            return self.game.sprite(slot).scratch_g();
        }
        0
    }

    pub fn get_tile_attribute(&mut self, floor: u8, x: &mut u16, y: u16) -> u8 {
        let tile = if self.game.scene().indoors != 0 {
            let mut index = if floor >= 1 { 0x1000 } else { 0 };
            index += usize::from((*x & 0x1f8) >> 3);
            index += usize::from((y & 0x1f8) << 3);
            self.game.tiles().kinds[index]
        } else {
            *x >>= 3;
            self.hooks.tile_attribute(&mut self.game, floor, x, y)
        };
        self.game.cast_mut().tile_kind = tile;
        tile
    }

    pub fn sprite_get_tile_attribute(&mut self, slot: usize, x: &mut u16, y: u16) -> u8 {
        self.get_tile_attribute(self.game.sprite(slot).floor(), x, y)
    }

    pub fn sprite_check_tile_collision2(&mut self, slot: usize) {
        self.game.set_sprite_wall_collision(slot, 0);
        if (self.game.sprite(slot).flags4() as i8) < 0 || self.game.room().collision == 0 {
            self.sprite_check_tile_collision_single_layer(slot);
            return;
        }
        self.game.cast_mut().temporary = self.game.sprite(slot).floor();
        self.game.set_sprite_floor(slot, 1);
        self.sprite_check_tile_collision_single_layer(slot);
        if self.game.room().collision == 4 {
            self.game.set_sprite_floor(slot, self.game.cast().temporary);
            return;
        }
        self.game.set_sprite_floor(slot, 0);
        self.sprite_check_tile_collision_single_layer(slot);
        self.game.cast_mut().upper_tile_kinds[slot] = self.game.cast().tile_kind;
    }

    pub fn sprite_check_tile_collision_single_layer(&mut self, slot: usize) {
        if self.game.sprite(slot).flags2() & 0x20 != 0 {
            if self.sprite_check_tile_property(slot, 0x6a) {
                self.game.set_sprite_wall_collision(
                    slot,
                    self.game.sprite(slot).wall_collision().wrapping_add(1),
                );
            }
            return;
        }
        if (self.game.sprite(slot).flags4() as i8) < 0 || self.game.room().collision == 0 {
            let y_velocity = self.game.sprite(slot).velocity_y();
            if y_velocity != 0 {
                self.sprite_check_for_tile_in_direction_vertical(
                    slot,
                    usize::from(y_velocity as i8 >= 0),
                );
            }
            let x_velocity = self.game.sprite(slot).velocity_x();
            if x_velocity != 0 {
                self.sprite_check_for_tile_in_direction_horizontal(
                    slot,
                    if (x_velocity as i8) < 0 { 2 } else { 3 },
                );
            }
        } else {
            for direction in [1, 0] {
                self.sprite_check_for_tile_in_direction_vertical(slot, direction);
            }
            for direction in [3, 2] {
                self.sprite_check_for_tile_in_direction_horizontal(slot, direction);
            }
        }
        if (self.game.sprite(slot).flags5() as i8) < 0 || self.game.sprite(slot).z() != 0 {
            return;
        }
        self.sprite_check_tile_property(slot, 0x68);
        let tile = self.game.cast().tile_kind;
        self.game.set_sprite_scratch_i(slot, tile);
        match tile {
            0x1c if self.game.drawing().sorts != 0 && self.game.sprite(slot).state() == 11 => {
                self.game.set_sprite_floor(slot, 1);
            }
            0x20 if self.game.sprite(slot).flags() & 1 != 0 => {
                if self.game.scene().indoors == 0 {
                    self.sprite_func8(slot);
                } else {
                    self.game.set_sprite_state(slot, 5);
                    if self.game.character_rules(slot).fall_pictures.is_some() {
                        self.game
                            .set_sprite_cel_flags(slot, self.game.sprite(slot).cel_flags() & !1);
                        self.game.set_sprite_main_delay(slot, 63);
                    } else {
                        self.game.set_sprite_main_delay(slot, 95);
                    }
                }
            }
            0x0c if self.game.cast().upper_tile_kinds[slot] == 0x1c => {
                self.sprite_fall_adjust_position(slot);
                self.game.set_sprite_wall_collision(
                    slot,
                    self.game.sprite(slot).wall_collision() | 0x20,
                );
            }
            0x68..=0x6b => self.sprite_apply_conveyor(slot, tile),
            8 if self.game.room().collision == 4 => self.sprite_apply_conveyor(slot, 0x6a),
            _ => {}
        }
    }

    pub fn sprite_check_for_tile_in_direction_horizontal(&mut self, slot: usize, direction: usize) {
        if !self.sprite_check_tile_in_direction(slot, direction) {
            return;
        }
        self.game.set_sprite_wall_collision(
            slot,
            self.game.sprite(slot).wall_collision() | SPRITE_FUNC7_TAB[direction],
        );
        if self.game.sprite(slot).subtype() & 7 < 5 {
            let displacement = if self.game.sprite(slot).scratch_f() != 0 {
                3
            } else {
                1
            };
            self.sprite_add_xy(
                slot,
                if direction & 1 != 0 {
                    -displacement
                } else {
                    displacement
                },
                0,
            );
        }
    }

    pub fn sprite_check_for_tile_in_direction_vertical(&mut self, slot: usize, direction: usize) {
        if !self.sprite_check_tile_in_direction(slot, direction) {
            return;
        }
        self.game.set_sprite_wall_collision(
            slot,
            self.game.sprite(slot).wall_collision() | SPRITE_FUNC7_TAB[direction],
        );
        if self.game.sprite(slot).subtype() & 7 < 5 {
            let displacement = if self.game.sprite(slot).scratch_f() != 0 {
                3
            } else {
                1
            };
            self.sprite_add_xy(
                slot,
                0,
                if direction & 1 != 0 {
                    -displacement
                } else {
                    displacement
                },
            );
        }
    }

    pub fn sprite_check_tile_in_direction(&mut self, slot: usize, direction: usize) -> bool {
        let flags = self.game.sprite(slot).flags() & 0xf0;
        self.sprite_check_tile_property(slot, 2 * (usize::from(flags >> 2) + direction))
    }

    pub fn sprite_check_tile_property(&mut self, slot: usize, index: usize) -> bool {
        let index = index >> 1;
        let (mut x, y, in_bounds) = if self.game.scene().indoors != 0 {
            let x = (self.game.cast().x.wrapping_add(8) & 0x1ff)
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_X[index]))
                .wrapping_sub(8);
            let y = (self.game.cast().y.wrapping_add(8) & 0x1ff)
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_Y[index]))
                .wrapping_sub(8);
            (x, y, x < 0x200 && y < 0x200)
        } else {
            let x = self
                .game
                .cast()
                .x
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_X[index]));
            let y = self
                .game
                .cast()
                .y
                .wrapping_add_signed(i16::from(SPRITE_FUNC5_Y[index]));
            let valid = x.wrapping_sub(self.game.cast().region_x) < self.game.cast().region_width
                && y.wrapping_sub(self.game.cast().region_y) < self.game.cast().region_height;
            (x, y, valid)
        };
        if !in_bounds {
            if self.game.sprite(slot).flags2() & 0x40 != 0 {
                self.game.set_sprite_state(slot, 0);
                return false;
            }
            return true;
        }
        let tile = self.sprite_get_tile_attribute(slot, &mut x, y);
        if self.game.sprite(slot).deflection_bits() & 8 != 0 {
            let simplified = SPRITE_SIMPLIFIED_TILE_ATTR[usize::from(tile)];
            if simplified == 4 {
                if self.game.scene().indoors == 0 {
                    self.game.set_sprite_scratch_e(slot, 4);
                }
            } else if simplified >= 1 {
                return if (0x10..0x14).contains(&self.game.cast().tile_kind) {
                    self.entity_check_sloped_tile_collision(x, y)
                } else {
                    true
                };
            }
            return false;
        }
        if self.game.sprite(slot).flags5() & 0x40 != 0 {
            match self.game.character_rules(slot).water {
                WaterRule::CrossesShallows if tile == 9 => return false,
                WaterRule::StaysIn => return !matches!(tile, 8 | 9),
                WaterRule::StaysInUntilRoused if self.game.sprite(slot).scratch_e() == 0 => {
                    return !matches!(tile, 8 | 9);
                }
                _ => {}
            }
        }
        if SPRITE_FUNC5_TAB3[usize::from(tile)] == 0 {
            return false;
        }
        if (0x10..0x14).contains(&self.game.cast().tile_kind) {
            return self.entity_check_sloped_tile_collision(x, y);
        }
        if self.game.cast().tile_kind == 0x44 {
            if self.game.sprite(slot).scratch_f() != 0 && self.game.sprite(slot).damage() as i8 >= 0
            {
                let damage = if self.game.character_rules(slot).fears_spikes
                    && self.hooks.enhanced_features0() & 4096 != 0
                {
                    if self.game.sprite(slot).hit_timer() != 0 {
                        return true;
                    }
                    6
                } else {
                    4
                };
                self.ancilla_check_damage_to_sprite_preset(slot, damage);
                if self.game.sprite(slot).hit_timer() != 0 {
                    self.game.set_sprite_hit_timer(slot, 153);
                    self.game.set_sprite_scratch_f(slot, 0);
                }
            }
        } else if self.game.cast().tile_kind == 0x20 {
            return self.game.sprite(slot).flags() & 1 == 0
                || self.game.sprite(slot).scratch_f() == 0;
        }
        true
    }

    pub fn entity_check_sloped_tile_collision(&self, x: u16, y: u16) -> bool {
        let a = (y & 7) as u8;
        let slope = self.game.cast().tile_kind.wrapping_sub(0x10);
        let b = SLOPED_TILE[usize::from(slope) * 8 + usize::from(x & 7)] as u8;
        if slope < 2 { b >= a } else { a >= b }
    }

    pub fn sprite_fall_adjust_position(&mut self, slot: usize) {
        self.sprite_add_xy(
            slot,
            self.game.room().floor_speed_x as i16,
            self.game.room().floor_speed_y as i16,
        );
    }
}
