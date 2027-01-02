//! A horned beast behind a mask that has to be broken first, with a long tail.

use crate::natives::Mind;
use crate::natives::orbit::swing;
use crate::natives::places::Places;
use crate::natives::words::{
    BACK, BURSTS, DIES, GONE, MIRRORED, OFTEN, REGULARLY, WAYS, noise, voice,
};
use z3_engine::characters::sprite::{Sprite, SpriteHitBox, SpriteHooks};
use z3_engine::hero::Hero;

/// Of ten pieces of the mask the last eight fly off at once, and the other ones
/// before, one by one.
const LAST_PIECES: u8 = 7;
/// Of the mask, which breaks in three parts, nothing is left.
const IS_BARE: u8 = 3;
/// The tail has so many parts.
const TAIL: usize = 16;
/// What the tail does, in the animation clock: hangs, gathers, strikes and comes back.
const GATHERS: u8 = 1;
const STRIKES: u8 = 2;
const COMES_BACK: u8 = 3;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Lets a cloud burst at the place that is looked at now.
    pub fn bursts_quietly(&mut self, k: usize) {
        /// The place where the engine shows it.
        const SHOWN_AT: u8 = 11;
        /// Turns that they take.
        const PAUSE: u8 = 31;
        const COLOR: u8 = 12;
        const PARTS: u8 = 3;
        const CLOUD: u8 = 31;
        if let Some((j, _)) = self.spawn_from(k, 0) {
            self.game.look_mut().half_slot = SHOWN_AT;
            self.game.set_sprite_state(j, BURSTS);
            self.game.set_sprite_flags2(j, PARTS);
            self.game.set_sprite_cel_flags(j, COLOR);
            self.set_sprite_x(j, self.game.cast().x);
            self.set_sprite_y(j, self.game.cast().y);
            self.game.set_sprite_main_delay(j, PAUSE);
            self.game.set_sprite_scratch_a(j, CLOUD);
            self.game.set_sprite_floor(j, 2);
        }
    }

    /// Lets a cloud burst with a bang.
    pub fn bursts(&mut self, k: usize) {
        self.sfx2(k, noise::BURSTS);
        self.bursts_quietly(k);
    }

    /// Lets someone large die: slowly, in many clouds.
    pub fn large_one_dies(&mut self, k: usize) {
        /// Turns that they take.
        const PAUSE: u8 = 224;
        self.game.set_sprite_state(k, BURSTS);
        self.game.set_sprite_scratch_a(k, 0);
        self.game.set_sprite_main_delay(k, PAUSE);
    }

    /// Prepares the beast and its tail.
    pub fn beast_begins(&mut self, k: usize) {
        const RADIUS: u8 = 0x30;
        const DOWN: u16 = 0x80;
        self.game.set_tail_radius(RADIUS);
        self.game.set_tail_phase(DOWN);
        self.game.set_tail_swing_state(0);
        self.game.set_tail_next(0);
        self.game.set_tail_velocity(0);
        self.beast_legs(k);
    }

    /// Lets the legs step.
    pub fn beast_legs(&mut self, k: usize) {
        /// Each leg is so many steps behind the next.
        const APART: usize = 8;
        const T: [u8; 32] = [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4,
            3, 2, 1,
        ];
        let t = self.game.sprite(k).subtype2() as usize;
        for i in (0..4).rev() {
            self.game
                .set_tail_leg_frame(i, T[(t + i * APART) % T.len()]);
        }
    }

    /// Swings the tail, and lets it strike at the hero.
    pub fn tail_swings(&mut self, k: usize) {
        const SWINGS_TO: [i8; 2] = [16, -16];
        /// How fast it goes when it strikes, at most.
        const FURTHEST: [u8; 2] = [124, 132];
        const REACHES: u8 = 3;
        /// After so many times something else happens.
        const TIMES: u8 = 3;
        const SWINGS: i16 = 4;
        self.game
            .set_tail_animation_clock(self.game.tail_animation_clock().wrapping_add(1));
        self.beast_legs(k);
        let mask = if self.game.sprite(k).animation_clock() != 0 {
            0
        } else {
            1
        };
        if self.game.scene().frame & mask == 0 {
            let j = self.game.sprite(k).scratch_d() & 1;
            let v = self
                .game
                .tail_swing_state()
                .wrapping_add(if j != 0 { u8::MAX } else { 1 });
            self.game.set_tail_swing_state(v);
            if v.cast_signed() == SWINGS_TO[usize::from(j)] {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
            }
            self.game
                .set_tail_phase(self.game.tail_phase().wrapping_add_signed(v as i8 as i16));
        }
        let a = self.game.sprite(k).animation_clock();
        if a == 0 {
            return;
        }
        if self.game.tail_swing_state() == 0 {
            self.sfx3(k, voice::SWISHES);
        }
        if a == STRIKES {
            let j = self.game.sprite(k).head_direction();
            let v = self.game.tail_velocity().wrapping_add_signed(if j != 0 {
                -SWINGS
            } else {
                SWINGS
            });
            self.game.set_tail_velocity(v);
            if v as u8 == FURTHEST[usize::from(j != 0)] {
                self.game.set_sprite_animation_clock(k, COMES_BACK);
            }
            self.game
                .set_tail_radius(self.game.tail_radius().wrapping_add(REACHES));
        } else if a == TIMES {
            let j = self.game.sprite(k).head_direction() ^ BACK;
            let v = self.game.tail_velocity().wrapping_add_signed(if j != 0 {
                -SWINGS
            } else {
                SWINGS
            });
            self.game.set_tail_velocity(v);
            if v == 0 {
                self.game.set_sprite_animation_clock(k, 0);
            }
            self.game
                .set_tail_radius(self.game.tail_radius().wrapping_sub(REACHES));
        } else if self.game.tail_swing_state() | self.game.sprite(k).aux3_delay() == 0 {
            let hd = self.game.tail_turn() & 1;
            self.game.set_sprite_head_direction(k, hd);
            let (r, _) = self.beside_link(k);
            if (r ^ 1) == hd {
                self.game.set_sprite_animation_clock(k, STRIKES);
                let p = self.sound_pan(k);
                self.game.sounds_mut().effect_b = p | voice::BLAZES;
            }
        }
    }

    /// Walks, faster without the mask.
    pub fn beast_walks(&mut self, k: usize) {
        const STAMPS: u8 = 0x21;
        /// Once in so many turns.
        const EVERY: u8 = 16;
        let mut n = 1
            + usize::from(self.game.scene().frame.is_multiple_of(OFTEN))
            + usize::from(self.game.sprite(k).scratch_c() >= IS_BARE);
        while n != 0 {
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s.is_multiple_of(EVERY) {
                self.game.sounds_mut().effect_a = STAMPS;
            }
            n -= 1;
        }
        self.move_xy(k);
    }

    /// Hurts whoever comes too close.
    pub fn beast_tramples(&mut self, k: usize) {
        /// How far away it still notices someone.
        const NEAR_X: u16 = 36;
        const FROM_Y: u16 = 40;
        const WITHIN_Y: u16 = 64;
        if self.game.scene().frame.is_multiple_of(REGULARLY)
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.cast().x)
                .wrapping_add(NEAR_X)
                < NEAR_X * 2
            && self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.cast().y)
                .wrapping_add(FROM_Y)
                < WITHIN_Y
        {
            self.attempt_damage_to_link_plus_recoil(k);
        }
    }

    /// Now and then strikes or spits. True if it does.
    pub fn beast_strikes(&mut self, k: usize) -> bool {
        /// It walks so many times before it strikes or spits.
        const TIMES: u8 = 4;
        /// Turns that they take.
        const GATHERS_FOR: u8 = 160;
        const SPITS_FOR: u8 = 127;
        let s = self.game.sprite(k).subtype().wrapping_add(1);
        self.game.set_sprite_subtype(k, s);
        if s != TIMES {
            return false;
        }
        self.game.set_sprite_subtype(k, 0);
        if self.random() & 1 != 0 {
            self.game.set_sprite_aux2_delay(k, SPITS_FOR);
            self.sfx3(k, voice::HISSES);
        } else {
            self.game.set_sprite_aux1_delay(k, GATHERS_FOR);
        }
        true
    }

    /// A piece of the mask breaks off.
    pub fn mask_chips(&mut self, k: usize) {
        self.game.cast_mut().counter = self.game.sprite(k).scratch_c().wrapping_add(LAST_PIECES);
        self.mask_piece(k);
        self.sfx2(k, noise::SHATTERS);
    }

    /// What is left of the mask flies apart.
    pub fn mask_bursts(&mut self, k: usize) {
        for j in 1..16 {
            self.game.set_sprite_state(j, GONE);
        }
        self.game.cast_mut().counter = LAST_PIECES;
        loop {
            self.mask_piece(k);
            let t = self.game.cast().counter.wrapping_sub(1);
            self.game.cast_mut().counter = t;
            if (t as i8) < 0 {
                break;
            }
        }
        self.sfx2(k, noise::SHATTERS);
    }

    /// Spits a ball of fire.
    pub fn beast_spits(&mut self, k: usize, fire: u8) {
        const GROWS_FOR: u8 = 32;
        /// Turns that they take.
        const PAUSE: u8 = 32;
        const BELOW: u16 = 28;
        if let Some(j) = self.spawn(k, fire) {
            self.set_sprite_y(j, self.sprite_y(j).wrapping_add(BELOW));
            self.game.set_sprite_main_delay(j, PAUSE);
            self.game.set_sprite_ignore_projectile(j, GROWS_FOR);
        }
    }

    /// The hammer breaks the mask, and throws the hero back.
    pub fn mask_meets_hammer(&mut self, k: usize) {
        /// The engine's bits of a hammer in the hand, and its step of a spark.
        const HAMMER: u8 = 10;
        const SPARKLES: u8 = 5;
        const SPEED: u8 = 0x30;
        const THROWN_FOR: u8 = 8;
        const CRUNCHES: u8 = 0x21;
        if self.game.sprite(k).scratch_c() >= IS_BARE
            || self.game.hero().item_in_hand & HAMMER == 0
            || self.game.hero().sword_y == Hero::NO_REACH
        {
            return;
        }
        if !self.hammer_overlaps(k) {
            return;
        }
        self.game
            .set_sprite_health(k, self.game.sprite(k).health().wrapping_sub(1));
        self.game.sounds_mut().effect_b = CRUNCHES;
        let (x, y) = self.aim(k, SPEED);
        self.game.hero_mut().speed_y = y.cast_signed();
        self.game.hero_mut().speed_x = x.cast_signed();
        self.game.hero_mut().knocked_back_for = THROWN_FOR;
        if self.game.spark().step == 0 {
            self.game.spark_mut().x = y;
            self.game.spark_mut().y = x;
            self.game.spark_mut().step = SPARKLES;
        }
        self.sfx2(k, noise::TINKLES);
    }

    /// One of ten pieces of the mask, as the counter says.
    pub fn mask_piece(&mut self, k: usize) {
        const COLOR: u8 = 13;
        const SPINS_AFTER: u8 = 12;
        /// Turns that they take.
        const SPINS_FROM: u8 = 12;
        const IS_A_PIECE: u8 = 128;
        const X: [i8; 10] = [-16, 0, 16, -16, 0, 16, -8, 8, -16, 16];
        const Y: [i8; 10] = [24, 27, 24, 24, 27, 24, 27, 27, 24, 24];
        const Z: [i8; 10] = [29, 32, 29, 13, 16, 13, 0, 0, 13, 13];
        const XV: [i8; 10] = [-16, -4, 14, -12, 4, 18, -2, 2, -12, 18];
        const YV: [i8; 10] = [-8, -4, -6, 4, 2, 7, 6, 8, 4, 7];
        const ZV: [i8; 10] = [32, 40, 36, 37, 39, 34, 30, 33, 37, 34];
        const F: [u8; 10] = [0, 0, 0x40, 0, 0, 0x40, 0, 0x40, 0, 0x40];
        const G: [u8; 10] = [0, 1, 0, 2, 3, 2, 4, 4, 5, 5];
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            let i = self.game.cast().counter as usize;
            self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(X[i] as i16));
            self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(Y[i] as i16));
            self.game.set_sprite_z(j, Z[i] as u8);
            self.game.set_sprite_velocity_x(j, XV[i] as u8);
            self.game.set_sprite_velocity_y(j, YV[i] as u8);
            self.game.set_sprite_velocity_z(j, ZV[i] as u8);
            self.game.set_sprite_cel_flags(j, F[i] | COLOR);
            self.game.set_sprite_graphics(j, G[i]);
            self.game.set_sprite_scratch_c(j, IS_A_PIECE);
            self.game.set_sprite_flags2(j, 0);
            self.game.set_sprite_aux1_delay(j, SPINS_FROM);
            self.game.set_sprite_ignore_projectile(j, SPINS_AFTER);
            self.game.set_sprite_subtype(j, i as u8);
        }
    }

    /// Whether the head of the hammer is on the mask.
    pub fn hammer_overlaps(&mut self, k: usize) -> bool {
        const BELOW: u8 = 8;
        let mut hitbox = SpriteHitBox::default();
        self.body().player_setup_action_hit_box(&mut hitbox);
        let y = self.game.sprite(k).y_low();
        self.game.set_sprite_y_low(k, y.wrapping_add(BELOW));
        self.setup_sprite_hit_box(k, &mut hitbox);
        self.game.set_sprite_y_low(k, y);
        Sprite::<H>::check_if_hit_boxes_overlap(&hitbox)
    }

    /// Says where each of the sixteen parts of the tail is.
    pub fn tail_bends(&mut self, k: usize) {
        const BELOW: u16 = 0x80;
        const ABOVE: i8 = 40;
        const M: [u8; 32] = [
            0xff, 0xf0, 0xe0, 0xd0, 0xc0, 0xb0, 0xa0, 0x90, 0x80, 0x70, 0x60, 0x50, 0x40, 0x30,
            0x20, 0x10, 0xff, 0xf8, 0xf0, 0xe8, 0xe0, 0xd8, 0xd0, 0xc8, 0xbc, 0xb0, 0xa0, 0x90,
            0x70, 0x40, 0x20, 0x10,
        ];
        const MB: [u8; 16] = [
            0xff, 0xf0, 0xe0, 0xd0, 0xc0, 0xb0, 0xa0, 0x90, 0x80, 0x70, 0x60, 0x50, 0x40, 0x30,
            0x20, 0x10,
        ];
        for (i, far) in MB.into_iter().enumerate() {
            let strikes = self.game.sprite(k).animation_clock() != 0;
            let j = i + if strikes { TAIL } else { 0 };
            let rs = self
                .game
                .tail_phase()
                .wrapping_add(self.game.tail_velocity());
            let f = rs.to_le_bytes()[1].wrapping_sub(1);
            let bend = if (f as i8) < 0 {
                0u16.wrapping_sub(rs)
            } else {
                rs
            };
            let r6 = (u16::from(bend as u8) * u16::from(M[j])).to_le_bytes()[1];
            let angle = (rs & !u16::from(u8::MAX))
                | if (f as i8) < 0 {
                    u16::from(!r6)
                } else {
                    r6 as u16
                };
            let r15 = (u16::from(self.game.tail_radius()) * u16::from(far)).to_le_bytes()[1];
            self.game.set_tail_x(i, swing(angle, r15) as u8);
            self.game.set_tail_y(
                i,
                swing(angle.wrapping_add(BELOW), r15).wrapping_sub(ABOVE) as u8,
            );
        }
    }

    /// A piece of the mask that flies off, bounces and is gone.
    pub fn flying_piece(&mut self, k: usize) {
        /// Turns that they take.
        const PAUSE: u8 = 12;
        const LOOK: u8 = 6;
        const RISES: u8 = 24;
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.scene().frame % REGULARLY) | self.game.sprite(k).aux1_delay() == 0 {
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() ^ MIRRORED);
        }
        self.move_xyz(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game.set_sprite_velocity_z(k, RISES);
            self.game.set_sprite_graphics(k, LOOK);
        }
    }

    /// A beast behind a mask, which field C counts the pieces of. It walks to and
    /// fro, strikes with its tail and spits `fire`.
    pub fn masked_beast(&mut self, k: usize, fire: u8) {
        const GLOWS_WHITE: u8 = 240;
        /// When its tail bursts, part by part, from the tip.
        const BURSTS_FROM: u8 = 128;
        const SPITS_AT: u8 = 0x40;
        const STRIKES_AT: u8 = 96;
        const FAST_FOR: u8 = 32;
        const SLOW_FOR: u8 = 64;
        /// What it does, in this order.
        const STANDS: u8 = 0;
        const WALKS: u8 = 1;
        const TURNS: u8 = 2;
        const WALKS_BACK: u8 = 3;
        /// Turns that they take.
        const PAUSE: u8 = 224;
        const STANDS_PAUSE: u8 = 64;
        const TURNS_FOR: u8 = 32;
        const STANDS_FOR: u8 = 64;
        const TAIL_RESTS_FOR: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        /// Once in so many turns.
        const EVERY: u8 = 8;
        const HIT_TIMER_AT: u8 = 3;
        if self.game.sprite(k).state() == DIES {
            let t = self.game.sprite(k).main_delay();
            if t == 0 {
                self.game.set_sprite_state(k, BURSTS);
                self.game.set_sprite_scratch_a(k, 0);
                self.game.set_sprite_main_delay(k, PAUSE);
                return;
            }
            self.game.set_sprite_hit_timer(k, t | GLOWS_WHITE);
            let j = self.game.tail_next();
            if t < BURSTS_FROM && t.is_multiple_of(EVERY) && usize::from(j) != TAIL {
                self.game.set_tail_next(j + 1);
                self.game.cast_mut().x = self
                    .sprite_x(k)
                    .wrapping_add_signed(self.game.tail_x(j as usize) as i8 as i16);
                self.game.cast_mut().y = self
                    .sprite_y(k)
                    .wrapping_add_signed(self.game.tail_y(j as usize) as i8 as i16);
                self.bursts(k);
            }
            return;
        }
        if self.return_if_inactive(k) {
            return;
        }
        const TAB: [u8; 13] = [3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 1, 1, 0];
        let t = TAB[(self.game.sprite(k).health() / STAYS) as usize];
        self.game.set_sprite_scratch_c(k, t);
        if t != self.game.sprite(k).scratch_e() {
            if t == HIT_TIMER_AT {
                self.game.set_sprite_hit_timer(k, 0);
                self.mask_bursts(k);
            } else {
                self.mask_chips(k);
            }
        }
        self.game.set_sprite_scratch_e(k, t);
        let _ = self.check_damage_from_link(k) != 0;
        self.tail_swings(k);
        self.beast_tramples(k);
        self.mask_meets_hammer(k);
        let a1 = self.game.sprite(k).aux1_delay();
        let a2 = self.game.sprite(k).aux2_delay();
        if a1 == 0 && a2 != 0 {
            if a2 == SPITS_AT {
                self.beast_spits(k, fire);
                if t >= IS_BARE && self.game.sprite(k).animation_clock() == 0 {
                    self.game.set_sprite_animation_clock(k, GATHERS);
                    self.game.set_sprite_aux3_delay(k, TAIL_RESTS_FOR);
                }
            }
            return;
        } else if a1 != 0 {
            if a1 == STRIKES_AT && self.game.sprite(k).animation_clock() == 0 {
                self.game.set_sprite_animation_clock(k, GATHERS);
                self.game.set_sprite_aux3_delay(k, TAIL_RESTS_FOR);
            }
            return;
        }
        const XV: [i8; 8] = [-12, -12, -4, 0, 4, 12, 12, 0];
        const YV: [i8; 8] = [0, 4, 12, 12, 12, 4, 0, 12];
        match self.game.sprite(k).ai_state() {
            STANDS => {
                if (self.game.sprite(k).hit_timer() != 0 || self.game.sprite(k).main_delay() == 0)
                    && !self.beast_strikes(k)
                {
                    let j = usize::from(self.random()) % XV.len();
                    self.game.set_sprite_velocity_x(k, XV[j] as u8);
                    self.game.set_sprite_velocity_y(k, YV[j] as u8);
                    self.game.set_sprite_main_delay(k, STANDS_PAUSE);
                    if t >= IS_BARE {
                        self.game
                            .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() << 1);
                        self.game
                            .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() << 1);
                        self.game
                            .set_sprite_main_delay(k, self.game.sprite(k).main_delay() >> 1);
                    }
                    self.game.set_sprite_ai_state(k, WALKS);
                }
            }
            WALKS => {
                self.beast_walks(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, TURNS_FOR);
                    self.game.set_sprite_ai_state(k, TURNS);
                }
            }
            TURNS => {
                if (self.game.sprite(k).hit_timer() != 0 || self.game.sprite(k).main_delay() == 0)
                    && !self.beast_strikes(k)
                {
                    self.game.set_sprite_main_delay(
                        k,
                        if self.game.sprite(k).scratch_e() >= IS_BARE {
                            FAST_FOR
                        } else {
                            SLOW_FOR
                        },
                    );
                    self.game.set_sprite_velocity_x(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_x()),
                    );
                    self.game.set_sprite_velocity_y(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_y()),
                    );
                    self.game.set_sprite_ai_state(k, WALKS_BACK);
                }
            }
            WALKS_BACK => {
                self.beast_walks(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, STANDS);
                    self.game.set_sprite_main_delay(k, STANDS_FOR);
                }
            }
            _ => {}
        }
    }

    /// Fire that bursts into three.
    pub fn splits_in_three(&mut self, k: usize) {
        /// Each part flies like that.
        const PART: u8 = 3;
        const X: [i8; 3] = [0, 28, -28];
        const Y: [i8; 3] = [-32, 24, 24];
        const D: [u8; 6] = [32, 80, 128, 32, 80, 128];
        self.sfx3(k, voice::SPLITS);
        self.game.set_sprite_state(k, GONE);
        let r = self.random();
        self.game.cast_mut().temporary = r;
        let own = self.game.sprite(k).kind();
        for i in (0..3).rev() {
            if let Some(j) = self.spawn(k, own) {
                self.game.set_sprite_velocity_x(j, X[i] as u8);
                self.game.set_sprite_velocity_y(j, Y[i] as u8);
                self.game.set_sprite_ai_state(j, PART);
                self.game.set_sprite_ignore_projectile(j, PART);
                self.game
                    .set_sprite_main_delay(j, D[usize::from(r % WAYS) + i]);
                self.game.set_sprite_head_direction(j, 0);
                self.game.set_sprite_graphics(j, 1);
            }
        }
        self.game.cast_mut().counter = u8::MAX;
    }

    /// Fire that bursts into four.
    pub fn splits_in_four(&mut self, k: usize) {
        /// Each part flies like that.
        const PART: u8 = 4;
        const X: [i8; 4] = [32, 32, -32, -32];
        const Y: [i8; 4] = [-32, 32, -32, 32];
        self.sfx3(k, voice::SPLITS);
        self.game.set_sprite_state(k, GONE);
        let own = self.game.sprite(k).kind();
        for i in (0..4).rev() {
            if let Some(j) = self.spawn(k, own) {
                self.game.set_sprite_velocity_x(j, X[i] as u8);
                self.game.set_sprite_velocity_y(j, Y[i] as u8);
                self.game.set_sprite_ai_state(j, PART);
                self.game.set_sprite_ignore_projectile(j, PART);
            }
        }
        self.game.cast_mut().counter = u8::MAX;
    }
}
