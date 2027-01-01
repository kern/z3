//! The camera in a room, and how it follows through an edge.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn adjust_quadrant_and_camera_right(&mut self) {
        self.game.room_mut().quadrant_x ^= 1;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_x, 0, 0x100);
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn adjust_quadrant_and_camera_left(&mut self) {
        self.game.room_mut().quadrant_x ^= 1;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_x, 0, 0xff00);
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn adjust_quadrant_and_camera_down(&mut self) {
        self.game.room_mut().quadrant_y ^= 2;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_y, 0, 0x100);
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn adjust_quadrant_and_camera_up(&mut self) {
        self.game.room_mut().quadrant_y ^= 2;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_y, 0, 0xff00);
        self.set_and_save_visited_quadrant_flags();
    }

    pub(super) fn finish_room_edge_plane_change(&mut self) {
        if self.game.room().turns_around & 1 != 0 {
            self.game.hero_mut().layer ^= 1;
            self.game.hero_mut().collision_layer = self.game.hero().layer;
        }
        if self.game.room().turns_around & 2 != 0 {
            self.game.room_mut().dungeon ^= 2;
        }
    }

    pub(super) fn update_fullsize_x(&mut self) {
        let flag = LAYOUT_QUADRANT_FLAGS[usize::from(self.game.room().layout_quadrant)];
        self.game.room_mut().is_wide = if self.game.room().blown_wall_x != 0
            || flag
                & if self.game.room().quadrant_x != 0 {
                    2
                } else {
                    1
                }
                == 0
        {
            2
        } else {
            0
        };
    }

    pub(super) fn update_fullsize_y(&mut self) {
        let flag = LAYOUT_QUADRANT_FLAGS[usize::from(self.game.room().layout_quadrant)];
        self.game.room_mut().is_tall = if self.game.room().blown_wall_y != 0
            || flag
                & if self.game.room().quadrant_y != 0 {
                    8
                } else {
                    4
                }
                == 0
        {
            2
        } else {
            0
        };
    }

    pub fn handle_edge_transition_movement_east_right_by8(&mut self) {
        self.game.hero_mut().x = self.game.hero().x.wrapping_add(8);
        self.dungeon_start_inter_room_trans_right();
    }

    pub fn handle_edge_transition_movement_south_down_by16(&mut self) {
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(16);
        self.dungeon_start_inter_room_trans_down();
    }

    pub fn dungeon_handle_edge_transition_movement(&mut self, direction: u8) {
        let mask = [3u8, 3, 12, 12][usize::from(direction)];
        self.game.hero_mut().direction &= mask;
        match direction {
            0 => self.dungeon_start_inter_room_trans_right(),
            1 => self.dungeon_start_inter_room_trans_left(),
            2 => self.dungeon_start_inter_room_trans_down(),
            3 => self.dungeon_start_inter_room_trans_up(),
            _ => panic!("invalid edge-transition direction"),
        }
    }

    pub fn dungeon_try_screen_edge_transition(&mut self) {
        let direction = if self.game.hero().step_y != 0 {
            let y = self.game.hero().y & 0x1ff;
            if y < 4 {
                Some(3)
            } else if y >= 476 {
                Some(2)
            } else {
                None
            }
        } else {
            None
        }
        .or_else(|| {
            if self.game.hero().step_x == 0 {
                return None;
            }
            let x = self.game.hero().x & 0x1ff;
            if x < 8 {
                Some(1)
            } else if x >= 489 {
                Some(0)
            } else {
                None
            }
        });
        if let Some(direction) = direction
            && !self
                .hooks
                .link_check_for_edge_screen_transition(&mut self.game)
            && self.game.scene().module == 7
        {
            self.dungeon_handle_edge_transition_movement(direction);
            if self.game.scene().module == 7 {
                self.game.scene_mut().step = 2;
            }
        }
    }

    pub fn handle_edge_transition_adjust_camera_boundaries(&mut self, transition: u8) {
        at::put_low(transition, &mut self.game.area_mut().transition);
        let direction = self.game.hero().direction;
        if direction & 3 != 0 {
            let mut index = if direction & 1 != 0 { 0 } else { 2 };
            if self.game.room().quadrant_x != 0 {
                index += 1;
            }
            let low = CAMERA_BOUNDS_X[index];
            self.game.camera_mut().follow_x_low = low;
            self.game.camera_mut().follow_x_high = low + 2;
        } else {
            let mut index = if direction & 4 != 0 { 0 } else { 2 };
            if self.game.room().quadrant_y != 0 {
                index += 1;
            }
            let low = CAMERA_BOUNDS_Y[index];
            self.game.camera_mut().follow_y_low = low;
            self.game.camera_mut().follow_y_high = low + 2;
        }
    }

    pub fn dungeon_handle_camera(&mut self) {
        let y_velocity = self.game.hero().step_y;
        if y_velocity != 0 {
            let z = if self.game.camera().follows_height != 0 && self.game.hero().z != 0xffff {
                self.game.hero().z
            } else {
                0
            };
            let y = self.game.hero().y.wrapping_sub(z) & 0x1ff;
            let y = y.wrapping_add(12);
            let scroll = if y_velocity < 0 { -1i16 } else { 1i16 };
            for _ in 0..y_velocity.unsigned_abs() {
                let mut quadrant = usize::from(self.game.room().is_tall >> 1);
                let reached = if y_velocity < 0 {
                    y <= self.game.camera().follow_y_low
                } else {
                    quadrant += 2;
                    y >= self.game.camera().follow_y_high
                };
                if !reached || self.game.camera().back_y == self.game.camera().bounds_y[quadrant] {
                    continue;
                }
                self.game.camera_mut().back_y =
                    self.game.camera().back_y.wrapping_add_signed(scroll);
                if self.game.room().number == 0xffff {
                    continue;
                }
                self.game.camera_mut().front_y_fraction =
                    self.game.camera().front_y_fraction.wrapping_add(0x8000);
                let half =
                    (scroll >> 1) + i16::from(self.game.camera().front_y_fraction & 0x8000 == 0);
                self.game.camera_mut().front_y =
                    self.game.camera().front_y.wrapping_add_signed(half);
                self.game.camera_mut().follow_y_low =
                    self.game.camera().follow_y_low.wrapping_add_signed(scroll);
                self.game.camera_mut().follow_y_high =
                    self.game.camera().follow_y_low.wrapping_add(2);
            }
        }
        let x_velocity = self.game.hero().step_x;
        if x_velocity != 0 {
            let x = (self.game.hero().x & 0x1ff).wrapping_add(8);
            let scroll = if x_velocity < 0 { -1i16 } else { 1i16 };
            for _ in 0..x_velocity.unsigned_abs() {
                let mut quadrant = usize::from(self.game.room().is_wide >> 1);
                let reached = if x_velocity < 0 {
                    x <= self.game.camera().follow_x_low
                } else {
                    quadrant += 2;
                    x >= self.game.camera().follow_x_high
                };
                if !reached || self.game.camera().back_x == self.game.camera().bounds_x[quadrant] {
                    continue;
                }
                self.game.camera_mut().back_x =
                    self.game.camera().back_x.wrapping_add_signed(scroll);
                if self.game.room().number == 0xffff {
                    continue;
                }
                self.game.camera_mut().front_x_fraction =
                    self.game.camera().front_x_fraction.wrapping_add(0x8000);
                let half =
                    (scroll >> 1) + i16::from(self.game.camera().front_x_fraction & 0x8000 == 0);
                self.game.camera_mut().front_x =
                    self.game.camera().front_x.wrapping_add_signed(half);
                self.game.camera_mut().follow_x_low =
                    self.game.camera().follow_x_low.wrapping_add_signed(scroll);
                self.game.camera_mut().follow_x_high =
                    self.game.camera().follow_x_low.wrapping_add(2);
            }
        }
        if self.game.room().number != 0xffff
            && matches!(self.game.room().back_layer, 0 | 2 | 3 | 4 | 6..=u8::MAX)
        {
            self.game.camera_mut().front_x = self.game.camera().back_x;
            self.game.camera_mut().front_y = self.game.camera().back_y;
        }
    }

    pub fn dungeon_transition_scroll_room(&mut self) {
        let counter = self.game.room().transition_step.wrapping_add(1);
        self.game.room_mut().transition_step = counter;
        let direction = usize::from(self.game.area().transition.to_le_bytes()[0]);
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
        let delta = STAIRCASE_TAB3[direction] as u16;
        let value = if direction >= 2 {
            let value = self.game.camera().back_x.wrapping_add(delta) & !1;
            self.game.camera_mut().front_x = value;
            self.game.camera_mut().back_x = value;
            if counter >= STAIRCASE_TAB4[direction] as u8 {
                self.game.hero_mut().x = self.game.hero().x.wrapping_add(delta);
            }
            value
        } else {
            let value = self.game.camera().back_y.wrapping_add(delta) & !1;
            self.game.camera_mut().front_y = value;
            self.game.camera_mut().back_y = value;
            if counter >= STAIRCASE_TAB4[direction] as u8 {
                self.game.hero_mut().y = self.game.hero().y.wrapping_add(delta);
            }
            value
        };
        if value & 0x1fc == self.game.camera().targets[direction] {
            self.set_and_save_visited_quadrant_flags();
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
            self.game.room_mut().transition_step = 0;
            if self.game.scene().step == 2 {
                self.water_flood_build_one_quadrant_for_canvas();
            }
        }
    }
}
