//! A warlock who comes and goes as a shadow, and throws what can be struck back
//! at him.

use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::{Sprite, SpriteHitBox, SpriteHooks};
use z3_engine::sprite_state::SpriteField;

/// What a quest shows and tells while the warlock fights.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Warlock {
    /// Speaks as the fight begins.
    Greets,
    /// Speaks before there are three of him.
    Boasts,
    /// Turns into a shadow, or back. Each of three has colors of his own.
    Fades(usize),
    /// Leaves an image of himself behind, in some colors if he has any.
    Trails(Option<u8>),
    /// Calls lightning.
    Strikes,
    /// What was in him comes out.
    ShowsItself,
    /// Everything grows dark.
    Dims,
    /// The fight is over.
    Leaves,
}

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// A warlock: comes as a shadow, throws a `bolt`, and goes on elsewhere. The
    /// last time there are three of him.
    pub fn warlock(
        &mut self,
        k: usize,
        bolt: u8,
        is_last: bool,
        does: &mut impl FnMut(&mut Self, usize, Warlock),
    ) {
        const G3: [u8; 7] = [0, 8, 10, 2, 2, 6, 4];
        const T4: [u8; 16] = [
            0xb8, 0x78, 0x58, 0x48, 0x48, 0x48, 0x58, 0x78, 0xb8, 0xb8, 0xb8, 0x90, 0x70, 0x70,
            0x90, 0xa0,
        ];
        const T3: [u8; 16] = [
            0x38, 0x38, 0x38, 0x58, 0x78, 0x98, 0xb8, 0xb8, 0xb8, 0x98, 0x58, 0x58, 0x60, 0x90,
            0x98, 0x78,
        ];
        const G2: [u8; 5] = [16, 15, 14, 13, 12];
        const T2: [u8; 6] = [30, 24, 12, 0, 6, 18];
        const T1: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 6, 5, 4, 3, 2, 1, 0, 0, 0];
        const T0: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0];
        const G1: [u8; 6] = [2, 10, 8, 0, 4, 6];
        const DIR: [u8; 25] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 0, 1, 1, 4, 4, 0, 2, 2, 4, 4, 3, 2, 2,
        ];
        const TAB6: [u8; 2] = [9, 11];
        const TAB5: [i8; 2] = [32, -32];
        const G0: [u8; 5] = [12, 13, 14, 15, 16];
        const START: [u8; 2] = [1, 6];
        if self.game.sprite(k).pause() != 0 {
            self.game.set_sprite_main_delay(k, 32);
            self.game.set_sprite_graphics(k, 0);
            self.game.set_sprite_scratch_d(k, 3);
        }
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match self.game.sprite(k).ai_state() {
            0 => self
                .game
                .set_sprite_ai_state(k, START[usize::from(is_last)]),
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    does(self, k, Warlock::Greets);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            2 => {
                self.game.set_u8(at::GARNISH_OVERWRITE_CURSOR, 0);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 255);
                } else {
                    self.game.set_sprite_graphics(k, G0[(d >> 3) as usize]);
                }
            }
            3 => {
                let d = self.game.sprite(k).main_delay();
                if d == 192 {
                    self.sfx3(k, 0x27);
                }
                if !(16..239).contains(&d) {
                    let index = if is_last { k } else { 2 };
                    does(self, k, Warlock::Fades(index));
                } else if k == 0 {
                    self.check_damage_to_and_from_link(k);
                    self.game.set_sprite_ignore_projectile(k, 0);
                }
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 39);
                    return;
                }
                if d >= 128 {
                    self.apply_speed_towards_link(k, 2);
                    let ix = ((self.game.sprite(k).signed_field(SpriteField::VelocityY) as isize
                        + 2)
                        * 5
                        + 2
                        + self.game.sprite(k).signed_field(SpriteField::VelocityX) as isize)
                        as usize;
                    self.game.set_sprite_scratch_d(k, DIR[ix]);
                    self.apply_speed_towards_link(k, 32);
                    if self.game.sprite(k).subtype() == 4 {
                        self.game.set_sprite_scratch_d(k, 3);
                    }
                } else if d == 112 {
                    self.warlock_attacks(k, bolt, is_last, does);
                }
                let j = (d >> 4) as usize;
                self.game.set_sprite_scratch_a(k, T0[j]);
                let t = T1[j];
                self.game.set_sprite_head_direction(
                    k,
                    if t == 0 {
                        0
                    } else {
                        t + T2[self.game.sprite(k).scratch_d() as usize]
                    },
                );
                self.game
                    .set_sprite_graphics(k, G1[self.game.sprite(k).scratch_d() as usize] + T0[j]);
            }
            4 => {
                let d = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, d);
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 5);
                    let j = if self.game.sprite(k).subtype() == 4 {
                        4
                    } else {
                        (self.random() & 15) as usize
                    };
                    self.game.set_sprite_scratch_c(k, T3[j]);
                    self.game.set_sprite_scratch_e(k, T4[j]);
                    self.game.set_sprite_scratch_g(k, 8);
                } else {
                    self.game.set_sprite_graphics(k, G2[(d >> 3) as usize]);
                }
            }
            5 => {
                let tx = self.game.sprite(k).scratch_c();
                let ty = self.game.sprite(k).scratch_e();
                if self.game.sprite(k).x_low().wrapping_sub(tx).wrapping_add(7) < 14
                    && self.game.sprite(k).y_low().wrapping_sub(ty).wrapping_add(7) < 14
                {
                    self.game.set_sprite_x_low(k, tx);
                    self.game.set_sprite_y_low(k, ty);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 39);
                    return;
                }
                let x = (u16::from(self.game.sprite(k).x_high()) << 8) | u16::from(tx);
                let y = (u16::from(self.game.sprite(k).y_high()) << 8) | u16::from(ty);
                let speed = self.game.sprite(k).scratch_g();
                let (xv, yv) = self.aim_at_signed(k, x, y, speed);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                if self.game.sprite(k).scratch_g() < 64 {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g() + 1);
                }
                self.move_xy(k);
            }
            6 => {
                if self.game.sprite(k).main_delay() == 0 {
                    does(self, k, Warlock::Boasts);
                    self.game.set_sprite_ai_state(k, 7);
                    self.game.set_sprite_main_delay(k, 80);
                }
            }
            7 => {
                let d = self.game.sprite(k).main_delay();
                if self.game.sprite(k).animation_clock() != 0 {
                    if d == 0 {
                        self.game.set_sprite_ai_state(k, 3);
                        self.game.set_sprite_main_delay(k, 32);
                    } else {
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, TAB5[k - 1]);
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityY,
                            self.game
                                .sprite(k)
                                .signed_field(SpriteField::VelocityY)
                                .wrapping_add(2),
                        );
                        self.move_xy(k);
                        does(self, k, Warlock::Trails(Some(4)));
                    }
                } else if d == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 32);
                } else if d == 64 {
                    self.game.set_u8(at::SOUND_EFFECT_2, 0x28);
                    self.game.set_u8(at::TMP_COUNTER, 1);
                    for n in (0..2).rev() {
                        let own = self.game.sprite(k).kind();
                        if let Some(j) = self.spawn_below(k, own, 2) {
                            self.game.set_sprite_flags3(j, TAB6[n]);
                            self.game.set_sprite_animation_clock(j, TAB6[n] & 15);
                            self.game.set_sprite_cel_flags(j, TAB6[n] & 15);
                            self.game
                                .set_sprite_ai_state(j, self.game.sprite(k).ai_state());
                            self.game.set_sprite_main_delay(j, 32);
                        }
                        self.game.set_u8(
                            at::TMP_COUNTER,
                            self.game.get_u8(at::TMP_COUNTER).wrapping_sub(1),
                        );
                    }
                }
            }
            8 => {
                self.game.set_u8(at::FLAG_BLOCK_LINK_MENU, 2);
                self.game.set_sprite_head_direction(k, 0);
                let d = self.game.sprite(k).main_delay();
                if d >= 64 {
                    self.game
                        .set_sprite_hit_timer(k, self.game.sprite(k).hit_timer() | 0xe0);
                } else {
                    if d == 1 {
                        does(self, k, Warlock::ShowsItself);
                    }
                    self.game.set_sprite_hit_timer(k, 0);
                    self.game.set_sprite_graphics(k, 17);
                }
            }
            9 => {
                self.game.set_sprite_head_direction(k, 0);
                let x = self.sprite_x(0);
                let y = self.sprite_y(0);
                if self.sprite_x(k).wrapping_sub(x).wrapping_add(4) < 8
                    && self.sprite_y(k).wrapping_sub(y).wrapping_add(4) < 8
                {
                    self.game.set_sprite_state(k, 0);
                }
                let speed = 32;
                let (xv, yv) = self.aim_at_signed(k, x, y, speed);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                self.move_xy(k);
                does(self, k, Warlock::Trails(None));
            }
            10 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_state(k, 0);
                    does(self, k, Warlock::Leaves);
                }
                if d < 16 {
                    does(self, k, Warlock::Dims);
                }
                let mut z = self.game.sprite(k).velocity_z();
                if z != 0xff {
                    z = z.wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                }
                let j = u16::from(self.game.sprite(k).subpixel_z()) + u16::from(z);
                self.game.set_sprite_subpixel_z(k, j as u8);
                if j & 0x100 != 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if s == 7 {
                        self.game.set_sprite_subtype2(k, 0);
                        self.sfx2(k, 4);
                    }
                }
                self.game
                    .set_sprite_graphics(k, G3[self.game.sprite(k).subtype2() as usize]);
            }
            _ => {}
        }
    }

    /// Throws a bolt, or calls lightning each fifth time.
    pub fn warlock_attacks(
        &mut self,
        k: usize,
        bolt: u8,
        is_last: bool,
        does: &mut impl FnMut(&mut Self, usize, Warlock),
    ) {
        const X: [i8; 6] = [0, 10, 8, 0, -10, -10];
        const Y: [i8; 6] = [-9, -2, -2, -9, -2, -2];
        if k == 0 {
            let s = self.game.sprite(k).subtype().wrapping_add(1);
            self.game
                .set_sprite_subtype(k, if is_last { s & 3 } else { s });
        }
        if self.game.sprite(k).subtype() == 5 {
            self.game.set_sprite_subtype(k, 0);
            self.sfx3(k, 0x26);
            for _ in 0..4 {
                does(self, k, Warlock::Strikes);
            }
        } else if let Some((j, from)) = self.spawn_from(k, bolt) {
            self.sfx3(k, 0x29);
            let i = self.game.sprite(k).scratch_d() as usize;
            self.set_sprite_x(j, from.r0_x.wrapping_add_signed(X[i] as i16));
            self.set_sprite_y(j, from.r2_y.wrapping_add_signed(Y[i] as i16));
            self.game
                .set_sprite_ignore_projectile(j, self.game.sprite(j).y_high());
            self.game
                .set_sprite_velocity_x(j, self.game.sprite(k).velocity_x());
            self.game
                .set_sprite_velocity_y(j, self.game.sprite(k).velocity_y());
            if self.game.sprite(k).subtype() >= 2 && self.random() & 1 == 0 {
                self.game.set_sprite_scratch_b(j, 1);
                self.game.set_sprite_main_delay(j, 32);
            }
        }
    }

    /// Bursts into six sparks.
    pub fn six_sparks(&mut self, k: usize, spark: u8) {
        const XV: [i8; 6] = [0, 24, 24, 0, -24, -24];
        const YV: [i8; 6] = [-32, -16, 16, 32, 16, -16];
        self.sfx3(k, 0x36);
        self.game.set_u8(at::TMP_COUNTER, 5);
        loop {
            let i = self.game.get_u8(at::TMP_COUNTER) as usize;
            if let Some((j, from)) = self.spawn_from(k, spark) {
                self.set_sprite_x(j, from.r0_x.wrapping_add(4));
                self.set_sprite_y(j, from.r2_y.wrapping_add(4));
                self.game
                    .set_sprite_flags3(j, self.game.sprite(j).flags3() & !1 | 0x40);
                self.game.set_sprite_cel_flags(j, 4);
                self.game.set_sprite_aux1_delay(j, 4);
                self.game.set_sprite_flags4(j, 20);
                self.game.set_sprite_scratch_c(j, 20);
                self.game.set_sprite_scratch_e(j, 20);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, XV[i]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, YV[i]);
            }
            let n = self.game.get_u8(at::TMP_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::TMP_COUNTER, n);
            if (n as i8) < 0 {
                break;
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 0);
    }

    /// What the warlock throws. Struck, one kind flies back and hurts him, who has
    /// slot 0, and the other bursts.
    pub fn warlock_bolt(&mut self, k: usize, spark: u8) {
        let seeker = self.game.sprite(k).scratch_b() != 0;
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.move_xy(k);
        if self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, 0);
            if seeker {
                self.sfx3(k, 0x36);
                self.six_sparks(k, spark);
                return;
            }
        }
        if self.game.sprite(k).scratch_a() != 0 && self.game.sprite(0).ignore_projectile() == 0 {
            let mut hb = SpriteHitBox {
                r0_xlo: self.game.sprite(k).x_low(),
                r8_xhi: self.game.sprite(k).x_high(),
                r1_ylo: self.game.sprite(k).y_low(),
                r9_yhi: self.game.sprite(k).y_high(),
                r2: 15,
                r3: 15,
                ..Default::default()
            };
            self.setup_sprite_hit_box(0, &mut hb);
            if Sprite::<H>::check_if_hit_boxes_overlap(&hb) {
                self.give_damage(0, 16, 0xa0);
                self.game.set_sprite_state(k, 0);
                self.game.set_sprite_signed_field(
                    0,
                    SpriteField::RecoilX,
                    self.game.sprite(k).signed_field(SpriteField::VelocityX),
                );
                self.game.set_sprite_signed_field(
                    0,
                    SpriteField::RecoilY,
                    self.game.sprite(k).signed_field(SpriteField::VelocityY),
                );
            }
        } else {
            self.check_damage_to_link(k);
            if self.check_damage_from_link(k) & 1 != 0 {
                if seeker {
                    self.game.set_sprite_state(k, 0);
                    self.sfx3(k, 0x36);
                    self.six_sparks(k, spark);
                    return;
                }
                self.sfx2(k, 5);
                self.sfx3(k, 0x29);
                self.apply_speed_towards_link(k, 0x30);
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
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
                self.game
                    .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
            }
        }
        if ((k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 3) != 0 || seeker {
            return;
        }
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            self.game.set_sprite_main_delay(j, 15);
            self.game.set_sprite_ai_state(j, 15);
            self.game
                .set_sprite_scratch_b(j, self.game.sprite(k).scratch_b());
        }
    }

    /// What is left behind a bolt, and soon gone.
    pub fn bolt_trail(&mut self, k: usize) {
        const GFX: [u8; 16] = [2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 0, 0, 0, 0];
        if self.return_if_inactive(k) {
            return;
        }
        let d = self.game.sprite(k).main_delay();
        self.game.set_sprite_ignore_projectile(k, d);
        if d == 0 {
            self.game.set_sprite_state(k, 0);
        } else if d == 6 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 64);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 64);
            self.move_xy(k);
        }
        self.game.set_sprite_graphics(k, GFX[d as usize]);
    }
}
