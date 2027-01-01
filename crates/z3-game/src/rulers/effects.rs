//! Lightning, flames, smoke and shadows.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn chimney_smoke_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (0, 0, 0x0086, 0),
            (8, 0, 0x0087, 0),
            (0, 8, 0x0096, 0),
            (8, 8, 0x0097, 0),
            (1, 1, 0x0086, 0),
            (7, 1, 0x0087, 0),
            (1, 7, 0x0096, 0),
            (7, 7, 0x0097, 0),
        ];
        let i = (self.game.sprite(k).graphics() as usize & 1) * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }

    pub fn sprite_chimney(&mut self, k: usize) {
        self.game.set_sprite_flags3(k, 64);
        self.game.set_sprite_ignore_projectile(k, 64);
        if self.game.sprite(k).ai_state() == 0 {
            if self.body().sprite_return_if_inactive(k) || self.game.sprite(k).main_delay() != 0 {
                return;
            }
            self.game.set_sprite_main_delay(k, 67);
            if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xd1) {
                self.runtime.set_spawned_coordinates(self.game, j);
                let t = self.game.sprite(j).x_low().wrapping_add(8);
                let carry = u8::from(t < 8);
                self.game.set_sprite_x_low(j, t);
                self.game.set_sprite_y_low(
                    j,
                    self.game
                        .sprite(j)
                        .y_low()
                        .wrapping_add(4)
                        .wrapping_add(carry),
                );
                self.game.set_sprite_cel_flags(j, 4);
                self.game.set_sprite_ai_state(j, 4);
                self.game.set_sprite_flags2(j, 67);
                self.game.set_sprite_flags3(j, 67);
                self.game.set_sprite_velocity_x(j, (-4i8) as u8);
                self.game.set_sprite_velocity_y(j, (-6i8) as u8);
            }
        } else {
            self.game.set_sprite_object_priority(k, 0x30);
            self.chimney_smoke_draw(k);
            if self.body().sprite_return_if_inactive(k) {
                return;
            }
            self.body().sprite_move_xy(k);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 7 == 0 {
                let d = self.game.sprite(k).scratch_d() & 1;
                let v = self
                    .game
                    .sprite(k)
                    .velocity_x()
                    .wrapping_add(if d != 0 { 255 } else { 1 });
                self.game.set_sprite_velocity_x(k, v);
                if v == if d != 0 { (-4i8) as u8 } else { 4 } {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                }
            }
            if s & 31 == 0 {
                self.game
                    .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
            }
        }
    }
    pub fn spawn_boss_poof(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0xce)?;
        self.runtime.set_spawned_coordinates(self.game, j);
        self.set_sprite_x(j, self.sprite_x(j).wrapping_add(16));
        self.set_sprite_y(j, self.sprite_y(j).wrapping_add(40));
        self.game.set_sprite_graphics(j, 15);
        self.game.set_sprite_scratch_a(j, 1);
        self.game.set_sprite_main_delay(j, 47);
        self.game.set_sprite_flags2(j, 9);
        self.game.set_sprite_ignore_projectile(j, 9);
        self.game.sounds_mut().effect_a = 12;
        Some(j)
    }
    pub fn sprite_cd_spawn_garnish(&mut self, k: usize) {
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 7 != 0 {
            return;
        }
        self.runtime.sfx3_with_pan(self.game, k, 0x14);
        let j = self.runtime.garnish_alloc_overwrite_old(self.game);
        self.game.set_garnish_active_marker(0xc);
        self.game.set_garnish_kind(j, 0xc);
        self.game.set_garnish_source_sprite(j, k as u8);
        let x = self.sprite_x(k);
        let y = self.sprite_y(k).wrapping_add(16);
        self.game.set_garnish_x_low(j, x as u8);
        self.game.set_garnish_x_high(j, (x >> 8) as u8);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_countdown(j, 127);
    }
    pub fn garnish_flame_trail(&mut self, k: usize, low: bool) -> usize {
        let j = if low {
            self.runtime.garnish_alloc_overwrite_old_low(self.game)
        } else {
            self.runtime.garnish_alloc_overwrite_old(self.game)
        };
        self.game.set_garnish_active_marker(0x10);
        self.game.set_garnish_kind(j, 0x10);
        self.game.set_garnish_source_sprite(j, k as u8);
        let x = self.sprite_x(k);
        let y = self.sprite_y(k).wrapping_add(16);
        self.game.set_garnish_x_low(j, x as u8);
        self.game.set_garnish_x_high(j, (x >> 8) as u8);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_countdown(j, 127);
        j
    }
    pub fn sprite_spawn_lightning(&mut self, k: usize) {
        const X: [i8; 8] = [-8, 8, 8, -8, 8, -8, -8, 8];
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xbf) {
            self.game.sounds_mut().effect_b = 0x26;
            self.runtime.set_spawned_coordinates(self.game, j);
            let i = (self.runtime.random_number(self.game) & 7) as usize;
            self.game.set_sprite_scratch_a(j, i as u8);
            let old = self.sprite_x(j);
            let x = old.wrapping_add_signed(X[i] as i16);
            self.set_sprite_x(j, x);
            let carry = u8::from(u32::from(old) + u32::from(X[i] as u16) > 0xffff);
            self.game.set_sprite_y_low(
                j,
                self.game
                    .sprite(j)
                    .y_low()
                    .wrapping_add(12)
                    .wrapping_add(carry),
            );
            self.game.set_sprite_main_delay(j, 2);
            self.game.look_mut().flashes = 32;
        }
    }

    pub fn sprite_mad_batter_bolt(&mut self, k: usize) {
        const X: [i8; 8] = [0, 4, 8, 12, 12, 4, 8, 0];
        const Y: [i8; 8] = [0, 4, 8, 12, 12, 4, 8, 0];
        if self.game.sprite(k).subtype2() & 16 != 0 {
            self.body().cel_allocate_from_region_b(4);
        }
        self.runtime.draw_single_small(self.game, k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() == 0 {
            self.body().sprite_move_xy(k);
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 1);
            }
        } else {
            let a = self.game.sprite(k).ai_state().wrapping_add(1);
            self.game.set_sprite_ai_state(k, a);
            if a == 0 {
                self.game.set_sprite_state(k, 0);
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 7 == 0 {
                self.game.sounds_mut().effect_b = 48;
            }
            self.set_sprite_x(
                k,
                self.game
                    .hero()
                    .x
                    .wrapping_add_signed(X[(s >> 2 & 7) as usize] as i16),
            );
            self.set_sprite_y(
                k,
                self.game
                    .hero()
                    .y
                    .wrapping_add_signed(Y[(s >> 4 & 7) as usize] as i16),
            );
        }
    }

    pub fn sprite_spawn_bomb(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0x4a)?;
        self.runtime.set_spawned_coordinates(self.game, j);
        self.runtime.transmute_to_bomb(self.game, j);
        self.game.set_sprite_aux1_delay(j, 80);
        self.game.set_sprite_velocity_x(j, 24);
        self.game.set_sprite_velocity_z(j, 48);
        Some(j)
    }
    pub fn sprite_spawn_water_splash(&mut self, k: usize) -> Option<usize> {
        let j = self.runtime.spawn_dynamic(self.game, k, 0xc0)?;
        self.runtime.set_spawned_coordinates(self.game, j);
        self.game.set_sprite_scratch_a(j, 0x80);
        self.game.set_sprite_flags2(j, 2);
        self.game.set_sprite_ignore_projectile(j, 2);
        self.game.set_sprite_cel_flags(j, 4);
        self.game.set_sprite_main_delay(j, 31);
        Some(j)
    }
    pub fn sprite_draw_big_shadow(&mut self, k: usize, animation: u8) {
        self.game.cast_mut().y = self
            .game
            .cast()
            .y
            .wrapping_add(self.game.sprite(k).z() as u16);
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(16);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(4);
        self.runtime.draw_big_shadow(self.game, k, animation);
        self.body().sprite_get_16_bit_coords(k);
    }
    pub fn sprite_draw_large_shadow2(&mut self, k: usize) {
        self.sprite_draw_big_shadow(k, (self.game.sprite(k).z() >> 3).min(4));
    }

    pub fn lightning_spawn_garnish(&mut self, k: usize) {
        let j = self.runtime.garnish_alloc_overwrite_old(self.game);
        self.game.set_garnish_kind(j, 9);
        self.game.set_garnish_active_marker(9);
        self.game
            .set_garnish_source_sprite(j, self.game.sprite(k).scratch_a());
        self.game.set_garnish_x_low(j, self.game.sprite(k).x_low());
        self.game
            .set_garnish_x_high(j, self.game.sprite(k).x_high());
        let y = self.sprite_y(k).wrapping_add(16);
        self.game.set_garnish_y_low(j, y as u8);
        self.game.set_garnish_y_high(j, (y >> 8) as u8);
        self.game.set_garnish_countdown(j, 32);
    }

    pub fn sprite_bf_lightning(&mut self, k: usize) {
        const GFX: [u8; 8] = [0, 1, 2, 3, 0, 1, 2, 3];
        const FLAGS: [u8; 8] = [0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40];
        let j = self.game.sprite(k).scratch_a() as usize;
        let f = (self.game.sprite(k).cel_flags() & 0xb1)
            | FLAGS[j]
            | (self.game.scene().frame << 1 & 14);
        self.game.set_sprite_cel_flags(k, f);
        self.game.set_sprite_graphics(
            k,
            GFX[j] + u8::from(self.game.room().shown.to_le_bytes()[0] == 0x20) * 4,
        );
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).lightning(k, &mut |mind, k| {
            Rulers::of(mind).lightning_spawn_garnish(k)
        });
    }
}
