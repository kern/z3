//! Those who walk.

use crate::natives::Mind;
use crate::natives::words::{
    ACROSS, ANY_WAY, DOWN_OR_UP, GONE, LIVES, OFTEN, REGULARLY, SELDOM, UNTOUCHABLE, WAYS, noise,
    voice,
};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;
use z3_engine::features::FEATURE_GAME_CHANGING_BUG_FIXES;
use z3_engine::hero::Hero;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks about and spits. One who `spins` spits all around.
    pub fn spitter(&mut self, k: usize, spins: bool, spits: &mut impl FnMut(&mut Self, usize)) {
        const SPINS_FOR: u8 = 160;
        const STOPS_FOR: u8 = 60;
        /// One who spins turns so often, and spits halfway.
        const TURNS_EVERY: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const ALSO_STAYS: u8 = 16;
        const SPITS_AT: u8 = 28;
        const UNTIL: u8 = 128;
        const LOOKS: u8 = 4;
        const LEAST: u8 = 48;
        const LONGER: u8 = 64;
        /// Once in so many turns.
        const EVERY: u8 = 16;
        const TAB0: [u8; 20] = [0, 2, 2, 2, 1, 1, 1, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 1, 1, 0];
        const TAB1: [u8; 10] = [2, 2, 2, 2, 2, 2, 2, 2, 1, 0];
        const NEXT: [u8; 4] = [2, 3, 1, 0];
        const XV: [i8; 4] = [24, -24, 0, 0];
        const YV: [i8; 4] = [0, 0, 24, -24];
        let d = self.game.sprite(k).scratch_d();
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.move_xy(k);
        self.check_damage_to_and_from_link(k);
        if self.game.sprite(k).ai_state() & 1 == 0 {
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            self.game
                .set_sprite_graphics(k, (s / STAYS % LOOKS) | (d & 2) << 1);
            if self.game.sprite(k).main_delay() == 0 {
                self.game
                    .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_main_delay(k, if spins { SPINS_FOR } else { STOPS_FOR });
            } else {
                self.game.set_sprite_velocity_x(k, XV[usize::from(d)] as u8);
                self.game.set_sprite_velocity_y(k, YV[usize::from(d)] as u8);
                if self.check_tile_collision(k) != 0 {
                    self.game.set_sprite_scratch_d(k, d ^ 1);
                }
            }
            return;
        }
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
        let delay = self.game.sprite(k).main_delay();
        if delay == 0 {
            let n = self.some_turns(LEAST, LONGER);
            self.game
                .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
            self.game.set_sprite_main_delay(k, n);
            self.game.set_sprite_scratch_d(k, n % WAYS);
        } else if !spins {
            if delay == SPITS_AT {
                spits(self, k);
            }
            self.game
                .set_sprite_scratch_c(k, TAB0[usize::from(delay / STAYS)]);
        } else {
            if delay < UNTIL {
                if delay.is_multiple_of(EVERY) {
                    self.game.set_sprite_scratch_d(k, NEXT[usize::from(d)]);
                }
                if delay % TURNS_EVERY == TURNS_EVERY / 2 {
                    spits(self, k);
                }
            }
            self.game
                .set_sprite_scratch_c(k, TAB1[usize::from(delay / ALSO_STAYS)]);
        }
    }

    /// Walks, stops and throws at a hero in its line.
    pub fn spearman(&mut self, k: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        /// What it does, in this order.
        const TURNS: u8 = 0;
        const WALKS: u8 = 1;
        const THROWS: u8 = 2;
        /// Turns that they take.
        const THROWS_FOR: u8 = 32;
        const THROWS_AGAIN_FOR: u8 = 0x10;
        const WALKS_PAUSE: u8 = 0x0c;
        const THREW_FOR: u8 = 32;
        /// Turns until it takes the next step.
        const STEP_FOR: u8 = 11;
        const THROWS_AT: u8 = 15;
        const THROWS_UNTIL: u8 = 16;
        /// After so many times something else happens.
        const TIMES: u8 = 4;
        const X_VELOCITY: [i8; 4] = [16, -16, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 16, -16];
        const DELAY: [u8; 4] = [0x10, 0x20, 0x30, 0x40];
        const THROW_GRAPHICS: [u8; 8] = [11, 10, 8, 9, 7, 5, 0, 2];
        const DIRECTIONS: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        const GRAPHICS: [u8; 4] = [6, 4, 0, 2];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xy(k);
        self.check_tile_collision2(k);
        match self.game.sprite(k).ai_state() {
            TURNS if self.game.sprite(k).main_delay() == 0 => {
                let delay = DELAY[usize::from(self.random()) % DELAY.len()];
                self.game.set_sprite_main_delay(k, delay);
                self.game.set_sprite_ai_state(k, WALKS);
                let direction = self.game.sprite(k).head_direction();
                self.game.set_sprite_scratch_d(k, direction);
                let j = usize::from(direction);
                self.game.set_sprite_velocity_x(k, X_VELOCITY[j] as u8);
                self.game.set_sprite_velocity_y(k, Y_VELOCITY[j] as u8);
            }
            WALKS => {
                let direction = self.game.sprite(k).scratch_d();
                self.game.set_sprite_graphics(
                    k,
                    (self.game.sprite(k).subtype2() & 1) + GRAPHICS[usize::from(direction)],
                );
                if self.game.sprite(k).wall_collision() == 0 {
                    if self.game.sprite(k).main_delay() != 0 {
                        let e = self.game.sprite(k).scratch_e().wrapping_sub(1);
                        self.game.set_sprite_scratch_e(k, e);
                        if (e as i8) < 0 {
                            self.game.set_sprite_scratch_e(k, STEP_FOR);
                            self.game.set_sprite_subtype2(
                                k,
                                self.game.sprite(k).subtype2().wrapping_add(1),
                            );
                        }
                        return;
                    }
                    if direction == self.direction_to_face_link(k) {
                        self.game.set_sprite_ai_state(k, THROWS);
                        self.game.set_sprite_main_delay(k, THROWS_FOR);
                        self.stand(k);
                        self.game.set_sprite_velocity_z(k, 0);
                        return;
                    }
                    self.game.set_sprite_main_delay(k, THROWS_AGAIN_FOR);
                } else {
                    self.game.set_sprite_main_delay(k, WALKS_PAUSE);
                }
                let selector = usize::from((direction << 1) | (self.random() & 1));
                self.game.set_sprite_head_direction(k, DIRECTIONS[selector]);
                self.game.set_sprite_ai_state(k, TURNS);
                let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                if c == TIMES {
                    self.game.set_sprite_scratch_c(k, 0);
                    let face = self.direction_to_face_link(k);
                    self.game.set_sprite_head_direction(k, face);
                } else {
                    self.game.set_sprite_scratch_c(k, c);
                }
                self.stand(k);
                self.game.set_sprite_velocity_z(k, 0);
            }
            THROWS => {
                let mut j = self.game.sprite(k).scratch_d();
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, TURNS);
                }
                if delay < THROWS_UNTIL {
                    if delay == THROWS_AT {
                        throws(self, k);
                        self.game.set_sprite_aux1_delay(k, THREW_FOR);
                    }
                    j = j.wrapping_add(WAYS);
                }
                self.game
                    .set_sprite_graphics(k, THROW_GRAPHICS[usize::from(j)]);
            }
            _ => {}
        }
    }

    /// Drops out of nowhere and hops after the hero.
    pub fn blob(&mut self, k: usize) {
        let aux = self.game.sprite(k).aux1_delay();
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).main_delay() == 0 {
            self.wander(k);
        }
        if aux == 0 {
            self.move_xy(k);
        }
        self.check_tile_collision2(k);
        self.bounce_off_wall(k);
        self.check_damage_to_and_from_link(k);
    }

    /// Shambles, faster towards a hero in its line.
    pub fn mummy(&mut self, k: usize) {
        /// What it does, in this order.
        const TURNS: u8 = 0;
        const WALKS: u8 = 1;
        /// Turns until it takes the next step.
        const STEP_FOR: u8 = 14;
        const WALKS_LEAST: u8 = 48;
        const WALKS_LONGER: u8 = 32;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            TURNS => {
                const T: [u8; 4] = [2, 6, 4, 0];
                const G: [u8; 8] = [4, 8, 11, 10, 0, 6, 3, 7];
                let d = self.game.sprite(k).scratch_d();
                self.game.set_sprite_graphics(k, G[d as usize]);
                if self.game.scene().frame.is_multiple_of(REGULARLY) {
                    let target = T[self.game.sprite(k).scratch_a() as usize];
                    if d != target {
                        self.game.set_sprite_scratch_d(
                            k,
                            d.wrapping_add(if (d.wrapping_sub(target) as i8) < 0 {
                                1
                            } else {
                                u8::MAX
                            }),
                        );
                    } else {
                        let t = self.some_turns(WALKS_LEAST, WALKS_LONGER);
                        self.game.set_sprite_main_delay(k, t);
                        self.game.set_sprite_ai_state(k, WALKS);
                    }
                }
            }
            WALKS => {
                const V: [i8; 10] = [-16, 0, 0, 0, 16, 0, 0, 0, -16, 0];
                const G: [u8; 8] = [9, 2, 0, 4, 11, 3, 1, 5];
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, V[d + 2]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, V[d]);
                self.move_xy(k);
                self.check_tile_collision(k);
                let must_retarget = self.game.sprite(k).main_delay() == 0
                    || self.game.sprite(k).wall_collision() != 0;
                let face = must_retarget.then(|| self.direction_to_face_link(k));
                if face.is_some_and(|face| face != self.game.sprite(k).scratch_a()) {
                    let face = face.unwrap();
                    self.game.set_sprite_scratch_a(k, face);
                    self.game.set_sprite_ai_state(k, TURNS);
                } else {
                    let b = self.game.sprite(k).scratch_b().wrapping_sub(1);
                    self.game.set_sprite_scratch_b(k, b);
                    if (b as i8) < 0 {
                        self.game.set_sprite_scratch_b(k, STEP_FOR);
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
                    }
                    let i = ((self.game.sprite(k).subtype2() & 1) << 2
                        | self.game.sprite(k).scratch_a()) as usize;
                    self.game.set_sprite_graphics(k, G[i]);
                }
            }
            _ => {}
        }
    }

    /// Looks around, then rushes until it hits a wall.
    pub fn snapper(&mut self, k: usize) {
        /// It opens its mouth while any of these is set.
        const BLINKS: u8 = 0x18;
        /// Where the faster speeds begin.
        const FAST: u8 = 4;
        const HEAVY: u8 = 4;
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        const RUSHES: u8 = 1;
        /// Turns that they take.
        const LOOKS_PAUSE: u8 = 96;
        const LOOKS_FOR: u8 = 63;
        const RISES: u8 = 20;
        /// Turns until it takes the next step.
        const STEP_FOR: u8 = 3;
        const DELAY: [u8; 4] = [0x20, 0x30, 0x40, 0x50];
        const X_VELOCITY: [i8; 8] = [8, -8, 8, -8, 16, -16, 16, -16];
        const Y_VELOCITY: [i8; 8] = [8, 8, -8, -8, 16, 16, -16, -16];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game.set_sprite_scratch_b(k, 0);
        match self.game.sprite(k).ai_state() {
            LOOKS => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, RUSHES);
                    let delay_index = usize::from(self.random() >> 2) % DELAY.len();
                    self.game.set_sprite_main_delay(k, DELAY[delay_index]);
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if (a as i8) < 0 {
                        self.game.set_sprite_scratch_a(k, STEP_FOR);
                        self.game.set_sprite_main_delay(k, LOOKS_PAUSE);
                        self.game.set_sprite_scratch_c(
                            k,
                            self.game.sprite(k).scratch_c().wrapping_add(1),
                        );
                        let direction = u8::from(self.is_below_link(k) != 0) * 2
                            + u8::from(self.is_right_of_link(k) != 0);
                        self.game.set_sprite_scratch_d(k, direction);
                    } else {
                        let direction = self.random() % WAYS;
                        self.game.set_sprite_scratch_d(k, direction);
                    }
                } else if delay & BLINKS != 0 {
                    self.game
                        .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                }
            }
            RUSHES => {
                self.game
                    .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ (WAYS - 1));
                }
                let velocity_index = usize::from(
                    self.game.sprite(k).scratch_d()
                        + if self.game.sprite(k).scratch_c() != 0 {
                            FAST
                        } else {
                            0
                        },
                );
                self.game
                    .set_sprite_velocity_x(k, X_VELOCITY[velocity_index] as u8);
                self.game
                    .set_sprite_velocity_y(k, Y_VELOCITY[velocity_index] as u8);
                self.move_z(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(HEAVY));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_ai_state(k, LOOKS);
                        self.game.set_sprite_scratch_c(k, 0);
                        self.game.set_sprite_main_delay(k, LOOKS_FOR);
                    } else {
                        self.game.set_sprite_velocity_z(k, RISES);
                    }
                }
            }
            _ => {}
        }
    }

    /// Walks up to the hero and throws bombs from a distance.
    pub fn bomber(&mut self, k: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        const WALKS: u8 = 1;
        const THROWS: u8 = 2;
        /// Turns that they take.
        const THROWS_FOR: u8 = 48;
        const THROWS_AGAIN_FOR: u8 = 64;
        const LOOKS_FOR: u8 = 16;
        /// Turns until it takes the next step.
        const STEP_FOR: u8 = 11;
        const THROWS_AT: u8 = 32;
        const THROWS_UNTIL: u8 = 32;
        /// It happens once in so many chances.
        const CHANCES: u8 = 4;
        /// After so many times something else happens.
        const TIMES: u8 = 4;
        const RANDOM_DIRECTIONS: [u8; 8] = [2, 3, 3, 2, 0, 1, 1, 0];
        const WALK_GRAPHICS: [u8; 4] = [6, 4, 0, 2];
        const THROW_GRAPHICS: [u8; 8] = [11, 10, 8, 9, 7, 5, 1, 3];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.bomber_looks(k);
            self.game.set_sprite_ai_state(k, THROWS);
            self.game.set_sprite_main_delay(k, THROWS_FOR);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            LOOKS if self.game.sprite(k).main_delay() == 0 => {
                if self.random().is_multiple_of(CHANCES) {
                    self.game.set_sprite_ai_state(k, THROWS);
                    self.game.set_sprite_main_delay(k, THROWS_AGAIN_FOR);
                } else {
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    if c == TIMES {
                        self.game.set_sprite_scratch_c(k, 0);
                        self.bomber_looks(k);
                    } else {
                        self.game.set_sprite_scratch_c(k, c);
                        let index =
                            usize::from(self.game.sprite(k).scratch_d() * 2 + (self.random() & 1));
                        self.bomber_goes(k, RANDOM_DIRECTIONS[index]);
                    }
                }
            }
            WALKS => {
                if self.game.sprite(k).main_delay() != 0 {
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if (a as i8) < 0 {
                        self.game.set_sprite_scratch_a(k, STEP_FOR);
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
                    }
                    self.move_xy(k);
                    if !(self.check_tile_collision(k) != 0) {
                        let direction = usize::from(self.game.sprite(k).scratch_d());
                        self.game.set_sprite_graphics(
                            k,
                            WALK_GRAPHICS[direction] + (self.game.sprite(k).subtype2() & 1),
                        );
                        return;
                    }
                }
                self.game.set_sprite_main_delay(k, LOOKS_FOR);
                self.game.set_sprite_ai_state(k, LOOKS);
            }
            THROWS => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, LOOKS);
                    self.game.set_sprite_main_delay(k, 2);
                    return;
                }
                let direction = usize::from(self.game.sprite(k).scratch_d());
                if delay == THROWS_AT {
                    throws(self, k);
                } else {
                    let index = direction
                        + if delay < THROWS_UNTIL {
                            usize::from(WAYS)
                        } else {
                            0
                        };
                    self.game.set_sprite_graphics(k, THROW_GRAPHICS[index]);
                }
            }
            _ => {}
        }
    }

    /// Stands still for a while.
    pub fn stand(&mut self, k: usize) {
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
    }

    /// Walks a while, then stands.
    pub fn wander(&mut self, k: usize) {
        const XV: [i8; 8] = [3, 2, -2, -3, -2, 2, 0, 0];
        const YV: [i8; 8] = [0, 2, 2, 0, -2, -2, 0, 0];
        const DELAY: [u8; 8] = [48, 48, 48, 48, 48, 48, 64, 64];
        let i = usize::from(self.random()) % DELAY.len();
        self.game.set_sprite_velocity_x(k, XV[i] as u8);
        self.game.set_sprite_velocity_y(k, YV[i] as u8);
        self.game.set_sprite_main_delay(k, DELAY[i]);
    }

    /// Turns a [`Self::bomber`] towards the hero.
    pub fn bomber_looks(&mut self, k: usize) {
        let direction = self.direction_to_face_link(k);
        self.bomber_goes(k, direction);
        self.game
            .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() << 1);
        self.game
            .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() << 1);
    }

    /// Sets a [`Self::bomber`] in motion.
    pub fn bomber_goes(&mut self, k: usize, direction: u8) {
        const LEAST: u8 = 96;
        const LONGER: u8 = 64;
        const X_VELOCITY: [i8; 4] = [8, -8, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 8, -8];
        self.game.set_sprite_scratch_d(k, direction);
        let delay = self.some_turns(LEAST, LONGER);
        self.game.set_sprite_main_delay(k, delay);
        self.game
            .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
        let index = usize::from(direction);
        self.game.set_sprite_velocity_x(k, X_VELOCITY[index] as u8);
        self.game.set_sprite_velocity_y(k, Y_VELOCITY[index] as u8);
    }

    /// Jumps back from a hero who comes with the sword or runs, unless they look
    /// the other way.
    pub fn skeleton_dodges(&mut self, k: usize) {
        /// From this step of the sword on, the hero spins around.
        const SPINS: u8 = 0x90;
        /// From this one on, they strike no more.
        const STRIKES: u8 = 9;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 40;
        const FROM_Y: u16 = 48;
        const WITHIN_Y: u16 = 80;
        const SPEED: u8 = 32;
        const RISES: i8 = 32;
        const CHECK_DIR: [u8; 4] = [3, 2, 1, 0];
        let near = self.game.sprite(k).state() == LIVES
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.sprite_x(k))
                .wrapping_add(NEAR_X)
                < NEAR_X * 2
            && self
                .game
                .hero()
                .y
                .wrapping_sub(self.sprite_y(k))
                .wrapping_add(FROM_Y)
                < WITHIN_Y
            && self.game.hero().sword_y != Hero::NO_REACH
            && (self.game.sprite(k).z() | self.game.sprite(k).pause()) == 0
            && self.game.sprite(k).floor() == self.game.hero().layer;
        if near {
            let dir = self.direction_to_face_link(k);
            let b = self.game.hero().sword_step;
            let jump = if self.game.hero().is_running == 0 {
                if b >= SPINS {
                    true
                } else if (b.wrapping_sub(STRIKES) as i8) >= 0 {
                    false
                } else {
                    dir != CHECK_DIR[(self.game.hero().facing >> 1) as usize]
                }
            } else {
                dir != CHECK_DIR[(self.game.hero().facing >> 1) as usize]
            };
            if jump {
                self.game.set_sprite_scratch_d(k, dir);
                let (xv, yv) = self.aim(k, SPEED);
                self.game
                    .set_sprite_field(k, SpriteField::VelocityX, xv.wrapping_neg());
                self.game
                    .set_sprite_field(k, SpriteField::VelocityY, yv.wrapping_neg());
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES);
                self.sfx3(k, voice::LEAPS);
                self.game
                    .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
            }
        }
    }

    /// Flies back from a leap.
    pub fn skeleton_in_air(&mut self, k: usize) {
        /// Turns that they take.
        const THROWS_BONE_FOR: u8 = 16;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let t = self.check_tile_collision(k);
        if t & ACROSS != 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
        }
        if t & DOWN_OR_UP != 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
        }
        self.move_xyz(k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2),
        );
        if (self.game.sprite(k).z().wrapping_sub(1) as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            self.sfx2(k, noise::STAMPS);
            if self.game.sprite(k).subtype() != 0 {
                self.game.set_sprite_aux3_delay(k, THROWS_BONE_FOR);
                self.game.set_sprite_subtype2(k, 0);
            }
        }
    }

    /// Walks to and fro. If one `stands`, they do it before the hero, and act.
    pub fn patrol(&mut self, k: usize, stands: bool, acts: &mut impl FnMut(&mut Self, usize)) {
        /// Turns until it takes the next step.
        const STEP_FOR: u8 = 11;
        /// What it does, in this order.
        const TURNS: u8 = 0;
        const WALKS: u8 = 1;
        const STANDS: u8 = 2;
        /// Turns that they take.
        const WALKS_PAUSE: u8 = 16;
        const STANDS_FOR: u8 = 48;
        const PAUSE: u8 = 32;
        const NEXT_PAUSE: u8 = 24;
        /// After so many times something else happens.
        const TIMES: u8 = 4;
        const ACTS_AT: u8 = 24;
        const DELAY: [u8; 4] = [16, 32, 64, 32];
        const XV: [i8; 4] = [16, -16, 0, 0];
        const YV: [i8; 4] = [0, 0, 16, -16];
        const DIR2: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xy(k);
        self.check_tile_collision(k);
        match self.game.sprite(k).ai_state() {
            TURNS if self.game.sprite(k).main_delay() == 0 => {
                let r = self.random();
                self.game
                    .set_sprite_main_delay(k, DELAY[usize::from(r) % DELAY.len()]);
                self.game.set_sprite_ai_state(k, WALKS);
                let j = self.game.sprite(k).head_direction() as usize;
                self.game.set_sprite_scratch_d(k, j as u8);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, XV[j]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, YV[j]);
            }
            WALKS => {
                if self.game.sprite(k).wall_collision() != 0 {
                    self.game.set_sprite_main_delay(k, WALKS_PAUSE);
                } else if self.game.sprite(k).main_delay() != 0 {
                    let g = self.game.sprite(k).scratch_g().wrapping_sub(1);
                    self.game.set_sprite_scratch_g(k, g);
                    if (g as i8) < 0 {
                        self.game.set_sprite_scratch_g(k, STEP_FOR);
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
                    }
                    return;
                } else if stands
                    && self.game.sprite(k).scratch_d() == self.direction_to_face_link(k)
                    && self.game.sprite(k).floor() == self.game.hero().layer
                {
                    self.game.set_sprite_ai_state(k, STANDS);
                    self.game.set_sprite_main_delay(k, STANDS_FOR);
                    self.game.set_sprite_aux1_delay(k, STANDS_FOR);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                    return;
                } else {
                    self.game.set_sprite_main_delay(k, PAUSE);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                let r = self.random();
                self.game
                    .set_sprite_head_direction(k, DIR2[d * 2 + (r & 1) as usize]);
                self.game.set_sprite_ai_state(k, TURNS);
                let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                self.game.set_sprite_scratch_c(k, c);
                if c == TIMES {
                    self.game.set_sprite_scratch_c(k, 0);
                    let h = self.direction_to_face_link(k);
                    self.game.set_sprite_head_direction(k, h);
                    self.game.set_sprite_main_delay(k, NEXT_PAUSE);
                }
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
            STANDS => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, TURNS);
                } else if d == ACTS_AT {
                    acts(self, k);
                }
            }
            _ => {}
        }
    }

    /// Drops in, throws its head, and falls apart when hit.
    pub fn head_thrower(
        &mut self,
        k: usize,
        moves_head: &mut impl FnMut(&mut Self, usize),
        throws_head: &mut impl FnMut(&mut Self, usize),
    ) {
        /// Only from this sword on is it hurt.
        const GOLD: u8 = 3;
        /// What it does, in this order.
        const DROPS_IN: u8 = 0;
        const WAITS: u8 = 1;
        const THROWS: u8 = 2;
        const RESTS: u8 = 3;
        const LEAVES: u8 = 4;
        const IS_SCATTERED: u8 = 5;
        /// Turns that they take.
        const WAITS_FOR: u8 = 64;
        const THROWS_FOR: u8 = 127;
        const RESTS_FOR: u8 = 64;
        /// Turns that each picture stays.
        const STAYS: u8 = 16;
        /// How fast it falls or rises at most.
        const FASTEST: i8 = -64;
        /// How fast it falls or rises at most.
        const LEAVES_FASTEST: i8 = 64;
        const HEAVY: i8 = 3;
        const THROWS_HEAD_AT: u8 = 48;
        const GFX: [u8; 32] = [
            8, 5, 1, 1, 8, 5, 1, 1, 8, 5, 1, 1, 7, 4, 2, 2, 7, 4, 2, 2, 7, 4, 2, 2, 7, 4, 2, 2, 7,
            4, 2, 2,
        ];
        const HX: [i8; 32] = [
            -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, -128, 0, 0, 0, 0, 0,
            0, 0, 0, -1, 0, 1, 0, -1, 0, 1, 0, 0, 0, 0, 0,
        ];
        const HY: [u8; 32] = [
            13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 13, 12, 11, 10, 10, 10,
            10, 10, 10, 10, 10, 10, 10, 10, 10, 10,
        ];
        const NGFX: [u8; 16] = [1, 1, 1, 9, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 9];
        const NHY: [u8; 16] = [10, 10, 10, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 7];
        let ai = self.game.sprite(k).ai_state() as usize;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.pack().sword >= GOLD {
            if self.return_if_recoiling(k) {
                return;
            }
        } else if ai != usize::from(IS_SCATTERED) && self.game.sprite(k).hit_timer() != 0 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, IS_SCATTERED);
            self.game.set_sprite_main_delay(k, u8::MAX);
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match self.game.sprite(k).ai_state() {
            DROPS_IN => {
                self.game.set_sprite_head_direction(k, 2);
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
                if old as i8 >= 0 && self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                    self.game.set_sprite_ai_state(k, WAITS);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, WAITS_FOR);
                    moves_head(self, k);
                }
            }
            WAITS => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                let d = self.direction_to_face_link(k);
                self.game.set_sprite_head_direction(k, d);
                self.game.set_sprite_scratch_d(k, d);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, THROWS);
                    self.game.set_sprite_main_delay(k, THROWS_FOR);
                }
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
            }
            THROWS => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, RESTS);
                    self.game.set_sprite_main_delay(k, RESTS_FOR);
                    return;
                }
                if j == THROWS_HEAD_AT {
                    throws_head(self, k);
                }
                self.game.set_sprite_graphics(
                    k,
                    GFX[(((j / STAYS) & !(WAYS - 1)) | self.game.sprite(k).scratch_d()) as usize],
                );
                let q = (j >> 2) as usize;
                self.game
                    .set_sprite_signed_field(k, SpriteField::ScratchB, HX[q]);
                self.game.set_sprite_scratch_c(k, HY[q]);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
            }
            RESTS => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, LEAVES);
                }
                moves_head(self, k);
            }
            LEAVES => {
                self.game.set_sprite_graphics(k, 0);
                self.game.set_sprite_head_direction(k, 2);
                let old = self.game.sprite(k).z();
                self.move_z(k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv < LEAVES_FASTEST {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_add(2),
                    );
                }
                if (old as i8) < 0 && self.game.sprite(k).signed_field(SpriteField::Z) >= 0 {
                    self.game.set_sprite_state(k, GONE);
                }
            }
            IS_SCATTERED => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_from_link(k);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, LEAVES);
                }
                self.game.set_sprite_graphics(k, NGFX[(j / STAYS) as usize]);
                self.game.set_sprite_scratch_c(k, NHY[(j / STAYS) as usize]);
            }
            _ => {}
        }
    }

    /// Walks when the hero does, and the other way. One who `spits` is faster, and
    /// does that once it looks at the hero.
    pub fn mimic(&mut self, k: usize, spits: bool, fires: &mut impl FnMut(&mut Self, usize)) {
        /// Turns that they take.
        const SPITS_FOR: u8 = 16;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 8;
        const NEAR_Y: u8 = 8;
        const FIRES_AT: u8 = 8;
        /// Once in so many turns.
        const EVERY: u8 = 32;
        const BELOW: u8 = 8;
        /// Which foot is in front, by the turns that it walks.
        const FOOT: u8 = 12;
        const XV: [i8; 32] = [
            0, 16, -16, 0, 0, 13, -13, 0, 0, 13, -13, 0, 0, 0, 0, 0, 0, -24, 24, 0, 0, -16, 16, 0,
            0, -16, 16, 0, 0, 0, 0, 0,
        ];
        const YV: [i8; 32] = [
            0, 0, 0, 0, -16, -5, -5, 0, 16, 13, 13, 0, 0, 0, 0, 0, 0, 0, 0, 0, -24, -16, -16, 0,
            24, 16, 16, 0, 0, 0, 0, 0,
        ];
        const DIR: [u8; 32] = [
            0, 0, 1, 0, 3, 3, 3, 0, 2, 2, 2, 0, 0, 0, 0, 0, 0, 1, 0, 0, 3, 3, 3, 0, 2, 2, 2, 0, 0,
            0, 0, 0,
        ];
        const GFX: [u8; 16] = [8, 6, 0, 3, 9, 7, 1, 4, 8, 6, 0, 3, 9, 7, 2, 5];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        if self.game.sprite(k).aux1_delay() == FIRES_AT {
            fires(self, k);
        }
        if self.game.hero().pushes != 0 || self.game.buttons().held & ANY_WAY == 0 {
            self.game.set_sprite_scratch_a(k, 0);
            self.check_damage_to_and_from_link(k);
            self.check_tile_collision(k);
            return;
        }
        let j = usize::from(self.game.buttons().held & ANY_WAY)
            + if spits { usize::from(ANY_WAY) + 1 } else { 0 };
        self.game.set_sprite_scratch_d(k, DIR[j]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, XV[j]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, YV[j]);
        if self.game.sprite(k).wall_collision() == 0 {
            self.move_xy(k);
        }
        self.check_damage_to_and_from_link(k);
        self.check_tile_collision(k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_graphics(
            k,
            GFX[((s & FOOT) | self.game.sprite(k).scratch_d()) as usize],
        );
        if spits {
            let dir = self.direction_to_face_link(k);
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
            if (dx.wrapping_add(NEAR_X) < NEAR_X * 2 || dy.wrapping_add(NEAR_Y) < NEAR_Y * 2)
                && self.game.sprite(k).scratch_d() == dir
            {
                if self.game.sprite(k).scratch_a().is_multiple_of(EVERY) {
                    self.game.set_sprite_aux1_delay(k, SPITS_FOR);
                }
                self.game
                    .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                return;
            }
        }
        self.game.set_sprite_scratch_a(k, 0);
    }

    /// Looks out of the water, spits and dives.
    pub fn swimmer(&mut self, slot: usize, spits: &mut impl FnMut(&mut Self, usize)) {
        /// The engine's numbers of deep water and of shallows.
        const DEEP: u8 = 8;
        const SHALLOW: u8 = 9;
        /// What it does, in this order.
        const IS_BELOW: u8 = 0;
        const COMES_UP: u8 = 1;
        const SPITS: u8 = 2;
        const DIVES: u8 = 3;
        /// Turns that they take.
        const COMES_UP_FOR: u8 = 127;
        const SPITS_FOR: u8 = 127;
        const DIVES_FOR: u8 = 23;
        const IS_BELOW_FOR: u8 = 128;
        const BUBBLES_FOR: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const SPITS_STAYS: u8 = 16;
        const DIVES_STAYS: u8 = 4;
        const SPITS_AT: u8 = 48;
        const SURFACE_XY: [i8; 8] = [-32, -24, -16, -8, 8, 16, 24, 32];
        const SURFACING_GRAPHICS: [u8; 16] = [4, 3, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 0, 0];
        const ATTACK_GRAPHICS: [u8; 8] = [5, 5, 6, 10, 6, 5, 5, 5];
        const SUBMERGE_GRAPHICS: [u8; 12] = [12, 11, 9, 8, 7, 0, 0, 0, 0, 0, 0, 0];
        if self.return_if_inactive(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            IS_BELOW => {
                let delay = self.game.sprite(slot).main_delay();
                self.game.set_sprite_ignore_projectile(slot, delay);
                if delay == 0 {
                    let original_x = u16::from_le_bytes([
                        self.game.sprite(slot).scratch_a(),
                        self.game.sprite(slot).scratch_b(),
                    ]);
                    let original_y = u16::from_le_bytes([
                        self.game.sprite(slot).scratch_c(),
                        self.game.sprite(slot).head_direction(),
                    ]);
                    let x_offset = SURFACE_XY[usize::from(self.random()) % SURFACE_XY.len()];
                    let y_offset = SURFACE_XY[usize::from(self.random()) % SURFACE_XY.len()];
                    self.set_sprite_x(slot, original_x.wrapping_add(x_offset as i16 as u16));
                    self.set_sprite_y(slot, original_y.wrapping_add(y_offset as i16 as u16));
                    self.game.cast_mut().x = self.sprite_x(slot);
                    self.game.cast_mut().y = self.sprite_y(slot);
                    let _ = self.check_tile_collision(slot);
                    let tile_type = self.game.cast().tile_kind;
                    let spawn = tile_type == DEEP
                        || (self.game.settings().features & FEATURE_GAME_CHANGING_BUG_FIXES != 0
                            && tile_type == SHALLOW
                            && self.game.sprite(slot).aux2_delay() == 1);
                    if spawn {
                        self.game.set_sprite_main_delay(slot, COMES_UP_FOR);
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                        self.game
                            .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | UNTOUCHABLE);
                    } else if self.game.settings().features & FEATURE_GAME_CHANGING_BUG_FIXES != 0 {
                        self.set_sprite_x(slot, original_x);
                        self.set_sprite_y(slot, original_y);
                        self.game.set_sprite_ignore_projectile(slot, 1);
                        if self.game.sprite(slot).aux2_delay() == 0 {
                            self.game.set_sprite_aux2_delay(slot, BUBBLES_FOR);
                        }
                    }
                }
            }
            COMES_UP => {
                let delay = self.game.sprite(slot).main_delay();
                self.game.set_sprite_ignore_projectile(slot, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, SPITS_FOR);
                    self.game
                        .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !UNTOUCHABLE);
                } else {
                    self.game
                        .set_sprite_graphics(slot, SURFACING_GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            SPITS => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, DIVES_FOR);
                } else {
                    if delay == SPITS_AT {
                        spits(self, slot);
                    }
                    self.game.set_sprite_graphics(
                        slot,
                        ATTACK_GRAPHICS[usize::from(delay / SPITS_STAYS)],
                    );
                }
            }
            DIVES => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, IS_BELOW_FOR);
                    self.game.set_sprite_graphics(slot, 0);
                    self.game.set_sprite_ai_state(slot, IS_BELOW);
                } else {
                    self.game.set_sprite_graphics(
                        slot,
                        SUBMERGE_GRAPHICS[usize::from(delay / DIVES_STAYS)],
                    );
                }
            }
            _ => {}
        }
    }

    /// Runs into the hero, and picks up what they drop.
    pub fn thief(
        &mut self,
        k: usize,
        bumps_hero: &mut impl FnMut(&mut Self, usize),
        spills: &mut impl FnMut(&mut Self, usize),
        looks_for_booty: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        /// Where the pictures of one who runs begin, and which foot is in front.
        const RUNNING: u8 = 4;
        const LAST: usize = 15;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const SEES: u8 = 1;
        const CHASES: u8 = 2;
        const ROBS: u8 = 3;
        /// Turns that they take.
        const SEES_FOR: u8 = 16;
        const CHASES_FOR: u8 = 32;
        const WAITS_FOR: u8 = 128;
        const ROBS_FOR: u8 = 32;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 0x50;
        const NEAR_Y: u16 = 0x50;
        /// How far away it sees the hero, across and down.
        const NEAR: (u16, u16) = (0x50, 0x50);
        const SPEED: u8 = 18;
        const GFX: [u8; 12] = [11, 8, 2, 5, 9, 6, 0, 3, 10, 7, 1, 4];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        let _ = self.check_damage_from_link(k) != 0;
        if self.game.sprite(k).ai_state() != ROBS {
            let j = self.direction_to_face_link(k);
            self.game.set_sprite_head_direction(k, j);
            if (j ^ self.game.sprite(k).scratch_d()) == 1 {
                self.game.set_sprite_scratch_d(k, j);
            }
        }
        let mut common = false;
        match self.game.sprite(k).ai_state() {
            WAITS => {
                bumps_hero(self, k);
                if self.game.sprite(k).main_delay() == 0 && self.is_hero_within(NEAR) {
                    self.game.set_sprite_ai_state(k, SEES);
                    self.game.set_sprite_main_delay(k, SEES_FOR);
                }
                self.game
                    .set_sprite_graphics(k, GFX[self.game.sprite(k).scratch_d() as usize]);
            }
            SEES => {
                bumps_hero(self, k);
                let d = self.direction_to_face_link(k);
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_head_direction(k, d);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, CHASES);
                    self.game.set_sprite_main_delay(k, CHASES_FOR);
                }
                common = true;
            }
            CHASES => {
                self.apply_speed_towards_link(k, SPEED);
                if self.game.sprite(k).wall_collision() == 0 {
                    self.move_xy(k);
                }
                let _ = self.check_tile_collision(k) != 0;
                if self.game.sprite(k).main_delay() == 0
                    && (self
                        .game
                        .hero()
                        .x
                        .wrapping_sub(self.game.cast().x)
                        .wrapping_add(NEAR_X)
                        >= NEAR_X * 2
                        || self
                            .game
                            .hero()
                            .y
                            .wrapping_sub(self.game.cast().y)
                            .wrapping_add(NEAR_Y)
                            >= NEAR_Y * 2)
                {
                    self.game.set_sprite_ai_state(k, WAITS);
                    self.game.set_sprite_main_delay(k, WAITS_FOR);
                }
                if self.check_damage_to_link(k) {
                    self.game.set_sprite_ai_state(k, ROBS);
                    self.game.set_sprite_main_delay(k, ROBS_FOR);
                    spills(self, k);
                    self.sfx2(k, noise::KNOCKS);
                }
                common = true;
            }
            ROBS => {
                bumps_hero(self, k);
                let target = looks_for_booty(self, k);
                if self.game.sprite(k).main_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    let d = self.game.sprite(k).scratch_d();
                    self.game
                        .set_sprite_graphics(k, GFX[usize::from(RUNNING + d + (s & RUNNING))]);
                    if self.game.sprite(k).wall_collision() == 0 {
                        self.move_xy(k);
                    }
                    let _ = self.check_tile_collision(k) != 0;
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).head_direction());
                }
                if self.is_turn_of(k, OFTEN) {
                    // With nothing left to steal, the original takes the kind
                    // and timers of the last character for a position.
                    let (x, y) = target.map_or_else(
                        || {
                            let last = self.game.sprite(LAST);
                            (
                                u16::from_le_bytes([last.aux1_delay(), last.kind()]),
                                u16::from_le_bytes([last.main_delay(), last.aux2_delay()]),
                            )
                        },
                        |j| (self.sprite_x(j), self.sprite_y(j)),
                    );
                    let d = self.direction_to_face_location(k, x, y);
                    self.game.set_sprite_head_direction(k, d);
                }
            }
            _ => {}
        }
        if common {
            if self.game.scene().frame.is_multiple_of(SELDOM) {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).head_direction());
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            let d = self.game.sprite(k).scratch_d();
            self.game
                .set_sprite_graphics(k, GFX[usize::from(RUNNING + d + (s & RUNNING))]);
        }
    }

    /// Kicks someone else around.
    pub fn bully(
        &mut self,
        k: usize,
        talks: &mut impl FnMut(&mut Self, usize),
        is_heard: &mut impl FnMut(&mut Self, usize),
    ) {
        /// Turns that each of its feet stays.
        const STEP: u8 = 8;
        const SPEED: u8 = 14;
        const HIGHEST: u8 = 32;
        /// What it does, in this order.
        const CHASES: u8 = 0;
        const KICKS: u8 = 1;
        const RESTS: u8 = 2;
        /// Turns that they take.
        const RESTS_FOR: u8 = 96;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 8;
        const NEAR_Y: u8 = 8;
        if self.return_if_inactive(k) {
            return;
        }
        talks(self, k);
        self.move_xyz(k);
        let t = self.check_tile_collision(k);
        if t != 0 {
            if t & ACROSS == 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
            } else {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_neg(),
                );
            }
        }
        match self.game.sprite(k).ai_state() {
            CHASES => {
                self.game
                    .set_sprite_graphics(k, ((k as u8) ^ self.game.scene().frame) / STEP % 2);
                let j = self.game.sprite(k).head_direction() as usize;
                if self.is_turn_of(k, SELDOM) {
                    let (x, y) = self.aim_at_signed(k, self.sprite_x(j), self.sprite_y(j), SPEED);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, y);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, x);
                    if x != 0 {
                        self.game.set_sprite_scratch_d(k, u8::from(x < 0));
                    }
                }
                if self.game.sprite(j).z() == 0
                    && self
                        .game
                        .sprite(k)
                        .x_low()
                        .wrapping_sub(self.game.sprite(j).x_low())
                        .wrapping_add(NEAR_X)
                        < NEAR_X * 2
                    && self
                        .game
                        .sprite(k)
                        .y_low()
                        .wrapping_sub(self.game.sprite(j).y_low())
                        .wrapping_add(NEAR_Y)
                        < NEAR_Y * 2
                {
                    self.game.set_sprite_ai_state(k, KICKS);
                    is_heard(self, k);
                }
            }
            KICKS => {
                self.game.set_sprite_ai_state(k, RESTS);
                let j = self.game.sprite(k).head_direction() as usize;
                self.game.set_sprite_signed_field(
                    j,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_mul(2),
                );
                self.game.set_sprite_signed_field(
                    j,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_mul(2),
                );
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                let z = self.random() % HIGHEST;
                self.game.set_sprite_velocity_z(j, z);
                self.game.set_sprite_main_delay(k, RESTS_FOR);
                self.game.set_sprite_graphics(k, 1);
                self.game.set_sprite_scratch_e(j, 1);
            }
            RESTS if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_ai_state(k, CHASES);
            }
            _ => {}
        }
    }
}
