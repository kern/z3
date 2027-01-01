//! Which part of a room is in view.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_adjust_after_spiral_stairs(&mut self) {
        let x_delta = (((self.game.room().number & 0x0f) as i16
            - (self.game.room().previous & 0x0f) as i16)
            * 0x200) as u16;
        self.game.hero_mut().x = self.game.hero().x.wrapping_add(x_delta);
        self.game.camera_mut().back_x = self.game.camera().back_x.wrapping_add(x_delta);
        for edge in 0..4 {
            self.game.camera_mut().bounds_x[edge] =
                self.game.camera().bounds_x[edge].wrapping_add(x_delta);
        }

        let y_delta = ((((self.game.room().number & 0xf0) >> 4) as i16
            - ((self.game.room().previous & 0xf0) >> 4) as i16)
            * 0x200) as u16;
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(y_delta);
        self.game.camera_mut().back_y = self.game.camera().back_y.wrapping_add(y_delta);
        for edge in 0..4 {
            self.game.camera_mut().bounds_y[edge] =
                self.game.camera().bounds_y[edge].wrapping_add(y_delta);
        }
    }

    pub fn dungeon_adjust_for_teleport_doors(&mut self, room: u8, flag: u8) {
        self.game.room_mut().shown = u16::from(room);
        self.game.room_mut().previous = u16::from(room);
        let x_delta = u16::from(room & 0x0f)
            .wrapping_mul(2)
            .wrapping_sub(self.game.hero().x >> 8)
            .wrapping_add(u16::from(flag))
            << 8;
        self.game.hero_mut().x = self.game.hero().x.wrapping_add(x_delta);
        self.game.camera_mut().back_x = self.game.camera().back_x.wrapping_add(x_delta);
        for edge in 0..4 {
            self.game.camera_mut().bounds_x[edge] =
                self.game.camera().bounds_x[edge].wrapping_add(x_delta);
        }

        let y_delta = u16::from((room & 0xf0) >> 3).wrapping_sub(self.game.hero().y >> 8) << 8;
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(y_delta);
        self.game.camera_mut().back_y = self.game.camera().back_y.wrapping_add(y_delta);
        for edge in 0..4 {
            self.game.camera_mut().bounds_y[edge] =
                self.game.camera().bounds_y[edge].wrapping_add(y_delta);
        }
        self.game.move_trail_to_hero_row();
    }

    pub fn set_and_save_visited_quadrant_flags(&mut self) {
        let index = usize::from(
            (self.game.room().is_tall << 2)
                .wrapping_add(self.game.room().is_wide << 1)
                .wrapping_add(self.game.room().quadrant_y)
                .wrapping_add(self.game.room().quadrant_x),
        );
        let visited =
            self.game.room().quadrants_visited | u16::from(QUADRANT_VISITING_FLAGS[index]);
        self.game.room_mut().quadrants_visited = visited;
        let room = usize::from(self.game.room().number);
        self.game.history_mut().add_to_room(room, visited);
    }

    pub fn save_quadrants_to_save_file(&mut self) {
        let room = usize::from(self.game.room().number);
        let seen = self.game.room().quadrants_visited;
        self.game.history_mut().add_to_room(room, seen);
    }

    pub fn dung_save_data_for_current_room(&mut self) {
        let room = usize::from(self.game.room().number);
        let value = (self.game.room().progress >> 4)
            | (self.game.room().open_doors & 0xf000)
            | self.game.room().quadrants_visited;
        self.game.history_mut().set_room(room, value);
    }

    pub fn dungeon_flag_room_data_quadrants(&mut self) {
        let index = usize::from(
            (self.game.room().is_tall << 2)
                .wrapping_add(self.game.room().is_wide << 1)
                .wrapping_add(self.game.room().quadrant_y)
                .wrapping_add(self.game.room().quadrant_x),
        );
        self.game.room_mut().quadrants_visited |= u16::from(QUADRANT_VISITING_FLAGS[index]);
        self.dung_save_data_for_current_room();
    }

    pub fn dungeon_adjust_quadrant(&mut self) {
        self.game.room_mut().layout_quadrant = self.game.room().layout.to_le_bytes()[0]
            | self.game.room().quadrant_y
            | self.game.room().quadrant_x;
    }

    pub fn dungeon_adjust_for_room_layout(&mut self) {
        self.dungeon_adjust_quadrant();
        let layout = LAYOUT_QUADRANT_FLAGS[usize::from(self.game.room().layout_quadrant)];
        let full_x = if self.game.room().blown_wall_x != 0
            || layout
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
        let full_y = if self.game.room().blown_wall_y != 0
            || layout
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
        self.game.room_mut().is_wide = full_x;
        self.game.room_mut().is_tall = full_y;
        let room = self.game.room_mut();
        if room.is_wide_anyway != 0 {
            room.is_wide = room.is_wide_anyway;
        }
        if room.is_tall_anyway != 0 {
            room.is_tall = room.is_tall_anyway;
        }
    }

    pub fn mirror_bg1_bg2_offs(&mut self) {
        self.game.camera_mut().front_x = self.game.camera().back_x;
        self.game.camera_mut().front_y = self.game.camera().back_y;
    }

    pub fn dungeon_transition_adjust_camera_x(&mut self, argument: u8) {
        let index = usize::from(argument) * 2;
        self.game.camera_mut().targets[2] = UP_DOWN_SCROLL_X[index];
        self.game.camera_mut().targets[3] = UP_DOWN_SCROLL_X[index + 1];
    }

    pub fn dungeon_transition_adjust_camera_y(&mut self, argument: u8) {
        let index = usize::from(argument);
        self.game.camera_mut().targets[0] = UP_DOWN_SCROLL_Y[index];
        self.game.camera_mut().targets[1] = UP_DOWN_SCROLL_Y[index + 1];
    }

    pub fn calculate_transition_landing(&mut self) -> u8 {
        let position = usize::from(
            ((self.game.hero().y.wrapping_add(12) & 0x1f8) << 3)
                | ((self.game.hero().x.wrapping_add(8) & 0x1f8) >> 3)
                | if self.game.hero().layer != 0 {
                    0x1000
                } else {
                    0
                },
        );
        let mut attribute = self.collision_attribute(TileWordIndex::new(position));
        let result = if attribute == 0 || attribute == 9 {
            0
        } else {
            attribute &= 0x8e;
            match attribute {
                0x80 => 1,
                0x82 => 2,
                0x84 | 0x88 => 3,
                0x86 => 4,
                _ => 2,
            }
        };
        self.game.hero_mut().door_edge = result;
        result
    }

    pub fn subtile_transition_calculate_landing(&mut self) {
        let transition = self.game.area().transition.to_le_bytes()[0];
        let mut landing = self.calculate_transition_landing();
        landing = match landing {
            2 => 1,
            4 => 2,
            value => value,
        };
        let index = usize::from(landing.wrapping_add(transition.wrapping_mul(5)));
        let mut value = STAIRCASE_TAB2[index];
        value = if value < 0 {
            value.wrapping_add(8)
        } else {
            value.wrapping_sub(8)
        };
        let place = self.game.hero_mut().place_mut(transition & 2 == 0);
        *place = *place & 0xff00 | u16::from(value as u8);
        self.game.hero_mut().hidden = 0;
    }

    pub fn dungeon_transition_move_link_out_door(&mut self) -> bool {
        let transition = self.game.area().transition.to_le_bytes()[0];
        let index = usize::from(
            self.game
                .hero()
                .door_edge
                .wrapping_add(transition.wrapping_mul(5)),
        );
        let target = STAIRCASE_TAB2[index] as u8;
        let delta = if transition & 1 != 0 { 0xfffe } else { 2 };
        let place = self.game.hero_mut().place_mut(transition & 2 == 0);
        *place = place.wrapping_add(delta);
        *place as u8 & 0xfe == target
    }

    pub fn dungeon_play_blip_and_cache_quadrant_visits(&mut self) {
        at::put_low(1, &mut self.game.scene_mut().floor_sign_timer);
        self.game.sounds_mut().effect_b = 36;
        self.set_and_save_visited_quadrant_flags();
    }

    #[must_use]
    pub fn manip_block_something(&self) -> (u16, u16) {
        let index = usize::from(self.game.room().objects_end >> 1);
        let position = self.game.movables().places[index];
        (
            (self.game.hero().x & 0xfe00) | ((position & 0x007e) << 2),
            (self.game.hero().y & 0xfe00) | ((position & 0x1f80) >> 4),
        )
    }
}
