//! Water and ice.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn player_handler_04_swimming(&mut self) {
        if self.game.hero().recoil != 0 {
            self.game.hero_mut().action = PlayerState::RecoilWall as u8;
            self.game.hero_mut().z &= 0xff;
            self.reset_all_acceleration();
            self.game.hero_mut().swim_stroke = 0;
            self.game.hero_mut().swims_hard = 0;
            self.game.hero_mut().keeps_facing &= !1;
            self.link_state_recoil();
            return;
        }
        let hero = self.game.hero_mut();
        hero.tool_buttons = 0;
        hero.sword_step = 0;
        hero.swing_delay = 0;
        hero.spin_step = 0;
        hero.carries = 0;
        hero.lift_state = 0;
        if self.game.pack().flippers == 0 {
            return;
        }
        if self.game.swim_axis(SwimAxis::Vertical).speed()
            | self.game.swim_axis(SwimAxis::Horizontal).speed()
            == 0
        {
            if self.game.swim_axis(SwimAxis::Vertical).mode_low() != 2
                && self.game.swim_axis(SwimAxis::Horizontal).mode_low() != 2
            {
                self.reset_all_acceleration();
            }
            self.game.hero_mut().pose_step &= 1;
            if at::count(&mut self.game.hero_mut().pose_delay) >= 16 {
                self.game.hero_mut().pose_delay = 0;
                self.game.hero_mut().swim_arm_step = 0;
                self.game.hero_mut().pose_step = (self.game.hero().pose_step & 1) ^ 1;
            }
        } else if at::count(&mut self.game.hero_mut().pose_delay) >= 8 {
            self.game.hero_mut().pose_delay = 0;
            let frame = self.game.hero().pose_step.wrapping_add(1) & 3;
            self.game.hero_mut().pose_step = frame;
            self.game.hero_mut().swim_arm_step = SWIMMING_TAB1[usize::from(frame)];
        }
        if self.game.hero().swims_hard == 0 {
            // A, not X, beside B and Y.
            let stroke =
                (self.game.buttons().pressed_more & 0x80 | self.game.buttons().pressed) & 0xc0;
            if self.game.swim_axis(SwimAxis::Vertical).speed()
                | self.game.swim_axis(SwimAxis::Horizontal).speed()
                == 0
                || stroke == 0
            {
                self.link_handle_swim_movements();
                return;
            }
            self.game.hero_mut().swims_hard = stroke;
            self.runtime.ancilla_sfx2_near(self.game, 37);
            self.game.hero_mut().swim_stroke = 1;
            self.game.hero_mut().swim_delay = 7;
            self.link_handle_swim_accels();
        }
        let countdown = self.game.hero().swim_delay.wrapping_sub(1);
        self.game.hero_mut().swim_delay = countdown;
        if (countdown as i8) < 0 {
            self.game.hero_mut().swim_delay = 7;
            if at::count(&mut self.game.hero_mut().swim_stroke) == 5 {
                self.game.hero_mut().swim_stroke = 0;
                self.game.hero_mut().swims_hard &= !0xc0;
            }
        }
        self.link_handle_swim_movements();
    }
    pub fn link_state_on_ice(&self) {
        panic!("LinkState_OnIce is an unreachable original-code stub")
    }

    pub fn link_set_to_deep_water(&mut self) {
        self.game.hero_mut().in_deep_water = 1;
        self.game.hero_mut().carried_direction = self.game.hero().last_direction;
        self.link_reset_swimming_state();
        self.game.hero_mut().grabs_wall = 0;
        self.game.hero_mut().gait = 0
    }

    pub fn link_flag_max_accels(&mut self) {
        if self.game.hero().on_ice == 0 {
            return;
        }
        for axis in SwimAxis::FORWARD {
            let acceleration = self.game.swim_axis(axis).speed();
            if acceleration != 0 {
                self.game.set_swim_speed_limit(axis, acceleration);
                self.game.set_swim_acceleration_mode(axis, 1)
            }
        }
    }

    pub fn link_set_ice_max_accel(&mut self) {
        if self.game.hero().on_ice != 0 {
            self.game.set_swim_speed_limit(SwimAxis::Vertical, 0x180);
            self.game.set_swim_speed_limit(SwimAxis::Horizontal, 0x180)
        }
    }

    pub fn link_set_momentum(&mut self) {
        let joy = self.game.buttons().held & 0xf;
        let mut mask = 12;
        let mut bit = 8;
        for axis in SwimAxis::FORWARD {
            if joy & mask != 0 {
                let moving = self.game.hero().on_ice;
                self.game.set_swim_hold_timer(
                    axis,
                    u16::from(if moving != 0 {
                        SWIMMING_TAB2[usize::from(moving - 1)]
                    } else {
                        32
                    }),
                );
                if (self.game.hero().carried_direction | self.game.hero().direction) & mask == mask
                {
                    self.game.set_swim_acceleration_mode(axis, 2)
                } else {
                    self.game
                        .set_swim_direction_selector(axis, u16::from(joy & bit == 0));
                    self.game.set_swim_acceleration_mode(axis, 0)
                }
                if self.game.swim_axis(axis).speed_limit() == 0 {
                    self.game.set_swim_speed_limit(axis, 240)
                }
            }
            mask >>= 2;
            bit >>= 2;
        }
    }

    pub fn link_handle_swim_movements(&mut self) {
        let mut direction = self.game.hero().forced_direction.to_le_bytes()[0] & 0xf;
        if direction == 0 {
            direction = self.game.buttons().held & 0xf
        }
        if direction == 0 {
            self.game.hero_mut().step_x = 0;
            self.game.hero_mut().step_y = 0;
            self.link_flag_max_accels();
            if self.game.hero().on_ice != 0 {
                if self.game.hero().is_running != 0 {
                    direction = self.game.hero().carried_direction
                } else {
                    if self.game.swim_axis(SwimAxis::Vertical).speed()
                        | self.game.swim_axis(SwimAxis::Horizontal).speed()
                        == 0
                    {
                        self.game.hero_mut().pushes = 0;
                        self.link_reset_swimming_state()
                    }
                    self.link_handle_swim_movements_finish();
                    return;
                }
            } else {
                if self.game.hero().action != PlayerState::Swimming as u8 {
                    self.game.hero_mut().pose_step = 0
                }
                self.link_handle_swim_movements_finish();
                return;
            }
        }
        if direction != self.game.hero().carried_direction {
            self.game.hero_mut().carried_direction = direction;
            self.game.hero_mut().fraction_x = 0;
            self.game.hero_mut().fraction_y = 0;
            self.game.hero_mut().slides_along = 0;
            self.game.hero_mut().pushes = 0
        }
        self.link_set_ice_max_accel();
        self.link_set_momentum();
        self.link_set_the_max_accel();
        self.link_handle_swim_movements_finish()
    }

    pub(super) fn link_handle_swim_movements_finish(&mut self) {
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.hero_mut().bumps = 0;
        self.handle_indoor_camera_and_doors()
    }

    pub fn link_handle_swim_accels(&mut self) {
        const ACCELERATION_STEPS: [u16; 9] = [128, 160, 192, 224, 256, 288, 320, 352, 384];
        let mut mask = 12;
        for axis in SwimAxis::FORWARD {
            if self.game.buttons().held & mask != 0 {
                let velocity = self.game.swim_axis(axis).speed();
                let maximum = self.game.swim_axis(axis).speed_limit();
                if velocity != 0 && maximum >= 384 {
                    let mut step = ACCELERATION_STEPS[8];
                    for candidate in ACCELERATION_STEPS {
                        step = candidate;
                        if candidate >= velocity {
                            break;
                        }
                    }
                    self.game.set_swim_speed_limit(axis, step)
                } else if maximum != 0 {
                    self.game
                        .set_swim_speed_limit(axis, maximum.wrapping_add(160).min(384))
                } else {
                    self.game.set_swim_speed(axis, 1);
                    self.game.set_swim_speed_limit(axis, 240)
                }
            }
            mask >>= 2;
        }
    }

    pub fn link_set_the_max_accel(&mut self) {
        if self.game.hero().on_ice != 0 || self.game.hero().swims_hard != 0 {
            return;
        }
        let mut mask = 12;
        for axis in SwimAxis::FORWARD {
            if self.game.buttons().held & mask != 0
                && self.game.swim_axis(axis).acceleration_mode() != 2
            {
                let velocity = self.game.swim_axis(axis).speed();
                if self.game.swim_axis(axis).acceleration_latch() != 0
                    || (velocity >= 240 && velocity >= self.game.swim_axis(axis).speed_limit())
                {
                    self.game.set_swim_acceleration_mode(axis, 0);
                    if velocity >= 240 {
                        self.game.set_swim_acceleration_latch(axis, 1);
                        self.game.set_swim_acceleration_mode(axis, 1)
                    } else {
                        self.game.set_swim_speed_limit(axis, 240);
                        self.game.set_swim_acceleration_latch(axis, 0)
                    }
                }
            } else {
                self.game.set_swim_speed_limit(axis, 240);
                self.game.set_swim_acceleration_latch(axis, 0)
            }
            mask >>= 2;
        }
    }

    pub(super) fn enter_deep_water(&mut self) {
        self.game.hero_mut().in_deep_water = 1;
        self.game.hero_mut().carried_direction = self.game.hero().last_direction;
        self.game.hero_mut().carries = 0;
        self.game.hero_mut().lift_state = 0;
        self.game.hero_mut().grabs_wall = 0;
        self.game.hero_mut().gait = 0;
        self.link_reset_swimming_state()
    }

    pub(super) fn reset_all_acceleration(&mut self) {
        self.game.reset_swim_acceleration();
    }

    pub fn link_reset_swimming_state(&mut self) {
        self.game.hero_mut().swim_delay = 0;
        self.game.hero_mut().swims_hard = 0;
        self.game.hero_mut().swim_stroke = 0;
        self.game.reset_swim_acceleration();
    }
}
