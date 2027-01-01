//! Worms.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn sprite_initialized_segmented(&mut self, k: usize) {
        self.mind().trail_begins(k);
    }
    pub fn giant_moldorm_incremental_segment_explosion(&mut self, k: usize) {
        let d = self.game.sprite(k).aux4_delay();
        if self.game.sprite(k).state() == 9
            && d != 0
            && d < 80
            && d & 15 | self.game.scene().step | self.game.cast().are_paused == 0
        {
            self.game
                .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
            self.mind().bursts(k);
        }
    }
    pub fn sprite_draw_moldorm_head(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-8, -8, 0x0080, 2),
            (8, -8, 0x0082, 2),
            (-8, 8, 0x00a0, 2),
            (8, 8, 0x00a2, 2),
            (-8, -8, 0x4082, 2),
            (8, -8, 0x4080, 2),
            (-8, 8, 0x40a2, 2),
            (8, 8, 0x40a0, 2),
            (-6, -6, 0x0080, 2),
            (6, -6, 0x0082, 2),
            (-6, 6, 0x00a0, 2),
            (6, 6, 0x00a2, 2),
            (-6, -6, 0x4082, 2),
            (6, -6, 0x4080, 2),
            (-6, 6, 0x40a2, 2),
            (6, 6, 0x40a0, 2),
        ];
        let t = ((self.game.sprite(k).subtype2() >> 1 & 1) + (self.game.sprite(k).aux1_delay() & 2))
            as usize
            * 4;
        self.runtime.draw_multiple(self.game, k, &D[t..t + 4]);
    }

    pub fn sprite_draw_moldorm_segment_c(&mut self, k: usize) {
        self.game.set_sprite_graphics(k, 0);
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(0x10);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(4);
        self.runtime.giant_moldorm_draw_segment(self.game, k, 0x28);
    }

    pub fn moldorm_handle_tail(&mut self, k: usize) {
        self.sprite_draw_moldorm_tail(k);
        if self.game.sprite(k).aux2_delay() == 0 {
            self.game.set_sprite_scratch_a(k, 1);
            self.game.set_sprite_flags4(k, 0);
            self.game.set_sprite_deflection_bits(k, 0);
            let x = self.sprite_x(k);
            let y = self.sprite_y(k);
            self.set_sprite_x(k, self.game.cast().x);
            self.set_sprite_y(k, self.game.cast().y);
            let _ = self.body().sprite_check_damage_from_link(k) != 0;
            self.game.set_sprite_scratch_a(k, 0);
            self.game.set_sprite_flags4(k, 9);
            self.game.set_sprite_deflection_bits(k, 4);
            self.set_sprite_x(k, x);
            self.set_sprite_y(k, y);
        }
    }

    pub fn sprite_draw_moldorm_tail(&mut self, k: usize) {
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(4);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(1);
        self.game
            .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1));
        self.game.set_sprite_cel_flags(k, 13);
        self.runtime.giant_moldorm_draw_segment(self.game, k, 0x30);
    }

    pub fn sprite_draw_moldorm_eyeballs(&mut self, k: usize, info: &PrepCelCoordsRet) {
        const X: [i16; 16] = [
            16, 15, 12, 6, 0, -6, -12, -13, -16, -13, -12, -6, 0, 6, 12, 15,
        ];
        const Y: [i16; 16] = [
            0, 6, 12, 15, 16, 15, 12, 6, 0, -6, -12, -13, -16, -13, -12, -6,
        ];
        const CH: [u8; 16] = [
            0xaa, 0xaa, 0xa8, 0xa8, 0x8a, 0x8a, 0xa8, 0xa8, 0xaa, 0xaa, 0xa8, 0xa8, 0x8a, 0x8a,
            0xa8, 0xa8,
        ];
        const FL: [u8; 16] = [
            0, 0, 0, 0, 0x80, 0x80, 0x40, 0x40, 0x40, 0x40, 0xc0, 0xc0, 0, 0, 0x80, 0x80,
        ];
        let r7 = if self.game.sprite(k).scratch_f() != 0 {
            self.game.scene().frame
        } else {
            0
        };
        let mut r6 = self.game.sprite(k).scratch_d().wrapping_sub(1);
        let first = crate::cel::current_index(self.game);
        for offset in 0..2 {
            let p = (r6 & 15) as usize;
            let q = (r6.wrapping_add(r7) & 15) as usize;
            crate::cel::set_helper0(
                self.game,
                first + offset,
                info.x.wrapping_add_signed(X[p]),
                info.y.wrapping_add_signed(Y[p]),
                CH[q],
                info.flags | FL[q],
                2,
            );
            r6 = r6.wrapping_add(2);
        }
    }

    pub fn moldorm_draw(&mut self, k: usize) {
        const X: [i8; 16] = [11, 10, 9, 6, 3, 0, -2, -3, -4, -3, -2, 1, 4, 7, 9, 10];
        const Y: [i8; 16] = [4, 6, 9, 10, 11, 10, 9, 6, 3, 0, -2, -3, -4, -3, -2, 1];
        const CH: [u8; 3] = [0x5d, 0x62, 0x60];
        const XY: [i8; 3] = [4, 0, 0];
        const BIG: [u8; 3] = [0, 2, 2];
        const OFF: [u8; 3] = [21, 26, 0];
        let Some((_, _, flags)) = self.runtime.prep_cel_or_double_ret(self.game, k) else {
            return;
        };
        // The compact runtime return loses the high coordinate bits. C's
        // SetCelHelper0 needs them when the head straddles the screen edge.
        let x = u16::from_le_bytes([self.game.sprite(k).x_low(), self.game.sprite(k).x_high()])
            .wrapping_sub(self.game.camera().back_x);
        let y = u16::from_le_bytes([self.game.sprite(k).y_low(), self.game.sprite(k).y_high()])
            .wrapping_sub(self.game.camera().back_y)
            .wrapping_sub(u16::from(self.game.sprite(k).z()));
        let cel_entry = crate::cel::current_index(self.game);
        let mut base = self.game.sprite(k).scratch_d().wrapping_sub(1);
        for piece in 0..2 {
            crate::cel::set_helper0(
                self.game,
                cel_entry + piece,
                x.wrapping_add_signed(i16::from(X[(base & 15) as usize])),
                y.wrapping_add_signed(i16::from(Y[(base & 15) as usize])),
                0x4d,
                flags,
                0,
            );
            base = base.wrapping_add(2);
        }
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(8);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(2);
        let j = (self.game.sprite(k).subtype2() & 0x1f) as usize + k * 32;
        trails::WORMS.keep_sprite(self.game, j, k);
        for (piece, i) in (0..3).rev().enumerate() {
            let j = (self.game.sprite(k).subtype2().wrapping_add(OFF[i]) & 0x1f) as usize + k * 32;
            let (x, y) = trails::WORMS.spot(self.game, j);
            let xx = x
                .wrapping_sub(self.game.camera().back_x)
                .wrapping_add_signed(XY[i] as i16);
            let yy = y
                .wrapping_sub(self.game.camera().back_y)
                .wrapping_add_signed(XY[i] as i16);
            crate::cel::set_helper0(
                self.game,
                cel_entry + 2 + piece,
                xx,
                yy,
                CH[i],
                flags,
                BIG[i],
            );
        }
    }

    pub fn giant_moldorm_draw(&mut self, k: usize) {
        let Some((x, y, flags)) = self.runtime.prep_cel_or_double_ret_wide(self.game, k) else {
            return;
        };
        let info = PrepCelCoordsRet { x, y, r4: 0, flags };
        self.game.set_sprite_cel_flags(k, 11);
        self.sprite_draw_moldorm_eyeballs(k, &info);
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(8);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(2);
        let j = (self.game.sprite(k).subtype2() & 0x7f) as usize;
        trails::WORMS.keep_sprite(self.game, j, k);
        self.sprite_draw_moldorm_head(k);
        if self.game.sprite(k).scratch_b() < 4 {
            self.runtime.giant_moldorm_draw_segment_ab(self.game, k, 16);
            if self.game.sprite(k).scratch_b() < 3 {
                self.runtime.giant_moldorm_draw_segment_ab(self.game, k, 28);
                if self.game.sprite(k).scratch_b() < 2 {
                    self.sprite_draw_moldorm_segment_c(k);
                    if self.game.sprite(k).scratch_b() == 0 {
                        self.moldorm_handle_tail(k);
                    }
                }
            }
        }
        self.giant_moldorm_incremental_segment_explosion(k);
        self.body().sprite_get_16_bit_coords(k);
    }
}
