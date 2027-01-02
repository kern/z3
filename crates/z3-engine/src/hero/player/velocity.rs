//! From what is pressed to how far the hero moves.

use super::*;

/// Places have parts of a dot, and speeds are in sixteenths of one.
const DOT: i32 = 256;
const SPEED: i32 = DOT / 16;
/// The largest step that fits into a speed is so much less than the one into a place.
const SPEED_BITS: u32 = SPEED.trailing_zeros();

/// A place and its part of a dot, moved by parts of a dot.
fn moved(place: u16, fraction: u8, by: i32) -> (u16, u8) {
    let [fraction, low, high, _] =
        (i32::from(place) * DOT + i32::from(fraction) + by).to_le_bytes();
    (u16::from_le_bytes([low, high]), fraction)
}

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn create_velocity_from_moving_background(&mut self) {
        if self.game.room().collision != floors::BOTH {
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
        self.player_change_z(if self.game.hero().action == doing::SLIDES {
            1
        } else {
            2
        })
    }

    pub fn player_change_z(&mut self, amount: u8) {
        let velocity = self.game.hero().speed_z.cast_unsigned();
        if (velocity as i8) < 0 {
            if self.game.hero().z_low() == 0 {
                return;
            }
            if (self.game.hero().z_low() as i8) < 0 {
                self.game.hero_mut().z = Hero::ON_GROUND;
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
            let direction = way::by_speed_down(y as i8);
            self.game.hero_mut().direction |= direction;
            self.game.hero_mut().last_direction = self.game.hero().direction;
            self.player_handle_incapacitated_inner2()
        }
        let x = self.game.hero().speed_x.cast_unsigned();
        if x != 0 {
            let direction = way::by_speed_across(x as i8);
            self.game.hero_mut().direction |= direction;
            self.game.hero_mut().last_direction = self.game.hero().direction
        }
        self.player_handle_incapacitated_inner2()
    }

    pub fn player_handle_incapacitated_inner2(&mut self) {
        let diagonal = self.game.hero().slides_along;
        if diagonal & way::DOWN_OR_UP != 0
            && diagonal & way::ACROSS != 0
            && self.game.hero().action == doing::RECOILS
        {
            self.game.hero_mut().speed_x = 0u8
                .wrapping_sub(self.game.hero().speed_x.cast_unsigned())
                .cast_signed();
            self.game.hero_mut().speed_y = 0u8
                .wrapping_sub(self.game.hero().speed_y.cast_unsigned())
                .cast_signed()
        }
        if self.game.hero().in_doorway == 1 {
            self.game.hero_mut().last_direction &= way::DOWN_OR_UP;
            self.game.hero_mut().direction &= way::DOWN_OR_UP;
            self.game.hero_mut().speed_x = 0
        } else if self.game.hero().in_doorway == 2 {
            self.game.hero_mut().last_direction &= way::ACROSS;
            self.game.hero_mut().direction &= way::ACROSS;
            self.game.hero_mut().speed_y = 0
        }
    }

    pub(super) fn save_safe_return_coordinates(&mut self) {
        let y = self.game.hero().y;
        let x = self.game.hero().x;
        self.game.hero_mut().safe_y_low = y as u8;
        self.game.hero_mut().safe_y_high = y.to_le_bytes()[1];
        self.game.hero_mut().safe_x_low = x as u8;
        self.game.hero_mut().safe_x_high = x.to_le_bytes()[1]
    }

    pub fn link_handle_velocity(&mut self) {
        /// A fall into a room gets faster up to a speed, and then goes on a bit slower.
        const FALL_GROWS: u8 = 8;
        const FALL_IS_FAST: u8 = 48;
        const FALL_SLOWS_TO: u8 = 32;
        /// Turns that the first steps after stairs take.
        const STEPS_OFF: u8 = 16;
        const SPEED_MOD: [u8; 27] = [
            24, 16, 10, 24, 16, 8, 8, 4, 12, 16, 9, 25, 20, 13, 16, 8, 64, 42, 16, 8, 4, 2, 48, 24,
            32, 21, 0,
        ];

        if (self.game.scene().step == 2 && self.game.scene().module == scene::MENU)
            || self.game.hero().cannot_move != 0
        {
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.save_safe_return_coordinates();
            self.link_handle_velocity_and_sand_drag(x, y);
            return;
        }
        if self.game.hero().action == doing::SWIMS {
            self.handle_swim_stroke_and_subpixels();
            return;
        }

        let mut speed_index;
        if self.game.hero().on_ice != 0 {
            if self.game.hero().is_running == 0 {
                self.handle_swim_stroke_and_subpixels();
                return;
            }
            speed_index = gait::RUNS_ON_ICE;
        } else {
            if self.game.hero().is_running != 0 {
                self.game.hero_mut().gait_change = 0;
                debug_assert!(self.game.hero().dash_count >= RUN_IS_FAST);
            }
            if points::at_all_corners(self.game.ground().nearby | self.game.ground().nearby_right) {
                return;
            }
            speed_index = self.game.hero().gait;
            if self.game.hero().wades_in != 0 {
                speed_index = match speed_index {
                    gait::RUNS => gait::RUNS_IN_WATER,
                    gait::SLOWED => gait::SLOWED_TWICE,
                    _ => gait::SLOWED,
                }
            }
        }

        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().screen_step_y = 0;
        self.game.hero_mut().screen_step_x = 0;
        if self.game.hero().direction & way::DOWN_OR_UP != 0
            && self.game.hero().direction & way::ACROSS != 0
        {
            speed_index = speed_index.wrapping_add(1)
        }

        if self.game.hero().pit_state != 0 {
            if self.game.hero().pit_state == GONE {
                let modifier = self.game.hero().gait_change;
                self.game.hero_mut().gait_change = if modifier < FALL_IS_FAST {
                    modifier.wrapping_add(FALL_GROWS)
                } else {
                    FALL_SLOWS_TO
                }
            }
        } else if self.game.hero().gait_change != 0 {
            speed_index = if matches!(
                self.game.scene().step,
                busy::TAKES_STEPS_NORTH | busy::TAKES_STEPS_SOUTH
            ) {
                gait::ON_LONG_STAIRS
            } else {
                gait::ON_STAIRS
            };
            let modifier = self.game.hero().gait_change;
            if modifier != 1 {
                if modifier < STEPS_OFF {
                    self.game.hero_mut().gait_change = modifier.wrapping_add(1);
                    speed_index = gait::HALTS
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
        if direction & way::ACROSS != 0 {
            self.game.hero_mut().speed_x = (if direction & way::LEFT != 0 {
                0u8.wrapping_sub(velocity)
            } else {
                velocity
            })
            .cast_signed()
        }
        if direction & way::DOWN_OR_UP != 0 {
            self.game.hero_mut().speed_y = (if direction & way::UP != 0 {
                0u8.wrapping_sub(velocity)
            } else {
                velocity
            })
            .cast_signed()
        }
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().z = Hero::ON_GROUND;
        self.game.hero_mut().fraction_z = 0;
        self.link_move_position()
    }

    pub fn link_move_position(&mut self) {
        let old_x = self.game.hero().x;
        let old_y = self.game.hero().y;
        self.save_safe_return_coordinates();
        if self.game.hero().action != doing::CASTS_QUAKE && self.game.hero().on_platform == 2 {
            self.link_handle_velocity_and_sand_drag(old_x, old_y);
            return;
        }

        let hero = self.game.hero_mut();
        let by = |speed: i8| i32::from(speed) * SPEED;
        (hero.x, hero.fraction_x) = moved(hero.x, hero.fraction_x, by(hero.speed_x));
        (hero.y, hero.fraction_y) = moved(hero.y, hero.fraction_y, by(hero.speed_y));
        if hero.recoil != 0 {
            (hero.z, hero.fraction_z) = moved(hero.z, hero.fraction_z, by(hero.speed_z));
        }
        self.link_handle_moving_floor();
        self.link_apply_conveyor();
        self.link_handle_velocity_and_sand_drag(old_x, old_y)
    }

    pub fn handle_swim_stroke_and_subpixels(&mut self) {
        /// How the speed changes, in threes that end with a gap: in water, and on both kinds of
        /// ice, for one who keeps going, who stops, and who turns.
        const KINDS: u16 = 4;
        const SWIMMING_ACCELERATION: [i8; 12] = [8, -12, -8, -16, 4, -6, -12, -6, 10, -16, -12, -6];
        const DIRECTION_MASK: [u8; 2] = [!way::DOWN_OR_UP, !way::ACROSS];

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
                    table_index.wrapping_add(u16::from(self.game.hero().on_ice).wrapping_mul(KINDS))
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
                    self.game.set_swim_speed_limit(axis, SWIM_CALM);
                    self.game.set_swim_speed(axis, 2)
                } else {
                    self.game.set_swim_acceleration_mode(axis, 0);
                    self.game.set_swim_speed_limit(axis, 0);
                    self.game.set_swim_speed(axis, 0)
                }
            } else {
                let direction_index =
                    self.game.swim_axis(axis).direction_selector() as usize + axis.index() * 2;
                self.game.hero_mut().direction |= towards::WAYS[direction_index];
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

        // As a speed in whole sixteenths. Below zero only the whole dots lose their sign.
        let shown = |velocity: u16| {
            let [low, high] = velocity.to_le_bytes();
            let dots = (high as i8).unsigned_abs();
            (dots << SPEED_BITS | low >> SPEED_BITS).cast_signed()
        };
        let by = |velocity: u16| i32::from(velocity.cast_signed());
        let hero = self.game.hero_mut();
        (hero.x, hero.fraction_x) = moved(old_x, hero.fraction_x, by(x_velocity));
        hero.speed_x = shown(x_velocity);
        (hero.y, hero.fraction_y) = moved(old_y, hero.fraction_y, by(y_velocity));
        hero.speed_y = shown(y_velocity);

        if self.game.room().collision == floors::WATER_MOVES {
            self.link_apply_moving_floor_velocity()
        }
        self.game.hero_mut().screen_step_x = 0;
        self.game.hero_mut().screen_step_y = 0;
        self.link_handle_velocity_and_sand_drag(old_x, old_y)
    }

    pub fn link_handle_moving_floor(&mut self) {
        if self.game.room().collision == floors::ONE
            || !matches!(self.game.hero().z_low(), 0 | ON_GROUND)
            || self.game.hero().move_checks & ON_BOTH != ON_BOTH
            || self.game.hero().action == doing::PULLED_BY_HOOKSHOT
        {
            return;
        }
        let floor_y = self.game.room().floor_speed_y;
        if floor_y != 0 {
            self.game.hero_mut().direction =
                self.game.hero().direction | way::by_speed_down(floor_y as i8)
        }
        let floor_x = self.game.room().floor_speed_x;
        if floor_x != 0 {
            self.game.hero_mut().direction =
                self.game.hero().direction | way::by_speed_across(floor_x as i8)
        }
        self.link_apply_moving_floor_velocity()
    }

    pub fn link_apply_conveyor(&mut self) {
        const BELT_Y: [i8; towards::COUNT] = [-8, 8, 0, 0];
        const BELT_X: [i8; towards::COUNT] = [0, 0, -8, 8];

        let conveyor = self.game.hero().on_conveyor_belt;
        if conveyor == 0
            || !matches!(self.game.hero().z_low(), 0 | ON_GROUND)
            || self.game.hero().grabs_wall & 1 != 0
            || self.game.hero().action == doing::PULLED_BY_HOOKSHOT
            || self.game.hero().recoil != 0
        {
            return;
        }
        let index = usize::from(conveyor - 1);
        if self.game.hero().is_running != 0
            && self.game.hero().dash_count == RUN_IS_FAST
            && self.game.hero().direction & towards::WAYS[index] != 0
        {
            return;
        }
        self.game.hero_mut().slants = 0;
        self.game.hero_mut().direction |= towards::WAYS[index];
        let [down, across] = self.game.room().floor_fraction;
        let hero = self.game.hero_mut();
        let by = |speed: i8| i32::from(speed) * SPEED;
        let (y, down) = moved(hero.y, down, by(BELT_Y[index]));
        let (x, across) = moved(hero.x, across, by(BELT_X[index]));
        (hero.x, hero.y) = (x, y);
        self.game.room_mut().floor_fraction = [down, across];
    }
}
