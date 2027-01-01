//! The eye in the ice.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn sprite_a3_kholdstare_shell(&mut self, k: usize) {
        if self.body().sprite_return_if_paused(k) {
            return;
        }
        self.body().sprite_direction_to_face_link(k);
        let dx = self
            .game
            .hero()
            .x_low()
            .wrapping_sub(self.game.sprite(k).x_low());
        let dy = self
            .game
            .hero()
            .y_low()
            .wrapping_add(8)
            .wrapping_add(self.game.sprite(k).z())
            .wrapping_sub(self.game.sprite(k).y_low());
        if dx.wrapping_add(32) < 64 && dy.wrapping_add(32) < 64 {
            self.body().sprite_nullify_hookshot_drag();
            self.runtime.repel_dash(self.game, k);
        }
        self.body().sprite_check_damage_from_link(k);
        if self.game.sprite(k).ai_state() == 0 {
            if self.game.sprite(k).state() == 6 {
                self.game.set_sprite_flags3(k, 0xc0);
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_state(k, 9);
            } else if self.game.sprite(k).hit_timer() != 0 {
                let x = if self.game.sprite(k).hit_timer() & 2 != 0 {
                    u16::MAX
                } else {
                    1
                };
                self.game.room_mut().floor_x = x;
                self.game.room_mut().front_follows_floor = 1;
            } else {
                self.game.room_mut().front_follows_floor = 0;
            }
        } else {
            let old = self.game.sprite(k).ai_state();
            self.game.set_sprite_ai_state(k, old.wrapping_add(1));
            if old != 18 {
                self.runtime.kholdstare_shell_palette_filtering(self.game);
            } else {
                self.game.set_sprite_state(k, 0);
                self.game.set_sprite_ai_state(2, 2);
                self.game.set_sprite_main_delay(2, 128);
            }
        }
    }

    pub fn generate_iceball(&mut self, k: usize) {
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        if s & 127 != 0 || self.game.sprite(k).aux1_delay() != 0 {
            return;
        }
        if let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, k, 0xa4) {
            self.set_sprite_x(j, self.game.hero().x);
            self.set_sprite_y(j, self.game.hero().y);
            self.game.set_sprite_z(j, 0xe0);
            self.game.set_sprite_scratch_c(j, 0xe0);
            self.runtime.queue_sfx2(self.game, j, 0x20);
        }
    }
    /// Three go on where the first one was.
    pub(super) fn kholdstare_breaks(&mut self, k: usize) {
        self.game.set_sprite_state(k, 0);
        self.game.set_sprite_state(k + 1, 0);
        self.game.set_sprite_state(k + 2, 0);
        for i in (0..3).rev() {
            if let Some((j, x, y, z)) = self.runtime.spawn_dynamic_ex(self.game, k, 0xa2, 4) {
                self.set_sprite_x(j, x);
                self.set_sprite_y(j, y);
                self.game.set_sprite_z(j, z);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityZ, [32, -32, 0][i]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::SubpixelZ, [-32, -32, 48][i]);
                self.game.set_sprite_main_delay(j, 32);
            }
        }
        self.game.cast_mut().counter = 0xff;
    }

    pub fn sprite_a2_kholdstare(&mut self, k: usize) {
        self.runtime.kholdstare_draw(self.game, k);
        Mind::new(self.game, self.runtime).ice_eye(
            k,
            &mut |mind, k| Dwellers::of(mind).kholdstare_breaks(k),
            &mut |mind, k| Dwellers::of(mind).kholdstare_spawn_puff_cloud_garnish(k),
        );
    }
    pub fn kholdstare_spawn_puff_cloud_garnish(&mut self, k: usize) {
        const O: [i8; 8] = [-8, -6, -4, -2, 0, 2, 4, 6];
        if (k ^ self.game.scene().frame as usize) & 3 != 0 {
            return;
        }
        let Some(j) = self.runtime.garnish_alloc_low(self.game) else {
            return;
        };
        self.game.set_garnish_kind(j, 7);
        self.game.set_garnish_active_marker(7);
        self.game.set_garnish_countdown(j, 31);
        let ox = O[(self.runtime.random(self.game) & 7) as usize];
        let oy = O[(self.runtime.random(self.game) & 7) as usize];
        self.set_garnish_x(j, self.sprite_x(k).wrapping_add_signed(ox as i16));
        self.set_garnish_y(
            j,
            self.sprite_y(k)
                .wrapping_add_signed(oy as i16)
                .wrapping_add(16),
        );
        self.game.set_garnish_floor(j, 0);
    }

    pub fn sprite_a4_falling_ice(&mut self, k: usize) {
        Mind::new(self.game, self.runtime).icicle(
            k,
            &mut |mind, k| Dwellers::of(mind).generate_iceball(k),
            &mut |mind, k| DwellersRuntime::draw_single_large(mind.host, mind.game, k),
            &mut |mind, k| Dwellers::of(mind).ice_ball_split(k),
        );
    }
    pub fn ice_ball_split(&mut self, k: usize) {
        const X: [i8; 8] = [0, 32, 0, -32, 24, 24, -24, -24];
        const Y: [i8; 8] = [-32, 0, 32, 0, -24, 24, -24, 24];
        self.runtime.queue_sfx2(self.game, k, 0x1f);
        let b = (self.runtime.random(self.game) & 4) as usize;
        for i in (0..4).rev() {
            if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0xa4) {
                self.set_sprite_x(j, x);
                self.set_sprite_y(j, y);
                self.game.set_sprite_z(j, z);
                self.game.set_sprite_ai_state(j, 1);
                self.game.set_sprite_graphics(j, 1);
                self.game.set_sprite_scratch_c(j, 1);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityZ, 32);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, X[i + b]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, Y[i + b]);
                self.game.set_sprite_flags4(j, 0x1c);
            }
        }
        self.game.cast_mut().counter = 0xff;
    }
}
