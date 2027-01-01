//! The cloud with many puffs.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn sprite_8c_arrghus(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.arrghus_draw(k);
        Mind::new(self.game, self.runtime).ring_leader(
            k,
            &mut |mind, k| mind.host.dwellers_spawn_big_splash(mind.game, k),
            &mut |mind, k| Dwellers::of(mind).arrghus_ripples(k),
        );
    }

    pub fn arrghus_draw(&mut self, k: usize) {
        let add = self.game.sprite(k).graphics().wrapping_mul(2);
        const D: [DrawPiece; 5] = [
            (-8, -4, 0x0080, 2),
            (8, -4, 0x4080, 2),
            (-8, 12, 0x00a0, 2),
            (8, 12, 0x40a0, 2),
            (0, 24, 0x00a8, 2),
        ];
        let turbulent = self.game.sprite(k).ai_state() == 5;
        let first = cel::current_index(self.game);
        self.runtime.draw_multiple(self.game, k, &D);
        // Out of sight nothing is drawn, but what is there changes all the same.
        for piece in 0..4 {
            cel::change(self.game, first + piece, |piece| {
                piece.charnum = piece.charnum.wrapping_add(add);
            });
        }
        if turbulent {
            cel::change(self.game, first + 4, |piece| piece.y = 0xf0);
        }
        if self.game.sprite(k).subtype2() & 8 != 0 {
            cel::change(self.game, first + 4, |piece| piece.flags |= 0x40);
        }
        if !turbulent {
            self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(4);
            self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(1);
            if self.game.sprite(k).z() < 0xa0 {
                let f = self.game.sprite(k).cel_flags();
                self.game.set_sprite_cel_flags(k, f & !1);
                self.runtime.draw_big_shadow(self.game, k);
                self.game.set_sprite_cel_flags(k, f);
            }
        } else {
            self.runtime.draw_large_water_turbulence(self.game, k);
        }
    }

    pub(super) fn arrghus_ripples(&mut self, k: usize) {
        self.runtime.queue_sfx2(self.game, k, 0x28);
        let limit = if self.game.sprite(k).signed_field(SpriteField::VelocityY) < 0 {
            29
        } else {
            14
        };
        if let Some(j) = self.runtime.garnish_alloc_with_limit(self.game, limit) {
            self.game.set_garnish_kind(j, 21);
            self.game.set_garnish_active_marker(21);
            self.game.set_garnish_x_low(j, self.game.sprite(k).x_low());
            self.game
                .set_garnish_x_high(j, self.game.sprite(k).x_high());
            self.game
                .set_garnish_y_low(j, self.game.sprite(k).y_low().wrapping_add(24));
            self.game
                .set_garnish_y_high(j, self.game.sprite(k).y_high());
            self.game.set_garnish_countdown(j, 15);
        }
    }
    pub fn arrghus_handle_puffs(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).ring_turns(k);
    }
    pub fn sprite_8d_arrghi(&mut self, k: usize) {
        self.game
            .set_sprite_object_priority(k, self.game.sprite(k).object_priority() | 0x30);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).ring_member(k);
    }
}
