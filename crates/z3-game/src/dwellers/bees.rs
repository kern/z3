//! Bees, good and bad.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn gold_bee_spawn_self(&mut self, k: usize) {
        const VEL: [i8; 8] = [15, 5, -5, -15, 20, 10, -10, -20];
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0x79) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.game.set_sprite_ai_state(j, 1);
            self.game.set_sprite_main_delay(j, 64);
            self.game.set_sprite_scratch_a(j, 64);
            self.game.set_sprite_aux4_delay(j, 96);
            self.game.set_sprite_head_direction(j, 1);
            let a = self.runtime.random(self.game) as usize & 7;
            let b = self.runtime.random(self.game) as usize & 7;
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityX, VEL[a]);
            self.game
                .set_sprite_signed_field(j, SpriteField::VelocityY, VEL[b]);
        }
    }
    pub fn initialize_spawned_bee(&mut self, k: usize) {
        const DELAY: [u8; 4] = [64, 64, 255, 255];
        const V: [i8; 8] = [15, 5, -5, -15, 20, 10, -10, -20];
        self.game.set_sprite_ai_state(k, 1);
        let d = DELAY[k & 3];
        self.game.set_sprite_scratch_a(k, d);
        self.game.set_sprite_main_delay(k, d);
        self.game.set_sprite_aux4_delay(k, 96);
        let rx = (self.runtime.random(self.game) & 7) as usize;
        let ry = (self.runtime.random(self.game) & 7) as usize;
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, V[rx]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, V[ry]);
    }

    pub fn release_bee_from_bottle(&mut self, x_value: usize) -> i32 {
        const V: [i8; 8] = [8, 2, -2, -8, 10, 5, -5, -10];
        let Some((j, _, _, _)) = self.runtime.spawn_dynamic(self.game, x_value, 0xb2) else {
            return -1;
        };
        self.game.set_sprite_floor(j, self.game.hero().layer);
        self.set_sprite_x(j, self.game.hero().x.wrapping_add(8));
        self.set_sprite_y(j, self.game.hero().y.wrapping_add(16));
        let bottle = self.game.pack().bottle.wrapping_sub(1) as usize;
        if self.game.pack().bottles[bottle] == 8 {
            self.game.set_sprite_head_direction(j, 1);
        }
        self.initialize_spawned_bee(j);
        let a = self.runtime.random(self.game) as usize & 7;
        let b = self.runtime.random(self.game) as usize & 7;
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, V[a]);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityY, V[b]);
        self.game.set_sprite_main_delay(j, 64);
        self.game.set_sprite_scratch_a(j, 64);
        j as i32
    }
    pub fn player_bee_find_target(&mut self, k: usize) -> Option<(u16, u16)> {
        let mut n = 16;
        let mut j = (k * 4) & 0xf;
        loop {
            let valid =
                if j == k || self.game.sprite(j).state() < 9 || self.game.sprite(j).pause() != 0 {
                    false
                } else if self.game.sprite(j).flags2() & 0x80 == 0 {
                    self.game.sprite(k).floor() == self.game.sprite(j).floor()
                        && self.game.sprite(j).flags4() & 0x40 == 0
                        && self.game.sprite(j).ignore_projectile() == 0
                } else {
                    self.game.sprite(k).head_direction() != 0
                        && self.game.sprite(j).bump_damage() & 0x40 != 0
                };
            if valid {
                self.runtime.player_bee_hone_in_on_target(self.game, j, k);
                let x = self
                    .sprite_x(j)
                    .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                let y = self
                    .sprite_y(j)
                    .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                return Some((x, y));
            }
            j = j.wrapping_sub(1) & 0xf;
            n -= 1;
            if n == 0 {
                return None;
            }
        }
    }
    pub fn bee_main(&mut self, k: usize) {
        self.bee_handle_z(k);
        self.runtime.draw_single_small(self.game, k);
        self.bee_handle_interactions(k);
        Mind::new(self.game, self.runtime).bee(
            k,
            &mut |mind, k| DwellersRuntime::spawn_bee_sparkle(mind.host, mind.game, k),
            &mut |mind, k| Dwellers::of(mind).bee_bzzt(k),
        );
    }
    pub fn sprite_b2_player_bee(&mut self, k: usize) {
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).scratch_e() == 0 {
                    self.game.set_sprite_state(k, 0);
                    let mut b = 0;
                    for i in 0..4 {
                        b |= self.game.pack().bottles[i];
                    }
                    if b & 8 == 0 {
                        self.gold_bee_spawn_self(k);
                    }
                }
            }
            1 => {
                self.game.set_sprite_ignore_projectile(k, 1);
                self.bee_handle_z(k);
                self.runtime.draw_single_small(self.game, k);
                self.bee_handle_interactions(k);
                if self.body().sprite_return_if_inactive(k) {
                    return;
                }
                self.bee_bzzt(k);
                self.body().sprite_move_xy(k);
                let f = (k as u8) ^ self.game.scene().frame;
                self.game.set_sprite_graphics(k, f >> 1 & 1);
                if self.game.sprite(k).head_direction() != 0 {
                    self.runtime.spawn_bee_sparkle(self.game, k);
                }
                if self.game.sprite(k).scratch_b()
                    >= [10, 20][self.game.sprite(k).head_direction() as usize]
                {
                    self.game.set_sprite_deflection_bits(k, 64);
                    return;
                }
                if self.game.sprite(k).aux4_delay() != 0 {
                    return;
                }
                if self.body().sprite_check_damage_from_link(k) & 2 != 0 {
                    self.runtime.show_message(self.game, 0xc8);
                    self.game.set_sprite_ai_state(k, 2);
                    return;
                }
                if f & 3 != 0 {
                    return;
                }
                let (x, y) = self.player_bee_find_target(k).unwrap_or_else(|| {
                    let x = self
                        .game
                        .hero()
                        .x
                        .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                    let y = self
                        .game
                        .hero()
                        .y
                        .wrapping_add((self.runtime.random(self.game) & 3) as u16 * 5);
                    (x, y)
                });
                if f & 7 != 0 {
                    return;
                }
                let (yv, xv) = self.runtime.project_speed(self.game, k, x, y, 32);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game.set_sprite_cel_flags(
                    k,
                    self.game.sprite(k).cel_flags() & !0x40 | if xv < 0 { 0 } else { 0x40 },
                );
            }
            2 => self.runtime.bee_put_in_bottle(self.game, k),
            _ => {}
        }
    }
    pub fn spawn_bee_from_hive(&mut self, k: usize) {
        if let Some((j, x, y, z)) = self.runtime.spawn_dynamic(self.game, k, 0x79) {
            self.set_sprite_x(j, x);
            self.set_sprite_y(j, y);
            self.game.set_sprite_z(j, z);
            self.initialize_spawned_bee(j);
        }
    }
    pub fn bee_dormant_hive(&mut self, k: usize) {
        if self.game.sprite(k).scratch_e() != 0 {
            return;
        }
        self.game.set_sprite_state(k, 0);
        for _ in 0..12 {
            self.spawn_bee_from_hive(k);
        }
    }
    pub fn bee_handle_interactions(&mut self, k: usize) {
        if self.game.scene().step == 2 && matches!(self.game.dialogue().number, 0xc8 | 0xca) {
            self.game.set_sprite_aux4_delay(k, 40);
        }
    }
    pub fn sprite_79_bee(&mut self, k: usize) {
        match self.game.sprite(k).ai_state() {
            0 => self.bee_dormant_hive(k),
            1 => self.bee_main(k),
            2 => self.runtime.bee_put_in_bottle(self.game, k),
            _ => {}
        }
    }

    pub fn bee_handle_z(&mut self, k: usize) {
        self.game.set_sprite_z(k, 16);
        if self.game.sprite(k).head_direction() != 0 {
            let flags = self.game.sprite(k).cel_flags() & 0xf1;
            let palette = (((self.game.scene().frame >> 4) & 3) + 1) << 1;
            self.game.set_sprite_cel_flags(k, flags | palette);
        }
    }

    pub fn bee_bzzt(&mut self, k: usize) {
        if (k ^ self.game.scene().frame as usize) & 31 == 0 {
            self.runtime.queue_sfx3(self.game, k, 0x2c);
        }
    }
}
