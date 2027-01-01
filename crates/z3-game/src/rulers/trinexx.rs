//! The three-headed turtle.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn sprite_trinexx_fire_add_fire_garnish(&mut self, k: usize) {
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 7 == 0 {
            self.runtime.sfx2_with_pan(self.game, k, 0x2a);
            self.garnish_flame_trail(k, false);
        }
    }

    pub fn trinexx_components_initialize(&mut self, k: usize) {
        match self.game.sprite(k).kind() {
            0xcb => self.mind().shell_begins(k),
            0xcc | 0xcd => {
                if self.game.sprite(k).kind() == 0xcc {
                    self.game.set_sprite_graphics(k, 3);
                    self.game.set_sprite_main_delay(k, 128);
                } else {
                    self.game.set_sprite_main_delay(k, 255);
                }
                self.mind().neck_begins(k);
            }
            _ => {}
        }
    }
    pub fn trinexx_cache_position(&mut self, k: usize) {
        self.mind().notes_place(k);
    }

    pub fn sprite_trinexx_final_phase(&mut self, k: usize) {
        self.mind().serpent_looks(k);
        self.sprite_trinexx_d_draw(k);
        self.mind().freed_serpent(k);
    }
    pub fn sprite_trinexx_d_draw(&mut self, k: usize) {
        const HP: [u8; 24] = [
            8, 12, 16, 24, 32, 40, 48, 52, 56, 60, 64, 68, 72, 76, 80, 84, 88, 92, 96, 100, 104,
            108, 112, 116,
        ];
        const G: [u8; 24] = [
            2, 2, 2, 3, 3, 3, 2, 2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const OO: [u16; 24] = [
            16, 4, 4, 4, 16, 16, 16, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4,
        ];
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        let info = PrepCelCoordsRet {
            x: self.game.cast().x,
            y: self.game.cast().y,
            r4: 0,
            flags: self.game.sprite(k).cel_flags(),
        };
        self.sprite_draw_trinexx_rock_head(k, &info);
        for i in 0..self.game.sprite(k).animation_clock() as usize {
            let j = (self.game.sprite(k).subtype2().wrapping_sub(HP[i]) & 0x7f) as usize;
            let (x, y) = trails::WORMS.spot(self.game, j);
            self.game.cast_mut().x = x;
            self.game.cast_mut().y = y;
            if self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.cast().x)
                .wrapping_add(8)
                < 16
                && self
                    .game
                    .hero()
                    .y
                    .wrapping_sub(self.game.cast().y)
                    .wrapping_add(16)
                    < 16
                && (self.game.sprite(k).ai_state() as i8) >= 0
                && (self.game.hero().blinks_for
                    | self.game.hero().untouchable
                    | self.game.scene().step
                    | self.game.cast().are_paused)
                    == 0
            {
                self.game.hero_mut().recoil = 1;
                self.game.hero_mut().damage = 8;
                self.game.hero_mut().knocked_back_for = 16;
                self.game.hero_mut().speed_x = !self.game.hero().speed_x;
                self.game.hero_mut().speed_y = !self.game.hero().speed_y;
            }
            self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(OO[i]);
            self.game.drawing_mut().size_cursor =
                self.game.drawing().size_cursor.wrapping_add(OO[i] >> 2);
            self.game.set_sprite_cel_flags(k, 1);
            if i == 4 && self.game.sprite(k).ai_state() != 0 {
                self.sprite_trinexx_check_damage_to_flashing_segment(k);
                self.game.set_sprite_cel_flags(
                    k,
                    (self.game.sprite(k).subtype2() & 6) ^ self.game.sprite(k).cel_flags(),
                );
            }
            self.game.set_sprite_graphics(k, G[i]);
            if G[i] != 3 {
                self.runtime.draw_single_large(self.game, k);
            } else {
                self.game.set_sprite_graphics(k, 8);
                self.sprite_draw_trinexx_rock_head(k, &info);
            }
        }
        self.game.cast_mut().temporary = self.game.sprite(k).animation_clock();
    }
    pub fn sprite_trinexx_check_damage_to_flashing_segment(&mut self, k: usize) {
        let x = self.sprite_x(k);
        let y = self.sprite_y(k);
        self.set_sprite_x(k, self.game.cast().x);
        self.set_sprite_y(k, self.game.cast().y);
        self.game.set_sprite_deflection_bits(k, 0x80);
        self.game.set_sprite_flags3(k, 0);
        let _ = self.body().sprite_check_damage_from_link(k) != 0;
        self.game.set_sprite_deflection_bits(k, 0x84);
        self.game.set_sprite_flags3(k, 0x40);
        self.set_sprite_x(k, x);
        self.set_sprite_y(k, y);
    }
    pub fn sprite_cb_trinexx_rock_head(&mut self, k: usize) {
        if self.game.boss_trinexx_ready() != 0 {
            self.sprite_trinexx_final_phase(k);
            return;
        }
        self.game.display_mut().visible_layers = 0x17;
        self.game.display_mut().blend_layers = 0;
        self.sprite_draw_trinexx_rock_head_and_body(k);
        self.mind().shelled_beast(k);
    }
    pub fn trinexx_wag_tail(&mut self, _k: usize) {
        self.mind().shell_wags(_k);
    }
    pub fn sprite_draw_trinexx_rock_head(&mut self, k: usize, _info: &PrepCelCoordsRet) {
        const D: [DrawPiece; 36] = [
            (-8, -8, 0x40c0, 2),
            (8, -8, 0x00c0, 2),
            (-8, 8, 0x40e0, 2),
            (8, 8, 0x00e0, 2),
            (-8, -8, 0x0000, 2),
            (8, -8, 0x0002, 2),
            (-8, 8, 0x0020, 2),
            (8, 8, 0x0022, 2),
            (-8, -8, 0x00c2, 2),
            (8, -8, 0x00c4, 2),
            (-8, 8, 0x80c2, 2),
            (8, 8, 0x80c4, 2),
            (-8, -8, 0x8020, 2),
            (8, -8, 0x8022, 2),
            (-8, 8, 0x8000, 2),
            (8, 8, 0x8002, 2),
            (-8, -8, 0xc0e0, 2),
            (8, -8, 0x80e0, 2),
            (-8, 8, 0xc0c0, 2),
            (8, 8, 0x80c0, 2),
            (-8, -8, 0xc022, 2),
            (8, -8, 0xc020, 2),
            (-8, 8, 0xc002, 2),
            (8, 8, 0xc000, 2),
            (-8, -8, 0x40c4, 2),
            (8, -8, 0x40c2, 2),
            (-8, 8, 0xc0c4, 2),
            (8, 8, 0xc0c2, 2),
            (-8, -8, 0x4002, 2),
            (8, -8, 0x4000, 2),
            (-8, 8, 0x4022, 2),
            (8, 8, 0x4020, 2),
            (-8, -8, 0x0026, 2),
            (8, -8, 0x4026, 2),
            (-8, 8, 0x8026, 2),
            (8, 8, 0xc026, 2),
        ];
        if (self.game.sprite(k).ai_state() as i8) >= 0 {
            self.game
                .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        }
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
    }
    pub fn sprite_draw_trinexx_rock_head_and_body(&mut self, k: usize) {
        if (self.game.sprite(k).head_direction() as i8) < 0 {
            return;
        }
        self.sprite_draw_trinexx_rock_head(k, &PrepCelCoordsRet::default());
        // C keeps drawing the body even if Sprite_DrawMultiple culls the head.
        // The prep call still fills `info` in that case.
        let info = self.runtime.last_draw_info();
        let ix = info.x as u8;
        let iy = info.y as u8;
        let mut flags = info.flags;
        flags &= !0x10;
        if self.game.sprite(k).ai_state() == 3 {
            const M: [u8; 8] = [0xfc, 0xe0, 0xc0, 0xa0, 0x80, 0x60, 0x40, 0x20];
            let xb = self
                .game
                .sprite(k)
                .scratch_a()
                .wrapping_sub(self.game.sprite(k).x_low());
            let yb = self
                .game
                .sprite(k)
                .scratch_c()
                .wrapping_sub(self.game.sprite(k).y_low());
            let base = crate::cel::current_index(self.game) + 4;
            for (entry, i) in (0..8).rev().enumerate() {
                let m = M[i];
                crate::cel::set_plain(
                    self.game,
                    base + entry,
                    ix.wrapping_add(trinexx_mult(xb, m)),
                    iy.wrapping_add(trinexx_mult(yb, m)),
                    0x28,
                    flags,
                    2,
                );
            }
            self.game.cast_mut().temporary = 0x30;
        }
        self.game.drawing_mut().cursor = 0x9f0;
        self.game.drawing_mut().size_cursor = 0xa9c;
        const XO: [i8; 16] = [0, 2, 3, 4, 4, 4, 3, 2, 0, -2, -3, -4, -4, -4, -3, -2];
        const YO: [i8; 16] = [-4, -4, -3, -2, 0, 2, 3, 4, 4, 4, 3, 2, 0, -2, -3, -4];
        let xb = self
            .game
            .sprite(k)
            .scratch_a()
            .wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
        let yb = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).y_high(),
        ])
        .wrapping_sub(self.game.camera().back_y);
        let xi = if self.game.sprite(k).velocity_x().wrapping_add(3) < 7 {
            0
        } else {
            self.game.sprite(k).subtype2() >> 2
        };
        let yi = self.game.sprite(k).subtype2() >> 2;
        for (entry, i) in (0..2).rev().enumerate() {
            let x = xb
                .wrapping_add(if i != 0 { 228 } else { 28 })
                .wrapping_add_signed(XO[((xi as usize) + (1 - i) * 8) & 15]);
            let y = (yb as u8)
                .wrapping_sub(8)
                .wrapping_add_signed(YO[((yi as usize) + i * 8) & 15]);
            let f = flags | if i == 0 { 0x40 } else { 0 };
            crate::cel::set_plain(self.game, 124 + entry * 2, x, y, 0xc, f, 2);
            crate::cel::set_plain(
                self.game,
                125 + entry * 2,
                x,
                y.wrapping_add(16),
                0x2a,
                f,
                2,
            );
        }
        const X: [i8; 35] = [
            0, 3, 9, 16, 24, 0, 2, 7, 13, 20, 0, 1, 4, 9, 15, 0, 0, 0, 0, 0, 0, -1, -4, -9, -15, 0,
            -2, -7, -13, -20, 0, -3, -9, -16, -24,
        ];
        const Y: [i8; 35] = [
            24, 32, 37, 37, 33, 24, 32, 39, 42, 44, 24, 32, 40, 47, 52, 24, 33, 42, 52, 61, 24, 32,
            40, 47, 52, 24, 32, 39, 42, 44, 24, 32, 37, 37, 33,
        ];
        const CH: [u8; 5] = [6, 0x28, 0x28, 0x2c, 0x2c];
        let g = self.game.boss_trinexx_bend() as usize;
        let tail = self.game.boss_trinexx_tail_phase();
        for (i, &character) in CH.iter().enumerate() {
            let j = g * 5 + i;
            crate::cel::set_helper0(
                self.game,
                91 + i,
                u16::from(xb).wrapping_add_signed(i16::from(X[j])),
                yb.wrapping_sub(Y[j] as u16)
                    .wrapping_sub(0x20)
                    .wrapping_add(tail),
                character,
                flags,
                2,
            );
        }
        self.game.cast_mut().counter = 0xff;
        if self.game.scene().step != 0 {
            let sprite_x = self.sprite_x(k);
            let sprite_y = self.sprite_y(k);
            let scroll_x = sprite_x.wrapping_sub(self.game.camera().back_x) as u8;
            let scroll_y = sprite_y.wrapping_sub(self.game.camera().back_y) as u8;
            for entry in 0..4usize {
                let index = 124 + entry;
                let mut cel = crate::cel::read(self.game, index);
                let x = sprite_x.wrapping_add((cel.x.wrapping_sub(scroll_x) as i8) as i16 as u16);
                let y = sprite_y.wrapping_add((cel.y.wrapping_sub(scroll_y) as i8) as i16 as u16);
                let size = 2 + u8::from(x.wrapping_sub(self.game.camera().back_x) >= 0x100);
                crate::cel::set_size(self.game, index, size);
                if y.wrapping_add(0x10).wrapping_sub(self.game.camera().back_y) >= 0x100 {
                    cel.y = 0xf0;
                    crate::cel::write(self.game, index, cel);
                }
            }
        }
    }
    pub fn sprite_sidenexx(&mut self, k: usize) {
        let ty = self.game.sprite(k).kind();
        self.mind()
            .neck_hangs(k, [-14, 13][ty.wrapping_sub(0xcc) as usize]);
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.trinexx_head_draw(k);
        self.mind().neck_head(k, &mut |mind, k, what| match what {
            Head::Breathes(x, y) => {
                let g = mind.host.garnish_spawn_sparkle(mind.game, k, x, y);
                if ty == 0xcc {
                    mind.game.set_garnish_kind(g, 0xe);
                }
            }
            Head::Exhales => Rulers::of(mind).sidenexx_exhale_danger(k),
            Head::Colors(hurt) => {
                mind.host
                    .trinexx_flash_shell_palette(mind.game, ty == 0xcd, hurt);
            }
        });
    }
    pub fn sidenexx_exhale_danger(&mut self, k: usize) {
        let ty = self.game.sprite(k).kind();
        if ty == 0xcd {
            for i in 0..2 {
                if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xcd) {
                    self.runtime.set_spawned_coordinates(self.game, j);
                    self.game
                        .set_sprite_scratch_c(j, if i != 0 { 1 } else { 254 });
                    self.runtime.sfx3_with_pan(self.game, k, 0x19);
                    self.game.set_sprite_ignore_projectile(j, 1);
                    self.game.set_sprite_scratch_e(j, 1);
                    self.game.set_sprite_velocity_y(j, 24);
                    self.game.set_sprite_flags2(j, 0);
                    self.game.set_sprite_flags3(j, 0x40);
                }
            }
            self.game.cast_mut().temporary = 1;
        } else if let Some(j) = self.runtime.spawn_dynamic(self.game, k, ty) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.runtime.sfx2_with_pan(self.game, k, 0x2a);
            self.game.set_sprite_ignore_projectile(j, 1);
            self.game.set_sprite_scratch_e(j, 1);
            self.game.set_sprite_velocity_y(j, 24);
            self.game.set_sprite_flags2(j, 0);
            self.game.set_sprite_flags3(j, 0x40);
        }
    }
    pub fn trinexx_head_draw(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
        self.game
            .set_sprite_x_high(k, self.game.sprite(k).scratch_b());
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).scratch_c());
        self.game
            .set_sprite_y_high(k, self.game.sprite(k).scratch_g());
        self.body().sprite_get_16_bit_coords(k);
        let Some((ix, iy, flags)) = self.runtime.prep_cel_or_double_ret(self.game, k) else {
            return;
        };
        let cel_base = crate::cel::current_index(self.game);
        let mut cel_entry = cel_base;
        let mut i = 0u8;
        loop {
            let j = i as usize + k * 9;
            let r6 = if k != 2 {
                0x100u16.wrapping_add(
                    (0u8.wrapping_sub(self.game.get_u8(at::ALT_SPRITE_TYPE + j))) as u16,
                )
            } else {
                self.game.get_u8(at::ALT_SPRITE_TYPE + j) as u16
            };
            let amp = self.game.get_u8(at::ALT_SPRITE_Y_HI + j);
            let dx = swing(r6, amp);
            let dy = swing(r6.wrapping_add(0x80), amp);
            self.game.work_mut().drawn_at[0] = dx as u8;
            self.game.work_mut().drawn_at[1] = dy as u8;
            if i == 0 {
                const X: [i8; 5] = [-8, 8, -8, 8, 0];
                const Y: [i8; 5] = [-8, -8, 8, 8, 2];
                const CH: [u8; 5] = [4, 4, 0x24, 0x24, 0xa];
                const FL: [u8; 5] = [0x40, 0, 0x40, 0, 0];
                for m in 0..5 {
                    let center_x = ix.wrapping_add(dx as u8);
                    let center_y = iy.wrapping_add(dy as u8);
                    at::put_low(center_x, &mut self.game.cast_mut().x);
                    at::put_low(center_y, &mut self.game.cast_mut().y);
                    let x = center_x.wrapping_add_signed(X[m]);
                    let y = center_y.wrapping_add_signed(Y[m]).wrapping_add(if m == 4 {
                        self.game.sprite(k).subtype()
                    } else {
                        0
                    });
                    crate::cel::set_plain(self.game, cel_entry, x, y, CH[m], flags | FL[m], 2);
                    cel_entry += 1;
                }
                self.set_sprite_x(
                    k,
                    u16::from_le_bytes([
                        self.game.sprite(k).scratch_a(),
                        self.game.sprite(k).scratch_b(),
                    ])
                    .wrapping_add_signed(dx as i16),
                );
                self.set_sprite_y(
                    k,
                    u16::from_le_bytes([
                        self.game.sprite(k).scratch_c(),
                        self.game.sprite(k).scratch_g(),
                    ])
                    .wrapping_add_signed(dy as i16),
                );
            } else {
                let x = ix.wrapping_add(dx as u8);
                let y = iy.wrapping_add(dy as u8);
                at::put_low(x, &mut self.game.cast_mut().x);
                at::put_low(y, &mut self.game.cast_mut().y);
                crate::cel::set_plain(self.game, cel_entry, x, y, 8, flags, 2);
                cel_entry += 1;
            }
            i = i.wrapping_add(1);
            if i == self.game.sprite(k).subtype2() {
                break;
            }
        }
        self.game.cast_mut().counter = i;
        self.game.cast_mut().temporary = i.wrapping_mul(4).wrapping_add(16);
        if self.game.scene().step != 0 {
            self.body().sprite_correct_cel_entries(k, 4, 2);
        }
    }
}
