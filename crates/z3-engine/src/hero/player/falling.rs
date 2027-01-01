//! Pits and blows that throw the hero back.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_state_recoil(&mut self) {
        self.save_safe_return_coordinates();
        self.link_handle_change_in_z_velocity();
        self.game.hero_mut().keeps_facing = 0;
        self.game.hero_mut().wades_in = 0;
        if (self.game.hero().z_low() as i8) >= 0 || (self.game.hero().speed_z) >= 0 {
            self.link_handle_recoil_and_timer(false);
            return;
        }
        self.tile_detect_main_handler(5);
        if self.game.ground().deep_water & 1 != 0 {
            self.game.hero_mut().action = PlayerState::Swimming as u8;
            self.link_set_to_deep_water();
            self.link_reset_sword_and_item_usage();
            self.runtime.ancilla_add_splash(self.game, 21, 0);
            self.link_handle_recoil_and_timer(true);
        } else {
            let recoil = at::count(&mut self.game.hero_mut().recoil_bounces);
            if recoil != 4 {
                // Preserve C's unusual `do ... while (!--s)` exactly. It
                // shifts twice only when the starting counter is one, and
                // once for every other nonzero value.
                self.game.hero_mut().speed_z =
                    recoil_z_velocity(self.game.hero().recoil_speed_z, recoil).cast_signed()
            } else {
                self.game.hero_mut().recoil_bounces = 3
            }
            self.link_handle_recoil_and_timer(false)
        }
    }

    pub fn link_handle_recoil_and_timer(&mut self, jump_into_middle: bool) {
        let mut finish_landing = jump_into_middle;
        if !jump_into_middle {
            self.game.hero_mut().screen_step_x = 0;
            self.game.hero_mut().screen_step_y = 0;
            self.game.hero_mut().slants = 0;
            self.link_handle_recoiling();
            let timer = self.game.hero().knocked_back_for.wrapping_sub(1);
            self.game.hero_mut().knocked_back_for = timer;
            if timer == 0 {
                self.game.hero_mut().knocked_back_for = 1;
                let z = (self.game.hero().z_low() & 0xfe) as i8;
                if z <= 0 && (self.game.hero().speed_z) < 0 {
                    if self.game.hero().recoil != 0 {
                        self.game.hero_mut().untouchable = 0;
                        let previous = self.game.hero().action;
                        self.game.work_mut().looked_at[0] = u16::from(previous);
                        if previous != 6 {
                            let hero = self.game.hero_mut();
                            hero.sword_step = 0;
                            hero.tool_buttons = 0;
                            hero.swing_delay = 0;
                            hero.spin_step = 0;
                        }
                        self.link_splash_upon_landing();
                        if self.game.hero().looks_like_bunny == 0
                            || self.game.hero().in_deep_water == 0
                        {
                            if self.game.hero().dash_makes_noise != 0 {
                                self.game.hero_mut().dash_makes_noise = 0;
                                self.runtime.ancilla_sfx2_near(self.game, 33);
                            } else if previous != 2 && self.game.hero().action != 4 {
                                self.runtime.ancilla_sfx2_near(self.game, 33);
                            }
                            if self.game.hero().action == 4 {
                                self.link_force_unequip_cape_quietly();
                                if self.game.scene().indoors != 0
                                    && previous != 2
                                    && self.game.pack().flippers != 0
                                {
                                    self.game.hero_mut().layer = 1;
                                }
                                self.runtime.ancilla_add_splash(self.game, 21, 0);
                            }
                            self.tile_detect_main_handler(0);
                            if self.game.ground().grass & 1 != 0 {
                                self.runtime.ancilla_sfx2_near(self.game, 26);
                            }
                            if self.game.ground().shallow_water & 1 != 0
                                && self.game.sounds().effect_a != 36
                            {
                                self.runtime.ancilla_sfx2_near(self.game, 28);
                            }
                            if self.game.ground().deep_water & 1 != 0 {
                                self.game.hero_mut().action = 4;
                                self.link_set_to_deep_water();
                                self.link_reset_sword_and_item_usage();
                                self.runtime.ancilla_add_splash(self.game, 21, 0);
                            }
                        }
                        if self.game.hero().layer == 2 {
                            self.game.hero_mut().layer = 0;
                        }
                        if self.game.hero().changes_layer != 0 {
                            self.dungeon_handle_layer_change();
                        }
                        finish_landing = true;
                    }
                    self.game.hero_mut().pose_step = 0;
                    self.game.hero_mut().knocked_back_for = 0;
                }
            }
        } else {
            if self.game.hero().layer == 2 {
                self.game.hero_mut().layer = 0;
            }
            if self.game.hero().changes_layer != 0 {
                self.dungeon_handle_layer_change();
            }
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().knocked_back_for = 0;
        }
        if finish_landing {
            self.game.hero_mut().z = 0;
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().gait = 0;
            self.game.hero_mut().keeps_facing = 0;
            let hero = self.game.hero_mut();
            hero.speed_x = 0;
            hero.speed_y = 0;
            let hero = self.game.hero_mut();
            hero.item_in_hand = 0;
            hero.item_pose = 0;
            hero.action_step = 0;
            hero.untouchable = 0;
            hero.electrocuted = 0;
        }
        if self.game.hero().action != 5 && self.game.hero().knocked_back_for >= 33 {
            let t = self.game.hero().recoil_z.wrapping_sub(1);
            self.game.hero_mut().recoil_z = t;
            if (t as i8) >= 0 {
                self.link_recoil_finish();
                return;
            }
            self.game.hero_mut().recoil_z = self.game.hero().knocked_back_for >> 4;
        }
        self.flag67_with_directions();
        if self.game.hero().action != 6 {
            self.link_handle_diagonal_collision();
            if self.game.hero().direction & 3 == 0 {
                self.game.hero_mut().speed_x = 0;
            }
            if self.game.hero().direction & 0xc == 0 {
                self.game.hero_mut().speed_y = 0;
            }
        }
        self.link_move_position();
        self.link_recoil_finish();
    }

    pub(super) fn link_recoil_finish(&mut self) {
        if self.game.hero().action != 6 {
            self.link_handle_cardinal_collision();
            self.game.hero_mut().bumps = 0;
        }
        self.handle_indoor_camera_and_doors();
        if matches!(self.game.hero().z_low(), 0 | 0xe0..=0xff) {
            self.runtime.player_tile_detect_nearby(self.game);
            if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 0xf == 0xf {
                self.game.hero_mut().action = 1;
                self.game.hero_mut().gait = 4;
            }
        }
        self.game.hero_mut().set_z_high(0)
    }

    pub fn link_state_pits(&mut self) {
        const PIT_DIRS: [u8; 4] = [12, 3, 10, 5];
        const DIRS: [u8; 8] = [5, 6, 9, 10, 4, 8, 1, 2];
        const DIRS2: [u8; 8] = [10, 9, 6, 5, 8, 4, 2, 1];
        self.game.hero_mut().direction = 0;
        if self.game.hero().bumps != 0 && at::count(&mut self.game.hero_mut().bump_step) == 0x20 {
            self.game.hero_mut().bump_step = 31;
        } else if self.game.hero().is_running != 0 {
            if self.game.hero().dash_delay != 0
                && (self.runtime.enhanced_features0() & 4096 == 0
                    || self.game.buttons().held_more & 0x80 != 0)
            {
                self.link_state_dashing();
                return;
            }
            let input = self.game.buttons().held & 0xf;
            if input != 0 {
                self.link_cancel_dash();
                if self.game.hero().recoil != 1 {
                    self.game.hero_mut().direction = input;
                }
            }
        } else if self.game.hero().recoil != 1 {
            self.game.hero_mut().direction = self.game.buttons().held & 0xf;
        }
        self.tile_detect_main_handler(4);
        if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 1 == 0 {
            if self.runtime.enhanced_features0() & 4096 != 0 {
                self.game.hero_mut().pit_state = 0;
            }
            if self.game.hero().is_running != 0 {
                self.link_state_dashing();
                return;
            }
            self.game.hero_mut().gait = 0;
            self.link_cancel_dash();
            if self.game.hero().tool_buttons & 0x80 == 0 {
                self.game.hero_mut().keeps_facing &= !1;
            }
            self.game.hero_mut().pit_state = 0;
            let state = if self.game.hero().looks_like_bunny == 0 {
                0
            } else if self.game.hero_keeps_shape() {
                28
            } else {
                23
            };
            self.game.hero_mut().action = state;
            match state {
                23 => self.player_handler_17_bunny(),
                28 => self.link_state_temporary_bunny(),
                _ => self.link_state_default(),
            }
            return;
        }
        self.runtime.player_tile_detect_nearby(self.game);
        self.game.hero_mut().gait = 4;
        let pit = self.game.get_u16(at::TILEDETECT_PIT_TILE) as u8 & 0xf;
        if pit == 0 {
            self.game.hero_mut().pit_state = 0;
            self.game.hero_mut().gait = 0;
            self.game.hero_mut().action = if self.game.hero().looks_like_bunny == 0 {
                0
            } else if self.game.hero_keeps_shape() {
                28
            } else {
                23
            };
            self.link_cancel_dash();
            if self.game.hero().tool_buttons & 0x80 == 0 {
                self.game.hero_mut().keeps_facing &= !1;
            }
            return;
        }
        if pit != 0xf {
            let mut index = PIT_DIRS.iter().position(|&v| v == pit).map_or_else(
                || {
                    let mut i = 3usize;
                    let mut p = pit;
                    while p & 1 == 0 {
                        i -= 1;
                        p >>= 1;
                    }
                    i
                },
                |i| i + 4,
            );
            self.game.hero_mut().drawn_into_pit = index as u8;
            if self.game.hero().direction & DIRS[index] != 0 {
                self.game.hero_mut().last_direction = self.game.hero().direction;
                self.game.hero_mut().gait = 6;
                self.link_handle_moving_animation_full_long_entry();
            } else {
                let old = self.game.hero().direction;
                index = usize::from(self.game.hero().drawn_into_pit);
                self.game.hero_mut().direction = old | DIRS2[index];
                if old != 0 {
                    self.link_handle_moving_animation_full_long_entry();
                }
            }
            self.link_handle_diagonal_collision();
            self.link_handle_velocity();
            self.link_handle_cardinal_collision();
            self.apply_links_movement_to_camera();
            return;
        }
        if self.game.hero().pit_state != 2 {
            if self.game.hero_keeps_shape() {
                let hero = self.game.hero_mut();
                hero.wants_poof = 0;
                hero.is_bunny = 0;
                hero.looks_like_bunny = 0;
                self.game.hero_mut().bunny_for = 0;
            }
            self.game.hero_mut().direction = 0;
            self.game.hero_mut().pit_state = 2;
            self.game.hero_mut().untouchable = 1;
            let hero = self.game.hero_mut();
            hero.tool_buttons = 0;
            hero.sword_step = 0;
            hero.item_in_hand = 0;
            hero.item_pose = 0;
            hero.knocked_back_for = 0;
            hero.recoil = 0;
            self.runtime.ancilla_sfx3_near(self.game, 31);
        }
        let hero = self.game.hero_mut();
        hero.z = 0;
        hero.speed_z = 0;
        let hero = self.game.hero_mut();
        hero.keeps_facing = 0;
        hero.knocked_back_for = 0;
        hero.recoil = 0;
        hero.damage = 0;
        hero.is_transforming = 0;
        self.link_force_unequip_cape_quietly();
        self.game.hero_mut().untouchable = self.game.hero().untouchable.wrapping_add(1);
        let timer = self.game.hero().fall_delay.wrapping_sub(1);
        self.game.hero_mut().fall_delay = timer;
        if (timer as i8) >= 0 {
            return;
        }
        let frame = at::count(&mut self.game.hero_mut().fall_step);
        self.game.hero_mut().fall_delay = 9;
        if !self.game.quest().bomb_follower(self.game.companion().kind) && frame == 1 {
            self.game.companion_mut().waits = frame;
        }
        if frame == 6 {
            self.link_cancel_dash();
            self.game.scene_mut().step = 7;
            self.game.hero_mut().fall_step = 6;
            self.game.hero_mut().pit_state = 3;
            self.game.hero_mut().hidden = 12;
            self.game.hero_mut().gait_change = 16;
            let y = (self.game.hero().y.wrapping_sub(self.game.camera().back_y)) as u8;
            let hero = self.game.hero_mut();
            hero.carries = 0;
            hero.lift_state = 0;
            hero.grabs_wall = 0;
            self.game.hero_mut().tool_timer = 0;
            if self.game.scene().indoors != 0 {
                at::put_low(
                    self.game.room().number.to_le_bytes()[0],
                    &mut self.game.room_mut().previous,
                );
                self.runtime.dungeon_flag_room_data_quadrants(self.game);
                if self.runtime.dungeon_is_pit_that_hurts_player(self.game) {
                    self.game.scene_mut().step = 20;
                    self.game.lose_health(8);
                    return;
                }
            }
            if self.game.memory().current_land().is_some() {
                // Nothing lies below a land; the hero climbs out again.
                self.runtime.take_damage_from_pit(self.game);
                return;
            }
            at::put_low(
                self.game.room().number.to_le_bytes()[0],
                &mut self.game.room_mut().previous,
            );
            at::put_low(
                self.game.room().destinations[0],
                &mut self.game.room_mut().number,
            );
            self.game.ground_mut().probes[0] = self.game.hero().y;
            self.game.hero_mut().y = self
                .game
                .hero()
                .y
                .wrapping_sub(u16::from(y))
                .wrapping_sub(0x10);
            if self.game.scene().indoors != 0 {
                self.handle_layer_of_destination();
            } else if !self
                .game
                .quest()
                .pits_only_hurt(self.game.area().number.to_le_bytes()[0])
            {
                self.runtime.overworld_get_pit_destination(self.game);
                self.game.scene_mut().module = 17;
                self.game.scene_mut().step = 0;
                self.game.scene_mut().substep = 0;
            } else {
                self.runtime.take_damage_from_pit(self.game);
            }
        }
    }

    pub fn handle_dungeon_landing_from_pit(&mut self) {
        self.runtime.link_cel_main(self.game);
        self.game.hero_mut().previous_x = self.game.hero().x;
        self.game.hero_mut().previous_y = self.game.hero().y;
        if self.game.scene().step == 7 {
            self.game.hero_mut().hidden = 0;
        }
        if self.game.scene().frame & 3 == 0 && at::count(&mut self.game.hero_mut().fall_step) == 10
        {
            self.game.hero_mut().fall_step = 6;
        }
        self.game.hero_mut().direction = 4;
        self.link_handle_velocity();
        let y = self.game.hero().y;
        let target = self.game.ground().probes[0];
        let landed = if (y as i16) < 0 && (target as i16) >= 0 {
            (target.wrapping_sub(y) as i16) < 0
        } else {
            target < y
        };
        if !landed {
            return;
        }
        if self.runtime.enhanced_features0() & 4096 != 0 {
            self.game.hero_mut().changes_layer = 0;
        }
        self.game.hero_mut().y = target;
        let hero = self.game.hero_mut();
        hero.pose_step = 0;
        hero.gait_change = 0;
        hero.fall_step = 0;
        hero.pit_state = 0;
        hero.gait = 0;
        hero.untouchable = 0;
        let scene = self.game.scene_mut();
        scene.substep = 0;
        scene.step = 0;
        let follower = self.game.companion().kind;
        if follower != 0 && !self.game.quest().follower_is_waiting(follower) {
            self.game.companion_mut().waits = 0;
            if self.game.quest().bomb_follower(follower) {
                let companion = self.game.companion_mut();
                companion.kind = 0;
                companion.was_left = 0;
                let companion = self.game.companion_mut();
                companion.bomb_seconds = 0;
                companion.bomb_frames = 0;
            } else {
                self.runtime.follower_initialize(self.game);
            }
        }
        self.tile_detect_main_handler(0);
        if self.game.ground().shallow_water & 1 != 0 {
            self.runtime.ancilla_sfx2_near(self.game, 0x24);
        }
        self.runtime.player_tile_detect_nearby(self.game);
        if self.game.sounds().effect_a & 0x3f != 0x24 {
            self.runtime.ancilla_sfx2_near(self.game, 0x21);
        }
        if self.game.room().second_collision == 2 && self.game.ground().water_stairs & 0xf != 0 {
            self.game.hero_mut().move_checks = 3;
        }
        if self.game.ground().deep_water & 0xf == 0xf {
            self.game.hero_mut().in_deep_water = 1;
            self.game.hero_mut().carried_direction = self.game.hero().last_direction;
            self.link_reset_swimming_state();
            self.game.hero_mut().layer = 1;
            self.runtime.ancilla_add_splash(self.game, 0x15, 1);
            self.game.hero_mut().action = 4;
            self.link_force_unequip_cape_quietly();
            let hero = self.game.hero_mut();
            hero.carries = 0;
            hero.lift_state = 0;
            hero.grabs_wall = 0;
            hero.gait = 0;
        } else {
            self.game.hero_mut().action = if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 0xf != 0 {
                1
            } else {
                0
            };
        }
    }

    pub fn dungeon_pit_do_damage(&mut self) {
        self.game.scene_mut().step = 20;
        self.game.lose_health(8);
    }

    pub fn link_reset_state_after_damaging_pit(&mut self) {
        self.link_reset_swimming_state();
        self.game.hero_mut().action =
            if self.game.hero().is_bunny != 0 && !self.game.hero_keeps_shape() {
                PlayerState::PermaBunny as u8
            } else {
                PlayerState::Ground as u8
            };
        self.game.hero_mut().last_direction = self.game.hero().carried_direction;
        self.game.hero_mut().in_deep_water = 0;
        self.game.hero_mut().untouchable = 0;
        self.game.hero_mut().fall_step = 0;
        self.game.hero_mut().pit_state = 0
    }
}
