//! The slime with many eyes.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn vitreous_animate(&mut self, k: usize, a: u8) {
        if (0x40..=0x42).contains(&a) {
            self.sprite_spawn_lightning(k);
        }
        self.game.set_sprite_graphics(k, 0);
        let (side, delta) = self.runtime.is_right_of_link(self.game, k);
        if (delta as u8).wrapping_add(16) >= 32 {
            self.game.set_sprite_graphics(k, [2, 1][side as usize]);
        }
    }
    pub fn vitreous_set_minions_forth(&mut self, k: usize) {
        const W: [u8; 16] = [5, 6, 7, 8, 9, 10, 11, 12, 13, 5, 6, 7, 8, 9, 10, 11];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 63 == 0 {
            let j = W[(self.runtime.random_number(self.game) & 15) as usize] as usize;
            if self.game.sprite(j).ai_state() == 0 {
                self.game.set_sprite_ai_state(j, 1);
                self.game.sounds_mut().effect_a = 0x15;
            } else {
                self.game.set_sprite_subtype2(k, s.wrapping_sub(1));
            }
        }
    }

    pub fn vitreous_spawn_smaller_eyes(&mut self, k: usize) {
        const X: [i8; 13] = [8, 22, -8, -22, 0, 14, 19, 33, 26, -14, -19, -33, -26];
        const Y: [i8; 13] = [-8, -12, -8, -12, 0, -20, -1, -12, -24, -20, -1, -12, -24];
        const G: [u8; 13] = [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        self.game.set_sprite_scratch_g(k, 9);
        self.game.set_sprite_graphics(k, 4);
        let bx = self.sprite_x(k);
        let by = self.sprite_y(k);
        let _ = self.runtime.spawn_dynamic_ex(self.game, k, 4, 13);
        for j in (1usize..=13).rev() {
            self.game.set_sprite_state(j, 9);
            self.game.set_sprite_kind(j, 0xbe);
            self.body().sprite_prep_load_properties(j);
            self.game.set_sprite_floor(j, 0);
            self.set_sprite_x(j, bx.wrapping_add_signed(X[j - 1] as i16));
            self.set_sprite_y(j, by.wrapping_add_signed(Y[j - 1] as i16 + 32));
            self.game
                .set_sprite_scratch_a(j, self.game.sprite(j).x_low());
            self.game
                .set_sprite_scratch_b(j, self.game.sprite(j).x_high());
            self.game
                .set_sprite_scratch_c(j, self.game.sprite(j).y_low());
            self.game
                .set_sprite_scratch_d(j, self.game.sprite(j).y_high());
            self.game.set_sprite_ignore_projectile(j, G[j - 1]);
            self.game.set_sprite_graphics(j, G[j - 1]);
            let r = self.runtime.random_number(self.game);
            self.game
                .set_sprite_subtype2(j, (((j - 1) * 8) as u8).wrapping_add(r));
        }
    }

    pub fn vitreous_draw(&mut self, k: usize) {
        const D: [DrawPiece; 24] = [
            (-8, -8, 0x01c0, 2),
            (8, -8, 0x41c0, 2),
            (-8, 8, 0x01e0, 2),
            (8, 8, 0x41e0, 2),
            (-8, -8, 0x01c8, 2),
            (8, -8, 0x01ca, 2),
            (-8, 8, 0x01e8, 2),
            (8, 8, 0x01ea, 2),
            (-8, -8, 0x41ca, 2),
            (8, -8, 0x41c8, 2),
            (-8, 8, 0x41ea, 2),
            (8, 8, 0x41e8, 2),
            (-8, -8, 0x01c2, 2),
            (8, -8, 0x41c2, 2),
            (-8, 8, 0x01e2, 2),
            (8, 8, 0x41e2, 2),
            (-8, -8, 0x01c4, 2),
            (8, -8, 0x41c4, 2),
            (-8, 8, 0x01e4, 2),
            (8, 8, 0x41e4, 2),
            (-7, -7, 0x01c4, 2),
            (7, -7, 0x41c4, 2),
            (-7, 7, 0x01e4, 2),
            (7, 7, 0x41e4, 2),
        ];
        if self.game.sprite(k).ai_state() == 2 && self.game.sprite(k).state() == 9 {
            self.game.drawing_mut().cursor = 0x800;
            self.game.drawing_mut().size_cursor = 0xa20;
        }
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        if self.game.sprite(k).ai_state() == 2 {
            self.game
                .set_sprite_object_priority(k, self.game.sprite(k).object_priority() & !0xe);
            self.sprite_draw_large_shadow2(k);
        }
    }

    pub fn sprite_bd_vitreous(&mut self, k: usize) {
        if self.game.sprite(k).aux4_delay() != 0 {
            self.game.set_sprite_graphics(k, 3);
        }
        self.vitreous_draw(k);
        Mind::new(self.game, self.runtime).eye_mother(
            k,
            &mut |mind, k| Rulers::of(mind).vitreous_set_minions_forth(k),
            &mut |mind, k, a| Rulers::of(mind).vitreous_animate(k, a),
        );
    }

    pub fn sprite_be_vitreous_eye(&mut self, k: usize) {
        const DX: [i8; 4] = [1, 0, -1, 0];
        const DY: [i8; 4] = [0, 1, 0, -1];
        let q = (self.game.sprite(k).subtype2() >> 4 & 3) as usize;
        self.game.cast_mut().x = self.game.cast().x.wrapping_add_signed(DX[q] as i16);
        self.game.cast_mut().y = self.game.cast().y.wrapping_add_signed(DY[q] as i16);
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).eye_child(k);
    }
}
