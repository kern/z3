//! The moth and its spikes.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn mothula_handle_spikes(&mut self, k: usize) {
        const X: [u8; 30] = [
            0x38, 0x48, 0x58, 0x68, 0x88, 0x98, 0xa8, 0xb8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8,
            0xc8, 0xb8, 0xa8, 0x98, 0x78, 0x68, 0x58, 0x48, 0x38, 0x28, 0x28, 0x28, 0x28, 0x28,
            0x28, 0x28,
        ];
        const Y: [u8; 30] = [
            0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x38, 0x48, 0x58, 0x68, 0x78, 0x98, 0xa8,
            0xb8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xc8, 0xb8, 0xa8, 0x98, 0x78, 0x68,
            0x58, 0x48,
        ];
        const DIR: [u8; 30] = [
            2, 2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3, 3, 3, 0, 0, 0, 0, 0, 0,
            0,
        ];
        let timer = self.game.sprite(k).head_direction().wrapping_sub(1);
        self.game.set_sprite_head_direction(k, timer);
        if timer != 0 {
            return;
        }
        self.game.set_sprite_head_direction(k, 0x40);
        let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, k, 0x8a) else {
            return;
        };
        let mut i = self.runtime.random(self.game) as usize & 0x1f;
        if i >= 30 {
            i -= 30;
        }
        self.game.set_sprite_scratch_a(j, X[i]);
        self.game.set_sprite_x_low(j, X[i]);
        self.game.set_sprite_scratch_b(j, Y[i].wrapping_sub(1));
        self.game.set_sprite_y_low(j, Y[i].wrapping_sub(1));
        self.game.set_sprite_scratch_d(j, DIR[i]);
        self.game.set_sprite_scratch_e(j, 1);
        self.game
            .set_sprite_x_high(j, self.game.cast().room_x_high.wrapping_add(1));
        self.game
            .set_sprite_y_high(j, self.game.cast().room_y_high.wrapping_add(1));
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, 1);
        self.body().sprite_get_16_bit_coords(j);
        self.body().sprite_check_tile_collision(j);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, 0);
        self.game.set_sprite_x_low(j, X[i]);
        self.game.set_sprite_y_low(j, Y[i].wrapping_sub(1));
        if self.game.sprite(j).wall_collision() == 0 {
            self.game.set_sprite_state(j, 0);
            self.game.set_sprite_head_direction(k, 1);
        }
    }
    pub fn mothula_main(&mut self, k: usize) {
        self.runtime.mothula_draw(self.game, k);
        if self.game.sprite(k).state() == 11 {
            self.game.set_sprite_ai_state(k, 0);
        }
        Mind::new(self.game, self.runtime)
            .moth(k, &mut |mind, k| Dwellers::of(mind).mothula_spawn_beams(k));
    }
    pub fn mothula_flap_wings(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).flap(k);
    }
    pub fn mothula_spawn_beams(&mut self, k: usize) {
        const X: [i8; 3] = [-16, 0, 16];
        const Y: [i8; 3] = [24, 32, 24];
        self.runtime.queue_sfx3(self.game, k, 0x36);
        for i in (0..3).rev() {
            if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0x89) {
                self.set_sprite_x(j, x.wrapping_add_signed(X[i] as i16));
                self.set_sprite_y(j, y.wrapping_sub(z as u16).wrapping_add(3));
                self.game.set_sprite_main_delay(j, 16);
                self.game.set_sprite_ignore_projectile(j, 16);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, X[i]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, Y[i]);
                self.game.set_sprite_z(j, 0);
            }
        }
        self.game.cast_mut().counter = 0xff;
    }
    pub fn sprite_89_mothula_beam(&mut self, k: usize) {
        self.runtime.draw_single_large(self.game, k);
        Mind::new(self.game, self.runtime).ring(
            k,
            &mut |mind, j, value| Dwellers::of(mind).set_garnish_x(j, value),
            &mut |mind, j, value| Dwellers::of(mind).set_garnish_y(j, value),
        );
    }
    pub fn sprite_88_mothula(&mut self, k: usize) {
        if self.game.settings().features & 4096 != 0 {
            self.runtime.set_enemy_damage(self.game, 0x884, 1);
            self.runtime.set_enemy_damage(self.game, 0x885, 1)
        }
        self.mothula_main(k);
        if self.body().sprite_return_if_inactive(k) {
            return;
        }
        self.mothula_handle_spikes(k);
    }
}
