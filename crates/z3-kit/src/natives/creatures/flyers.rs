//! Those who fly.

use crate::natives::Mind;
use crate::natives::words::{
    DIES, GONE, MIRRORED, OFTEN, RARELY, SOMETIMES, TURNED, UNTOUCHABLE, noise, voice,
};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;
use z3_engine::hero::Hero;
use z3_engine::state::numbers::Amount;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Sleeps until the hero is near, then flutters around them.
    pub fn bat(&mut self, slot: usize) {
        const ANGLES: u8 = 16;
        /// What it does, in this order.
        const SLEEPS: u8 = 0;

        /// Turns that they take.
        const SLEEPS_FOR: u8 = 64;
        const PAUSE: u8 = 64;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        /// How far away it still notices someone.
        const NEAR_Y: u8 = 0x28;
        const NEAR_X: u8 = 0x28;
        const FLUTTERS_TIMES: u8 = 64;
        /// Once in so many turns.
        const EVERY: u8 = 8;
        /// It happens once in so many chances.
        const CHANCES: u8 = 4;
        const STEP: [i8; 2] = [1, -1];
        const START_ANGLE: [i8; 4] = [2, 10, 6, 14];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        if self.game.sprite(slot).ai_state() != SLEEPS {
            let delay = self.game.sprite(slot).main_delay();
            if delay == 0 {
                self.game.set_sprite_ai_state(slot, SLEEPS);
                self.game.set_sprite_main_delay(slot, SLEEPS_FOR);
                self.game.set_sprite_graphics(slot, 0);
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
            } else {
                if delay.is_multiple_of(EVERY) {
                    let phase = usize::from(self.game.sprite(slot).scratch_b() & 1);
                    self.game.set_sprite_scratch_a(
                        slot,
                        self.game
                            .sprite(slot)
                            .scratch_a()
                            .wrapping_add(STEP[phase] as u8),
                    );
                    if self.random().is_multiple_of(CHANCES) {
                        self.game.set_sprite_scratch_b(
                            slot,
                            self.game.sprite(slot).scratch_b().wrapping_add(1),
                        );
                    }
                }
                let angle = usize::from(self.game.sprite(slot).scratch_a() % ANGLES);
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityX,
                    crate::natives::RING_X[angle],
                );
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityY,
                    crate::natives::RING_Y[angle],
                );
                self.game
                    .set_sprite_graphics(slot, (self.game.scene().frame / STAYS % 2) + 1);
            }
        } else {
            if ((slot as u8 ^ self.game.scene().frame) % OFTEN)
                | self.game.sprite(slot).main_delay()
                != 0
            {
                return;
            }
            let (direction, x_difference, y_difference) = self.direction_and_deltas(slot);
            if y_difference.wrapping_add(NEAR_Y) >= NEAR_Y * 2
                || x_difference.wrapping_add(NEAR_X) >= NEAR_X * 2
            {
                return;
            }
            self.sfx3(slot, voice::FLUTTERS);
            self.game
                .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
            self.game.set_sprite_main_delay(slot, PAUSE);
            self.game.set_sprite_scratch_b(slot, FLUTTERS_TIMES);
            self.game
                .set_sprite_scratch_a(slot, START_ANGLE[usize::from(direction)] as u8);
        }
    }

    /// Sits until the hero is near, then hunts them and flees.
    pub fn raven(&mut self, k: usize) {
        /// How far away it sees the hero, across and down.
        const SIGHT: (u16, u16) = (0x50, 0x58);
        const WIDTH: u16 = 0xa0;
        /// The second is for one that does not flee.
        const HUNTS_FOR: [u8; 2] = [16, 248];
        const FLEES_FASTER: u8 = 48;
        const FAST: u8 = 32;
        /// What it does, in this order.
        const RISES_UP: u8 = 1;
        const HUNTS: u8 = 2;
        const FLEES: u8 = 3;
        /// Turns that they take.
        const RISES_UP_FOR: u8 = 24;
        const SPEED: u8 = 32;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xy(k);
        let state = self.game.sprite(k).ai_state();
        if state == 0 {
            let right = self.is_right_of_link(k);
            self.game.set_sprite_cel_flags(
                k,
                (self.game.sprite(k).cel_flags() & !MIRRORED) | (right * MIRRORED),
            );
            let x = self.game.hero().x.wrapping_sub(self.game.cast().x);
            let y = self.game.hero().y.wrapping_sub(self.game.cast().y);
            if x.wrapping_add(SIGHT.0 + u16::from((x as i16) >= 0)) < WIDTH
                && y.wrapping_add(SIGHT.1 + u16::from((y as i16) >= 0)) < WIDTH
            {
                self.game.set_sprite_ai_state(k, RISES_UP);
                self.game.set_sprite_main_delay(k, RISES_UP_FOR);
                self.sfx3(k, voice::FLUTTERS);
            }
            return;
        }
        if state == 1 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, HUNTS);
                self.game
                    .set_sprite_main_delay(k, HUNTS_FOR[self.game.sprite(k).scratch_a() as usize]);
                self.apply_speed_towards_link(k, SPEED);
            }
            self.game
                .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
            self.game
                .set_sprite_graphics(k, (self.game.scene().frame / 2 % 2) + 1);
            return;
        }
        if state > FLEES {
            return;
        }
        if state == 2
            && self.game.sprite(k).main_delay() == 0
            && !(self.game.cast().in_second_world != 0 && self.game.sprite(k).scratch_a() != 0)
        {
            self.game.set_sprite_ai_state(k, FLEES);
        }
        let fleeing = state == FLEES;
        if ((k as u8) ^ self.game.scene().frame) & 1 == 0 {
            let (mut xv, mut yv) = self.aim(k, if fleeing { FLEES_FASTER } else { FAST });
            if fleeing {
                xv = 0u8.wrapping_sub(xv);
                yv = 0u8.wrapping_sub(yv);
            }
            let ox = self.game.sprite(k).velocity_x();
            if ox != xv {
                self.game.set_sprite_velocity_x(
                    k,
                    ox.wrapping_add(if (ox.wrapping_sub(xv) as i8) < 0 {
                        1
                    } else {
                        u8::MAX
                    }),
                );
            }
            let oy = self.game.sprite(k).velocity_y();
            if oy != yv {
                self.game.set_sprite_velocity_y(
                    k,
                    oy.wrapping_add(if (oy.wrapping_sub(yv) as i8) < 0 {
                        1
                    } else {
                        u8::MAX
                    }),
                );
            }
        }
        self.game
            .set_sprite_graphics(k, (self.game.scene().frame / 2 % 2) + 1);
        let flip = u8::from((self.game.sprite(k).velocity_x() as i8) < 0);
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & !MIRRORED) | (flip * MIRRORED),
        );
    }

    /// Follows slowly through everything.
    pub fn ghost(&mut self, k: usize) {
        const HIGHEST: u8 = 12;
        /// It turns its head one time in four.
        const SELDOM_CHANCES: u8 = 12;
        const LEAST: u8 = 16;
        const LONGER: u8 = 32;
        const ACCELERATION: [i8; 4] = [1, -1, 2, -2];
        const Z_TARGET: [i8; 2] = [8, -8];
        const X_TARGET: [i8; 4] = [16, -16, 28, -28];
        const Y_VELOCITY: [i8; 2] = [8, -8];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        if self.game.sprite(k).scratch_e() != 0 {
            let z = self.game.sprite(k).z().wrapping_add(1);
            self.game.set_sprite_z(k, z);
            if z == HIGHEST {
                self.game.set_sprite_scratch_e(k, 0);
            }
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.move_xy(k);
        let frame = self.game.scene().frame;
        if frame & 1 == 0 {
            let phase = usize::from(self.game.sprite(k).scratch_g() & 1);
            let z_velocity = self
                .game
                .sprite(k)
                .velocity_z()
                .wrapping_add(ACCELERATION[phase] as u8);
            self.game.set_sprite_velocity_z(k, z_velocity);
            if z_velocity == Z_TARGET[phase] as u8 {
                self.game
                    .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
            }
        }
        self.move_z(k);
        self.game.set_sprite_velocity_y(k, 0);
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_ai_state(k, 1);
                let head = if self.random() & SELDOM_CHANCES == 0 {
                    u8::from(self.is_below_link(k) != 0)
                } else {
                    self.random() & 1
                };
                self.game.set_sprite_head_direction(k, head);
            }
            1 => {
                if frame & 1 == 0 {
                    let j = usize::from(
                        (self.game.sprite(k).animation_clock() & 1)
                            + if self.game.cast().in_second_world != 0 {
                                2
                            } else {
                                0
                            },
                    );
                    let x_velocity = self
                        .game
                        .sprite(k)
                        .velocity_x()
                        .wrapping_add(ACCELERATION[j] as u8);
                    self.game.set_sprite_velocity_x(k, x_velocity);
                    if x_velocity == X_TARGET[j] as u8 {
                        self.game.set_sprite_animation_clock(
                            k,
                            self.game.sprite(k).animation_clock().wrapping_add(1),
                        );
                        self.game.set_sprite_ai_state(k, 0);
                        let delay = self.some_turns(LEAST, LONGER);
                        self.game.set_sprite_main_delay(k, delay);
                    }
                }
                let head = usize::from(self.game.sprite(k).head_direction());
                self.game.set_sprite_velocity_y(k, Y_VELOCITY[head] as u8);
            }
            _ => {}
        }
    }

    /// Bounces between walls and drains magic.
    pub fn bubble(&mut self, k: usize) {
        const DRAINS: i64 = 8;
        /// Turns that they take.
        const PAUSE: u8 = 16;
        const DRAIN_SOUND: u8 = 0x1d;
        if self.return_if_inactive(k) {
            return;
        }
        if self.check_damage_to_link(k) && self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_main_delay(k, PAUSE);
            let magic = self.game.amount(Amount::Magic);
            if magic < DRAINS {
                self.game.set_amount(Amount::Magic, 0);
            } else {
                self.game.set_amount(Amount::Magic, magic - DRAINS);
                self.game.sounds_mut().effect_b = DRAIN_SOUND;
            }
        }
        self.move_xy(k);
        self.bounce_from_tile_collision(k);
    }

    /// Slides over the floor in wide steps.
    pub fn skater(&mut self, k: usize) {
        /// Turns that each of its feet stays.
        const STEP: u8 = 8;
        /// What it does, in this order.
        const STANDS: u8 = 0;
        const SPEEDS_UP: u8 = 1;
        /// Turns that they take.
        const STANDS_FOR: u8 = 64;
        const SPEEDS_UP_LEAST: u8 = 12;
        const SPEEDS_UP_LONGER: u8 = 16;
        const FLAGS: [u8; 4] = [0x40, 0, 0x40, 0];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game.set_sprite_ai_state(k, STANDS);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        if self.game.sprite(k).wall_collision() == 0 {
            self.move_xy(k);
        }
        self.check_tile_collision(k);
        let clock = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, clock);
        self.game.set_sprite_graphics(k, (clock / STEP) & 2);
        if self.game.sprite(k).ai_state() == STANDS {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, SPEEDS_UP);
                let d = self.is_right_of_link(k) + self.is_below_link(k) * 2;
                self.game.set_sprite_scratch_d(k, d);
                let f = self.game.sprite(k).cel_flags();
                self.game
                    .set_sprite_cel_flags(k, f & !MIRRORED | FLAGS[d as usize]);
                let delay = self.some_turns(SPEEDS_UP_LEAST, SPEEDS_UP_LONGER);
                self.game.set_sprite_main_delay(k, delay);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
        } else if self.game.sprite(k).ai_state() == SPEEDS_UP {
            const AX0: [i8; 4] = [1, -1, 1, -1];
            const AY0: [i8; 4] = [1, 1, -1, -1];
            const AX1: [i8; 4] = [-1, 1, -1, 1];
            const AY1: [i8; 4] = [-1, -1, 1, 1];
            let d = self.game.sprite(k).scratch_d() as usize;
            if self.game.sprite(k).main_delay() != 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_add(AX0[d]),
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_add(AY0[d]),
                );
                self.game.set_sprite_graphics(k, clock / STEP % 2);
            } else {
                let xv = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityX)
                    .wrapping_add(AX1[d]);
                let yv = self
                    .game
                    .sprite(k)
                    .signed_field(SpriteField::VelocityY)
                    .wrapping_add(AY1[d]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
                if yv == 0 {
                    self.game.set_sprite_ai_state(k, STANDS);
                    self.game.set_sprite_main_delay(k, STANDS_FOR);
                }
            }
        }
    }

    /// Appears, casts and fades.
    pub fn wizard(&mut self, k: usize, casts: &mut impl FnMut(&mut Self, usize)) {
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const CASTS: u8 = 1;
        const FADES: u8 = 2;
        const IS_HIDDEN: u8 = 3;
        /// Turns that they take.
        const PAUSE: u8 = 63;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const CASTS_AT: u8 = 32;
        const LEAST: u8 = 32;
        const LONGER: u8 = 32;
        const CLOAK_GFX: [u8; 4] = [4, 2, 0, 6];
        const ATTACK_GFX: [u8; 8] = [0, 1, 1, 1, 1, 1, 1, 0];
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match state {
            WAITS if delay == 0 => {
                self.game.set_sprite_velocity_x(k, 1);
                self.game.set_sprite_velocity_y(k, 1);
                if self.check_tile_collision(k) == 0 {
                    let d = self.direction_to_face_link(k);
                    self.game.set_sprite_ai_state(k, CASTS);
                    self.game.set_sprite_main_delay(k, PAUSE);
                    self.game.set_sprite_scratch_d(k, d);
                    self.game.set_sprite_graphics(k, CLOAK_GFX[d as usize]);
                } else {
                    self.game.set_sprite_state(k, GONE);
                }
            }
            CASTS if delay == 0 => {
                self.game.set_sprite_ai_state(k, FADES);
                self.game.set_sprite_main_delay(k, PAUSE);
            }
            FADES => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, IS_HIDDEN);
                    self.game.set_sprite_main_delay(k, PAUSE);
                    return;
                }
                if delay == CASTS_AT {
                    casts(self, k);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game
                    .set_sprite_graphics(k, ATTACK_GFX[(delay / STAYS) as usize] + CLOAK_GFX[d]);
            }
            IS_HIDDEN if delay == 0 => {
                if self.game.sprite(k).scratch_b() != 0 {
                    self.game.set_sprite_state(k, GONE);
                }
                self.game.set_sprite_ai_state(k, WAITS);
                let d = self.some_turns(LEAST, LONGER);
                self.game.set_sprite_main_delay(k, d);
            }
            _ => {}
        }
    }

    /// Hops, and flies off when someone comes.
    pub fn bird(&mut self, slot: usize) {
        /// How fast it falls and rises at most.
        const FASTEST_DOWN: i8 = -15;
        const FASTEST_UP: u8 = 0x10;
        /// What it does, in this order.
        const HOPS: u8 = 0;
        const FLIES_OFF: u8 = 1;
        if self.return_if_inactive(slot) {
            return;
        }
        self.move_xy(slot);
        self.move_z(slot);
        match self.game.sprite(slot).ai_state() {
            HOPS => {
                self.game.set_sprite_graphics(slot, 0);
                let z_velocity = self.game.sprite(slot).velocity_z().wrapping_sub(1);
                self.game.set_sprite_velocity_z(slot, z_velocity);
                if (z_velocity.wrapping_sub(FASTEST_DOWN.cast_unsigned()) as i8) < 0 {
                    self.game.set_sprite_ai_state(slot, FLIES_OFF);
                }
            }
            FLIES_OFF => {
                let z_velocity = self.game.sprite(slot).velocity_z().wrapping_add(2);
                self.game.set_sprite_velocity_z(slot, z_velocity);
                if (z_velocity.wrapping_sub(FASTEST_UP) as i8) >= 0 {
                    self.game.set_sprite_ai_state(slot, HOPS);
                }
                let animation = self.game.sprite(slot).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(slot, animation);
                self.game.set_sprite_graphics(slot, animation >> 1 & 1);
            }
            _ => {}
        }
    }

    /// Rushes from wall to wall.
    pub fn flying_skull(&mut self, k: usize) {
        const SPEED: u8 = 16;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        if self.game.sprite(k).scratch_f() != 0 {
            self.game.set_sprite_velocity_x(k, 0);
            self.game.set_sprite_velocity_y(k, 0);
        }
        self.move_xy(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        let delay = self.game.sprite(k).main_delay();
        if delay == 0 && !self.is_turn_of(k, OFTEN) {
            return;
        }
        if delay != 0 && delay & 1 != 0 {
            return;
        }
        let (mut tx, mut ty) = self.aim_signed(k, SPEED);
        if delay == 0 {
            tx = tx.wrapping_neg();
            ty = ty.wrapping_neg();
        }
        self.game
            .sprite_mut(k)
            .approach_velocity(tx as u8, ty as u8);
    }

    /// What bursts out of a [`Self::balloon`].
    pub fn small_balloon(&mut self, k: usize) {
        const RISES: u8 = 16;
        let subtype = self.game.sprite(k).subtype2();
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_subtype2(k, subtype.wrapping_sub(1));
        if self.return_if_recoiling(k) {
            return;
        }
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
        self.move_z(k);
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_velocity_z(k, RISES);
        }
        self.move_xy(k);
        self.check_tile_collision2(k);
        self.bounce_off_wall(k);
        self.check_damage_to_and_from_link(k);
    }

    /// Drifts, and crackles with lightning.
    pub fn jellyfish(&mut self, k: usize, splits: &mut impl FnMut(&mut Self, usize)) {
        const SHIVERS: [u8; 2] = [8, 248];
        const ANGLES: u8 = 16;
        /// What it does, in this order.
        const DRIFTS: u8 = 0;
        const CRACKLES: u8 = 1;
        const SPLITS: u8 = 2;
        /// Turns that they take.
        const CRACKLES_FOR: u8 = 128;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const CRACKLES_LEAST: u8 = 128;
        const CRACKLES_LONGER: u8 = 64;
        /// It happens once in so many chances.
        const CHANCES: u8 = 4;
        const XV: [i8; 16] = [
            0, 8, 11, 14, 16, 14, 11, 8, 0, -8, -11, -14, -16, -14, -11, -8,
        ];
        const YV: [i8; 16] = [
            -16, -14, -11, -8, 0, 8, 11, 14, 16, 14, 11, 8, 0, -9, -11, -14,
        ];
        const G: [u8; 2] = [0, 3];
        let _c = self.game.sprite(k).scratch_c();
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        let recoil_from_split = self.game.sprite(k).aux2_delay() != 0;
        if !recoil_from_split && self.game.sprite(k).ai_state() == SPLITS {
            self.game.set_sprite_ignore_projectile(k, 2);
            self.game
                .set_sprite_velocity_x(k, SHIVERS[usize::from(self.game.scene().frame / 2 % 2)]);
            self.move_x(k);
            if self.game.sprite(k).main_delay() == 0 {
                splits(self, k);
                self.game.set_sprite_state(k, GONE);
            }
            return;
        }
        if !recoil_from_split {
            self.check_damage_to_and_from_link(k);
        }
        if !recoil_from_split && self.is_turn_of(k, SOMETIMES) {
            let a = self.game.sprite(k).scratch_a().wrapping_add(
                if self.game.sprite(k).scratch_b() & 1 != 0 {
                    u8::MAX
                } else {
                    1
                },
            );
            self.game.set_sprite_scratch_a(k, a);
            if self.random().is_multiple_of(CHANCES) {
                self.game
                    .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
            }
        }
        if !recoil_from_split {
            let i = usize::from(self.game.sprite(k).scratch_a() % ANGLES);
            self.game.set_sprite_velocity_x(k, XV[i] as u8);
            self.game.set_sprite_velocity_y(k, YV[i] as u8);
        }
        if recoil_from_split
            || ((k as u8 ^ self.game.scene().frame) % OFTEN) | self.game.sprite(k).main_delay() == 0
        {
            if self.game.sprite(k).wall_collision() == 0 {
                self.move_xy(k);
            }
            self.check_tile_collision2(k);
        }
        let c = usize::from(self.game.sprite(k).scratch_c());
        self.game
            .set_sprite_graphics(k, (self.game.scene().frame / STAYS % 2) + G[c]);
        if self.game.sprite(k).ai_state() != DRIFTS {
            if self.game.sprite(k).main_delay() != 0 {
                self.game
                    .set_sprite_graphics(k, (self.game.scene().frame >> 1 & 2) + G[c]);
                return;
            }
            self.game.set_sprite_ai_state(k, DRIFTS);
        } else if self.game.sprite(k).aux1_delay() != 0 {
            return;
        } else if self.random() & 1 == 0 {
            self.game.set_sprite_main_delay(k, CRACKLES_FOR);
            self.game.set_sprite_ai_state(k, CRACKLES);
            return;
        }
        let d = self.some_turns(CRACKLES_LEAST, CRACKLES_LONGER);
        self.game.set_sprite_aux1_delay(k, d);
    }

    /// Circles its ruler, then flies at the hero.
    pub fn fire_bat(
        &mut self,
        k: usize,
        circles_ruler: &mut impl FnMut(&mut Self, usize),
        flaps: &mut impl FnMut(&mut Self, usize),
    ) {
        const AT_LEAST: u8 = 35;
        /// Fire does not hurt it.
        const FIRE_PASSES: u8 = 64;
        /// What it does, in this order.
        const CIRCLES: u8 = 0;
        const GATHERS: u8 = 1;
        const FLIES: u8 = 2;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const SPEED: u8 = 48;
        if self.return_if_inactive(k) {
            return;
        }
        let _ = self.check_damage_to_link(k);
        match self.game.sprite(k).ai_state() {
            CIRCLES => {
                circles_ruler(self, k);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, GATHERS);
                } else {
                    self.game.set_sprite_graphics(k, d >> 2 & 1);
                }
            }
            GATHERS => {
                circles_ruler(self, k);
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s / STAYS % 2);
            }
            FLIES => {
                self.move_xy(k);
                self.game.set_sprite_deflection_bits(k, FIRE_PASSES);
                let a = self.game.sprite(k).aux1_delay();
                if a == 0 {
                    let d = self.game.sprite(k).main_delay();
                    if d == 0 {
                        flaps(self, k);
                        flaps(self, k);
                    } else {
                        let mut t = d.wrapping_sub(1);
                        if t == 0 {
                            t = AT_LEAST;
                            self.game.set_sprite_aux1_delay(k, t);
                        }
                        self.game.set_sprite_graphics(k, t / STAYS % 2);
                    }
                } else if a == 1 {
                    self.apply_speed_towards_link(k, SPEED);
                    self.sfx3(k, voice::FLUTTERS);
                    flaps(self, k);
                    flaps(self, k);
                } else {
                    const G: [u8; 9] = [4, 4, 4, 3, 3, 3, 2, 2, 2];
                    self.game.set_sprite_graphics(k, G[(a / STAYS) as usize]);
                }
            }
            _ => {}
        }
    }

    /// Floats after the hero and bursts.
    pub fn balloon(
        &mut self,
        k: usize,
        finds_another: &mut impl FnMut(&mut Self) -> bool,
        pushes_hero: &mut impl FnMut(&mut Self, usize),
    ) {
        /// Turns that they take.
        const PAUSE: u8 = 3;
        const NEXT_PAUSE: u8 = 15;
        const SPEED: u8 = 4;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_main_delay(k, PAUSE);
            if !finds_another(self) {
                self.game.set_sprite_state(k, DIES);
                self.game.set_sprite_hit_timer(k, 0);
                self.game.set_sprite_main_delay(k, NEXT_PAUSE);
                return;
            }
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.is_turn_of(k, SOMETIMES) {
            let (tx, ty) = self.aim_signed(k, SPEED);
            self.game
                .sprite_mut(k)
                .approach_velocity(tx as u8, ty as u8);
        }
        self.move_xy(k);
        if self.check_damage_to_link(k) {
            pushes_hero(self, k);
        }
        self.check_damage_from_link(k);
        self.check_tile_collision2(k);
        self.bounce_off_wall(k);
    }

    /// Circles above the hero.
    pub fn vulture(
        &mut self,
        k: usize,
        aims: &mut impl FnMut(&mut Self, usize, u8) -> (i8, i8, i16, i16),
    ) {
        /// Each circles at its own speed.
        const OTHERS: u8 = 16;
        const SLOWEST: u8 = 24;
        /// What it does, in this order.
        const SITS: u8 = 0;
        const CIRCLES: u8 = 1;
        /// Turns that they take.
        const CIRCLES_FOR: u8 = 16;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 0x28;
        const NEAR_Y: u8 = 0x28;
        const AI_STATE_AT: u8 = 160;
        const GRAPHICS: [u8; 4] = [1, 2, 3, 2];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xy(k);
        match self.game.sprite(k).ai_state() {
            SITS => {
                let timer = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, timer);
                if timer == AI_STATE_AT {
                    self.game.set_sprite_ai_state(k, CIRCLES);
                    self.sfx3(k, voice::FLUTTERS);
                    self.game.set_sprite_main_delay(k, CIRCLES_FOR);
                }
            }
            CIRCLES => {
                let frame = self.game.scene().frame;
                self.game
                    .set_sprite_graphics(k, GRAPHICS[usize::from(frame / 2) % GRAPHICS.len()]);
                if self.game.sprite(k).main_delay() != 0 {
                    self.game
                        .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
                    return;
                }
                if (k as u8 ^ frame) & 1 != 0 {
                    return;
                }
                let (x_velocity, y_velocity, x_difference, y_difference) =
                    aims(self, k, (k as u8 % OTHERS) + SLOWEST);
                self.game
                    .set_sprite_velocity_x(k, y_velocity.wrapping_neg() as u8);
                self.game.set_sprite_velocity_y(k, x_velocity as u8);
                if (x_difference as u8).wrapping_add(NEAR_X) < NEAR_X * 2
                    && (y_difference as u8).wrapping_add(NEAR_Y) < NEAR_Y * 2
                {
                    return;
                }
                self.game.set_sprite_velocity_y(
                    k,
                    self.game
                        .sprite(k)
                        .velocity_y()
                        .wrapping_add((y_velocity >> 2) as u8),
                );
                self.game.set_sprite_velocity_x(
                    k,
                    self.game
                        .sprite(k)
                        .velocity_x()
                        .wrapping_add((x_velocity >> 2) as u8),
                );
            }
            _ => {}
        }
    }

    /// Rises from a fire and swoops.
    pub fn circling_fire_bat(&mut self, k: usize, flies: &mut impl FnMut(&mut Self, usize)) {
        const SPEED: u8 = 80;
        if self.return_if_inactive(k) {
            return;
        }
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_e(),
        ]);
        let (a, b) = self.aim_at(k, (x, y), 2);
        let (c, d) = self.aim_at(k, (x, y), SPEED);
        self.game.set_sprite_velocity_x(k, d.wrapping_sub(a));
        self.game
            .set_sprite_velocity_y(k, (0u8).wrapping_sub(c).wrapping_sub(b));
        flies(self, k);
    }

    /// A head that has left its body, and spits once in so many turns.
    pub fn flying_head(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize, u8) -> Option<usize>,
    ) {
        /// The engine's recoil just after a hit.
        const HIT_AT: u8 = 14;
        const ANGLES: u8 = 16;
        const SPITS_EVERY: u8 = 32;
        const LIFT: u8 = 4;
        const SPEED: u8 = 32;
        const RECOILS: u8 = 8;
        const XL: [u8; 2] = [0x98, 0x58];
        const YL: [u8; 2] = [0xb0, 0x50];
        const YV: [u8; 2] = [24, (-24i8) as u8];
        const XV: [u8; 2] = [32, (-32i8) as u8];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() == HIT_AT {
            self.game.set_sprite_scratch_f(k, RECOILS);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        let sub = self.game.sprite(k).subtype().wrapping_sub(1);
        self.game.set_sprite_subtype(k, sub);
        if (sub as i8) < 0 {
            self.game.set_sprite_subtype(k, 2);
            self.game.set_sprite_head_direction(
                k,
                self.game.sprite(k).head_direction().wrapping_add(1) % ANGLES,
            );
        }
        if self.game.sprite(k).main_delay() != 0 {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if let Some(j) = spits(self, k, SPITS_EVERY) {
            let z = self.game.sprite(k).subpixel_z().wrapping_sub(1);
            self.game.set_sprite_subpixel_z(k, z);
            if (z as i8) < 0 {
                self.game.set_sprite_subpixel_z(k, LIFT);
                let (x, y) = self.aim(k, SPEED);
                self.game.set_sprite_velocity_x(j, x);
                self.game.set_sprite_velocity_y(j, y);
            }
        }
        let j = (self.game.sprite(k).scratch_g() & 1) as usize;
        let x = self.game.sprite(k).velocity_x();
        if x != XV[j] {
            self.game
                .set_sprite_velocity_x(k, x.wrapping_add(if j != 0 { u8::MAX } else { 1 }));
        }
        if self.game.sprite(k).x_low() & !1 == XL[j] {
            self.game
                .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
        }
        let j = (self.game.sprite(k).animation_clock() & 1) as usize;
        let y = self.game.sprite(k).velocity_y();
        if y != YV[j] {
            self.game
                .set_sprite_velocity_y(k, y.wrapping_add(if j != 0 { u8::MAX } else { 1 }));
        }
        if self.game.sprite(k).y_low() & !1 == YL[j] {
            self.game.set_sprite_animation_clock(
                k,
                self.game.sprite(k).animation_clock().wrapping_add(1),
            );
        }
        if self.game.sprite(k).scratch_f() == 0 {
            self.move_xy(k);
        }
    }

    /// Heals who comes to her.
    pub fn big_fairy(
        &mut self,
        k: usize,
        glitters: &mut impl FnMut(&mut Self, usize),
        spawns: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        /// The engine's number of what she says.
        const WELCOME: u16 = 0x15a;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const HEALS: u8 = 1;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 0x30;
        const NEAR_Y: u8 = 0x30;
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).ai_state() == WAITS {
            glitters(self, k);
            self.game.set_sprite_scratch_a(k, 1);
            let (_, dx, dy) = self.direction_and_deltas(k);
            if dx.wrapping_add(NEAR_X) < NEAR_X * 2 && dy.wrapping_add(NEAR_Y) < NEAR_Y * 2 {
                self.link_cancel_dash();
                self.game.set_sprite_ai_state(k, HEALS);
                self.game.dialogue_mut().number = WELCOME;
                self.show_message_minimal();
                self.game.hero_mut().is_held = 1;
                if let Some(j) = spawns(self, k) {
                    puts_there(self, j);
                    self.game.set_sprite_head_direction(j, 1);
                    self.game.set_sprite_y_low(
                        j,
                        self.game
                            .sprite(j)
                            .y_low()
                            .wrapping_sub(self.game.sprite(k).z()),
                    );
                    self.game.set_sprite_z(j, 0);
                }
            }
        }
    }

    /// Drops from the ceiling and carries the hero off.
    pub fn hand(
        &mut self,
        k: usize,
        carries_off: &mut impl FnMut(&mut Self),
        wakes_hero: &mut impl FnMut(&mut Self),
    ) {
        const SCREEN: u16 = 0x100;
        /// It opens and closes with this beat.
        const GRABS: u8 = 0x20;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const DROPS: u8 = 1;
        const RISES_UP: u8 = 2;
        /// Turns that they take.
        const DROPS_FOR: u8 = 63;
        /// How fast it falls or rises at most.
        const FASTEST: i8 = -64;
        /// How fast it falls or rises at most.
        const RISES_UP_FASTEST: i8 = 64;
        const HEAVY: i8 = 3;
        const BELOW: u16 = 3;
        const ABOVE: u16 = 16;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_a() != 0 {
            let y = self
                .sprite_y(k)
                .wrapping_sub(self.game.sprite(k).z() as u16)
                .wrapping_add(BELOW);
            self.game.hero_mut().x = self.sprite_x(k);
            self.game.hero_mut().y = y;
            self.game.hero_mut().is_held = 1;
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().speed_x = 0;
            self.game.hero_mut().speed_y = 0;
            self.game.hero_mut().step_y = 0;
            self.game.hero_mut().step_x = 0;
            if y.wrapping_sub(self.game.camera().back_y)
                .wrapping_sub(ABOVE)
                >= SCREEN
            {
                self.game.hero_mut().is_held = 0;
                self.game.hero_mut().untouchable = 0;
                carries_off(self);
                wakes_hero(self);
                return;
            }
        } else {
            self.check_damage_from_link(k);
        }
        match self.game.sprite(k).ai_state() {
            WAITS => {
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
                    self.game.set_sprite_ai_state(k, DROPS);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, DROPS_FOR);
                }
            }
            DROPS => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, RISES_UP);
                }
                self.game
                    .set_sprite_graphics(k, if t & GRABS != 0 { 0 } else { 1 });
                if self.check_damage_to_link(k) {
                    self.game.set_sprite_scratch_a(k, 1);
                    self.game.set_sprite_flags3(k, UNTOUCHABLE);
                    self.sfx3(k, voice::HISSES);
                }
            }
            RISES_UP => {
                let old = self.game.sprite(k).z();
                self.move_z(k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv < RISES_UP_FASTEST {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_add(2),
                    );
                }
                let z = self.game.sprite(k).z();
                if ((old ^ z) as i8) < 0 && (z as i8) >= 0 {
                    self.game.set_sprite_state(k, GONE);
                }
            }
            _ => {}
        }
    }

    /// Buzzes around whom it is after.
    pub fn bee(
        &mut self,
        k: usize,
        glitters: &mut impl FnMut(&mut Self, usize),
        buzzes: &mut impl FnMut(&mut Self, usize),
    ) {
        /// The engine's number of what is said when the hero catches it.
        const CAUGHT: u16 = 0xc8;
        /// It loses interest in so many steps.
        const TIRED: u8 = 16;
        const TIRES: u8 = 8;
        /// Each goes for its own place on someone.
        const PLACES: u8 = 4;
        const BETWEEN: u16 = 5;
        const SPEED: u8 = 20;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        if self.game.sprite(k).head_direction() != 0 {
            glitters(self, k);
        }
        buzzes(self, k);
        self.move_xy(k);
        let f = (k as u8) ^ self.game.scene().frame;
        self.game.set_sprite_graphics(k, f >> 1 & 1);
        if self.game.sprite(k).aux4_delay() == 0 {
            self.check_damage_to_link(k);
            if self.check_damage_from_link(k) & 2 != 0 {
                self.show_message(CAUGHT);
                self.game.set_sprite_ai_state(k, 2);
                return;
            }
        }
        if self.game.scene().frame == 0 && self.game.sprite(k).scratch_a() != TIRED {
            self.game
                .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_sub(TIRES));
        }
        if self.game.sprite(k).main_delay() == 0 {
            let x = self
                .game
                .hero()
                .x
                .wrapping_add((self.random() % PLACES) as u16 * BETWEEN);
            let y = self
                .game
                .hero()
                .y
                .wrapping_add((self.random() % PLACES) as u16 * BETWEEN);
            let (xv, yv) = self.aim_at_signed(k, x, y, SPEED);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !MIRRORED | if xv < 0 { 0 } else { MIRRORED },
            );
            self.game
                .set_sprite_main_delay(k, (k as u8).wrapping_add(self.game.sprite(k).scratch_a()));
        }
    }

    /// The core of someone, thrown ahead. It can be hurt, and spins until they fetch it.
    pub fn thrown_core(&mut self, k: usize) {
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const LOOKS: u8 = 4;
        const OF: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & !TURNED) | OF[(s / STAYS % LOOKS) as usize],
        );
        if self.game.sprite(k).main_delay() != 0 {
            self.move_xy(k);
            let _ = self.bounce_from_tile_collision(k);
        }
    }

    /// Throws its core ahead and flies after it. The slot of the core is in its head direction.
    pub fn core_thrower(&mut self, k: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const THROWS: u8 = 1;
        const FOLLOWS: u8 = 2;
        /// Turns that they take.
        const THROWS_FOR: u8 = 48;
        const GLOWS_FOR: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 2;
        const NEAR_Y: u16 = 2;
        const SPEED: u8 = 16;
        const AUX1_DELAY_AT: u8 = 32;
        const LOOKS: u8 = 4;
        const WAITS_LEAST: u8 = 32;
        const WAITS_LONGER: u8 = 32;
        const MORE_PARTS: u8 = 4;
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_animation_clock(k, self.game.sprite(k).animation_clock().wrapping_add(1));
        let j = self.game.sprite(k).head_direction() as usize;
        if self.game.sprite(j).state() == DIES {
            self.game.set_sprite_state(k, self.game.sprite(j).state());
            self.game
                .set_sprite_main_delay(k, self.game.sprite(j).main_delay());
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(MORE_PARTS));
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.scene().frame / STAYS % LOOKS);
        if self.game.scene().frame.is_multiple_of(RARELY) {
            let r = self.is_right_of_link(k);
            self.game.set_sprite_scratch_d(k, r << 2);
        }
        let _ = self.check_damage_to_link(k);
        match self.game.sprite(k).ai_state() {
            WAITS => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, THROWS);
                    self.game.set_sprite_main_delay(k, THROWS_FOR);
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                    throws(self, k);
                } else if delay == AUX1_DELAY_AT {
                    self.game.set_sprite_aux1_delay(k, GLOWS_FOR);
                }
            }
            THROWS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, FOLLOWS);
                }
            }
            FOLLOWS => {
                if self.is_turn_of(k, OFTEN) {
                    let x = self.sprite_x(j);
                    let y = self.sprite_y(j);
                    if self.game.cast().x.wrapping_sub(x).wrapping_add(NEAR_X) < NEAR_X * 2
                        && self.game.cast().y.wrapping_sub(y).wrapping_add(NEAR_Y) < NEAR_Y * 2
                    {
                        self.game.set_sprite_state(j, GONE);
                        self.game.set_sprite_scratch_a(k, 0);
                        self.game.set_sprite_ai_state(k, WAITS);
                        self.game
                            .set_sprite_scratch_g(k, self.game.sprite(j).health());
                        let d = self.some_turns(WAITS_LEAST, WAITS_LONGER);
                        self.game.set_sprite_main_delay(k, d);
                        return;
                    }
                    let (xv, yv) = self.aim_at(k, (x, y), SPEED);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                }
                self.move_xy(k);
            }
            _ => {}
        }
    }

    /// Falls, and lies there as a cloud from then on.
    pub fn falling_bomb(&mut self, k: usize) {
        /// Turns that they take.
        const PAUSE: u8 = 19;
        if self.return_if_inactive(k) {
            return;
        }
        self.move_xy(k);
        self.move_z(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_ai_state(k, 1);
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
            self.sfx2(k, noise::BURSTS);
        }
    }

    /// The cloud of a bomb, which hurts whoever comes close.
    pub fn bomb_cloud(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.scene().frame.is_multiple_of(OFTEN) {
            self.game
                .set_sprite_main_delay(k, self.game.sprite(k).main_delay().wrapping_add(1));
        }
        let _ = self.check_damage_to_link(k);
    }

    /// Flies about, keeps away from a hero with a drawn sword, and drops bombs.
    pub fn bomb_flyer(
        &mut self,
        k: usize,
        has_bombs: bool,
        drops: &mut impl FnMut(&mut Self, usize),
    ) {
        const KINDS_OF_FLIGHT: u8 = 8;
        /// It bobs up and down between them.
        const HEIGHTS: [i8; 2] = [8, -8];
        const LONGER: u8 = 32;
        const LEAST: u8 = 0x20;
        /// Turns that they take.
        const PAUSE: u8 = 8;
        const NEXT_PAUSE: u8 = 48;
        const LONG_PAUSE: u8 = 10;
        const DROPS_FOR: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 40;
        const NEAR_Y: u8 = 40;
        const SPEED: u8 = 0x30;
        const DROPS_AT: u8 = 8;
        /// After so many times something else happens.
        const TIMES: u8 = 3;
        /// From this step of the sword on, the hero strikes no more.
        const STRIKES: u8 = 9;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        if self.game.sprite(k).aux1_delay() == DROPS_AT {
            drops(self, k);
        }
        self.check_damage_to_and_from_link(k);
        if self.game.scene().frame & 1 == 0 {
            let j = self.game.sprite(k).scratch_g() & 1;
            let z = self
                .game
                .sprite(k)
                .velocity_z()
                .wrapping_add(if j != 0 { u8::MAX } else { 1 });
            self.game.set_sprite_velocity_z(k, z);
            if z.cast_signed() == HEIGHTS[usize::from(j != 0)] {
                self.game
                    .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
            }
        }
        self.move_z(k);
        // The height counts too, as it does for everyone else.
        let (_, dx, dy) = self.direction_and_deltas(k);
        if dx.wrapping_add(NEAR_X) < NEAR_X * 2
            && dy.wrapping_add(NEAR_Y) < NEAR_Y * 2
            && self.game.hero().sword_y != Hero::NO_REACH
            && (self.game.hero().is_running != 0
                || (self.game.hero().sword_step.wrapping_sub(STRIKES) as i8) < 0)
        {
            let (x, y) = self.aim(k, SPEED);
            self.game.set_sprite_velocity_x(k, 0u8.wrapping_sub(x));
            self.game.set_sprite_velocity_y(k, 0u8.wrapping_sub(y));
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game.set_sprite_ai_state(k, 2);
        }
        let state = self.game.sprite(k).ai_state();
        // The C switch reaches `set_dir` from every state-0/state-2 path and
        // only from the non-expired state-1 path.  In particular, state 1
        // transitioning back to state 0 must not advance `sprite_subtype2`.
        let mut set_dir = matches!(state, 0 | 2);
        if state == 0 && self.game.sprite(k).main_delay() == 0 {
            const XV: [i8; 8] = [16, 12, 0, -12, -16, -12, 0, 12];
            const YV: [i8; 8] = [0, 12, 16, 12, 0, -12, -16, -12];
            const T: [u8; 4] = [0, 4, 2, 6];
            self.game.set_sprite_ai_state(k, 1);
            let b = self.game.sprite(k).scratch_b().wrapping_add(1);
            self.game.set_sprite_scratch_b(k, b);
            let i = if b == TIMES {
                self.game.set_sprite_scratch_b(k, 0);
                self.game.set_sprite_main_delay(k, NEXT_PAUSE);
                T[self.direction_to_face_link(k) as usize]
            } else {
                let r = self.random();
                self.game.set_sprite_main_delay(k, (r % LONGER) | LEAST);
                r % KINDS_OF_FLIGHT
            };
            self.game.set_sprite_velocity_x(k, XV[i as usize] as u8);
            self.game.set_sprite_velocity_y(k, YV[i as usize] as u8);
        } else if state == 1 {
            if self.game.sprite(k).main_delay() == 0 {
                set_dir = false;
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_main_delay(k, LONG_PAUSE);
                if has_bombs {
                    self.game.set_sprite_aux1_delay(k, DROPS_FOR);
                }
            } else {
                set_dir = true;
                self.move_xy(k);
            }
        } else if state == 2 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 0);
            }
            self.game
                .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(2));
            self.move_xy(k);
        }
        if set_dir {
            let d = self.direction_to_face_link(k);
            self.game.set_sprite_scratch_d(k, d);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            self.game.set_sprite_graphics(k, d << 1 | (s / STAYS % 2));
        }
    }
}
