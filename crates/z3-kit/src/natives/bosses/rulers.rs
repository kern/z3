//! Most rulers of dungeons.

use crate::natives::orbit::{ring, swing};
use crate::natives::words::{
    ACROSS, BURSTS, DOWN_OR_UP, FLICKERS, GONE, HARMLESS, HIT_TURNS, IS_HARD, LIVES, OFTEN,
    QUARTER, REGULARLY, SELDOM, UNTOUCHABLE, WAYS, noise, voice,
};
use crate::natives::{Mind, SERPENT_AIMS};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Bones that leap onto the hero, and lie in a heap when they are hit.
    pub fn bone_knight(&mut self, k: usize) {
        /// The engine's table of what each of so many blows does, and the eighth of them.
        const BLOWS: usize = 16;
        const EIGHTH: usize = 8;
        const HIGH: u8 = 144;
        const LOOKS_LONGER: u8 = 64;
        const STIRS: u8 = 32;
        const FAST: i8 = 24;
        const FALLS_UNTIL: u8 = 224;
        const SHAKING: [u8; 2] = [1, 4];
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const DROPS: u8 = 1;
        const STANDS: u8 = 2;
        const LOOKS: u8 = 3;
        const CROUCHES: u8 = 4;
        const LEAPS: u8 = 5;
        const IS_IN_PIECES: u8 = 6;
        const GETS_UP: u8 = 7;
        /// Turns that they take.
        const STANDS_FOR: u8 = 63;
        const LOOKS_FOR: u8 = 127;
        const CROUCHES_FOR: u8 = 32;
        const GETS_UP_FOR: u8 = 80;
        const LEAPS_FOR: u8 = 32;
        const LANDED_FOR: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LOOK: u8 = 3;
        const SPEED: u8 = 16;
        const REACH: u8 = 9;
        /// Once in so many turns.
        const EVERY: u8 = 4;
        /// How fast it falls or rises at most.
        const FASTEST: i8 = -64;
        const HEAVY: i8 = 3;
        const RISES: i8 = 48;
        if self.return_if_inactive(k) {
            return;
        }
        // What the eighth kind of blow does to this one.
        let weak_spot = usize::from(self.game.sprite(k).kind()) * BLOWS + EIGHTH;
        if self.game.sprite(k).hit_timer() & HIT_TURNS == 1 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, IS_IN_PIECES);
            self.game.set_sprite_main_delay(k, u8::MAX);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            self.game.cast_mut().set_damage_class(weak_spot, 2);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        let ground = |this: &mut Self| {
            this.game.set_sprite_ai_state(k, STANDS);
            this.game.set_sprite_ignore_projectile(k, 0);
            this.game.set_sprite_z(k, 0);
            this.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            this.game.set_sprite_main_delay(k, STANDS_FOR);
        };
        match self.game.sprite(k).ai_state() {
            WAITS => {
                self.game.set_sprite_flags4(k, REACH);
                self.game.set_sprite_ignore_projectile(k, REACH);
                let old = self.game.sprite(k).flags2();
                self.game.set_sprite_flags2(k, old | HARMLESS);
                let hit = self.check_damage_to_link(k);
                self.game.set_sprite_flags2(k, old);
                if hit {
                    self.game.set_sprite_z(k, HIGH);
                    self.game.set_sprite_ai_state(k, DROPS);
                    self.game.set_sprite_head_direction(k, 2);
                    self.game.set_sprite_graphics(k, 2);
                    self.sfx2(k, noise::LANDS);
                }
            }
            DROPS => {
                let old = self.game.sprite(k).z();
                self.move_z(k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= FASTEST {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_sub(HEAVY),
                    );
                }
                let z = self.game.sprite(k).z();
                if ((old ^ z) as i8) < 0 && (z as i8) < 0 {
                    self.game.set_sprite_ai_state(k, STANDS);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, STANDS_FOR);
                }
            }
            STANDS => {
                self.game.cast_mut().set_damage_class(weak_spot, 0);
                self.check_damage_to_and_from_link(k);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, LOOKS);
                    let r = self.random();
                    self.game.set_sprite_scratch_b(k, r % LOOKS_LONGER);
                    self.game.set_sprite_main_delay(k, LOOKS_FOR);
                } else {
                    self.game.set_sprite_scratch_c(k, u8::from(d >= STIRS));
                    self.game.set_sprite_graphics(k, u8::from(d >= STIRS));
                    self.game.set_sprite_head_direction(k, 2);
                }
            }
            LOOKS => {
                self.check_damage_to_and_from_link(k);
                let d = self.game.sprite(k).main_delay();
                if d == self.game.sprite(k).scratch_b() {
                    let h = self.is_right_of_link(k);
                    self.game.set_sprite_head_direction(k, h);
                    self.game.set_sprite_ai_state(k, CROUCHES);
                    self.game.set_sprite_main_delay(k, CROUCHES_FOR);
                } else {
                    const DIR: [u8; 16] = [0, 0, 0, 2, 1, 1, 1, 2, 0, 0, 0, 2, 1, 1, 1, 2];
                    self.game
                        .set_sprite_head_direction(k, DIR[(d / STAYS) as usize]);
                    self.game.set_sprite_scratch_c(k, 0);
                    self.game.set_sprite_graphics(k, 0);
                }
            }
            CROUCHES => {
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, LEAPS);
                    self.game.set_sprite_main_delay(k, u8::MAX);
                    self.game.set_sprite_aux1_delay(k, LEAPS_FOR);
                }
                self.game.set_sprite_scratch_c(k, 1);
                self.game.set_sprite_graphics(k, 1);
            }
            LEAPS => {
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.move_xyz(k);
                    self.check_tile_collision(k);
                    let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                    if zv >= FASTEST {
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
                        self.game.set_sprite_aux1_delay(k, LANDED_FOR);
                    }
                    self.game.set_sprite_graphics(
                        k,
                        if self.game.sprite(k).signed_field(SpriteField::VelocityZ) < FAST {
                            2
                        } else {
                            0
                        },
                    );
                } else {
                    if self.game.sprite(k).aux1_delay() == 1 {
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES);
                        self.apply_speed_towards_link(k, SPEED);
                        let h = self.is_right_of_link(k);
                        self.game.set_sprite_head_direction(k, h);
                        self.sfx3(k, voice::LEAPS);
                    }
                    self.game.set_sprite_scratch_c(k, 1);
                    self.game.set_sprite_graphics(k, 1);
                }
            }
            IS_IN_PIECES => {
                self.move_xyz(k);
                self.check_tile_collision(k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv >= FASTEST {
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
                        self.game.set_sprite_ai_state(k, GETS_UP);
                        self.game.set_sprite_main_delay(k, GETS_UP_FOR);
                    }
                } else {
                    if j >= FALLS_UNTIL && j.is_multiple_of(EVERY) {
                        self.sfx3(k, voice::RATTLES);
                    }
                    const C: [u8; 32] = [
                        0, 4, 8, 12, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14,
                        14, 14, 14, 14, 14, 14, 14, 15, 14, 12, 8, 4, 0,
                    ];
                    self.game.set_sprite_scratch_c(k, C[(j / STAYS) as usize]);
                    self.game.set_sprite_graphics(k, LOOK);
                    self.game.set_sprite_head_direction(k, 2);
                }
            }
            GETS_UP => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    ground(self);
                } else {
                    self.game
                        .set_sprite_graphics(k, SHAKING[usize::from(d / EVERY % 2)]);
                }
            }
            _ => {}
        }
    }

    /// Flies over a moving floor, and shoots.
    pub fn moth(&mut self, k: usize, shoots: &mut impl FnMut(&mut Self, usize)) {
        const IS_HURT: u8 = 6;
        const LOW: u8 = 24;
        const FLIES_FIRST: u8 = 128;
        const FLIES_ON: u8 = 64;
        const SWINGS_TO: [i8; 2] = [16, -16];
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const RISES: u8 = 1;
        const FLIES: u8 = 2;
        const SHOOTS: u8 = 3;
        /// Turns that they take.
        const FLIES_FOR: u8 = 64;
        const SHOOTS_FOR: u8 = 63;
        const FLIES_PAUSE: u8 = 128;
        const FLIES_AGAIN_FOR: u8 = 32;
        const SPEED: u8 = 32;
        const FLIES_LEAST: u8 = 64;
        const FLIES_LONGER: u8 = 32;
        /// After so many times something else happens.
        const TIMES: u8 = 7;
        const SHOOTS_AT: u8 = 0x20;
        const CLIMBS: i8 = 8;
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_flags3(
            k,
            if self.game.sprite(k).aux3_delay() != 0 {
                UNTOUCHABLE
            } else {
                0
            },
        );
        if self.game.sprite(k).scratch_f() & HIT_TURNS == IS_HURT {
            self.game.set_sprite_scratch_f(k, 0);
            self.game.set_sprite_aux3_delay(k, FLIES_AGAIN_FOR);
            self.game.set_sprite_ai_state(k, FLIES);
            self.game.set_sprite_main_delay(k, 0);
            self.game.set_sprite_scratch_g(k, FLIES_ON);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            WAITS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, RISES);
                }
            }
            RISES => {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, CLIMBS);
                self.move_z(k);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                if self.game.sprite(k).z() >= LOW {
                    self.game.set_sprite_scratch_g(k, FLIES_FIRST);
                    self.game.set_sprite_ai_state(k, FLIES);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game.set_sprite_main_delay(k, FLIES_FOR);
                }
                self.flap(k);
            }
            FLIES => {
                let g = self.game.sprite(k).scratch_g();
                if g == 0 {
                    self.game.set_sprite_main_delay(k, SHOOTS_FOR);
                    self.game.set_sprite_ai_state(k, SHOOTS);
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
                if z == SWINGS_TO[a] {
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                }
                if self.game.sprite(k).main_delay() == 0 {
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    self.game.set_sprite_scratch_c(k, c);
                    if c == TIMES {
                        self.game.set_sprite_scratch_c(k, 0);
                        self.apply_speed_towards_link(k, SPEED);
                        self.game.set_sprite_main_delay(k, FLIES_PAUSE);
                    } else {
                        const V: [i8; 10] = [-16, -12, 0, 12, 16, 12, 0, -12, -16, -12];
                        let j = usize::from(self.random()) % (V.len() - 2);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, V[j + 2]);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, V[j]);
                        let t = self.some_turns(FLIES_LEAST, FLIES_LONGER);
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
            SHOOTS => {
                self.check_damage_to_and_from_link(k);
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, FLIES);
                    let duration = self.some_turns(FLIES_LEAST, FLIES_LONGER);
                    self.game.set_sprite_scratch_g(k, duration);
                } else {
                    if t == SHOOTS_AT {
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
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const LOOKS: u8 = 4;
        const G: [u8; 4] = [0, 1, 2, 1];
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        let j = (s / STAYS % LOOKS) as usize;
        if j == 0 {
            self.sfx3(k, voice::BEATS_WINGS);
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
        const LOOKS: u8 = 4;
        /// It goes after the hero if none of these is set in a random number.
        const FOLLOWS: u8 = 0x1c;
        const SLIDES_X: [i8; WAYS as usize] = [16, 16, -16, -16];
        const SLIDES_Y: [i8; WAYS as usize] = [-16, 16, 16, -16];
        /// What it does, in this order.
        const SLIDES: u8 = 0;
        const SLOWS: u8 = 1;
        const BREAKS: u8 = 2;
        const SPEED: u8 = 31;
        const SLOWS_SPEED: u8 = 24;
        const FORM: u8 = 10;
        const SLOWS_LEAST: u8 = 32;
        const SLOWS_LONGER: u8 = 64;
        const SLIDES_LEAST: u8 = 96;
        const SLIDES_LONGER: u8 = 64;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() < BREAKS {
            steams(self, k);
            if self.game.scene().frame.is_multiple_of(REGULARLY) {
                self.game.sounds_mut().effect_a = 2;
            }
        }
        if self.return_if_recoiling(k) {
            return;
        }
        let s = self.game.sprite(k).subtype2().wrapping_sub(1);
        self.game.set_sprite_subtype2(k, s);
        if (s as i8) < 0 {
            self.game.set_sprite_subtype2(k, FORM);
            self.game
                .set_sprite_graphics(k, (self.game.sprite(k).graphics() + 1) % LOOKS);
        }
        if self.game.scene().frame.is_multiple_of(OFTEN) {
            let (x, y) = self.aim(k, SPEED);
            self.game
                .set_sprite_scratch_a(k, Self::convert_velocity_to_angle(x, y));
        }
        self.move_xy(k);
        let state = self.game.sprite(k).ai_state();
        if state < 2 {
            self.check_damage_to_and_from_link(k);
        }
        match state {
            SLIDES => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, SLOWS);
                    let d = self.some_turns(SLOWS_LEAST, SLOWS_LONGER);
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
            SLOWS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, SLIDES);
                    let d = self.some_turns(SLIDES_LEAST, SLIDES_LONGER);
                    self.game.set_sprite_main_delay(k, d);
                    let r = self.random();
                    if r & FOLLOWS == 0 {
                        let (x, y) = self.aim(k, SLOWS_SPEED);
                        self.game.set_sprite_field(k, SpriteField::VelocityZ, x);
                        self.game.set_sprite_field(k, SpriteField::SubpixelZ, y);
                    } else {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityZ,
                            SLIDES_X[usize::from(r % WAYS)],
                        );
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::SubpixelZ,
                            SLIDES_Y[usize::from(r % WAYS)],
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
            BREAKS => {
                if self.game.sprite(k).main_delay() == 1 {
                    breaks(self, k);
                } else {
                    self.game
                        .set_sprite_hit_timer(k, self.game.sprite(k).hit_timer() | FLICKERS);
                }
            }
            _ => {}
        }
    }

    /// Turns an [`Self::ice_eye`] around at a wall.
    pub fn ice_eye_bounces(&mut self, k: usize) {
        let c = self.check_tile_collision(k);
        if c & ACROSS != 0 {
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
        if c & DOWN_OR_UP != 0 {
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
        /// What it does, in this order.
        const SLEEPS: u8 = 0;
        const OPENS: u8 = 1;
        const CHASES: u8 = 2;
        const CLOSES: u8 = 3;
        /// Turns that they take.
        const OPENS_FOR: u8 = 63;
        const CLOSES_FOR: u8 = 63;
        const SLEEPS_FOR: u8 = 96;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 48;
        const NEAR_Y: u8 = 48;
        const BELOW: u8 = 8;
        /// Which foot is in front, by the turns that it walks.
        const FOOT: u8 = 12;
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
            .set_sprite_flags3(k, self.game.sprite(k).flags3() | UNTOUCHABLE);
        self.game
            .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | IS_HARD);
        match self.game.sprite(k).ai_state() {
            SLEEPS => {
                if self.game.sprite(k).main_delay() == 0 {
                    // C calls Sprite_DirectionToFaceLink even when the range
                    // check fails; it also supplies the Z-adjusted Y delta.
                    self.direction_to_face_link(k);
                    let dx = self
                        .game
                        .hero()
                        .x_low()
                        .wrapping_sub(self.game.sprite(k).x_low());
                    let dy = self
                        .game
                        .hero()
                        .y_low()
                        .wrapping_add(BELOW)
                        .wrapping_add(self.game.sprite(k).z())
                        .wrapping_sub(self.game.sprite(k).y_low());
                    if dx.wrapping_add(NEAR_X) < NEAR_X * 2 && dy.wrapping_add(NEAR_Y) < NEAR_Y * 2
                    {
                        self.game.set_sprite_ai_state(k, OPENS);
                        self.game.set_sprite_main_delay(k, OPENS_FOR);
                    }
                }
            }
            OPENS => {
                if self.game.sprite(k).main_delay() == 0 {
                    let d = self.direction_to_face_link(k);
                    self.game.set_sprite_scratch_d(k, d);
                    self.game.set_sprite_ai_state(k, CHASES);
                    let i = usize::from(self.random()) % DELAY.len();
                    self.game.set_sprite_main_delay(k, DELAY[i]);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        OPEN[(self.game.sprite(k).main_delay() / STAYS) as usize],
                    );
                }
            }
            CHASES => {
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
                if !armored {
                    self.game.set_sprite_deflection_bits(
                        k,
                        self.game.sprite(k).deflection_bits() & !IS_HARD,
                    );
                }
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, CLOSES_FOR);
                    self.game.set_sprite_ai_state(k, CLOSES);
                    self.game.set_sprite_graphics(k, 0);
                } else {
                    if self.is_turn_of(k, SELDOM) {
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
                        .set_sprite_graphics(k, CHASE[((s & FOOT) | d as u8) as usize]);
                }
            }
            CLOSES => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, SLEEPS);
                    self.game.set_sprite_main_delay(k, SLEEPS_FOR);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        CLOSE[(self.game.sprite(k).main_delay() / STAYS) as usize],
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
        const BUBBLES: u8 = 0x30;
        const BELOW: u8 = 4;
        const PEEKS: u8 = 5;
        const STARES: u8 = 0x8b;
        const SHAKES: [i8; 2] = [8, -8];
        /// What it does, in this order.
        const HIDES: u8 = 0;
        const LOOKS: u8 = 1;
        const HUNTS: u8 = 2;
        /// Turns that they take.
        const LOOKS_FOR: u8 = 128;
        const HUNTS_FOR: u8 = 64;
        const LOOKS_AGAIN_FOR: u8 = 16;
        const HIDES_FOR: u8 = 16;
        const RISES: u8 = 32;
        const SPEED: u8 = 16;
        const RUMBLES: u8 = 0x35;
        if self.return_if_inactive(k) {
            return;
        }
        sends(self, k);
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            HIDES => {
                self.game.cast_mut().next_garnish = 0;
                self.game.set_sprite_scratch_f(k, 0);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | UNTOUCHABLE);
                if self.game.scene().frame & 1 == 0 {
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if a == 0 {
                        self.game
                            .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
                        self.game.set_sprite_aux4_delay(k, LOOKS_AGAIN_FOR);
                        self.game.set_sprite_ai_state(k, LOOKS);
                        self.game.set_sprite_main_delay(k, LOOKS_FOR);
                        if self.game.sprite(k).scratch_g() == 0 {
                            self.game.set_sprite_ai_state(k, HUNTS);
                            self.game.set_sprite_main_delay(k, HUNTS_FOR);
                            self.game.set_sprite_ignore_projectile(k, 0);
                            self.game.sounds_mut().effect_a = RUMBLES;
                            return;
                        }
                    }
                }
                self.game.set_sprite_graphics(
                    k,
                    if self.game.scene().frame & BUBBLES != 0 {
                        BELOW
                    } else {
                        PEEKS
                    },
                );
            }
            LOOKS => {
                self.game.set_sprite_scratch_f(k, 0);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    const A: [u8; 10] = [0x20, 0x20, 0x20, 0x40, 0x60, 0x80, 0xa0, 0xc0, 0xe0, 0];
                    self.game.set_sprite_aux4_delay(k, HIDES_FOR);
                    self.game.set_sprite_ai_state(k, HIDES);
                    self.game
                        .set_sprite_scratch_a(k, A[self.game.sprite(k).scratch_g() as usize]);
                } else {
                    looks_about(self, k, d);
                }
            }
            HUNTS => {
                looks_about(self, k, STARES);
                if self.return_if_recoiling(k) {
                    return;
                }
                if self.game.sprite(k).main_delay() != 0 {
                    let v = SHAKES[usize::from(self.game.sprite(k).main_delay() / 2 % 2)]
                        .cast_unsigned();
                    self.game.set_sprite_velocity_x(k, v);
                    self.move_x(k);
                } else {
                    self.move_xyz(k);
                    self.check_tile_collision(k);
                    self.game
                        .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                    if (self.game.sprite(k).z() as i8) < 0 {
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_velocity_z(k, RISES);
                        self.apply_speed_towards_link(k, SPEED);
                        self.sfx2(k, noise::STAMPS);
                    }
                }
            }
            _ => {}
        }
    }

    /// Leaps at the hero from an [`Self::eye_mother`], and goes back.
    pub fn eye_child(&mut self, k: usize) {
        /// The engine's recoil just after a hit.
        const IS_HIT: u8 = 14;
        /// What it does, in this order.
        const RESTS: u8 = 0;
        const LEAPS: u8 = 1;
        const RETURNS: u8 = 2;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 4;
        const NEAR_Y: u8 = 4;
        const SPEED: u8 = 16;
        const RECOILS: u8 = 5;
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
        if self.game.sprite(k).scratch_f() == IS_HIT {
            self.game.set_sprite_scratch_f(k, RECOILS);
        }
        match self.game.sprite(k).ai_state() {
            RESTS => {
                let [xl, xh] = self.game.hero().x.to_le_bytes();
                let [yl, yh] = self.game.hero().y.to_le_bytes();
                self.game.set_sprite_scratch_g(k, xl);
                self.game.set_sprite_head_direction(k, xh);
                self.game.set_sprite_animation_clock(k, yl);
                self.game.set_sprite_subtype(k, yh);
            }
            LEAPS | RETURNS => {
                if self.return_if_recoiling(k) {
                    return;
                }
                let returning = self.game.sprite(k).ai_state() == RETURNS;
                if ((k as u8) ^ self.game.scene().frame) & 1 == 0 {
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
                    let (xv, yv) = self.aim_at(k, (x, y), SPEED);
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
                if tx
                    .wrapping_sub(self.game.sprite(k).x_low())
                    .wrapping_add(NEAR_X)
                    < NEAR_X * 2
                    && ty
                        .wrapping_sub(self.game.sprite(k).y_low())
                        .wrapping_add(NEAR_Y)
                        < NEAR_Y * 2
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
                        self.game.set_sprite_ai_state(k, RESTS);
                    } else {
                        self.game.set_sprite_ai_state(k, RETURNS);
                    }
                }
            }
            _ => {}
        }
    }

    /// A long worm that races around the room, faster once it is nearly beaten.
    pub fn great_worm(&mut self, k: usize) {
        const NEARLY: u8 = 3;
        /// It goes in so many ways.
        const ANGLES: u8 = 16;
        const PAUSE_LEAST: u8 = 8;
        const PAUSE_LONGER: u8 = 16;
        /// What it does, in this order.
        const RACES: u8 = 0;
        const TURNS: u8 = 1;
        const HUNTS: u8 = 2;
        const IS_BEATEN: u8 = 3;
        /// Turns that they take.
        const PAUSE: u8 = 224;
        const RACES_FOR: u8 = 48;
        const IS_RED_FOR: u8 = 48;
        const IS_STOPPED_FOR: u8 = 64;
        const SPEED: u8 = 0x1f;
        const THROWS_BACK: u8 = 0x28;
        const THROWN_FOR: u8 = 24;
        const RACES_LEAST: u8 = 32;
        const RACES_LONGER: u8 = 32;
        /// Once in so many turns.
        const EVERY: u8 = 4;
        /// After so many times something else happens.
        const TIMES: u8 = 3;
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
        if self.game.sprite(k).ai_state() == IS_BEATEN {
            let death_delay = self.game.sprite(k).aux4_delay();
            if death_delay == 0 {
                self.game.set_sprite_state(k, BURSTS);
                self.game.set_sprite_scratch_a(k, 0);
                self.game.set_sprite_main_delay(k, PAUSE);
            } else {
                self.game.set_sprite_hit_timer(k, death_delay | FLICKERS);
            }
            return;
        }
        self.check_damage_from_link(k);
        let low_health = self.game.sprite(k).health() < NEARLY;
        self.game.set_sprite_subtype2(
            k,
            self.game
                .sprite(k)
                .subtype2()
                .wrapping_add(if low_health { 2 } else { 1 }),
        );
        let frame = self.game.scene().frame;
        if frame.is_multiple_of(if low_health { OFTEN } else { REGULARLY }) {
            self.sfx3(k, voice::SLITHERS);
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game.set_sprite_aux2_delay(k, IS_STOPPED_FOR);
            if frame.is_multiple_of(OFTEN) {
                self.game
                    .set_sprite_scratch_f(k, self.game.sprite(k).scratch_f().wrapping_sub(1));
            }
            return;
        }
        if self.game.hero().knocked_back_for == 0 && self.check_damage_to_link(k) {
            self.link_cancel_dash();
            let (x_velocity, y_velocity) = self.aim(k, THROWS_BACK);
            self.game.hero_mut().speed_y = y_velocity.cast_signed();
            self.game.hero_mut().speed_x = x_velocity.cast_signed();
            self.game.hero_mut().knocked_back_for = THROWN_FOR;
            self.game.set_sprite_aux1_delay(k, IS_RED_FOR);
            let pan = self.sound_pan(k);
            self.game.sounds_mut().effect_b = pan
                | if self.misc_bug_fixes_enabled() {
                    voice::BOUNCES
                } else {
                    0
                };
        }
        let direction = usize::from(self.game.sprite(k).scratch_d());
        let velocity_index = direction + usize::from(low_health) * usize::from(ANGLES);
        self.game
            .set_sprite_velocity_x(k, X_VELOCITY[velocity_index] as u8);
        self.game
            .set_sprite_velocity_y(k, Y_VELOCITY[velocity_index] as u8);
        self.move_xy(k);
        if self.check_tile_collision(k) != 0 {
            self.game.set_sprite_scratch_d(k, NEXT_DIRECTION[direction]);
            self.sfx2(k, noise::STAMPS);
        }
        match self.game.sprite(k).ai_state() {
            RACES if self.game.sprite(k).main_delay() == 0 => {
                let g = self.game.sprite(k).scratch_g().wrapping_add(1);
                let next_state = if g == TIMES {
                    self.game.set_sprite_scratch_g(k, 0);
                    2
                } else {
                    self.game.set_sprite_scratch_g(k, g);
                    1
                };
                self.game.set_sprite_ai_state(k, next_state);
                let head = (self.random() & 2).wrapping_sub(1);
                self.game.set_sprite_head_direction(k, head);
                let delay = self.some_turns(RACES_LEAST, RACES_LONGER);
                self.game.set_sprite_main_delay(k, delay);
            }
            TURNS => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let delay = self.some_turns(PAUSE_LEAST, PAUSE_LONGER);
                    self.game.set_sprite_main_delay(k, delay);
                    self.game.set_sprite_ai_state(k, RACES);
                } else if delay.is_multiple_of(EVERY) {
                    self.game.set_sprite_scratch_d(
                        k,
                        self.game
                            .sprite(k)
                            .scratch_d()
                            .wrapping_add(self.game.sprite(k).head_direction())
                            % ANGLES,
                    );
                }
            }
            HUNTS if self.is_turn_of(k, OFTEN) => {
                self.apply_speed_towards_link(k, SPEED);
                let angle = Self::convert_velocity_to_angle(
                    self.game.sprite(k).velocity_x(),
                    self.game.sprite(k).velocity_y(),
                );
                let delta = angle.wrapping_sub(self.game.sprite(k).scratch_d());
                if delta == 0 {
                    self.game.set_sprite_ai_state(k, RACES);
                    self.game.set_sprite_main_delay(k, RACES_FOR);
                } else {
                    let step = if (delta as i8) < 0 { u8::MAX } else { 1 };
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
        const HIGH: u8 = 96;
        const IS_BROKEN: u8 = 2;
        const SPREADS_AFTER: u8 = 4;
        const SWIMS_LEAST: u8 = 48;
        const SWIMS_LONGER: u8 = 64;
        const SLOWEST: u8 = 8;
        const FASTER: u8 = 4;
        const WHIRLS: u8 = 8;
        const SHRINKS_FROM: u8 = 32;
        const TOP: u8 = 224;
        /// What it does, in this order.
        const SWIMS: u8 = 0;
        const SLOWS: u8 = 1;
        const SPREADS: u8 = 2;
        const JUMPS: u8 = 3;
        const HANGS: u8 = 4;
        const DIVES: u8 = 5;
        /// Turns that they take.
        const SLOWS_FOR: u8 = 48;
        const SPREADS_FOR: u8 = 176;
        const SLOWS_AGAIN_FOR: u8 = 112;
        const HANGS_FOR: u8 = 64;
        const DIVES_FOR: u8 = 32;
        /// Once in so many turns.
        const EVERY: u8 = 4;
        /// Once in so many turns.
        const SPREADS_EVERY: u8 = 16;
        /// After so many times something else happens.
        const TIMES: u8 = 9;
        const BLAZES_AT: u8 = 96;
        const RISES: i8 = 120;
        const DROPS_BY: i8 = -112;
        const SPEED_X: i8 = 32;
        const SPEED_Y: i8 = 32;
        const GFX: [u8; 9] = [1, 1, 1, 2, 2, 1, 1, 0, 0];
        if (self.game.sprite(k).state() != LIVES || self.game.sprite(k).z() < HIGH)
            && self.return_if_inactive(k)
        {
            return;
        }
        self.ring_turns(k);
        ring::set_speed(self.game, 1);
        if self.game.sprite(k).hit_timer() & HIT_TURNS == IS_BROKEN {
            self.game.set_sprite_ai_state(k, JUMPS);
            self.sfx3(k, voice::BOUNCES);
            self.game.set_sprite_subtype2(k, 0);
            self.game.set_sprite_flags3(k, UNTOUCHABLE);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_link(k);
        let s = self.game.sprite(k).subtype2();
        self.game.set_sprite_subtype2(k, s.wrapping_add(1));
        if s.is_multiple_of(EVERY) {
            let mut g = self.game.sprite(k).scratch_g().wrapping_add(1);
            if g == TIMES {
                g = 0;
            }
            self.game.set_sprite_scratch_g(k, g);
            self.game.set_sprite_graphics(k, GFX[g as usize]);
        }
        let collision = self.check_tile_collision(k);
        if collision != 0 {
            if self.game.sprite(k).ai_state() == DIVES {
                if collision & ACROSS != 0 {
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
            SWIMS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, SLOWS);
                    self.game.set_sprite_main_delay(k, SLOWS_FOR);
                }
                self.move_xy(k);
                let sprite = self.game.sprite(k);
                let (x, y) = (sprite.head_direction(), sprite.scratch_d());
                self.approach_target_speed(k, x, y);
            }
            SLOWS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, SWIMS);
                    if !self.check_if_screen_is_clear() {
                        let n = ring::count(self.game).wrapping_add(1);
                        ring::set_count(self.game, n);
                        if n == SPREADS_AFTER {
                            ring::set_count(self.game, 0);
                            self.game.set_sprite_ai_state(k, SPREADS);
                            self.game.set_sprite_main_delay(k, SPREADS_FOR);
                        } else {
                            let r = self.random();
                            self.game
                                .set_sprite_main_delay(k, r % SWIMS_LONGER + SWIMS_LEAST);
                            let speed = (self.game.sprite(k).main_delay() % FASTER) + SLOWEST;
                            let (xv, yv) = self.aim_signed(k, speed);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::HeadDirection, xv);
                            self.game
                                .set_sprite_signed_field(k, SpriteField::ScratchD, yv);
                        }
                    } else {
                        self.game.set_sprite_ai_state(k, JUMPS);
                        self.sfx3(k, voice::BOUNCES);
                        self.game.set_sprite_subtype2(k, 0);
                    }
                } else {
                    self.move_xy(k);
                    self.approach_target_speed(k, 0_u8, 0_u8);
                }
            }
            SPREADS => {
                ring::set_speed(self.game, WHIRLS);
                let d = self.game.sprite(k).main_delay();
                if d < SHRINKS_FROM {
                    let n = ring::radius(self.game).wrapping_sub(1);
                    ring::set_radius(self.game, n);
                    if (n as i8) < 0 {
                        ring::set_radius(self.game, 0);
                        self.game.set_sprite_ai_state(k, SLOWS);
                        self.game.set_sprite_main_delay(k, SLOWS_AGAIN_FOR);
                    }
                } else if d < BLAZES_AT {
                    ring::set_radius(self.game, ring::radius(self.game).wrapping_add(1));
                } else if d == BLAZES_AT {
                    self.sfx3(k, voice::BLAZES);
                } else if d.is_multiple_of(SPREADS_EVERY) {
                    self.sfx3(k, voice::SWISHES);
                }
            }
            JUMPS => {
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES);
                self.move_z(k);
                if self.game.sprite(k).z() >= TOP {
                    self.game.set_sprite_main_delay(k, HANGS_FOR);
                    self.game.set_sprite_ai_state(k, HANGS);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_x_low(k, self.game.hero().x_low());
                    self.game.set_sprite_y_low(k, self.game.hero().y_low());
                }
            }
            HANGS => {
                let mut a = self.game.sprite(k).main_delay();
                if a == 0 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, DROPS_BY);
                    let old = self.game.sprite(k).z();
                    self.move_z(k);
                    a = old ^ self.game.sprite(k).z();
                    if (a as i8) < 0 && self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                        self.game.set_sprite_z(k, 0);
                        splashes(self, k);
                        self.game.set_sprite_ai_state(k, DIVES);
                        self.game.set_sprite_main_delay(k, DIVES_FOR);
                        self.sfx3(k, voice::MELTS);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityX, SPEED_X);
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityY, SPEED_Y);
                    }
                }
                if a == 1 {
                    self.sfx2(k, noise::LANDS);
                }
            }
            DIVES if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_flags3(k, 0);
                self.move_xy(k);
                self.check_damage_from_link(k);
                if self.game.scene().frame.is_multiple_of(REGULARLY) {
                    swims(self, k);
                }
            }
            _ => {}
        }
    }

    /// Moves the places of thirteen around someone, in two circles that breathe.
    pub fn ring_turns(&mut self, k: usize) {
        /// After so many times something else happens.
        const TIMES: u8 = 13;
        const ABOVE: u16 = 16;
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
        if self.game.scene().frame.is_multiple_of(OFTEN) {
            let a = self.game.sprite(k).scratch_a().wrapping_add(1);
            self.game
                .set_sprite_scratch_a(k, if a == TIMES { 0 } else { a });
        }
        if self.game.scene().frame.is_multiple_of(REGULARLY) {
            let b = self.game.sprite(k).scratch_b().wrapping_add(1);
            self.game
                .set_sprite_scratch_b(k, if b == TIMES { 0 } else { b });
        }
        for i in 0..13 {
            let r = (angle.wrapping_add(T0[i])) ^ T1[i];
            let radius = ring::radius(self.game).wrapping_add(T2[i]);
            let sv = swing(
                r,
                radius.wrapping_add_signed(T3[self.game.sprite(k).scratch_a() as usize + i]),
            );
            let cv = swing(
                r.wrapping_add(QUARTER),
                radius.wrapping_add_signed(T3[self.game.sprite(k).scratch_b() as usize + i]),
            );
            let x = self.sprite_x(k).wrapping_add_signed(sv as i16);
            let y = self
                .sprite_y(k)
                .wrapping_add_signed(cv as i16)
                .wrapping_sub(ABOVE);
            ring::set_place(self.game, i, (x, y));
        }
        self.game.cast_mut().counter = T0.len() as u8;
    }

    /// One of the small ones: keeps its place, and comes back to it once pulled away.
    pub fn ring_member(&mut self, k: usize) {
        /// What it does, in this order.
        const KEEPS_PLACE: u8 = 0;
        const COMES_BACK: u8 = 1;
        /// Turns that they take.
        const COMES_BACK_FOR: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 8;
        const NEAR_Y: u8 = 8;
        const SPEED: u8 = 4;
        const COLOR: u8 = 5;
        const RING_COLOR: u8 = 0xd;
        const LOOKS: u8 = 8;
        const G: [u8; 8] = [0, 1, 2, 2, 2, 2, 2, 1];
        if self.return_if_inactive(k) {
            return;
        }
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game
            .set_sprite_graphics(k, G[(s / STAYS % LOOKS) as usize]);
        let b = self.game.sprite(k).scratch_b();
        if b != 0 {
            let j = (b - 1) as usize;
            if self.game.ancilla(j).kind() != 0 {
                self.game.set_sprite_x_low(k, self.game.ancilla(j).x_low());
                self.game
                    .set_sprite_x_high(k, self.game.ancilla(j).x_high());
                self.game.set_sprite_y_low(k, self.game.ancilla(j).y_low());
                self.game
                    .set_sprite_y_high(k, self.game.ancilla(j).y_high());
                self.game.set_sprite_cel_flags(k, COLOR);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
                return;
            }
            self.game.set_sprite_ai_state(k, COMES_BACK);
            self.game.set_sprite_scratch_b(k, 0);
            self.game.set_sprite_main_delay(k, COMES_BACK_FOR);
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.check_damage_to_link(k);
        }
        let (x, y) = ring::place_of(self.game, k);
        if self.game.sprite(k).ai_state() == KEEPS_PLACE {
            self.set_sprite_x(k, x);
            self.set_sprite_y(k, y);
            return;
        }
        self.check_damage_from_link(k);
        if self.is_turn_of(k, OFTEN) {
            let (xv, yv) = self.aim_at_signed(k, x, y, SPEED);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
            if self
                .game
                .sprite(k)
                .x_low()
                .wrapping_sub(x as u8)
                .wrapping_add(NEAR_X)
                < NEAR_X * 2
                && self
                    .game
                    .sprite(k)
                    .y_low()
                    .wrapping_sub(y as u8)
                    .wrapping_add(NEAR_Y)
                    < NEAR_Y * 2
            {
                self.game.set_sprite_ai_state(k, KEEPS_PLACE);
                self.game.set_sprite_cel_flags(k, RING_COLOR);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | UNTOUCHABLE);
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
        const HEAVY: u8 = 4;
        /// What it does, in this order.
        const COMES: u8 = 0;
        const KEEPS_PLACE: u8 = 1;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 2;
        const NEAR_Y: u16 = 2;
        const RISES: u8 = 48;
        const SPEED: u8 = 16;
        const HEALTH: u8 = 48;
        const RUMBLES: u8 = 0x35;
        const WAKES_AT: u8 = 64;
        const UNTIL: u8 = 64;
        const X_VELOCITY: [i8; 2] = [16, -16];
        const GRAPHICS: [u8; 5] = [5, 4, 3, 2, 1];
        if self.return_if_paused(slot) {
            return;
        }
        if self.game.sprite(slot).state() != LIVES {
            let delay = self.game.sprite(slot).main_delay();
            if delay != 0 {
                self.game
                    .set_sprite_graphics(slot, GRAPHICS[usize::from(delay / STAYS)]);
                return;
            }
            let remaining = self.game.cast().next_garnish.wrapping_sub(1);
            self.game.cast_mut().next_garnish = remaining;
            if remaining == 1 {
                for other in (0..6).rev() {
                    self.game.set_sprite_health(other, HEALTH);
                    self.game.set_sprite_velocity_x(other, 0);
                    self.game.set_sprite_velocity_y(other, 0);
                    self.game.set_sprite_velocity_z(other, 0);
                }
            }
            self.game.set_sprite_state(slot, GONE);
            if self.check_if_screen_is_clear() {
                leaves_prize(self, slot);
            }
            return;
        }
        self.move_xy(slot);
        self.move_z(slot);
        self.game.set_sprite_velocity_z(
            slot,
            self.game.sprite(slot).velocity_z().wrapping_sub(HEAVY),
        );
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_velocity_z(slot, 0);
            self.game.set_sprite_z(slot, 0);
            if self.game.cast().next_garnish != 1 && self.game.sprite(slot).scratch_a() != 0 {
                self.game.set_sprite_velocity_z(slot, RISES);
                self.sfx3(slot, voice::CALLS);
            }
        }
        if self.game.sprite(slot).scratch_f() != 0 {
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
            self.game.set_sprite_ai_state(slot, COMES);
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
                    (self.game.sprite(slot).flags2() & !HARMLESS).wrapping_sub(2),
                );
                self.game.set_sprite_deflection_bits(
                    slot,
                    self.game.sprite(slot).deflection_bits() & !IS_HARD,
                );
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !UNTOUCHABLE);
            } else {
                if delay == WAKES_AT {
                    self.game.sounds_mut().effect_a = RUMBLES;
                } else if delay < UNTIL {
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
        } else if self.game.cast().next_garnish == 1 {
            self.last_knight(slot);
        } else {
            self.check_damage_to_and_from_link(slot);
            if self.game.sprite(slot).ai_state() == COMES {
                let (target_x, target_y) = ring::place(self.game, slot);
                let velocity = self.project_speed_towards_location(slot, target_x, target_y, SPEED);
                self.game.set_sprite_velocity_x(slot, velocity.x);
                self.game.set_sprite_velocity_y(slot, velocity.y);
                self.game.cast_mut().x = self.sprite_x(slot);
                self.game.cast_mut().y = self.sprite_y(slot);
                if target_x
                    .wrapping_sub(self.game.cast().x)
                    .wrapping_add(NEAR_X)
                    < NEAR_X * 2
                    && target_y
                        .wrapping_sub(self.game.cast().y)
                        .wrapping_add(NEAR_Y)
                        < NEAR_Y * 2
                {
                    self.game.set_sprite_ai_state(slot, KEEPS_PLACE);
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
        const FLOATS: u8 = 3;
        const DROPS_BY: i8 = -104;
        /// What it does, in this order.
        const RESTS: u8 = 0;
        const LEAPS: u8 = 1;
        const HANGS: u8 = 2;
        const DROPS: u8 = 3;
        /// Turns that they take.
        const HANGS_FOR: u8 = 16;
        const RESTS_FOR: u8 = 32;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 16;
        const NEAR_Y: u16 = 16;
        const RISES: u8 = 32;
        const SPEED: u8 = 32;
        const COLOR: u8 = 7;
        self.game.set_sprite_cel_flags(slot, COLOR);
        let shake = self.game.sprite(slot).aux4_delay();
        self.game.camera_mut().shake_y = if shake == 0 {
            0
        } else if shake & 1 != 0 {
            u16::MAX
        } else {
            1
        };
        match self.game.sprite(slot).scratch_g() {
            RESTS => {
                self.check_damage_to_and_from_link(slot);
                if self.game.sprite(slot).main_delay() | self.game.sprite(slot).z() == 0 {
                    self.apply_speed_towards_link(slot, SPEED);
                    self.game.set_sprite_velocity_z(slot, RISES);
                    self.game.set_sprite_scratch_g(slot, LEAPS);
                    let link_x = self.game.hero().x;
                    let link_y = self.game.hero().y;
                    self.game.set_sprite_scratch_b(slot, link_x as u8);
                    self.game
                        .set_sprite_scratch_c(slot, link_x.to_le_bytes()[1]);
                    self.game.set_sprite_scratch_e(slot, link_y as u8);
                    self.game
                        .set_sprite_head_direction(slot, link_y.to_le_bytes()[1]);
                    self.sfx2(slot, noise::LANDS);
                }
            }
            LEAPS => {
                self.game.set_sprite_velocity_z(
                    slot,
                    self.game.sprite(slot).velocity_z().wrapping_add(FLOATS),
                );
                let collision = self.check_tile_collision(slot) != 0;
                self.get_16bit_coords(slot);
                let target_x = u16::from_le_bytes([
                    self.game.sprite(slot).scratch_b(),
                    self.game.sprite(slot).scratch_c(),
                ]);
                let target_y = u16::from_le_bytes([
                    self.game.sprite(slot).scratch_e(),
                    self.game.sprite(slot).head_direction(),
                ]);
                if collision
                    || target_x
                        .wrapping_sub(self.game.cast().x)
                        .wrapping_add(NEAR_X)
                        < NEAR_X * 2
                        && target_y
                            .wrapping_sub(self.game.cast().y)
                            .wrapping_add(NEAR_Y)
                            < NEAR_Y * 2
                {
                    self.game.set_sprite_scratch_g(slot, HANGS);
                    self.game.set_sprite_main_delay(slot, HANGS_FOR);
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                }
            }
            HANGS => {
                self.game.set_sprite_velocity_z(slot, 0);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_scratch_g(slot, DROPS);
                }
            }
            _ => {
                self.game
                    .set_sprite_velocity_z(slot, DROPS_BY.cast_unsigned());
                if self.game.sprite(slot).signed_field(SpriteField::Z) >= 0 {
                    self.game.set_sprite_main_delay(slot, RESTS_FOR);
                    self.game.set_sprite_aux4_delay(slot, RESTS_FOR);
                    self.game.set_sprite_scratch_g(slot, RESTS);
                    self.sfx2(slot, noise::BURSTS);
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
        const SWINGS_TO: [i8; 2] = [16, -16];
        const FASTEST_DOWN: u8 = 20;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const SHAKES: u8 = 1;
        const FLIES: u8 = 2;
        const DIVES: u8 = 3;
        const DIGS: u8 = 4;
        const COMES_APART: u8 = 5;
        /// Turns that they take.
        const SHAKES_FOR: u8 = 127;
        const DIGS_FOR: u8 = 128;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 2;
        const NEAR_Y: u16 = 2;
        const RISES: u8 = 24;
        const SPEED: u8 = 10;
        const QUIET: u8 = 0x13;
        const Z_VELOCITY: [i8; 2] = [2, -2];
        const RANDOM_C: [u8; 8] = [0x68, 0x60, 0x70, 0x80, 0x90, 0xa0, 0xa8, 0x80];
        const RANDOM_B: [u8; 8] = [0x58, 0x50, 0x60, 0x70, 0x80, 0x90, 0xa0, 0x98];
        if self.return_if_paused(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            WAITS => {
                if self.game.sprite(slot).main_delay() | self.game.sprite(slot).pause() == 0 {
                    self.game.set_sprite_main_delay(slot, SHAKES_FOR);
                    self.game.set_sprite_ai_state(slot, SHAKES);
                    self.sfx2(slot, noise::RUMBLES);
                }
            }
            SHAKES => {
                if self.game.sprite(slot).main_delay() == 0 {
                    breaks_out(self, slot);
                    self.game.sounds_mut().ambient = QUIET;
                    let random_b = usize::from(self.random()) % RANDOM_B.len();
                    let random_c = usize::from(self.random()) % RANDOM_C.len();
                    self.game.set_sprite_scratch_b(slot, RANDOM_B[random_b]);
                    self.game.set_sprite_scratch_c(slot, RANDOM_C[random_c]);
                    self.game.set_sprite_ai_state(slot, FLIES);
                    self.game.set_sprite_velocity_z(slot, RISES);
                    self.game.set_sprite_animation_clock(slot, 0);
                    self.game.set_sprite_scratch_g(slot, 0);
                    self.digs_in(slot);
                }
            }
            FLIES => {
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
                } else if self.game.scene().frame & 1 == 0 {
                    let phase = usize::from(self.game.sprite(slot).scratch_g() & 1);
                    let velocity = self
                        .game
                        .sprite(slot)
                        .velocity_z()
                        .wrapping_add(Z_VELOCITY[phase] as u8);
                    self.game.set_sprite_velocity_z(slot, velocity);
                    if velocity.cast_signed() == SWINGS_TO[phase] {
                        self.game.set_sprite_scratch_g(
                            slot,
                            self.game.sprite(slot).scratch_g().wrapping_add(1),
                        );
                    }
                }
                let x = self.sprite_x(slot);
                let y = self.sprite_y(slot);
                let target_x = u16::from_le_bytes([
                    self.game.sprite(slot).scratch_b(),
                    self.game.sprite(slot).x_high(),
                ]);
                let target_y = u16::from_le_bytes([
                    self.game.sprite(slot).scratch_c(),
                    self.game.sprite(slot).y_high(),
                ]);
                if x.wrapping_sub(target_x).wrapping_add(NEAR_X) < NEAR_X * 2
                    && y.wrapping_sub(target_y).wrapping_add(NEAR_Y) < NEAR_Y * 2
                {
                    self.game.set_sprite_ai_state(slot, DIVES);
                }
                let velocity = self.project_speed_towards_location(slot, target_x, target_y, SPEED);
                self.game.set_sprite_velocity_y(slot, velocity.y);
                self.game.set_sprite_velocity_x(slot, velocity.x);
                self.move_xy(slot);
            }
            DIVES => {
                self.check_damage_to_and_from_link(slot);
                self.move_xy(slot);
                self.move_z(slot);
                let z_velocity = self.game.sprite(slot).velocity_z();
                if (z_velocity.wrapping_add(FASTEST_DOWN) as i8) >= 0 {
                    self.game
                        .set_sprite_velocity_z(slot, z_velocity.wrapping_sub(1));
                }
                if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
                    self.game.set_sprite_ai_state(slot, DIGS);
                    self.game.set_sprite_main_delay(slot, DIGS_FOR);
                    self.digs_in(slot);
                }
            }
            DIGS => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, WAITS);
                    let random_b = usize::from(self.random()) % RANDOM_B.len();
                    let random_c = usize::from(self.random()) % RANDOM_C.len();
                    self.game.set_sprite_x_low(slot, RANDOM_B[random_b]);
                    self.game.set_sprite_y_low(slot, RANDOM_C[random_c]);
                }
            }
            COMES_APART => falls_apart(self, slot),
            _ => {}
        }
    }

    fn digs_in(&mut self, slot: usize) {
        /// Turns that they take.
        const HOLE_STAYS_FOR: u8 = 74;
        self.game
            .set_sprite_scratch_d(slot, self.game.sprite(slot).x_low());
        self.game
            .set_sprite_wall_collision(slot, self.game.sprite(slot).y_low());
        self.game.set_sprite_aux1_delay(slot, HOLE_STAYS_FOR);
    }

    /// Rises out of the water in an arc and dives again. Its places are around its home.
    pub fn water_serpent(&mut self, k: usize, ripples: &mut impl FnMut(&mut Self, usize)) {
        const RISES_BY: i8 = -15;
        const SWINGS_TO: [i8; 2] = [12, -12];
        const IS_UNDER: u8 = 16;
        const AWAY: u8 = 128;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const RISES: u8 = 1;
        const FLIES: u8 = 2;
        const DIVES: u8 = 3;
        const IS_AWAY: u8 = 4;
        /// Turns that they take.
        const IS_AWAY_FOR: u8 = 80;
        const WAITS_FOR: u8 = 48;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 8;
        const NEAR_Y: u16 = 8;
        /// Once in so many turns.
        const EVERY: u8 = 4;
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
            WAITS => {
                if self.game.sprite(k).main_delay() == 0 {
                    let j = DIR[usize::from(self.random()) % DIR.len()];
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
                        self.game.set_sprite_ai_state(k, RISES);
                        self.game.set_sprite_velocity_x(k, 0);
                        self.game.set_sprite_velocity_y(k, 0);
                        self.game.set_sprite_velocity_z(k, RISES_BY.cast_unsigned());
                        ripples(self, k);
                    }
                }
            }
            RISES => {
                if self.game.sprite(k).subtype2().is_multiple_of(EVERY) {
                    let z = self.game.sprite(k).velocity_z().wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 0 {
                        self.game.set_sprite_ai_state(k, FLIES);
                    }
                    let (x, y) = self.serpent_aims(k);
                    self.approach_target_speed(k, x, y);
                }
            }
            FLIES => {
                let j = (self.game.sprite(k).scratch_g() & 1) as usize;
                let z = self
                    .game
                    .sprite(k)
                    .velocity_z()
                    .wrapping_add_signed([2, -2][j]);
                self.game.set_sprite_velocity_z(k, z);
                if z.cast_signed() == SWINGS_TO[j] {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
                }
                let (x, y) = self.serpent_aim(k);
                if self.game.cast().x.wrapping_sub(x).wrapping_add(NEAR_X) < NEAR_X * 2
                    && self.game.cast().y.wrapping_sub(y).wrapping_add(NEAR_Y) < NEAR_Y * 2
                {
                    self.game.set_sprite_ai_state(k, DIVES);
                }
                let (xv, yv) = self.serpent_aims(k);
                self.game.set_sprite_velocity_x(k, xv);
                self.game.set_sprite_velocity_y(k, yv);
            }
            DIVES => {
                if self.game.sprite(k).subtype2().is_multiple_of(EVERY) {
                    let z = self.game.sprite(k).velocity_z().wrapping_add(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == IS_UNDER {
                        self.game.set_sprite_ai_state(k, IS_AWAY);
                        ripples(self, k);
                        self.game.set_sprite_y_high(k, AWAY);
                        self.game.set_sprite_main_delay(k, IS_AWAY_FOR);
                    }
                    self.approach_target_speed(k, 0, 0);
                }
            }
            IS_AWAY if self.game.sprite(k).main_delay() == 0 => {
                let j = DIR[usize::from(self.random()) % DIR.len()];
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
                self.game.set_sprite_ai_state(k, WAITS);
                self.game.set_sprite_main_delay(k, WAITS_FOR);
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
        const SPEED: u8 = 15;
        let (x, y) = self.serpent_aim(k);
        self.aim_at(k, (x, y), SPEED)
    }
}
