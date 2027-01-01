//! The worm of the swamp.

use super::*;

impl<R: RulersRuntime> Rulers<'_, '_, R> {
    pub fn sprite_prep_swamola_initialize_segments(&mut self, k: usize) {
        const BUGGY: [usize; 6] = [0x1c, 0xa9, 0x03, 0x9d, 0x90, 0x0d];
        let mut j = if self.game.settings().features & 4096 != 0 {
            k * 32
        } else {
            BUGGY[k]
        };
        for _ in 0..32 {
            trails::SERPENTS.keep_sprite(self.game, j, k);
            j += 1;
        }
    }

    pub fn sprite_cf_swamola(&mut self, k: usize) {
        let state = self.game.sprite(k).ai_state();
        if state != 0 {
            if (state as i8) < 0 {
                self.sprite_swamola_ripples(k);
                return;
            }
            self.swamola_draw(k);
        }
        Mind::new(self.game, self.runtime)
            .water_serpent(k, &mut |mind, k| Rulers::of(mind).swamola_spawn_ripples(k));
    }

    pub fn swamola_spawn_ripples(&mut self, k: usize) {
        if let Some(j) = self.runtime.spawn_dynamic(self.game, k, 0xcf) {
            self.runtime.set_spawned_coordinates(self.game, j);
            self.game.set_sprite_ai_state(j, 128);
            self.game.set_sprite_main_delay(j, 32);
            self.game.set_sprite_cel_flags(j, 4);
            self.game.set_sprite_ignore_projectile(j, 4);
            self.game.set_sprite_flags2(j, 0);
        }
    }
    pub fn sprite_swamola_ripples(&mut self, k: usize) {
        self.swamola_ripples_draw(k);
        if !self.body().sprite_return_if_inactive(k) && self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_state(k, 0);
        }
    }
    pub fn swamola_ripples_draw(&mut self, k: usize) {
        const D: [DrawPiece; 8] = [
            (0, 4, 0x00d8, 0),
            (8, 4, 0x40d8, 0),
            (0, 4, 0x00d9, 0),
            (8, 4, 0x40d9, 0),
            (0, 4, 0x00da, 0),
            (8, 4, 0x40da, 0),
            (0, 4, 0x00d9, 0),
            (8, 4, 0x40d9, 0),
        ];
        self.body().cel_allocate_from_region_b(8);
        let i = (self.game.sprite(k).main_delay() >> 2 & 3) as usize * 2;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 2]);
    }
    pub fn swamola_draw(&mut self, k: usize) {
        const G: [u8; 16] = [7, 6, 5, 4, 3, 4, 5, 6, 7, 6, 5, 4, 3, 4, 5, 6];
        const G2: [u8; 4] = [0, 0, 1, 2];
        const FL: [u8; 16] = [
            0xc0, 0xc0, 0xc0, 0xc0, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40,
        ];
        const OFF: [u8; 4] = [8, 16, 22, 26];
        let a = self.runtime.convert_velocity_to_angle(
            self.game.sprite(k).velocity_x(),
            self.game
                .sprite(k)
                .velocity_y()
                .wrapping_add(self.game.sprite(k).velocity_z()),
        ) as usize;
        self.game.set_sprite_graphics(k, G[a]);
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 63 | FL[a]);
        self.runtime.draw_single_large(self.game, k);
        let mut j = (self.game.sprite(k).subtype2() & 31) as usize + k * 32;
        trails::SERPENTS.keep_sprite(self.game, j, k);
        let neg = (self.game.sprite(k).velocity_y() as i8) < 0;
        let delta: i16 = if neg { -1 } else { 1 };
        if neg {
            self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(20);
            self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(5);
        }
        for i in 0..4 {
            self.game.set_sprite_graphics(k, G2[i]);
            j = (self.game.sprite(k).subtype2().wrapping_sub(OFF[i]) & 31) as usize + k * 32;
            let (x, y) = trails::SERPENTS.spot(self.game, j);
            self.game.cast_mut().x = x;
            self.game.cast_mut().y = y;
            self.game.drawing_mut().cursor =
                self.game.drawing().cursor.wrapping_add_signed(delta * 4);
            self.game.drawing_mut().size_cursor =
                self.game.drawing().size_cursor.wrapping_add_signed(delta);
            self.runtime.draw_single_large(self.game, k);
        }
        self.game.cast_mut().temporary = 4;
    }
}
