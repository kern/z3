//! A warlock who comes and goes as a shadow, and throws what can be struck back
//! at him.

use crate::natives::Mind;
use crate::natives::words::{FLICKERS, GONE, OFTEN, UNTOUCHABLE, noise, voice};
use z3_engine::characters::sprite::{Sprite, SpriteHitBox, SpriteHooks};
use z3_engine::characters::sprite_state::SpriteField;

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
        const IS_SEEN: std::ops::Range<u8> = 16..239;
        const AIMS_UNTIL: u8 = 128;
        /// The ways that he looks, for each speed up, down and across.
        const ROW: isize = 5;
        /// The place of the last one of five: he throws lightning there.
        const LAST: u8 = 4;
        const STEP: u8 = 16;
        const SLOWEST: u8 = 8;
        const FASTEST: u8 = 64;
        /// The colors of his image.
        const IMAGE: u8 = 4;
        const PALETTE: u8 = 15;
        const FLICKERS_UNTIL: u8 = 64;
        const DIMS_FROM: u8 = 16;
        /// What it does, in this order.
        const BEGINS: u8 = 0;
        const GREETS: u8 = 1;
        const APPEARS: u8 = 2;
        const ATTACKS: u8 = 3;
        const FADES: u8 = 4;
        const GOES: u8 = 5;
        const BOASTS: u8 = 6;
        const SPLITS: u8 = 7;
        const IS_BEATEN: u8 = 8;
        const JOINS: u8 = 9;
        const LEAVES: u8 = 10;
        /// Turns that they take.
        const PAUSE: u8 = 32;
        const ATTACKS_FOR: u8 = 32;
        const FADES_FOR: u8 = 39;
        const APPEARS_FOR: u8 = 39;
        const SPLITS_FOR: u8 = 80;
        const SPLITS_PAUSE: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 7;
        const NEAR_Y: u8 = 7;
        const CLOSE_X: u16 = 4;
        const CLOSE_Y: u16 = 4;
        const LOOK: u8 = 17;
        const SPEED: u8 = 32;
        const FACES_US: u8 = 3;
        const WARPS: u8 = 0x28;
        /// After so many times something else happens.
        const TIMES: u8 = 7;
        const GATHERS_AT: u8 = 192;
        const WARLOCK_ATTACKS_AT: u8 = 112;
        const SPLITS_AT: u8 = 64;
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
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game.set_sprite_graphics(k, 0);
            self.game.set_sprite_scratch_d(k, FACES_US);
        }
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match self.game.sprite(k).ai_state() {
            BEGINS => self
                .game
                .set_sprite_ai_state(k, START[usize::from(is_last)]),
            GREETS => {
                if self.game.sprite(k).main_delay() == 0 {
                    does(self, k, Warlock::Greets);
                    self.game.set_sprite_ai_state(k, ATTACKS);
                    self.game.set_sprite_main_delay(k, ATTACKS_FOR);
                }
            }
            APPEARS => {
                self.game.cast_mut().next_garnish = 0;
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, ATTACKS);
                    self.game.set_sprite_main_delay(k, u8::MAX);
                } else {
                    self.game.set_sprite_graphics(k, G0[(d / STAYS) as usize]);
                }
            }
            ATTACKS => {
                let d = self.game.sprite(k).main_delay();
                if d == GATHERS_AT {
                    self.sfx3(k, voice::GATHERS);
                }
                if !IS_SEEN.contains(&d) {
                    let index = if is_last { k } else { 2 };
                    does(self, k, Warlock::Fades(index));
                } else if k == 0 {
                    self.check_damage_to_and_from_link(k);
                    self.game.set_sprite_ignore_projectile(k, 0);
                }
                if d == 0 {
                    self.game.set_sprite_ai_state(k, FADES);
                    self.game.set_sprite_main_delay(k, FADES_FOR);
                    return;
                }
                if d >= AIMS_UNTIL {
                    self.apply_speed_towards_link(k, 2);
                    let ix = ((self.game.sprite(k).signed_field(SpriteField::VelocityY) as isize
                        + 2)
                        * ROW
                        + 2
                        + self.game.sprite(k).signed_field(SpriteField::VelocityX) as isize)
                        as usize;
                    self.game.set_sprite_scratch_d(k, DIR[ix]);
                    self.apply_speed_towards_link(k, SPEED);
                    if self.game.sprite(k).subtype() == LAST {
                        self.game.set_sprite_scratch_d(k, FACES_US);
                    }
                } else if d == WARLOCK_ATTACKS_AT {
                    self.warlock_attacks(k, bolt, is_last, does);
                }
                let j = (d / STEP) as usize;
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
            FADES => {
                let d = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, d);
                if d == 0 {
                    self.game.set_sprite_ai_state(k, GOES);
                    let j = if self.game.sprite(k).subtype() == LAST {
                        usize::from(LAST)
                    } else {
                        usize::from(self.random()) % T3.len()
                    };
                    self.game.set_sprite_scratch_c(k, T3[j]);
                    self.game.set_sprite_scratch_e(k, T4[j]);
                    self.game.set_sprite_scratch_g(k, SLOWEST);
                } else {
                    self.game.set_sprite_graphics(k, G2[(d / STAYS) as usize]);
                }
            }
            GOES => {
                let tx = self.game.sprite(k).scratch_c();
                let ty = self.game.sprite(k).scratch_e();
                if self
                    .game
                    .sprite(k)
                    .x_low()
                    .wrapping_sub(tx)
                    .wrapping_add(NEAR_X)
                    < NEAR_X * 2
                    && self
                        .game
                        .sprite(k)
                        .y_low()
                        .wrapping_sub(ty)
                        .wrapping_add(NEAR_Y)
                        < NEAR_Y * 2
                {
                    self.game.set_sprite_x_low(k, tx);
                    self.game.set_sprite_y_low(k, ty);
                    self.game.set_sprite_ai_state(k, APPEARS);
                    self.game.set_sprite_main_delay(k, APPEARS_FOR);
                    return;
                }
                let x = u16::from_le_bytes([tx, self.game.sprite(k).x_high()]);
                let y = u16::from_le_bytes([ty, self.game.sprite(k).y_high()]);
                let speed = self.game.sprite(k).scratch_g();
                let (xv, yv) = self.aim_at_signed(k, x, y, speed);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                if self.game.sprite(k).scratch_g() < FASTEST {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g() + 1);
                }
                self.move_xy(k);
            }
            BOASTS => {
                if self.game.sprite(k).main_delay() == 0 {
                    does(self, k, Warlock::Boasts);
                    self.game.set_sprite_ai_state(k, SPLITS);
                    self.game.set_sprite_main_delay(k, SPLITS_FOR);
                }
            }
            SPLITS => {
                let d = self.game.sprite(k).main_delay();
                if self.game.sprite(k).animation_clock() != 0 {
                    if d == 0 {
                        self.game.set_sprite_ai_state(k, ATTACKS);
                        self.game.set_sprite_main_delay(k, ATTACKS_FOR);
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
                        does(self, k, Warlock::Trails(Some(IMAGE)));
                    }
                } else if d == 0 {
                    self.game.set_sprite_ai_state(k, ATTACKS);
                    self.game.set_sprite_main_delay(k, ATTACKS_FOR);
                } else if d == SPLITS_AT {
                    self.game.sounds_mut().effect_b = WARPS;
                    self.game.cast_mut().counter = 1;
                    for n in (0..2).rev() {
                        let own = self.game.sprite(k).kind();
                        if let Some(j) = self.spawn_below(k, own, 2) {
                            self.game.set_sprite_flags3(j, TAB6[n]);
                            self.game.set_sprite_animation_clock(j, TAB6[n] & PALETTE);
                            self.game.set_sprite_cel_flags(j, TAB6[n] & PALETTE);
                            self.game
                                .set_sprite_ai_state(j, self.game.sprite(k).ai_state());
                            self.game.set_sprite_main_delay(j, SPLITS_PAUSE);
                        }
                        self.game.cast_mut().counter = self.game.cast().counter.wrapping_sub(1);
                    }
                }
            }
            IS_BEATEN => {
                self.game.menu_mut().is_blocked = 2;
                self.game.set_sprite_head_direction(k, 0);
                let d = self.game.sprite(k).main_delay();
                if d >= FLICKERS_UNTIL {
                    self.game
                        .set_sprite_hit_timer(k, self.game.sprite(k).hit_timer() | FLICKERS);
                } else {
                    if d == 1 {
                        does(self, k, Warlock::ShowsItself);
                    }
                    self.game.set_sprite_hit_timer(k, 0);
                    self.game.set_sprite_graphics(k, LOOK);
                }
            }
            JOINS => {
                self.game.set_sprite_head_direction(k, 0);
                let x = self.sprite_x(0);
                let y = self.sprite_y(0);
                if self.sprite_x(k).wrapping_sub(x).wrapping_add(CLOSE_X) < CLOSE_X * 2
                    && self.sprite_y(k).wrapping_sub(y).wrapping_add(CLOSE_Y) < CLOSE_Y * 2
                {
                    self.game.set_sprite_state(k, GONE);
                }
                let speed = SPEED;
                let (xv, yv) = self.aim_at_signed(k, x, y, speed);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                self.move_xy(k);
                does(self, k, Warlock::Trails(None));
            }
            LEAVES => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_state(k, GONE);
                    does(self, k, Warlock::Leaves);
                }
                if d < DIMS_FROM {
                    does(self, k, Warlock::Dims);
                }
                let mut z = self.game.sprite(k).velocity_z();
                if z != u8::MAX {
                    z = z.wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                }
                let j = u16::from(self.game.sprite(k).subpixel_z()) + u16::from(z);
                self.game.set_sprite_subpixel_z(k, j as u8);
                if j > u16::from(u8::MAX) {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if s == TIMES {
                        self.game.set_sprite_subtype2(k, 0);
                        self.sfx2(k, noise::CHIRPS);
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
        /// Each time it gets so far he calls lightning.
        const LIGHTNING: u8 = 5;
        const ROUND: u8 = 4;
        /// Turns that they take.
        const PAUSE: u8 = 32;
        const X: [i8; 6] = [0, 10, 8, 0, -10, -10];
        const Y: [i8; 6] = [-9, -2, -2, -9, -2, -2];
        if k == 0 {
            let s = self.game.sprite(k).subtype().wrapping_add(1);
            self.game
                .set_sprite_subtype(k, if is_last { s % ROUND } else { s });
        }
        if self.game.sprite(k).subtype() == LIGHTNING {
            self.game.set_sprite_subtype(k, 0);
            self.sfx3(k, voice::BLAZES);
            for _ in 0..4 {
                does(self, k, Warlock::Strikes);
            }
        } else if let Some((j, from)) = self.spawn_from(k, bolt) {
            self.sfx3(k, voice::CASTS);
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
                self.game.set_sprite_main_delay(j, PAUSE);
            }
        }
    }

    /// Bursts into six sparks.
    pub fn six_sparks(&mut self, k: usize, spark: u8) {
        const LAST: u8 = 5;
        /// Turns that they take.
        const HURTS_AFTER: u8 = 4;
        const COLOR: u8 = 4;
        const REACH: u8 = 20;
        const LASTS: u8 = 20;
        const ASIDE: u16 = 4;
        const BELOW: u16 = 4;
        const XV: [i8; 6] = [0, 24, 24, 0, -24, -24];
        const YV: [i8; 6] = [-32, -16, 16, 32, 16, -16];
        self.sfx3(k, voice::SPLITS);
        self.game.cast_mut().counter = LAST;
        loop {
            let i = self.game.cast().counter as usize;
            if let Some((j, from)) = self.spawn_from(k, spark) {
                self.set_sprite_x(j, from.r0_x.wrapping_add(ASIDE));
                self.set_sprite_y(j, from.r2_y.wrapping_add(BELOW));
                self.game
                    .set_sprite_flags3(j, self.game.sprite(j).flags3() & !1 | UNTOUCHABLE);
                self.game.set_sprite_cel_flags(j, COLOR);
                self.game.set_sprite_aux1_delay(j, HURTS_AFTER);
                self.game.set_sprite_flags4(j, REACH);
                self.game.set_sprite_scratch_c(j, LASTS);
                self.game.set_sprite_scratch_e(j, LASTS);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityX, XV[i]);
                self.game
                    .set_sprite_signed_field(j, SpriteField::VelocityY, YV[i]);
            }
            let n = self.game.cast().counter.wrapping_sub(1);
            self.game.cast_mut().counter = n;
            if (n as i8) < 0 {
                break;
            }
        }
        self.game.cast_mut().counter = 0;
    }

    /// What the warlock throws. Struck, one kind flies back and hurts him, who has
    /// slot 0, and the other bursts.
    pub fn warlock_bolt(&mut self, k: usize, spark: u8) {
        const SIZE: u8 = 15;
        /// How hard it hits him: the engine's number, and for so long.
        const BLOW: u8 = 16;
        const BLOW_FOR: u8 = 0xa0;
        /// The stage of what it leaves behind.
        const TRAIL: u8 = 15;
        /// Turns that they take.
        const PAUSE: u8 = 15;
        const SPEED: u8 = 0x30;
        let seeker = self.game.sprite(k).scratch_b() != 0;
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.move_xy(k);
        if self.check_tile_collision(k) != 0 {
            self.game.set_sprite_state(k, GONE);
            if seeker {
                self.sfx3(k, voice::SPLITS);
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
                r2: SIZE,
                r3: SIZE,
                ..Default::default()
            };
            self.setup_sprite_hit_box(0, &mut hb);
            if Sprite::<H>::check_if_hit_boxes_overlap(&hb) {
                self.give_damage(0, BLOW, BLOW_FOR);
                self.game.set_sprite_state(k, GONE);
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
                    self.game.set_sprite_state(k, GONE);
                    self.sfx3(k, voice::SPLITS);
                    self.six_sparks(k, spark);
                    return;
                }
                self.sfx2(k, noise::TINKLES);
                self.sfx3(k, voice::CASTS);
                self.apply_speed_towards_link(k, SPEED);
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
        if !self.is_turn_of(k, OFTEN) || seeker {
            return;
        }
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            self.game.set_sprite_main_delay(j, PAUSE);
            self.game.set_sprite_ai_state(j, TRAIL);
            self.game
                .set_sprite_scratch_b(j, self.game.sprite(k).scratch_b());
        }
    }

    /// What is left behind a bolt, and soon gone.
    pub fn bolt_trail(&mut self, k: usize) {
        const SIGNED_FIELD_AT: u8 = 6;
        const SPEED_X: i8 = 64;
        const SPEED_Y: i8 = 64;
        const GFX: [u8; 16] = [2, 2, 2, 2, 2, 2, 2, 1, 1, 1, 1, 1, 0, 0, 0, 0];
        if self.return_if_inactive(k) {
            return;
        }
        let d = self.game.sprite(k).main_delay();
        self.game.set_sprite_ignore_projectile(k, d);
        if d == 0 {
            self.game.set_sprite_state(k, GONE);
        } else if d == SIGNED_FIELD_AT {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, SPEED_X);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, SPEED_Y);
            self.move_xy(k);
        }
        self.game.set_sprite_graphics(k, GFX[d as usize]);
    }
}
