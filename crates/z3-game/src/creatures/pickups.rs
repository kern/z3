//! Hearts, keys, money and arrows to pick up.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn sprite_1b_arrow(&mut self, k: usize) {
        const XV: [i8; 8] = [0, 0, 16, 16, 0, 0, -16, -16];
        const YV: [i8; 8] = [16, 16, 0, 0, -16, -16, 0, 0];
        const DIR: [u8; 4] = [0, 2, 1, 3];
        self.enemy_arrow_draw(k);
        if self.body().sprite_return_if_paused(k) {
            return;
        }
        if self.game.sprite(k).state() == 9 {
            let mut j = self.game.sprite(k).main_delay();
            if j != 0 {
                j = j.wrapping_sub(1);
                if j == 0 {
                    self.game.set_sprite_state(k, 0);
                } else if j >= 32 && j & 1 == 0 {
                    let n = usize::from(
                        (self.game.scene().frame << 1 & 4) | self.game.sprite(k).scratch_d(),
                    );
                    self.game.set_sprite_velocity_x(k, XV[n] as u8);
                    self.game.set_sprite_velocity_y(k, YV[n] as u8);
                    self.body().sprite_move_xy(k);
                }
                return;
            }
            self.body().sprite_check_damage_to_link_same_layer(k);
            if self.game.sprite(k).scratch_e() == 0
                && (self.body().sprite_check_tile_collision(k) != 0)
            {
                if self.game.sprite(k).scratch_a() != 0 {
                    self.runtime.sfx2_with_pan(self.game, k, 5);
                    self.body().sprite_schedule_for_breakage(k);
                    self.body().sprite_place_weapon_tink(k);
                } else {
                    self.game.set_sprite_main_delay(k, 48);
                    self.game.set_sprite_scratch_a(k, 2);
                    self.runtime.sfx2_with_pan(self.game, k, 8);
                }
            } else {
                self.body().sprite_move_xy(k);
            }
        } else {
            if self.game.sprite(k).ai_state() == 0 {
                self.body().sprite_apply_ricochet(k);
                self.game.set_sprite_velocity_z(k, 24);
                self.game.set_sprite_main_delay(k, 255);
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_hit_timer(k, 0);
            }
            self.game.set_sprite_scratch_d(
                k,
                DIR[usize::from((self.game.sprite(k).main_delay() >> 3) & 3)],
            );
            self.body().sprite_move_z(k);
            self.body().sprite_move_xy(k);
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
            if (self.game.sprite(k).z() as i8) < 0 {
                self.game.set_sprite_state(k, 0);
            }
        }
    }

    pub fn enemy_arrow_draw(&mut self, k: usize) {
        const X: [i8; 8] = [-8, 0, 0, 8, 0, 0, 0, 0];
        const Y: [i8; 8] = [0, 0, 0, 0, -8, 0, 0, 8];
        const CH: [u8; 32] = [
            0x3a, 0x3d, 0x3d, 0x3a, 0x2a, 0x2b, 0x2b, 0x2a, 0x7c, 0x6c, 0x6c, 0x7c, 0x7b, 0x6b,
            0x6b, 0x7b, 0x3a, 0x3b, 0x3b, 0x3a, 0x2a, 0x3c, 0x3c, 0x2a, 0x81, 0x80, 0x80, 0x81,
            0x91, 0x90, 0x90, 0x91,
        ];
        const FL: [u8; 32] = [
            8, 8, 0x48, 0x48, 8, 8, 0x88, 0x88, 9, 0x49, 9, 0x49, 9, 0x89, 9, 0x89, 8, 0x88, 0xc8,
            0x48, 8, 8, 0x88, 0x88, 0x49, 0x49, 9, 9, 0x89, 0x89, 9, 9,
        ];
        let Some((x, y, flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        // C advances a local `CelEnt *` while drawing the two arrow pieces;
        // the global allocation cursors remain at the sprite's region base.
        let cel_ptr = self.game.drawing().cursor;
        let cel_ext_ptr = self.game.drawing().size_cursor;
        let r6 = usize::from(self.game.sprite(k).scratch_d().wrapping_mul(2));
        let r7 = usize::from(self.game.sprite(k).scratch_a().wrapping_mul(8));
        for i in (0..=1).rev() {
            let j = r6 + i;
            self.runtime.emit_cel_wide(
                self.game,
                k,
                x.wrapping_add_signed(i16::from(X[j])),
                y.wrapping_add_signed(i16::from(Y[j])),
                CH[j + r7],
                FL[j + r7] | flags,
            );
        }
        self.game.drawing_mut().cursor = cel_ptr;
        self.game.drawing_mut().size_cursor = cel_ext_ptr;
    }

    pub fn sprite_d8_heart(&mut self, k: usize) {
        if self.body().sprite_draw_absorbable_transient(k, true) {
            return;
        }
        Mind::new(self.game, self.runtime).falling_heart(k);
    }

    pub fn sprite_e4_small_key(&mut self, k: usize) {
        let action = usize::from(self.game.sprite(k).death_action());
        if self.game.room().progress & (u16::from([0x40u8, 0x20][action]) << 8) != 0 {
            self.game.set_sprite_state(k, 0);
            return;
        }
        self.body().sprite_draw_ripple_if_in_water(k);
        if self.body().sprite_draw_absorbable_transient(k, false) {
            return;
        }
        self.sprite_absorbable_main(k);
    }

    pub fn sprite_d9_green_rupee(&mut self, k: usize) {
        self.body().sprite_draw_ripple_if_in_water(k);
        if self.body().sprite_draw_absorbable_transient(k, true) {
            return;
        }
        self.sprite_absorbable_main(k);
    }

    pub fn sprite_absorbable_main(&mut self, k: usize) {
        let clinks = self.game.sprite(k).kind() >= 0xe4;
        Mind::new(self.game, self.runtime).pickup(k, clinks, &mut |mind, k| {
            CreaturesRuntime::spawn_small_splash(mind.host, mind.game, k)
        });
    }
}
