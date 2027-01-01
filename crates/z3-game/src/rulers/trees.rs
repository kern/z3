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
        Mind::new(self.game, self.runtime).tree_eye(k);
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
        self.talking_tree_draw(k);
        Mind::new(self.game, self.runtime).tree_mouth(
            k,
            &mut |mind, k| Rulers::of(mind).talking_tree_spawn_bomb(k),
            &mut |mind, k| Rulers::of(mind).talking_tree_talks(k),
        );
    }

    fn talking_tree_talks(&mut self, k: usize) {
        if self.game.sprite(k).scratch_a() == 0 {
            const M: [u16; 2] = [0x82, 0x7d];
            let j = ((self.game.sprite(k).x_low() >> 4) & 1) ^ 1;
            self.game.set_sprite_scratch_a(k, j);
            if self.body().sprite_show_solicited_message(k, M[j as usize]) & 0x100 == 0 {
                self.game.set_sprite_scratch_a(k, 0);
            }
        } else {
            const M: [u16; 4] = [0x7e, 0x7f, 0x80, 0x81];
            const S: [u8; 4] = [0x58, 0x5d, 0x72, 0x6b];
            let j = S
                .iter()
                .position(|&v| v == self.game.area().number.to_le_bytes()[0])
                .unwrap_or(4) as u8;
            if (j as usize) < M.len() {
                self.body().sprite_show_message_unconditional(M[j as usize]);
            }
            self.game.set_sprite_scratch_a(k, 0);
        }
    }
}
