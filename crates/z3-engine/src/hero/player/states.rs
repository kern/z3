//! Sleeping, praying, receiving, being a bunny or hidden by the cape.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_state_crossing_worlds(&mut self) {
        self.link_reset_properties_b();
        self.runtime.tile_check_for_mirror_bonk(self.game);
        let changed_world = (self.game.area().number as u8 & 0x40) != self.game.area().last_world;
        let diagonal = self.game.work().slopes | self.game.work().walls;
        if changed_world && diagonal & 0xc != 0 && bit_sum4(diagonal as u8) >= 2 {
            self.link_crossing_worlds_restart_mirror();
            return;
        }
        if bit_sum4(self.game.ground().deep_water.to_le_bytes()[0]) >= 2 {
            if self.game.pack().flippers != 0 {
                self.game.hero_mut().in_deep_water = 1;
                self.game.hero_mut().carried_direction = self.game.hero().last_direction;
                self.link_reset_swimming_state();
                self.game.hero_mut().action = PlayerState::Swimming as u8;
                self.link_force_unequip_cape_quietly();
                self.game.hero_mut().gait = 0;
                return;
            }
            if changed_world {
                self.link_crossing_worlds_restart_mirror();
                return;
            }
            self.check_ability_to_swim()
        }
        if self.game.hero().in_deep_water != 0 {
            self.game.hero_mut().in_deep_water = 0;
            self.game.hero_mut().last_direction = self.game.hero().carried_direction
        }
        let hero = self.game.hero_mut();
        hero.speed_y = 0;
        let hero = self.game.hero_mut();
        hero.dash_delay = 0;
        hero.is_running = 0;
        hero.gait = 0;
        hero.tool_buttons = 0;
        hero.sword_step = 0;
        hero.keeps_facing = 0;
        self.game.set_swim_acceleration_mode(
            SwimAxis::Vertical,
            self.game.swim_axis(SwimAxis::Vertical).acceleration_mode() & 0xff00,
        );
        if changed_world {
            self.game.room_mut().remembered_tiles_end = 0
        }
        self.game.hero_mut().action =
            if self.game.hero_keeps_shape() || self.game.area().number & 0x40 == 0 {
                PlayerState::Ground as u8
            } else {
                PlayerState::PermaBunny as u8
            }
    }

    pub(super) fn link_crossing_worlds_restart_mirror(&mut self) {
        self.game.scene_mut().step = 44;
        self.game.hero_mut().pulls_character = 0;
        self.game.hero_mut().caught_by_whirlpool = 1;
        self.game.scene_mut().substep = 0;
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().action = PlayerState::Mirror as u8
    }

    pub fn handle_followers_after_mirroring(&mut self) {
        self.tile_detect_main_handler(0);
        self.game.hero_mut().pose_step = 0;
        let follower = self.game.companion().kind;
        let quest = self.game.quest();
        if quest.bomb_follower(follower) {
            self.game.companion_mut().bomb_seconds = 0xfe;
            self.game.companion_mut().bomb_frames = 0
        }
        match quest.follower_after_mirror(follower) {
            MirroredFollower::Same => {}
            MirroredFollower::Leaves => self.game.companion_mut().kind = 0,
            MirroredFollower::LeavesIfSetDown => {
                if self.game.companion().was_left != 0 {
                    self.game.companion_mut().was_left = 0;
                    self.game.companion_mut().kind = 0
                }
            }
            MirroredFollower::Becomes(other) => {
                self.game.companion_mut().kind = other;
                self.runtime.load_follower_graphics(self.game);
                self.runtime
                    .ancilla_add_vanishing_character(self.game, 0x40, 4)
            }
        }
        if !self.game.hero_keeps_shape() {
            self.runtime.ancilla_add_bunny_poof(self.game, 0x23, 4);
            self.link_force_unequip_cape_quietly();
            self.game.hero_mut().transforms_for = 0
        } else if self.game.hero().wears_cape != 0 {
            self.link_force_unequip_cape();
            self.game.hero_mut().transforms_for = 0
        }
    }

    pub fn link_state_temporary_bunny(&mut self) {
        let timer = self.game.hero().bunny_for;
        if timer == 0 {
            self.runtime.ancilla_add_cape_poof(self.game, 0x23, 4);
            self.runtime.ancilla_sfx2_near(self.game, 0x15);
            self.game.hero_mut().transforms_for = 32;
            self.game.hero_mut().action = PlayerState::Ground as u8;
            self.link_reset_properties_c();
            self.game.hero_mut().wants_poof = 0;
            self.game.hero_mut().is_bunny = 0;
            self.game.hero_mut().looks_like_bunny = 0;
            self.runtime.load_actual_gear_palettes(self.game);
            self.game.hero_mut().wants_poof = 0;
            self.link_state_default();
        } else {
            self.game.hero_mut().bunny_for = timer.wrapping_sub(1);
            self.player_handler_17_bunny();
        }
    }

    pub fn player_handler_17_bunny(&mut self) {
        self.cache_camera_properties_if_outdoors();
        self.game.hero_mut().bump_step = 0;
        if self.game.hero().in_deep_water == 0 {
            if self.game.hero().recoil == 0 {
                self.link_temp_bunny_func2();
                return;
            }
            if self.game.hero_keeps_shape() {
                self.game.hero_mut().looks_like_bunny = 0;
            }
        }
        self.link_state_bunny_recache();
    }

    pub fn link_temp_bunny_func2(&mut self) {
        if self.game.hero().knocked_back_for != 0 {
            self.link_handle_recoil_and_timer(false);
            return;
        }
        self.game.hero_mut().z = 0xffff;
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().recoil_bounces = 0;
        if self.game.hero().on_ice != 0 {
            self.game.set_swim_speed_limit(SwimAxis::Vertical, 0x180);
            self.game.set_swim_speed_limit(SwimAxis::Horizontal, 0x180);
            self.link_handle_swim_movements();
            return;
        }
        self.reset_all_acceleration();
        self.link_handle_y_item();
        let mut direction = self.game.hero().forced_direction as u8 & 0xf;
        if direction == 0 {
            direction = self.game.buttons().held & 0xf;
        }
        if direction == 0 {
            let hero = self.game.hero_mut();
            hero.step_x = 0;
            hero.step_y = 0;
            let hero = self.game.hero_mut();
            hero.direction = 0;
            hero.last_direction = 0;
            hero.pose_step = 0;
            self.game.hero_mut().pushes &= !9;
            self.game.hero_mut().push_delay = 32;
            self.game.hero_mut().ledge_delay = 19;
        } else {
            self.game.hero_mut().direction = direction;
            if direction != self.game.hero().last_direction {
                self.game.hero_mut().last_direction = direction;
                let hero = self.game.hero_mut();
                hero.fraction_x = 0;
                hero.fraction_y = 0;
                let hero = self.game.hero_mut();
                hero.slides_along = 0;
                hero.pushes = 0;
                self.game.hero_mut().push_delay = 32;
                self.game.hero_mut().ledge_delay = 19;
            }
        }
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.hero_mut().bumps = 0;
        self.handle_indoor_camera_and_doors();
    }

    pub fn link_state_praying(&mut self) {
        let timer = self.game.hero().sword_step.wrapping_sub(1);
        self.game.hero_mut().sword_step = timer;
        if timer == 0 {
            self.game.hero_mut().action = PlayerState::Ground as u8;
            self.link_perform_prayer()
        }
    }

    pub fn link_perform_prayer(&mut self) {
        self.game.scene_mut().step = 5;
        self.game.scene_mut().interrupted = self.game.scene().module;
        self.game.scene_mut().module = 14;
        self.game.cast_mut().are_paused = 1;
        self.game.hero_mut().tool_timer = 22;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().carries = 2;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().direction &= !0xf;
        self.game.sounds_mut().ambient = 17;
        self.game.sounds_mut().song = 242;
    }

    pub fn link_state_bunny_recache(&mut self) {
        self.game.hero_mut().wants_poof = 0;
        self.game.hero_mut().bunny_for = 0;
        if self.game.hero_keeps_shape() {
            self.game.hero_mut().is_bunny = 0;
            self.game.hero_mut().recoil = 0
        }
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().is_transforming = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.link_reset_swimming_state();
        self.game.hero_mut().action = PlayerState::RecoilWall as u8;
        if self.game.hero_keeps_shape() {
            self.game.hero_mut().action = PlayerState::Ground as u8;
            self.runtime.load_actual_gear_palettes(self.game)
        }
    }

    pub fn link_handle_bunny_transformation(&mut self) -> bool {
        if self.game.hero().bunny_for == 0 {
            return false;
        }
        if self.game.hero().wants_poof == 0 {
            if matches!(
                self.game.hero().action,
                x if x == PlayerState::PermaBunny as u8 || x == PlayerState::TempBunny as u8
            ) {
                self.game.hero_mut().bunny_for = 0;
                return false;
            }
            if self.game.hero().lift_state & 2 != 0 {
                self.game.hero_mut().carries = 0
            }
            let carrying = self.game.hero().carries & 0x80;
            self.link_reset_properties_a();
            self.game.hero_mut().carries = carrying;
            for i in (0..5).rev() {
                if matches!(self.game.ancilla(i).kind(), 0x30 | 0x31) {
                    self.game.set_ancilla_kind(i, 0)
                }
            }
            self.link_cancel_dash();
            self.runtime.ancilla_add_cape_poof(self.game, 0x23, 4);
            self.runtime.ancilla_sfx2_near(self.game, 0x14);
            self.game.hero_mut().transforms_for = 20;
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().wants_poof = 1;
            self.game.hero_mut().hidden = 12
        }
        let timer = self.game.hero().transforms_for.wrapping_sub(1);
        self.game.hero_mut().transforms_for = timer;
        if (timer as i8) < 0 {
            self.game.hero_mut().action = PlayerState::TempBunny as u8;
            self.game.hero_mut().looks_like_bunny = 1;
            self.game.hero_mut().is_bunny = 1;
            self.runtime.load_gear_palettes_bunny(self.game);
            self.game.hero_mut().hidden = 0;
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().wants_poof = 0
        }
        true
    }

    pub fn link_state_zapped(&mut self) {
        self.cache_camera_properties_if_outdoors();
        self.runtime.link_zap_handle_mosaic(self.game);
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        self.game.hero_mut().swing_delay = 2;
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase & 1 != 0 {
            self.runtime.palette_electro_themed_gear(self.game)
        } else {
            self.runtime.load_actual_gear_palettes(self.game)
        }
        if phase == 8 {
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().action = PlayerState::Ground as u8;
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().electrocuted = 0;
            self.game.hero_mut().recoil = 0;
            self.runtime.player_set_custom_mosaic_level(self.game, 0)
        }
    }

    pub fn player_handler_15_hold_item(&mut self) {}

    pub fn link_receive_item(&mut self, item: u8, chest_position: i32) {
        if self.game.hero().recoil != 0 {
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().blinks_for = 0;
            self.game.hero_mut().carries = 0
        }
        self.game.hero_mut().received_item = item;
        let prize = self.game.quest().celebration(item);
        if item == 0x3e {
            self.runtime.ancilla_sfx3_near(self.game, 0x2e)
        }
        self.game.hero_mut().receive_delay = 0x60;
        if matches!(self.game.hero().receipt_method, 0 | 3) {
            let hero = self.game.hero_mut();
            hero.carries = 0;
            hero.tool_buttons = 0;
            hero.act_buttons = 0;
            hero.sword_step = 0;
            hero.gait = 0;
            hero.keeps_facing = 0;
            hero.item_in_hand = 0;
            hero.item_pose = 0;
            hero.action_step = 0;
            self.game.hero_mut().action = PlayerState::HoldUpItem as u8;
            self.game.hero_mut().receive_pose = if prize == Celebration::GrandPrize {
                2
            } else {
                1
            };
            self.game.hero_mut().untouchable = 1
        }
        self.runtime
            .ancilla_add_item_receipt(self.game, 0x22, 4, chest_position);
        if prize == Celebration::Ordinary {
            self.runtime.hud_refresh_icon(self.game)
        }
        self.link_cancel_dash()
    }

    pub fn link_tuck_into_bed(&mut self) {
        let (x, y) = self.game.quest().bed();
        self.game.hero_mut().y = y;
        self.game.hero_mut().x = x;
        self.game.hero_mut().action = PlayerState::AsleepInBed as u8;
        self.game.hero_mut().bed_state = 0;
        self.game.hero_mut().bed_pose = 0;
        self.game.hero_mut().dash_delay = 3;
        self.runtime.ancilla_add_blanket(self.game, 0x20)
    }

    pub fn link_state_sleeping(&mut self) {
        match self.game.hero().bed_state {
            0 => {
                if self.game.scene().frame & 0x1f == 0 {
                    self.runtime.ancilla_add_snoring(self.game, 0x21, 1)
                }
            }
            1 => {
                if self.game.scene().step != 0 {
                    return;
                }
                let countdown = self.game.hero().dash_delay.wrapping_sub(1);
                self.game.hero_mut().dash_delay = countdown;
                if (countdown as i8) < 0 {
                    self.game.hero_mut().dash_delay = 0;
                    let high = self.game.buttons().pressed;
                    if ((high & 0xe0) | high.wrapping_shl(4) | self.game.buttons().pressed_more)
                        & 0xf0
                        != 0
                    {
                        self.game.hero_mut().bed_pose = self.game.hero().bed_pose.wrapping_add(1);
                        self.game.hero_mut().facing = 6;
                        self.game.hero_mut().bed_state = self.game.hero().bed_state.wrapping_add(1);
                        self.game.hero_mut().dash_delay = 4
                    }
                }
            }
            2 => {
                let countdown = self.game.hero().dash_delay.wrapping_sub(1);
                self.game.hero_mut().dash_delay = countdown;
                if (countdown as i8) < 0 {
                    self.game.hero_mut().speed_y = 4;
                    self.game.hero_mut().speed_x = 21;
                    self.game.hero_mut().speed_z = 24;
                    self.game.hero_mut().recoil_speed_z = 24;
                    self.game.hero_mut().knocked_back_for = 16;
                    self.game.hero_mut().recoil = 2;
                    self.game.hero_mut().action = PlayerState::RecoilOther as u8
                }
            }
            _ => {}
        }
    }

    pub fn link_item_cape(&mut self) {
        if self.game.hero().wears_cape == 0 {
            let timer = self.game.hero().transforms_for.wrapping_sub(1);
            self.game.hero_mut().transforms_for = timer;
            if (timer as i8) >= 0 {
                self.game.hero_mut().direction &= !0xf;
                self.halt_link_when_using_items();
                return;
            }
            self.game.hero_mut().transforms_for = 0;
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().tool_buttons &= !0x40;
            if self.game.amount(Amount::Magic) == 0 {
                self.runtime.ancilla_sfx2_near(self.game, 60);
                let message = self.game.quest().system_message(SystemMessage::NoMagic);
                self.game.dialogue_mut().number = message;
                self.runtime.main_show_text_message(self.game);
                return;
            }
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().wears_cape = 1;
            self.game.hero_mut().cape_cost_delay =
                CAPE_DEPLETION_TIMERS[usize::from(self.game.pack().magic_savings)];
            self.game.hero_mut().transforms_for = 20;
            self.runtime.ancilla_add_cape_poof(self.game, 35, 4);
            self.runtime.ancilla_sfx2_near(self.game, 20);
        } else {
            self.game.hero_mut().untouchable = 1;
            self.halt_link_when_using_items();
            self.game.hero_mut().direction &= !0xf;
            let depletion = self.game.hero().cape_cost_delay.wrapping_sub(1);
            self.game.hero_mut().cape_cost_delay = depletion;
            if depletion == 0 {
                self.game.hero_mut().cape_cost_delay =
                    CAPE_DEPLETION_TIMERS[usize::from(self.game.pack().magic_savings)];
                let magic = self.game.amount(Amount::Magic);
                let keeps_nothing =
                    self.runtime.enhanced_features0() & 4096 != 0 || self.game.limits().is_some();
                if (magic == 0 && keeps_nothing) || {
                    self.game.set_amount(Amount::Magic, magic - 1);
                    magic == 1
                } {
                    self.link_force_unequip_cape();
                    return;
                }
            }
            let timer = self.game.hero().transforms_for.wrapping_sub(1);
            self.game.hero_mut().transforms_for = timer;
            if (timer as i8) < 0 {
                self.game.hero_mut().transforms_for = 0;
                if self.game.buttons().pressed & 0x40 != 0 {
                    self.link_force_unequip_cape()
                }
            }
        }
    }

    pub fn link_force_unequip_cape(&mut self) {
        self.runtime.ancilla_add_cape_poof(self.game, 35, 4);
        self.runtime.ancilla_sfx2_near(self.game, 21);
        self.link_force_unequip_cape_quietly()
    }

    pub fn halt_link_when_using_items(&mut self) {
        if self.game.room().second_collision == 2 && self.game.hero().move_checks & 3 == 3 {
            let hero = self.game.hero_mut();
            hero.step_y = 0;
            hero.step_x = 0;
            hero.fraction_y = 0;
            hero.fraction_x = 0;
            let hero = self.game.hero_mut();
            hero.direction = 0;
            hero.slides_along = 0;
        }
        if self.game.hero().on_platform != 0 {
            self.game.hero_mut().direction = 0
        }
    }

    pub fn link_handle_cape_passive_lift_check(&mut self) {
        if self.game.hero().carries & 0x80 != 0
            || (self.runtime.enhanced_features0() & 4096 != 0 && self.game.hero().grabs_wall != 0)
        {
            self.player_check_handle_cape_stuff()
        }
    }

    pub fn player_check_handle_cape_stuff(&mut self) {
        if self.game.hero().wears_cape == 0 || self.game.hero().active_item != 19 {
            return;
        }
        if self.game.hero().active_item == self.game.hero().item_in_use {
            let depletion = self.game.hero().cape_cost_delay.wrapping_sub(1);
            self.game.hero_mut().cape_cost_delay = depletion;
            if depletion != 0 {
                return;
            }
            self.game.hero_mut().cape_cost_delay =
                CAPE_DEPLETION_TIMERS[usize::from(self.game.pack().magic_savings)];
            let magic = self.game.amount(Amount::Magic);
            if magic == 0 {
                return;
            }
            let magic = magic - 1;
            self.game.set_amount(Amount::Magic, magic);
            if magic != 0 {
                return;
            }
        }
        self.link_force_unequip_cape()
    }

    pub(super) fn link_force_unequip_cape_quietly(&mut self) {
        self.game.hero_mut().transforms_for = 32;
        self.game.hero_mut().untouchable = 0;
        self.game.hero_mut().wears_cape = 0;
        self.game.hero_mut().electrocuted = 0
    }
}
