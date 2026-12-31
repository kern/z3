use super::orbit::{ring, swing};
use super::{Mind, SERPENT_AIMS};
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Bones that leap onto the hero, and lie in a heap when they are hit.
    pub fn bone_knight(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        // What the eighth kind of blow does to this one.
        let weak_spot = usize::from(self.game.sprite(k).kind()) * 16 + 8;
        if self.game.sprite(k).hit_timer() & 127 == 1 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, 6);
            self.game.set_sprite_main_delay(k, 255);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            self.game.set_u8(at::ENEMY_DAMAGE_DATA + weak_spot, 2);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        let ground = |this: &mut Self| {
            this.game.set_sprite_ai_state(k, 2);
            this.game.set_sprite_ignore_projectile(k, 0);
            this.game.set_sprite_z(k, 0);
            this.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            this.game.set_sprite_main_delay(k, 63);
        };
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_flags4(k, 9);
                self.game.set_sprite_ignore_projectile(k, 9);
                let old = self.game.sprite(k).flags2();
                self.game.set_sprite_flags2(k, old | 128);
                let hit = self.check_damage_to_link(k);
                self.game.set_sprite_flags2(k, old);
                if hit {
                    self.game.set_sprite_z(k, 144);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_head_direction(k, 2);
                    self.game.set_sprite_graphics(k, 2);
                    self.sfx2(k, 0x20);
                }
            }
            1 => {
                let old = self.game.sprite(k).z();
                self.move_z(k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= -64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_sub(3),
                    );
                }
                let z = self.game.sprite(k).z();
                if ((old ^ z) as i8) < 0 && (z as i8) < 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, 63);
                }
            }
            2 => {
                self.game.set_u8(at::ENEMY_DAMAGE_DATA + weak_spot, 0);
                self.check_damage_to_and_from_link(k);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    let r = self.random();
                    self.game.set_sprite_scratch_b(k, r & 63);
                    self.game.set_sprite_main_delay(k, 127);
                } else {
                    self.game
                        .set_sprite_scratch_c(k, if d >> 5 == 0 { 0 } else { 1 });
                    self.game
                        .set_sprite_graphics(k, if d >> 5 == 0 { 0 } else { 1 });
                    self.game.set_sprite_head_direction(k, 2);
                }
            }
            3 => {
                self.check_damage_to_and_from_link(k);
                let d = self.game.sprite(k).main_delay();
                if d == self.game.sprite(k).scratch_b() {
                    let h = self.is_right_of_link(k);
                    self.game.set_sprite_head_direction(k, h);
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 32);
                } else {
                    const DIR: [u8; 16] = [0, 0, 0, 2, 1, 1, 1, 2, 0, 0, 0, 2, 1, 1, 1, 2];
                    self.game
                        .set_sprite_head_direction(k, DIR[(d >> 3) as usize]);
                    self.game.set_sprite_scratch_c(k, 0);
                    self.game.set_sprite_graphics(k, 0);
                }
            }
            4 => {
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 5);
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_sprite_aux1_delay(k, 32);
                }
                self.game.set_sprite_scratch_c(k, 1);
                self.game.set_sprite_graphics(k, 1);
            }
            5 => {
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.move_xyz(k);
                    self.check_tile_collision(k);
                    let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                    if zv >= -64 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityZ,
                            zv.wrapping_sub(2),
                        );
                    }
                    if (self.game.sprite(k).z().wrapping_sub(1) as i8) < 0 {
                        self.game.set_sprite_z(k, 0);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                        if self.game.sprite(k).main_delay() == 0 {
                            ground(self);
                            return;
                        }
                        self.game.set_sprite_aux1_delay(k, 16);
                    }
                    self.game.set_sprite_graphics(
                        k,
                        if self.game.sprite(k).signed_field(SpriteField::VelocityZ) < 24 {
                            2
                        } else {
                            0
                        },
                    );
                } else {
                    if self.game.sprite(k).aux1_delay() == 1 {
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, 48);
                        self.apply_speed_towards_link(k, 16);
                        let h = self.is_right_of_link(k);
                        self.game.set_sprite_head_direction(k, h);
                        self.sfx3(k, 0x13);
                    }
                    self.game.set_sprite_scratch_c(k, 1);
                    self.game.set_sprite_graphics(k, 1);
                }
            }
            6 => {
                self.move_xyz(k);
                self.check_tile_collision(k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= -64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_sub(2),
                    );
                }
                if (self.game.sprite(k).z().wrapping_sub(1) as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                }
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    if self.random() & 1 != 0 {
                        ground(self);
                    } else {
                        self.game.set_sprite_ai_state(k, 7);
                        self.game.set_sprite_main_delay(k, 80);
                    }
                } else {
                    if j >= 224 && j & 3 == 0 {
                        self.sfx3(k, 0x14);
                    }
                    const C: [u8; 32] = [
                        0, 4, 8, 12, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
                        14, 14, 14, 14, 14, 14, 14, 15, 14, 12, 8, 4, 0,
                    ];
                    self.game.set_sprite_scratch_c(k, C[(j >> 3) as usize]);
                    self.game.set_sprite_graphics(k, 3);
                    self.game.set_sprite_head_direction(k, 2);
                }
            }
            7 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    ground(self);
                } else {
                    self.game
                        .set_sprite_graphics(k, if d >> 2 & 1 == 0 { 1 } else { 4 });
                }
            }
            _ => {}
        }
    }

    /// Flies over a moving floor, and shoots.
    pub fn moth(&mut self, k: usize, shoots: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_flags3(
            k,
            if self.game.sprite(k).aux3_delay() != 0 {
                64
            } else {
                0
            },
        );
        if self.game.sprite(k).scratch_f() & 127 == 6 {
            self.game.set_sprite_scratch_f(k, 0);
            self.game.set_sprite_aux3_delay(k, 32);
            self.game.set_sprite_ai_state(k, 2);
            self.game.set_sprite_main_delay(k, 0);
            self.game.set_sprite_scratch_g(k, 64);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 8);
                self.move_z(k);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                if self.game.sprite(k).z() >= 24 {
                    self.game.set_sprite_scratch_g(k, 128);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game.set_sprite_main_delay(k, 64);
                }
                self.flap(k);
            }
            2 => {
                let g = self.game.sprite(k).scratch_g();
                if g == 0 {
                    self.game.set_sprite_main_delay(k, 63);
                    self.game.set_sprite_ai_state(k, 3);
                    return;
                }
                self.game.set_sprite_scratch_g(k, g - 1);
                self.flap(k);
                let a = (self.game.sprite(k).scratch_a() & 1) as usize;
                let z = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityZ)
                    .wrapping_add(if a != 0 { -1 } else { 1 });
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
                if z == [16, -16][a] {
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                }
                if self.game.sprite(k).main_delay() == 0 {
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    self.game.set_sprite_scratch_c(k, c);
                    if c == 7 {
                        self.game.set_sprite_scratch_c(k, 0);
                        self.apply_speed_towards_link(k, 32);
                        self.game.set_sprite_main_delay(k, 128);
                    } else {
                        const V: [i8; 10] = [-16, -12, 0, 12, 16, 12, 0, -12, -16, -12];
                        let j = self.random() as usize & 7;
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, V[j + 2]);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, V[j]);
                        let t = (self.random() & 31) + 64;
                        self.game.set_sprite_main_delay(k, t);
                    }
                }
                if self.game.sprite(k).wall_collision() == 0 {
                    self.move_xy(k);
                }
                self.move_z(k);
                if self.check_tile_collision(k) != 0 {
                    self.game.set_sprite_main_delay(k, 0);
                }
                self.check_damage_to_and_from_link(k);
                self.game
                    .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(2));
            }
            3 => {
                self.check_damage_to_and_from_link(k);
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    let duration = self.random() & 31 | 64;
                    self.game.set_sprite_scratch_g(k, duration);
                } else {
                    if t == 0x20 {
                        shoots(self, k);
                    }
                    self.flap(k);
                }
            }
            _ => {}
        }
    }

    /// The wings of a [`Self::moth`].
    pub fn flap(&mut self, k: usize) {
        const G: [u8; 4] = [0, 1, 2, 1];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        let j = (s >> 2 & 3) as usize;
        if j == 0 {
            self.sfx3(k, 2);
        }
        self.game.set_sprite_graphics(k, G[j]);
    }

    /// An eye that slides about in its ice until that breaks.
    pub fn ice_eye(
        &mut self,
        k: usize,
        breaks: &mut impl FnMut(&mut Self, usize),
        steams: &mut impl FnMut(&mut Self, usize),
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() < 2 {
            steams(self, k);
            if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                self.game.set_u8(at::SOUND_EFFECT_1, 2);
            }
        }
        if self.return_if_recoiling(k) {
            return;
        }
        let s = self.game.sprite(k).subtype2().wrapping_sub(1);
        self.game.set_sprite_subtype2(k, s);
        if (s as i8) < 0 {
            self.game.set_sprite_subtype2(k, 10);
            self.game
                .set_sprite_graphics(k, (self.game.sprite(k).graphics() + 1) & 3);
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            let (x, y) = self.aim(k, 31);
            self.game
                .set_sprite_scratch_a(k, Self::convert_velocity_to_angle(x, y));
        }
        self.move_xy(k);
        let state = self.game.sprite(k).ai_state();
        if state < 2 {
            self.check_damage_to_and_from_link(k);
        }
        match state {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let d = (self.random() & 63) + 32;
                    self.game.set_sprite_main_delay(k, d);
                    return;
                }
                let tx = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                let ty = self.game.sprite(k).signed_field(SpriteField::SubpixelZ);
                let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
                let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
                if x != tx {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        x.wrapping_add(if x.wrapping_sub(tx) < 0 { 1 } else { -1 }),
                    );
                }
                if y != ty {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityY,
                        y.wrapping_add(if y.wrapping_sub(ty) < 0 { 1 } else { -1 }),
                    );
                }
                self.ice_eye_bounces(k);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    let d = (self.random() & 63) + 96;
                    self.game.set_sprite_main_delay(k, d);
                    let r = self.random();
                    if r & 0x1c == 0 {
                        let (x, y) = self.aim(k, 24);
                        self.game.set_sprite_field(k, SpriteField::VelocityZ, x);
                        self.game.set_sprite_field(k, SpriteField::SubpixelZ, y);
                    } else {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityZ,
                            [16, 16, -16, -16][(r & 3) as usize],
                        );
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::SubpixelZ,
                            [-16, 16, 16, -16][(r & 3) as usize],
                        );
                    }
                } else {
                    let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
                    let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
                    if x != 0 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityX,
                            x.wrapping_add(if x < 0 { 1 } else { -1 }),
                        );
                    }
                    if y != 0 {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityY,
                            y.wrapping_add(if y < 0 { 1 } else { -1 }),
                        );
                    }
                    self.ice_eye_bounces(k);
                }
            }
            2 => {
                if self.game.sprite(k).main_delay() == 1 {
                    breaks(self, k);
                } else {
                    self.game
                        .set_sprite_hit_timer(k, self.game.sprite(k).hit_timer() | 0xe0);
                }
            }
            _ => {}
        }
    }

    /// Turns an [`Self::ice_eye`] around at a wall.
    pub fn ice_eye_bounces(&mut self, k: usize) {
        let c = self.check_tile_collision(k);
        if c & 3 != 0 {
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityX)
                    .wrapping_neg(),
            );
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityZ,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityZ)
                    .wrapping_neg(),
            );
        }
        if c & 12 != 0 {
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityY,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityY)
                    .wrapping_neg(),
            );
            self.game.set_sprite_signed_field(
                k,
                SpriteField::SubpixelZ,
                self.game
                    .sprite(k)
                    .signed_field(SpriteField::SubpixelZ)
                    .wrapping_neg(),
            );
        }
    }

    /// Opens its eye when the hero is near, and goes after them. One who is
    /// `armored` turns arrows away even then.
    pub fn cyclops(&mut self, k: usize, armored: bool) {
        const CLOSE: [u8; 8] = [0, 0, 1, 1, 2, 2, 2, 2];
        const OPEN: [u8; 8] = [2, 2, 2, 2, 1, 1, 0, 0];
        const CHASE: [u8; 16] = [7, 5, 2, 9, 8, 6, 3, 10, 7, 5, 2, 9, 8, 6, 4, 11];
        const DELAY: [u8; 4] = [0x60, 0x80, 0xa0, 0x80];
        const XV: [i8; 4] = [16, -16, 0, 0];
        const YV: [i8; 4] = [0, 0, 16, -16];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_flags3(k, self.game.sprite(k).flags3() | 64);
        self.game
            .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | 4);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    // C calls Sprite_DirectionToFaceLink even when the range
                    // check fails; it also supplies the Z-adjusted Y delta.
                    self.direction_to_face_link(k);
                    let dx = self
                        .game
                        .get_u8(at::LINK_X_COORD)
                        .wrapping_sub(self.game.sprite(k).x_low());
                    let dy = self
                        .game
                        .get_u8(at::LINK_Y_COORD)
                        .wrapping_add(8)
                        .wrapping_add(self.game.sprite(k).z())
                        .wrapping_sub(self.game.sprite(k).y_low());
                    if dx.wrapping_add(48) < 96 && dy.wrapping_add(48) < 96 {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 63);
                    }
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let d = self.direction_to_face_link(k);
                    self.game.set_sprite_scratch_d(k, d);
                    self.game.set_sprite_ai_state(k, 2);
                    let i = self.random() as usize & 3;
                    self.game.set_sprite_main_delay(k, DELAY[i]);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        OPEN[(self.game.sprite(k).main_delay() >> 3) as usize],
                    );
                }
            }
            2 => {
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                if !armored {
                    self.game
                        .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() & !4);
                }
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 63);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_graphics(k, 0);
                } else {
                    if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 31 == 0 {
                        let d = self.direction_to_face_link(k);
                        self.game.set_sprite_scratch_d(k, d);
                    }
                    let d = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, XV[d]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, YV[d]);
                    if self.game.sprite(k).wall_collision() == 0 {
                        self.move_xy(k);
                    }
                    self.check_tile_collision(k);
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    self.game
                        .set_sprite_graphics(k, CHASE[((s & 12) | d as u8) as usize]);
                }
            }
            3 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 96);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        CLOSE[(self.game.sprite(k).main_delay() >> 3) as usize],
                    );
                }
            }
            _ => {}
        }
    }

    /// Waits in the mud, sends its children, and hunts once they are gone.
    pub fn eye_mother(
        &mut self,
        k: usize,
        sends: &mut impl FnMut(&mut Self, usize),
        looks_about: &mut impl FnMut(&mut Self, usize, u8),
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        sends(self, k);
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_u8(at::GARNISH_OVERWRITE_CURSOR, 0);
                self.game.set_sprite_scratch_f(k, 0);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 64);
                if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if a == 0 {
                        self.game
                            .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                        self.game.set_sprite_aux4_delay(k, 16);
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 128);
                        if self.game.sprite(k).scratch_g() == 0 {
                            self.game.set_sprite_ai_state(k, 2);
                            self.game.set_sprite_main_delay(k, 64);
                            self.game.set_sprite_ignore_projectile(k, 0);
                            self.game.set_u8(at::SOUND_EFFECT_1, 0x35);
                            return;
                        }
                    }
                }
                self.game.set_sprite_graphics(
                    k,
                    if self.game.get_u8(at::FRAME_COUNTER) & 0x30 != 0 {
                        4
                    } else {
                        5
                    },
                );
            }
            1 => {
                self.game.set_sprite_scratch_f(k, 0);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    const A: [u8; 10] = [0x20, 0x20, 0x20, 0x40, 0x60, 0x80, 0xa0, 0xc0, 0xe0, 0];
                    self.game.set_sprite_aux4_delay(k, 16);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game
                        .set_sprite_scratch_a(k, A[self.game.sprite(k).scratch_g() as usize]);
                } else {
                    looks_about(self, k, d);
                }
            }
            2 => {
                looks_about(self, k, 0x8b);
                if self.return_if_recoiling(k) {
                    return;
                }
                if self.game.sprite(k).main_delay() != 0 {
                    let v = [8u8, 248][((self.game.sprite(k).main_delay() & 2) >> 1) as usize];
                    self.game.set_sprite_velocity_x(k, v);
                    self.move_x(k);
                } else {
                    self.move_xyz(k);
                    self.check_tile_collision(k);
                    self.game
                        .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                    if (self.game.sprite(k).z() as i8) < 0 {
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_velocity_z(k, 32);
                        self.apply_speed_towards_link(k, 16);
                        self.sfx2(k, 0x21);
                    }
                }
            }
            _ => {}
        }
    }

    /// Leaps at the hero from an [`Self::eye_mother`], and goes back.
    pub fn eye_child(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).graphics() != 0 {
            return;
        }
        let _ = self.check_damage_from_link(k) != 0;
        let _ = self.check_damage_to_link(k);
        if self.game.sprite(k).scratch_f() == 14 {
            self.game.set_sprite_scratch_f(k, 5);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let [xl, xh] = self.game.get_u16(at::LINK_X_COORD).to_le_bytes();
                let [yl, yh] = self.game.get_u16(at::LINK_Y_COORD).to_le_bytes();
                self.game.set_sprite_scratch_g(k, xl);
                self.game.set_sprite_head_direction(k, xh);
                self.game.set_sprite_animation_clock(k, yl);
                self.game.set_sprite_subtype(k, yh);
            }
            1 | 2 => {
                if self.return_if_recoiling(k) {
                    return;
                }
                let returning = self.game.sprite(k).ai_state() == 2;
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 1 == 0 {
                    let (x, y) = if returning {
                        (
                            u16::from_le_bytes([
                                self.game.sprite(k).scratch_a(),
                                self.game.sprite(k).scratch_b(),
                            ]),
                            u16::from_le_bytes([
                                self.game.sprite(k).scratch_c(),
                                self.game.sprite(k).scratch_d(),
                            ]),
                        )
                    } else {
                        (
                            u16::from_le_bytes([
                                self.game.sprite(k).scratch_g(),
                                self.game.sprite(k).head_direction(),
                            ]),
                            u16::from_le_bytes([
                                self.game.sprite(k).animation_clock(),
                                self.game.sprite(k).subtype(),
                            ]),
                        )
                    };
                    let (xv, yv) = self.aim_at(k, (x, y), 16);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                }
                self.move_xy(k);
                let tx = if returning {
                    self.game.sprite(k).scratch_a()
                } else {
                    self.game.sprite(k).scratch_g()
                };
                let ty = if returning {
                    self.game.sprite(k).scratch_c()
                } else {
                    self.game.sprite(k).animation_clock()
                };
                if tx.wrapping_sub(self.game.sprite(k).x_low()).wrapping_add(4) < 8
                    && ty.wrapping_sub(self.game.sprite(k).y_low()).wrapping_add(4) < 8
                {
                    if returning {
                        self.game
                            .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
                        self.game
                            .set_sprite_x_high(k, self.game.sprite(k).scratch_b());
                        self.game
                            .set_sprite_y_low(k, self.game.sprite(k).scratch_c());
                        self.game
                            .set_sprite_y_high(k, self.game.sprite(k).scratch_d());
                        self.game.set_sprite_ai_state(k, 0);
                    } else {
                        self.game.set_sprite_ai_state(k, 2);
                    }
                }
            }
            _ => {}
        }
    }

    /// A long worm that races around the room, faster once it is nearly beaten.
    pub fn great_worm(&mut self, k: usize) {
        const NEXT_DIRECTION: [u8; 16] = [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7];
        const Y_VELOCITY: [i8; 32] = [
            0, 9, 17, 22, 24, 22, 17, 9, 0, -9, -17, -22, -24, -22, -17, -9, 0, 13, 25, 33, 36, 33,
            25, 13, 0, -13, -25, -33, -36, -33, -25, -13,
        ];
        const X_VELOCITY: [i8; 32] = [
            24, 22, 17, 9, 0, -9, -17, -22, -24, -22, -17, -9, 0, 9, 17, 22, 36, 33, 25, 13, 0,
            -13, -25, -33, -36, -33, -25, -13, 0, 13, 25, 33,
        ];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() == 3 {
            let death_delay = self.game.sprite(k).aux4_delay();
            if death_delay == 0 {
                self.game.set_sprite_state(k, 4);
                self.game.set_sprite_scratch_a(k, 0);
                self.game.set_sprite_main_delay(k, 224);
            } else {
                self.game.set_sprite_hit_timer(k, death_delay | 224);
            }
            return;
        }
        self.check_damage_from_link(k);
        let low_health = self.game.sprite(k).health() < 3;
        self.game.set_sprite_subtype2(
            k,
            self.game
                .sprite(k)
                .subtype2()
                .wrapping_add(if low_health { 2 } else { 1 }),
        );
        let frame = self.game.get_u8(at::FRAME_COUNTER);
        if frame & if low_health { 3 } else { 7 } == 0 {
            self.sfx3(k, 0x31);
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game.set_sprite_aux2_delay(k, 64);
            if frame & 3 == 0 {
                self.game
                    .set_sprite_scratch_f(k, self.game.sprite(k).scratch_f().wrapping_sub(1));
            }
            return;
        }
        if self.game.get_u8(at::LINK_INCAPACITATED_TIMER) == 0 && self.check_damage_to_link(k) {
            self.link_cancel_dash();
            let (x_velocity, y_velocity) = self.aim(k, 0x28);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, y_velocity);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, x_velocity);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 24);
            self.game.set_sprite_aux1_delay(k, 48);
            let pan = self.sound_pan(k);
            self.game.set_u8(
                at::SOUND_EFFECT_2,
                pan | if self.misc_bug_fixes_enabled() {
                    0x32
                } else {
                    0
                },
            );
        }
        let direction = usize::from(self.game.sprite(k).scratch_d());
        let velocity_index = direction + usize::from(low_health) * 16;
        self.game
            .set_sprite_velocity_x(k, X_VELOCITY[velocity_index] as u8);
        self.game
            .set_sprite_velocity_y(k, Y_VELOCITY[velocity_index] as u8);
        self.move_xy(k);
        if self.check_tile_collision(k) != 0 {
            self.game.set_sprite_scratch_d(k, NEXT_DIRECTION[direction]);
            self.sfx2(k, 0x21);
        }
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                let g = self.game.sprite(k).scratch_g().wrapping_add(1);
                let next_state = if g == 3 {
                    self.game.set_sprite_scratch_g(k, 0);
                    2
                } else {
                    self.game.set_sprite_scratch_g(k, g);
                    1
                };
                self.game.set_sprite_ai_state(k, next_state);
                let head = (self.random() & 2).wrapping_sub(1);
                self.game.set_sprite_head_direction(k, head);
                let delay = (self.random() & 31).wrapping_add(32);
                self.game.set_sprite_main_delay(k, delay);
            }
            1 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let delay = (self.random() & 15).wrapping_add(8);
                    self.game.set_sprite_main_delay(k, delay);
                    self.game.set_sprite_ai_state(k, 0);
                } else if delay & 3 == 0 {
                    self.game.set_sprite_scratch_d(
                        k,
                        self.game
                            .sprite(k)
                            .scratch_d()
                            .wrapping_add(self.game.sprite(k).head_direction())
                            & 0x0f,
                    );
                }
            }
            2 if ((k as u8) ^ frame) & 3 == 0 => {
                self.apply_speed_towards_link(k, 0x1f);
                let angle = Self::convert_velocity_to_angle(
                    self.game.sprite(k).velocity_x(),
                    self.game.sprite(k).velocity_y(),
                );
                let delta = angle.wrapping_sub(self.game.sprite(k).scratch_d());
                if delta == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
                } else {
                    let step = if (delta as i8) < 0 { 0xff } else { 1 };
                    self.game.set_sprite_scratch_d(
                        k,
                        self.game.sprite(k).scratch_d().wrapping_add(step),
                    );
                }
            }
            _ => {}
        }
    }

    /// Swims about in a ring of small ones, and throws itself at the hero once they are gone.
    pub fn ring_leader(
        &mut self,
        k: usize,
        splashes: &mut impl FnMut(&mut Self, usize),
        swims: &mut impl FnMut(&mut Self, usize),
    ) {
        const GFX: [u8; 9] = [1, 1, 1, 2, 2, 1, 1, 0, 0];
        if (self.game.sprite(k).state() != 9 || self.game.sprite(k).z() < 96)
            && self.return_if_inactive(k)
        {
            return;
        }
        self.ring_turns(k);
        ring::set_speed(self.game, 1);
        if self.game.sprite(k).hit_timer() & 127 == 2 {
            self.game.set_sprite_ai_state(k, 3);
            self.sfx3(k, 0x32);
            self.game.set_sprite_subtype2(k, 0);
            self.game.set_sprite_flags3(k, 64);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_link(k);
        let s = self.game.sprite(k).subtype2();
        self.game.set_sprite_subtype2(k, s.wrapping_add(1));
        if s & 3 == 0 {
            let mut g = self.game.sprite(k).scratch_g().wrapping_add(1);
            if g == 9 {
                g = 0;
            }
            self.game.set_sprite_scratch_g(k, g);
            self.game.set_sprite_graphics(k, GFX[g as usize]);
        }
        let collision = self.check_tile_collision(k);
        if collision != 0 {
            if self.game.sprite(k).ai_state() == 5 {
                if collision & 3 != 0 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        self.game
                            .sprite(k)
                            .signed_field(SpriteField::VelocityX)
                            .wrapping_neg(),
                    );
                } else {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityY,
                        self.game
                            .sprite(k)
                            .signed_field(SpriteField::VelocityY)
                            .wrapping_neg(),
                    );
                }
            } else {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 48);
                }
                self.move_xy(k);
                let sprite = self.game.sprite(k);
                let (x, y) = (sprite.head_direction(), sprite.scratch_d());
                self.approach_target_speed(k, x, y);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    if !self.check_if_screen_is_clear() {
                        let n = ring::count(self.game).wrapping_add(1);
                        ring::set_count(self.game, n);
                        if n == 4 {
                            ring::set_count(self.game, 0);
                            self.game.set_sprite_ai_state(k, 2);
                            self.game.set_sprite_main_delay(k, 176);
                        } else {
                            let r = self.random();
                            self.game.set_sprite_main_delay(k, (r & 63) + 48);
                            let speed = (self.game.sprite(k).main_delay() & 3) + 8;
                            let (xv, yv) = self.aim_signed(k, speed);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::HeadDirection, xv);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::ScratchD, yv);
                        }
                    } else {
                        self.game.set_sprite_ai_state(k, 3);
                        self.sfx3(k, 0x32);
                        self.game.set_sprite_subtype2(k, 0);
                    }
                } else {
                    self.move_xy(k);
                    self.approach_target_speed(k, 0_u8, 0_u8);
                }
            }
            2 => {
                ring::set_speed(self.game, 8);
                let d = self.game.sprite(k).main_delay();
                if d < 32 {
                    let n = ring::radius(self.game).wrapping_sub(1);
                    ring::set_radius(self.game, n);
                    if (n as i8) < 0 {
                        ring::set_radius(self.game, 0);
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 112);
                    }
                } else if d < 96 {
                    ring::set_radius(self.game, ring::radius(self.game).wrapping_add(1));
                } else if d == 96 {
                    self.sfx3(k, 0x26);
                } else if d & 15 == 0 {
                    self.sfx3(k, 6);
                }
            }
            3 => {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 120);
                self.move_z(k);
                if self.game.sprite(k).z() >= 224 {
                    self.game.set_sprite_main_delay(k, 64);
                    self.game.set_sprite_ai_state(k, 4);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game
                        .set_sprite_x_low(k, self.game.get_u8(at::LINK_X_COORD));
                    self.game
                        .set_sprite_y_low(k, self.game.get_u8(at::LINK_Y_COORD));
                }
            }
            4 => {
                let mut a = self.game.sprite(k).main_delay();
                if a == 0 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, -112);
                    let old = self.game.sprite(k).z();
                    self.move_z(k);
                    a = old ^ self.game.sprite(k).z();
                    if (a as i8) < 0 && self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                        self.game.set_sprite_z(k, 0);
                        splashes(self, k);
                        self.game.set_sprite_ai_state(k, 5);
                        self.game.set_sprite_main_delay(k, 32);
                        self.sfx3(k, 3);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, 32);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, 32);
                    }
                }
                if a == 1 {
                    self.sfx2(k, 0x20);
                }
            }
            5 if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_flags3(k, 0);
                self.move_xy(k);
                self.check_damage_from_link(k);
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
                    swims(self, k);
                }
            }
            _ => {}
        }
    }

    /// Moves the places of thirteen around someone, in two circles that breathe.
    pub fn ring_turns(&mut self, k: usize) {
        const T0: [u16; 13] = [
            0, 0x40, 0x80, 0xc0, 0x100, 0x140, 0x180, 0x1c0, 0, 0x66, 0xcc, 0x132, 0x198,
        ];
        const T1: [u16; 13] = [0, 0, 0, 0, 0, 0, 0, 0, 0x1ff, 0x1ff, 0x1ff, 0x1ff, 0x1ff];
        const T2: [u8; 13] = [
            0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0x14, 0xc, 0xc, 0xc, 0xc, 0xc,
        ];
        const T3: [i8; 52] = [
            0, -1, -2, -3, -4, -5, -6, -6, -5, -4, -3, -2, -1, 0, -1, -2, -3, -4, -5, -6, -6, -5,
            -4, -3, -2, -1, 0, -1, -2, -3, -4, -5, -6, -6, -5, -4, -3, -2, -1, 0, -1, -2, -3, -4,
            -5, -6, -6, -5, -4, -3, -2, -1,
        ];
        let angle = ring::phase(self.game).wrapping_add(u16::from(ring::speed(self.game)));
        ring::set_phase(self.game, angle);
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            let a = self.game.sprite(k).scratch_a().wrapping_add(1);
            self.game
                .set_sprite_scratch_a(k, if a == 13 { 0 } else { a });
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
            let b = self.game.sprite(k).scratch_b().wrapping_add(1);
            self.game
                .set_sprite_scratch_b(k, if b == 13 { 0 } else { b });
        }
        for i in 0..13 {
            let r = (angle.wrapping_add(T0[i])) ^ T1[i];
            let radius = ring::radius(self.game).wrapping_add(T2[i]);
            let sv = swing(
                r,
                radius.wrapping_add_signed(T3[self.game.sprite(k).scratch_a() as usize + i]),
            );
            let cv = swing(
                r.wrapping_add(0x80),
                radius.wrapping_add_signed(T3[self.game.sprite(k).scratch_b() as usize + i]),
            );
            let x = self.sprite_x(k).wrapping_add_signed(sv as i16);
            let y = self
                .sprite_y(k)
                .wrapping_add_signed(cv as i16)
                .wrapping_sub(16);
            ring::set_place(self.game, i, (x, y));
        }
        self.game.set_u8(at::TMP_COUNTER, 13);
    }

    /// One of the small ones: keeps its place, and comes back to it once pulled away.
    pub fn ring_member(&mut self, k: usize) {
        const G: [u8; 8] = [0, 1, 2, 2, 2, 2, 2, 1];
        if self.return_if_inactive(k) {
            return;
        }
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(k, G[(s >> 3 & 7) as usize]);
        let b = self.game.sprite(k).scratch_b();
        if b != 0 {
            let j = (b - 1) as usize;
            if self.game.get_u8(at::ANCILLA_TYPE + j) != 0 {
                self.game
                    .set_sprite_x_low(k, self.game.get_u8(at::ANCILLA_X_LO + j));
                self.game
                    .set_sprite_x_high(k, self.game.get_u8(at::ANCILLA_X_HI + j));
                self.game
                    .set_sprite_y_low(k, self.game.get_u8(at::ANCILLA_Y_LO + j));
                self.game
                    .set_sprite_y_high(k, self.game.get_u8(at::ANCILLA_Y_HI + j));
                self.game.set_sprite_cel_flags(k, 5);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                return;
            }
            self.game.set_sprite_ai_state(k, 1);
            self.game.set_sprite_scratch_b(k, 0);
            self.game.set_sprite_main_delay(k, 32);
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.check_damage_to_link(k);
        }
        let (x, y) = ring::place_of(self.game, k);
        if self.game.sprite(k).ai_state() == 0 {
            self.set_sprite_x(k, x);
            self.set_sprite_y(k, y);
            return;
        }
        self.check_damage_from_link(k);
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
            let (xv, yv) = self.aim_at_signed(k, x, y, 4);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
            if self
                .game
                .sprite(k)
                .x_low()
                .wrapping_sub(x as u8)
                .wrapping_add(8)
                < 16
                && self
                    .game
                    .sprite(k)
                    .y_low()
                    .wrapping_sub(y as u8)
                    .wrapping_add(8)
                    < 16
            {
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_cel_flags(k, 0xd);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 0x40);
            }
        }
        self.move_xy(k);
    }

    /// Stands like a statue, then hops in a circle of six. The last one is on its own.
    pub fn ring_knight(
        &mut self,
        slot: usize,
        stops_dash: &mut impl FnMut(&mut Self, usize),
        leaves_prize: &mut impl FnMut(&mut Self, usize),
    ) {
        const X_VELOCITY: [i8; 2] = [16, -16];
        const GRAPHICS: [u8; 5] = [5, 4, 3, 2, 1];
        if self.return_if_paused(slot) {
            return;
        }
        if self.game.sprite(slot).state() != 9 {
            let delay = self.game.sprite(slot).main_delay();
            if delay != 0 {
                self.game
                    .set_sprite_graphics(slot, GRAPHICS[usize::from(delay >> 3)]);
                return;
            }
            let remaining = self
                .game
                .get_u8(at::GARNISH_OVERWRITE_CURSOR)
                .wrapping_sub(1);
            self.game.set_u8(at::GARNISH_OVERWRITE_CURSOR, remaining);
            if remaining == 1 {
                for other in (0..6).rev() {
                    self.game.set_sprite_health(other, 48);
                    self.game.set_sprite_velocity_x(other, 0);
                    self.game.set_sprite_velocity_y(other, 0);
                    self.game.set_sprite_velocity_z(other, 0);
                }
            }
            self.game.set_sprite_state(slot, 0);
            if self.check_if_screen_is_clear() {
                leaves_prize(self, slot);
            }
            return;
        }
        self.move_xy(slot);
        self.move_z(slot);
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(4));
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_velocity_z(slot, 0);
            self.game.set_sprite_z(slot, 0);
            if self.game.get_u8(at::GARNISH_OVERWRITE_CURSOR) != 1
                && self.game.sprite(slot).scratch_a() != 0
            {
                self.game.set_sprite_velocity_z(slot, 48);
                self.sfx3(slot, 0x16);
            }
        }
        if self.game.sprite(slot).scratch_f() != 0 {
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
            self.game.set_sprite_ai_state(slot, 0);
            self.game.set_sprite_scratch_g(slot, 0);
        }
        if self.return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).scratch_a() == 0 {
            let delay = self.game.sprite(slot).main_delay();
            if delay == 0 {
                self.game
                    .set_sprite_scratch_a(slot, self.game.sprite(slot).scratch_a().wrapping_add(1));
                self.game.set_sprite_flags2(
                    slot,
                    (self.game.sprite(slot).flags2() & 0x7f).wrapping_sub(2),
                );
                self.game.set_sprite_deflection_bits(
                    slot,
                    self.game.sprite(slot).deflection_bits() & !4,
                );
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x40);
            } else {
                if delay == 64 {
                    self.game.set_u8(at::SOUND_EFFECT_1, 0x35);
                } else if delay < 64 {
                    let direction = usize::from(((delay >> 1) ^ slot as u8) & 1);
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityX,
                        X_VELOCITY[direction],
                    );
                    self.move_x(slot);
                    self.game.set_sprite_velocity_x(slot, 0);
                }
                self.check_damage_from_link(slot);
                if self.check_damage_same_layer(slot) {
                    self.nullify_hookshot_drag();
                    stops_dash(self, slot);
                }
            }
        } else if self.game.get_u8(at::GARNISH_OVERWRITE_CURSOR) == 1 {
            self.last_knight(slot);
        } else {
            self.check_damage_to_and_from_link(slot);
            if self.game.sprite(slot).ai_state() == 0 {
                let (target_x, target_y) = ring::place(self.game, slot);
                let velocity = self.project_speed_towards_location(slot, target_x, target_y, 16);
                self.game.set_sprite_velocity_x(slot, velocity.x);
                self.game.set_sprite_velocity_y(slot, velocity.y);
                self.game.set_u16(at::CUR_SPRITE_X, self.sprite_x(slot));
                self.game.set_u16(at::CUR_SPRITE_Y, self.sprite_y(slot));
                if target_x
                    .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                    .wrapping_add(2)
                    < 4
                    && target_y
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                        .wrapping_add(2)
                        < 4
                {
                    self.game.set_sprite_ai_state(slot, 1);
                }
            } else {
                let (x, y) = ring::place(self.game, slot);
                self.set_sprite_x(slot, x);
                self.set_sprite_y(slot, y);
            }
        }
    }

    /// Leaps after the hero and comes down on them.
    pub fn last_knight(&mut self, slot: usize) {
        self.game.set_sprite_cel_flags(slot, 7);
        let shake = self.game.sprite(slot).aux4_delay();
        self.game.set_u16(
            at::BG1_Y_OFFSET,
            if shake == 0 {
                0
            } else if shake & 1 != 0 {
                u16::MAX
            } else {
                1
            },
        );
        match self.game.sprite(slot).scratch_g() {
            0 => {
                self.check_damage_to_and_from_link(slot);
                if self.game.sprite(slot).main_delay() | self.game.sprite(slot).z() == 0 {
                    self.apply_speed_towards_link(slot, 32);
                    self.game.set_sprite_velocity_z(slot, 32);
                    self.game.set_sprite_scratch_g(slot, 1);
                    let link_x = self.game.get_u16(at::LINK_X_COORD);
                    let link_y = self.game.get_u16(at::LINK_Y_COORD);
                    self.game.set_sprite_scratch_b(slot, link_x as u8);
                    self.game.set_sprite_scratch_c(slot, (link_x >> 8) as u8);
                    self.game.set_sprite_scratch_e(slot, link_y as u8);
                    self.game
                        .set_sprite_head_direction(slot, (link_y >> 8) as u8);
                    self.sfx2(slot, 0x20);
                }
            }
            1 => {
                self.game.set_sprite_velocity_z(
                    slot,
                    self.game.sprite(slot).velocity_z().wrapping_add(3),
                );
                let collision = self.check_tile_collision(slot) != 0;
                self.get_16bit_coords(slot);
                let target_x = u16::from(self.game.sprite(slot).scratch_b())
                    | (u16::from(self.game.sprite(slot).scratch_c()) << 8);
                let target_y = u16::from(self.game.sprite(slot).scratch_e())
                    | (u16::from(self.game.sprite(slot).head_direction()) << 8);
                if collision
                    || target_x
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(16)
                        < 32
                        && target_y
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                            .wrapping_add(16)
                            < 32
                {
                    self.game.set_sprite_scratch_g(slot, 2);
                    self.game.set_sprite_main_delay(slot, 16);
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                }
            }
            2 => {
                self.game.set_sprite_velocity_z(slot, 0);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_scratch_g(slot, 3);
                }
            }
            _ => {
                self.game.set_sprite_velocity_z(slot, (-104_i8) as u8);
                if self.game.sprite(slot).signed_field(SpriteField::Z) >= 0 {
                    self.game.set_sprite_main_delay(slot, 32);
                    self.game.set_sprite_aux4_delay(slot, 32);
                    self.game.set_sprite_scratch_g(slot, 0);
                    self.sfx2(slot, 0x0c);
                }
            }
        }
    }

    /// Bursts out of the ground, flies through the air in waves, and digs itself in again.
    pub fn desert_worm(
        &mut self,
        slot: usize,
        breaks_out: &mut impl FnMut(&mut Self, usize),
        falls_apart: &mut impl FnMut(&mut Self, usize),
    ) {
        const Z_VELOCITY: [i8; 2] = [2, -2];
        const RANDOM_C: [u8; 8] = [0x68, 0x60, 0x70, 0x80, 0x90, 0xa0, 0xa8, 0x80];
        const RANDOM_B: [u8; 8] = [0x58, 0x50, 0x60, 0x70, 0x80, 0x90, 0xa0, 0x98];
        if self.return_if_paused(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.sprite(slot).main_delay() | self.game.sprite(slot).pause() == 0 {
                    self.game.set_sprite_main_delay(slot, 127);
                    self.game.set_sprite_ai_state(slot, 1);
                    self.sfx2(slot, 0x35);
                }
            }
            1 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    breaks_out(self, slot);
                    self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 0x13);
                    let random_b = usize::from(self.random() & 7);
                    let random_c = usize::from(self.random() & 7);
                    self.game.set_sprite_scratch_b(slot, RANDOM_B[random_b]);
                    self.game.set_sprite_scratch_c(slot, RANDOM_C[random_c]);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_velocity_z(slot, 24);
                    self.game.set_sprite_animation_clock(slot, 0);
                    self.game.set_sprite_scratch_g(slot, 0);
                    self.digs_in(slot);
                }
            }
            2 => {
                self.check_damage_to_and_from_link(slot);
                self.move_z(slot);
                if self.game.sprite(slot).animation_clock() == 0 {
                    let velocity = self.game.sprite(slot).velocity_z().wrapping_sub(1);
                    self.game.set_sprite_velocity_z(slot, velocity);
                    if velocity == 0 {
                        self.game.set_sprite_animation_clock(
                            slot,
                            self.game.sprite(slot).animation_clock().wrapping_add(1),
                        );
                    }
                } else if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                    let phase = usize::from(self.game.sprite(slot).scratch_g() & 1);
                    let velocity = self
                        .game
                        .sprite(slot)
                        .velocity_z()
                        .wrapping_add(Z_VELOCITY[phase] as u8);
                    self.game.set_sprite_velocity_z(slot, velocity);
                    if velocity == [16, 0xf0][phase] {
                        self.game.set_sprite_scratch_g(
                            slot,
                            self.game.sprite(slot).scratch_g().wrapping_add(1),
                        );
                    }
                }
                let x = self.sprite_x(slot);
                let y = self.sprite_y(slot);
                let target_x = u16::from(self.game.sprite(slot).scratch_b())
                    | (u16::from(self.game.sprite(slot).x_high()) << 8);
                let target_y = u16::from(self.game.sprite(slot).scratch_c())
                    | (u16::from(self.game.sprite(slot).y_high()) << 8);
                if x.wrapping_sub(target_x).wrapping_add(2) < 4
                    && y.wrapping_sub(target_y).wrapping_add(2) < 4
                {
                    self.game.set_sprite_ai_state(slot, 3);
                }
                let velocity = self.project_speed_towards_location(slot, target_x, target_y, 10);
                self.game.set_sprite_velocity_y(slot, velocity.y);
                self.game.set_sprite_velocity_x(slot, velocity.x);
                self.move_xy(slot);
            }
            3 => {
                self.check_damage_to_and_from_link(slot);
                self.move_xy(slot);
                self.move_z(slot);
                let z_velocity = self.game.sprite(slot).velocity_z();
                if (z_velocity.wrapping_add(20) as i8) >= 0 {
                    self.game
                        .set_sprite_velocity_z(slot, z_velocity.wrapping_sub(1));
                }
                if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 128);
                    self.digs_in(slot);
                }
            }
            4 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
                    let random_b = usize::from(self.random() & 7);
                    let random_c = usize::from(self.random() & 7);
                    self.game.set_sprite_x_low(slot, RANDOM_B[random_b]);
                    self.game.set_sprite_y_low(slot, RANDOM_C[random_c]);
                }
            }
            5 => falls_apart(self, slot),
            _ => {}
        }
    }

    fn digs_in(&mut self, slot: usize) {
        self.game
            .set_sprite_scratch_d(slot, self.game.sprite(slot).x_low());
        self.game
            .set_sprite_wall_collision(slot, self.game.sprite(slot).y_low());
        self.game.set_sprite_aux1_delay(slot, 74);
    }

    /// Rises out of the water in an arc and dives again. Its places are around its home.
    pub fn water_serpent(&mut self, k: usize, ripples: &mut impl FnMut(&mut Self, usize)) {
        let state = self.game.sprite(k).ai_state();
        const Y: [i8; 9] = [0, -32, -32, 0, 32, 32, 32, 0, -32];
        const X: [i8; 9] = [0, 0, 32, 32, 32, 0, -32, -32, -32];
        const DIR: [u8; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
        self.get_16bit_coords(k);
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.check_damage_to_and_from_link(k);
        let old = self.game.sprite(k).velocity_y();
        self.game
            .set_sprite_velocity_y(k, old.wrapping_add(self.game.sprite(k).velocity_z()));
        self.move_xy(k);
        self.game.set_sprite_velocity_y(k, old);
        match state {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let j = DIR[(self.random() & 7) as usize];
                    if j != self.game.sprite(k).scratch_d() {
                        let x = u16::from_le_bytes([
                            self.game.sprite(k).scratch_a(),
                            self.game.sprite(k).scratch_b(),
                        ])
                        .wrapping_add_signed(X[j as usize] as i16);
                        let y = u16::from_le_bytes([
                            self.game.sprite(k).scratch_c(),
                            self.game.sprite(k).head_direction(),
                        ])
                        .wrapping_add_signed(Y[j as usize] as i16);
                        self.set_serpent_aim(k, (x, y));
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_velocity_x(k, 0);
                        self.game.set_sprite_velocity_y(k, 0);
                        self.game.set_sprite_velocity_z(k, (-15i8) as u8);
                        ripples(self, k);
                    }
                }
            }
            1 => {
                if self.game.sprite(k).subtype2() & 3 == 0 {
                    let z = self.game.sprite(k).velocity_z().wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 0 {
                        self.game.set_sprite_ai_state(k, 2);
                    }
                    let (x, y) = self.serpent_aims(k);
                    self.approach_target_speed(k, x, y);
                }
            }
            2 => {
                let j = (self.game.sprite(k).scratch_g() & 1) as usize;
                let z = self
                    .game
                    .sprite(k)
                    .velocity_z()
                    .wrapping_add_signed([2, -2][j]);
                self.game.set_sprite_velocity_z(k, z);
                if z == [12, (-12i8) as u8][j] {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
                }
                let (x, y) = self.serpent_aim(k);
                if self
                    .game
                    .get_u16(at::CUR_SPRITE_X)
                    .wrapping_sub(x)
                    .wrapping_add(8)
                    < 16
                    && self
                        .game
                        .get_u16(at::CUR_SPRITE_Y)
                        .wrapping_sub(y)
                        .wrapping_add(8)
                        < 16
                {
                    self.game.set_sprite_ai_state(k, 3);
                }
                let (xv, yv) = self.serpent_aims(k);
                self.game.set_sprite_velocity_x(k, xv);
                self.game.set_sprite_velocity_y(k, yv);
            }
            3 => {
                if self.game.sprite(k).subtype2() & 3 == 0 {
                    let z = self.game.sprite(k).velocity_z().wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 16 {
                        self.game.set_sprite_ai_state(k, 4);
                        ripples(self, k);
                        self.game.set_sprite_y_high(k, 128);
                        self.game.set_sprite_main_delay(k, 80);
                    }
                    self.approach_target_speed(k, 0, 0);
                }
            }
            4 if self.game.sprite(k).main_delay() == 0 => {
                let j = DIR[(self.random() & 7) as usize];
                self.game.set_sprite_scratch_d(k, j);
                let x = u16::from_le_bytes([
                    self.game.sprite(k).scratch_a(),
                    self.game.sprite(k).scratch_b(),
                ])
                .wrapping_add_signed(X[j as usize] as i16);
                let y = u16::from_le_bytes([
                    self.game.sprite(k).scratch_c(),
                    self.game.sprite(k).head_direction(),
                ])
                .wrapping_add_signed(Y[j as usize] as i16);
                self.set_sprite_x(k, x);
                self.set_sprite_y(k, y);
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_main_delay(k, 48);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
                self.game.set_sprite_velocity_z(k, 0);
            }
            _ => {}
        }
    }

    fn serpent_aim(&self, k: usize) -> (u16, u16) {
        let [x, x_high, y, y_high] = SERPENT_AIMS.map(|part| self.game.get_u8(part + k));
        (
            u16::from_le_bytes([x, x_high]),
            u16::from_le_bytes([y, y_high]),
        )
    }

    fn set_serpent_aim(&mut self, k: usize, (x, y): (u16, u16)) {
        let ([x, x_high], [y, y_high]) = (x.to_le_bytes(), y.to_le_bytes());
        for (part, value) in SERPENT_AIMS.into_iter().zip([x, x_high, y, y_high]) {
            self.game.set_u8(part + k, value);
        }
    }

    fn serpent_aims(&mut self, k: usize) -> (u8, u8) {
        let (x, y) = self.serpent_aim(k);
        self.aim_at(k, (x, y), 15)
    }
}
