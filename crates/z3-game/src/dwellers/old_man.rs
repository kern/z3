//! The lost old man, the maiden and other companions.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn sprite_ad_old_man(&mut self, k: usize) {
        const MSG: [u16; 3] = [0x9e, 0x9f, 0xa0];
        self.runtime.dwellers_old_mountain_man_draw(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).subtype2() {
            0 => match self.game.sprite(k).ai_state() {
                0 => {
                    self.body().sprite_track_body_to_head(k);
                    let h = self.body().sprite_direction_to_face_link(k).0 ^ 3;
                    self.game.set_sprite_head_direction(k, h);
                    let j = self.body().sprite_show_message_on_contact(k, 0x9c);
                    if j & 0x100 != 0 {
                        self.game.set_sprite_scratch_d(k, j as u8);
                        self.game.set_sprite_head_direction(k, j as u8);
                        self.game.set_sprite_ai_state(k, 1);
                    }
                }
                1 => {
                    self.game.companion_mut().kind = 4;
                    self.runtime.become_follower(self.game, k);
                    self.game.world_state_mut().starting_point = 5;
                    self.game.set_sprite_state(k, 0);
                    self.runtime.dwellers_cache_camera_properties(self.game);
                }
                _ => {}
            },
            1 => {
                self.body().sprite_move_xy(k);
                match self.game.sprite(k).ai_state() {
                    0 => {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.hero_mut().receipt_method = 0;
                        self.runtime.link_receive_item_same_way(self.game, 0x1a);
                        self.game.world_state_mut().starting_point = 1;
                        self.old_man_enable_cutscene();
                        self.game.set_sprite_main_delay(k, 48);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, 8);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, 4);
                        self.game.set_sprite_scratch_d(k, 3);
                        self.game.set_sprite_head_direction(k, 3);
                    }
                    1 => {
                        self.old_man_enable_cutscene();
                        if self.game.sprite(k).main_delay() == 0 {
                            self.game.set_sprite_ai_state(k, 2);
                        }
                        self.game
                            .set_sprite_graphics(k, ((k as u8 ^ self.game.scene().frame) >> 3) & 1);
                    }
                    2 => {
                        self.game.set_sprite_head_direction(k, 0);
                        self.game.set_sprite_scratch_d(k, 0);
                        let j = self.game.cast().controller as usize;
                        let x = u16::from_le_bytes([
                            self.game.controller_x_low(j),
                            self.game.controller_x_high(j),
                        ]);
                        let y = u16::from_le_bytes([
                            self.game.controller_y_low(j),
                            self.game.controller_y_high(j),
                        ]);
                        if y >= self.sprite_y(k) {
                            self.game.set_sprite_ai_state(k, 3);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                        } else {
                            let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 8);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                            self.game.set_sprite_graphics(
                                k,
                                ((k as u8 ^ self.game.scene().frame) >> 3) & 1,
                            );
                            self.old_man_enable_cutscene();
                        }
                    }
                    3 => {
                        self.game.set_sprite_state(k, 0);
                        self.game.hero_mut().is_held = 0;
                        self.game.hero_mut().untouchable = 0;
                    }
                    _ => {}
                }
            }
            2 => {
                self.body().sprite_behave_as_barrier(k);
                if self.game.sprite(k).ai_state() != 0 {
                    self.game.set_amount(Amount::HealthRefill, 160);
                    self.game.set_sprite_ai_state(k, 0);
                }
                let j = if self.game.story().progress >= 3 {
                    2
                } else {
                    self.game.pack().moon_pearl as usize
                };
                if self.body().sprite_show_solicited_message(k, MSG[j]) & 0x100 != 0 {
                    self.game
                        .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
                }
            }
            _ => {}
        }
    }

    pub fn old_man_revert_to_sprite(&mut self, k: usize) {
        let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, k, 0xad) else {
            return;
        };
        let d = self.game.trail_look(k) & 3;
        self.game.set_sprite_scratch_d(j, d);
        self.game.set_sprite_head_direction(j, d);
        let (x, y) = self.game.trail_place(k);
        let y = y.wrapping_add(2);
        let x = x.wrapping_add(2);
        self.set_sprite_y(j, y);
        self.set_sprite_x(j, x);
        self.game.set_sprite_floor(j, self.game.hero().layer);
        self.game.set_sprite_ignore_projectile(j, 1);
        self.game.set_sprite_subtype2(j, 1);
        self.game.hero_mut().is_held = 1;
        self.game.hero_mut().untouchable = 1;
        self.game.companion_mut().kind = 0;
        self.game.hero_mut().gait = 0;
    }

    pub fn crystal_maiden_run_cutscene(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_e(k, self.game.sprite(k).scratch_e().wrapping_add(1));
        self.game.solid_mut().turn_b = self.game.solid().turn_b.wrapping_add(6);
        if self.game.scene().step != 0 {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.display_mut().blend_layers = 0;
                self.game.set_sprite_ai_state(k, 1);
            }
            1 => {
                self.game.display_mut().blend_layers = 1;
                self.game.set_sprite_ai_state(k, 2);
            }
            2 => {
                let p = self.game.solid().distance;
                if p < 6 {
                    self.game.solid_mut().distance = 0;
                    self.game.set_sprite_ai_state(k, 3);
                } else {
                    let p = p.wrapping_sub(3);
                    self.game.solid_mut().distance = p;
                    if p >= 64 {
                        let ancilla_source = self.game.sprite(k).scratch_a() as usize;
                        self.runtime
                            .add_sword_charge_sparkle(self.game, ancilla_source);
                    }
                }
            }
            3 | 4 => {
                if self.game.sprite(k).ai_state() == 3 {
                    self.game.set_sprite_ai_state(k, 4);
                }
                if self.game.sprite(k).scratch_e() & 1 == 0 {
                    self.runtime.palette_filter_sp5f(self.game);
                    if self.game.look().countdown.to_le_bytes()[0] == 0 {
                        self.game.set_sprite_ai_state(k, 5);
                        self.game.hero_mut().is_held = 1;
                        self.game.hero_mut().received_item = 0;
                        self.game.hero_mut().receive_pose = 0;
                        self.game.hero_mut().pose_step = 0;
                        self.game.hero_mut().facing = 0;
                    }
                }
            }
            5 => {
                const MSG: [u16; 9] = [
                    0x133, 0x132, 0x137, 0x134, 0x136, 0x132, 0x135, 0x138, 0x13c,
                ];
                let mut j = self.game.room().dungeon.to_le_bytes()[0].wrapping_sub(10);
                if j == 2 && self.game.story().map_marker < 7 {
                    self.game.story_mut().map_marker = 7;
                }
                if j == 14 && self.game.pack().crystals & 0x7f != 0x7f {
                    j = 16;
                }
                self.runtime.show_message(self.game, MSG[(j >> 1) as usize]);
                self.game.set_sprite_ai_state(k, 6);
                if self.game.pack().crystals & 0x7f == 0x7f {
                    self.game.story_mut().map_marker = 8;
                }
            }
            6 => {
                self.runtime.show_message(self.game, 0x13a);
                self.game.set_sprite_ai_state(k, 7);
            }
            7 => {
                if !self.mind().hears_yes() {
                    self.game.set_sprite_ai_state(k, 5);
                } else {
                    self.runtime.show_message(self.game, 0x139);
                    self.game.set_sprite_ai_state(k, 8);
                }
            }
            8 => {
                self.game.display_mut().blend_layers = 0;
                self.runtime
                    .dwellers_prepare_dungeon_exit_from_boss_fight(self.game);
                self.game.set_sprite_state(k, 0);
            }
            _ => {}
        }
    }
    pub fn sprite_b3_pedestal_plaque(&mut self, k: usize) {
        self.runtime.prep_cel(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.hero().is_held == 0 && self.body().sprite_check_if_link_is_busy() {
            return;
        }
        self.game.hero_mut().item_pose &= !0x20;
        let desert = self.game.area().number.to_le_bytes()[0] == 48;
        if self.game.hero().facing != 0 || !self.body().sprite_check_damage_to_link_same_layer(k) {
            return;
        }
        let book = self.game.menu().item == 15 && self.game.buttons().pressed & 0x40 != 0;
        if !book {
            if self.game.buttons().pressed_more & 0x80 == 0 {
                return;
            }
            self.runtime
                .show_message(self.game, if desert { 0xbc } else { 0xb6 });
        } else {
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_pose = 32;
            self.game.sounds_mut().effect_a = 0;
            if desert {
                self.game.hero_mut().sword_step = 1;
                self.game.hero_mut().swing_delay = 0;
                self.game.hero_mut().action = 27;
            }
            self.runtime
                .show_message(self.game, if desert { 0xbd } else { 0xb7 });
        }
    }
    pub fn old_man_enable_cutscene(&mut self) {
        self.game.hero_mut().is_held = 1;
        self.game.hero_mut().untouchable = 1;
    }
    pub fn sprite_b8_dialogue_tester(&self, _k: usize) {
        panic!("Sprite_B8_DialogueTester: canonical C assertion")
    }
    pub fn sprite_b4_purple_chest(&mut self, k: usize) {
        self.runtime.draw_single_large(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() == 0 {
            if self.body().sprite_show_message_on_contact(k, 0x116) & 0x100 != 0
                && self.game.companion().kind == 0
            {
                self.game.set_sprite_ai_state(k, 1)
            }
        } else {
            self.game.set_sprite_state(k, 0);
            self.game.companion_mut().kind = 12;
            self.runtime.load_follower_graphics(self.game);
            self.runtime.become_follower(self.game, k)
        }
    }
    pub fn sprite_b7_blind_maiden(&mut self, k: usize) {
        self.runtime.crystal_maiden_draw(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_track_body_to_head(k);
        let d = self.body().sprite_direction_to_face_link(k).0 ^ 3;
        self.game.set_sprite_head_direction(k, d);
        if self.game.sprite(k).ai_state() == 0 {
            if self.body().sprite_show_message_on_contact(k, 0x122) & 0x100 != 0 {
                self.game.set_sprite_ai_state(k, 1)
            }
        } else {
            self.game.set_sprite_state(k, 0);
            self.game.companion_mut().kind = 6;
            self.runtime.load_follower_graphics(self.game);
            self.runtime.become_follower(self.game, k)
        }
    }

    pub fn sprite_ab_crystal_maiden(&mut self, k: usize) {
        self.game.cast_mut().x = self.game.cast().x.wrapping_sub(self.game.room().floor_x);
        self.game.cast_mut().y = self.game.cast().y.wrapping_sub(self.game.room().floor_y);
        if self.game.sprite(k).ai_state() >= 3 {
            self.runtime.crystal_maiden_draw(self.game, k)
        }
        self.game.solid_mut().is_shown = 1;
        if self.game.solid().is_due == 0 {
            self.crystal_maiden_run_cutscene(k);
            self.game.solid_mut().is_due = 1
        }
    }
}
