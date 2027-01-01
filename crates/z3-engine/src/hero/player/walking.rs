//! Standing, walking, running and how the hero comes to a halt.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_perform_dash(&mut self) {
        if self.game.hero().on_platform != 0
            || self.game.hero().near_character | self.game.hero().near_effect != 0
            || self.game.hero().carries & 0x80 != 0
        {
            return;
        }
        self.game.hero_mut().act_buttons = 0;
        self.game.hero_mut().dash_delay = 29;
        self.game.hero_mut().dash_count = 64;
        self.game.hero_mut().action = PlayerState::StartDash as u8;
        self.game.hero_mut().is_running = 1;
        self.game.hero_mut().tool_buttons &= 0x80;
        let hero = self.game.hero_mut();
        hero.carries = 0;
        hero.item_in_hand = 0;
        hero.pushes = 0;
        hero.slides_along = 0;
        let follower = self.game.companion().kind;
        if self
            .game
            .quest()
            .follower_shaken_off_by_dash(follower)
            .is_some()
        {
            self.game.hero_mut().gait = 0;
            self.game.companion_mut().rejoins_in = 64
        }
    }

    pub fn link_state_default(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.link_handle_bunny_transformation() {
            if self.game.hero().action == PlayerState::PermaBunny as u8 {
                self.player_handler_17_bunny();
            }
            return;
        }
        self.game.hero_mut().bump_step = 0;
        if self.game.hero().recoil != 0 {
            self.handle_link_from_1d();
        } else {
            self.player_handler_00_ground_3();
        }
    }

    pub fn player_handler_00_ground_3(&mut self) {
        self.applied_movement_to_camera = false;
        self.game.hero_mut().z = 0xffff;
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().recoil_bounces = 0;
        if !self.link_handle_toss() {
            self.link_handle_a_press();
            if self.game.hero().carries | self.game.hero().grabs_wall == 0
                && self.game.hero().raised_sword_pose == 0
                && self.game.hero().action != PlayerState::StartDash as u8
            {
                self.link_handle_y_item();
                if self.runtime.enhanced_features0() & 4096 != 0
                    && ((self.game.scene().module == 14 && self.game.scene().step != 2)
                        || matches!(self.game.hero().action, 8..=10))
                {
                    return self.stop_and_follow_with_camera();
                }
                if self.game.quest().hero_is_armed(self.game.memory()) {
                    self.link_handle_sword_cooldown();
                    if self.game.hero().action == PlayerState::SpinAttacking as u8 {
                        return self.stop_and_follow_with_camera();
                    }
                }
            }
        }
        self.link_handle_cape_passive_lift_check();
        if self.game.hero().knocked_back_for != 0 {
            self.game.hero_mut().slides_along = 0;
            let hero = self.game.hero_mut();
            hero.item_step = 0;
            hero.item_picture = 0;
            hero.act_buttons = 0;
            hero.lift_state = 0;
            hero.carries = 0;
            hero.grabs_wall = 0;
            self.game.hero_mut().tool_step = 0;
            if self.game.hero().tool_buttons & 0x80 == 0 {
                self.game.hero_mut().keeps_facing &= !1;
            }
            self.link_handle_recoil_and_timer(false);
            return;
        }
        if self.game.hero().raised_sword_pose != 0 {
            self.game.hero_mut().direction = 0;
        } else if self.game.hero().is_transforming == 0
            && self.game.hero().grabs_wall & !2 == 0
            && self.game.hero().carries & 0x7f == 0
            && (self.game.hero().carries & 0x80 == 0 || self.game.hero().lift_state & 1 == 0)
            && self.game.hero().item_in_hand == 0
            && self.game.hero().item_pose == 0
            && (self.game.hero().sword_step >= 9
                || self.game.hero().tool_buttons & 0x20 != 0
                || self.game.hero().tool_buttons & 0x80 == 0)
        {
            if self.game.hero().on_ice != 0 {
                self.game.set_swim_speed_limit(SwimAxis::Vertical, 0x180);
                self.game.set_swim_speed_limit(SwimAxis::Horizontal, 0x180);
                self.link_handle_swim_movements();
                return;
            }
            self.reset_all_acceleration();
            let mut direction = self.game.hero().forced_direction as u8 & 0xf;
            if direction == 0 && self.game.hero().grabs_wall & 2 == 0 {
                direction = self.game.buttons().held & 0xf;
                if direction == 0 {
                    let hero = self.game.hero_mut();
                    hero.step_x = 0;
                    hero.step_y = 0;
                    let hero = self.game.hero_mut();
                    hero.direction = 0;
                    hero.last_direction = 0;
                    hero.pose_step = 0;
                    self.game.hero_mut().pushes &= !0xf;
                    self.game.hero_mut().push_delay = 32;
                    self.game.hero_mut().ledge_delay = 19;
                }
            }
            if direction != 0 {
                self.game.hero_mut().direction = direction;
                if direction != self.game.hero().last_direction {
                    self.game.hero_mut().last_direction = direction;
                    self.game.hero_mut().slides_along = 0;
                    let hero = self.game.hero_mut();
                    hero.fraction_x = 0;
                    hero.fraction_y = 0;
                    self.game.hero_mut().pushes = 0;
                    self.game.hero_mut().push_delay = 32;
                    self.game.hero_mut().ledge_delay = 19;
                }
            }
        }
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        if self.game.hero().raised_sword_pose != 0 {
            self.stop_and_follow_with_camera();
        } else {
            self.follow_with_camera();
        }
    }

    pub(super) fn stop_and_follow_with_camera(&mut self) {
        self.game.hero_mut().step_y = 0;
        self.game.hero_mut().step_x = 0;
        self.follow_with_camera();
    }

    pub(super) fn follow_with_camera(&mut self) {
        self.game.hero_mut().bumps = 0;
        // Moving the picture twice in one turn puts it in the wrong place.
        if self.applied_movement_to_camera && self.runtime.enhanced_features0() & 4096 != 0 {
            return;
        }
        self.handle_indoor_camera_and_doors();
    }

    pub fn handle_link_from_1d(&mut self) {
        let hero = self.game.hero_mut();
        hero.item_in_hand = 0;
        hero.item_pose = 0;
        hero.item_step = 0;
        hero.item_picture = 0;
        hero.act_buttons = 0;
        hero.carries = 0;
        hero.lift_state = 0;
        hero.grabs_wall = 0;
        hero.pushes = 0;
        let hero = self.game.hero_mut();
        hero.tool_mark = 0;
        hero.rod_is_out = 0;
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game.hero_mut().tool_buttons &= !0x40;
        self.link_reset_swimming_state();
        self.game.hero_mut().keeps_facing &= !1;
        self.game.hero_mut().z &= 0xff;
        if self.game.hero().electrocuted != 0 {
            if self.game.hero().wears_cape != 0 {
                self.link_force_unequip_cape_quietly();
            }
            self.link_reset_sword_and_item_usage();
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().swing_delay = 2;
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().direction &= !0xf;
            self.runtime.ancilla_sfx3_near(self.game, 43);
            self.game.hero_mut().action = PlayerState::Electrocution as u8;
            self.link_state_zapped();
        } else {
            self.game.hero_mut().slides_along = 0;
            self.game.hero_mut().action = PlayerState::RecoilWall as u8;
            self.link_state_recoil();
        }
    }

    pub fn link_state_exiting_dash(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.game.buttons().held & 0xf != 0 || self.game.hero().dash_delay >= 16 {
            self.game.hero_mut().dash_delay = 0;
            self.game.hero_mut().gait = 0;
            self.game.hero_mut().action = PlayerState::Ground as u8;
            self.game.hero_mut().is_running = 0;
            self.game.set_swim_acceleration_mode(
                SwimAxis::Vertical,
                self.game.swim_axis(SwimAxis::Vertical).acceleration_mode() & 0xff00,
            );
            if self.game.hero().sword_step < 9 {
                self.game.hero_mut().keeps_facing = 0;
            }
        } else {
            self.game.hero_mut().dash_delay = self.game.hero().dash_delay.wrapping_add(1);
        }
        self.link_handle_moving_animation_full_long_entry();
    }

    pub fn link_state_dashing(&mut self) {
        const FACING: [u8; 4] = [8, 4, 2, 1];
        const SOUND_MASK: [u8; 3] = [7, 15, 15];
        const TURN: [u8; 16] = [0, 1, 2, 0, 4, 4, 4, 0, 8, 8, 8, 0, 0, 0, 0, 0];
        self.cache_camera_properties_if_outdoors();
        if self.link_handle_bunny_transformation() {
            if self.game.hero().action == 23 {
                self.player_handler_17_bunny();
            }
            return;
        }
        if self.game.hero().is_running == 0 {
            let hero = self.game.hero_mut();
            hero.untouchable = 0;
            hero.dash_delay = 0;
            hero.gait = 0;
            hero.keeps_facing = 0;
            self.game.hero_mut().action = 0;
            return;
        }
        if self.game.hero().tool_buttons & 0x80 != 0 && self.game.hero().sword_step >= 9 {
            self.game.hero_mut().sword_step = 9;
        }
        self.game.hero_mut().bump_step = 0;
        if self.game.hero().recoil != 0 {
            let hero = self.game.hero_mut();
            hero.untouchable = 0;
            hero.dash_delay = 0;
            hero.gait = 0;
            hero.keeps_facing = 0;
            hero.is_running = 0;
            hero.pushes = 0;
            if self.game.hero().electrocuted != 0 {
                if self.game.hero().wears_cape != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_reset_sword_and_item_usage();
                self.game.hero_mut().untouchable = 1;
                self.game.hero_mut().action_step = 0;
                self.game.hero_mut().swing_delay = 2;
                self.game.hero_mut().pose_step = 0;
                self.game.hero_mut().direction &= !0xf;
                self.runtime.ancilla_sfx3_near(self.game, 43);
                self.game.hero_mut().action = 7;
                self.link_state_zapped();
            } else {
                self.game.hero_mut().action = 2;
                self.link_state_recoil();
            }
            return;
        }
        let countdown = self.game.hero().dash_delay;
        let mut sound = countdown;
        if sound == 0 {
            sound = self.game.hero().dash_sound_step;
            self.game.hero_mut().dash_sound_step = sound.wrapping_sub(1);
        }
        if SOUND_MASK[usize::from(countdown >> 4)] & sound == 0 {
            self.runtime.ancilla_sfx2_near(self.game, 35);
        }
        let countdown = countdown.wrapping_sub(1);
        self.game.hero_mut().dash_delay = countdown;
        if (countdown as i8) >= 0 {
            self.game.hero_mut().dash_sound_step = 0;
            if self.game.buttons().held_more & 0x80 == 0 {
                let hero = self.game.hero_mut();
                hero.pose_step = 0;
                hero.dash_delay = 0;
                hero.gait = 0;
                hero.is_running = 0;
                self.game.hero_mut().action = 0;
                if self.game.hero().tool_buttons & 0x80 == 0 {
                    self.game.hero_mut().keeps_facing = 0;
                }
                return;
            }
            self.runtime.ancilla_add_dash_dust(self.game, true, 30, 0);
            self.game.hero_mut().step_y = 0;
            self.game.hero_mut().step_x = 0;
            self.game.hero_mut().dash_count = 64;
            self.game.hero_mut().gait = 16;
            let mut d = self.game.buttons().held & 0xf;
            if self.game.hero().tool_buttons & 0x80 != 0
                || self.game.hero().in_doorway != 0
                || d == 0
            {
                d = FACING[usize::from(self.game.hero().facing >> 1)];
            }
            self.game.hero_mut().carried_direction = d;
            self.game.hero_mut().direction = d;
            self.game.hero_mut().last_direction = d;
            self.game.hero_mut().slides_along = 0;
            self.link_handle_moving_animation_full_long_entry();
            let ox = self.game.hero().x;
            let oy = self.game.hero().y;
            self.save_safe_return_coordinates();
            self.link_handle_moving_floor();
            self.link_apply_conveyor();
            if self.game.hero().on_platform != 0 {
                self.link_handle_velocity_and_sand_drag(ox, oy);
            }
            self.game.hero_mut().step_y = (self
                .game
                .hero()
                .y
                .wrapping_sub(u16::from(self.game.hero().safe_y_low))
                as u8)
                .cast_signed();
            self.game.hero_mut().step_x = (self
                .game
                .hero()
                .x
                .wrapping_sub(u16::from(self.game.hero().safe_x_low))
                as u8)
                .cast_signed();
            self.link_handle_cardinal_collision();
            self.handle_indoor_camera_and_doors();
            return;
        }
        self.game.hero_mut().dash_delay = 0;
        let follower = self.game.companion().kind;
        if let Some(left_behind) = self.game.quest().follower_shaken_off_by_dash(follower) {
            self.game.companion_mut().kind = left_behind;
        }
        if self.game.hero().pose_step >= 6 {
            self.game.hero_mut().pose_step = 0;
        }
        let dash = self.game.hero().dash_count.wrapping_sub(1);
        self.game.hero_mut().dash_count = dash.max(32);
        self.runtime.ancilla_add_dash_dust(self.game, false, 30, 0);
        self.game.hero_mut().spin_step = 0;
        if self.game.pack().sword.wrapping_add(1) & 0xfe != 0 {
            self.tile_detect_main_handler(7);
        }
        if self.game.quest().hero_is_armed(self.game.memory()) {
            self.game.hero_mut().tool_buttons |= 0x80;
            self.game.hero_mut().sword_step = 9;
        }
        self.game.hero_mut().knocked_back_for = 0;
        let turning = self.runtime.enhanced_features0() & 4 != 0;
        let stop = if turning {
            if self.game.buttons().held_more & 0x80 == 0 {
                self.game.hero_mut().dash_delay = 0x11;
                true
            } else {
                let d = TURN[usize::from(self.game.buttons().held & 0xf)];
                if d != 0 && d != self.game.hero().last_direction {
                    self.game.hero_mut().direction = d;
                    self.game.hero_mut().last_direction = d;
                    self.game.hero_mut().carried_direction = d;
                    self.link_handle_moving_animation_full_long_entry();
                }
                false
            }
        } else {
            let d = self.game.buttons().held & 0xf;
            d != 0 && d != FACING[usize::from(self.game.hero().facing >> 1)]
        };
        if stop {
            self.game.hero_mut().action = 18;
            self.game.hero_mut().tool_buttons &= !0x80;
            self.game.hero_mut().sword_step = 0;
            self.game.hero_mut().swing_delay = 0;
            self.link_state_exiting_dash();
            return;
        }
        if self.game.hero().gait == 0 && turning {
            self.game.hero_mut().gait = 16;
        }
        let mut d = self.game.hero().forced_direction as u8 & 0xf;
        if d == 0 {
            d = FACING[usize::from(self.game.hero().facing >> 1)];
        }
        self.game.hero_mut().direction = d;
        self.game.hero_mut().last_direction = d;
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.hero_mut().bumps = 0;
        self.handle_indoor_camera_and_doors();
    }

    pub fn sprite_repel_dash(&mut self) {
        self.game.hero_mut().moves_towards = self.game.hero().facing >> 1;
        self.repel_dash()
    }

    pub fn link_handle_moving_animation_full_long_entry(&mut self) {
        const FACING_BITS: [u8; 4] = [8, 4, 2, 1];
        if self.game.hero().action == PlayerState::Swimming as u8 {
            self.link_handle_moving_animation_swimming();
            return;
        }
        let mut direction = self.game.hero().last_direction;
        if direction == 0 {
            return;
        }
        if self.game.hero().on_ice != 0 {
            direction = self.game.hero().carried_direction
        }
        if self.game.hero().keeps_facing == 0 {
            let facing = if self.game.hero().slants == 0 {
                if direction & 0xc != 0 { 0 } else { 4 }
            } else if self.game.hero().in_doorway != 0 {
                self.game.hero().in_doorway.wrapping_mul(2) & !3
            } else {
                if direction & FACING_BITS[usize::from(self.game.hero().facing >> 1)] != 0 {
                    self.link_handle_moving_animation_start_with_dash();
                    return;
                }
                if direction & 0xc != 0 { 0 } else { 4 }
            };
            let facing = if facing != 4 {
                facing + if direction & 4 != 0 { 2 } else { 0 }
            } else {
                facing + if direction & 1 != 0 { 2 } else { 0 }
            };
            self.game.hero_mut().facing = facing
        }
        self.link_handle_moving_animation_start_with_dash()
    }

    pub fn link_handle_moving_animation_start_with_dash(&mut self) {
        const SLOW_DELAYS: [u8; 16] = [4, 4, 4, 4, 1, 1, 1, 1, 2, 2, 2, 2, 8, 8, 8, 8];
        const WALK_DELAYS: [u8; 24] = [
            1, 2, 3, 2, 2, 2, 3, 2, 1, 1, 2, 1, 1, 1, 2, 1, 2, 2, 3, 2, 2, 2, 3, 2,
        ];
        if self.game.hero().is_running != 0 {
            self.link_handle_moving_animation_dash();
            return;
        }
        let mut delay_index = self.game.hero().facing >> 1;
        if self.game.hero().gait == 6 {
            delay_index = delay_index.wrapping_add(4)
        } else if self.game.hero().on_ice != 0 {
            if self.game.buttons().held & 0xf == 0 {
                self.game.hero_mut().pose_step = 0;
                return;
            }
            delay_index = delay_index.wrapping_add(4)
        }

        let state = self.game.hero().action;
        if state == PlayerState::PermaBunny as u8
            || (self.runtime.enhanced_features0() & 4096 != 0
                && state == PlayerState::TempBunny as u8)
        {
            if self.game.hero().pose_step < 4 && self.game.hero().on_platform != 2 {
                let counter = at::count(&mut self.game.hero_mut().pose_delay);
                if counter >= SLOW_DELAYS[delay_index as usize] {
                    self.game.hero_mut().pose_delay = 0;
                    if at::count(&mut self.game.hero_mut().pose_step) == 4 {
                        self.game.hero_mut().pose_step = 0
                    }
                }
            } else {
                self.game.hero_mut().pose_step = 0
            }
            return;
        }

        if matches!(self.game.scene().step, 18 | 19) {
            delay_index = 12
        } else if self.game.scene().step != PlayerState::JumpOffLedgeDiag as u8
            && self.game.hero().carries & 0x80 == 0
        {
            if self.game.hero().pushes & 0x8d != 0 {
                delay_index = 12
            } else if self.game.hero().wades_in == 0 && self.game.hero().sword_step == 0 {
                let mut index = self.game.hero().pose_step;
                if self.game.hero().gait == 6 {
                    index = index.wrapping_add(8)
                }
                if self.game.hero().on_ice != 0 {
                    index = index.wrapping_add(8)
                }
                if self.game.hero().on_platform == 2 {
                    return;
                }
                if at::count(&mut self.game.hero_mut().pose_delay) >= WALK_DELAYS[index as usize] {
                    self.game.hero_mut().pose_delay = 0;
                    if at::count(&mut self.game.hero_mut().pose_step) == 9 {
                        self.game.hero_mut().pose_step = 1
                    }
                }
                return;
            }
        }

        if self.game.hero().pose_step < 6 && self.game.hero().on_platform != 2 {
            if at::count(&mut self.game.hero_mut().pose_delay) >= SLOW_DELAYS[delay_index as usize]
            {
                self.game.hero_mut().pose_delay = 0;
                if at::count(&mut self.game.hero_mut().pose_step) == 6 {
                    self.game.hero_mut().pose_step = 0
                }
            }
        } else {
            self.game.hero_mut().pose_step = 0
        }
    }

    pub fn link_handle_moving_animation_swimming(&mut self) {
        const FACING_BITS: [u8; 4] = [8, 4, 2, 1];
        let direction = self.game.hero().carried_direction;
        if direction == 0 || self.game.hero().keeps_facing != 0 {
            return;
        }
        let mut facing;
        if self.game.hero().slants != 0 {
            if self.game.hero().in_doorway != 0 {
                facing = self.game.hero().in_doorway.wrapping_mul(2) & !3
            } else {
                if direction & FACING_BITS[usize::from(self.game.hero().facing >> 1)] != 0 {
                    return;
                }
                facing = if direction & 0xc != 0 { 0 } else { 4 }
            }
        } else {
            facing = if direction & 0xc != 0 { 0 } else { 4 }
        }
        if facing != 4 {
            facing = facing.wrapping_add(if direction & 4 != 0 { 2 } else { 0 })
        } else {
            facing = facing.wrapping_add(if direction & 1 != 0 { 2 } else { 0 })
        }
        self.game.hero_mut().facing = facing
    }

    pub fn link_handle_moving_animation_dash(&mut self) {
        const DASH_THRESHOLDS: [u8; 7] = [48, 36, 24, 16, 12, 8, 4];
        const DASH_DELAYS: [u8; 56] = [
            3, 3, 5, 3, 3, 3, 5, 3, 2, 2, 4, 2, 2, 2, 4, 2, 2, 2, 3, 2, 2, 2, 3, 2, 1, 1, 2, 1, 1,
            1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const FAST_DELAYS: [u8; 7] = [1, 2, 2, 2, 2, 2, 2];
        let mut tier = 6usize;
        while self.game.hero().dash_delay >= DASH_THRESHOLDS[tier] && tier != 0 {
            tier -= 1
        }
        if self.game.hero().sword_step < 9 && self.game.hero().wades_in == 0 {
            if at::count(&mut self.game.hero_mut().pose_delay) >= DASH_DELAYS[tier * 8] {
                self.game.hero_mut().pose_delay = 0;
                if at::count(&mut self.game.hero_mut().pose_step) == 9 {
                    self.game.hero_mut().pose_step = 1
                }
            }
        } else if at::count(&mut self.game.hero_mut().pose_delay) >= FAST_DELAYS[tier] {
            self.game.hero_mut().pose_delay = 0;
            if at::count(&mut self.game.hero_mut().pose_step) >= 6 {
                self.game.hero_mut().pose_step = 0
            }
        }
    }

    pub(super) fn repel_dash(&mut self) {
        if self.game.hero().is_running != 0 && self.game.hero().dash_count != 64 {
            self.link_reset_swimming_state();
            self.runtime.ancilla_add_dash_tremor(self.game);
            self.runtime.prepare_apply_rumble_to_sprites(self.game);
            if !matches!(self.game.sounds().effect_b & 0x3f, 27 | 50) {
                self.runtime.ancilla_sfx3_near(self.game, 3)
            }
            self.link_apply_tile_rebound()
        }
    }

    pub(super) fn link_cancel_dash(&mut self) {
        if self.game.hero().is_running == 0 {
            return;
        }
        for i in 0..5 {
            if self.game.ancilla(i).kind() == 0x1e {
                self.game.set_ancilla_kind(i, 0)
            }
        }
        self.game.hero_mut().dash_delay = 0;
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().is_running = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.game.set_swim_acceleration_mode(SwimAxis::Vertical, 0)
    }
}
