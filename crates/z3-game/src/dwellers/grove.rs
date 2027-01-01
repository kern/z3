//! The haunted grove.

use super::*;

impl<R: DwellersRuntime> Dwellers<'_, '_, R> {
    pub fn flute_boy_ostrich_draw(&mut self, k: usize) {
        const D: [DrawPiece; 16] = [
            (-4, -8, 0x0080, 2),
            (4, -8, 0x0081, 2),
            (-4, 8, 0x00a3, 2),
            (4, 8, 0x00a4, 2),
            (-4, -8, 0x0080, 2),
            (4, -8, 0x0081, 2),
            (-4, 8, 0x00a0, 2),
            (4, 8, 0x00a1, 2),
            (-4, -8, 0x0080, 2),
            (4, -8, 0x0081, 2),
            (-4, 8, 0x0083, 2),
            (4, 8, 0x0084, 2),
            (-4, -7, 0x0080, 2),
            (4, -7, 0x0081, 2),
            (-4, 9, 0x00a3, 2),
            (4, 9, 0x00a4, 2),
        ];
        let i = self.game.sprite(k).graphics() as usize * 4;
        self.runtime.draw_multiple(self.game, k, &D[i..i + 4]);
        self.runtime.draw_shadow_custom(self.game, k, 18);
    }

    pub fn haunted_grove_bird_blink(&mut self, k: usize) {
        const X: [i8; 2] = [8, 0];
        let d = self.game.sprite(k).scratch_d() as usize;
        let flags = if d == 0 { 0x40 } else { 0 };
        let Some((x, y, base_flags)) = self.runtime.prep_cel_coords(self.game, k) else {
            return;
        };
        cel::write(
            self.game,
            cel::current_index(self.game),
            z3_engine::drawing::cel::CelEnt {
                x: (x as u8).wrapping_add_signed(X[d]),
                y: y as u8,
                charnum: 0xae,
                flags: base_flags | flags,
            },
        );
        self.body().sprite_correct_cel_entries(k, 0, 0);
    }
    pub fn sprite_a0_haunted_grove_bird(&mut self, k: usize) {
        if self.game.sprite(k).graphics() == 3 {
            self.haunted_grove_bird_blink(k);
        }
        const FLAGS: [u8; 4] = [0x40, 0, 0, 0];
        const XV: [i8; 4] = [16, -16, 0, 0];
        let d = self.game.sprite(k).scratch_d() as usize;
        let f = self.game.sprite(k).cel_flags() & !0x40 | FLAGS[d];
        self.game.set_sprite_cel_flags(k, f);
        // The bird reserves a cel entry even when its separate blink sprite
        // is not emitted, so the following large sprite lands in the next slot.
        self.game.drawing_mut().cursor = self.game.drawing().cursor.wrapping_add(4);
        self.game.drawing_mut().size_cursor = self.game.drawing().size_cursor.wrapping_add(1);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_sub(1));
        self.runtime.draw_single_large(self.game, k);
        self.game
            .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
        self.body().sprite_move_xyz(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(
                    k,
                    if self.game.scene().frame & 0x18 != 0 {
                        0
                    } else {
                        3
                    },
                );
                if self.game.cast().animals_leave != 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_scratch_d(k, (d as u8) ^ 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d ^ 1]);
                    self.game.set_sprite_main_delay(k, 32);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 16);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, -8);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let z = self
                        .game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityZ)
                        .wrapping_add(2);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
                    if z >= 16 {
                        self.game.set_sprite_ai_state(k, 2);
                    }
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, (s >> 1 & 1) + 1);
            }
            2 => {
                self.game.set_sprite_graphics(k, 1);
                let z = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityZ)
                    .wrapping_sub(1);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
                if z < -15 {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            _ => {}
        }
    }

    pub fn sprite_9e_haunted_grove_ostritch(&mut self, k: usize) {
        self.runtime.flute_boy_ostrich_draw(self.game, k);
        Mind::new(self.game, self.runtime).ostrich(k);
    }

    pub fn sprite_9f_haunted_grove_rabbit(&mut self, k: usize) {
        const FLAGS: [u8; 2] = [0x40, 0];
        const XV: [i8; 4] = [16, -16, 0, 0];
        const GFX: [u8; 3] = [0, 1, 2];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40 | FLAGS[d]);
        self.runtime.draw_single_large(self.game, k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(k, 3);
                if self.game.cast().animals_leave != 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let nd = self.game.sprite(k).scratch_d() ^ 1;
                    self.game.set_sprite_scratch_d(k, nd);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[nd as usize]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, -8);
                }
            }
            1 => {
                self.body().sprite_move_xyz(k);
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityZ,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityZ)
                        .wrapping_sub(3),
                );
                if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 24);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_subtype2(k, 0);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let a = self.game.sprite(k).scratch_a();
                if s & 3 == 0 && a != 2 {
                    self.game.set_sprite_scratch_a(k, a + 1);
                }
                self.game
                    .set_sprite_graphics(k, GFX[self.game.sprite(k).scratch_a() as usize]);
            }
            _ => {}
        }
    }

    pub fn sprite_ac_apple(&mut self, k: usize) {
        if self.game.sprite(k).ai_state() != 0 {
            self.sprite_apple(k);
        } else if self.game.sprite(k).scratch_e() == 0 {
            self.game.set_sprite_state(k, 0);
            // The dynamic spawn itself is owned by the shared sprite allocator.
            // C executes `(random & 3) + 2`, then a do/while, hence 3..=6 calls.
            let mut n = (self.runtime.random(self.game) & 3) + 3;
            while n != 0 {
                self.spawn_apple(k);
                n -= 1;
            }
        }
    }

    pub fn spawn_apple(&mut self, k: usize) {
        let Some((j, x, y, _)) = self.runtime.spawn_dynamic(self.game, k, 0xac) else {
            return;
        };
        self.set_sprite_x(j, x);
        self.set_sprite_y(j, y);
        self.game.set_sprite_ai_state(j, 1);
        self.game.set_sprite_scratch_a(j, 255);
        self.game.set_sprite_z(j, 8);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityZ, 22);
        let target_x = (x & !0xff) | self.runtime.random(self.game) as u16;
        let target_y = (y & !0xff) | self.runtime.random(self.game) as u16;
        let (yv, xv) = self
            .runtime
            .project_speed(self.game, k, target_x, target_y, 10);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityX, xv);
        self.game
            .set_sprite_signed_field(j, SpriteField::VelocityY, yv);
    }

    pub fn sprite_apple(&mut self, k: usize) {
        let a = self.game.sprite(k).scratch_a();
        if a >= 16 || self.game.scene().frame & 2 != 0 {
            self.runtime.draw_single_large(self.game, k);
        }
        Mind::new(self.game, self.runtime).apple(k);
    }
}
