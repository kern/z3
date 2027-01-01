//! Trees that talk and bite.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn talking_tree_spawn_bomb(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x4a) {
            self.runtime.transmute_to_bomb(self.game, j);
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_aux1_delay(j, 64);
            self.game.set_sprite_velocity_y(j, 24);
            self.game.set_sprite_velocity_z(j, 18);
        }
    }
    pub fn talking_tree_draw(&mut self, k: usize) {
        const D: [DrawPiece; 12] = [
            (1, -1, 0x00e8, 0),
            (1, 7, 0x00f8, 0),
            (7, -1, 0x40e8, 0),
            (7, 7, 0x40f8, 0),
            (0, -1, 0x00e8, 0),
            (0, 7, 0x00f8, 0),
            (8, -1, 0x40e8, 0),
            (8, 7, 0x40f8, 0),
            (0, 0, 0x00e8, 0),
            (0, 7, 0x00f8, 0),
            (8, 0, 0x40e8, 0),
            (8, 7, 0x40f8, 0),
        ];
        let g = self.game.sprite(k).graphics().wrapping_sub(1);
        if (g as i8) < 0 {
            return;
        }
        let i = g as usize * 4;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[i..i + 4]);
    }
    pub fn talking_tree_eye(&mut self, k: usize) {
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        let j = self.game.sprite(k).head_direction() as usize;
        let bx = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let by = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_e(),
        ]);
        self.set_sprite_x(k, bx.wrapping_add_signed([9, -9][j]));
        self.set_sprite_y(k, by);
        let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 2);
        if (y as i8) >= 0 {
            self.game.set_sprite_scratch_d(k, x.wrapping_add(2));
        } else if self.game.sprite(k).scratch_d() != 2 {
            let d = self.game.sprite(k).scratch_d();
            self.game
                .set_sprite_scratch_d(k, d.wrapping_add(if d >= 2 { 255 } else { 1 }));
        }
        let j = self.game.sprite(k).scratch_d() as usize;
        self.set_sprite_x(k, bx.wrapping_add_signed([-2, -1, 0, 1, 2][j]));
        self.set_sprite_y(k, by.wrapping_add_signed([-1, 0, 0, 0, -1][j]));
    }
    pub fn sprite_prep_talking_tree_spawn_eyeball(&mut self, k: usize, dir: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0x25) {
            let x = self.sprite_x(k).wrapping_add_signed([-4, 14][dir]);
            let y = self.sprite_y(k).wrapping_sub(11);
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            let [a, b] = x.to_le_bytes();
            let [c, e] = y.to_le_bytes();
            self.game.set_sprite_head_direction(j, dir as u8);
            self.game.set_sprite_scratch_a(j, a);
            self.game.set_sprite_scratch_b(j, b);
            self.game.set_sprite_scratch_c(j, c);
            self.game.set_sprite_scratch_e(j, e);
            self.game.set_sprite_subtype2(j, 1);
        }
    }

    pub fn talking_tree_mouth(&mut self, k: usize) {
        const G2: [u8; 4] = [0, 2, 3, 1];
        self.talking_tree_draw(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_flags4(k, 0);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(k, 0);
                if self.body().sprite_check_damage_to_link_same_layer(k) {
                    self.runtime.link_cancel_dash(self.game);
                    self.game.hero_mut().knocked_back_for = 16;
                    let (x, y) = self.runtime.project_speed_towards_link(self.game, k, 48);
                    self.game.hero_mut().speed_y = y.cast_signed();
                    self.game.hero_mut().speed_x = x.cast_signed();
                    self.runtime.sfx3_with_pan(self.game, k, 0x32);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 48);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 8);
                }
                self.game
                    .set_sprite_graphics(k, self.game.sprite(k).main_delay() >> 1 & 3);
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                self.game.set_sprite_graphics(k, G2[(d >> 1) as usize]);
                if d == 7 {
                    self.talking_tree_spawn_bomb(k);
                }
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                }
            }
            3 => {
                self.game.set_sprite_flags4(k, 7);
                let mut j;
                if self.game.sprite(k).scratch_a() == 0 {
                    const M: [u16; 2] = [0x82, 0x7d];
                    j = ((self.game.sprite(k).x_low() >> 4) & 1) ^ 1;
                    self.game.set_sprite_scratch_a(k, j);
                    if self.body().sprite_show_solicited_message(k, M[j as usize]) & 0x100 == 0 {
                        self.game.set_sprite_scratch_a(k, 0);
                    }
                } else {
                    const M: [u16; 4] = [0x7e, 0x7f, 0x80, 0x81];
                    const S: [u8; 4] = [0x58, 0x5d, 0x72, 0x6b];
                    j = S
                        .iter()
                        .position(|&v| v == self.game.area().number.to_le_bytes()[0])
                        .unwrap_or(4) as u8;
                    if (j as usize) < M.len() {
                        self.body().sprite_show_message_unconditional(M[j as usize]);
                    }
                    self.game.set_sprite_scratch_a(k, 0);
                }
                if self.game.sprite(k).main_delay() == 0 {
                    const G: [u8; 8] = [1, 2, 3, 1, 3, 1, 2, 3];
                    const D: [u8; 8] = [13, 13, 13, 11, 11, 6, 16, 8];
                    j = self.game.sprite(k).scratch_b().wrapping_add(1) & 7;
                    self.game.set_sprite_scratch_b(k, j);
                    self.game.set_sprite_graphics(k, G[j as usize]);
                    self.game.set_sprite_main_delay(k, D[j as usize]);
                }
            }
            _ => {}
        }
    }
}
