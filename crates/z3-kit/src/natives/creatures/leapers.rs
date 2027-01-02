//! Those who leap and swim.

use crate::natives::Mind;
use crate::natives::words::{
    ACROSS, ANY_WAY, DOWN_OR_UP, GONE, HARMLESS, MIRRORED, OFTEN, REGULARLY, TURNED, UPSIDE_DOWN,
    WAYS, noise, voice,
};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;
use z3_engine::fields as at;
use z3_engine::hero::Hero;
use z3_engine::state::numbers::Amount;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Sits, then hops off somewhere.
    pub fn hopper(&mut self, k: usize) {
        /// Turns that each of its pictures stays.
        const STAYS: u8 = 8;
        const LOOKS: u8 = 4;
        /// What it does, in this order.
        const SITS: u8 = 0;
        const HOPS: u8 = 1;
        /// Turns that they take.
        const SITS_FOR: u8 = 48;
        const SPEED: u8 = 16;
        const HOPS_LEAST: u8 = 20;
        const HOPS_LONGER: u8 = 16;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let subtype = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, subtype);
        self.game.set_sprite_graphics(k, subtype / STAYS % LOOKS);
        match self.game.sprite(k).ai_state() {
            SITS if self.game.sprite(k).main_delay() == 0 => {
                self.apply_speed_towards_link(k, SPEED);
                let z_velocity = self.some_turns(HOPS_LEAST, HOPS_LONGER);
                self.game.set_sprite_velocity_z(k, z_velocity);
                self.game.set_sprite_ai_state(k, HOPS);
            }
            HOPS => {
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                }
                self.move_z(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_main_delay(k, SITS_FOR);
                    self.game.set_sprite_ai_state(k, SITS);
                }
            }
            _ => {}
        }
    }

    /// Hops high on long legs.
    pub fn strider(&mut self, k: usize) {
        /// What it does, in this order.
        const SITS: u8 = 0;
        const HOPS: u8 = 1;
        const LANDS_ON: u8 = 2;
        /// Turns that they take.
        const SPLASHES_FOR: u8 = 8;
        /// Turns that each picture stays.
        const STAYS: u8 = 16;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 40;
        const NEAR_Y: u8 = 40;
        const RISES: u8 = 16;
        const LEAPS_BY: u8 = 12;
        const LANDS_ON_RISES: u8 = 12;
        const SPEED: u8 = 32;
        const LANDS_ON_LEAST: u8 = 48;
        const LANDS_ON_LONGER: u8 = 64;
        const SITS_LEAST: u8 = 24;
        const SITS_LONGER: u8 = 8;
        /// After so many times something else happens.
        const TIMES: u8 = 4;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xyz(k);
        let _ = self.bounce_from_tile_collision(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(1));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_velocity_z(k, 0);
        }
        match self.game.sprite(k).ai_state() {
            SITS => {
                const DIR: [u8; 4] = [3, 2, 1, 0];
                const XV: [u8; 4] = [16, 240, 16, 240];
                const YV: [u8; 4] = [16, 16, 240, 240];
                let direction = self.direction_to_face_link(k);
                let (_, dx, dy) = self.direction_and_deltas(k);
                if dx.wrapping_add(NEAR_X) < NEAR_X * 2
                    && dy.wrapping_add(NEAR_Y) < NEAR_Y * 2
                    && self.game.hero().sword_y != Hero::NO_REACH
                    && self.game.sprite(k).z() | self.game.sprite(k).pause() == 0
                    && self.game.hero().layer == self.game.sprite(k).floor()
                    && direction != DIR[usize::from(self.game.hero().facing >> 1)]
                {
                    let (x, y) = self.aim(k, SPEED);
                    self.game.set_sprite_velocity_x(k, x.wrapping_neg());
                    self.game.set_sprite_velocity_y(k, y.wrapping_neg());
                    self.game.set_sprite_velocity_z(k, RISES);
                    self.game.set_sprite_ai_state(k, HOPS);
                    return;
                }
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, HOPS);
                    let hops = self.game.sprite(k).scratch_b().wrapping_add(1);
                    self.game.set_sprite_scratch_b(k, hops);
                    let j = if hops == TIMES {
                        self.game.set_sprite_scratch_b(k, 0);
                        self.game.set_sprite_ai_state(k, LANDS_ON);
                        let timer = self.some_turns(LANDS_ON_LEAST, LANDS_ON_LONGER);
                        self.game.set_sprite_main_delay(k, timer);
                        self.game.set_sprite_velocity_z(k, LEAPS_BY);
                        usize::from(self.is_below_link(k)) * 2
                            + usize::from(self.is_right_of_link(k))
                    } else {
                        let zv = self.some_turns(SITS_LEAST, SITS_LONGER);
                        self.game.set_sprite_velocity_z(k, zv);
                        usize::from(self.random() % WAYS)
                    };
                    self.game.set_sprite_velocity_x(k, XV[j]);
                    self.game.set_sprite_velocity_y(k, YV[j]);
                } else {
                    self.game.set_sprite_graphics(k, delay / STAYS % 2);
                }
            }
            HOPS => {
                if self.game.sprite(k).z() == 0 {
                    self.strider_rests(k);
                } else {
                    self.game.set_sprite_graphics(k, 2);
                }
            }
            LANDS_ON => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.strider_rests(k);
                } else {
                    if self.game.sprite(k).z() == 0 {
                        self.game.set_sprite_velocity_z(k, LANDS_ON_RISES);
                        self.game.set_sprite_z(k, 1);
                        self.game.set_sprite_aux1_delay(k, SPLASHES_FOR);
                    }
                    self.game.set_sprite_graphics(k, 2);
                }
            }
            _ => {}
        }
    }

    /// Waddles, then slides on its belly.
    pub fn penguin(&mut self, k: usize) {
        /// And after a slide: it gets up.
        const IS_TURNING: u8 = 3;
        /// Turns that each wing stays up.
        const FLAPS: u8 = 4;
        /// Ice sprays from so many places, for each way that it slides.
        const PLACES: usize = 4;
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        const WADDLES: u8 = 1;
        const SLIDES: u8 = 2;
        /// Turns that they take.
        const SLIDES_FOR: u8 = 15;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const SIGNED_FIELD_AT: u8 = 5;
        const RISES: i8 = 24;
        if self.game.sprite(k).scratch_f() != 0
            || self.game.sprite(k).wall_collision() & ANY_WAY != 0
        {
            self.game.set_sprite_ai_state(k, LOOKS);
            self.game.set_sprite_velocity_x(k, 0);
            self.game.set_sprite_velocity_y(k, 0);
        }
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xyz(k);
        self.game.set_sprite_signed_field(
            k,
            SpriteField::VelocityZ,
            self.game
                .sprite(k)
                .signed_field(SpriteField::VelocityZ)
                .wrapping_sub(2),
        );
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_velocity_z(k, 0);
            self.game.set_sprite_z(k, 0)
        }
        self.check_tile_collision(k);
        match self.game.sprite(k).ai_state() {
            LOOKS => {
                let d = self.direction_to_face_link(k);
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_ai_state(k, WADDLES)
            }
            WADDLES => {
                if self.is_turn_of(k, OFTEN) {
                    const V: [i8; 6] = [1, -1, 0, 0, 1, -1];
                    const XT: [i8; 4] = [16, -16, 0, 0];
                    const YT: [i8; 4] = [0, 0, 16, -16];
                    let d = self.game.sprite(k).scratch_d() as usize;
                    let mut changed = false;
                    let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
                    if x != XT[d] {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityX,
                            x.wrapping_add(V[d]),
                        );
                        changed = true
                    }
                    let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
                    if y != YT[d] {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityY,
                            y.wrapping_add(V[d + 2]),
                        );
                        changed = true
                    }
                    if !changed {
                        self.game.set_sprite_main_delay(k, SLIDES_FOR);
                        self.game.set_sprite_ai_state(k, SLIDES)
                    }
                }
                self.game
                    .set_sprite_scratch_a(k, self.game.scene().frame / FLAPS % 2)
            }
            SLIDES => {
                const J: [u8; 4] = [4, 4, 3, 2];
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, IS_TURNING)
                } else if delay == SIGNED_FIELD_AT {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES)
                }
                self.game
                    .set_sprite_scratch_a(k, J[(delay / STAYS) as usize])
            }
            IS_TURNING if self.is_turn_of(k, REGULARLY) && self.game.sprite(k).z() == 0 => {
                const GX: [i8; 8] = [4, 4, 4, 4, 0, 4, 8, 12];
                const GY: [i8; 8] = [8, 10, 12, 14, 12, 12, 12, 12];
                let d = self.game.sprite(k).scratch_d();
                let ix = usize::from(self.random()) % PLACES + usize::from(d >= 2) * PLACES;
                let iy = usize::from(self.random()) % PLACES + usize::from(d >= 2) * PLACES;
                self.body()
                    .sprite_garnish_spawn_sparkle_limited(k, GX[ix] as u16, GY[iy] as u16)
            }
            _ => {}
        }
    }

    /// How a [`Self::strider`] gathers for the next hop.
    pub fn strider_rests(&mut self, k: usize) {
        /// What it does, in this order.
        const SITS: u8 = 0;
        const LEAST: u8 = 72;
        const LONGER: u8 = 64;
        self.game.set_sprite_ai_state(k, SITS);
        let delay = self.some_turns(LEAST, LONGER);
        self.game.set_sprite_main_delay(k, delay);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
    }

    /// Bursts out of the floor under the hero, and then hops after them.
    pub fn slime(&mut self, k: usize, speed: u8) {
        /// The engine's number of a box that hurts all around.
        const HURTS_ALL: u8 = 9;
        const TURNS_LOOK: u8 = 8;
        const STAYS_FLAT: u8 = 16;
        /// Turns that it goes on, and then waits, by chance.
        const SHORT: u8 = 64;
        const HOPS_LEAST: u8 = 96;
        const WAITS_LONGER: u8 = 32;
        const WAITS_LEAST: u8 = 64;
        const TURNS_LEAST: u8 = 16;
        /// It moves only for a moment of each of its stretches.
        const BEAT: u8 = 14;
        const STRETCH: u8 = 8;
        const BLINKS: u8 = 0x10;
        /// What it does, in this order.
        const HIDES: u8 = 0;
        const BURSTS_OUT: u8 = 1;
        const HOPS: u8 = 2;
        const SITS: u8 = 3;
        /// Turns that they take.
        const BURSTS_OUT_FOR: u8 = 127;
        const HOPS_PAUSE: u8 = 31;
        const SITS_FOR: u8 = 32;
        const BURSTS_OUT_AGAIN_FOR: u8 = 48;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const SPEED: u8 = 16;
        /// How fast it falls or rises at most.
        const FASTEST: i8 = -64;
        const RISES: i8 = 32;
        const SWINGS: i8 = 8;
        const BELOW: u16 = 8;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() >= HOPS {
            self.check_damage_from_link(k);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            HIDES => {
                let bak = self.game.sprite(k).flags4();
                self.game.set_sprite_flags4(k, bak | HURTS_ALL);
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() | HARMLESS);
                let hit = self.check_damage_to_link(k);
                self.game.set_sprite_flags4(k, bak);
                if hit {
                    self.game.set_sprite_ai_state(k, BURSTS_OUT);
                    self.game.set_sprite_main_delay(k, BURSTS_OUT_FOR);
                    self.game
                        .set_sprite_flags2(k, self.game.sprite(k).flags2() & !HARMLESS);
                    self.set_sprite_x(k, self.game.hero().x);
                    self.set_sprite_y(k, self.game.hero().y.wrapping_add(BELOW));
                    self.game.set_sprite_aux4_delay(k, BURSTS_OUT_AGAIN_FOR);
                    self.game.set_sprite_ignore_projectile(k, 0);
                }
            }
            BURSTS_OUT => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, HOPS);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES);
                    self.apply_speed_towards_link(k, SPEED);
                    self.sfx3(k, voice::SLURPS);
                } else {
                    const G: [u8; 16] = [0, 1, 7, 7, 6, 6, 5, 5, 6, 6, 5, 5, 4, 4, 4, 4];
                    self.game.set_sprite_graphics(k, G[(d / STAYS) as usize]);
                }
            }
            HOPS => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.check_damage_from_link(k);
                    self.move_xy(k);
                    self.check_tile_collision(k);
                    let old = self.game.sprite(k).z();
                    self.move_z(k);
                    let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                    if zv >= FASTEST {
                        self.game.set_sprite_signed_field(
                            k,
                            SpriteField::VelocityZ,
                            zv.wrapping_sub(2),
                        );
                    }
                    let z = self.game.sprite(k).z();
                    if ((z ^ old) as i8) < 0 && (z as i8) < 0 {
                        self.game
                            .set_sprite_signed_field(k, SpriteField::VelocityZ, 0);
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_scratch_c(k, 0);
                        self.game.set_sprite_main_delay(k, HOPS_PAUSE);
                        self.game.set_sprite_head_direction(k, TURNS_LOOK);
                    }
                } else if d == 1 {
                    self.game.set_sprite_main_delay(k, SITS_FOR);
                    self.game.set_sprite_ai_state(k, SITS);
                    self.game.set_sprite_graphics(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, if (d - 1) / STAYS_FLAT == 0 { 0 } else { 1 });
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        if self.game.scene().frame / 2 % 2 == 0 {
                            -SWINGS
                        } else {
                            SWINGS
                        },
                    );
                    self.move_x(k);
                }
            }
            SITS => {
                self.check_damage_to_link(k);
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.apply_speed_towards_link(k, speed);
                    let r = self.random();
                    self.game.set_sprite_aux1_delay(k, (r % SHORT) | HOPS_LEAST);
                    let f = self.game.sprite(k).cel_flags() & !TURNED
                        | if self.game.sprite(k).signed_field(SpriteField::VelocityX) < 0 {
                            MIRRORED
                        } else {
                            0
                        };
                    self.game.set_sprite_cel_flags(k, f);
                }
                if self.game.sprite(k).aux2_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if (s & BEAT) == 0 && self.game.sprite(k).wall_collision() == 0 {
                        self.move_xy(k);
                        let g = self.game.sprite(k).scratch_g().wrapping_add(1);
                        self.game.set_sprite_scratch_g(k, g);
                        if g == self.game.sprite(k).head_direction() {
                            self.game.set_sprite_scratch_g(k, 0);
                            let r = self.random();
                            self.game
                                .set_sprite_aux2_delay(k, r % WAITS_LONGER + WAITS_LEAST);
                            let r = self.random();
                            self.game
                                .set_sprite_head_direction(k, (r % WAITS_LONGER) | TURNS_LEAST);
                        }
                    }
                    self.check_tile_collision(k);
                    self.game.set_sprite_graphics(k, s / STRETCH % 2);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        u8::from(self.game.sprite(k).aux2_delay() & BLINKS != 0),
                    );
                }
            }
            _ => {}
        }
    }

    /// Runs off in hops.
    pub fn squirrel(&mut self, slot: usize) {
        /// Turns that they take.
        const PAUSE: u8 = 12;
        const RISES: u8 = 16;
        if self.return_if_inactive(slot) {
            return;
        }
        self.move_xy(slot);
        self.move_z(slot);
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(slot, 0);
            self.game.set_sprite_velocity_z(slot, RISES);
            self.game.set_sprite_main_delay(slot, PAUSE);
        }
        self.game
            .set_sprite_graphics(slot, u8::from(self.game.sprite(slot).main_delay() != 0));
    }

    /// Struts and hops.
    pub fn ostrich(&mut self, k: usize) {
        /// It pecks when none of these is set in the clock.
        const PECKS: u8 = 0x18;
        const UPRIGHT: u8 = 3;
        const LAST_LOOK: u8 = 3;
        /// What it does, in this order.
        const STRUTS: u8 = 0;
        const HOPS: u8 = 1;
        /// Once in so many turns.
        const EVERY: u8 = 8;
        const SPEED_Y: i8 = -8;
        const SPEED_X: i8 = -16;
        const RISES: i8 = 32;
        const GFX: [u8; 4] = [0, 1, 0, 2];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            STRUTS => {
                self.game.set_sprite_graphics(
                    k,
                    if self.game.scene().frame & PECKS != 0 {
                        UPRIGHT
                    } else {
                        0
                    },
                );
                if self.game.cast().animals_leave != 0 {
                    self.game.set_sprite_ai_state(k, HOPS);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, SPEED_Y);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, SPEED_X);
                }
            }
            HOPS => {
                self.move_xyz(k);
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityZ,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityZ)
                        .wrapping_sub(2),
                );
                if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, RISES);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_subtype2(k, 0);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let a = self.game.sprite(k).scratch_a();
                if s.is_multiple_of(EVERY) && a != LAST_LOOK {
                    self.game.set_sprite_scratch_a(k, a + 1);
                }
                self.game
                    .set_sprite_graphics(k, GFX[self.game.sprite(k).scratch_a() as usize]);
            }
            _ => {}
        }
    }

    /// Pops out of one of its holes.
    pub fn mole(
        &mut self,
        slot: usize,
        checks_hole: &mut impl FnMut(&mut Self, usize),
        is_caught: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What it does, in this order.
        const HIDES: u8 = 0;
        const PEEKS: u8 = 1;
        const LOOKS_OUT: u8 = 2;
        const WATCHES: u8 = 3;
        const GOES_DOWN: u8 = 4;
        const IS_CAUGHT: u8 = 5;
        /// Turns that they take.
        const PEEKS_FOR: u8 = 8;
        const LOOKS_OUT_FOR: u8 = 16;
        const GOES_DOWN_FOR: u8 = 16;
        const HIDES_FOR: u8 = 32;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const RISES: u8 = 64;
        const X_OFFSET: [i8; 4] = [-32, 32, 0, 0];
        const Y_OFFSET: [i8; 4] = [0, 0, -32, 32];
        let state = self.game.sprite(slot).ai_state();
        if self.return_if_inactive(slot) {
            return;
        }
        match state {
            HIDES => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, PEEKS);
                    self.game.set_sprite_main_delay(slot, PEEKS_FOR);
                    let direction = usize::from(self.random() % WAYS);
                    let home_x = u16::from_le_bytes([
                        self.game.sprite(slot).scratch_a(),
                        self.game.sprite(slot).scratch_b(),
                    ]);
                    let home_y = u16::from_le_bytes([
                        self.game.sprite(slot).scratch_c(),
                        self.game.sprite(slot).head_direction(),
                    ]);
                    self.set_sprite_x(slot, home_x.wrapping_add(X_OFFSET[direction] as i16 as u16));
                    self.set_sprite_y(slot, home_y.wrapping_add(Y_OFFSET[direction] as i16 as u16));
                }
            }
            PEEKS => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, LOOKS_OUT);
                    self.game.set_sprite_main_delay(slot, LOOKS_OUT_FOR);
                } else {
                    self.game.set_sprite_graphics(slot, delay / STAYS % 2);
                    checks_hole(self, slot);
                }
            }
            LOOKS_OUT => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, WATCHES);
                    self.game.set_sprite_velocity_z(slot, RISES);
                }
                self.game.set_sprite_graphics(slot, 2);
                checks_hole(self, slot);
            }
            WATCHES => {
                self.check_damage_to_and_from_link(slot);
                self.move_z(slot);
                self.game.set_sprite_velocity_z(
                    slot,
                    self.game.sprite(slot).velocity_z().wrapping_sub(2),
                );
                if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
                    self.game.set_sprite_z(slot, 0);
                    self.game.set_sprite_ai_state(slot, GOES_DOWN);
                    self.game.set_sprite_main_delay(slot, GOES_DOWN_FOR);
                    checks_hole(self, slot);
                }
            }
            GOES_DOWN => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, HIDES);
                    self.game.set_sprite_main_delay(slot, HIDES_FOR);
                } else {
                    self.game.set_sprite_graphics(slot, delay / STAYS % 2);
                }
                checks_hole(self, slot);
            }
            IS_CAUGHT => is_caught(self, slot),
            _ => {}
        }
    }

    /// Flaps on land until it is back in the water.
    pub fn fish(
        &mut self,
        k: usize,
        splashes: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
        spawns: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        /// The engine's numbers of deep water and of shallows.
        const DEEP: u8 = 8;
        const SHALLOW: u8 = 9;
        const WAYS_TO_FLAP: u8 = 8;
        /// The engine's number of what it says.
        const THANKS: u16 = 0x176;
        /// What it does, in this order.
        const BEGINS: u8 = 0;
        const FLAPS: u8 = 1;
        const SWIMS: u8 = 2;
        const JUMPS: u8 = 3;
        const FALLS_IN: u8 = 4;
        /// Turns that they take.
        const CANNOT_BE_TAKEN_FOR: u8 = 48;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const FLAPS_STAYS: u8 = 8;
        const RISES: u8 = 48;
        const SPEED: u8 = 16;
        const FORM: u8 = 3;
        const FLAPS_LEAST: u8 = 16;
        const FLAPS_LONGER: u8 = 16;
        /// Once in so many turns.
        const EVERY: u8 = 8;
        const ASIDE: u8 = 4;
        const XV: [i8; 8] = [0, 12, 16, 12, 0, -12, -16, -12];
        const YV: [i8; 8] = [-16, -12, 0, 12, 16, 12, 0, -12];
        const TAB: [u8; 2] = [2, 0];
        const G: [u8; 3] = [1, 5, 3];
        const G2: [u8; 17] = [5, 5, 6, 6, 5, 5, 4, 4, 3, 7, 7, 8, 8, 7, 7, 8, 8];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            BEGINS => {
                self.check_tile_collision(k);
                if self.game.cast().tile_kind == DEEP {
                    self.game.set_sprite_state(k, GONE);
                } else {
                    self.game.set_sprite_ai_state(k, FLAPS);
                }
            }
            FLAPS => {
                self.return_if_lifted_permissive(k);
                self.bounce_from_tile_collision(k);
                self.move_xyz(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    let tile = self.game.cast().tile_kind;
                    if tile == SHALLOW {
                        splashes(self, k);
                    } else if tile == DEEP {
                        self.game.set_sprite_state(k, GONE);
                        splashes(self, k);
                    }
                    let zv = self.some_turns(FLAPS_LEAST, FLAPS_LONGER);
                    self.game.set_sprite_velocity_z(k, zv);
                    let j = usize::from(self.random() % WAYS_TO_FLAP);
                    self.game.set_sprite_velocity_x(k, XV[j] as u8);
                    self.game.set_sprite_velocity_y(k, YV[j] as u8);
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                    self.game.set_sprite_subtype2(k, FORM);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                if s.is_multiple_of(EVERY) {
                    let j = usize::from(self.game.sprite(k).scratch_d() & 1);
                    let a = self.game.sprite(k).scratch_a();
                    if a != TAB[j] {
                        self.game.set_sprite_scratch_a(
                            k,
                            a.wrapping_add(if j != 0 { u8::MAX } else { 1 }),
                        );
                    }
                }
                self.game.set_sprite_graphics(
                    k,
                    G[usize::from(self.game.sprite(k).scratch_a())]
                        + (self.game.scene().frame / FLAPS_STAYS % 2),
                );
            }
            SWIMS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, JUMPS);
                    self.game.set_sprite_velocity_z(k, RISES);
                    splashes(self, k);
                }
            }
            JUMPS => {
                self.move_z(k);
                let zv = self.game.sprite(k).velocity_z().wrapping_sub(2);
                self.game.set_sprite_velocity_z(k, zv);
                if zv == 0 && self.game.sprite(k).scratch_a() != 0 {
                    self.game.dialogue_mut().number = THANKS;
                    self.show_message_minimal();
                }
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    splashes(self, k);
                    if self.game.sprite(k).scratch_a() != 0
                        && let Some(j) = spawns(self, k)
                    {
                        puts_there(self, j);
                        self.game
                            .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(ASIDE));
                        self.game.set_sprite_stunned(j, u8::MAX);
                        self.game.set_sprite_velocity_z(j, RISES);
                        self.game.set_sprite_aux3_delay(j, CANNOT_BE_TAKEN_FOR);
                        self.apply_speed_towards_link(j, SPEED);
                    }
                    self.game.set_sprite_state(k, GONE);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, G2[usize::from(s / STAYS)]);
            }
            FALLS_IN => {
                if self.game.sprite(k).z() == 0 {
                    self.game.set_sprite_ai_state(k, FLAPS);
                }
                self.move_xy(k);
                self.thrown_sprite_tile_and_sprite_interaction(k);
            }
            _ => {}
        }
    }

    /// Falls and splashes.
    pub fn water_drop(&mut self, k: usize) {
        /// Where the pictures of one that falls begin, and how many there are.
        const FALLING: u8 = 8;
        const FALLING_LOOKS: u8 = 4;
        const LASTS: u8 = 3;
        /// Smaller drops fall around it.
        const WIDE: u8 = 16;
        const MIDDLE: u8 = 4;
        const SPREADS: u8 = 4;
        const FIRST_SPLASH: u8 = 15;
        /// What it does, in this order.
        const FORMS: u8 = 0;
        const HANGS: u8 = 1;
        const SWELLS: u8 = 2;
        const DROPS: u8 = 3;
        const SPLASHES: u8 = 4;
        /// Turns that they take.
        const SWELLS_FOR: u8 = 31;
        const SPLASHES_FOR: u8 = 15;
        const FORMS_FOR: u8 = 64;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const DROPS_STAYS: u8 = 8;
        const LOOK: u8 = 8;
        const FORM: u8 = 5;
        const Y_AT: u8 = 7;
        const LOOKS: u8 = 4;
        const HANGS_LEAST: u8 = 96;
        const HANGS_LONGER: u8 = 64;
        const ABOVE: u16 = 29;
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        match state {
            FORMS => {
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, HANGS);
                    let delay = self.some_turns(HANGS_LEAST, HANGS_LONGER);
                    self.game.set_sprite_main_delay(k, delay);
                    self.game
                        .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
                    self.game
                        .set_sprite_x_high(k, self.game.sprite(k).scratch_b());
                    self.game
                        .set_sprite_y_low(k, self.game.sprite(k).scratch_c());
                    self.game
                        .set_sprite_y_high(k, self.game.sprite(k).head_direction());
                    self.game.set_sprite_subtype2(k, FORM);
                    self.game.set_sprite_graphics(k, LOOK)
                }
            }
            HANGS => {
                if delay == 0 {
                    self.game.set_sprite_main_delay(k, SWELLS_FOR);
                    self.game.set_sprite_ai_state(k, SWELLS)
                }
                let s = self.game.sprite(k).subtype2().wrapping_sub(1);
                self.game.set_sprite_subtype2(k, s);
                if (s as i8) < 0 {
                    self.game.set_sprite_subtype2(k, FORM);
                    self.game.set_sprite_graphics(
                        k,
                        (self.game.sprite(k).graphics().wrapping_add(1) % FALLING_LOOKS) | FALLING,
                    )
                }
            }
            SWELLS => {
                const G: [i8; 8] = [4, 7, 14, 13, 12, 6, 6, 5];
                const X: [i8; 4] = [32, -32, 32, -32];
                const Y: [i8; 4] = [32, 32, -32, -32];
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, DROPS);
                    let j = (self.is_below_link(k) * 2 + self.is_right_of_link(k)) as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j])
                } else {
                    if delay == Y_AT {
                        self.set_sprite_y(k, self.sprite_y(k).wrapping_sub(ABOVE))
                    }
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::Graphics,
                        G[(delay / STAYS) as usize],
                    )
                }
            }
            DROPS => {
                const G: [u8; 4] = [3, 2, 1, 0];
                self.game.set_sprite_ignore_projectile(k, 0);
                let mut disperse = self.check_damage_to_and_from_link(k);
                if !disperse {
                    self.move_xy(k);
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
                        self.game.set_sprite_animation_clock(
                            k,
                            self.game.sprite(k).animation_clock().wrapping_add(1),
                        )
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
                        self.game.set_sprite_animation_clock(
                            k,
                            self.game.sprite(k).animation_clock().wrapping_add(1),
                        )
                    }
                    disperse = self.game.sprite(k).animation_clock() >= LASTS
                }
                if disperse {
                    self.game.set_sprite_ai_state(k, SPLASHES);
                    self.game.set_sprite_main_delay(k, SPLASHES_FOR);
                    self.sfx2(k, noise::PLOPS)
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game
                    .set_sprite_graphics(k, G[(s / DROPS_STAYS % LOOKS) as usize]);
                if self.is_turn_of(k, REGULARLY) {
                    let x = (self.random() % WIDE).wrapping_sub(MIDDLE) as i8;
                    let y = (self.random() % WIDE).wrapping_sub(MIDDLE) as i8;
                    self.spawn_sparkle(k, x, y)
                }
            }
            SPLASHES => {
                if delay == 0 {
                    self.game.set_sprite_animation_clock(k, 0);
                    self.game.set_sprite_ai_state(k, FORMS);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_main_delay(k, FORMS_FOR)
                } else {
                    self.game
                        .set_sprite_graphics(k, (delay / SPREADS) + FIRST_SPLASH)
                }
            }
            _ => {}
        }
    }

    /// Hops about, and snatches something from the hero with its long tongue.
    pub fn snatcher(&mut self, k: usize) {
        const HOPS_X: [i8; 4] = [16, -16, 0, 0];
        const HOPS_Y: [i8; 4] = [0, 0, 16, -16];
        const HIGHER: u8 = 8;
        const UP: u8 = 19;
        const SLURPS: u8 = 0x26;
        /// The engine's numbers of what it can take, and the shield that it can't eat.
        const MONEY: u8 = 3;
        const SHIELD: u8 = 4;
        const BEST_SHIELD: u8 = 3;
        /// What it does, in this order.
        const SITS: u8 = 0;
        const HOPS: u8 = 1;
        const SNATCHES: u8 = 2;
        /// Turns that they take.
        const SNATCHES_FOR: u8 = 95;
        const SITS_FOR: u8 = 16;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u8 = 48;
        const NEAR_Y: u8 = 48;
        const CLOSE_X: u16 = 12;
        const FROM_Y: u16 = 12;
        const WITHIN_Y: u16 = 32;
        const SPEED: u8 = 31;
        const SNATCHES_UNTIL: u8 = 46;
        const SNATCHES_LEAST: u8 = 1;
        const SNATCHES_LONGER: u8 = 4;
        /// After so many times something else happens.
        const TIMES: u8 = 4;
        const BELOW: u8 = 8;
        const T1: [usize; 8] = [0, 24, 24, 24, 0, 48, 48, 48];
        const T0: [usize; 8] = [24, 24, 0, 48, 48, 48, 0, 24];
        const O: [i8; 72] = [
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 12, 16, 24, 32, 32, 24, 16, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, -12, -16, -24, -32, -32, -24, -16, -12, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const G: [u8; 24] = [
            2, 2, 2, 2, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 2, 2,
        ];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            SITS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, HOPS);
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    self.game.set_sprite_scratch_c(k, c);
                    let j = if c == TIMES {
                        self.game.set_sprite_scratch_c(k, 0);
                        self.direction_to_face_link(k)
                    } else {
                        self.random() % WAYS
                    };
                    self.game
                        .set_sprite_velocity_x(k, HOPS_X[j as usize].cast_unsigned());
                    self.game
                        .set_sprite_velocity_y(k, HOPS_Y[j as usize].cast_unsigned());
                    let r = self.random();
                    self.game.set_sprite_velocity_z(k, (r % HIGHER) + UP);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s / STAYS % 2);
            }
            HOPS => {
                self.move_xyz(k);
                self.check_tile_collision(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_velocity_z(k, 0);
                    // Sprite_DirectionToFaceLink supplies the low-byte deltas
                    // used by C's proximity test.  Its Y delta includes the
                    // player's +8 origin adjustment and the sprite Z height.
                    // Calling the route also preserves tmp_counter.
                    let _ = self.direction_to_face_link(k);
                    let sprite_x = self.game.sprite(k).x();
                    let dx = self.game.hero().x.wrapping_sub(sprite_x) as u8;
                    let dy = self
                        .game
                        .hero()
                        .y_low()
                        .wrapping_add(BELOW)
                        .wrapping_add(self.game.sprite(k).z())
                        .wrapping_sub(self.game.sprite(k).y_low());
                    if dx.wrapping_add(NEAR_X) < NEAR_X * 2 && dy.wrapping_add(NEAR_Y) < NEAR_Y * 2
                    {
                        self.game.set_sprite_ai_state(k, SNATCHES);
                        let (xv, yv) = self.aim(k, SPEED);
                        self.game
                            .set_sprite_scratch_d(k, Self::convert_velocity_to_angle(xv, yv) >> 1);
                        self.game.set_sprite_main_delay(k, SNATCHES_FOR);
                        return;
                    }
                    self.game.set_sprite_ai_state(k, SITS);
                    self.game.set_sprite_main_delay(k, SITS_FOR);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s / STAYS % 2);
            }
            SNATCHES => {
                let mut j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, SITS);
                    self.game.set_sprite_main_delay(k, SITS_FOR);
                    self.game.set_sprite_scratch_a(k, 0);
                    self.game.set_sprite_scratch_b(k, 0);
                    self.game.set_sprite_scratch_g(k, 0);
                    return;
                }
                j >>= 2;
                self.game.set_sprite_graphics(k, G[j as usize]);
                let d = self.game.sprite(k).scratch_d() as usize;
                let xo = O[j as usize + T0[d]];
                let yo = O[j as usize + T1[d]];
                self.game.set_sprite_scratch_a(k, xo as u8);
                self.game.set_sprite_scratch_b(k, yo as u8);
                if self.game.sprite(k).scratch_g() == 0
                    && self
                        .game
                        .cast()
                        .x
                        .wrapping_add_signed(xo as i16)
                        .wrapping_sub(self.game.hero().x)
                        .wrapping_add(CLOSE_X)
                        < CLOSE_X * 2
                    && self
                        .game
                        .cast()
                        .y
                        .wrapping_add_signed(yo as i16)
                        .wrapping_sub(self.game.hero().y)
                        .wrapping_add(FROM_Y)
                        < WITHIN_Y
                    && self.game.sprite(k).main_delay() < SNATCHES_UNTIL
                {
                    let p = self.sound_pan(k);
                    self.game.sounds_mut().effect_a = p | SLURPS;
                    let item = self.some_turns(SNATCHES_LEAST, SNATCHES_LONGER);
                    self.game.set_sprite_scratch_e(k, item);
                    self.game.set_sprite_scratch_g(k, item);
                    let addr = match item {
                        1 => at::LINK_ITEM_BOMBS,
                        2 => at::LINK_NUM_ARROWS,
                        MONEY => at::LINK_RUPEES_GOAL,
                        _ => at::LINK_SHIELD_TYPE,
                    };
                    if item == SHIELD {
                        // The shield is remembered on the Pikit so its stolen-item
                        // draw uses the right palette, then removed wholesale from
                        // Link.  Level 3 is intentionally immune to theft.
                        let shield = self.game.get_u8(addr);
                        self.game.set_sprite_subtype(k, shield);
                        if shield != 0 && shield != BEST_SHIELD {
                            self.game.set_u8(addr, 0);
                        } else {
                            self.game.set_sprite_scratch_g(k, 0);
                        }
                    } else if self.game.limits().is_some() {
                        let stolen = [Amount::Bombs, Amount::Arrows, Amount::Money];
                        let stolen = stolen[usize::from(item - 1)];
                        if self.game.amount(stolen) == 0 {
                            self.game.set_sprite_scratch_g(k, 0);
                        }
                        self.game.add_amount(stolen, -1);
                    } else if self.game.get_u8(addr) != 0 {
                        self.game
                            .set_u8(addr, self.game.get_u8(addr).wrapping_sub(1));
                    } else {
                        self.game.set_sprite_scratch_g(k, 0);
                    }
                }
            }
            _ => {}
        }
    }

    /// Wanders about, and bounces like a ball once the hero runs into it.
    pub fn ball(
        &mut self,
        k: usize,
        says: &mut impl FnMut(&mut Self, usize),
        fears: &mut impl FnMut(&mut Self, usize),
    ) {
        /// It is off the ground if any of these is set in its height.
        const FLIES: u8 = 0xfc;
        /// Turns that each of its feet stays.
        const STEP: u8 = 8;
        const SPINS: u32 = 2;
        const SPEED: u8 = 8;
        /// Once in so many turns.
        const EVERY: u8 = 64;
        if self.return_if_inactive(k) {
            return;
        }
        says(self, k);
        self.game.set_sprite_cel_flags(
            k,
            self.game.sprite(k).cel_flags() & !UPSIDE_DOWN | self.game.sprite(k).head_direction(),
        );
        self.move_xyz(k);
        let t = self.check_tile_collision(k);
        if t != 0 {
            let mut sound = false;
            if t & ACROSS == 0 {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityY,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityY)
                        .wrapping_neg(),
                );
                sound = self.game.sprite(k).scratch_e() != 0;
            }
            // C jumps straight to play_sound after a vertical bounce when E
            // is set, leaving x velocity untouched.
            if !sound {
                self.game.set_sprite_signed_field(
                    k,
                    SpriteField::VelocityX,
                    self.game
                        .sprite(k)
                        .signed_field(SpriteField::VelocityX)
                        .wrapping_neg(),
                );
            }
            if self.game.sprite(k).scratch_e() != 0 {
                sound = true;
            }
            if sound {
                self.ball_sounds(k);
            }
        }
        let zv = self
            .game
            .sprite(k)
            .signed_field(SpriteField::VelocityZ)
            .wrapping_sub(1);
        self.game
            .set_sprite_signed_field(k, SpriteField::VelocityZ, zv);
        if self.game.sprite(k).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(k, 0);
            let z = (zv.wrapping_neg() as u8) >> 2;
            self.game.set_sprite_velocity_z(k, z);
            if z & FLIES != 0 {
                self.ball_sounds(k);
            }
            self.ball_slows(k);
        }
        let f = (k as u8) ^ self.game.scene().frame;
        if self.game.sprite(k).scratch_e() == 0 {
            if self.game.sprite(k).head_direction() == 0 {
                fears(self, k);
                self.game.set_sprite_graphics(k, f / STEP % 2);
                if f.is_multiple_of(EVERY) {
                    let x =
                        u16::from_le_bytes([self.random(), self.game.hero().x.to_le_bytes()[1]]);
                    let y =
                        u16::from_le_bytes([self.random(), self.game.hero().y.to_le_bytes()[1]]);
                    let (xv, yv) = self.aim_at_signed(k, x, y, SPEED);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::ScratchB, xv);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::ScratchA, yv);
                    if yv != 0 {
                        let q = (self.game.sprite(k).cel_flags() | MIRRORED)
                            ^ (self.game.sprite(k).velocity_x() >> 1 & MIRRORED);
                        self.game.set_sprite_cel_flags(k, q);
                    }
                }
                self.game
                    .set_sprite_velocity_x(k, self.game.sprite(k).scratch_b());
                self.game
                    .set_sprite_velocity_y(k, self.game.sprite(k).scratch_a());
            } else {
                fears(self, k);
                if f != 0 {
                    self.game.set_sprite_graphics(k, f >> 2 & 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, 0);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, 0);
                } else {
                    self.game.set_sprite_head_direction(k, 0);
                }
            }
        } else if self.game.sprite(k).velocity_x() | self.game.sprite(k).velocity_y() == 0 {
            self.game.set_sprite_scratch_e(k, 0);
        } else {
            self.game.set_sprite_graphics(k, f >> 2 & 1);
            self.game
                .set_sprite_head_direction(k, f << SPINS & UPSIDE_DOWN);
        }
    }

    /// What the ball sounds like on the ground.
    pub fn ball_sounds(&mut self, k: usize) {
        self.sfx3(k, voice::BOUNCES);
    }

    /// Makes the ball a little slower.
    pub fn ball_slows(&mut self, k: usize) {
        let x = self.game.sprite(k).signed_field(SpriteField::VelocityX);
        if x != 0 {
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityX,
                x.wrapping_add(if x < 0 { 2 } else { -2 }),
            );
        }
        let y = self.game.sprite(k).signed_field(SpriteField::VelocityY);
        if y != 0 {
            self.game.set_sprite_signed_field(
                k,
                SpriteField::VelocityY,
                y.wrapping_add(if y < 0 { 2 } else { -2 }),
            );
        }
    }
}
