//! From what is pressed to how far the hero moves.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn create_velocity_from_moving_background(&mut self) {
        if self.game.room().collision != 1 {
            let x = self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.hero().ride_start_x);
            let y = self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.hero().ride_start_y);
            self.game.hero_mut().y = self.game.hero().y.wrapping_add(
                self.game
                    .camera()
                    .back_y
                    .wrapping_sub(self.game.camera().front_y),
            );
            self.game.hero_mut().x = self.game.hero().x.wrapping_add(
                self.game
                    .camera()
                    .back_x
                    .wrapping_sub(self.game.camera().front_x),
            );
            if self.game.hero().direction != 0 {
                self.game.hero_mut().step_x = (self
                    .game
                    .hero()
                    .step_x
                    .cast_unsigned()
                    .wrapping_add(x as u8))
                .cast_signed();
                self.game.hero_mut().step_y = (self
                    .game
                    .hero()
                    .step_y
                    .cast_unsigned()
                    .wrapping_add(y as u8))
                .cast_signed()
            }
        }
        self.game.hero_mut().layer = 0
    }

    pub fn link_handle_change_in_z_velocity(&mut self) {
        self.player_change_z(
            if self.game.hero().action == PlayerState::OnMovingPlatform as u8 {
                1
            } else {
                2
            },
        )
    }

    pub fn player_change_z(&mut self, amount: u8) {
        let velocity = self.game.hero().speed_z.cast_unsigned();
        if (velocity as i8) < 0 {
            if self.game.hero().z_low() == 0 {
                return;
            }
            if (self.game.hero().z_low() as i8) < 0 {
                self.game.hero_mut().z = 0xffff;
                self.game.hero_mut().speed_z = -1;
                return;
            }
        }
        self.game.hero_mut().speed_z = velocity.wrapping_sub(amount).cast_signed()
    }

    pub fn link_handle_velocity_and_sand_drag(&mut self, old_x: u16, old_y: u16) {
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(self.game.hero().dragged_y);
        self.game.hero_mut().x = self.game.hero().x.wrapping_add(self.game.hero().dragged_x);
        self.game.hero_mut().step_y = (self.game.hero().y.wrapping_sub(old_y) as u8).cast_signed();
        self.game.hero_mut().step_x = (self.game.hero().x.wrapping_sub(old_x) as u8).cast_signed()
    }

    pub fn link_apply_moving_floor_velocity(&mut self) {
        self.game.hero_mut().slants = 0;
        self.game.hero_mut().y = self
            .game
            .hero()
            .y
            .wrapping_add(self.game.room().floor_speed_y);
        self.game.hero_mut().x = self
            .game
            .hero()
            .x
            .wrapping_add(self.game.room().floor_speed_x)
    }

    pub fn link_handle_recoiling(&mut self) {
        self.game.hero_mut().direction = 0;
        let y = self.game.hero().speed_y.cast_unsigned();
        if y != 0 {
            let direction = if (y as i8) < 0 { 8 } else { 4 };
            self.game.hero_mut().direction |= direction;
            self.game.hero_mut().last_direction = self.game.hero().direction;
            self.player_handle_incapacitated_inner2()
        }
        let x = self.game.hero().speed_x.cast_unsigned();
        if x != 0 {
            let direction = if (x as i8) < 0 { 2 } else { 1 };
            self.game.hero_mut().direction |= direction;
            self.game.hero_mut().last_direction = self.game.hero().direction
        }
        self.player_handle_incapacitated_inner2()
    }

    pub fn player_handle_incapacitated_inner2(&mut self) {
        let diagonal = self.game.hero().slides_along;
        if diagonal & 0xc != 0
            && diagonal & 3 != 0
            && self.game.hero().action == PlayerState::RecoilWall as u8
        {
            self.game.hero_mut().speed_x = 0u8
                .wrapping_sub(self.game.hero().speed_x.cast_unsigned())
                .cast_signed();
            self.game.hero_mut().speed_y = 0u8
                .wrapping_sub(self.game.hero().speed_y.cast_unsigned())
                .cast_signed()
        }
        if self.game.hero().in_doorway == 1 {
            self.game.hero_mut().last_direction &= 0xc;
            self.game.hero_mut().direction &= 0xc;
            self.game.hero_mut().speed_x = 0
        } else if self.game.hero().in_doorway == 2 {
            self.game.hero_mut().last_direction &= 3;
            self.game.hero_mut().direction &= 3;
            self.game.hero_mut().speed_y = 0
        }
    }

    pub(super) fn save_safe_return_coordinates(&mut self) {
        let y = self.game.hero().y;
        let x = self.game.hero().x;
        self.game.hero_mut().safe_y_low = y as u8;
        self.game.hero_mut().safe_y_high = (y >> 8) as u8;
        self.game.hero_mut().safe_x_low = x as u8;
        self.game.hero_mut().safe_x_high = (x >> 8) as u8
    }

    pub fn link_handle_velocity(&mut self) {
        const SPEED_MOD: [u8; 27] = [
            24, 16, 10, 24, 16, 8, 8, 4, 12, 16, 9, 25, 20, 13, 16, 8, 64, 42, 16, 8, 4, 2, 48, 24,
            32, 21, 0,
        ];

        if (self.game.scene().step == 2 && self.game.scene().module == 14)
            || self.game.hero().cannot_move != 0
        {
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.save_safe_return_coordinates();
            self.link_handle_velocity_and_sand_drag(x, y);
            return;
        }
        if self.game.hero().action == PlayerState::Swimming as u8 {
            self.handle_swim_stroke_and_subpixels();
            return;
        }

        let mut speed_index;
        if self.game.hero().on_ice != 0 {
            if self.game.hero().is_running == 0 {
                self.handle_swim_stroke_and_subpixels();
                return;
            }
            speed_index = 24;
        } else {
            if self.game.hero().is_running != 0 {
                self.game.hero_mut().gait_change = 0;
                debug_assert!(self.game.hero().dash_count >= 32);
            }
            if self.game.ground().nearby | self.game.ground().nearby_right == 0xf {
                return;
            }
            speed_index = self.game.hero().gait;
            if self.game.hero().wades_in != 0 {
                speed_index = match speed_index {
                    16 => 22,
                    12 => 14,
                    _ => 12,
                }
            }
        }

        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().screen_step_y = 0;
        self.game.hero_mut().screen_step_x = 0;
        if self.game.hero().direction & 0xc != 0 && self.game.hero().direction & 3 != 0 {
            speed_index = speed_index.wrapping_add(1)
        }

        if self.game.hero().pit_state != 0 {
            if self.game.hero().pit_state == 3 {
                let modifier = self.game.hero().gait_change;
                self.game.hero_mut().gait_change = if modifier < 48 {
                    modifier.wrapping_add(8)
                } else {
                    32
                }
            }
        } else if self.game.hero().gait_change != 0 {
            speed_index = if matches!(self.game.scene().step, 8 | 16) {
                10
            } else {
                2
            };
            let modifier = self.game.hero().gait_change;
            if modifier != 1 {
                if modifier < 16 {
                    self.game.hero_mut().gait_change = modifier.wrapping_add(1);
                    speed_index = 26
                } else {
                    self.game.hero_mut().gait_change = 0;
                    self.game.hero_mut().gait = 0
                }
            }
        }

        let velocity = self
            .game
            .hero()
            .gait_change
            .wrapping_add(SPEED_MOD[speed_index as usize]);
        let direction = self.game.hero().direction;
        if direction & 3 != 0 {
            self.game.hero_mut().speed_x = (if direction & 2 != 0 {
                0u8.wrapping_sub(velocity)
            } else {
                velocity
            })
            .cast_signed()
        }
        if direction & 0xc != 0 {
            self.game.hero_mut().speed_y = (if direction & 8 != 0 {
                0u8.wrapping_sub(velocity)
            } else {
                velocity
            })
            .cast_signed()
        }
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().z = 0xffff;
        self.game.hero_mut().fraction_z = 0;
        self.link_move_position()
    }

    pub fn link_move_position(&mut self) {
        let old_x = self.game.hero().x;
        let old_y = self.game.hero().y;
        self.save_safe_return_coordinates();
        if self.game.hero().action != PlayerState::Quake as u8 && self.game.hero().on_platform == 2
        {
            self.link_handle_velocity_and_sand_drag(old_x, old_y);
            return;
        }

        let x_fixed = i32::from(self.game.hero().x) * 256
            + i32::from(self.game.hero().fraction_x)
            + i32::from(self.game.hero().speed_x) * 16;
        self.game.hero_mut().fraction_x = x_fixed as u8;
        self.game.hero_mut().x = ((x_fixed as u32) >> 8) as u16;
        let y_fixed = i32::from(self.game.hero().y) * 256
            + i32::from(self.game.hero().fraction_y)
            + i32::from(self.game.hero().speed_y) * 16;
        self.game.hero_mut().fraction_y = y_fixed as u8;
        self.game.hero_mut().y = ((y_fixed as u32) >> 8) as u16;
        if self.game.hero().recoil != 0 {
            let z_fixed = i32::from(self.game.hero().z) * 256
                + i32::from(self.game.hero().fraction_z)
                + i32::from(self.game.hero().speed_z) * 16;
            self.game.hero_mut().fraction_z = z_fixed as u8;
            self.game.hero_mut().z = ((z_fixed as u32) >> 8) as u16
        }
        self.link_handle_moving_floor();
        self.link_apply_conveyor();
        self.link_handle_velocity_and_sand_drag(old_x, old_y)
    }

    pub fn handle_swim_stroke_and_subpixels(&mut self) {
        const SWIMMING_ACCELERATION: [i8; 12] = [8, -12, -8, -16, 4, -6, -12, -6, 10, -16, -12, -6];
        const DIRECTION_MASK: [u8; 2] = [!0xc, !3];
        const DIRECTION_BIT: [u8; 4] = [8, 4, 2, 1];

        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        let mut velocity = [0u16; 2];
        for axis in SwimAxis::REVERSE {
            let countdown = self.game.swim_axis(axis).hold_timer().wrapping_sub(1);
            self.game.set_swim_hold_timer(axis, countdown);
            if (countdown as i16) < 0 {
                self.game.set_swim_hold_timer(axis, 0);
                self.game.set_swim_acceleration_mode(axis, 1)
            }
            let mut table_index = self.game.swim_axis(axis).acceleration_mode();
            if self.game.hero().on_ice != 0 {
                table_index =
                    table_index.wrapping_add(u16::from(self.game.hero().on_ice).wrapping_mul(4))
            }
            let mut sum = self
                .game
                .swim_axis(axis)
                .speed()
                .wrapping_add(SWIMMING_ACCELERATION[table_index as usize] as i16 as u16);
            if (sum as i16) <= 0 {
                let direction = self.game.hero().direction & DIRECTION_MASK[axis.index()];
                self.game.hero_mut().direction = direction;
                self.game.hero_mut().last_direction = direction;
                if self.game.swim_axis(axis).acceleration_mode() == 2 {
                    self.game.set_swim_acceleration_mode(axis, 0);
                    self.game.set_swim_speed_limit(axis, 240);
                    self.game.set_swim_speed(axis, 2)
                } else {
                    self.game.set_swim_acceleration_mode(axis, 0);
                    self.game.set_swim_speed_limit(axis, 0);
                    self.game.set_swim_speed(axis, 0)
                }
            } else {
                let direction_index =
                    self.game.swim_axis(axis).direction_selector() as usize + axis.index() * 2;
                self.game.hero_mut().direction |= DIRECTION_BIT[direction_index];
                if sum >= self.game.swim_axis(axis).speed_limit() {
                    sum = self.game.swim_axis(axis).speed_limit()
                }
                self.game.set_swim_speed(axis, sum)
            }
            velocity[axis.index()] = self.game.swim_axis(axis).speed();
            if self.game.hero().slants | self.game.hero().slides_along != 0 {
                velocity[axis.index()] =
                    velocity[axis.index()].wrapping_sub(velocity[axis.index()] >> 2)
            }
            if self.game.swim_axis(axis).direction_selector() == 0 {
                velocity[axis.index()] = 0u16.wrapping_sub(velocity[axis.index()])
            }
        }
        self.player_something_with_velocity_tired_or_swim(velocity[1], velocity[0])
    }

    pub fn player_something_with_velocity_tired_or_swim(
        &mut self,
        x_velocity: u16,
        y_velocity: u16,
    ) {
        let old_x = self.game.hero().x;
        let old_y = self.game.hero().y;
        self.save_safe_return_coordinates();

        let x_fixed = i32::from(old_x) * 256
            + i32::from(self.game.hero().fraction_x)
            + i32::from(x_velocity as i16);
        self.game.hero_mut().fraction_x = x_fixed as u8;
        self.game.hero_mut().x = ((x_fixed as u32) >> 8) as u16;
        let x_high = (x_velocity >> 8) as u8;
        self.game.hero_mut().speed_x = ((if (x_high as i8) < 0 {
            0u8.wrapping_sub(x_high)
        } else {
            x_high
        })
        .wrapping_shl(4)
            | (x_velocity as u8 >> 4))
            .cast_signed();

        let y_fixed = i32::from(old_y) * 256
            + i32::from(self.game.hero().fraction_y)
            + i32::from(y_velocity as i16);
        self.game.hero_mut().fraction_y = y_fixed as u8;
        self.game.hero_mut().y = ((y_fixed as u32) >> 8) as u16;
        let y_high = (y_velocity >> 8) as u8;
        self.game.hero_mut().speed_y = ((if (y_high as i8) < 0 {
            0u8.wrapping_sub(y_high)
        } else {
            y_high
        })
        .wrapping_shl(4)
            | (y_velocity as u8 >> 4))
            .cast_signed();

        if self.game.room().collision == 4 {
            self.link_apply_moving_floor_velocity()
        }
        self.game.hero_mut().screen_step_x = 0;
        self.game.hero_mut().screen_step_y = 0;
        self.link_handle_velocity_and_sand_drag(old_x, old_y)
    }

    pub fn link_handle_moving_floor(&mut self) {
        if self.game.room().collision == 0
            || !matches!(self.game.hero().z_low(), 0 | 0xff)
            || self.game.hero().move_checks & 3 != 3
            || self.game.hero().action == PlayerState::Hookshot as u8
        {
            return;
        }
        let floor_y = self.game.room().floor_speed_y;
        if floor_y != 0 {
            self.game.hero_mut().direction =
                self.game.hero().direction | if (floor_y as u8 as i8) < 0 { 8 } else { 4 }
        }
        let floor_x = self.game.room().floor_speed_x;
        if floor_x != 0 {
            self.game.hero_mut().direction =
                self.game.hero().direction | if (floor_x as u8 as i8) < 0 { 2 } else { 1 }
        }
        self.link_apply_moving_floor_velocity()
    }

    pub fn link_apply_conveyor(&mut self) {
        const DIRECTION_FLAG: [u8; 4] = [8, 4, 2, 1];
        const BELT_Y: [i8; 4] = [-8, 8, 0, 0];
        const BELT_X: [i8; 4] = [0, 0, -8, 8];

        let conveyor = self.game.hero().on_conveyor_belt;
        if conveyor == 0
            || !matches!(self.game.hero().z_low(), 0 | 0xff)
            || self.game.hero().grabs_wall & 1 != 0
            || self.game.hero().action == PlayerState::Hookshot as u8
            || self.game.hero().recoil != 0
        {
            return;
        }
        let index = usize::from(conveyor - 1);
        if self.game.hero().is_running != 0
            && self.game.hero().dash_count == 32
            && self.game.hero().direction & DIRECTION_FLAG[index] != 0
        {
            return;
        }
        self.game.hero_mut().slants = 0;
        self.game.hero_mut().direction |= DIRECTION_FLAG[index];
        let y_fixed = i32::from(self.game.hero().y) * 256
            + i32::from(self.game.room().floor_fraction[0])
            + i32::from(BELT_Y[index]) * 16;
        self.game.room_mut().floor_fraction[0] = y_fixed as u8;
        self.game.hero_mut().y = ((y_fixed as u32) >> 8) as u16;
        let x_fixed = i32::from(self.game.hero().x) * 256
            + i32::from(self.game.room().floor_fraction[0x1])
            + i32::from(BELT_X[index]) * 16;
        self.game.room_mut().floor_fraction[0x1] = x_fixed as u8;
        self.game.hero_mut().x = ((x_fixed as u32) >> 8) as u16
    }
}
