//! Draws characters that other files run.

use super::*;

impl<R: CreaturesRuntime> Creatures<'_, '_, R> {
    pub fn crystal_maiden_draw(&mut self, k: usize) {
        const TRANSFER: [u8; 16] = [
            0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40,
            0x60,
        ];
        const D: [(i8, i8, u16, u8); 16] = [
            (1, -7, 0x0120, 2),
            (1, 3, 0x0122, 2),
            (1, -7, 0x0120, 2),
            (1, 3, 0x4122, 2),
            (1, -7, 0x0120, 2),
            (1, 3, 0x0122, 2),
            (1, -7, 0x0120, 2),
            (1, 3, 0x4122, 2),
            (1, -7, 0x0120, 2),
            (1, 3, 0x0122, 2),
            (1, -7, 0x0120, 2),
            (1, 3, 0x0122, 2),
            (1, -7, 0x4120, 2),
            (1, 3, 0x4122, 2),
            (1, -7, 0x4120, 2),
            (1, 3, 0x4122, 2),
        ];
        let j = usize::from(self.game.sprite(k).scratch_d()) * 2
            + usize::from(self.game.sprite(k).graphics());
        at::put_low(
            TRANSFER[j * 2],
            &mut self.game.motion_mut().companion_picture,
        );
        at::put_low(
            TRANSFER[j * 2 + 1],
            &mut self.game.motion_mut().companion_picture_below,
        );
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[j * 2..j * 2 + 2]);
    }

    pub fn priest_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 20] = [
            (0, -8, 0x0e20, 2),
            (0, 0, 0x0e26, 2),
            (0, -8, 0x0e20, 2),
            (0, 0, 0x4e26, 2),
            (0, -8, 0x0e0e, 2),
            (0, 0, 0x0e24, 2),
            (0, -8, 0x0e0e, 2),
            (0, 0, 0x0e24, 2),
            (0, -8, 0x0e22, 2),
            (0, 0, 0x0e28, 2),
            (0, -8, 0x0e22, 2),
            (0, 0, 0x0e2a, 2),
            (0, -8, 0x4e22, 2),
            (0, 0, 0x4e28, 2),
            (0, -8, 0x4e22, 2),
            (0, 0, 0x4e2a, 2),
            (-7, 1, 0x0e0a, 2),
            (3, 3, 0x0e0c, 2),
            (-7, 1, 0x0e0a, 2),
            (3, 3, 0x0e0c, 2),
        ];
        let j = usize::from(self.game.sprite(k).scratch_d()) * 2
            + usize::from(self.game.sprite(k).graphics());
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[j * 2..j * 2 + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn bomber_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 22] = [
            (0, 0, 0x40c6, 2),
            (0, 0, 0x40c6, 2),
            (0, 0, 0x40c4, 2),
            (0, 0, 0x40c4, 2),
            (0, 0, 0x00c6, 2),
            (0, 0, 0x00c6, 2),
            (0, 0, 0x00c4, 2),
            (0, 0, 0x00c4, 2),
            (-8, 0, 0x00c0, 2),
            (8, 0, 0x40c0, 2),
            (-8, 0, 0x00c2, 2),
            (8, 0, 0x40c2, 2),
            (-8, 0, 0x00e0, 2),
            (8, 0, 0x40e0, 2),
            (-8, 0, 0x00e2, 2),
            (8, 0, 0x40e2, 2),
            (-8, 0, 0x00e4, 2),
            (8, 0, 0x40e4, 2),
            (0, 0, 0x40e6, 2),
            (0, 0, 0x40e6, 2),
            (0, 0, 0x00e6, 2),
            (0, 0, 0x00e6, 2),
        ];
        let g = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime.draw_multiple(self.game, k, &D[g..g + 2]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn sprite_draw_zirro_bomb(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 15] = [
            (-11, 0, 0x019b, 0),
            (0, -8, 0xc19b, 0),
            (6, 6, 0x419b, 0),
            (-15, -6, 0x018a, 2),
            (-4, -14, 0x018a, 2),
            (2, 0, 0x018a, 2),
            (-15, -6, 0x0186, 2),
            (-4, -14, 0x0186, 2),
            (2, 0, 0x0186, 2),
            (-4, -4, 0x0186, 2),
            (-4, -4, 0x0186, 2),
            (-4, -4, 0x0186, 2),
            (-4, -4, 0x01aa, 2),
            (-4, -4, 0x01aa, 2),
            (-4, -4, 0x01aa, 2),
        ];
        let delay = self.game.sprite(k).main_delay();
        if delay == 0 {
            self.game.set_sprite_state(k, 0);
        }
        let start = usize::from(delay >> 2) * 3;
        self.runtime
            .draw_multiple(self.game, k, &D[start..start + 3]);
    }

    pub fn drinking_guy_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 6] = [
            (8, 2, 0x00ae, 0),
            (0, -9, 0x0822, 2),
            (0, 0, 0x0006, 2),
            (7, 0, 0x00af, 0),
            (0, -9, 0x0822, 2),
            (0, 0, 0x0006, 2),
        ];
        let g = usize::from(self.game.sprite(k).graphics()) * 3;
        self.runtime
            .draw_multiple_player_deferred(self.game, k, &D[g..g + 3]);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn movable_mantle_draw(&mut self, k: usize) {
        const X: [u8; 6] = [0, 16, 32, 0, 16, 32];
        const Y: [u8; 6] = [0, 0, 0, 16, 16, 16];
        const CH: [u8; 6] = [0xc, 0xe, 0xc, 0x2c, 0x2e, 0x2c];
        const FL: [u8; 6] = [0x31, 0x31, 0x71, 0x31, 0x31, 0x71];
        self.body().cel_allocate_from_region_b(0x20);
        let Some((x, y, _)) = self.runtime.prep_cel_with_flags(self.game, k) else {
            return;
        };
        // The C routine writes six tiles at the allocated cel pointer without
        // advancing it, then corrects their extended bits and clips their Y.
        let first = crate::cel::current_index(self.game);
        for (offset, i) in (0..6).rev().enumerate() {
            crate::cel::write(
                self.game,
                first + offset,
                z3_engine::drawing::cel::CelEnt {
                    x: x.wrapping_add(X[i]),
                    y: y.wrapping_add(Y[i]),
                    charnum: CH[i],
                    flags: FL[i],
                },
            );
        }
        self.body().sprite_correct_cel_entries(k, 5, 2);
    }

    pub fn mothula_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 24] = [
            (-24, -8, 0x0080, 2),
            (-8, -8, 0x0082, 2),
            (8, -8, 0x4082, 2),
            (24, -8, 0x4080, 2),
            (-24, 8, 0x00a0, 2),
            (-8, 8, 0x00a2, 2),
            (8, 8, 0x40a2, 2),
            (24, 8, 0x40a0, 2),
            (-24, -8, 0x0084, 2),
            (-8, -8, 0x0086, 2),
            (8, -8, 0x4086, 2),
            (24, -8, 0x4084, 2),
            (-24, 8, 0x00a4, 2),
            (-8, 8, 0x00a6, 2),
            (8, 8, 0x40a6, 2),
            (24, 8, 0x40a4, 2),
            (-8, -8, 0x0088, 2),
            (-8, -8, 0x0088, 2),
            (8, -8, 0x4088, 2),
            (8, -8, 0x4088, 2),
            (-8, 8, 0x00a8, 2),
            (-8, 8, 0x00a8, 2),
            (8, 8, 0x40a8, 2),
            (8, 8, 0x40a8, 2),
        ];
        const X: [i8; 27] = [
            0, 3, 6, 9, 12, -3, -6, -9, -12, 0, 2, 4, 6, 8, -2, -4, -6, -8, 0, 1, 2, 3, 4, -1, -2,
            -3, -4,
        ];
        // Mothula owns a fixed cel region. Sprite_DrawMultiple and the wing
        // pieces use local pointers, leaving the global pointer at 0x920.
        self.game.drawing_mut().cursor = 0x920;
        self.game.drawing_mut().size_cursor = 0xa68;
        let g = usize::from(self.game.sprite(k).graphics());
        self.runtime
            .draw_multiple(self.game, k, &D[g * 8..g * 8 + 8]);
        if self.game.sprite(k).pause() != 0 {
            return;
        }
        let Some((x, y, _flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let z = u16::from(self.game.sprite(k).z());
        let yy = y.wrapping_add(z).wrapping_add(16);
        for (offset, i) in (0..9).rev().enumerate() {
            crate::cel::set_helper0(
                self.game,
                (0x920 - 0x800) / 4 + 10 + offset,
                x.wrapping_add_signed(i16::from(X[g * 9 + i])),
                yy,
                0x6c,
                0x24,
                2,
            );
        }
    }

    pub fn pikit_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 8] = [
            (0, 0, 0x00c8, 2),
            (0, 0, 0x00c8, 2),
            (0, 0, 0x00ca, 2),
            (0, 0, 0x00ca, 2),
            (-8, 0, 0x00cc, 2),
            (8, 0, 0x40cc, 2),
            (-8, 0, 0x00ce, 2),
            (8, 0, 0x40ce, 2),
        ];
        let Some((x, y, flags)) = self.runtime.prep_cel_with_flags(self.game, k) else {
            return;
        };
        let cel_ptr = self.game.drawing().cursor;
        let cel_ext_ptr = self.game.drawing().size_cursor;
        self.sprite_draw_pikit_tongue_at(k, x, y, flags);
        let piece = crate::cel::read(self.game, crate::cel::index_of(cel_ptr));
        self.game.cast_mut().counter = piece.x;
        self.game.cast_mut().temporary = piece.y;
        self.game.drawing_mut().cursor = cel_ptr.wrapping_add(24);
        self.game.drawing_mut().size_cursor = cel_ext_ptr.wrapping_add(6);
        let g = usize::from(self.game.sprite(k).graphics()) * 2;
        self.runtime.draw_multiple(self.game, k, &D[g..g + 2]);
        let f = self.game.sprite(k).flags2();
        self.game.set_sprite_flags2(k, f.wrapping_sub(6));
        self.runtime.draw_shadow(self.game, k);
        self.game.set_sprite_flags2(k, f);
        self.sprite_draw_pikit_loot(k);
    }

    pub fn sprite_draw_pikit_tongue(&mut self, k: usize) {
        let Some((x, y, flags)) = self.runtime.prep_cel_with_flags(self.game, k) else {
            return;
        };
        self.sprite_draw_pikit_tongue_at(k, x, y, flags);
    }

    pub(super) fn sprite_draw_pikit_tongue_at(&mut self, k: usize, x: u8, y: u8, flags: u8) {
        const M: [u8; 4] = [0x33, 0x66, 0x99, 0xcc];
        const CH: [u8; 8] = [0xee, 0xfd, 0xed, 0xfd, 0xee, 0xfd, 0xed, 0xfd];
        const FL: [u8; 8] = [0, 0, 0, 0x40, 0x40, 0xc0, 0x80, 0x80];
        if self.game.sprite(k).ai_state() != 2 || self.game.sprite(k).pause() != 0 {
            return;
        }
        let cel_ptr = self.game.drawing().cursor;
        let cel_ext_ptr = self.game.drawing().size_cursor;
        let x = x.wrapping_add(4);
        let y = y.wrapping_add(3);
        let a = self.game.sprite(k).scratch_a() as i8;
        let b = self.game.sprite(k).scratch_b() as i8;
        self.runtime.emit_cel_sized(
            self.game,
            k,
            (
                x.wrapping_add(a as u8),
                y.wrapping_add(b as u8),
                0xfe,
                flags,
                0,
            ),
        );
        for i in (0..4).rev() {
            let ox = (i16::from(a) * i16::from(M[i]) / 256) as i8;
            let oy = (i16::from(b) * i16::from(M[i]) / 256) as i8;
            let g = usize::from(self.game.sprite(k).scratch_d());
            self.runtime.emit_cel_sized(
                self.game,
                k,
                (
                    x.wrapping_add(ox as u8),
                    y.wrapping_add(oy as u8),
                    CH[g],
                    FL[g] | flags,
                    0,
                ),
            );
        }
        self.runtime
            .emit_cel_sized(self.game, k, (x, y, 0xfe, flags, 0));
        self.game.drawing_mut().cursor = cel_ptr;
        self.game.drawing_mut().size_cursor = cel_ext_ptr;
        self.body().sprite_correct_cel_entries(k, 5, 0);
    }

    pub fn sprite_draw_pikit_loot(&mut self, k: usize) {
        const X: [i8; 20] = [
            -4, 4, -4, 4, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, -4, 4, -4, 4,
        ];
        const Y: [i8; 20] = [
            -4, -4, 4, 4, -4, -4, 4, 4, -4, -4, 4, 4, -4, -4, 4, 4, -4, -4, 4, 4,
        ];
        const CH: [u8; 20] = [
            0x6e, 0x6f, 0x7e, 0x7f, 0x63, 0x7c, 0x73, 0x7c, 0xb, 0x7c, 0x1b, 0x7c, 0xec, 0xf9,
            0xfc, 0xf9, 0xea, 0xeb, 0xfa, 0xfb,
        ];
        const FL: [u8; 5] = [0x24, 0x24, 0x28, 0x29, 0x2f];
        let raw = self.game.sprite(k).scratch_g();
        if raw == 0 {
            return;
        }
        let mut g = usize::from(raw - 1);
        if g == 3 {
            g = usize::from(self.game.sprite(k).subtype()) + 2;
        }
        self.body().cel_allocate_from_region_c(0x10);
        let cel_ptr = self.game.drawing().cursor;
        let cel_ext_ptr = self.game.drawing().size_cursor;
        let x = self.game.cast().counter;
        let y = self.game.cast().temporary;
        for i in (0..4).rev() {
            let j = g * 4 + i;
            self.runtime.emit_cel_sized(
                self.game,
                k,
                (
                    x.wrapping_add(X[j] as u8),
                    y.wrapping_add(Y[j] as u8),
                    CH[j],
                    FL[g],
                    0,
                ),
            );
        }
        self.game.drawing_mut().cursor = cel_ptr;
        self.game.drawing_mut().size_cursor = cel_ext_ptr;
        self.body().sprite_correct_cel_entries(k, 3, 0);
    }

    pub fn archery_game_guy_draw(&mut self, k: usize) {
        const X: [i8; 15] = [0, 0, 0, 0, 0, -5, 0, -1, -1, 0, 0, 0, 0, 1, 1];
        const Y: [i8; 15] = [
            0, -10, -10, 0, -10, -3, 0, -10, -10, 0, -10, -10, 0, -10, -10,
        ];
        const CH: [u8; 15] = [0x26, 6, 6, 8, 6, 0x3a, 0x26, 6, 6, 0x26, 6, 6, 0x26, 6, 6];
        const FL: [u8; 15] = [8, 6, 6, 8, 6, 8, 8, 6, 6, 8, 6, 6, 8, 6, 6];
        const SIZE: [u8; 15] = [2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2];
        self.body().cel_allocate_defer_to_player(k);
        // Drawn even where it cannot be seen, and without moving the drawing
        // position, which the shadow starts from again.
        let flags = self.game.sprite(k).cel_flags() ^ self.game.sprite(k).object_priority();
        let _ = self.runtime.prep_cel_with_flags(self.game, k);
        let x = self.game.work().first as u8;
        let y = self.game.work().second as u8;
        let g = usize::from(self.game.sprite(k).graphics());
        let first = crate::cel::current_index(self.game);
        for (offset, i) in (0..3).rev().enumerate() {
            let j = g * 3 + i;
            crate::cel::set_plain(
                self.game,
                first + offset,
                x.wrapping_add(X[j] as u8),
                y.wrapping_add(Y[j] as u8),
                CH[j],
                FL[j] | flags,
                SIZE[j],
            );
        }
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn kholdstare_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 16] = [
            (-8, -8, 0x0080, 2),
            (8, -8, 0x0082, 2),
            (-8, 8, 0x00a0, 2),
            (8, 8, 0x00a2, 2),
            (-7, -7, 0x0080, 2),
            (7, -7, 0x0082, 2),
            (-7, 7, 0x00a0, 2),
            (7, 7, 0x00a2, 2),
            (-7, -7, 0x0084, 2),
            (7, -7, 0x0086, 2),
            (-7, 7, 0x00a4, 2),
            (7, 7, 0x00a6, 2),
            (-8, -8, 0x0084, 2),
            (8, -8, 0x0086, 2),
            (-8, 8, 0x00a4, 2),
            (8, 8, 0x00a6, 2),
        ];
        const X: [i8; 16] = [8, 7, 4, 2, 0, -2, -4, -7, -8, -7, -4, -2, 0, 2, 4, 7];
        const Y: [i8; 16] = [0, 2, 4, 7, 8, 7, 4, 2, 0, -2, -4, -7, -8, -7, -4, -2];
        const CH: [u8; 16] = [
            0xac, 0xac, 0xaa, 0x8c, 0x8c, 0x8c, 0xaa, 0xac, 0xac, 0xaa, 0xaa, 0x8c, 0x8c, 0x8c,
            0xaa, 0xac,
        ];
        const FL: [u8; 16] = [
            0x40, 0x40, 0x40, 0, 0, 0, 0, 0, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0xc0, 0xc0,
        ];
        let Some((x, y, flags)) = self.runtime.prep_cel_with_flags_wide(self.game, k) else {
            return;
        };
        let a = usize::from(self.game.sprite(k).scratch_a());
        crate::cel::set_helper0(
            self.game,
            crate::cel::current_index(self.game),
            x.wrapping_add_signed(i16::from(X[a])),
            y.wrapping_add_signed(i16::from(Y[a])),
            CH[a],
            FL[a] | flags,
            2,
        );
        for (pointer, step) in [(at::CEL_CUR_PTR, 4), (at::CEL_EXT_CUR_PTR, 1)] {
            let next = self.game.get_u16(pointer).wrapping_add(step);
            self.game.set_u16(pointer, next);
        }
        let g = usize::from(self.game.sprite(k).graphics()) * 4;
        self.runtime.draw_multiple(self.game, k, &D[g..g + 4]);
    }

    pub fn wizzbeam_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 8] = [
            (0, -4, 0x00c5, 0),
            (0, 4, 0x80c5, 0),
            (0, -4, 0x40c5, 0),
            (0, 4, 0xc0c5, 0),
            (-4, 0, 0x40d2, 0),
            (4, 0, 0x00d2, 0),
            (-4, 0, 0xc0d2, 0),
            (4, 0, 0x80d2, 0),
        ];
        let d = usize::from(self.game.sprite(k).scratch_d()) * 2;
        self.runtime.draw_multiple(self.game, k, &D[d..d + 2]);
    }

    pub fn wizzrobe_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 24] = [
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x0088, 2),
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x0086, 2),
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x008c, 2),
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x008a, 2),
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x408c, 2),
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x408a, 2),
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x00a4, 2),
            (0, -8, 0x00b2, 0),
            (8, -8, 0x00b3, 0),
            (0, 0, 0x008e, 2),
        ];
        let s = usize::from(self.game.sprite(k).graphics()) * 3;
        self.runtime.draw_multiple(self.game, k, &D[s..s + 3]);
    }

    pub fn freezor_draw(&mut self, k: usize) {
        const D0: [(i8, i8, u16, u8); 28] = [
            (-8, 0, 0x00a6, 2),
            (8, 0, 0x40a6, 2),
            (-8, 0, 0x00a6, 2),
            (8, 0, 0x40a6, 2),
            (-8, 0, 0x00a6, 2),
            (8, 0, 0x40a6, 2),
            (0, 11, 0x00ab, 0),
            (8, 11, 0x40ab, 0),
            (-8, 0, 0x00ac, 2),
            (8, 0, 0x40a8, 2),
            (0, 11, 0x00ba, 0),
            (8, 11, 0x00bb, 0),
            (-8, 0, 0x00a8, 2),
            (8, 0, 0x40ac, 2),
            (0, 11, 0x40bb, 0),
            (8, 11, 0x40ba, 0),
            (0, 2, 0x00ae, 0),
            (8, 2, 0x40ae, 0),
            (0, 10, 0x00be, 0),
            (8, 10, 0x40be, 0),
            (0, 4, 0x00af, 0),
            (8, 4, 0x40af, 0),
            (0, 12, 0x00bf, 0),
            (8, 12, 0x40bf, 0),
            (0, 8, 0x00aa, 0),
            (8, 8, 0x40aa, 0),
            (0, 8, 0x00aa, 0),
            (8, 8, 0x40aa, 0),
        ];
        const D1: [(i8, i8, u16, u8); 8] = [
            (0, 0, 0x00ae, 0),
            (8, 0, 0x40ae, 0),
            (0, 8, 0x00be, 0),
            (8, 8, 0x40be, 0),
            (-2, 0, 0x00ae, 0),
            (10, 0, 0x40ae, 0),
            (-2, 8, 0x00be, 0),
            (10, 8, 0x40be, 0),
        ];
        let g = usize::from(self.game.sprite(k).graphics());
        if g != 7 {
            self.runtime
                .draw_multiple(self.game, k, &D0[g * 4..g * 4 + 4]);
        } else {
            self.runtime.draw_multiple(self.game, k, &D1);
        }
    }

    pub fn zazak_draw(&mut self, k: usize) {
        const CH: [u8; 8] = [0x82, 0x82, 0x80, 0x84, 0x88, 0x88, 0x86, 0x84];
        const FL: [u8; 8] = [0x40, 0, 0, 0, 0x40, 0, 0, 0];
        const D: [(i8, i8, u16, u8); 24] = [
            (0, -8, 0x0008, 2),
            (-4, 0, 0x00a0, 2),
            (4, 0, 0x00a1, 2),
            (0, -7, 0x0008, 2),
            (-4, 1, 0x40a1, 2),
            (4, 1, 0x40a0, 2),
            (0, -8, 0x000e, 2),
            (-4, 0, 0x00a3, 2),
            (4, 0, 0x00a4, 2),
            (0, -7, 0x000e, 2),
            (-4, 1, 0x40a4, 2),
            (4, 1, 0x40a3, 2),
            (0, -9, 0x000c, 2),
            (0, 0, 0x00a6, 2),
            (0, 0, 0x00a6, 2),
            (0, -8, 0x000c, 2),
            (0, 0, 0x00a8, 2),
            (0, 0, 0x00a8, 2),
            (0, -9, 0x400c, 2),
            (0, 0, 0x40a6, 2),
            (0, 0, 0x40a6, 2),
            (0, -8, 0x400c, 2),
            (0, 0, 0x40a8, 2),
            (0, 0, 0x40a8, 2),
        ];
        let g = usize::from(self.game.sprite(k).graphics()) * 3;
        self.runtime.draw_multiple(self.game, k, &D[g..g + 3]);
        if self.game.sprite(k).pause() != 0 {
            return;
        }
        let i = usize::from(self.game.sprite(k).head_direction())
            + if self.game.sprite(k).aux1_delay() == 0 {
                0
            } else {
                4
            };
        self.runtime
            .set_cel_piece_character_and_low_flags(self.game, 0, CH[i], FL[i], 0x40);
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn stalfos_draw(&mut self, k: usize) {
        const CH: [u8; 4] = [2, 2, 0, 4];
        const FL: [u8; 4] = [0x70, 0x30, 0x30, 0x30];
        const D: [(i8, i8, u16, u8); 36] = [
            (0, -10, 0x0000, 2),
            (0, 0, 0x0006, 2),
            (0, 0, 0x0006, 2),
            (0, -9, 0x0000, 2),
            (0, 1, 0x4006, 2),
            (0, 1, 0x4006, 2),
            (0, -10, 0x0004, 2),
            (0, 0, 0x0006, 2),
            (0, 0, 0x0006, 2),
            (0, -9, 0x0004, 2),
            (0, 1, 0x4006, 2),
            (0, 1, 0x4006, 2),
            (0, -10, 0x0002, 2),
            (5, 5, 0x002e, 0),
            (0, 0, 0x0024, 2),
            (0, -10, 0x0002, 2),
            (0, 0, 0x000e, 2),
            (0, 0, 0x000e, 2),
            (0, -10, 0x4002, 2),
            (3, 5, 0x402e, 0),
            (0, 0, 0x4024, 2),
            (0, -10, 0x4002, 2),
            (0, 0, 0x400e, 2),
            (0, 0, 0x000e, 2),
            (2, -8, 0x4002, 2),
            (0, 0, 0x4008, 2),
            (0, 0, 0x4008, 2),
            (-2, -8, 0x0002, 2),
            (0, 0, 0x0008, 2),
            (0, 0, 0x0008, 2),
            (0, -6, 0x0000, 2),
            (0, 0, 0x000a, 2),
            (0, 0, 0x000a, 2),
            (0, 0, 0x000a, 2),
            (0, -6, 0x0004, 2),
            (0, -6, 0x0004, 2),
        ];
        if self.game.sprite(k).aux2_delay() != 0 {
            let _ = self.runtime.prep_cel(self.game, k);
            return;
        }
        let g = usize::from(self.game.sprite(k).graphics());
        self.runtime
            .draw_multiple(self.game, k, &D[g * 3..g * 3 + 3]);
        if g < 8 && self.game.sprite(k).pause() == 0 {
            let i = usize::from(self.game.sprite(k).head_direction());
            self.runtime
                .set_cel_piece_character_and_low_flags(self.game, 0, CH[i], FL[i], 0x70);
        }
        self.runtime.draw_shadow(self.game, k);
    }

    pub fn babusu_draw(&mut self, k: usize) {
        const D: [(i8, i8, u16, u8); 40] = [
            (0, 4, 0x4380, 0),
            (0, 4, 0x4380, 0),
            (0, 4, 0x43b6, 0),
            (0, 4, 0x43b6, 0),
            (0, 4, 0x43b7, 0),
            (8, 4, 0x0380, 0),
            (0, 4, 0x4380, 0),
            (8, 4, 0x03b6, 0),
            (8, 4, 0x03b7, 0),
            (8, 4, 0x03b7, 0),
            (8, 4, 0x0380, 0),
            (8, 4, 0x0380, 0),
            (4, 0, 0x8380, 0),
            (4, 0, 0x8380, 0),
            (4, 0, 0x83b6, 0),
            (4, 0, 0x83b6, 0),
            (4, 0, 0x83b7, 0),
            (4, 8, 0x0380, 0),
            (4, 0, 0x8380, 0),
            (4, 8, 0x03b6, 0),
            (4, 8, 0x03b7, 0),
            (4, 8, 0x03b7, 0),
            (4, 8, 0x0380, 0),
            (4, 8, 0x0380, 0),
            (0, -8, 0x0a4e, 2),
            (0, 0, 0x0a5e, 2),
            (0, -8, 0x4a4e, 2),
            (0, 0, 0x4a5e, 2),
            (8, 0, 0x0a6c, 2),
            (0, 0, 0x0a6b, 2),
            (8, 0, 0x8a6c, 2),
            (0, 0, 0x8a6b, 2),
            (0, 8, 0x8a4e, 2),
            (0, 0, 0x8a5e, 2),
            (0, 8, 0xca4e, 2),
            (0, 0, 0xca5e, 2),
            (-8, 0, 0x4a6c, 2),
            (0, 0, 0x4a6b, 2),
            (-8, 0, 0xca6c, 2),
            (0, 0, 0xca6b, 2),
        ];
        let g = self.game.sprite(k).graphics();
        if g != 0xff {
            let s = usize::from(g) * 2;
            self.runtime.draw_multiple(self.game, k, &D[s..s + 2]);
        } else {
            let _ = self.runtime.prep_cel(self.game, k);
        }
    }

    pub fn overworld_draw_wooden_door(&mut self, pos: u16, unlocked: bool) {
        self.runtime.overworld_draw_map16_persist(
            self.game,
            pos,
            if unlocked { 0xda5 } else { 0xda4 },
        );
        self.runtime.overworld_draw_map16_persist(
            self.game,
            pos.wrapping_add(2),
            if unlocked { 0xda7 } else { 0xda6 },
        );
        self.game.display_mut().pending_map_stripes = 1;
    }
}
