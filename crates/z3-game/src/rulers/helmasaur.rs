//! The masked beast.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn helmasaur_king_initialize(&mut self, k: usize) {
        self.mind().beast_begins(k);
    }
    pub fn helmasaur_king_reinitialize(&mut self, k: usize) {
        self.mind().beast_legs(k);
    }

    pub fn helmasaur_fireball_tri_split(&mut self, k: usize) {
        self.mind().splits_in_three(k);
    }
    pub fn helmasaur_fireball_quad_split(&mut self, k: usize) {
        self.mind().splits_in_four(k);
    }

    pub fn sprite_draw_king_helmasaur_body(&mut self, k: usize, _info: &PrepCelCoordsRet) {
        const D: [DrawPiece; 19] = [
            (-24, -32, 0x0b80, 2),
            (-8, -32, 0x0b82, 2),
            (8, -32, 0x4b82, 2),
            (24, -32, 0x4b80, 2),
            (-24, -16, 0x0b84, 2),
            (-8, -16, 0x0b86, 2),
            (8, -16, 0x4b86, 2),
            (24, -16, 0x4b84, 2),
            (-24, 0, 0x0b88, 2),
            (-8, 0, 0x0b8a, 2),
            (8, 0, 0x4b8a, 2),
            (24, 0, 0x4b88, 2),
            (-24, 16, 0x0b8c, 2),
            (-8, 16, 0x0b8e, 2),
            (8, 16, 0x4b8e, 2),
            (24, 16, 0x4b8c, 2),
            (-8, 32, 0x0ba0, 2),
            (8, 32, 0x4ba0, 2),
            (0, -40, 0x0bac, 2),
        ];
        self.runtime.draw_multiple(self.game, k, &D);
    }
    pub fn sprite_draw_king_helmasaur_mouth(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const Y: [u8; 32] = [
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9,
            8, 7, 6, 5, 4, 3, 2, 1,
        ];
        let d = self.game.sprite(k).aux2_delay();
        if d == 0 {
            return;
        }
        self.body().cel_allocate_from_region_b(4);
        crate::cel::set_plain(
            self.game,
            crate::cel::current_index(self.game),
            info.x as u8,
            (info.y as u8)
                .wrapping_add(Y[(d >> 2) as usize])
                .wrapping_add(0x13),
            0xaa,
            info.flags ^ 0xb,
            2,
        );
    }

    pub fn helmasaur_king_swing_tail(&mut self, k: usize) {
        self.mind().tail_swings(k);
    }

    pub fn helmasaur_king_draw(&mut self, k: usize) {
        self.game.drawing_mut().cursor = 0x89c;
        self.game.drawing_mut().size_cursor = 0xa47;
        let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret(self.game, k) else {
            return;
        };
        let info = PrepCelCoordsRet {
            x: x.into(),
            y: y.into(),
            r4: 0,
            flags,
        };
        self.king_helmasaur_operate_tail(k, &info);
        self.sprite_draw_king_helmasaur_eyes(k, &info);
        self.king_helmasaur_mask(k, &info);
        self.sprite_draw_king_helmasaur_body(k, &info);
        self.sprite_draw_king_helmasaur_legs(k, &info);
        self.sprite_draw_king_helmasaur_mouth(k, &info);
    }

    pub fn sprite_draw_king_helmasaur_eyes(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const X: [i8; 2] = [-3, 11];
        const CH: [u8; 8] = [0xce, 0xcf, 0xde, 0xde, 0xde, 0xde, 0xcf, 0xce];
        const FL: [u8; 2] = [0x3b, 0x7b];
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(0x40);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(0x10);
        let j = (self.game.boss_helmasaur_animation_clock() >> 2 & 7) as usize;
        let first = crate::cel::current_index(self.game);
        for i in (0..2).rev() {
            crate::cel::set_plain(
                self.game,
                first + (1 - i),
                info.x.wrapping_add_signed(X[i] as i16) as u8,
                info.y.wrapping_add(0x14) as u8,
                CH[j],
                FL[i],
                0,
            );
        }
        if self.game.scene().step != 0 {
            self.helmasaur_correct_cel_entries(k, 1, 0);
        }
    }

    pub fn king_helmasaur_mask(&mut self, k: usize, _info: &PrepCelCoordsRet) {
        const D: [DrawPiece; 24] = [
            (-16, -5, 0x0dae, 2),
            (0, -5, 0x0dc0, 2),
            (16, -5, 0x4dae, 2),
            (-16, 11, 0x0dc2, 2),
            (0, 11, 0x0dc4, 2),
            (16, 11, 0x4dc2, 2),
            (-8, 27, 0x0dc6, 2),
            (8, 27, 0x4dc6, 2),
            (-16, -5, 0x0dae, 2),
            (0, -5, 0x0dc0, 2),
            (16, -5, 0x4dae, 2),
            (-16, 11, 0x0dc8, 2),
            (0, 11, 0x0dc4, 2),
            (16, 11, 0x4dc2, 2),
            (-8, 27, 0x0dc6, 2),
            (8, 27, 0x4dc6, 2),
            (-16, -5, 0x0dae, 2),
            (0, -5, 0x0dc0, 2),
            (16, -5, 0x4dae, 2),
            (-16, 11, 0x0dc8, 2),
            (0, 11, 0x0dc4, 2),
            (16, 11, 0x4dc8, 2),
            (-8, 27, 0x0dc6, 2),
            (8, 27, 0x4dc6, 2),
        ];
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(8);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(2);
        let c = self.game.sprite(k).scratch_c();
        if c >= 3 {
            return;
        }
        let i = c as usize * 8;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 8]);
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(0x20);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(8);
    }

    pub fn sprite_draw_king_helmasaur_legs(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const X: [i8; 4] = [-28, -28, 28, 28];
        const Y: [i8; 4] = [-28, 4, -28, 4];
        const CH: [u8; 4] = [0xa2, 0xa6, 0xa2, 0xa6];
        const FL: [u8; 4] = [0xb, 0xb, 0x4b, 0x4b];
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(76);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(19);
        let first = crate::cel::current_index(self.game);
        for i in (0..4).rev() {
            let x = info.x.wrapping_add_signed(X[i] as i16) as u8;
            let y = info
                .y
                .wrapping_add_signed(Y[i] as i16)
                .wrapping_add(self.game.boss_helmasaur_leg_frame(i) as u16)
                as u8;
            let f = FL[i] ^ info.flags;
            let entry = first + 2 * (3 - i);
            crate::cel::set_plain(self.game, entry, x, y, CH[i], f, 2);
            crate::cel::set_plain(self.game, entry + 1, x, y.wrapping_add(16), CH[i] + 2, f, 2);
        }
        self.game.cast_mut().counter = 0xff;
        if self.game.scene().step != 0 {
            self.helmasaur_correct_cel_entries(k, 7, 2);
        }
    }

    pub(super) fn helmasaur_correct_cel_entries(&mut self, k: usize, last: usize, size: u8) {
        let first = crate::cel::current_index(self.game);
        let first_size = crate::cel::current_size_index(self.game);
        let sprite_x =
            u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
        let sprite_y =
            u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
        let scroll_x = sprite_x.wrapping_sub(self.game.camera().back_x) as u8;
        let scroll_y = sprite_y.wrapping_sub(self.game.camera().back_y) as u8;
        for offset in 0..=last {
            let piece = crate::cel::read(self.game, first + offset);
            let x = sprite_x.wrapping_add((piece.x.wrapping_sub(scroll_x) as i8) as i16 as u16);
            let y = sprite_y.wrapping_add((piece.y.wrapping_sub(scroll_y) as i8) as i16 as u16);
            let size =
                size.wrapping_add(u8::from(x.wrapping_sub(self.game.camera().back_x) >= 0x100));
            crate::cel::set_size(self.game, first_size + offset, size);
            if y.wrapping_add(0x10).wrapping_sub(self.game.camera().back_y) >= 0x100 {
                crate::cel::change(self.game, first + offset, |piece| piece.y = 0xf0);
            }
        }
    }

    pub fn king_helmasaur_operate_tail(&mut self, k: usize, info: &PrepCelCoordsRet) {
        self.mind().tail_bends(k);
        let start = self.game.boss_helmasaur_next_tail();
        let cel_ptr = self.game.drawing().cursor;
        let first_size = crate::cel::current_size_index(self.game);
        for i in start..16 {
            let entry = crate::cel::index_of(cel_ptr) + usize::from(i - start);
            crate::cel::set_plain(
                self.game,
                entry,
                info.x
                    .wrapping_add(self.game.boss_helmasaur_tail_x(i as usize) as u16)
                    as u8,
                info.y
                    .wrapping_add(self.game.boss_helmasaur_tail_y(i as usize) as u16)
                    as u8,
                if i == start { 0xe4 } else { 0xac },
                info.flags ^ 0x1b,
                2,
            );
        }
        // The C draw loop writes through a local cel pointer. It leaves the
        // global cursors at the tail's start for the following correction and
        // the eyes, mask, body and legs that use fixed offsets from it.
        let sprite_x =
            u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()]);
        let sprite_y =
            u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()]);
        let scroll_x = sprite_x.wrapping_sub(self.game.camera().back_x) as u8;
        let scroll_y = sprite_y.wrapping_sub(self.game.camera().back_y) as u8;
        for offset in 0..=16usize {
            let entry = crate::cel::index_of(cel_ptr) + offset;
            let piece = crate::cel::read(self.game, entry);
            let x = sprite_x.wrapping_add((piece.x.wrapping_sub(scroll_x) as i8) as i16 as u16);
            let y = sprite_y.wrapping_add((piece.y.wrapping_sub(scroll_y) as i8) as i16 as u16);
            let ext = 2u8;
            let size =
                ext.wrapping_add(u8::from(x.wrapping_sub(self.game.camera().back_x) >= 0x100));
            crate::cel::set_size(self.game, first_size + offset, size);
            if y.wrapping_add(0x10).wrapping_sub(self.game.camera().back_y) >= 0x100 {
                crate::cel::change(self.game, entry, |piece| piece.y = 0xf0);
            }
        }
        self.game.cast_mut().counter = 16;
    }

    pub fn king_helmasaur_check_bomb_damage(&mut self, k: usize, j: usize) {
        if self.runtime.helmasaur_bomb_overlap(self.game, k, j) {
            self.game
                .set_ancilla_x_velocity(j, 0u8.wrapping_sub(self.game.ancilla(j).x_velocity()));
            self.game.set_ancilla_y_velocity(
                j,
                ((0i8.wrapping_sub(self.game.ancilla(j).y_velocity() as i8)) >> 1) as u8,
            );
            self.game.set_sprite_aux4_delay(k, 32);
            self.game.spark_mut().step = 5;
            self.game.spark_mut().x = self.game.ancilla(j).x_low();
            self.game.spark_mut().y = self
                .game
                .ancilla(j)
                .y_low()
                .wrapping_sub(self.game.ancilla(j).height());
            self.game.sounds_mut().effect_a = 5;
        }
    }
    pub fn sprite_92_helmasaur_king(&mut self, k: usize) {
        if (self.game.sprite(k).scratch_c() as i8) < 0 {
            if self.game.sprite(k).main_delay() == 1 {
                self.game.set_sprite_state(k, 0);
            }
            self.runtime.draw_single_large(self.game, k);
            self.mind().flying_piece(k);
            return;
        }
        if self.game.sprite(k).scratch_c() < 3 {
            self.game
                .set_sprite_object_priority(k, self.game.sprite(k).object_priority() & !0xe);
            self.game.set_sprite_flags(k, 0xa);
        } else {
            self.game.set_sprite_flags4(k, 0x1f);
            self.game.set_sprite_flags(k, 2);
        }
        self.helmasaur_king_draw(k);
        self.mind().masked_beast(k, 0x70);
    }
}
