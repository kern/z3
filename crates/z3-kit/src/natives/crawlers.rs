use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks slowly up and down, and fast to the sides.
    pub fn crab(&mut self, slot: usize) {
        const X_VELOCITY: [i8; 4] = [28, -28, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 12, -12];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        if self.check_tile_collision(slot) != 0 || self.game.sprite(slot).main_delay() == 0 {
            let delay = (self.random() & 63).wrapping_add(32);
            self.game.set_sprite_main_delay(slot, delay);
            self.game.set_sprite_scratch_d(slot, delay & 3);
        }
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[direction & 3]);
        self.game
            .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[direction & 3]);
        let animation = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, animation);
        self.game
            .set_sprite_graphics(slot, animation >> if direction < 2 { 1 } else { 3 } & 1);
    }

    /// Scurries, and stops to look around.
    pub fn rat(&mut self, slot: usize) {
        const IDLE: [u8; 8] = [10, 11, 6, 7, 2, 3, 14, 15];
        const WALK: [u8; 8] = [8, 9, 4, 5, 0, 1, 12, 13];
        const X_VELOCITY: [i8; 4] = [24, -24, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 24, -24];
        const BOUNCE: [u8; 4] = [2, 3, 1, 0];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        let _ = self.check_tile_collision(slot);
        if self.game.sprite(slot).ai_state() != 0 {
            if self.game.sprite(slot).main_delay() == 0 {
                if self.game.get_u8(at::IS_IN_DARK_WORLD) == 0 {
                    self.sfx3(slot, 0x17);
                }
                self.game.set_sprite_ai_state(slot, 0);
                self.game.set_sprite_main_delay(slot, 80);
            }
            let mut direction = usize::from(self.game.sprite(slot).scratch_d());
            if self.game.sprite(slot).wall_collision() != 0 {
                direction = usize::from(BOUNCE[direction]);
                self.game.set_sprite_scratch_d(slot, direction as u8);
            }
            self.game
                .set_sprite_signed_field(slot, SpriteField::VelocityX, X_VELOCITY[direction]);
            self.game
                .set_sprite_signed_field(slot, SpriteField::VelocityY, Y_VELOCITY[direction]);
            let frame = usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1);
            self.game
                .set_sprite_scratch_a(slot, WALK[direction * 2 + frame]);
        } else {
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
            if self.game.sprite(slot).main_delay() == 0 {
                let random = self.random();
                self.game.set_sprite_scratch_d(slot, random & 3);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_main_delay(slot, (random & 0x7f).wrapping_add(0x40));
            }
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            let frame = usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1);
            self.game
                .set_sprite_scratch_a(slot, IDLE[direction * 2 + frame]);
        }
    }

    /// Winds about, and darts at a hero in its line.
    pub fn snake(&mut self, slot: usize) {
        const ANIMATION: [u8; 8] = [4, 5, 2, 3, 0, 1, 6, 7];
        const X_VELOCITY: [i8; 8] = [8, -8, 0, 0, 16, -16, 0, 0];
        const Y_VELOCITY: [i8; 8] = [0, 0, 8, -8, 0, 0, 16, -16];
        const BOUNCE: [u8; 4] = [2, 3, 1, 0];
        if self.return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).scratch_e() != 0 {
            let cel = z3_engine::cel::current_index(self.game);
            let mut entry = z3_engine::cel::read(self.game, cel);
            entry.flags |= 0x30;
            z3_engine::cel::write(self.game, cel, entry);
            let old_z = self.game.sprite(slot).z();
            self.move_z(slot);
            let z_velocity = self.game.sprite(slot).velocity_z();
            if (z_velocity.wrapping_sub(0xc0) as i8) >= 0 {
                self.game
                    .set_sprite_velocity_z(slot, z_velocity.wrapping_sub(2));
            }
            let z = self.game.sprite(slot).z();
            if (old_z ^ z) as i8 >= 0 || (z as i8) >= 0 {
                return;
            }
            self.game.set_sprite_z(slot, 0);
            self.game.set_sprite_velocity_z(slot, 0);
            self.game.set_sprite_scratch_e(slot, 0);
            self.game
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x10);
            return;
        }
        self.game.set_sprite_flags2(slot, 0);
        if self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        let _ = self.check_tile_collision(slot);
        if self.game.sprite(slot).ai_state() != 0 {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_ai_state(slot, 0);
                self.game.set_sprite_main_delay(slot, 32);
            }
            let mut direction = usize::from(self.game.sprite(slot).scratch_d());
            if self.game.sprite(slot).wall_collision() != 0 {
                direction = usize::from(BOUNCE[direction]);
                self.game.set_sprite_scratch_d(slot, direction as u8);
            }
            let velocity_index = direction + usize::from(self.game.sprite(slot).scratch_g());
            self.game.set_sprite_signed_field(
                slot,
                SpriteField::VelocityX,
                X_VELOCITY[velocity_index],
            );
            self.game.set_sprite_signed_field(
                slot,
                SpriteField::VelocityY,
                Y_VELOCITY[velocity_index],
            );
            let mut frame = self.game.get_u8(at::FRAME_COUNTER);
            if velocity_index < 4 {
                frame >>= 1;
            }
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            self.game
                .set_sprite_scratch_a(slot, ANIMATION[direction * 2 + usize::from(frame >> 1 & 1)]);
        } else {
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_scratch_g(slot, 0);
                let random = self.random();
                self.game.set_sprite_scratch_d(slot, random & 3);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_main_delay(slot, (random & 0x7f).wrapping_add(0x40));
                let (direction, x_difference, y_difference) = self.direction_and_deltas(slot);
                if y_difference.wrapping_add(0x10) < 0x20 || x_difference.wrapping_add(0x18) < 0x20
                {
                    self.game.set_sprite_scratch_g(slot, 4);
                    self.game.set_sprite_scratch_d(slot, direction);
                }
            }
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            self.game.set_sprite_scratch_a(
                slot,
                ANIMATION
                    [direction * 2 + usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1)],
            );
        }
    }

    /// Turns over a floor that pulls it, always towards the hero.
    pub fn beetle(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let wall = self.game.sprite(k).wall_collision();
        if wall & 15 != 0 {
            if wall & 3 != 0 {
                self.game.set_sprite_velocity_x(k, 0);
            }
            self.game.set_sprite_velocity_y(k, 0);
        } else {
            self.move_xy(k);
        }
        self.check_tile_collision(k);
        let frame = self.game.get_u8(at::FRAME_COUNTER);
        if ((k as u8) ^ frame) & 31 == 0 {
            let (x_velocity, y_velocity) = self.aim(k, self.game.sprite(k).scratch_a());
            self.game.set_sprite_scratch_b(k, y_velocity);
            self.game.set_sprite_scratch_c(k, x_velocity);
        }
        if ((k as u8) ^ frame) & self.game.sprite(k).ai_state() != 0 {
            return;
        }
        let y = self.game.sprite(k).velocity_y();
        let target_y = self.game.sprite(k).scratch_b();
        let y_step = if (y.wrapping_sub(target_y) as i8) < 0 {
            1
        } else {
            0xff
        };
        self.game.set_sprite_velocity_y(k, y.wrapping_add(y_step));
        let x = self.game.sprite(k).velocity_x();
        let target_x = self.game.sprite(k).scratch_c();
        let x_step = if (x.wrapping_sub(target_x) as i8) < 0 {
            1
        } else {
            0xff
        };
        self.game.set_sprite_velocity_x(k, x.wrapping_add(x_step));
    }

    /// A chain of parts that winds about and bounces.
    pub fn worm(&mut self, k: usize, bounces: &mut impl FnMut(&mut Self, usize)) {
        const X_VELOCITY: [i8; 16] = [
            24, 22, 17, 9, 0, -9, -17, -22, -24, -22, -17, -9, 0, 9, 17, 22,
        ];
        const Y_VELOCITY: [i8; 16] = [
            0, 9, 17, 22, 24, 22, 17, 9, 0, -9, -17, -22, -24, -22, -17, -9,
        ];
        const NEXT_DIRECTION: [u8; 16] = [8, 9, 10, 11, 12, 13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 7];
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_f() != 0 {
            bounces(self, k);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        let direction = usize::from(self.game.sprite(k).scratch_d());
        self.game
            .set_sprite_velocity_x(k, X_VELOCITY[direction] as u8);
        self.game
            .set_sprite_velocity_y(k, Y_VELOCITY[direction] as u8);
        self.move_xy(k);
        if self.check_tile_collision(k) != 0 {
            if self.random() & 1 != 0 {
                self.game.set_sprite_head_direction(
                    k,
                    (self.game.sprite(k).head_direction() as i8).wrapping_neg() as u8,
                );
            }
            self.game.set_sprite_scratch_d(k, NEXT_DIRECTION[direction]);
        }
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                let g = self.game.sprite(k).scratch_g().wrapping_add(1);
                if g == 6 {
                    self.game.set_sprite_scratch_g(k, 0);
                    self.game.set_sprite_ai_state(k, 2);
                } else {
                    self.game.set_sprite_scratch_g(k, g);
                    self.game.set_sprite_ai_state(k, 1);
                }
                let head = (self.random() & 2).wrapping_sub(1);
                self.game.set_sprite_head_direction(k, head);
                let delay = (self.random() & 0x1f).wrapping_add(0x20);
                self.game.set_sprite_main_delay(k, delay);
            }
            1 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let next_delay = (self.random() & 15).wrapping_add(8);
                    self.game.set_sprite_main_delay(k, next_delay);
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
            2 if ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 3 == 0 => {
                self.apply_speed_towards_link(k, 31);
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
                        self.game.sprite(k).scratch_d().wrapping_add(step) & 0x0f,
                    );
                }
            }
            _ => {}
        }
    }

    /// Comes out of the ground near the hero, and goes down again.
    pub fn digger(&mut self, k: usize) {
        const EMERGE: [u8; 16] = [10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 1, 2, 1, 0, 0];
        const ATTACK: [u8; 4] = [9, 10, 11, 12];
        const SPEED: [u8; 2] = [12, 8];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let delay = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 127);
                } else {
                    self.apply_speed_towards_link(k, 16);
                    self.move_xy(k);
                    self.check_tile_collision2(k);
                }
            }
            1 => {
                let delay = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    let d = (self.random() & 63).wrapping_add(160);
                    self.game.set_sprite_main_delay(k, d);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, EMERGE[usize::from(delay >> 3)]);
                }
            }
            2 => {
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.digger_rests(k);
                } else {
                    let subtype = self.game.sprite(k).subtype2();
                    if subtype & 7 == 0 {
                        self.apply_speed_towards_link(
                            k,
                            SPEED[usize::from(self.game.sprite(k).scratch_a())],
                        );
                    }
                    self.move_xy(k);
                    if self.check_tile_collision(k) != 0 {
                        self.digger_rests(k);
                    } else {
                        let next = subtype.wrapping_add(1);
                        self.game.set_sprite_subtype2(k, next);
                        self.game
                            .set_sprite_graphics(k, ATTACK[usize::from((next >> 2) & 3)]);
                    }
                }
            }
            3 => {
                let delay = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    let d = (self.random() & 31).wrapping_add(64);
                    self.game.set_sprite_main_delay(k, d);
                } else {
                    self.game
                        .set_sprite_graphics(k, EMERGE[usize::from((delay >> 3) ^ 15)]);
                }
            }
            _ => {}
        }
    }

    /// Rises from the sand, follows, and sinks.
    pub fn sandman(&mut self, slot: usize) {
        const EMERGE_GRAPHICS: [u8; 8] = [3, 2, 0, 0, 0, 0, 0, 0];
        const PURSUE_GRAPHICS: [u8; 2] = [4, 5];
        const SUBMERGE_GRAPHICS: [u8; 5] = [0, 1, 2, 3, 3];
        let state = self.game.sprite(slot).ai_state();
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.game.set_sprite_ignore_projectile(slot, 1);
        match state {
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game
                        .set_sprite_x_low(slot, self.game.sprite(slot).scratch_a());
                    self.game
                        .set_sprite_x_high(slot, self.game.sprite(slot).scratch_b());
                    self.game
                        .set_sprite_y_low(slot, self.game.sprite(slot).scratch_c());
                    self.game
                        .set_sprite_y_high(slot, self.game.sprite(slot).head_direction());
                    self.game.set_sprite_ai_state(slot, 1);
                }
            }
            1 => {
                if (((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 7) == 0
                    && self
                        .game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                        .wrapping_add(0x30)
                        < 0x60
                    && self
                        .game
                        .get_u16(at::LINK_Y_COORD)
                        .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                        .wrapping_add(0x30)
                        < 0x60
                {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 31);
                }
            }
            2 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_main_delay(slot, 96);
                    self.apply_speed_towards_link(slot, 16);
                } else {
                    self.game
                        .set_sprite_graphics(slot, EMERGE_GRAPHICS[usize::from(delay >> 2)]);
                }
            }
            3 => {
                self.game.set_sprite_ignore_projectile(slot, 0);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 8);
                } else {
                    self.game
                        .set_sprite_graphics(slot, PURSUE_GRAPHICS[usize::from(delay >> 2 & 1)]);
                    self.check_damage_to_and_from_link(slot);
                    self.move_xy(slot);
                }
            }
            4 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
                    self.game.set_sprite_main_delay(slot, 16);
                } else {
                    self.game
                        .set_sprite_graphics(slot, SUBMERGE_GRAPHICS[usize::from(delay >> 1)]);
                }
            }
            _ => {}
        }
    }

    /// Bubbles up and drifts.
    pub fn tentacles(&mut self, slot: usize) {
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        self.game.set_sprite_scratch_a(slot, phase >> 4 & 3);
        self.check_damage_to_and_from_link(slot);
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                    self.game.set_sprite_main_delay(slot, 105);
                }
            }
            1 => {
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                if self.game.sprite(slot).main_delay() == 0 {
                    let random = self.random();
                    self.game
                        .set_sprite_main_delay(slot, (random & 63).wrapping_add(128));
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    let angle = usize::from(self.random() & 15);
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityX,
                        super::RING_X[angle].wrapping_shl(2),
                    );
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityY,
                        super::RING_Y[angle].wrapping_shl(2),
                    );
                }
            }
            2 => {
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                if self.game.sprite(slot).main_delay() != 0 {
                    if (((slot as u8) ^ self.game.get_u8(at::FRAME_COUNTER))
                        & self.game.sprite(slot).scratch_b())
                        != 0
                    {
                        let _ = self.check_tile_collision(slot);
                        return;
                    }
                    self.move_xy(slot);
                    if self.game.sprite(slot).wall_collision() == 0 {
                        let _ = self.check_tile_collision(slot);
                        return;
                    }
                }
                self.game.set_sprite_ai_state(slot, 0);
                self.game.set_sprite_main_delay(slot, 80);
            }
            _ => {}
        }
    }

    /// Creeps about and leaves bombs.
    pub fn slug(&mut self, k: usize, drops: &mut impl FnMut(&mut Self, usize)) {
        const VELOCITY: [i8; 6] = [16, -16, 0, 0, 16, -16];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        match self.game.sprite(k).ai_state() {
            0 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let delay = (self.random() & 31).wrapping_add(32);
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, delay);
                    self.slug_goes(k, delay & 3, &VELOCITY);
                } else if delay == 16 && self.random() & 1 == 0 {
                    drops(self, k);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 32);
                }
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    let direction = self.game.sprite(k).scratch_d() ^ 1;
                    self.slug_goes(k, direction, &VELOCITY);
                }
            }
            _ => {}
        }
    }

    /// A rock on legs that must be lifted or broken.
    pub fn skull(&mut self, k: usize, stops_dash: &mut impl FnMut(&mut Self, usize)) {
        const GFX: [u8; 5] = [2, 2, 1, 0, 1];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_ignore_projectile(k, 1);
                if self.check_damage_same_layer(k) {
                    self.nullify_hookshot_drag();
                    stops_dash(self, k);
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_main_delay(k, 64);
                        self.sfx2(k, 0x22);
                    }
                }
                let delay = self.game.sprite(k).main_delay();
                if delay != 0 {
                    if delay.wrapping_sub(1) != 0 {
                        self.game
                            .set_sprite_hit_timer(k, delay.wrapping_sub(1) | 64);
                    } else {
                        self.game.set_sprite_ignore_projectile(k, 0);
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_hit_timer(k, 0);
                        self.game
                            .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                        self.game
                            .set_sprite_flags2(k, self.game.sprite(k).flags2() & !0x80);
                    }
                }
            }
            1 => {
                self.check_damage_to_and_from_link(k);
                self.move_xyz(k);
                self.check_tile_collision(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_velocity_z(k, 16);
                    self.apply_speed_towards_link(k, 12);
                }
                if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
                    let mut s = self.game.sprite(k).subtype2().wrapping_add(1);
                    if s == 5 {
                        s = 0;
                    }
                    self.game.set_sprite_subtype2(k, s);
                }
                self.game
                    .set_sprite_graphics(k, GFX[usize::from(self.game.sprite(k).subtype2())]);
            }
            _ => {}
        }
    }

    /// Walks only while nobody looks.
    pub fn shy_skull(&mut self, k: usize) {
        const FACE: [u8; 4] = [4, 6, 0, 2];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let d = self.direction_to_face_link(k) as usize;
        if FACE[d] != self.game.get_u8(at::LINK_DIRECTION_FACING) {
            self.game.set_sprite_scratch_a(k, 0);
            if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0 {
                let v = self.game.sprite(k).scratch_b();
                if v != 4 {
                    self.game.set_sprite_scratch_b(k, v + 1)
                }
                self.apply_speed_towards_link(k, v);
                let right = u8::from(
                    self.game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_sub(self.sprite_x(k))
                        & 0x8000
                        != 0,
                );
                self.game.set_sprite_scratch_d(k, right)
            }
        } else {
            self.game.set_sprite_scratch_a(k, 1);
            if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 15 == 0 {
                let v = self.game.sprite(k).scratch_b();
                if v != 0 {
                    self.game.set_sprite_scratch_b(k, v - 1)
                }
                self.apply_speed_towards_link(k, v);
                let right = u8::from(
                    self.game
                        .get_u16(at::LINK_X_COORD)
                        .wrapping_sub(self.sprite_x(k))
                        & 0x8000
                        != 0,
                );
                self.game.set_sprite_scratch_d(k, right)
            }
        }
        self.move_xy(k);
    }

    /// One way of a [`Self::slug`].
    pub fn slug_goes(&mut self, k: usize, direction: u8, velocity: &[i8; 6]) {
        self.game.set_sprite_scratch_d(k, direction);
        let j = usize::from(direction);
        self.game.set_sprite_velocity_x(k, velocity[j] as u8);
        self.game.set_sprite_velocity_y(k, velocity[j + 2] as u8);
    }

    /// How a [`Self::digger`] waits below.
    pub fn digger_rests(&mut self, k: usize) {
        self.game
            .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
        self.game.set_sprite_main_delay(k, 127);
    }

    /// Fast and hard, until a hammer turns it on its back.
    pub fn turtle(&mut self, k: usize, is_hammered: &mut impl FnMut(&mut Self, usize)) {
        const X: [i8; 8] = [8, -8, 0, 0, 12, -12, 0, 0];
        const Y: [i8; 8] = [0, 0, 8, -8, 0, 0, 12, -12];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        if self.game.sprite(k).aux2_delay() == 0 {
            self.check_damage_from_link(k);
        }
        is_hammered(self, k);
        self.move_xyz(k);
        if self.game.sprite(k).scratch_b() == 0 {
            if self.game.sprite(k).aux4_delay() == 0 {
                let t = (self.random() & 31) + 32;
                self.game.set_sprite_aux4_delay(k, t);
                let d = self.direction_to_face_link(k);
                self.game.set_sprite_scratch_d(k, d);
            }
            let j = (self.game.sprite(k).scratch_d() + self.game.sprite(k).scratch_g()) as usize;
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j]);
            let z = self
                .game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, z);
            if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                self.game.set_sprite_z(k, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
            }
            let shift = if self.game.sprite(k).scratch_g() != 0 {
                2
            } else {
                3
            };
            self.game
                .set_sprite_graphics(k, self.game.get_u8(at::FRAME_COUNTER) >> shift & 1);
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() | 64);
            self.game.set_sprite_deflection_bits(k, 4);
            self.check_damage_to_link(k);
        } else if self.game.sprite(k).scratch_b() == 1 {
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() & 191);
            self.game.set_sprite_deflection_bits(k, 0);
            let t = self.game.sprite(k).aux4_delay();
            if t == 0 {
                self.game.set_sprite_scratch_b(k, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                self.game.set_sprite_aux4_delay(k, 64);
                return;
            }
            let zv = self
                .game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2);
            self.game
                .set_sprite_signed_field(k, SpriteField::VelocityZ, zv);
            if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                self.game.set_sprite_z(k, 0);
                let q = (zv.wrapping_neg() as u8) >> 1;
                self.game
                    .set_sprite_velocity_z(k, if q < 9 { 0 } else { q });
                let x = self.game.sprite(k).signed_field(SpriteField::VelocityX) >> 1;
                let y = self.game.sprite(k).signed_field(SpriteField::VelocityY) >> 1;
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    if x == -1 { 0 } else { x },
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    if y == -1 { 0 } else { y },
                );
            }
            if t < 64 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    [8, -8][(t >> 1 & 1) as usize],
                );
                self.game
                    .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
            }
            self.game.set_sprite_graphics(k, 2);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !0x40 | [0, 0x40][(s >> 3 & 1) as usize],
            );
        }
    }

    /// Winds around and leaves fire behind.
    pub fn fire_snake(&mut self, k: usize, leaves_fire: &mut impl FnMut(&mut Self, usize)) {
        const FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];
        const X: [i8; 4] = [24, -24, 0, 0];
        const Y: [i8; 4] = [0, 0, 24, -24];
        const DIR: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_cel_flags(
            k,
            self.game.sprite(k).cel_flags() & 0x3f
                | FLAGS[(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 3) as usize],
        );
        if self.game.sprite(k).scratch_a() != 0 {
            let d = self.game.sprite(k).main_delay();
            self.game.set_sprite_ignore_projectile(k, d);
            if d == 0 {
                self.game.set_sprite_state(k, 0)
            }
            return;
        }
        self.check_damage_to_and_from_link(k);
        leaves_fire(self, k);
        if self.game.sprite(k).wall_collision() == 0 {
            self.move_xy(k)
        }
        if self.check_tile_collision(k) != 0 {
            let d = self.game.sprite(k).scratch_d() as usize;
            let random_bit = (self.random() & 1) as usize;
            self.game.set_sprite_scratch_d(k, DIR[d * 2 + random_bit])
        }
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityX, X[d]);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityY, Y[d]);
    }

    /// Peers out of the sand and spits.
    pub fn sand_dweller(&mut self, slot: usize, spits: &mut impl FnMut(&mut Self, usize)) {
        const EMERGE_GRAPHICS: [u8; 2] = [1, 0];
        const SUBMERGE_GRAPHICS: [u8; 2] = [0, 1];
        if self.return_if_inactive(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            0 => {
                let delay = self.game.sprite(slot).main_delay();
                self.game.set_sprite_ignore_projectile(slot, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, 31);
                }
            }
            1 => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, 128);
                } else {
                    self.game
                        .set_sprite_graphics(slot, EMERGE_GRAPHICS[usize::from(delay >> 4)]);
                }
            }
            2 => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, 31);
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                } else {
                    if delay & 31
                        | self.game.sprite(slot).scratch_g()
                        | self.game.get_u8(at::SUBMODULE_INDEX)
                        | self.game.sprite(slot).pause()
                        | self.game.get_u8(at::FLAG_UNK1)
                        == 0
                    {
                        spits(self, slot);
                    }
                    let subtype = self.game.sprite(slot).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(slot, subtype);
                    self.game.set_sprite_graphics(slot, (subtype >> 3 & 1) + 2);
                }
            }
            3 => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
                    self.game.set_sprite_main_delay(slot, 223);
                } else {
                    self.game
                        .set_sprite_graphics(slot, SUBMERGE_GRAPHICS[usize::from(delay >> 4)]);
                }
            }
            _ => {}
        }
    }

    /// Hides under a bush until the hero comes near.
    pub fn hoarder_hidden(
        &mut self,
        k: usize,
        looks_for_hero: &mut impl FnMut(&mut Self, usize) -> (u8, i8, i8),
        spawns: &mut impl FnMut(&mut Self, usize, u8) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        const GRAPHICS: [u8; 4] = [3, 4, 5, 4];
        const X_VELOCITY: [i8; 4] = [-12, 12, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, -12, 12];
        if self.return_if_inactive(k) {
            return;
        }
        self.game.set_sprite_graphics(k, 0);
        let (direction, x_difference, y_difference) = looks_for_hero(self, k);
        let mut approach = self.game.sprite(k).main_delay() != 0;
        if !approach
            && (y_difference.wrapping_add(0x30) as u8) < 0x60
            && (x_difference.wrapping_add(0x20) as u8) < 0x40
        {
            self.game.set_sprite_main_delay(k, 32);
            approach = true;
        }
        if approach {
            let j = usize::from(direction);
            self.game.set_sprite_velocity_x(k, X_VELOCITY[j] as u8);
            self.game.set_sprite_velocity_y(k, Y_VELOCITY[j] as u8);
            if self.game.sprite(k).wall_collision() == 0 {
                self.move_xy(k);
            }
            self.check_tile_collision2(k);
            self.check_damage_from_link(k);
            let subtype = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, subtype);
            self.game
                .set_sprite_graphics(k, GRAPHICS[usize::from((subtype >> 1) & 3)]);
        }
        let kind = self.game.sprite(k).kind();
        if kind != 0x3e || self.game.get_u8(at::LINK_ITEM_GLOVES) >= 1 {
            self.return_if_lifted_permissive(k);
        }
        if self.game.sprite(k).state() != 9 {
            self.game
                .set_sprite_scratch_c(k, if kind == 0x17 { 2 } else { 1 });
            self.game.set_sprite_kind(k, 0xec);
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !1);
            self.game.set_sprite_graphics(k, 0);
            if let Some(j) = spawns(self, k, 0x3e) {
                puts_there(self, j);
                self.game
                    .set_sprite_flags2(j, self.game.sprite(j).flags2() & !0x80);
                self.game.set_sprite_aux2_delay(j, 128);
                self.game.set_sprite_cel_flags(j, 9);
                self.game.set_sprite_ai_state(j, 9);
            }
        }
    }

    /// Runs away and drops what it has.
    pub fn hoarder(
        &mut self,
        k: usize,
        spawns: &mut impl FnMut(&mut Self, usize, u8, usize) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        const GRAPHICS: [u8; 4] = [0, 1, 0, 1];
        const CEL_FLAGS: [u8; 4] = [0, 0, 0x40, 0];
        const X_VELOCITY: [i8; 4] = [-16, 16, -16, 16];
        const Y_VELOCITY: [i8; 4] = [-16, -16, 16, 16];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_from_link(k);
        if self.game.sprite(k).aux2_delay() == 0 {
            self.check_damage_to_link(k);
        }
        let subtype = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, subtype);
        let mut j = usize::from((subtype >> 1) & 3);
        self.game.set_sprite_graphics(k, GRAPHICS[j]);
        self.game
            .set_sprite_cel_flags(k, (self.game.sprite(k).cel_flags() & !0x40) | CEL_FLAGS[j]);
        if self.game.sprite(k).wall_collision() != 0 {
            self.game.set_sprite_aux4_delay(k, 16);
            j = usize::from(self.random() & 3);
            self.game.set_sprite_velocity_x(k, X_VELOCITY[j] as u8);
            self.game.set_sprite_velocity_y(k, Y_VELOCITY[j] as u8);
        } else {
            self.move_xy(k);
        }
        self.check_tile_collision2(k);
        let frame = self.game.get_u8(at::FRAME_COUNTER);
        if self.game.sprite(k).aux4_delay() == 0 && ((k as u8) ^ frame) & 31 == 0 {
            let (x_velocity, y_velocity) = self.aim_signed(k, 16);
            self.game
                .set_sprite_velocity_y(k, y_velocity.wrapping_neg() as u8);
            self.game
                .set_sprite_velocity_x(k, x_velocity.wrapping_neg() as u8);
        }
        if frame & 1 != 0 {
            return;
        }
        let g = self.game.sprite(k).scratch_g().wrapping_add(1);
        self.game.set_sprite_scratch_g(k, g);
        let (end, kind) = if g == 192 {
            self.game.set_sprite_main_delay(k, 15);
            self.game.set_sprite_state(k, 6);
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(4));
            (1usize, 0xd9)
        } else {
            if g & 15 != 0 {
                return;
            }
            (
                0,
                if self.game.sprite(k).head_direction() == 6 {
                    0xdb
                } else {
                    0xd9
                },
            )
        };
        if let Some(spawned) = spawns(self, k, kind, end) {
            self.game
                .set_sprite_head_direction(k, self.game.sprite(k).head_direction().wrapping_add(1));
            puts_there(self, spawned);
            self.game
                .set_sprite_x_low(spawned, self.game.sprite(spawned).x_low().wrapping_add(8));
            self.game.set_sprite_velocity_z(spawned, 32);
            self.game.set_sprite_aux4_delay(spawned, 16);
            let (x_velocity, y_velocity) = self.aim_signed(spawned, 16);
            self.game.set_sprite_velocity_y(spawned, !y_velocity as u8);
            self.game.set_sprite_velocity_x(spawned, !x_velocity as u8);
            self.sfx3(k, 0x30);
        }
    }

    /// Forms on the floor, slides at the hero, and melts.
    pub fn ice_man(&mut self, k: usize, changes_tile: &mut impl FnMut(&mut Self, u16, u16, u8)) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() != 3 && self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                let dx = self
                    .game
                    .get_u8(at::LINK_X_COORD)
                    .wrapping_sub(self.game.sprite(k).x_low());
                if dx.wrapping_add(16) < 32 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            1 => {
                let t = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, t);
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    changes_tile(self, self.sprite_x(k).wrapping_sub(5), self.sprite_y(k), 8);
                    self.game.set_sprite_aux1_delay(k, 96);
                    self.game.set_sprite_scratch_d(k, 2);
                    self.game.set_sprite_main_delay(k, 80);
                } else {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        if t & 1 != 0 { -16 } else { 16 },
                    );
                    self.move_x(k);
                }
            }
            2 => {
                const X: [i8; 4] = [8, -8, 0, 0];
                const Y: [i8; 4] = [0, 0, 18, -18];
                const G: [u8; 4] = [1, 2, 1, 3];
                const SX: [i8; 8] = [-4, -2, 0, 2, 4, 6, 8, 10];
                self.check_damage_to_link(k);
                if self.check_damage_from_link(k) != 0 {
                    self.game.set_sprite_hit_timer(k, 0);
                }
                if self.game.sprite(k).aux1_delay() != 0
                    && ((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) & 7 == 0
                {
                    let i = self.random() as usize & 7;
                    self.spawn_sparkle(k, SX[i], -4);
                }
                if self.game.sprite(k).main_delay() == 0 {
                    let d = self.direction_to_face_link(k);
                    self.game.set_sprite_scratch_d(k, d);
                }
                let d = self.game.sprite(k).scratch_d() as usize;
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityX, X[d]);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityY, Y[d]);
                if self.game.sprite(k).wall_collision() & 15 == 0 {
                    self.move_xy(k);
                }
                self.check_tile_collision(k);
                self.game.set_sprite_graphics(
                    k,
                    G[(((k as u8) ^ self.game.get_u8(at::FRAME_COUNTER)) >> 2 & 3) as usize],
                );
            }
            3 => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.manually_set_death_flag_uw(k);
                    self.game.set_sprite_state(k, 0);
                }
                self.game
                    .set_sprite_graphics(k, [6, 5, 4, 7][(t >> 3) as usize]);
            }
            _ => {}
        }
    }

    /// Shoots out of a wall into the water.
    pub fn eel(
        &mut self,
        k: usize,
        splashes: &mut impl FnMut(&mut Self, usize),
        sprays: &mut impl FnMut(&mut Self, usize),
    ) {
        const A0: [u8; 4] = [2, 3, 0, 1];
        const A1: [u8; 8] = [9, 11, 5, 7, 5, 11, 7, 9];
        const A2: [u8; 8] = [16, 17, 18, 19, 12, 13, 14, 15];
        const V: [i8; 6] = [0, 0, 4, -4, 0, 0];
        const V2: [i8; 6] = [2, -2, 0, 0, 2, -2];
        const V3: [i8; 6] = [24, -24, 0, 0, 24, -24];
        if self.return_if_inactive(k) {
            return;
        }
        let d = self.game.sprite(k).scratch_d() as usize;
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 31);
                }
                self.game
                    .set_sprite_ignore_projectile(k, self.game.sprite(k).main_delay());
                self.game.set_sprite_scratch_a(k, A0[d]);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                } else {
                    let i = ((self.game.sprite(k).main_delay() >> 3 & 1) | (d as u8) << 1) as usize;
                    self.game.set_sprite_scratch_a(k, A1[i]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, V[d + 2]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, V[d]);
                    self.move_xy(k);
                }
            }
            2 => {
                self.check_damage_to_and_from_link(k);
                self.move_xy(k);
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_add(V2[d]),
                );
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_add(V2[d + 2]),
                );
                if self.game.sprite(k).main_delay() == 0 {
                    splashes(self, k);
                    self.game.set_sprite_aux1_delay(k, 16);
                    self.game.set_sprite_ai_state(k, 3);
                }
                let i = ((self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1) | (d as u8) << 1) as usize;
                self.game.set_sprite_scratch_a(k, A2[i]);
            }
            3 => {
                if self.return_if_recoiling(k) {
                    return;
                }
                self.check_damage_to_and_from_link(k);
                let i = ((self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1) | (d as u8) << 1) as usize;
                self.game.set_sprite_scratch_a(k, A2[i] + 8);
                if self.game.sprite(k).aux1_delay() == 0 {
                    sprays(self, k);
                    self.move_xy(k);
                    if self.check_tile_collision(k) & 15 != 0 {
                        let q = [2, 3, 2, 3, 0, 1, 0, 1][d * 2 + (self.random() & 1) as usize];
                        self.game.set_sprite_scratch_d(k, q);
                    }
                    let q = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, V3[q]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, V3[q + 2]);
                }
            }
            _ => {}
        }
    }
}
