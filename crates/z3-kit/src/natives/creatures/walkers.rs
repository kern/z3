//! Those who walk.

use crate::natives::Mind;
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;
use z3_engine::hero::Hero;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks about and spits. One who `spins` spits all around.
    pub fn spitter(&mut self, k: usize, spins: bool, spits: &mut impl FnMut(&mut Self, usize)) {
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
                .set_sprite_graphics(k, (s >> 3 & 3) | (d & 2) << 1);
            if self.game.sprite(k).main_delay() == 0 {
                self.game
                    .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_main_delay(k, if spins { 160 } else { 60 });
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
            let n = (self.random() & 0x3f) + 48;
            self.game
                .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
            self.game.set_sprite_main_delay(k, n);
            self.game.set_sprite_scratch_d(k, n & 3);
        } else if !spins {
            if delay == 28 {
                spits(self, k);
            }
            self.game
                .set_sprite_scratch_c(k, TAB0[usize::from(delay >> 3)]);
        } else {
            if delay < 128 {
                if delay & 15 == 0 {
                    self.game.set_sprite_scratch_d(k, NEXT[usize::from(d)]);
                }
                if delay & 15 == 8 {
                    spits(self, k);
                }
            }
            self.game
                .set_sprite_scratch_c(k, TAB1[usize::from(delay >> 4)]);
        }
    }

    /// Walks, stops and throws at a hero in its line.
    pub fn spearman(&mut self, k: usize, throws: &mut impl FnMut(&mut Self, usize)) {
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
            0 if self.game.sprite(k).main_delay() == 0 => {
                let delay = DELAY[usize::from(self.random() & 3)];
                self.game.set_sprite_main_delay(k, delay);
                self.game.set_sprite_ai_state(k, 1);
                let direction = self.game.sprite(k).head_direction();
                self.game.set_sprite_scratch_d(k, direction);
                let j = usize::from(direction);
                self.game.set_sprite_velocity_x(k, X_VELOCITY[j] as u8);
                self.game.set_sprite_velocity_y(k, Y_VELOCITY[j] as u8);
            }
            1 => {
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
                            self.game.set_sprite_scratch_e(k, 11);
                            self.game.set_sprite_subtype2(
                                k,
                                self.game.sprite(k).subtype2().wrapping_add(1),
                            );
                        }
                        return;
                    }
                    if direction == self.direction_to_face_link(k) {
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_main_delay(k, 32);
                        self.stand(k);
                        self.game.set_sprite_velocity_z(k, 0);
                        return;
                    }
                    self.game.set_sprite_main_delay(k, 0x10);
                } else {
                    self.game.set_sprite_main_delay(k, 0x0c);
                }
                let selector = usize::from((direction << 1) | (self.random() & 1));
                self.game.set_sprite_head_direction(k, DIRECTIONS[selector]);
                self.game.set_sprite_ai_state(k, 0);
                let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                if c == 4 {
                    self.game.set_sprite_scratch_c(k, 0);
                    let face = self.direction_to_face_link(k);
                    self.game.set_sprite_head_direction(k, face);
                } else {
                    self.game.set_sprite_scratch_c(k, c);
                }
                self.stand(k);
                self.game.set_sprite_velocity_z(k, 0);
            }
            2 => {
                let mut j = self.game.sprite(k).scratch_d();
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                }
                if delay < 16 {
                    if delay == 15 {
                        throws(self, k);
                        self.game.set_sprite_aux1_delay(k, 32);
                    }
                    j = j.wrapping_add(4);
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
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                const T: [u8; 4] = [2, 6, 4, 0];
                const G: [u8; 8] = [4, 8, 11, 10, 0, 6, 3, 7];
                let d = self.game.sprite(k).scratch_d();
                self.game.set_sprite_graphics(k, G[d as usize]);
                if self.game.scene().frame & 7 == 0 {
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
                        let t = (self.random() & 31) + 48;
                        self.game.set_sprite_main_delay(k, t);
                        self.game.set_sprite_ai_state(k, 1);
                    }
                }
            }
            1 => {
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
                    self.game.set_sprite_ai_state(k, 0);
                } else {
                    let b = self.game.sprite(k).scratch_b().wrapping_sub(1);
                    self.game.set_sprite_scratch_b(k, b);
                    if (b as i8) < 0 {
                        self.game.set_sprite_scratch_b(k, 14);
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
        const DELAY: [u8; 4] = [0x20, 0x30, 0x40, 0x50];
        const X_VELOCITY: [i8; 8] = [8, -8, 8, -8, 16, -16, 16, -16];
        const Y_VELOCITY: [i8; 8] = [8, 8, -8, -8, 16, 16, -16, -16];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game.set_sprite_scratch_b(k, 0);
        match self.game.sprite(k).ai_state() {
            0 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let delay_index = usize::from((self.random() & 12) >> 2);
                    self.game.set_sprite_main_delay(k, DELAY[delay_index]);
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if (a as i8) < 0 {
                        self.game.set_sprite_scratch_a(k, 3);
                        self.game.set_sprite_main_delay(k, 96);
                        self.game.set_sprite_scratch_c(
                            k,
                            self.game.sprite(k).scratch_c().wrapping_add(1),
                        );
                        let direction = u8::from(self.is_below_link(k) != 0) * 2
                            + u8::from(self.is_right_of_link(k) != 0);
                        self.game.set_sprite_scratch_d(k, direction);
                    } else {
                        let direction = self.random() & 3;
                        self.game.set_sprite_scratch_d(k, direction);
                    }
                } else if delay & 0x18 != 0 {
                    self.game
                        .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                }
            }
            1 => {
                self.game
                    .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ 3);
                }
                let velocity_index = usize::from(
                    self.game.sprite(k).scratch_d()
                        + if self.game.sprite(k).scratch_c() != 0 {
                            4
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
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(4));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_ai_state(k, 0);
                        self.game.set_sprite_scratch_c(k, 0);
                        self.game.set_sprite_main_delay(k, 63);
                    } else {
                        self.game.set_sprite_velocity_z(k, 20);
                    }
                }
            }
            _ => {}
        }
    }

    /// Walks up to the hero and throws bombs from a distance.
    pub fn bomber(&mut self, k: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        const RANDOM_DIRECTIONS: [u8; 8] = [2, 3, 3, 2, 0, 1, 1, 0];
        const WALK_GRAPHICS: [u8; 4] = [6, 4, 0, 2];
        const THROW_GRAPHICS: [u8; 8] = [11, 10, 8, 9, 7, 5, 1, 3];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.bomber_looks(k);
            self.game.set_sprite_ai_state(k, 2);
            self.game.set_sprite_main_delay(k, 48);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                if self.random() & 3 == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 64);
                } else {
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    if c == 4 {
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
            1 => {
                if self.game.sprite(k).main_delay() != 0 {
                    let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
                    self.game.set_sprite_scratch_a(k, a);
                    if (a as i8) < 0 {
                        self.game.set_sprite_scratch_a(k, 11);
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
                self.game.set_sprite_main_delay(k, 16);
                self.game.set_sprite_ai_state(k, 0);
            }
            2 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 2);
                    return;
                }
                let direction = usize::from(self.game.sprite(k).scratch_d());
                if delay == 32 {
                    throws(self, k);
                } else {
                    let index = direction + if delay < 32 { 4 } else { 0 };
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
        let i = usize::from(self.random() & 7);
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
        const X_VELOCITY: [i8; 4] = [8, -8, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 8, -8];
        self.game.set_sprite_scratch_d(k, direction);
        let delay = (self.random() & 63).wrapping_add(96);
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
        const CHECK_DIR: [u8; 4] = [3, 2, 1, 0];
        let near = self.game.sprite(k).state() == 9
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.sprite_x(k))
                .wrapping_add(40)
                < 80
            && self
                .game
                .hero()
                .y
                .wrapping_sub(self.sprite_y(k))
                .wrapping_add(48)
                < 80
            && self.game.hero().sword_y != Hero::NO_REACH
            && (self.game.sprite(k).z() | self.game.sprite(k).pause()) == 0
            && self.game.sprite(k).floor() == self.game.hero().layer;
        if near {
            let dir = self.direction_to_face_link(k);
            let b = self.game.hero().sword_step;
            let jump = if self.game.hero().is_running == 0 {
                if b >= 0x90 {
                    true
                } else if (b.wrapping_sub(9) as i8) >= 0 {
                    false
                } else {
                    dir != CHECK_DIR[(self.game.hero().facing >> 1) as usize]
                }
            } else {
                dir != CHECK_DIR[(self.game.hero().facing >> 1) as usize]
            };
            if jump {
                self.game.set_sprite_scratch_d(k, dir);
                let (xv, yv) = self.aim(k, 32);
                self.game
                    .set_sprite_field(k, SpriteField::VelocityX, xv.wrapping_neg());
                self.game
                    .set_sprite_field(k, SpriteField::VelocityY, yv.wrapping_neg());
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                self.sfx3(k, 0x13);
                self.game
                    .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
            }
        }
    }

    /// Flies back from a leap.
    pub fn skeleton_in_air(&mut self, k: usize) {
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
        if t & 3 != 0 {
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
        }
        if t & 12 != 0 {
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
            self.sfx2(k, 0x21);
            if self.game.sprite(k).subtype() != 0 {
                self.game.set_sprite_aux3_delay(k, 16);
                self.game.set_sprite_subtype2(k, 0);
            }
        }
    }

    /// Walks to and fro. If one `stands`, they do it before the hero, and act.
    pub fn patrol(&mut self, k: usize, stands: bool, acts: &mut impl FnMut(&mut Self, usize)) {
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
            0 if self.game.sprite(k).main_delay() == 0 => {
                let r = self.random();
                self.game.set_sprite_main_delay(k, DELAY[(r & 3) as usize]);
                self.game.set_sprite_ai_state(k, 1);
                let j = self.game.sprite(k).head_direction() as usize;
                self.game.set_sprite_scratch_d(k, j as u8);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, XV[j]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, YV[j]);
            }
            1 => {
                if self.game.sprite(k).wall_collision() != 0 {
                    self.game.set_sprite_main_delay(k, 16);
                } else if self.game.sprite(k).main_delay() != 0 {
                    let g = self.game.sprite(k).scratch_g().wrapping_sub(1);
                    self.game.set_sprite_scratch_g(k, g);
                    if (g as i8) < 0 {
                        self.game.set_sprite_scratch_g(k, 11);
                        self.game
                            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
                    }
                    return;
                } else if stands
                    && self.game.sprite(k).scratch_d() == self.direction_to_face_link(k)
                    && self.game.sprite(k).floor() == self.game.hero().layer
                {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 48);
                    self.game.set_sprite_aux1_delay(k, 48);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                    return;
                } else {
                    self.game.set_sprite_main_delay(k, 32);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                let r = self.random();
                self.game
                    .set_sprite_head_direction(k, DIR2[d * 2 + (r & 1) as usize]);
                self.game.set_sprite_ai_state(k, 0);
                let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                self.game.set_sprite_scratch_c(k, c);
                if c == 4 {
                    self.game.set_sprite_scratch_c(k, 0);
                    let h = self.direction_to_face_link(k);
                    self.game.set_sprite_head_direction(k, h);
                    self.game.set_sprite_main_delay(k, 24);
                }
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                } else if d == 24 {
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
        if self.game.pack().sword >= 3 {
            if self.return_if_recoiling(k) {
                return;
            }
        } else if ai != 5 && self.game.sprite(k).hit_timer() != 0 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, 5);
            self.game.set_sprite_main_delay(k, 255);
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_head_direction(k, 2);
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
                if old as i8 >= 0 && self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, 64);
                    moves_head(self, k);
                }
            }
            1 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                let d = self.direction_to_face_link(k);
                self.game.set_sprite_head_direction(k, d);
                self.game.set_sprite_scratch_d(k, d);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 127);
                }
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
            }
            2 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 64);
                    return;
                }
                if j == 48 {
                    throws_head(self, k);
                }
                self.game.set_sprite_graphics(
                    k,
                    GFX[((j >> 2 & !3) | self.game.sprite(k).scratch_d()) as usize],
                );
                let q = (j >> 2) as usize;
                self.game
                    .set_sprite_signed_field(k, SpriteField::ScratchB, HX[q]);
                self.game.set_sprite_scratch_c(k, HY[q]);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
            }
            3 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                }
                moves_head(self, k);
            }
            4 => {
                self.game.set_sprite_graphics(k, 0);
                self.game.set_sprite_head_direction(k, 2);
                let old = self.game.sprite(k).z();
                self.move_z(k);
                let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                if zv < 64 {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityZ,
                        zv.wrapping_add(2),
                    );
                }
                if (old as i8) < 0 && self.game.sprite(k).signed_field(SpriteField::Z) >= 0 {
                    self.game.set_sprite_state(k, 0);
                }
            }
            5 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_from_link(k);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 4);
                }
                self.game.set_sprite_graphics(k, NGFX[(j >> 4) as usize]);
                self.game.set_sprite_scratch_c(k, NHY[(j >> 4) as usize]);
            }
            _ => {}
        }
    }

    /// Walks when the hero does, and the other way. One who `spits` is faster, and
    /// does that once it looks at the hero.
    pub fn mimic(&mut self, k: usize, spits: bool, fires: &mut impl FnMut(&mut Self, usize)) {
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
        if self.game.sprite(k).aux1_delay() == 8 {
            fires(self, k);
        }
        if self.game.hero().pushes != 0 || self.game.buttons().held & 0xf == 0 {
            self.game.set_sprite_scratch_a(k, 0);
            self.check_damage_to_and_from_link(k);
            self.check_tile_collision(k);
            return;
        }
        let j = (self.game.buttons().held & 0xf) as usize + if spits { 16 } else { 0 };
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
            GFX[((s & 12) | self.game.sprite(k).scratch_d()) as usize],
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
                .wrapping_add(8)
                .wrapping_add(self.game.sprite(k).z())
                .wrapping_sub(self.game.sprite(k).y_low());
            if (dx.wrapping_add(8) < 16 || dy.wrapping_add(8) < 16)
                && self.game.sprite(k).scratch_d() == dir
            {
                if self.game.sprite(k).scratch_a() & 0x1f == 0 {
                    self.game.set_sprite_aux1_delay(k, 16);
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
        const SURFACE_XY: [i8; 8] = [-32, -24, -16, -8, 8, 16, 24, 32];
        const SURFACING_GRAPHICS: [u8; 16] = [4, 3, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 0, 0];
        const ATTACK_GRAPHICS: [u8; 8] = [5, 5, 6, 10, 6, 5, 5, 5];
        const SUBMERGE_GRAPHICS: [u8; 12] = [12, 11, 9, 8, 7, 0, 0, 0, 0, 0, 0, 0];
        if self.return_if_inactive(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                let delay = self.game.sprite(slot).main_delay();
                self.game.set_sprite_ignore_projectile(slot, delay);
                if delay == 0 {
                    let original_x = u16::from(self.game.sprite(slot).scratch_a())
                        | (u16::from(self.game.sprite(slot).scratch_b()) << 8);
                    let original_y = u16::from(self.game.sprite(slot).scratch_c())
                        | (u16::from(self.game.sprite(slot).head_direction()) << 8);
                    let x_offset = SURFACE_XY[usize::from(self.random() & 7)];
                    let y_offset = SURFACE_XY[usize::from(self.random() & 7)];
                    self.set_sprite_x(slot, original_x.wrapping_add(x_offset as i16 as u16));
                    self.set_sprite_y(slot, original_y.wrapping_add(y_offset as i16 as u16));
                    self.game.cast_mut().x = self.sprite_x(slot);
                    self.game.cast_mut().y = self.sprite_y(slot);
                    let _ = self.check_tile_collision(slot);
                    let tile_type = self.game.cast().tile_kind;
                    let spawn = tile_type == 8
                        || (self.game.settings().features & 16384 != 0
                            && tile_type == 9
                            && self.game.sprite(slot).aux2_delay() == 1);
                    if spawn {
                        self.game.set_sprite_main_delay(slot, 127);
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                        self.game
                            .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x40);
                    } else if self.game.settings().features & 16384 != 0 {
                        self.set_sprite_x(slot, original_x);
                        self.set_sprite_y(slot, original_y);
                        self.game.set_sprite_ignore_projectile(slot, 1);
                        if self.game.sprite(slot).aux2_delay() == 0 {
                            self.game.set_sprite_aux2_delay(slot, 32);
                        }
                    }
                }
            }
            1 => {
                let delay = self.game.sprite(slot).main_delay();
                self.game.set_sprite_ignore_projectile(slot, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, 127);
                    self.game
                        .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x40);
                } else {
                    self.game
                        .set_sprite_graphics(slot, SURFACING_GRAPHICS[usize::from(delay >> 3)]);
                }
            }
            2 => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, 23);
                } else {
                    if delay == 48 {
                        spits(self, slot);
                    }
                    self.game
                        .set_sprite_graphics(slot, ATTACK_GRAPHICS[usize::from(delay >> 4)]);
                }
            }
            3 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, 128);
                    self.game.set_sprite_graphics(slot, 0);
                    self.game.set_sprite_ai_state(slot, 0);
                } else {
                    self.game
                        .set_sprite_graphics(slot, SUBMERGE_GRAPHICS[usize::from(delay >> 2)]);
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
        const GFX: [u8; 12] = [11, 8, 2, 5, 9, 6, 0, 3, 10, 7, 1, 4];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        let _ = self.check_damage_from_link(k) != 0;
        if self.game.sprite(k).ai_state() != 3 {
            let j = self.direction_to_face_link(k);
            self.game.set_sprite_head_direction(k, j);
            if (j ^ self.game.sprite(k).scratch_d()) == 1 {
                self.game.set_sprite_scratch_d(k, j);
            }
        }
        let mut common = false;
        match self.game.sprite(k).ai_state() {
            0 => {
                bumps_hero(self, k);
                if self.game.sprite(k).main_delay() == 0
                    && self
                        .game
                        .hero()
                        .x
                        .wrapping_sub(self.game.cast().x)
                        .wrapping_add(0x50)
                        < 0xa0
                    && self
                        .game
                        .hero()
                        .y
                        .wrapping_sub(self.game.cast().y)
                        .wrapping_add(0x50)
                        < 0xa0
                {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 16);
                }
                self.game
                    .set_sprite_graphics(k, GFX[self.game.sprite(k).scratch_d() as usize]);
            }
            1 => {
                bumps_hero(self, k);
                let d = self.direction_to_face_link(k);
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_head_direction(k, d);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 32);
                }
                common = true;
            }
            2 => {
                self.apply_speed_towards_link(k, 18);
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
                        .wrapping_add(0x50)
                        >= 0xa0
                        || self
                            .game
                            .hero()
                            .y
                            .wrapping_sub(self.game.cast().y)
                            .wrapping_add(0x50)
                            >= 0xa0)
                {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 128);
                }
                if self.check_damage_to_link(k) {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 32);
                    spills(self, k);
                    self.sfx2(k, 0xb);
                }
                common = true;
            }
            3 => {
                bumps_hero(self, k);
                let target = looks_for_booty(self, k);
                if self.game.sprite(k).main_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    let d = self.game.sprite(k).scratch_d();
                    self.game
                        .set_sprite_graphics(k, GFX[(4 + d + (s & 4)) as usize]);
                    if self.game.sprite(k).wall_collision() == 0 {
                        self.move_xy(k);
                    }
                    let _ = self.check_tile_collision(k) != 0;
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).head_direction());
                }
                if ((k as u8) ^ self.game.scene().frame) & 3 == 0 {
                    // With nothing left to steal, the original takes the kind
                    // and timers of the last character for a position.
                    let (x, y) = target.map_or_else(
                        || {
                            let last = self.game.sprite(15);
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
            if self.game.scene().frame & 31 == 0 {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).head_direction());
            }
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            let d = self.game.sprite(k).scratch_d();
            self.game
                .set_sprite_graphics(k, GFX[(4 + d + (s & 4)) as usize]);
        }
    }

    /// Kicks someone else around.
    pub fn bully(
        &mut self,
        k: usize,
        talks: &mut impl FnMut(&mut Self, usize),
        is_heard: &mut impl FnMut(&mut Self, usize),
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        talks(self, k);
        self.move_xyz(k);
        let t = self.check_tile_collision(k);
        if t != 0 {
            if t & 3 == 0 {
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
            0 => {
                self.game
                    .set_sprite_graphics(k, ((k as u8) ^ self.game.scene().frame) >> 3 & 1);
                let j = self.game.sprite(k).head_direction() as usize;
                if ((k as u8) ^ self.game.scene().frame) & 0x1f == 0 {
                    let (x, y) = self.aim_at_signed(k, self.sprite_x(j), self.sprite_y(j), 14);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, y);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, x);
                    if x != 0 {
                        self.game.set_sprite_scratch_d(k, (x as u8) >> 7);
                    }
                }
                if self.game.sprite(j).z() == 0
                    && self
                        .game
                        .sprite(k)
                        .x_low()
                        .wrapping_sub(self.game.sprite(j).x_low())
                        .wrapping_add(8)
                        < 16
                    && self
                        .game
                        .sprite(k)
                        .y_low()
                        .wrapping_sub(self.game.sprite(j).y_low())
                        .wrapping_add(8)
                        < 16
                {
                    self.game.set_sprite_ai_state(k, 1);
                    is_heard(self, k);
                }
            }
            1 => {
                self.game.set_sprite_ai_state(k, 2);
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
                let z = self.random() & 31;
                self.game.set_sprite_velocity_z(j, z);
                self.game.set_sprite_main_delay(k, 96);
                self.game.set_sprite_graphics(k, 1);
                self.game.set_sprite_scratch_e(j, 1);
            }
            2 if self.game.sprite(k).main_delay() == 0 => {
                self.game.set_sprite_ai_state(k, 0);
            }
            _ => {}
        }
    }
}
