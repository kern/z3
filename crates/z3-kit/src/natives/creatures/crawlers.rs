//! Those who crawl, dig, hide and roll.

use crate::natives::Mind;
use crate::natives::words::{
    ACROSS, ANY_WAY, BACK, DIES, GONE, HARMLESS, HAS_SHADOW, IS_HARD, LIVES, MIRRORED, OFTEN,
    REGULARLY, SELDOM, SOMETIMES, TURNED, UNTOUCHABLE, WAYS, noise, voice,
};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

/// What a hoarder hides under.
#[derive(Clone, Copy, Debug)]
pub struct Cover {
    /// Only gloves lift it.
    pub is_heavy: bool,
    /// How it breaks, as the engine counts that.
    pub breaks_as: u8,
    /// The kind of something that is thrown.
    pub thrown: u8,
}

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks slowly up and down, and fast to the sides.
    pub fn crab(&mut self, slot: usize) {
        /// It changes its picture after 2 turns when it runs, and after 8 when it walks.
        const SLOWER: (u8, u8) = (1, 3);
        const LEAST: u8 = 32;
        const LONGER: u8 = 64;
        const X_VELOCITY: [i8; 4] = [28, -28, 0, 0];
        const Y_VELOCITY: [i8; 4] = [0, 0, 12, -12];
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        if self.check_tile_collision(slot) != 0 || self.game.sprite(slot).main_delay() == 0 {
            let delay = self.some_turns(LEAST, LONGER);
            self.game.set_sprite_main_delay(slot, delay);
            self.game.set_sprite_scratch_d(slot, delay % WAYS);
        }
        let direction = usize::from(self.game.sprite(slot).scratch_d());
        self.game.set_sprite_signed_field(
            slot,
            SpriteField::VelocityX,
            X_VELOCITY[direction % WAYS as usize],
        );
        self.game.set_sprite_signed_field(
            slot,
            SpriteField::VelocityY,
            Y_VELOCITY[direction % WAYS as usize],
        );
        let animation = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, animation);
        self.game.set_sprite_graphics(
            slot,
            (animation >> if direction < 2 { SLOWER.0 } else { SLOWER.1 }) % 2,
        );
    }

    /// Scurries, and stops to look around.
    pub fn rat(&mut self, slot: usize) {
        const RUNS_LEAST: u8 = 0x40;
        const RUNS_LONGER: u8 = 128;
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        /// Turns that they take.
        const LOOKS_FOR: u8 = 80;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const ALSO_STAYS: u8 = 8;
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
        if self.game.sprite(slot).ai_state() != LOOKS {
            if self.game.sprite(slot).main_delay() == 0 {
                if self.game.cast().in_second_world == 0 {
                    self.sfx3(slot, voice::SQUEAKS);
                }
                self.game.set_sprite_ai_state(slot, LOOKS);
                self.game.set_sprite_main_delay(slot, LOOKS_FOR);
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
            let frame = usize::from(self.game.scene().frame / STAYS % 2);
            self.game
                .set_sprite_scratch_a(slot, WALK[direction * 2 + frame]);
        } else {
            self.game.set_sprite_velocity_x(slot, 0);
            self.game.set_sprite_velocity_y(slot, 0);
            if self.game.sprite(slot).main_delay() == 0 {
                let random = self.random();
                self.game.set_sprite_scratch_d(slot, random % WAYS);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_main_delay(slot, (random % RUNS_LONGER).wrapping_add(RUNS_LEAST));
            }
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            let frame = usize::from(self.game.scene().frame / ALSO_STAYS % 2);
            self.game
                .set_sprite_scratch_a(slot, IDLE[direction * 2 + frame]);
        }
    }

    /// Winds about, and darts at a hero in its line.
    pub fn snake(&mut self, slot: usize) {
        const WINDS_LEAST: u8 = 0x40;
        const WINDS_LONGER: u8 = 128;
        /// Where the faster speeds begin.
        const DARTS: u8 = 4;
        const IN_FRONT: u8 = 0x30;
        /// How fast it falls at most.
        const FASTEST: u8 = 0xc0;
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        /// Turns that they take.
        const LOOKS_FOR: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_Y: u8 = 0x10;
        const FROM_X: u8 = 0x18;
        const WITHIN_X: u8 = 0x20;
        const ANIMATION: [u8; 8] = [4, 5, 2, 3, 0, 1, 6, 7];
        const X_VELOCITY: [i8; 8] = [8, -8, 0, 0, 16, -16, 0, 0];
        const Y_VELOCITY: [i8; 8] = [0, 0, 8, -8, 0, 0, 16, -16];
        const BOUNCE: [u8; 4] = [2, 3, 1, 0];
        if self.return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).scratch_e() != 0 {
            let cel = z3_engine::drawing::cel::current_index(self.game);
            let mut entry = z3_engine::drawing::cel::read(self.game, cel);
            entry.flags |= IN_FRONT;
            z3_engine::drawing::cel::write(self.game, cel, entry);
            let old_z = self.game.sprite(slot).z();
            self.move_z(slot);
            let z_velocity = self.game.sprite(slot).velocity_z();
            if (z_velocity.wrapping_sub(FASTEST) as i8) >= 0 {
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
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !HAS_SHADOW);
            return;
        }
        self.game.set_sprite_flags2(slot, 0);
        if self.return_if_recoiling(slot) {
            return;
        }
        self.check_damage_to_and_from_link(slot);
        self.move_xy(slot);
        let _ = self.check_tile_collision(slot);
        if self.game.sprite(slot).ai_state() != LOOKS {
            if self.game.sprite(slot).main_delay() == 0 {
                self.game.set_sprite_ai_state(slot, LOOKS);
                self.game.set_sprite_main_delay(slot, LOOKS_FOR);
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
            let mut frame = self.game.scene().frame;
            if velocity_index < usize::from(DARTS) {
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
                self.game.set_sprite_scratch_d(slot, random % WAYS);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_main_delay(slot, (random % WINDS_LONGER).wrapping_add(WINDS_LEAST));
                let (direction, x_difference, y_difference) = self.direction_and_deltas(slot);
                if y_difference.wrapping_add(NEAR_Y) < NEAR_Y * 2
                    || x_difference.wrapping_add(FROM_X) < WITHIN_X
                {
                    self.game.set_sprite_scratch_g(slot, DARTS);
                    self.game.set_sprite_scratch_d(slot, direction);
                }
            }
            let direction = usize::from(self.game.sprite(slot).scratch_d());
            self.game.set_sprite_scratch_a(
                slot,
                ANIMATION[direction * 2 + usize::from(self.game.scene().frame / STAYS % 2)],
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
        if wall & ANY_WAY != 0 {
            if wall & ACROSS != 0 {
                self.game.set_sprite_velocity_x(k, 0);
            }
            self.game.set_sprite_velocity_y(k, 0);
        } else {
            self.move_xy(k);
        }
        self.check_tile_collision(k);
        let frame = self.game.scene().frame;
        if self.is_turn_of(k, SELDOM) {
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
            u8::MAX
        };
        self.game.set_sprite_velocity_y(k, y.wrapping_add(y_step));
        let x = self.game.sprite(k).velocity_x();
        let target_x = self.game.sprite(k).scratch_c();
        let x_step = if (x.wrapping_sub(target_x) as i8) < 0 {
            1
        } else {
            u8::MAX
        };
        self.game.set_sprite_velocity_x(k, x.wrapping_add(x_step));
    }

    /// A chain of parts that winds about and bounces.
    pub fn worm(&mut self, k: usize, bounces: &mut impl FnMut(&mut Self, usize)) {
        /// It can go so many ways.
        const ANGLES: u8 = 16;
        /// What it does, in this order.
        const CHOOSES: u8 = 0;
        const WINDS: u8 = 1;
        const TURNS: u8 = 2;
        /// Turns that they take.
        const CHOOSES_FOR: u8 = 48;
        const SPEED: u8 = 31;
        const WINDS_LEAST: u8 = 0x20;
        const WINDS_LONGER: u8 = 32;
        const CHOOSES_LEAST: u8 = 8;
        const CHOOSES_LONGER: u8 = 16;
        /// Once in so many turns.
        const EVERY: u8 = 4;
        /// After so many times something else happens.
        const TIMES: u8 = 6;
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
            CHOOSES if self.game.sprite(k).main_delay() == 0 => {
                let g = self.game.sprite(k).scratch_g().wrapping_add(1);
                if g == TIMES {
                    self.game.set_sprite_scratch_g(k, 0);
                    self.game.set_sprite_ai_state(k, TURNS);
                } else {
                    self.game.set_sprite_scratch_g(k, g);
                    self.game.set_sprite_ai_state(k, WINDS);
                }
                let head = (self.random() & 2).wrapping_sub(1);
                self.game.set_sprite_head_direction(k, head);
                let delay = self.some_turns(WINDS_LEAST, WINDS_LONGER);
                self.game.set_sprite_main_delay(k, delay);
            }
            WINDS => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let next_delay = self.some_turns(CHOOSES_LEAST, CHOOSES_LONGER);
                    self.game.set_sprite_main_delay(k, next_delay);
                    self.game.set_sprite_ai_state(k, CHOOSES);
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
            TURNS if self.is_turn_of(k, OFTEN) => {
                self.apply_speed_towards_link(k, SPEED);
                let angle = Self::convert_velocity_to_angle(
                    self.game.sprite(k).velocity_x(),
                    self.game.sprite(k).velocity_y(),
                );
                let delta = angle.wrapping_sub(self.game.sprite(k).scratch_d());
                if delta == 0 {
                    self.game.set_sprite_ai_state(k, CHOOSES);
                    self.game.set_sprite_main_delay(k, CHOOSES_FOR);
                } else {
                    let step = if (delta as i8) < 0 { u8::MAX } else { 1 };
                    self.game.set_sprite_scratch_d(
                        k,
                        self.game.sprite(k).scratch_d().wrapping_add(step) % ANGLES,
                    );
                }
            }
            _ => {}
        }
    }

    /// Comes out of the ground near the hero, and goes down again.
    pub fn digger(&mut self, k: usize) {
        /// It goes down with the same pictures, the last of them first.
        const LAST: u8 = 15;
        /// What it does, in this order.
        const IS_BELOW: u8 = 0;
        const COMES_UP: u8 = 1;
        const CHASES: u8 = 2;
        const GOES_DOWN: u8 = 3;
        /// Turns that they take.
        const COMES_UP_FOR: u8 = 127;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const CHASES_STAYS: u8 = 4;
        const IS_BELOW_SPEED: u8 = 16;
        const LOOKS: u8 = 4;
        const CHASES_LEAST: u8 = 160;
        const CHASES_LONGER: u8 = 64;
        const IS_BELOW_LEAST: u8 = 64;
        const IS_BELOW_LONGER: u8 = 32;
        /// Once in so many turns.
        const EVERY: u8 = 8;
        const EMERGE: [u8; 16] = [10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 2, 1, 2, 1, 0, 0];
        const ATTACK: [u8; 4] = [9, 10, 11, 12];
        const SPEED: [u8; 2] = [12, 8];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            IS_BELOW => {
                let delay = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, COMES_UP);
                    self.game.set_sprite_main_delay(k, COMES_UP_FOR);
                } else {
                    self.apply_speed_towards_link(k, IS_BELOW_SPEED);
                    self.move_xy(k);
                    self.check_tile_collision2(k);
                }
            }
            COMES_UP => {
                let delay = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, CHASES);
                    let d = self.some_turns(CHASES_LEAST, CHASES_LONGER);
                    self.game.set_sprite_main_delay(k, d);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, EMERGE[usize::from(delay / STAYS)]);
                }
            }
            CHASES => {
                self.check_damage_to_and_from_link(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.digger_rests(k);
                } else {
                    let subtype = self.game.sprite(k).subtype2();
                    if subtype.is_multiple_of(EVERY) {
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
                        self.game.set_sprite_graphics(
                            k,
                            ATTACK[usize::from(next / CHASES_STAYS % LOOKS)],
                        );
                    }
                }
            }
            GOES_DOWN => {
                let delay = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, IS_BELOW);
                    let d = self.some_turns(IS_BELOW_LEAST, IS_BELOW_LONGER);
                    self.game.set_sprite_main_delay(k, d);
                } else {
                    self.game
                        .set_sprite_graphics(k, EMERGE[usize::from((delay / STAYS) ^ LAST)]);
                }
            }
            _ => {}
        }
    }

    /// Rises from the sand, follows, and sinks.
    pub fn sandman(&mut self, slot: usize) {
        /// What it does, in this order.
        const IS_GONE: u8 = 0;
        const WAITS: u8 = 1;
        const RISES: u8 = 2;
        const FOLLOWS: u8 = 3;
        const SINKS: u8 = 4;
        /// Turns that they take.
        const RISES_FOR: u8 = 31;
        const FOLLOWS_FOR: u8 = 96;
        const SINKS_FOR: u8 = 8;
        const IS_GONE_FOR: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        /// How far away it sees the hero, across and down.
        const NEAR: (u16, u16) = (0x30, 0x30);
        const SPEED: u8 = 16;
        const EMERGE_GRAPHICS: [u8; 8] = [3, 2, 0, 0, 0, 0, 0, 0];
        const PURSUE_GRAPHICS: [u8; 2] = [4, 5];
        const SUBMERGE_GRAPHICS: [u8; 5] = [0, 1, 2, 3, 3];
        let state = self.game.sprite(slot).ai_state();
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        self.game.set_sprite_ignore_projectile(slot, 1);
        match state {
            IS_GONE => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game
                        .set_sprite_x_low(slot, self.game.sprite(slot).scratch_a());
                    self.game
                        .set_sprite_x_high(slot, self.game.sprite(slot).scratch_b());
                    self.game
                        .set_sprite_y_low(slot, self.game.sprite(slot).scratch_c());
                    self.game
                        .set_sprite_y_high(slot, self.game.sprite(slot).head_direction());
                    self.game.set_sprite_ai_state(slot, WAITS);
                }
            }
            WAITS => {
                if self.is_turn_of(slot, REGULARLY) && self.is_hero_within(NEAR) {
                    self.game.set_sprite_ai_state(slot, RISES);
                    self.game.set_sprite_main_delay(slot, RISES_FOR);
                }
            }
            RISES => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, FOLLOWS);
                    self.game.set_sprite_main_delay(slot, FOLLOWS_FOR);
                    self.apply_speed_towards_link(slot, SPEED);
                } else {
                    self.game
                        .set_sprite_graphics(slot, EMERGE_GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            FOLLOWS => {
                self.game.set_sprite_ignore_projectile(slot, 0);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, SINKS);
                    self.game.set_sprite_main_delay(slot, SINKS_FOR);
                } else {
                    self.game
                        .set_sprite_graphics(slot, PURSUE_GRAPHICS[usize::from(delay / STAYS % 2)]);
                    self.check_damage_to_and_from_link(slot);
                    self.move_xy(slot);
                }
            }
            SINKS => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, IS_GONE);
                    self.game.set_sprite_main_delay(slot, IS_GONE_FOR);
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
        const DRIFTS_LEAST: u8 = 128;
        const DRIFTS_LONGER: u8 = 64;
        /// What it does, in this order.
        const RESTS: u8 = 0;
        const BUBBLES: u8 = 1;
        const DRIFTS: u8 = 2;
        /// Turns that they take.
        const BUBBLES_FOR: u8 = 105;
        const RESTS_FOR: u8 = 80;
        /// Turns that each picture stays.
        const STAYS: u8 = 16;
        const LOOKS: u8 = 4;
        if self.return_if_inactive(slot) || self.return_if_recoiling(slot) {
            return;
        }
        let phase = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, phase);
        self.game.set_sprite_scratch_a(slot, phase / STAYS % LOOKS);
        self.check_damage_to_and_from_link(slot);
        match self.game.sprite(slot).ai_state() {
            RESTS => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, BUBBLES);
                    self.game.set_sprite_main_delay(slot, BUBBLES_FOR);
                }
            }
            BUBBLES => {
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                if self.game.sprite(slot).main_delay() == 0 {
                    let random = self.random();
                    self.game.set_sprite_main_delay(
                        slot,
                        (random % DRIFTS_LONGER).wrapping_add(DRIFTS_LEAST),
                    );
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    let angle = usize::from(self.random()) % crate::natives::RING_X.len();
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityX,
                        crate::natives::RING_X[angle].wrapping_shl(2),
                    );
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityY,
                        crate::natives::RING_Y[angle].wrapping_shl(2),
                    );
                }
            }
            DRIFTS => {
                self.game
                    .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
                if self.game.sprite(slot).main_delay() != 0 {
                    if (((slot as u8) ^ self.game.scene().frame)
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
                self.game.set_sprite_ai_state(slot, RESTS);
                self.game.set_sprite_main_delay(slot, RESTS_FOR);
            }
            _ => {}
        }
    }

    /// Creeps about and leaves bombs.
    pub fn slug(&mut self, k: usize, drops: &mut impl FnMut(&mut Self, usize)) {
        const DROPS_AT: u8 = 16;
        /// What it does, in this order.
        const TURNS: u8 = 0;
        const CREEPS: u8 = 1;
        /// Turns that they take.
        const TURNS_FOR: u8 = 32;
        const CREEPS_LEAST: u8 = 32;
        const CREEPS_LONGER: u8 = 32;
        const VELOCITY: [i8; 6] = [16, -16, 0, 0, 16, -16];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        match self.game.sprite(k).ai_state() {
            TURNS => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let delay = self.some_turns(CREEPS_LEAST, CREEPS_LONGER);
                    self.game.set_sprite_ai_state(k, CREEPS);
                    self.game.set_sprite_main_delay(k, delay);
                    self.slug_goes(k, delay % WAYS, &VELOCITY);
                } else if delay == DROPS_AT && self.random() & 1 == 0 {
                    drops(self, k);
                }
            }
            CREEPS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, TURNS);
                    self.game.set_sprite_main_delay(k, TURNS_FOR);
                }
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    let direction = self.game.sprite(k).scratch_d() ^ BACK;
                    self.slug_goes(k, direction, &VELOCITY);
                }
            }
            _ => {}
        }
    }

    /// A rock on legs that must be lifted or broken.
    pub fn skull(&mut self, k: usize, stops_dash: &mut impl FnMut(&mut Self, usize)) {
        /// What the engine shows as shaking, in the timer of a hit.
        const SHAKES: u8 = 64;
        /// What it does, in this order.
        const IS_ROCK: u8 = 0;
        const HOPS: u8 = 1;
        /// Turns that they take.
        const IS_ROCK_PAUSE: u8 = 64;
        const RISES: u8 = 16;
        const SPEED: u8 = 12;
        /// After so many times something else happens.
        const TIMES: u8 = 5;
        const GFX: [u8; 5] = [2, 2, 1, 0, 1];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            IS_ROCK => {
                self.game.set_sprite_ignore_projectile(k, 1);
                if self.check_damage_same_layer(k) {
                    self.nullify_hookshot_drag();
                    stops_dash(self, k);
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_main_delay(k, IS_ROCK_PAUSE);
                        self.sfx2(k, noise::GRINDS);
                    }
                }
                let delay = self.game.sprite(k).main_delay();
                if delay != 0 {
                    if delay.wrapping_sub(1) != 0 {
                        self.game
                            .set_sprite_hit_timer(k, delay.wrapping_sub(1) | SHAKES);
                    } else {
                        self.game.set_sprite_ignore_projectile(k, 0);
                        self.game.set_sprite_ai_state(k, HOPS);
                        self.game.set_sprite_hit_timer(k, 0);
                        self.game
                            .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
                        self.game
                            .set_sprite_flags2(k, self.game.sprite(k).flags2() & !HARMLESS);
                    }
                }
            }
            HOPS => {
                self.check_damage_to_and_from_link(k);
                self.move_xyz(k);
                self.check_tile_collision(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_velocity_z(k, RISES);
                    self.apply_speed_towards_link(k, SPEED);
                }
                if self.game.scene().frame.is_multiple_of(OFTEN) {
                    let mut s = self.game.sprite(k).subtype2().wrapping_add(1);
                    if s == TIMES {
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
        const NOBODY_LOOKS: u8 = 4;
        const FACE: [u8; 4] = [4, 6, 0, 2];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let d = self.direction_to_face_link(k) as usize;
        if FACE[d] != self.game.hero().facing {
            self.game.set_sprite_scratch_a(k, 0);
            if self.is_turn_of(k, REGULARLY) {
                let v = self.game.sprite(k).scratch_b();
                if v != NOBODY_LOOKS {
                    self.game.set_sprite_scratch_b(k, v + 1)
                }
                self.apply_speed_towards_link(k, v);
                let right =
                    u8::from((self.game.hero().x.wrapping_sub(self.sprite_x(k)) as i16) < 0);
                self.game.set_sprite_scratch_d(k, right)
            }
        } else {
            self.game.set_sprite_scratch_a(k, 1);
            if self.is_turn_of(k, SOMETIMES) {
                let v = self.game.sprite(k).scratch_b();
                if v != 0 {
                    self.game.set_sprite_scratch_b(k, v - 1)
                }
                self.apply_speed_towards_link(k, v);
                let right =
                    u8::from((self.game.hero().x.wrapping_sub(self.sprite_x(k)) as i16) < 0);
                self.game.set_sprite_scratch_d(k, right)
            }
        }
        self.move_xy(k);
    }

    /// One way of a [`Self::slug`].
    pub fn slug_goes(&mut self, k: usize, direction: u8, velocity: &[i8; WAYS as usize + 2]) {
        self.game.set_sprite_scratch_d(k, direction);
        let j = usize::from(direction);
        self.game.set_sprite_velocity_x(k, velocity[j] as u8);
        self.game.set_sprite_velocity_y(k, velocity[j + 2] as u8);
    }

    /// How a [`Self::digger`] waits below.
    pub fn digger_rests(&mut self, k: usize) {
        /// What it does, in this order.
        /// Turns that they take.
        const PAUSE: u8 = 127;
        self.game
            .set_sprite_ai_state(k, self.game.sprite(k).ai_state().wrapping_add(1));
        self.game.set_sprite_main_delay(k, PAUSE);
    }

    /// Fast and hard, until a hammer turns it on its back.
    pub fn turtle(&mut self, k: usize, is_hammered: &mut impl FnMut(&mut Self, usize)) {
        /// How long a picture stays when it walks, as a power of 2.
        const SLOWLY: u32 = 3;
        /// Slower than this it does not bounce.
        const BOUNCES: u8 = 9;
        /// So many turns before it gets up again.
        const STRUGGLES: u8 = 64;
        const KICKS: [i8; 2] = [8, -8];
        /// Turns that they take.
        const IS_THROWN_FOR: u8 = 64;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LEAST: u8 = 32;
        const LONGER: u8 = 32;
        const RISES: i8 = 32;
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
                let t = self.some_turns(LEAST, LONGER);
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
                SLOWLY
            };
            self.game
                .set_sprite_graphics(k, self.game.scene().frame >> shift & 1);
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() | UNTOUCHABLE);
            self.game.set_sprite_deflection_bits(k, IS_HARD);
            self.check_damage_to_link(k);
        } else if self.game.sprite(k).scratch_b() == 1 {
            self.game
                .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
            self.game.set_sprite_deflection_bits(k, 0);
            let t = self.game.sprite(k).aux4_delay();
            if t == 0 {
                self.game.set_sprite_scratch_b(k, 0);
                self.game
                    .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES);
                self.game.set_sprite_aux4_delay(k, IS_THROWN_FOR);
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
                    .set_sprite_velocity_z(k, if q < BOUNCES { 0 } else { q });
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
            if t < STRUGGLES {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    KICKS[(t / 2 % 2) as usize],
                );
                self.game
                    .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
            }
            self.game.set_sprite_graphics(k, 2);
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            self.game.set_sprite_cel_flags(
                k,
                self.game.sprite(k).cel_flags() & !MIRRORED
                    | [0, MIRRORED][(s / STAYS % 2) as usize],
            );
        }
    }

    /// Winds around and leaves fire behind.
    pub fn fire_snake(&mut self, k: usize, leaves_fire: &mut impl FnMut(&mut Self, usize)) {
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const LOOKS: u8 = 4;
        const FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];
        const X: [i8; 4] = [24, -24, 0, 0];
        const Y: [i8; 4] = [0, 0, 24, -24];
        const DIR: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_cel_flags(
            k,
            self.game.sprite(k).cel_flags() & !TURNED
                | FLAGS[(self.game.scene().frame / STAYS % LOOKS) as usize],
        );
        if self.game.sprite(k).scratch_a() != 0 {
            let d = self.game.sprite(k).main_delay();
            self.game.set_sprite_ignore_projectile(k, d);
            if d == 0 {
                self.game.set_sprite_state(k, GONE)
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
        const SPITS_EVERY: u8 = 32;
        /// Turns that each of its feet stays.
        const STEP: u8 = 8;
        /// What it does, in this order.
        const IS_BELOW: u8 = 0;
        const PEERS: u8 = 1;
        const SPITS: u8 = 2;
        const SINKS: u8 = 3;
        /// Turns that they take.
        const PEERS_FOR: u8 = 31;
        const SPITS_FOR: u8 = 128;
        const SINKS_FOR: u8 = 31;
        const IS_BELOW_FOR: u8 = 223;
        /// Turns that each picture stays.
        const STAYS: u8 = 16;
        const EMERGE_GRAPHICS: [u8; 2] = [1, 0];
        const SUBMERGE_GRAPHICS: [u8; 2] = [0, 1];
        if self.return_if_inactive(slot) {
            return;
        }
        match self.game.sprite(slot).ai_state() {
            IS_BELOW => {
                let delay = self.game.sprite(slot).main_delay();
                self.game.set_sprite_ignore_projectile(slot, delay);
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, PEERS_FOR);
                }
            }
            PEERS => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_main_delay(slot, SPITS_FOR);
                } else {
                    self.game
                        .set_sprite_graphics(slot, EMERGE_GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            SPITS => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_main_delay(slot, SINKS_FOR);
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                } else {
                    if (delay % SPITS_EVERY)
                        | self.game.sprite(slot).scratch_g()
                        | self.game.scene().step
                        | self.game.sprite(slot).pause()
                        | self.game.cast().are_paused
                        == 0
                    {
                        spits(self, slot);
                    }
                    let subtype = self.game.sprite(slot).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(slot, subtype);
                    self.game
                        .set_sprite_graphics(slot, (subtype / STEP % 2) + 2);
                }
            }
            SINKS => {
                self.check_damage_to_and_from_link(slot);
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, IS_BELOW);
                    self.game.set_sprite_main_delay(slot, IS_BELOW_FOR);
                } else {
                    self.game
                        .set_sprite_graphics(slot, SUBMERGE_GRAPHICS[usize::from(delay / STAYS)]);
                }
            }
            _ => {}
        }
    }

    /// Hides under something until the hero lifts it.
    pub fn hoarder_hidden(
        &mut self,
        k: usize,
        cover: Cover,
        looks_for_hero: &mut impl FnMut(&mut Self, usize) -> (u8, i8, i8),
        spawns: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        /// Turns that they take.
        const PAUSE: u8 = 32;
        const HIDDEN_FOR: u8 = 128;
        /// How far away it still notices someone.
        const NEAR_Y: u8 = 0x30;
        const NEAR_X: u8 = 0x20;
        const COLOR: u8 = 9;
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
            && (y_difference as u8).wrapping_add(NEAR_Y) < NEAR_Y * 2
            && (x_difference as u8).wrapping_add(NEAR_X) < NEAR_X * 2
        {
            self.game.set_sprite_main_delay(k, PAUSE);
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
                .set_sprite_graphics(k, GRAPHICS[usize::from(subtype / 2) % GRAPHICS.len()]);
        }
        if !cover.is_heavy || self.game.pack().gloves >= 1 {
            self.return_if_lifted_permissive(k);
        }
        if self.game.sprite(k).state() != LIVES {
            self.game.set_sprite_scratch_c(k, cover.breaks_as);
            self.game.set_sprite_kind(k, cover.thrown);
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !1);
            self.game.set_sprite_graphics(k, 0);
            if let Some(j) = spawns(self, k) {
                puts_there(self, j);
                self.game
                    .set_sprite_flags2(j, self.game.sprite(j).flags2() & !HARMLESS);
                self.game.set_sprite_aux2_delay(j, HIDDEN_FOR);
                self.game.set_sprite_cel_flags(j, COLOR);
                self.game.set_sprite_ai_state(j, LIVES);
            }
        }
    }

    /// Runs away and drops what it has: one kind of thing, and once another.
    pub fn hoarder(
        &mut self,
        k: usize,
        [drops, treasure]: [u8; 2],
        spawns: &mut impl FnMut(&mut Self, usize, u8, usize) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        /// After so many things comes the treasure.
        const TREASURE: u8 = 6;
        /// Turns that they take.
        const PAUSE: u8 = 15;
        const TURNS_FOR: u8 = 16;
        const RISES: u8 = 32;
        const SPEED: u8 = 16;
        /// Once in so many turns.
        const EVERY: u8 = 16;
        /// After so many times something else happens.
        const TIMES: u8 = 192;
        const MORE_PARTS: u8 = 4;
        const ASIDE: u8 = 8;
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
        let mut j = usize::from(subtype / 2) % GRAPHICS.len();
        self.game.set_sprite_graphics(k, GRAPHICS[j]);
        self.game.set_sprite_cel_flags(
            k,
            (self.game.sprite(k).cel_flags() & !MIRRORED) | CEL_FLAGS[j],
        );
        if self.game.sprite(k).wall_collision() != 0 {
            self.game.set_sprite_aux4_delay(k, TURNS_FOR);
            j = usize::from(self.random()) % X_VELOCITY.len();
            self.game.set_sprite_velocity_x(k, X_VELOCITY[j] as u8);
            self.game.set_sprite_velocity_y(k, Y_VELOCITY[j] as u8);
        } else {
            self.move_xy(k);
        }
        self.check_tile_collision2(k);
        let frame = self.game.scene().frame;
        if self.game.sprite(k).aux4_delay() == 0 && self.is_turn_of(k, SELDOM) {
            let (x_velocity, y_velocity) = self.aim_signed(k, SPEED);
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
        let (end, kind) = if g == TIMES {
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game.set_sprite_state(k, DIES);
            self.game
                .set_sprite_flags2(k, self.game.sprite(k).flags2().wrapping_add(MORE_PARTS));
            (1usize, drops)
        } else {
            if !g.is_multiple_of(EVERY) {
                return;
            }
            (
                0,
                if self.game.sprite(k).head_direction() == TREASURE {
                    treasure
                } else {
                    drops
                },
            )
        };
        if let Some(spawned) = spawns(self, k, kind, end) {
            self.game
                .set_sprite_head_direction(k, self.game.sprite(k).head_direction().wrapping_add(1));
            puts_there(self, spawned);
            self.game.set_sprite_x_low(
                spawned,
                self.game.sprite(spawned).x_low().wrapping_add(ASIDE),
            );
            self.game.set_sprite_velocity_z(spawned, RISES);
            self.game.set_sprite_aux4_delay(spawned, TURNS_FOR);
            let (x_velocity, y_velocity) = self.aim_signed(spawned, SPEED);
            self.game.set_sprite_velocity_y(spawned, !y_velocity as u8);
            self.game.set_sprite_velocity_x(spawned, !x_velocity as u8);
            self.sfx3(k, voice::SLURPS);
        }
    }

    /// Forms on the floor, slides at the hero, and melts.
    pub fn ice_man(&mut self, k: usize, changes_tile: &mut impl FnMut(&mut Self, u16, u16, u8)) {
        /// What the engine puts where it comes out.
        const ICE: u8 = 8;
        const SPARKLES_ABOVE: i8 = -4;
        const MELTING: [u8; 4] = [6, 5, 4, 7];
        /// Turns that each of its pictures stays while it slides.
        const STEP: u8 = 4;
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const FORMS: u8 = 1;
        const SLIDES: u8 = 2;
        const MELTS: u8 = 3;
        /// Turns that they take.
        const FORMS_FOR: u8 = 32;
        const SLIDES_FOR: u8 = 80;
        const SLIDES_AGAIN_FOR: u8 = 96;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 16;
        const SWINGS: i8 = 16;
        const ASIDE: u16 = 5;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() != MELTS && self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            WAITS => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                let dx = self
                    .game
                    .hero()
                    .x_low()
                    .wrapping_sub(self.game.sprite(k).x_low());
                if dx.wrapping_add(NEAR_X) < NEAR_X * 2 {
                    self.game.set_sprite_ai_state(k, FORMS);
                    self.game.set_sprite_main_delay(k, FORMS_FOR);
                }
            }
            FORMS => {
                let t = self.game.sprite(k).main_delay();
                self.game.set_sprite_ignore_projectile(k, t);
                if t == 0 {
                    self.game.set_sprite_ai_state(k, SLIDES);
                    changes_tile(
                        self,
                        self.sprite_x(k).wrapping_sub(ASIDE),
                        self.sprite_y(k),
                        ICE,
                    );
                    self.game.set_sprite_aux1_delay(k, SLIDES_AGAIN_FOR);
                    self.game.set_sprite_scratch_d(k, 2);
                    self.game.set_sprite_main_delay(k, SLIDES_FOR);
                } else {
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        if t & 1 != 0 { -SWINGS } else { SWINGS },
                    );
                    self.move_x(k);
                }
            }
            SLIDES => {
                const X: [i8; 4] = [8, -8, 0, 0];
                const Y: [i8; 4] = [0, 0, 18, -18];
                const G: [u8; 4] = [1, 2, 1, 3];
                const SX: [i8; 8] = [-4, -2, 0, 2, 4, 6, 8, 10];
                self.check_damage_to_link(k);
                if self.check_damage_from_link(k) != 0 {
                    self.game.set_sprite_hit_timer(k, 0);
                }
                if self.game.sprite(k).aux1_delay() != 0 && self.is_turn_of(k, REGULARLY) {
                    let i = usize::from(self.random()) % SX.len();
                    self.spawn_sparkle(k, SX[i], SPARKLES_ABOVE);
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
                if self.game.sprite(k).wall_collision() & ANY_WAY == 0 {
                    self.move_xy(k);
                }
                self.check_tile_collision(k);
                self.game.set_sprite_graphics(
                    k,
                    G[(((k as u8) ^ self.game.scene().frame) / STEP) as usize % G.len()],
                );
            }
            MELTS => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.manually_set_death_flag_uw(k);
                    self.game.set_sprite_state(k, GONE);
                }
                self.game
                    .set_sprite_graphics(k, MELTING[(t / STAYS) as usize]);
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
        /// Where the pictures of one who swims begin.
        const SWIMMING: u8 = 8;
        /// Two ways to turn at a wall, for each way that it swims.
        const ASIDE_WAYS: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
        /// What it does, in this order.
        const WAITS: u8 = 0;
        const PEERS: u8 = 1;
        const LEAPS: u8 = 2;
        const SWIMS: u8 = 3;
        /// Turns that they take.
        const PEERS_FOR: u8 = 31;
        const LEAPS_FOR: u8 = 32;
        const SWIMS_FOR: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LEAPS_STAYS: u8 = 4;
        const SWIMS_STAYS: u8 = 4;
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
            WAITS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, PEERS);
                    self.game.set_sprite_main_delay(k, PEERS_FOR);
                }
                self.game
                    .set_sprite_ignore_projectile(k, self.game.sprite(k).main_delay());
                self.game.set_sprite_scratch_a(k, A0[d]);
            }
            PEERS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, LEAPS);
                    self.game.set_sprite_main_delay(k, LEAPS_FOR);
                    self.game.set_sprite_ignore_projectile(k, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                } else {
                    let i =
                        ((self.game.sprite(k).main_delay() / STAYS % 2) | (d as u8) << 1) as usize;
                    self.game.set_sprite_scratch_a(k, A1[i]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, V[d + 2]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, V[d]);
                    self.move_xy(k);
                }
            }
            LEAPS => {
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
                    self.game.set_sprite_aux1_delay(k, SWIMS_FOR);
                    self.game.set_sprite_ai_state(k, SWIMS);
                }
                let i = ((self.game.scene().frame / LEAPS_STAYS % 2) | (d as u8) << 1) as usize;
                self.game.set_sprite_scratch_a(k, A2[i]);
            }
            SWIMS => {
                if self.return_if_recoiling(k) {
                    return;
                }
                self.check_damage_to_and_from_link(k);
                let i = ((self.game.scene().frame / SWIMS_STAYS % 2) | (d as u8) << 1) as usize;
                self.game.set_sprite_scratch_a(k, A2[i] + SWIMMING);
                if self.game.sprite(k).aux1_delay() == 0 {
                    sprays(self, k);
                    self.move_xy(k);
                    if self.check_tile_collision(k) & ANY_WAY != 0 {
                        let q = ASIDE_WAYS[d * 2 + (self.random() & 1) as usize];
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
