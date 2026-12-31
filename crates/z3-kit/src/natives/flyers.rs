use super::Mind;
use z3_engine::fields as at;
use z3_engine::numbers::Amount;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Sleeps until the hero is near, then flutters around them.
    pub fn bat(&mut self, slot: usize) {
        const STEP: [i8; 2] = [1, -1];
        const START_ANGLE: [i8; 4] = [2, 10, 6, 14];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        if self.game.sprite(slot).ai_state() != 0 {
            let delay = self.game.sprite(slot).main_delay();
            if delay == 0 {
                self.game.set_sprite_ai_state(slot, 0);
                self.game.set_sprite_main_delay(slot, 64);
                self.game.set_sprite_graphics(slot, 0);
                self.game.set_sprite_velocity_x(slot, 0);
                self.game.set_sprite_velocity_y(slot, 0);
            } else {
                if delay & 7 == 0 {
                    let phase = usize::from(self.game.sprite(slot).scratch_b() & 1);
                    self.game.set_sprite_scratch_a(
                        slot,
                        self.game
                            .sprite(slot)
                            .scratch_a()
                            .wrapping_add(STEP[phase] as u8),
                    );
                    if self.random() & 3 == 0 {
                        self.game.set_sprite_scratch_b(
                            slot,
                            self.game.sprite(slot).scratch_b().wrapping_add(1),
                        );
                    }
                }
                let angle = usize::from(self.game.sprite(slot).scratch_a() & 0xf);
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityX,
                    super::RING_X[angle],
                );
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityY,
                    super::RING_Y[angle],
                );
                self.game
                    .set_sprite_graphics(slot, (self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1) + 1);
            }
        } else {
            if (((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3)
                | self.game.sprite(slot).main_delay()
                != 0
            {
                return;
            }
            let (direction, x_difference, y_difference) = self.direction_and_deltas(slot);
            if y_difference.wrapping_add(0x28) >= 0x50 || x_difference.wrapping_add(0x28) >= 0x50 {
                return;
            }
            self.sfx3(slot, 0x1e);
            self.game
                .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
            self.game.set_sprite_main_delay(slot, 64);
            self.game.set_sprite_scratch_b(slot, 64);
            self.game
                .set_sprite_scratch_a(slot, START_ANGLE[usize::from(direction)] as u8);
        }
    }

    /// Sits until the hero is near, then hunts them and flees.
    pub fn raven(&mut self, k: usize) {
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
                (self.game.sprite(k).cel_flags() & !0x40) | (right * 0x40),
            );
            let x = self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X));
            let y = self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y));
            if x.wrapping_add(0x50 + u16::from((x as i16) >= 0)) < 0xa0
                && y.wrapping_add(0x58 + u16::from((y as i16) >= 0)) < 0xa0
            {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 24);
                self.sfx3(k, 0x1e);
            }
            return;
        }
        if state == 1 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 2);
                self.game
                    .set_sprite_main_delay(k, [16, 248][self.game.sprite(k).scratch_a() as usize]);
                self.apply_speed_towards_link(k, 32);
            }
            self.game
                .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
            self.game
                .set_sprite_graphics(k, (self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1) + 1);
            return;
        }
        if state > 3 {
            return;
        }
        if state == 2
            && self.game.sprite(k).main_delay() == 0
            && !(self.game.get_u8(at::IS_IN_DARK_WORLD) != 0
                && self.game.sprite(k).scratch_a() != 0)
        {
            self.game.set_sprite_ai_state(k, 3);
        }
        let fleeing = state == 3;
        if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 1 == 0 {
            let (mut xv, mut yv) = self.aim(k, if fleeing { 48 } else { 32 });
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
                        255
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
                        255
                    }),
                );
            }
        }
        self.game
            .set_sprite_graphics(k, (self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1) + 1);
        let flip = (self.game.sprite(k).velocity_x() >> 7) & 1;
        self.game
            .set_sprite_cel_flags(k, (self.game.sprite(k).cel_flags() & !0x40) | (flip * 0x40));
    }

    /// Follows slowly through everything.
    pub fn ghost(&mut self, k: usize) {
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
            if z == 12 {
                self.game.set_sprite_scratch_e(k, 0);
            }
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        self.move_xy(k);
        let frame = self.game.get_u8(at::FRAME_COUNTER);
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
                let head = if self.random() & 12 == 0 {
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
                            + if self.game.get_u8(at::IS_IN_DARK_WORLD) != 0 {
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
                        let delay = (self.random() & 31).wrapping_add(16);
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
        if self.return_if_inactive(k) {
            return;
        }
        if self.check_damage_to_link(k) && self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_main_delay(k, 16);
            let magic = self.game.amount(Amount::Magic);
            if magic < 8 {
                self.game.set_amount(Amount::Magic, 0);
            } else {
                self.game.set_amount(Amount::Magic, magic - 8);
                self.game.set_u8(at::SOUND_EFFECT_2, 0x1d);
            }
        }
        self.move_xy(k);
        self.bounce_from_tile_collision(k);
    }

    /// Slides over the floor in wide steps.
    pub fn skater(&mut self, k: usize) {
        const FLAGS: [u8; 4] = [0x40, 0, 0x40, 0];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            self.game.set_sprite_ai_state(k, 0);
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
        self.game.set_sprite_graphics(k, clock >> 3 & 2);
        if self.game.sprite(k).ai_state() == 0 {
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_ai_state(k, 1);
                let d = self.is_right_of_link(k) + self.is_below_link(k) * 2;
                self.game.set_sprite_scratch_d(k, d);
                let f = self.game.sprite(k).cel_flags();
                self.game
                    .set_sprite_cel_flags(k, f & !0x40 | FLAGS[d as usize]);
                let delay = (self.random() & 15) + 12;
                self.game.set_sprite_main_delay(k, delay);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
            }
        } else if self.game.sprite(k).ai_state() == 1 {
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
                self.game.set_sprite_graphics(k, clock >> 3 & 1);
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
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 64);
                }
            }
        }
    }

    /// Appears, casts and fades.
    pub fn wizard(&mut self, k: usize, casts: &mut impl FnMut(&mut Self, usize)) {
        const CLOAK_GFX: [u8; 4] = [4, 2, 0, 6];
        const ATTACK_GFX: [u8; 8] = [0, 1, 1, 1, 1, 1, 1, 0];
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        match state {
            0 if delay == 0 => {
                self.game.set_sprite_velocity_x(k, 1);
                self.game.set_sprite_velocity_y(k, 1);
                if self.check_tile_collision(k) == 0 {
                    let d = self.direction_to_face_link(k);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 63);
                    self.game.set_sprite_scratch_d(k, d);
                    self.game.set_sprite_graphics(k, CLOAK_GFX[d as usize]);
                } else {
                    self.game.set_sprite_state(k, 0);
                }
            }
            1 if delay == 0 => {
                self.game.set_sprite_ai_state(k, 2);
                self.game.set_sprite_main_delay(k, 63);
            }
            2 => {
                self.game.set_sprite_ignore_projectile(k, 0);
                self.check_damage_to_and_from_link(k);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_main_delay(k, 63);
                    return;
                }
                if delay == 32 {
                    casts(self, k);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game
                    .set_sprite_graphics(k, ATTACK_GFX[(delay >> 3) as usize] + CLOAK_GFX[d]);
            }
            3 if delay == 0 => {
                if self.game.sprite(k).scratch_b() != 0 {
                    self.game.set_sprite_state(k, 0);
                }
                self.game.set_sprite_ai_state(k, 0);
                let d = (self.random() & 31) + 32;
                self.game.set_sprite_main_delay(k, d);
            }
            _ => {}
        }
    }

    /// Hops, and flies off when someone comes.
    pub fn bird(&mut self, slot: usize) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.move_xy(slot);
        self.move_z(slot);
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_graphics(slot, 0);
                let z_velocity = self.game.sprite(slot).velocity_z().wrapping_sub(1);
                self.game.set_sprite_velocity_z(slot, z_velocity);
                if (z_velocity.wrapping_sub(0xf1) as i8) < 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                }
            }
            1 => {
                let z_velocity = self.game.sprite(slot).velocity_z().wrapping_add(2);
                self.game.set_sprite_velocity_z(slot, z_velocity);
                if (z_velocity.wrapping_sub(0x10) as i8) >= 0 {
                    self.game.set_sprite_ai_state(slot, 0);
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
        if delay == 0 && (k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 != 0 {
            return;
        }
        if delay != 0 && delay & 1 != 0 {
            return;
        }
        let (mut tx, mut ty) = self.aim_signed(k, 16);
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
            self.game.set_sprite_velocity_z(k, 16);
        }
        self.move_xy(k);
        self.check_tile_collision2(k);
        self.bounce_off_wall(k);
        self.check_damage_to_and_from_link(k);
    }

    /// Drifts, and crackles with lightning.
    pub fn jellyfish(&mut self, k: usize, splits: &mut impl FnMut(&mut Self, usize)) {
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
        if !recoil_from_split && self.game.sprite(k).ai_state() == 2 {
            self.game.set_sprite_ignore_projectile(k, 2);
            self.game.set_sprite_velocity_x(
                k,
                [8u8, 248][usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1)],
            );
            self.move_x(k);
            if self.game.sprite(k).main_delay() == 0 {
                splits(self, k);
                self.game.set_sprite_state(k, 0);
            }
            return;
        }
        if !recoil_from_split {
            self.check_damage_to_and_from_link(k);
        }
        if !recoil_from_split && (k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 15 == 0 {
            let a = self.game.sprite(k).scratch_a().wrapping_add(
                if self.game.sprite(k).scratch_b() & 1 != 0 {
                    255
                } else {
                    1
                },
            );
            self.game.set_sprite_scratch_a(k, a);
            if self.random() & 3 == 0 {
                self.game
                    .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
            }
        }
        if !recoil_from_split {
            let i = usize::from(self.game.sprite(k).scratch_a() & 15);
            self.game.set_sprite_velocity_x(k, XV[i] as u8);
            self.game.set_sprite_velocity_y(k, YV[i] as u8);
        }
        if recoil_from_split
            || ((k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 3)
                | self.game.sprite(k).main_delay()
                == 0
        {
            if self.game.sprite(k).wall_collision() == 0 {
                self.move_xy(k);
            }
            self.check_tile_collision2(k);
        }
        let c = usize::from(self.game.sprite(k).scratch_c());
        self.game
            .set_sprite_graphics(k, (self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1) + G[c]);
        if self.game.sprite(k).ai_state() != 0 {
            if self.game.sprite(k).main_delay() != 0 {
                self.game
                    .set_sprite_graphics(k, (self.game.get_u8(at::FRAME_COUNTER) >> 1 & 2) + G[c]);
                return;
            }
            self.game.set_sprite_ai_state(k, 0);
        } else if self.game.sprite(k).aux1_delay() != 0 {
            return;
        } else if self.random() & 1 == 0 {
            self.game.set_sprite_main_delay(k, 128);
            self.game.set_sprite_ai_state(k, 1);
            return;
        }
        let d = (self.random() & 63).wrapping_add(128);
        self.game.set_sprite_aux1_delay(k, d);
    }

    /// Circles its ruler, then flies at the hero.
    pub fn fire_bat(
        &mut self,
        k: usize,
        circles_ruler: &mut impl FnMut(&mut Self, usize),
        flaps: &mut impl FnMut(&mut Self, usize),
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        let _ = self.check_damage_to_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                circles_ruler(self, k);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                } else {
                    self.game.set_sprite_graphics(k, d >> 2 & 1);
                }
            }
            1 => {
                circles_ruler(self, k);
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s >> 2 & 1);
            }
            2 => {
                self.move_xy(k);
                self.game.set_sprite_deflection_bits(k, 64);
                let a = self.game.sprite(k).aux1_delay();
                if a == 0 {
                    let d = self.game.sprite(k).main_delay();
                    if d == 0 {
                        flaps(self, k);
                        flaps(self, k);
                    } else {
                        let mut t = d.wrapping_sub(1);
                        if t == 0 {
                            t = 35;
                            self.game.set_sprite_aux1_delay(k, t);
                        }
                        self.game.set_sprite_graphics(k, t >> 2 & 1);
                    }
                } else if a == 1 {
                    self.apply_speed_towards_link(k, 48);
                    self.sfx3(k, 0x1e);
                    flaps(self, k);
                    flaps(self, k);
                } else {
                    const G: [u8; 9] = [4, 4, 4, 3, 3, 3, 2, 2, 2];
                    self.game.set_sprite_graphics(k, G[(a >> 2) as usize]);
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
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_main_delay(k, 3);
            if !finds_another(self) {
                self.game.set_sprite_state(k, 6);
                self.game.set_sprite_hit_timer(k, 0);
                self.game.set_sprite_main_delay(k, 15);
                return;
            }
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if (k as u8 ^ self.game.get_u8(at::FRAME_COUNTER)) & 15 == 0 {
            let (tx, ty) = self.aim_signed(k, 4);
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
        const GRAPHICS: [u8; 4] = [1, 2, 3, 2];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xy(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                let timer = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, timer);
                if timer == 160 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.sfx3(k, 0x1e);
                    self.game.set_sprite_main_delay(k, 16);
                }
            }
            1 => {
                let frame = self.game.get_u8(at::FRAME_COUNTER);
                self.game
                    .set_sprite_graphics(k, GRAPHICS[usize::from((frame >> 1) & 3)]);
                if self.game.sprite(k).main_delay() != 0 {
                    self.game
                        .set_sprite_z(k, self.game.sprite(k).z().wrapping_add(1));
                    return;
                }
                if (k as u8 ^ frame) & 1 != 0 {
                    return;
                }
                let (x_velocity, y_velocity, x_difference, y_difference) =
                    aims(self, k, (k as u8 & 0x0f) + 24);
                self.game
                    .set_sprite_velocity_x(k, y_velocity.wrapping_neg() as u8);
                self.game.set_sprite_velocity_y(k, x_velocity as u8);
                if (x_difference.wrapping_add(0x28) as u8) < 0x50
                    && (y_difference.wrapping_add(0x28) as u8) < 0x50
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
        let (c, d) = self.aim_at(k, (x, y), 80);
        self.game.set_sprite_velocity_x(k, d.wrapping_sub(a));
        self.game
            .set_sprite_velocity_y(k, (0u8).wrapping_sub(c).wrapping_sub(b));
        flies(self, k);
    }

    /// A head that has left its body, and spits.
    pub fn flying_head(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize, u8) -> Option<usize>,
    ) {
        const XL: [u8; 2] = [0x98, 0x58];
        const YL: [u8; 2] = [0xb0, 0x50];
        const YV: [u8; 2] = [24, (-24i8) as u8];
        const XV: [u8; 2] = [32, (-32i8) as u8];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() == 14 {
            self.game.set_sprite_scratch_f(k, 8);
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
                self.game.sprite(k).head_direction().wrapping_add(1) & 15,
            );
        }
        if self.game.sprite(k).main_delay() != 0 {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if let Some(j) = spits(self, k, 0x1f) {
            let z = self.game.sprite(k).subpixel_z().wrapping_sub(1);
            self.game.set_sprite_subpixel_z(k, z);
            if (z as i8) < 0 {
                self.game.set_sprite_subpixel_z(k, 4);
                let (x, y) = self.aim(k, 32);
                self.game.set_sprite_velocity_x(j, x);
                self.game.set_sprite_velocity_y(j, y);
            }
        }
        let j = (self.game.sprite(k).scratch_g() & 1) as usize;
        let x = self.game.sprite(k).velocity_x();
        if x != XV[j] {
            self.game
                .set_sprite_velocity_x(k, x.wrapping_add(if j != 0 { 255 } else { 1 }));
        }
        if self.game.sprite(k).x_low() & !1 == XL[j] {
            self.game
                .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
        }
        let j = (self.game.sprite(k).animation_clock() & 1) as usize;
        let y = self.game.sprite(k).velocity_y();
        if y != YV[j] {
            self.game
                .set_sprite_velocity_y(k, y.wrapping_add(if j != 0 { 255 } else { 1 }));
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
        spawns: &mut impl FnMut(&mut Self, usize, u8) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).ai_state() == 0 {
            glitters(self, k);
            self.game.set_sprite_scratch_a(k, 1);
            let (_, dx, dy) = self.direction_and_deltas(k);
            if dx.wrapping_add(0x30) < 0x60 && dy.wrapping_add(0x30) < 0x60 {
                self.link_cancel_dash();
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x15a);
                self.show_message_minimal();
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                if let Some(j) = spawns(self, k, 0xc8) {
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
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_a() != 0 {
            let y = self
                .sprite_y(k)
                .wrapping_sub(self.game.sprite(k).z() as u16)
                .wrapping_add(3);
            self.game.set_u16(at::LINK_X_COORD, self.sprite_x(k));
            self.game.set_u16(at::LINK_Y_COORD, y);
            self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
            self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 1);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, 0);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, 0);
            self.game.set_u8(at::LINK_Y_VEL, 0);
            self.game.set_u8(at::LINK_X_VEL, 0);
            if y.wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y))
                .wrapping_sub(16)
                >= 0x100
            {
                self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                self.game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
                carries_off(self);
                wakes_hero(self);
                return;
            }
        } else {
            self.check_damage_from_link(k);
        }
        match self.game.sprite(k).ai_state() {
            0 => {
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
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_z(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                    self.game.set_sprite_main_delay(k, 63);
                }
            }
            1 => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                }
                self.game
                    .set_sprite_graphics(k, if t & 0x20 != 0 { 0 } else { 1 });
                if self.check_damage_to_link(k) {
                    self.game.set_sprite_scratch_a(k, 1);
                    self.game.set_sprite_flags3(k, 64);
                    self.sfx3(k, 0x2a);
                }
            }
            2 => {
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
                let z = self.game.sprite(k).z();
                if ((old ^ z) as i8) < 0 && (z as i8) >= 0 {
                    self.game.set_sprite_state(k, 0);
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
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        if self.game.sprite(k).head_direction() != 0 {
            glitters(self, k);
        }
        buzzes(self, k);
        self.move_xy(k);
        let f = (k as u8) ^ self.game.get_u8(at::FRAME_COUNTER);
        self.game.set_sprite_graphics(k, f >> 1 & 1);
        if self.game.sprite(k).aux4_delay() == 0 {
            self.check_damage_to_link(k);
            if self.check_damage_from_link(k) & 2 != 0 {
                self.show_message(0xc8);
                self.game.set_sprite_ai_state(k, 2);
                return;
            }
        }
        if self.game.get_u8(at::FRAME_COUNTER) == 0 && self.game.sprite(k).scratch_a() != 16 {
            self.game
                .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_sub(8));
        }
        if self.game.sprite(k).main_delay() == 0 {
            let x = self
                .game
                .get_u16(at::LINK_X_COORD)
                .wrapping_add((self.random() & 3) as u16 * 5);
            let y = self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_add((self.random() & 3) as u16 * 5);
            let (xv, yv) = self.aim_at_signed(k, x, y, 20);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, yv);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, xv);
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !0x40 | if xv < 0 { 0 } else { 0x40 },
            );
            self.game
                .set_sprite_main_delay(k, (k as u8).wrapping_add(self.game.sprite(k).scratch_a()));
        }
    }

    /// The core of someone, thrown ahead. It can be hurt, and spins until they fetch it.
    pub fn thrown_core(&mut self, k: usize) {
        const OF: [u8; 4] = [0, 0x40, 0xc0, 0x80];
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & 0x3f) | OF[(s >> 2 & 3) as usize],
        );
        if self.game.sprite(k).main_delay() != 0 {
            self.move_xy(k);
            let _ = self.bounce_from_tile_collision(k);
        }
    }

    /// Throws its core ahead and flies after it. The slot of the core is in its head direction.
    pub fn core_thrower(&mut self, k: usize, throws: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_animation_clock(k, self.game.sprite(k).animation_clock().wrapping_add(1));
        let j = self.game.sprite(k).head_direction() as usize;
        if self.game.sprite(j).state() == 6 {
            self.game.set_sprite_state(k, self.game.sprite(j).state());
            self.game
                .set_sprite_main_delay(k, self.game.sprite(j).main_delay());
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(4));
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.get_u8(at::FRAME_COUNTER) >> 3 & 3);
        if self.game.get_u8(at::FRAME_COUNTER) & 63 == 0 {
            let r = self.is_right_of_link(k);
            self.game.set_sprite_scratch_d(k, r << 2);
        }
        let _ = self.check_damage_to_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 48);
                    self.game
                        .set_sprite_scratch_a(k, self.game.sprite(k).scratch_a().wrapping_add(1));
                    throws(self, k);
                } else if delay == 32 {
                    self.game.set_sprite_aux1_delay(k, 32);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                }
            }
            2 => {
                if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 {
                    let x = self.sprite_x(j);
                    let y = self.sprite_y(j);
                    if self
                        .game
                        .get_u16(at::CUR_SPRITE_X)
                        .wrapping_sub(x)
                        .wrapping_add(2)
                        < 4
                        && self
                            .game
                            .get_u16(at::CUR_SPRITE_Y)
                            .wrapping_sub(y)
                            .wrapping_add(2)
                            < 4
                    {
                        self.game.set_sprite_state(j, 0);
                        self.game.set_sprite_scratch_a(k, 0);
                        self.game.set_sprite_ai_state(k, 0);
                        self.game
                            .set_sprite_scratch_g(k, self.game.sprite(j).health());
                        let d = (self.random() & 31) + 32;
                        self.game.set_sprite_main_delay(k, d);
                        return;
                    }
                    let (xv, yv) = self.aim_at(k, (x, y), 16);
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
            self.game.set_sprite_main_delay(k, 19);
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(1));
            self.sfx2(k, 0xc);
        }
    }

    /// The cloud of a bomb, which hurts whoever comes close.
    pub fn bomb_cloud(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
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
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        if self.game.sprite(k).aux1_delay() == 8 {
            drops(self, k);
        }
        self.check_damage_to_and_from_link(k);
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            let j = self.game.sprite(k).scratch_g() & 1;
            let z = self
                .game
                .sprite(k)
                .velocity_z()
                .wrapping_add(if j != 0 { 255 } else { 1 });
            self.game.set_sprite_velocity_z(k, z);
            if z == if j != 0 { 248 } else { 8 } {
                self.game
                    .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
            }
        }
        self.move_z(k);
        // The height counts too, as it does for everyone else.
        let (_, dx, dy) = self.direction_and_deltas(k);
        if dx.wrapping_add(40) < 80
            && dy.wrapping_add(40) < 80
            && self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) != 0x80
            && (self.game.get_u8(at::LINK_IS_RUNNING) != 0
                || (self.game.get_u8(at::BUTTON_B_FRAMES).wrapping_sub(9) as i8) < 0)
        {
            let (x, y) = self.aim(k, 0x30);
            self.game.set_sprite_velocity_x(k, 0u8.wrapping_sub(x));
            self.game.set_sprite_velocity_y(k, 0u8.wrapping_sub(y));
            self.game.set_sprite_main_delay(k, 8);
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
            let i = if b == 3 {
                self.game.set_sprite_scratch_b(k, 0);
                self.game.set_sprite_main_delay(k, 48);
                T[self.direction_to_face_link(k) as usize]
            } else {
                let r = self.random();
                self.game.set_sprite_main_delay(k, (r & 0x1f) | 0x20);
                r & 7
            };
            self.game.set_sprite_velocity_x(k, XV[i as usize] as u8);
            self.game.set_sprite_velocity_y(k, YV[i as usize] as u8);
        } else if state == 1 {
            if self.game.sprite(k).main_delay() == 0 {
                set_dir = false;
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_main_delay(k, 10);
                if has_bombs {
                    self.game.set_sprite_aux1_delay(k, 16);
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
            self.game.set_sprite_graphics(k, d << 1 | (s >> 3 & 1));
        }
    }
}
