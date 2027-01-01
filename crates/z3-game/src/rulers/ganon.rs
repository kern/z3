//! The king of thieves, his bats and his phantom.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn sprite_spawn_phantom_ganon(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xc9) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_flags2(j, 2);
            self.game.set_sprite_ignore_projectile(j, 2);
            self.game.set_sprite_animation_clock(j, 1);
            self.game.set_sprite_cel_flags(j, 0);
        }
    }

    pub fn sprite_phantom_ganon(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() == 0 {
            self.phantom_ganon_draw(k);
            self.mind().phantom_rises(k, &mut |mind, k| {
                let mut bank = Rulers::of(mind);
                if let Some(j) = bank.spawn_boss_poof(k) {
                    bank.set_sprite_y(j, bank.sprite_y(j).wrapping_sub(20));
                }
            });
        } else {
            self.ganon_bat_draw(k);
            if self.game.sprite(k).pause() != 0 {
                self.game.set_sprite_state(k, 0);
                self.game.room_mut().progress |= 0x8000;
            }
            self.mind().phantom_flies(k);
        }
    }

    pub fn ganon_bat_draw(&mut self, k: usize) {
        const D: [DrawPiece; 6] = [
            (-8, 0, 0x0560, 2),
            (8, 0, 0x4560, 2),
            (-8, 0, 0x0562, 2),
            (8, 0, 0x4562, 2),
            (-8, 0, 0x0544, 2),
            (8, 0, 0x4544, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }
    pub fn phantom_ganon_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-16, -8, 0x0d46, 2),
            (-8, -8, 0x0d47, 2),
            (8, -8, 0x4d47, 2),
            (16, -8, 0x4d46, 2),
            (-16, 8, 0x0d69, 2),
            (-8, 8, 0x0d6a, 2),
            (8, 8, 0x4d6a, 2),
            (16, 8, 0x4d69, 2),
            (-16, -8, 0x0d46, 2),
            (-8, -8, 0x0d47, 2),
            (8, -8, 0x4d47, 2),
            (16, -8, 0x4d46, 2),
            (-16, 8, 0x0d66, 2),
            (-8, 8, 0x0d67, 2),
            (8, 8, 0x4d67, 2),
            (16, 8, 0x4d66, 2),
        ];
        self.game.drawing_mut().cursor = 0x950;
        self.game.drawing_mut().size_cursor = 0xa74;
        let i = self.game.sprite(k).graphics() as usize * 8;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 8]);
    }
    pub fn sprite_ganon_trident(&mut self, k: usize) {
        self.trident_draw(k);
        Mind::new(self.game, self.runtime).trident(
            k,
            &mut |mind, k| mind.swishes(k),
            &mut |mind, x, y| mind.is_there(x, y),
        );
    }
    pub fn sprite_fire_bat_trailer(&mut self, k: usize) {
        self.fire_bat_draw(k);
        if !self.body().sprite_return_if_inactive(k) {
            self.fire_bat_move(k);
        }
    }
    pub fn sprite_spiral_fire_bat(&mut self, k: usize) {
        self.fire_bat_draw(k);
        Mind::new(self.game, self.runtime)
            .circling_fire_bat(k, &mut |mind, k| Rulers::of(mind).fire_bat_move(k));
    }
    pub fn fire_bat_move(&mut self, k: usize) {
        self.fire_bat_animate(k);
        self.body().sprite_move_xy(k);
        if self.game.sprite(k).subtype2() & 7 == 0 {
            let j = self.runtime.garnish_flame_trail(self.game, k, true);
            self.game.set_garnish_countdown(
                j,
                if self.game.sprite(k).animation_clock() == 5 {
                    0x2f
                } else {
                    0x4f
                },
            );
        }
    }
    pub fn sprite_fire_bat_launched(&mut self, k: usize) {
        self.fire_bat_draw(k);
        Mind::new(self.game, self.runtime).fire_bat(
            k,
            &mut |mind, k| {
                mind.bat_circles(k);
            },
            &mut |mind, k| {
                Rulers::of(mind).fire_bat_animate(k);
            },
        );
    }
    pub fn fire_bat_animate(&mut self, k: usize) {
        const G: [u8; 4] = [4, 5, 6, 5];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, G[(s >> 2 & 3) as usize]);
    }
    pub fn fire_bat_draw(&mut self, k: usize) {
        const X: [i8; 2] = [-8, 8];
        const CH: [u8; 7] = [0x88, 0x88, 0x8a, 0x8c, 0x68, 0xaa, 0xa8];
        const FL: [u8; 14] = [
            0, 0xc0, 0x80, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40, 0, 0x40,
        ];
        if let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret_wide(self.game, k) {
            let g = self.game.sprite(k).graphics() as usize;
            let first = crate::cel::current_index(self.game);
            for (entry, i) in (0..2).rev().enumerate() {
                crate::cel::set_helper0(
                    self.game,
                    first + entry,
                    x.wrapping_add_signed(X[i] as i16),
                    y,
                    CH[g],
                    FL[g * 2 + i] | flags,
                    2,
                );
            }
        }
    }
    pub fn sprite_d6_ganon(&mut self, k: usize) {
        let state = self.game.sprite(k).ai_state();
        if (state as i8) < 0 {
            if self.mind().kings_image(k) {
                self.ganon_draw(k);
            }
            return;
        }
        if self.game.sprite(k).aux4_delay() != 0 {
            self.game
                .set_sprite_graphics(k, [16, 10][self.game.sprite(k).scratch_d() as usize]);
        }
        let room = self.game.room().final_torches;
        if room == 2 && room != self.game.sprite(k).room() {
            self.game.set_sprite_aux1_delay(k, 64);
        }
        self.game.set_sprite_room(k, room);
        self.ganon_draw(k);
        self.mind()
            .trident_king(k, KINGS_CAST, room == 2, &mut |mind, k, what| {
                Rulers::of(mind).ganon_does(k, what);
            });
    }

    /// What the original shows and tells while he fights.
    pub(super) fn ganon_does(&mut self, k: usize, what: King) {
        match what {
            King::Greets => self.mind().show_message(0x16f),
            King::Sings => self.game.sounds_mut().song = 0x1f,
            King::Threatens => self.mind().show_message(0x170),
            King::Shakes(shakes) => self.game.sounds_mut().ambient = if shakes { 7 } else { 5 },
            King::BreaksFloor => self.ganon_spawn_falling_tiles_overlord(k),
            King::Darkens(slowly) => self.runtime.extinguish_torch(self.game, slowly),
        }
    }

    pub fn ganon_draw(&mut self, k: usize) {
        // The runtime's Ganon callback routes back to this bank; implement the
        // C draw directly rather than recursing through that callback.
        if (self.game.sprite(k).graphics() as i8) < 0
            || (self.game.sprite(k).ai_state() != 19
                && self.game.sprite(k).aux4_delay() == 0
                && self.game.room().final_torches == 0)
        {
            self.runtime.prep_cel_or_double_ret(self.game, k);
            return;
        }
        self.trident_draw(k);
        let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret_wide(self.game, k) else {
            return;
        };
        let first = crate::cel::current_index(self.game) + 5;
        let g = self.game.sprite(k).graphics() as usize;
        for i in 0..12 {
            let j = g * 12 + i;
            crate::cel::set_plain(
                self.game,
                first + i,
                x.wrapping_add_signed(GANON_DRAW_X[j] as i16) as u8,
                y.wrapping_add_signed(GANON_DRAW_Y[j] as i16) as u8,
                GANON_DRAW_CHARACTER[j],
                flags | (GANON_DRAW_FLAGS[j] & if flags & 15 >= 5 { 0xf0 } else { 0xff }),
                2,
            );
        }
        const HEAD_OFFSET: [usize; 17] = [1, 1, 1, 1, 1, 1, 15, 1, 4, 4, 4, 4, 4, 4, 4, 15, 15];
        if HEAD_OFFSET[g] != 15 {
            let entry = first + HEAD_OFFSET[g];
            let j = usize::from(self.game.sprite(k).head_direction()) * 2
                + if self.game.sprite(k).scratch_d() != 0 {
                    6
                } else {
                    0
                };
            for i in 0..2 {
                let mut cel = crate::cel::read(self.game, entry + i);
                cel.charnum = GANON_DRAW_CHARACTER_2[j + i];
                cel.flags = (cel.flags & 0x3f) | GANON_DRAW_FLAGS_2[j + i];
                crate::cel::write(self.game, entry + i, cel);
            }
        }
        if self.game.scene().step != 0 {
            self.body().sprite_correct_cel_entries(k, 9, 0xff);
        }
        if self.game.sprite(k).scratch_g() == 9 {
            self.game.drawing_mut().cursor = 0x828;
            self.game.drawing_mut().size_cursor = 0xa2a;
            self.runtime
                .draw_multiple(self.game, k, &[(16, -3, 0x4c0a, 2), (16, 5, 0x4c1a, 2)]);
        }
        let z = u16::from(self.game.sprite(k).z()).wrapping_sub(1);
        let frame = usize::from((z >> 11).min(4));
        self.game.cast_mut().y = self.game.cast().y.wrapping_add(z);
        self.game.drawing_mut().cursor = 0x9f4;
        self.game.drawing_mut().size_cursor = 0xa9d;
        let saved_flags = self.game.sprite(k).cel_flags();
        self.game.set_sprite_cel_flags(k, 0);
        self.game.set_sprite_object_priority(k, 48);
        self.runtime.draw_multiple(
            self.game,
            k,
            &LARGE_SHADOW_DRAW_DATA[frame * 3..frame * 3 + 3],
        );
        self.game.set_sprite_cel_flags(k, saved_flags);
        self.body().sprite_get_16_bit_coords(k);
    }

    pub fn ganon_spawn_falling_tiles_overlord(&mut self, k: usize) {
        const TY: [u8; 4] = [12, 13, 14, 15];
        const X: [u8; 4] = [0x18, 0xd8, 0xd8, 0x18];
        const Y: [u8; 4] = [0x28, 0x28, 0xd8, 0xd8];
        let Some(j) = self.game.controllers().find_free() else {
            return;
        };
        let t = self.game.sprite(k).animation_clock() as usize;
        if t >= 4 {
            return;
        }
        self.game.set_sprite_animation_clock(k, (t + 1) as u8);
        self.game.set_controller_kind(j, TY[t]);
        self.game.set_controller_x_low(j, X[t]);
        self.game
            .set_controller_x_high(j, (self.game.hero().x >> 8) as u8);
        self.game.set_controller_y_low(j, Y[t]);
        self.game
            .set_controller_y_high(j, (self.game.hero().y >> 8) as u8);
        self.game.set_controller_scratch_a(j, 0);
        self.game.set_controller_timer(j, 0);
    }

    pub fn trident_draw(&mut self, k: usize) {
        const D: [DrawPiece; 50] = [
            (10, -10, 0x0864, 0),
            (5, -15, 0x0864, 0),
            (0, -20, 0x0864, 0),
            (-5, -25, 0x0864, 0),
            (-18, -38, 0x0844, 2),
            (1, -4, 0x0865, 0),
            (1, -11, 0x0865, 0),
            (1, -18, 0x0865, 0),
            (1, -25, 0x0865, 0),
            (-3, -40, 0x0862, 2),
            (-8, -9, 0x4864, 0),
            (-3, -14, 0x4864, 0),
            (3, -20, 0x4864, 0),
            (9, -26, 0x4864, 0),
            (12, -37, 0x4844, 2),
            (-10, -20, 0x4874, 0),
            (-3, -20, 0x4874, 0),
            (4, -20, 0x4874, 0),
            (11, -20, 0x4874, 0),
            (18, -23, 0x4860, 2),
            (-10, -30, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (2, -18, 0xc864, 0),
            (8, -12, 0xc864, 0),
            (12, -8, 0xc844, 2),
            (1, -32, 0x8865, 0),
            (1, -25, 0x8865, 0),
            (1, -18, 0x8865, 0),
            (1, -11, 0x8865, 0),
            (-3, -5, 0x8862, 2),
            (13, -30, 0x8864, 0),
            (8, -25, 0x8864, 0),
            (2, -19, 0x8864, 0),
            (-4, -13, 0x8864, 0),
            (-16, -9, 0x8844, 2),
            (14, -20, 0x0874, 0),
            (7, -20, 0x0874, 0),
            (0, -20, 0x0874, 0),
            (-7, -20, 0x0874, 0),
            (-21, -23, 0x0860, 2),
            (13, -30, 0x8864, 0),
            (8, -25, 0x8864, 0),
            (2, -19, 0x8864, 0),
            (-4, -13, 0x8864, 0),
            (-16, -9, 0x8844, 2),
            (-10, -30, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (-4, -24, 0xc864, 0),
            (-4, -24, 0xc864, 0),
        ];
        let g = self.game.sprite(k).scratch_g();
        if g == 0 {
            return;
        }
        const X: [i8; 5] = [24, -16, 0, 16, -8];
        const Y: [i8; 5] = [4, 4, 16, 21, 19];
        let j = if g == 9 {
            3
        } else if g >= 9 {
            4
        } else {
            self.game.sprite(k).scratch_d() as usize
        };
        self.game.cast_mut().x = self.game.cast().x.wrapping_add_signed(X[j] as i16);
        self.game.cast_mut().y = self.game.cast().y.wrapping_add_signed(Y[j] as i16);
        let bak = self.game.sprite(k).object_priority();
        self.game.set_sprite_object_priority(k, bak & !0xf);
        let i = (g as usize - 1) * 5;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 5]);
        self.game.set_sprite_object_priority(k, bak);
        self.body().sprite_get_16_bit_coords(k);
    }
}
