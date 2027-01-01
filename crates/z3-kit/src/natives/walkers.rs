use super::{CHAIN_X, CHAIN_Y, Mind, RING_X, RING_Y};
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite_state::SpriteField;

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
                if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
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
            && self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) != 0x80
            && (self.game.sprite(k).z() | self.game.sprite(k).pause()) == 0
            && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL);
        if near {
            let dir = self.direction_to_face_link(k);
            let b = self.game.get_u8(at::BUTTON_B_FRAMES);
            let jump = if self.game.get_u8(at::LINK_IS_RUNNING) == 0 {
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
                    && self.game.sprite(k).floor() == self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL)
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

    /// Walks its rounds with a knife, and chases whom it sees.
    pub fn knife_guard(&mut self, slot: usize, walks: &mut impl FnMut(&mut Self, usize)) {
        const X_VELOCITY: [i8; 8] = [12, -12, 0, 0, 18, -18, 0, 0];
        const Y_VELOCITY: [i8; 8] = [0, 0, 12, -12, 0, 0, 18, -18];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        let _ = self.check_tile_collision(slot);
        if self.game.sprite(slot).ai_state() != 0 {
            walks(self, slot);
            return;
        }
        if self.game.sprite(slot).main_delay() != 0 {
            return;
        }
        let random_delay = (self.random() & 0x3f).wrapping_add(0x30);
        self.game.set_sprite_main_delay(slot, random_delay);
        self.game
            .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
        let facing = self.game.sprite(slot).head_direction();
        self.game.set_sprite_scratch_d(slot, facing);
        let (link_direction, x_difference, y_difference) = self.direction_and_deltas(slot);
        let mut velocity = usize::from(facing);
        if facing == link_direction
            && (x_difference.wrapping_add(0x10) < 0x20 || y_difference.wrapping_add(0x10) < 0x20)
        {
            velocity += 4;
            self.game.set_sprite_main_delay(slot, 128);
        }
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[velocity]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[velocity]);
    }

    /// Stands high up and throws bombs.
    pub fn bomb_guard(&mut self, slot: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        let direction = self.direction_to_face_link(slot);
        self.game.set_sprite_head_direction(slot, direction);
        self.game.set_sprite_scratch_d(slot, direction);
        if self.game.sprite(slot).ai_state() == 0 {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_ai_state(slot, 1);
                self.game.set_sprite_main_delay(slot, 112);
            }
        } else {
            let delay = self.game.sprite(slot).main_delay();
            if delay == 0 {
                self.game.set_sprite_ai_state(slot, 0);
                self.game.set_sprite_main_delay(slot, 32);
                return;
            }
            self.game.set_sprite_subtype2(slot, u8::from(delay >= 80));
            if delay == 32 {
                throws(self, slot);
            }
            const GRAPHICS: [u8; 64] = [
                25, 25, 24, 24, 23, 23, 23, 23, 19, 19, 18, 18, 17, 17, 17, 17, 16, 16, 15, 15, 14,
                14, 14, 14, 22, 22, 21, 21, 20, 20, 20, 20, 20, 20, 18, 18, 18, 16, 16, 16, 21, 21,
                8, 8, 8, 6, 6, 6, 22, 22, 4, 4, 4, 3, 3, 3, 23, 23, 15, 15, 15, 11, 11, 11,
            ];
            let index = usize::from((direction << 3) | (delay >> 4)) + 32;
            self.game.set_sprite_graphics(slot, GRAPHICS[index]);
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
        if self.game.get_u8(at::LINK_SWORD_TYPE) >= 3 {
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

    /// Walks and breathes fire.
    pub fn lizard(
        &mut self,
        k: usize,
        turns: &mut impl FnMut(&mut Self, usize),
        spits: &mut impl FnMut(&mut Self, usize),
    ) {
        const X: [i8; 4] = [1, -1, 0, 0];
        const Y: [i8; 4] = [0, 0, 1, -1];
        const G: [u8; 8] = [2, 2, 0, 5, 3, 3, 0, 5];
        const F: [u8; 8] = [0x40, 0, 0, 0, 0x40, 0, 0x40, 0x40];
        const FG: [u8; 8] = [2, 2, 0, 5, 4, 4, 1, 6];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game.set_sprite_flags(k, 0);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_ai_state(k, 1);
                let d = self.random() & 3;
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_flags(k, 176);
                loop {
                    let j = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j]);
                    if self.check_tile_collision(k) == 0 {
                        break;
                    }
                    self.game.set_sprite_scratch_d(k, (j as u8 + 1) & 3);
                }
                turns(self, k);
            }
            1 => {
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ 1);
                    turns(self, k);
                }
                if self.game.sprite(k).x_low() & 0x1f == 4
                    && self.game.sprite(k).y_low() & 0x1f == 0x1b
                    && self.random() & 3 == 0
                {
                    self.game.set_sprite_main_delay(k, 111);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let j = ((s & 4) | self.game.sprite(k).scratch_d()) as usize;
                self.game.set_sprite_graphics(k, G[j]);
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40 | F[j]);
            }
            2 => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                }
                let j = t.wrapping_sub(0x20) < 0x30;
                if j && t & 0xf == 0 {
                    spits(self, k);
                }
                self.game.set_sprite_graphics(
                    k,
                    FG[(j as usize) * 4 + self.game.sprite(k).scratch_d() as usize],
                );
            }
            _ => {}
        }
    }

    /// Stands until it is touched, then chases.
    pub fn sentinel(&mut self, k: usize, spits: &mut impl FnMut(&mut Self, usize)) {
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
            spits(self, k);
        }
        if self.game.get_u8(at::BITMASK_OF_DRAGSTATE) != 0
            || self.game.get_u8(at::BUTTONS_HELD) & 0xf == 0
        {
            self.game.set_sprite_scratch_a(k, 0);
            self.check_damage_to_and_from_link(k);
            self.check_tile_collision(k);
            return;
        }
        let j = (self.game.get_u8(at::BUTTONS_HELD) & 0xf) as usize
            + if self.game.sprite(k).kind() == 0x84 {
                16
            } else {
                0
            };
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
        if self.game.sprite(k).kind() == 0x84 {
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
                    self.game.set_u16(at::CUR_SPRITE_X, self.sprite_x(slot));
                    self.game.set_u16(at::CUR_SPRITE_Y, self.sprite_y(slot));
                    let _ = self.check_tile_collision(slot);
                    let tile_type = self.game.get_u8(at::SPRITE_TILETYPE);
                    let spawn = tile_type == 8
                        || (self.game.get_u16(at::ENHANCED_FEATURES) & 16384 != 0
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
                    } else if self.game.get_u16(at::ENHANCED_FEATURES) & 16384 != 0 {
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

    /// Swings a ball on a chain.
    pub fn flail_guard(
        &mut self,
        slot: usize,
        walks: &mut impl FnMut(&mut Self, usize),
        swings: &mut impl FnMut(&mut Self, usize, bool),
    ) {
        const ANGLE_STEP: [u8; 4] = [0x0d, 0x60, 0x22, 0x10];
        const ATTACK_DIRECTION: [u8; 4] = [3, 1, 2, 0];
        let state = usize::from(self.game.sprite(slot).ai_state());
        if self.return_if_inactive(slot) {
            return;
        }
        self.guard_parry_sword_attacks(slot);
        let angle = (u16::from(self.game.sprite(slot).scratch_b()) << 8)
            | u16::from(self.game.sprite(slot).scratch_a());
        let angle = angle.wrapping_add(u16::from(ANGLE_STEP[state]));
        self.game.set_sprite_scratch_a(slot, angle as u8);
        self.game
            .set_sprite_scratch_b(slot, ((angle >> 8) as u8) & 1);
        if self.return_if_recoiling(slot) {
            return;
        }
        let _ = self.check_tile_collision(slot);
        self.move_xy(slot);
        let _ = self.check_damage_to_link(slot);

        let frame_matches = (((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 0xf) == 0;
        let mut x_difference = 0;
        let mut y_difference = 0;
        if frame_matches {
            let (direction, x, y) = self.direction_and_deltas(slot);
            self.game.set_sprite_head_direction(slot, direction);
            x_difference = x;
            y_difference = y;
        }
        match state {
            0 => {
                if frame_matches {
                    let direction = self.game.sprite(slot).head_direction();
                    self.game.set_sprite_scratch_d(slot, direction);
                    if y_difference.wrapping_add(0x40) < 0x68
                        && x_difference.wrapping_add(0x30) < 0x60
                    {
                        self.game.set_sprite_ai_state(slot, 1);
                        self.game.set_sprite_main_delay(slot, 24);
                        return;
                    }
                    self.apply_speed_towards_link(slot, 8);
                }
                walks(self, slot);
            }
            1 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_main_delay(slot, 48);
                    self.game.set_sprite_ai_state(slot, 2);
                }
            }
            2 => {
                let attack_index = usize::from(
                    (self.game.sprite(slot).scratch_a() >> 7 & 1)
                        + self.game.sprite(slot).scratch_b() * 2,
                );
                if self.game.sprite(slot).main_delay() == 0
                    && self.game.sprite(slot).head_direction() == ATTACK_DIRECTION[attack_index]
                {
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_aux2_delay(slot, 31);
                }
                swings(self, slot, frame_matches);
            }
            3 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let delay = self.game.sprite(slot).aux2_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
                } else if delay >= 0x10 {
                    swings(self, slot, frame_matches);
                    return;
                }
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                walks(self, slot);
            }
            _ => {}
        }
    }

    /// Wakes when it is touched, and hops after the hero.
    pub fn statue(&mut self, slot: usize, stops_dash: &mut impl FnMut(&mut Self)) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.move_z(slot);
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(slot, 0);
            self.game.set_sprite_velocity_z(slot, 0);
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
        }
        if self.game.sprite(slot).ai_state() == 0 {
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x40);
            let delay = self.game.sprite(slot).main_delay();
            if delay == 1 {
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x40);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2() & !0x80);
                self.game.set_sprite_cel_flags(slot, 0xb);
            } else {
                if (((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3) == 0
                    && self
                        .game
                        .hero()
                        .x
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(31)
                        < 62
                    && self
                        .game
                        .hero()
                        .y
                        .wrapping_add(8)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                        .wrapping_add(48)
                        < 88
                    && delay == 0
                {
                    self.game.set_sprite_main_delay(slot, 48);
                    self.sfx2(slot, 0x22);
                }
                if self.check_damage_same_layer(slot) {
                    self.nullify_hookshot_drag();
                    stops_dash(self);
                }
                let delay = self.game.sprite(slot).main_delay();
                if delay != 0 {
                    self.game.set_sprite_cel_flags(
                        slot,
                        self.game.sprite(slot).cel_flags() ^ (delay >> 1 & 0xe),
                    );
                }
            }
        } else {
            self.check_damage_to_and_from_link(slot);
            if self.return_if_recoiling(slot) {
                return;
            }
            self.move_xy(slot);
            let _ = self.check_tile_collision(slot);
            if (self.game.sprite(slot).main_delay() | self.game.sprite(slot).z()) == 0 {
                self.game.set_sprite_main_delay(slot, 8);
                self.game.set_sprite_velocity_z(slot, 16);
                self.apply_speed_towards_link(slot, 12);
            }
        }
    }

    /// Walks its rounds, and calls out before it chases.
    pub fn sword_guard(
        &mut self,
        slot: usize,
        calls_out: &mut impl FnMut(&mut Self, usize),
        goes: &mut impl FnMut(&mut Self, usize),
    ) {
        const GRAPHICS: [u8; 32] = [
            0x10, 0x11, 0x12, 0x13, 0x10, 0x11, 0x12, 0x13, 6, 7, 8, 9, 6, 7, 8, 9, 0, 1, 2, 3, 0,
            1, 4, 5, 0xa, 0xb, 0xc, 0xd, 0xa, 0xb, 0xe, 0xf,
        ];
        if self.return_if_inactive(slot) {
            return;
        }
        calls_out(self, slot);
        self.guard_parry_sword_attacks(slot);
        if self.return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).wall_collision() == 0 {
            self.move_xy(slot);
        }
        let _ = self.check_tile_collision(slot);
        let _ = self.check_damage_to_link(slot);
        if (((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 15) == 0 {
            let direction = self.direction_to_face_link(slot);
            self.game.set_sprite_scratch_d(slot, direction);
            self.game.set_sprite_head_direction(slot, direction);
            self.apply_speed_towards_link(slot, 18);
            goes(self, slot);
        }
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        let index =
            usize::from(phase >> 1 & 7) | (usize::from(self.game.sprite(slot).scratch_d()) << 3);
        self.game.set_sprite_graphics(slot, GRAPHICS[index]);
    }

    /// Leaps up from a bush, shoots and hides again.
    pub fn bush_guard(
        &mut self,
        slot: usize,
        scatters_leaves: &mut impl FnMut(&mut Self, usize),
        hides: &mut impl FnMut(&mut Self, usize, &[u8; 16]),
        shoots: &mut impl FnMut(&mut Self, usize),
    ) {
        const GRAPHICS: [u8; 32] = [
            4, 4, 4, 4, 4, 4, 4, 4, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0,
            1, 0, 1,
        ];
        const RETREAT_GRAPHICS: [u8; 16] = [0, 1, 0, 1, 0, 1, 0, 1, 0, 2, 3, 4, 4, 4, 4, 4];
        const ATTACK_GRAPHICS: [u8; 64] = [
            25, 25, 24, 24, 23, 23, 23, 23, 19, 19, 18, 18, 17, 17, 17, 17, 16, 16, 15, 15, 14, 14,
            14, 14, 22, 22, 21, 21, 20, 20, 20, 20, 20, 20, 18, 18, 18, 16, 16, 16, 21, 21, 8, 8,
            8, 6, 6, 6, 22, 22, 4, 4, 4, 3, 3, 3, 23, 23, 15, 15, 15, 11, 11, 11,
        ];
        if self.return_if_inactive(slot) {
            return;
        }
        self.game.set_sprite_ignore_projectile(slot, 1);
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                    self.game.set_sprite_main_delay(slot, 64);
                }
            }
            1 => {
                self.check_damage_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 48);
                    let direction = self.direction_to_face_link(slot);
                    self.game.set_sprite_head_direction(slot, direction);
                    self.game.set_sprite_scratch_d(slot, direction);
                } else {
                    if delay == 0x20 {
                        scatters_leaves(self, slot);
                    }
                    self.game
                        .set_sprite_graphics(slot, GRAPHICS[usize::from(delay >> 2)]);
                }
            }
            2 => {
                self.game.set_sprite_ignore_projectile(slot, 0);
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_main_delay(slot, 48);
                    hides(self, slot, &RETREAT_GRAPHICS);
                    return;
                }
                self.game
                    .set_sprite_scratch_a(slot, if delay < 40 { 0xff } else { 0 });
                if delay == 16 {
                    shoots(self, slot);
                }
                let table = usize::from(self.game.sprite(slot).scratch_d()) * 8
                    + usize::from(delay >> 3)
                    + if self.game.sprite(slot).kind() == 0x49 {
                        32
                    } else {
                        0
                    };
                self.game.set_sprite_graphics(slot, ATTACK_GRAPHICS[table]);
            }
            3 => hides(self, slot, &RETREAT_GRAPHICS),
            _ => {}
        }
    }

    /// Paces along its line and throws.
    pub fn centaur(
        &mut self,
        k: usize,
        throws: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        const ATTACK: [u8; 4] = [5, 2, 8, 10];
        const GFX: [u8; 8] = [3, 0, 6, 9, 4, 1, 7, 10];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        let d = self.direction_to_face_link(k);
        self.game.set_sprite_scratch_d(k, d);
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    const XT: [i8; 4] = [-96, 96, 0, 0];
                    const YT: [i8; 4] = [8, 8, -96, 112];
                    let x = self
                        .game
                        .hero()
                        .x
                        .wrapping_add_signed(XT[d as usize] as i16);
                    let y = self
                        .game
                        .hero()
                        .y
                        .wrapping_add_signed(YT[d as usize] as i16);
                    let [a, b] = x.to_le_bytes();
                    let [c, e] = y.to_le_bytes();
                    self.game.set_sprite_scratch_a(k, a);
                    self.game.set_sprite_scratch_b(k, b);
                    self.game.set_sprite_scratch_c(k, c);
                    self.game.set_sprite_scratch_e(k, e);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 80);
                }
                let i = ((self.game.sprite(k).subtype2() & 4) | d) as usize;
                self.game.set_sprite_graphics(k, GFX[i]);
            }
            1 => {
                let mut advance = self.game.sprite(k).main_delay() == 0;
                if !advance {
                    if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
                        let x = u16::from_le_bytes([
                            self.game.sprite(k).scratch_a(),
                            self.game.sprite(k).scratch_b(),
                        ]);
                        let y = u16::from_le_bytes([
                            self.game.sprite(k).scratch_c(),
                            self.game.sprite(k).scratch_e(),
                        ]);
                        advance = x
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                            .wrapping_add(5)
                            < 10
                            && y.wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                                .wrapping_add(5)
                                < 10;
                        if !advance {
                            let (xv, yv) = self.aim_at(k, (x, y), 24);
                            self.game.set_sprite_velocity_x(k, xv);
                            self.game.set_sprite_velocity_y(k, yv);
                        }
                    }
                    if !advance {
                        self.move_xy(k);
                        advance = self.check_tile_collision(k) != 0;
                        if !advance {
                            let s = self.game.sprite(k).subtype2().wrapping_add(1);
                            self.game.set_sprite_subtype2(k, s);
                            self.game
                                .set_sprite_graphics(k, GFX[((s & 4) | d) as usize]);
                        }
                    }
                }
                if advance {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            2 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let next = (self.random() & 15) + 16;
                    self.game.set_sprite_main_delay(k, next);
                    self.game.set_sprite_ai_state(k, 0);
                    return;
                }
                if delay == 16
                    && let Some(j) = throws(self, k)
                    && self.game.get_u8(at::LINK_SHIELD_TYPE) != 3
                {
                    self.game.set_sprite_flags5(j, 0);
                }
                self.game.set_sprite_graphics(k, ATTACK[d as usize]);
                let _ = self.check_tile_collision(k) != 0;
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
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(0x50)
                        < 0xa0
                    && self
                        .game
                        .hero()
                        .y
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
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
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(0x50)
                        >= 0xa0
                        || self
                            .game
                            .hero()
                            .y
                            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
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
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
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
            if self.game.get_u8(at::FRAME_COUNTER) & 31 == 0 {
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
                self.game.set_sprite_graphics(
                    k,
                    ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) >> 3 & 1,
                );
                let j = self.game.sprite(k).head_direction() as usize;
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 0x1f == 0 {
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

    /// Walks about, and is a rock for a while after a blow.
    pub fn rock_beast(&mut self, k: usize, stops_dash: &mut impl FnMut(&mut Self)) {
        const Y_VELOCITY: [i8; 4] = [0, 0, 32, -32];
        const X_VELOCITY: [i8; 4] = [32, -32, 0, 0];
        if self.return_if_inactive(k) {
            return;
        }
        let f = self.game.sprite(k).scratch_f();
        if f == 0
            && self.check_damage_from_link(k) & 1 != 0
            && self.game.get_u8(at::SOUND_EFFECT_1) == 0
        {
            self.sfx2(k, 0x0b);
        }
        if self.check_damage_same_layer(k) {
            self.nullify_hookshot_drag();
            stops_dash(self);
        }
        if f == 14 {
            self.game.set_sprite_ai_state(k, 2);
            self.game.set_sprite_aux1_delay(k, 255);
            self.game.set_sprite_aux2_delay(k, 64);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() & !0x80);
                self.game
                    .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() & !4);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                self.game.set_sprite_ai_state(k, 1);
                let delay = (self.random() & 31).wrapping_add(32);
                self.game.set_sprite_main_delay(k, delay);
                let b = self.game.sprite(k).scratch_b().wrapping_add(1);
                let direction = if b == 4 {
                    self.game.set_sprite_scratch_b(k, 0);
                    self.direction_to_face_link(k)
                } else {
                    self.game.set_sprite_scratch_b(k, b);
                    self.random() & 3
                };
                self.rock_beast_goes(k, direction, &X_VELOCITY, &Y_VELOCITY);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 32);
                } else {
                    self.move_xy(k);
                    if self.check_tile_collision(k) != 0 {
                        let direction = self.game.sprite(k).scratch_d() ^ 1;
                        self.rock_beast_goes(k, direction, &X_VELOCITY, &Y_VELOCITY);
                        // C jumps to the `set_dir` label in case 0, whose
                        // trailing `break` skips the walking-animation update.
                        return;
                    }
                    let subtype = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, subtype);
                    self.game.set_sprite_scratch_a(
                        k,
                        (self.game.sprite(k).scratch_d() << 1) | ((subtype >> 2) & 1),
                    );
                }
            }
            2 => {
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() | 0x80);
                self.game
                    .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | 4);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 0x40);
                if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                    let aux1 = self.game.sprite(k).aux1_delay();
                    if aux1 == 0 {
                        self.game.set_sprite_ai_state(k, 0);
                        self.game.set_sprite_main_delay(k, 16);
                    } else if aux1 == 0x20 {
                        self.game.set_sprite_aux2_delay(k, 0x40);
                    }
                } else {
                    self.game
                        .set_sprite_aux1_delay(k, self.game.sprite(k).aux1_delay().wrapping_add(1));
                }
            }
            _ => {}
        }
    }

    fn rock_beast_goes(
        &mut self,
        k: usize,
        direction: u8,
        x_velocity: &[i8; 4],
        y_velocity: &[i8; 4],
    ) {
        self.game.set_sprite_scratch_d(k, direction);
        let j = usize::from(direction);
        self.game.set_sprite_velocity_x(k, x_velocity[j] as u8);
        self.game.set_sprite_velocity_y(k, y_velocity[j] as u8);
    }

    /// Strains at its chain, and lunges at the hero as far as that goes.
    pub fn chained_beast(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.chain_follows(k);
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0
            && (self.game.sprite(k).velocity_x() | self.game.sprite(k).velocity_y()) != 0
        {
            let a = Self::convert_velocity_to_angle(
                self.game.sprite(k).velocity_x(),
                self.game.sprite(k).velocity_y(),
            ) & 15;
            self.game.set_sprite_scratch_d(k, a);
        }
        self.move_xyz(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_velocity_z(k, 0);
        }
        self.get_16bit_coords(k);
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ]);
        let close = self
            .game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(x)
            .wrapping_add(48)
            < 96
            && self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(y)
                .wrapping_add(48)
                < 96;
        self.game.set_sprite_animation_clock(k, u8::from(close));
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if s == 4 {
                        let j = (self.random() & 15) as usize;
                        self.game.set_sprite_subtype2(k, 0);
                        self.game.set_sprite_ai_state(k, 2);
                        self.game
                            .set_sprite_velocity_x(k, RING_X[j].wrapping_mul(4) as u8);
                        self.game
                            .set_sprite_velocity_y(k, RING_Y[j].wrapping_mul(4) as u8);
                        let _ = self.random();
                        self.apply_speed_towards_link(k, 64);
                        self.sfx3(k, 4);
                    } else {
                        let delay = (self.random() & 31) + 16;
                        let j = (self.random() & 15) as usize;
                        self.game.set_sprite_main_delay(k, delay);
                        self.game.set_sprite_velocity_x(k, RING_X[j] as u8);
                        self.game.set_sprite_velocity_y(k, RING_Y[j] as u8);
                        self.game.set_sprite_ai_state(k, 1);
                    }
                } else {
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ai_state(k, 0);
                }
                if self.game.sprite(k).main_delay() & 15 == 0 {
                    self.chain_settles(k);
                }
                if self.game.sprite(k).z() == 0 {
                    self.game.set_sprite_velocity_z(k, 16);
                }
                if !close {
                    let (xv, yv) = self.aim_at(k, (x, y), 16);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                    self.move_xy(k);
                    self.game.set_sprite_main_delay(k, 12);
                }
            }
            2 => {
                if !close {
                    self.game.set_sprite_velocity_x(
                        k,
                        (0u8).wrapping_sub(self.game.sprite(k).velocity_x()),
                    );
                    self.game.set_sprite_velocity_y(
                        k,
                        (0u8).wrapping_sub(self.game.sprite(k).velocity_y()),
                    );
                    self.move_xy(k);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_aux1_delay(k, 48);
                }
                self.chain_settles(k);
                self.chain_settles(k);
            }
            3 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
                }
                self.chain_settles(k);
                self.chain_settles(k);
            }
            _ => {}
        }
    }

    fn chain_settles(&mut self, k: usize) {
        const M: [u8; 6] = [205, 154, 102, 51, 8, 0xbd];
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ]);
        let mut p = k * 8;
        let dx = self.chain_hist_x(p).wrapping_sub(x);
        let dy = self.chain_hist_y(p).wrapping_sub(y);
        p += 1;
        for _ in 0..6 {
            let x3 = x.wrapping_add(share(dx, M[(p & 7) - 1]));
            let y3 = y.wrapping_add(share(dy, M[(p & 7) - 1]));
            let d = self.chain_hist_x(p).wrapping_sub(x3);
            if d != 0 {
                self.set_chain_hist_x(
                    p,
                    self.chain_hist_x(p)
                        .wrapping_add(if (d as i16) < 0 { 1 } else { u16::MAX }),
                );
            }
            let d = self.chain_hist_y(p).wrapping_sub(y3);
            if d != 0 {
                self.set_chain_hist_y(
                    p,
                    self.chain_hist_y(p)
                        .wrapping_add(if (d as i16) < 0 { 1 } else { u16::MAX }),
                );
            }
            p += 1;
        }
    }

    fn chain_follows(&mut self, k: usize) {
        let mut p = k * 8;
        self.set_chain_hist_x(p, self.game.get_u16(at::CUR_SPRITE_X));
        self.set_chain_hist_y(p, self.game.get_u16(at::CUR_SPRITE_Y));
        for _ in 0..6 {
            let x = self.chain_hist_x(p).wrapping_sub(self.chain_hist_x(p + 1));
            if (x.wrapping_sub(8) as i16) >= 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_sub(8));
            } else if (x.wrapping_add(8) as i16) < 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_add(8));
            }
            let y = self.chain_hist_y(p).wrapping_sub(self.chain_hist_y(p + 1));
            if (y.wrapping_sub(8) as i16) >= 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_sub(8));
            } else if (y.wrapping_add(8) as i16) < 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_add(8));
            }
            p += 1;
        }
    }

    fn set_chain_hist_x(&mut self, p: usize, v: u16) {
        self.game.set_u16(CHAIN_X + p * 2, v)
    }

    fn set_chain_hist_y(&mut self, p: usize, v: u16) {
        self.game.set_u16(CHAIN_Y + p * 2, v)
    }

    fn chain_hist_x(&self, p: usize) -> u16 {
        self.game.get_u16(CHAIN_X + p * 2)
    }

    fn chain_hist_y(&self, p: usize) -> u16 {
        self.game.get_u16(CHAIN_Y + p * 2)
    }

    /// Walks up and down or along a wall, looks around, and chases the hero once it sees them.
    /// `looks` sends its look out at an angle of 64 steps; it chases in stage 3.
    pub fn guard(&mut self, slot: usize, looks: &mut impl FnMut(&mut Self, usize, u8)) {
        const ANIMATION_CLOCK: [u8; 4] = [13, 13, 12, 12];
        const HEAD_DIRECTIONS: [u8; 32] = [
            0, 2, 2, 2, 0, 3, 3, 3, 1, 3, 3, 3, 1, 2, 2, 2, 2, 0, 0, 0, 2, 1, 1, 1, 3, 1, 1, 1, 3,
            0, 0, 0,
        ];
        const Y_VELOCITY: [i8; 4] = [0, 0, 8, -8];
        const X_VELOCITY: [i8; 4] = [8, -8, 0, 0];
        const PATROL_DELAY: [u8; 4] = [0x60, 0xc0, 0xff, 0x40];
        if self.game.sprite(slot).state() == 5 {
            if self.game.get_u8(at::SUBMODULE_INDEX) == 0 {
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                self.guard_steps(slot);
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                self.guard_steps(slot);
            }
            return;
        }
        if self.return_if_inactive(slot) {
            return;
        }
        self.guard_parry_sword_attacks(slot);
        if (self.check_damage_to_link(slot) || self.game.get_u8(at::SPRITE_ALERT_FLAG) != 0)
            && self.game.sprite(slot).ai_state() < 3
        {
            self.game.set_sprite_ai_state(slot, 3);
            self.guard_wakes(slot, 0x20);
        } else if self.game.sprite(slot).scratch_f() >= 4 {
            self.game.set_sprite_ai_state(slot, 4);
            self.guard_wakes(slot, 0x80);
        }
        if self.return_if_recoiling(slot) {
            return;
        }
        if self.game.sprite(slot).subtype() & 7 < 5 {
            if self.game.sprite(slot).wall_collision() == 0 {
                self.move_xy(slot);
            }
            let _ = self.check_tile_collision(slot);
        } else {
            self.move_xy(slot);
        }
        if self.game.sprite(slot).ai_state() != 4 {
            self.game.set_sprite_scratch_g(slot, 0);
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                if self.game.sprite(slot).main_delay() != 0 {
                    return;
                }
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                let subtype = self.game.sprite(slot).subtype();
                if subtype != 0 && subtype & 7 < 5 {
                    self.game
                        .set_sprite_main_delay(slot, PATROL_DELAY[usize::from(subtype >> 3 & 3)]);
                    self.game
                        .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
                    self.game.set_sprite_subtype2(slot, 0);
                } else {
                    let random_delay = (self.random() & 0x3f).wrapping_add(0x28);
                    self.game.set_sprite_main_delay(slot, random_delay);
                    let old = self.game.sprite(slot).scratch_d();
                    let new_direction = self.random() & 3;
                    self.game.set_sprite_scratch_d(slot, new_direction);
                    if old == new_direction || (old ^ new_direction) & 2 != 0 {
                        return;
                    }
                }
                self.game.set_sprite_aux1_delay(slot, 12);
            }
            1 => {
                self.guard_looks(slot, looks);
                if self.game.sprite(slot).subtype() & 7 >= 5 {
                    self.guard_follows_wall(slot);
                    return;
                }
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 160);
                    return;
                }
                if self.game.sprite(slot).subtype2() & 1 == 0 {
                    self.game.set_sprite_main_delay(
                        slot,
                        self.game.sprite(slot).main_delay().wrapping_add(1),
                    );
                }
                if self.game.sprite(slot).wall_collision() & 0xf != 0 {
                    self.game
                        .set_sprite_scratch_d(slot, self.game.sprite(slot).scratch_d() ^ 1);
                    self.game.set_sprite_aux1_delay(slot, 12);
                }
                let direction = usize::from(self.game.sprite(slot).scratch_d());
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityX,
                    X_VELOCITY[direction],
                );
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityY,
                    Y_VELOCITY[direction],
                );
                self.game.set_sprite_head_direction(slot, direction as u8);
                self.guard_steps(slot);
            }
            2 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                self.guard_looks(slot, looks);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, 0x20);
                    self.game.set_sprite_ai_state(slot, 0);
                } else if delay < 0x80 {
                    let index =
                        usize::from((self.game.sprite(slot).scratch_d() * 8) | (delay >> 3 & 7));
                    self.game
                        .set_sprite_head_direction(slot, HEAD_DIRECTIONS[index]);
                }
            }
            3 => {
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
                let direction = self.direction_to_face_link(slot);
                self.game.set_sprite_head_direction(slot, direction);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 4);
                    self.guard_wakes(slot, 255);
                }
            }
            4 => {
                if self.game.sprite(slot).main_delay() != 0 {
                    self.guard_chases(slot);
                } else {
                    let direction = usize::from(self.game.sprite(slot).scratch_d());
                    self.game
                        .set_sprite_animation_clock(slot, ANIMATION_CLOCK[direction]);
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 160);
                }
            }
            _ => {}
        }
    }

    /// Takes a step.
    pub fn guard_steps(&mut self, slot: usize) {
        const GRAPHICS: [u8; 32] = [
            11, 12, 13, 12, 4, 5, 6, 5, 0, 1, 2, 3, 7, 8, 9, 10, 17, 18, 17, 18, 7, 8, 7, 8, 3, 4,
            3, 4, 13, 14, 13, 14,
        ];
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        let index =
            usize::from(self.game.sprite(slot).scratch_d()) * 4 + usize::from(phase >> 3 & 3);
        self.game.set_sprite_graphics(slot, GRAPHICS[index]);
    }

    /// Runs after the hero, and around what is in the way.
    pub fn guard_chases(&mut self, slot: usize) {
        if (((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 0x1f) == 0 {
            if self.game.sprite(slot).scratch_g() == 0 {
                self.game.set_sprite_scratch_g(slot, 1);
                self.sfx3(slot, 4);
            }
            self.apply_speed_towards_link(slot, 16);
            let direction = self.direction_to_face_link(slot);
            self.game.set_sprite_scratch_d(slot, direction);
            self.game.set_sprite_head_direction(slot, direction);
        }
        self.guard_goes_around(slot);
        self.game
            .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
        self.guard_steps(slot);
    }

    /// Goes along a wall towards the hero.
    pub fn guard_goes_around(&mut self, slot: usize) {
        const VELOCITY: [i8; 6] = [14, -14, 0, 0, 14, -14];
        if self.game.sprite(slot).wall_collision() == 0 {
            return;
        }
        let index = if self.game.sprite(slot).wall_collision() & 3 != 0 {
            2 + usize::from(self.is_below_link(slot))
        } else {
            usize::from(self.is_right_of_link(slot))
        };
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, VELOCITY[index]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, VELOCITY[index + 2]);
    }

    /// Sends a look out now and then, to and fro.
    pub fn guard_looks(&mut self, slot: usize, looks: &mut impl FnMut(&mut Self, usize, u8)) {
        const STAGGER: [u8; 4] = [0x10, 0x30, 0, 0x20];
        if ((((slot as u8).wrapping_add(self.game.get_u8(at::FRAME_COUNTER))) & 3)
            | self.game.sprite(slot).pause())
            != 0
        {
            return;
        }
        let animation = self.game.sprite(slot).animation_clock();
        self.game
            .set_sprite_animation_clock(slot, animation.wrapping_add(1));
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        let angle = ((animation & 0x1f).wrapping_add(STAGGER[direction])) & 0x3f;
        looks(self, slot, angle);
    }

    fn guard_wakes(&mut self, slot: usize, delay: u8) {
        self.game.set_sprite_main_delay(slot, delay);
        self.game.set_sprite_subtype(slot, 0);
        self.game
            .set_sprite_flags(slot, (self.game.sprite(slot).flags() & 0xf) | 0x60);
    }

    fn guard_follows_wall(&mut self, slot: usize) {
        const X_STEP: [i8; 8] = [1, 1, -1, -1, -1, -1, 1, 1];
        const Y_STEP: [i8; 8] = [-1, 1, 1, -1, -1, 1, 1, -1];
        const X_VELOCITY: [i8; 8] = [8, 0, -8, 0, -8, 0, 8, 0];
        const Y_VELOCITY: [i8; 8] = [0, 8, 0, -8, 0, 8, 0, -8];
        const DIRECTION: [u8; 8] = [0, 2, 1, 3, 1, 2, 0, 3];
        const MASK2: [u8; 8] = [1, 4, 2, 8, 2, 4, 1, 8];
        const MASK: [u8; 8] = [8, 1, 4, 2, 8, 2, 4, 1];
        const NEXT2: [u8; 8] = [1, 2, 3, 0, 5, 6, 7, 4];
        const NEXT: [u8; 8] = [3, 0, 1, 2, 7, 4, 5, 6];
        let mut index = usize::from(self.game.sprite(slot).scratch_b());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_STEP[index]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_STEP[index]);
        let _ = self.check_tile_collision(slot);
        let aux = self.game.sprite(slot).aux2_delay();
        if aux != 0 {
            if aux == 44 {
                index = usize::from(NEXT[index]);
                self.game.set_sprite_scratch_b(slot, index as u8);
            }
        } else if self.game.sprite(slot).wall_collision() & MASK[index] == 0 {
            self.game.set_sprite_aux2_delay(slot, 88);
        }
        if self.game.sprite(slot).wall_collision() & MASK2[index] != 0 {
            index = usize::from(NEXT2[index]);
            self.game.set_sprite_scratch_b(slot, index as u8);
        }
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[index]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[index]);
        self.game.set_sprite_head_direction(slot, DIRECTION[index]);
        self.game.set_sprite_scratch_d(slot, DIRECTION[index]);
        self.guard_steps(slot);
    }

    /// A part of the tower that was knocked out: bounces about until it breaks.
    pub fn tower_part(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xyz(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_velocity_z(k, 16);
            self.game.set_sprite_z(k, 0);
        }
        if self.bounce_from_tile_collision(k) != 0 {
            self.sfx2(k, 0x21);
        }
        if self.game.sprite(k).scratch_g() >= 3 {
            self.game.set_sprite_state(k, 6);
            self.game.set_sprite_main_delay(k, 10);
            self.game.set_sprite_flags5(k, 0);
            self.sfx2(k, 0x1e);
        }
    }

    /// Hops along in one piece, and loses its lowest part with each hit.
    /// Field A counts the parts, and field B says how high one is.
    pub fn tower(&mut self, k: usize, loses_part: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_a() != 0 && self.game.sprite(k).scratch_f() == 15 {
            self.game.set_sprite_scratch_f(k, 6);
            self.game.set_sprite_z(
                k,
                self.game
                    .sprite(k)
                    .z()
                    .wrapping_add(self.game.sprite(k).scratch_b()),
            );
            let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
            self.game.set_sprite_scratch_a(k, a);
            if a == 0 {
                self.game.set_sprite_health(k, 17);
            }
            let xv = self.game.sprite(k).velocity_x();
            let yv = self.game.sprite(k).velocity_y();
            self.game
                .set_sprite_velocity_x(k, xv.wrapping_add(if (xv as i8) < 0 { 252 } else { 4 }));
            self.game
                .set_sprite_velocity_y(k, yv.wrapping_add(if (yv as i8) < 0 { 252 } else { 4 }));
            loses_part(self, k);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_velocity_z(k, 16);
                } else {
                    const B: [u8; 8] = [8, 7, 6, 5, 4, 5, 6, 7];
                    self.game.set_sprite_scratch_b(
                        k,
                        B[(self.game.sprite(k).main_delay() >> 1) as usize],
                    );
                }
            }
            1 => {
                self.move_xyz(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 15);
                }
                let _ = self.bounce_from_tile_collision(k);
            }
            _ => {}
        }
    }
}

/// A part of a short way, where 256 is all of it.
fn share(a: u16, b: u8) -> u16 {
    let lo = a as u8;
    let magnitude = if (lo as i8) < 0 {
        (0u8).wrapping_sub(lo)
    } else {
        lo
    };
    let product = ((magnitude as u16 * b as u16) >> 8) as u8;
    if (lo as i8) < 0 {
        !(product as u16)
    } else {
        product as u16
    }
}
