//! The hens, and the flute player with his animals.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_0b_cucco(&mut self, k: usize) {
        let x_velocity = self.game.sprite(k).velocity_x();
        if x_velocity != 0 {
            self.game.set_sprite_cel_flags(
                k,
                (self.game.sprite(k).cel_flags() & !0x40)
                    | if (x_velocity as i8) < 0 { 0 } else { 0x40 },
            );
        }
        self.runtime.draw_single_large(self.game, k);
        if self.game.sprite(k).head_direction() != 0 {
            self.game.set_sprite_kind(k, 0x3d);
            self.body().sprite_prep_load_properties(k);
            self.game
                .set_sprite_subtype(k, self.game.sprite(k).subtype().wrapping_add(1));
            self.game.set_sprite_main_delay(k, 48);
            self.game.sounds_mut().effect_a = 21;
            self.game.set_sprite_ignore_projectile(k, 21);
            return;
        }
        if self.game.sprite(k).state() == 10 {
            self.game.set_sprite_ai_state(k, 3);
            if self.game.scene().step == 0 {
                self.runtime.chicken_incr_subtype2(self.game, k, 3);
                self.cucco_draw_panic(k);
                if self.game.scene().frame & 0x0f == 0 {
                    self.bawk_bawk(k);
                }
            }
        }
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_c() != 0 {
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() | 0x10);
            self.body().sprite_move_xy(k);
            self.game.set_sprite_z(k, 12);
            self.game.set_sprite_ignore_projectile(k, 12);
            if ((k as u8) ^ self.game.scene().frame) & 7 == 0 {
                self.body().sprite_check_damage_to_link(k);
            }
            self.runtime.chicken_incr_subtype2(self.game, k, 4);
            return;
        }
        self.game.set_sprite_health(k, 255);
        if self.game.sprite(k).scratch_b() >= 35 {
            self.cucco_summon_avenger(k);
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game.set_sprite_scratch_f(k, 0);
            if self.game.sprite(k).scratch_b() < 35 {
                self.game
                    .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                self.bawk_bawk(k);
            }
            self.game.set_sprite_ai_state(k, 2);
        }
        self.body().sprite_check_damage_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 => self.cucco_calm(k),
            1 => self.chicken_hopping(k),
            2 => self.cucco_flee(k),
            3 => self.cucco_carried(k),
            _ => {}
        }
    }

    pub fn cucco_calm(&mut self, k: usize) {
        const X_VELOCITY: [i8; 16] = [
            0, 8, 11, 14, 16, 14, 11, 8, 0, -8, -11, -14, -16, -14, -11, -8,
        ];
        const Y_VELOCITY: [i8; 16] = [
            -16, -14, -11, -8, 0, 8, 11, 14, 16, 14, 11, 8, 0, -9, -11, -14,
        ];
        if self.game.sprite(k).main_delay() == 0 {
            let j = usize::from(self.runtime.random_number(self.game) & 0x0f);
            self.game.set_sprite_velocity_x(k, X_VELOCITY[j] as u8);
            self.game.set_sprite_velocity_y(k, Y_VELOCITY[j] as u8);
            let delay = (self.runtime.random_number(self.game) & 0x1f).wrapping_add(0x10);
            self.game.set_sprite_main_delay(k, delay);
            self.game
                .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
        }
        self.game.set_sprite_graphics(k, 0);
        self.runtime.return_if_lifted(self.game, k);
    }

    pub fn chicken_hopping(&mut self, k: usize) {
        if ((k as u8) ^ self.game.scene().frame) & 1 != 0 && self.cucco_do_movement_xy(k) {
            self.game.set_sprite_ai_state(k, 0);
        }
        self.body().sprite_move_z(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_main_delay(k, 32);
                self.game.set_sprite_ai_state(k, 0);
            }
            self.game.set_sprite_velocity_z(k, 10);
        }
        self.runtime.chicken_incr_subtype2(self.game, k, 4);
    }

    pub fn cucco_flee(&mut self, k: usize) {
        self.runtime.return_if_lifted(self.game, k);
        self.cucco_do_movement_xy(k);
        self.game.set_sprite_z(k, 0);
        if ((k as u8) ^ self.game.scene().frame) & 0x1f == 0 {
            let (x_velocity, y_velocity, _, _) =
                self.runtime.project_speed_towards_link(self.game, k, 16);
            self.game
                .set_sprite_velocity_x(k, x_velocity.wrapping_neg() as u8);
            self.game
                .set_sprite_velocity_y(k, y_velocity.wrapping_neg() as u8);
        }
        self.runtime.chicken_incr_subtype2(self.game, k, 5);
        self.cucco_draw_panic(k);
    }

    pub fn cucco_draw_panic(&mut self, k: usize) {
        let Some((x, y)) = self.runtime.prep_cel_wide(self.game, k) else {
            return;
        };
        let frame = self.game.scene().frame;
        self.body().sprite_draw_distress_custom(x, y, frame);
    }

    pub fn cucco_carried(&mut self, k: usize) {
        self.body().sprite_move_z(k);
        if self.cucco_do_movement_xy(k) {
            self.game.set_sprite_velocity_x(
                k,
                (self.game.sprite(k).velocity_x() as i8).wrapping_neg() as u8,
            );
            self.game.set_sprite_velocity_y(
                k,
                (self.game.sprite(k).velocity_y() as i8).wrapping_neg() as u8,
            );
            self.body().sprite_move_xy(k);
            for _ in 0..2 {
                self.game.set_sprite_velocity_x(
                    k,
                    ((self.game.sprite(k).velocity_x() as i8) >> 1) as u8,
                );
                self.game.set_sprite_velocity_y(
                    k,
                    ((self.game.sprite(k).velocity_y() as i8) >> 1) as u8,
                );
            }
            self.bawk_bawk(k);
        }
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_ai_state(k, 2);
            let (x_velocity, y_velocity, _, _) =
                self.runtime.project_speed_towards_link(self.game, k, 16);
            self.game
                .set_sprite_velocity_x(k, x_velocity.wrapping_neg() as u8);
            self.game
                .set_sprite_velocity_y(k, y_velocity.wrapping_neg() as u8);
            self.runtime.chicken_incr_subtype2(self.game, k, 5);
            self.cucco_draw_panic(k);
        } else {
            self.runtime.chicken_incr_subtype2(self.game, k, 4);
        }
    }

    pub fn cucco_do_movement_xy(&mut self, k: usize) -> bool {
        self.body().sprite_move_xy(k);
        self.body().sprite_check_tile_collision(k) != 0
    }

    pub fn cucco_summon_avenger(&mut self, k: usize) {
        const OFFSET: [u8; 2] = [0, 0xff];
        let frame = self.game.scene().frame;
        if ((k as u8) ^ frame) & 0x0f != 0 || self.game.scene().indoors != 0 {
            return;
        }
        let Some(j) = self.runtime.spawn_dynamic_ex(self.game, k, 0x0b, 10) else {
            return;
        };
        self.runtime.sfx3_with_pan(self.game, j, 0x1e);
        self.game.set_sprite_scratch_c(j, 1);
        let random = self.runtime.random_number(self.game);
        let mut x = self.game.camera().back_x;
        let mut y = self.game.camera().back_y;
        if random & 2 != 0 {
            x = x.wrapping_add(random as u16);
            y = y.wrapping_add(OFFSET[usize::from(random & 1)] as u16);
        } else {
            y = y.wrapping_add(random as u16);
            x = x.wrapping_add(OFFSET[usize::from(random & 1)] as u16);
        }
        self.set_sprite_x(j, x);
        self.set_sprite_y(j, y);
        self.body().sprite_apply_speed_towards_link(j, 32);
        self.bawk_bawk(k);
    }

    pub fn bawk_bawk(&mut self, k: usize) {
        self.runtime.sfx2_with_pan(self.game, k, 0x30);
    }

    pub fn sprite_2e_flute_kid(&mut self, k: usize) {
        match self.game.sprite(k).head_direction() {
            0 => match self.game.sprite(k).subtype2() {
                0 => self.flute_kid_human(k),
                1 => self.sprite_flute_kid_stumpy(k),
                _ => {}
            },
            1 => self.sprite_flute_kid_quaver(k),
            _ => {}
        }
    }

    pub fn flute_kid_human(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() != 3 {
            let offscreen = self.flute_boy_draw(k);
            self.game.set_sprite_scratch_c(k, offscreen);
        }
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_c() == 0 && self.game.sprite(k).scratch_b() == 0 {
            self.game.sounds_mut().ambient = 11;
            self.game.set_sprite_scratch_b(k, 11);
        }
        self.game
            .set_sprite_graphics(k, (self.game.scene().frame >> 5) & 1);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.pack().flute >= 2
                    || self.runtime.flute_boy_check_if_player_close(self.game, k)
                {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                    self.game.cast_mut().animals_leave =
                        self.game.cast().animals_leave.wrapping_add(1);
                    self.game.set_sprite_main_delay(k, 176);
                    self.game.hero_mut().is_held = 1;
                }
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 25);
                    self.flute_kid_spawn_quaver(k);
                }
            }
            1 => {
                self.game.hero_mut().is_held = 1;
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.display_mut().blend_layers = 2;
                    self.game.display_mut().blend_mode = 48;
                    at::put_low(0, &mut self.game.look_mut().countdown);
                    at::put_low(0, &mut self.game.look_mut().direction);
                    self.runtime.palette_assert_translucency_swap(self.game);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.sounds_mut().ambient = 128;
                    self.runtime.sfx2_with_pan(self.game, k, 0x33);
                }
            }
            2 if self.game.scene().frame & 15 == 0 => {
                self.runtime.palette_filter_sp5f(self.game);
                if self.game.look().countdown.to_le_bytes()[0] == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                }
            }
            3 => {
                self.runtime.palette_filter_restore_sp5f(self.game);
                self.runtime.palette_revert_translucency_swap(self.game);
                self.game.set_sprite_state(k, 0);
                self.game.hero_mut().is_held = 0;
            }
            _ => {}
        }
    }

    pub fn sprite_flute_kid_stumpy(&mut self, k: usize) {
        self.flute_aardvark_draw(k);
        let tune = match self.game.pack().flute & 3 {
            0 => Tune::IsLost,
            1 => Tune::IsSought,
            2 => Tune::IsFound,
            _ => Tune::IsOver,
        };
        let is_played = self.game.menu().item == 13 && self.game.buttons().held & 0x40 != 0;
        self.mind().player(
            k,
            [0xe5, 0xe6, 0xe7, 0xe8, 0xe9],
            tune,
            is_played,
            &mut |mind, _, what| match what {
                Player::Gives => mind.gives(0x13),
                Player::Listens => {
                    mind.game.sounds_mut().song = 0xf2;
                    mind.game.sounds_mut().effect_a = 0;
                    mind.game.sounds_mut().ambient = 23;
                }
                Player::Changes => mind.game.story_mut().side_events |= 8,
            },
        );
    }

    pub fn sprite_flute_kid_quaver(&mut self, k: usize) {
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_move_xy(k);
        self.body().sprite_move_z(k);
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_state(k, 0);
        }
        let frame = self.game.scene().frame;
        if frame & 1 == 0 {
            let delta: u8 = if ((frame >> 5) ^ self.game.cast().slot) & 1 != 0 {
                0xff
            } else {
                1
            };
            self.game
                .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x().wrapping_add(delta));
        }
    }

    pub fn flute_kid_spawn_quaver(&mut self, k: usize) {
        let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x2e) else {
            return;
        };
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_z(j, 0);
        let x = u16::from_le_bytes([self.game.sprite(j).x_low(), self.game.sprite(j).x_high()])
            .wrapping_add(4);
        let y = u16::from_le_bytes([self.game.sprite(j).y_low(), self.game.sprite(j).y_high()])
            .wrapping_sub(4);
        self.set_sprite_x(j, x);
        self.set_sprite_y(j, y);
        self.game.set_sprite_head_direction(j, 1);
        self.game.set_sprite_velocity_z(j, 8);
        self.game.set_sprite_main_delay(j, 96);
        self.game.set_sprite_ignore_projectile(j, 96);
    }

    pub fn flute_boy_draw(&mut self, k: usize) -> u8 {
        self.body().cel_allocate_from_region_b(0x10);
        let start = usize::from(self.game.sprite(k).scratch_d()) * 8
            + usize::from(self.game.sprite(k).graphics()) * 4;
        self.runtime.draw_multiple_and_get_offscreen(
            self.game,
            k,
            &FLUTE_BOY_DRAW[start..start + 4],
        )
    }

    pub fn flute_aardvark_draw(&mut self, k: usize) {
        let start = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime.draw_multiple_player_deferred(
            self.game,
            k,
            &FLUTE_AARDVARK_DRAW[start..start + 2],
        );
    }

    pub fn sprite_1d_flute_quest(&mut self, k: usize) {
        let _ = self.runtime.prep_cel(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        let flute = self.game.pack().flute;
        if (self.game.area().number.to_le_bytes()[0] == 0x18 && flute == 3)
            || (self.game.area().number.to_le_bytes()[0] != 0x18 && flute & 2 != 0)
        {
            self.game.set_sprite_state(k, 0);
        }
    }

    pub fn sprite_chicken_lady(&mut self, k: usize) {
        self.game.set_sprite_scratch_d(k, 1);
        self.lady_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 1 {
            self.game.dialogue_mut().number = 0x17d;
            self.body().sprite_show_message_minimal();
        }
        self.game
            .set_sprite_graphics(k, (self.game.scene().frame >> 4) & 1);
    }

    pub fn sprite_flute_dad(&mut self, k: usize) {
        self.flute_boy_father_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.body().sprite_behave_as_barrier(k);
        let frame = self.game.scene().frame;
        self.game
            .set_sprite_graphics(k, if frame < 48 { 2 } else { (frame >> 7) & 1 });
        if self.game.sprite(k).ai_state() != 0 {
            self.body().sprite_show_solicited_message(k, 0xa3);
            self.game.set_sprite_graphics(k, 2);
        } else if self.game.pack().flute < 2 {
            self.body().sprite_show_solicited_message(k, 0xa1);
        } else if self.body().sprite_show_solicited_message(k, 0xa4) & 0x100 == 0
            && self.game.menu().item == 13
            && self.game.buttons().held & 0x40 != 0
            && self.body().sprite_check_damage_to_link_same_layer(k)
        {
            self.body().sprite_show_message_unconditional(0xa2);
            self.game.set_sprite_ai_state(k, 1);
            self.game.set_sprite_graphics(k, 2);
        }
    }

    pub fn flute_boy_father_draw(&mut self, k: usize) {
        const P: [(i8, i8, u16, u8); 6] = [
            (0, -7, 0x0086, 2),
            (0, 0, 0x0088, 2),
            (0, -6, 0x0086, 2),
            (0, 0, 0x0088, 2),
            (0, -8, 0x0084, 2),
            (0, 0, 0x0088, 2),
        ];
        let s = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &P[s..s + 2]);
        self.runtime.draw_shadow(self.game, k);
    }
}
