//! Large and heavy ones: lizards, statues, rocks, towers and the chained.

use crate::natives::trails::{chain_link, set_chain_link};
use crate::natives::words::{
    ANY_WAY, BACK, COLORS, DIES, HARMLESS, IS_HARD, MIRRORED, OFTEN, UNTOUCHABLE, WAYS, noise,
    voice,
};
use crate::natives::{Mind, RING_X, RING_Y};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

/// The engine keeps so many links for each chain. The first is at the one who
/// pulls, and so many follow.
const LINKS: usize = 8;
const FOLLOW: usize = 6;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks and breathes fire.
    pub fn lizard(
        &mut self,
        k: usize,
        turns: &mut impl FnMut(&mut Self, usize),
        spits: &mut impl FnMut(&mut Self, usize),
    ) {
        /// What the engine keeps for its speed at a wall.
        const DEFAULT: u8 = 176;
        /// Only in the middle of such a block does it stop to spit.
        const BLOCK: u8 = 32;
        const MIDDLE: (u8, u8) = (4, 0x1b);
        /// It spits from this turn on, for so many.
        const SPITS_LAST: u8 = 0x20;
        const SPITS_LONG: u8 = 0x30;
        /// What it does, in this order.
        const TURNS: u8 = 0;
        const WALKS: u8 = 1;
        const SPITS: u8 = 2;
        /// Turns that they take.
        const SPITS_FOR: u8 = 111;
        /// It happens once in so many chances.
        const CHANCES: u8 = 4;
        /// Which foot is in front, by the turns that it walks.
        const FOOT: u8 = 4;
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
            TURNS => {
                self.game.set_sprite_ai_state(k, WALKS);
                let d = self.random() % WAYS;
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_flags(k, DEFAULT);
                loop {
                    let j = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j]);
                    if self.check_tile_collision(k) == 0 {
                        break;
                    }
                    self.game.set_sprite_scratch_d(k, (j as u8 + 1) % WAYS);
                }
                turns(self, k);
            }
            WALKS => {
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ BACK);
                    turns(self, k);
                }
                if self.game.sprite(k).x_low() % BLOCK == MIDDLE.0
                    && self.game.sprite(k).y_low() % BLOCK == MIDDLE.1
                    && self.random().is_multiple_of(CHANCES)
                {
                    self.game.set_sprite_main_delay(k, SPITS_FOR);
                    self.game.set_sprite_ai_state(k, SPITS);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let j = ((s & FOOT) | self.game.sprite(k).scratch_d()) as usize;
                self.game.set_sprite_graphics(k, G[j]);
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !MIRRORED | F[j]);
            }
            SPITS => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, TURNS);
                }
                let j = t.wrapping_sub(SPITS_LAST) < SPITS_LONG;
                if j && t & ANY_WAY == 0 {
                    spits(self, k);
                }
                self.game.set_sprite_graphics(
                    k,
                    FG[usize::from(j) * usize::from(WAYS)
                        + self.game.sprite(k).scratch_d() as usize],
                );
            }
            _ => {}
        }
    }

    /// Wakes when it is touched, and hops after the hero.
    pub fn statue(&mut self, slot: usize, stops_dash: &mut impl FnMut(&mut Self)) {
        /// Turns that they take.
        const PAUSE: u8 = 48;
        const NEXT_PAUSE: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 31;
        const FROM_Y: u16 = 48;
        const WITHIN_Y: u16 = 88;
        const RISES: u8 = 16;
        const SPEED: u8 = 12;
        const COLOR: u8 = 0xb;
        const BELOW: u16 = 8;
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
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | UNTOUCHABLE);
            let delay = self.game.sprite(slot).main_delay();
            if delay == 1 {
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !UNTOUCHABLE);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2() & !HARMLESS);
                self.game.set_sprite_cel_flags(slot, COLOR);
            } else {
                if self.is_turn_of(slot, OFTEN)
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
                        .wrapping_add(BELOW)
                        .wrapping_sub(self.game.cast().y)
                        .wrapping_add(FROM_Y)
                        < WITHIN_Y
                    && delay == 0
                {
                    self.game.set_sprite_main_delay(slot, PAUSE);
                    self.sfx2(slot, noise::GRINDS);
                }
                if self.check_damage_same_layer(slot) {
                    self.nullify_hookshot_drag();
                    stops_dash(self);
                }
                let delay = self.game.sprite(slot).main_delay();
                if delay != 0 {
                    self.game.set_sprite_cel_flags(
                        slot,
                        self.game.sprite(slot).cel_flags() ^ (delay >> 1 & COLORS),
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
                self.game.set_sprite_main_delay(slot, NEXT_PAUSE);
                self.game.set_sprite_velocity_z(slot, RISES);
                self.apply_speed_towards_link(slot, SPEED);
            }
        }
    }

    /// Paces along its line and throws.
    pub fn centaur(
        &mut self,
        k: usize,
        throws: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        const THROWS_AT: u8 = 16;
        const BEST_SHIELD: u8 = 3;
        /// What it does, in this order.
        const CHOOSES: u8 = 0;
        const GALLOPS: u8 = 1;
        const THROWS: u8 = 2;
        /// Turns that they take.
        const GALLOPS_FOR: u8 = 80;
        const THROWS_FOR: u8 = 32;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 5;
        const NEAR_Y: u16 = 5;
        const SPEED: u8 = 24;
        const CHOOSES_LEAST: u8 = 16;
        const CHOOSES_LONGER: u8 = 16;
        /// Which foot is in front, by the turns that it walks.
        const FOOT: u8 = 4;
        const ATTACK: [u8; 4] = [5, 2, 8, 10];
        const GFX: [u8; 8] = [3, 0, 6, 9, 4, 1, 7, 10];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        let d = self.direction_to_face_link(k);
        self.game.set_sprite_scratch_d(k, d);
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            CHOOSES => {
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
                    self.game.set_sprite_ai_state(k, GALLOPS);
                    self.game.set_sprite_main_delay(k, GALLOPS_FOR);
                }
                let i = ((self.game.sprite(k).subtype2() & FOOT) | d) as usize;
                self.game.set_sprite_graphics(k, GFX[i]);
            }
            GALLOPS => {
                let mut advance = self.game.sprite(k).main_delay() == 0;
                if !advance {
                    if self.is_turn_of(k, OFTEN) {
                        let x = u16::from_le_bytes([
                            self.game.sprite(k).scratch_a(),
                            self.game.sprite(k).scratch_b(),
                        ]);
                        let y = u16::from_le_bytes([
                            self.game.sprite(k).scratch_c(),
                            self.game.sprite(k).scratch_e(),
                        ]);
                        advance = x.wrapping_sub(self.game.cast().x).wrapping_add(NEAR_X)
                            < NEAR_X * 2
                            && y.wrapping_sub(self.game.cast().y).wrapping_add(NEAR_Y) < NEAR_Y * 2;
                        if !advance {
                            let (xv, yv) = self.aim_at(k, (x, y), SPEED);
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
                                .set_sprite_graphics(k, GFX[((s & FOOT) | d) as usize]);
                        }
                    }
                }
                if advance {
                    self.game.set_sprite_ai_state(k, THROWS);
                    self.game.set_sprite_main_delay(k, THROWS_FOR);
                }
            }
            THROWS => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let next = self.some_turns(CHOOSES_LEAST, CHOOSES_LONGER);
                    self.game.set_sprite_main_delay(k, next);
                    self.game.set_sprite_ai_state(k, CHOOSES);
                    return;
                }
                if delay == THROWS_AT
                    && let Some(j) = throws(self, k)
                    && self.game.pack().shield != BEST_SHIELD
                {
                    self.game.set_sprite_flags5(j, 0);
                }
                self.game.set_sprite_graphics(k, ATTACK[d as usize]);
                let _ = self.check_tile_collision(k) != 0;
            }
            _ => {}
        }
    }

    /// Walks about, and is a rock for a while after a blow.
    pub fn rock_beast(&mut self, k: usize, stops_dash: &mut impl FnMut(&mut Self)) {
        /// What it does, in this order.
        const LOOKS: u8 = 0;
        const WALKS: u8 = 1;
        const IS_ROCK: u8 = 2;
        /// Turns that they take.
        const LOOKS_FOR: u8 = 32;
        const LOOKS_AGAIN_FOR: u8 = 16;
        const IS_ROCK_FOR: u8 = 64;
        const SHAKES_FOR: u8 = 0x40;
        const WALKS_LEAST: u8 = 32;
        const WALKS_LONGER: u8 = 32;
        /// After so many times something else happens.
        const TIMES: u8 = 4;
        const AI_STATE_AT: u8 = 14;
        const AUX2_DELAY_AT: u8 = 0x20;
        const Y_VELOCITY: [i8; 4] = [0, 0, 32, -32];
        const X_VELOCITY: [i8; 4] = [32, -32, 0, 0];
        if self.return_if_inactive(k) {
            return;
        }
        let f = self.game.sprite(k).scratch_f();
        if f == 0 && self.check_damage_from_link(k) & 1 != 0 && self.game.sounds().effect_a == 0 {
            self.sfx2(k, noise::KNOCKS);
        }
        if self.check_damage_same_layer(k) {
            self.nullify_hookshot_drag();
            stops_dash(self);
        }
        if f == AI_STATE_AT {
            self.game.set_sprite_ai_state(k, IS_ROCK);
            self.game.set_sprite_aux1_delay(k, u8::MAX);
            self.game.set_sprite_aux2_delay(k, IS_ROCK_FOR);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            LOOKS if self.game.sprite(k).main_delay() == 0 => {
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() & !HARMLESS);
                self.game.set_sprite_deflection_bits(
                    k,
                    self.game.sprite(k).deflection_bits() & !IS_HARD,
                );
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
                self.game.set_sprite_ai_state(k, WALKS);
                let delay = self.some_turns(WALKS_LEAST, WALKS_LONGER);
                self.game.set_sprite_main_delay(k, delay);
                let b = self.game.sprite(k).scratch_b().wrapping_add(1);
                let direction = if b == TIMES {
                    self.game.set_sprite_scratch_b(k, 0);
                    self.direction_to_face_link(k)
                } else {
                    self.game.set_sprite_scratch_b(k, b);
                    self.random() % WAYS
                };
                self.rock_beast_goes(k, direction, &X_VELOCITY, &Y_VELOCITY);
            }
            WALKS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, LOOKS);
                    self.game.set_sprite_main_delay(k, LOOKS_FOR);
                } else {
                    self.move_xy(k);
                    if self.check_tile_collision(k) != 0 {
                        let direction = self.game.sprite(k).scratch_d() ^ BACK;
                        self.rock_beast_goes(k, direction, &X_VELOCITY, &Y_VELOCITY);
                        // C jumps to the `set_dir` label in case 0, whose
                        // trailing `break` skips the walking-animation update.
                        return;
                    }
                    let subtype = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, subtype);
                    self.game.set_sprite_scratch_a(
                        k,
                        (self.game.sprite(k).scratch_d() << 1) | (subtype >> 2 & 1),
                    );
                }
            }
            IS_ROCK => {
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() | HARMLESS);
                self.game
                    .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | IS_HARD);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | UNTOUCHABLE);
                if self.game.scene().frame & 1 == 0 {
                    let aux1 = self.game.sprite(k).aux1_delay();
                    if aux1 == 0 {
                        self.game.set_sprite_ai_state(k, LOOKS);
                        self.game.set_sprite_main_delay(k, LOOKS_AGAIN_FOR);
                    } else if aux1 == AUX2_DELAY_AT {
                        self.game.set_sprite_aux2_delay(k, SHAKES_FOR);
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
        x_velocity: &[i8; WAYS as usize],
        y_velocity: &[i8; WAYS as usize],
    ) {
        self.game.set_sprite_scratch_d(k, direction);
        let j = usize::from(direction);
        self.game.set_sprite_velocity_x(k, x_velocity[j] as u8);
        self.game.set_sprite_velocity_y(k, y_velocity[j] as u8);
    }

    /// Strains at its chain, and lunges at the hero as far as that goes.
    pub fn chained_beast(&mut self, k: usize) {
        /// It lunges so many times faster than it paces.
        const FASTER: i8 = 4;
        /// What it does, in this order.
        const RESTS: u8 = 0;
        const PACES: u8 = 1;
        const LUNGES: u8 = 2;
        const TUGS: u8 = 3;
        /// Turns that they take.
        const RESTS_FOR: u8 = 32;
        const PACES_PAUSE: u8 = 12;
        const RESTS_AGAIN_FOR: u8 = 48;
        const TUGS_FOR: u8 = 48;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 48;
        const NEAR_Y: u16 = 48;
        const RISES: u8 = 16;
        const SPEED: u8 = 64;
        const PACES_SPEED: u8 = 16;
        const PACES_LEAST: u8 = 16;
        const PACES_LONGER: u8 = 32;
        /// Once in so many turns.
        const EVERY: u8 = 16;
        /// After so many times something else happens.
        const TIMES: u8 = 4;
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.chain_follows(k);
        if self.is_turn_of(k, OFTEN)
            && (self.game.sprite(k).velocity_x() | self.game.sprite(k).velocity_y()) != 0
        {
            let a = Self::convert_velocity_to_angle(
                self.game.sprite(k).velocity_x(),
                self.game.sprite(k).velocity_y(),
            ) % RING_X.len() as u8;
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
        let close = self.game.cast().x.wrapping_sub(x).wrapping_add(NEAR_X) < NEAR_X * 2
            && self.game.cast().y.wrapping_sub(y).wrapping_add(NEAR_Y) < NEAR_Y * 2;
        self.game.set_sprite_animation_clock(k, u8::from(close));
        match self.game.sprite(k).ai_state() {
            RESTS => {
                if self.game.sprite(k).main_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if s == TIMES {
                        let j = usize::from(self.random()) % RING_X.len();
                        self.game.set_sprite_subtype2(k, 0);
                        self.game.set_sprite_ai_state(k, LUNGES);
                        self.game
                            .set_sprite_velocity_x(k, RING_X[j].wrapping_mul(FASTER) as u8);
                        self.game
                            .set_sprite_velocity_y(k, RING_Y[j].wrapping_mul(FASTER) as u8);
                        let _ = self.random();
                        self.apply_speed_towards_link(k, SPEED);
                        self.sfx3(k, voice::ALARMS);
                    } else {
                        let delay = self.some_turns(PACES_LEAST, PACES_LONGER);
                        let j = usize::from(self.random()) % RING_X.len();
                        self.game.set_sprite_main_delay(k, delay);
                        self.game.set_sprite_velocity_x(k, RING_X[j] as u8);
                        self.game.set_sprite_velocity_y(k, RING_Y[j] as u8);
                        self.game.set_sprite_ai_state(k, PACES);
                    }
                } else {
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                }
            }
            PACES => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, RESTS_FOR);
                    self.game.set_sprite_ai_state(k, RESTS);
                }
                if self.game.sprite(k).main_delay().is_multiple_of(EVERY) {
                    self.chain_settles(k);
                }
                if self.game.sprite(k).z() == 0 {
                    self.game.set_sprite_velocity_z(k, RISES);
                }
                if !close {
                    let (xv, yv) = self.aim_at(k, (x, y), PACES_SPEED);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                    self.move_xy(k);
                    self.game.set_sprite_main_delay(k, PACES_PAUSE);
                }
            }
            LUNGES => {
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
                    self.game.set_sprite_ai_state(k, TUGS);
                    self.game.set_sprite_aux1_delay(k, TUGS_FOR);
                }
                self.chain_settles(k);
                self.chain_settles(k);
            }
            TUGS => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game.set_sprite_ai_state(k, RESTS);
                    self.game.set_sprite_main_delay(k, RESTS_AGAIN_FOR);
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
        let mut p = k * LINKS;
        let dx = self.chain_hist_x(p).wrapping_sub(x);
        let dy = self.chain_hist_y(p).wrapping_sub(y);
        p += 1;
        for _ in 0..FOLLOW {
            let x3 = x.wrapping_add(share(dx, M[p % LINKS - 1]));
            let y3 = y.wrapping_add(share(dy, M[p % LINKS - 1]));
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
        const ASIDE: u16 = 8;
        const ABOVE: u16 = 8;
        const BELOW: u16 = 8;
        let mut p = k * LINKS;
        self.set_chain_hist_x(p, self.game.cast().x);
        self.set_chain_hist_y(p, self.game.cast().y);
        for _ in 0..FOLLOW {
            let x = self.chain_hist_x(p).wrapping_sub(self.chain_hist_x(p + 1));
            if (x.wrapping_sub(ASIDE) as i16) >= 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_sub(ASIDE));
            } else if (x.wrapping_add(ASIDE) as i16) < 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_add(ASIDE));
            }
            let y = self.chain_hist_y(p).wrapping_sub(self.chain_hist_y(p + 1));
            if (y.wrapping_sub(ABOVE) as i16) >= 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_sub(ABOVE));
            } else if (y.wrapping_add(BELOW) as i16) < 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_add(BELOW));
            }
            p += 1;
        }
    }

    fn set_chain_hist_x(&mut self, p: usize, v: u16) {
        let (_, y) = chain_link(self.game, p);
        set_chain_link(self.game, p, (v, y));
    }

    fn set_chain_hist_y(&mut self, p: usize, v: u16) {
        let (x, _) = chain_link(self.game, p);
        set_chain_link(self.game, p, (x, v));
    }

    fn chain_hist_x(&self, p: usize) -> u16 {
        chain_link(self.game, p).0
    }

    fn chain_hist_y(&self, p: usize) -> u16 {
        chain_link(self.game, p).1
    }

    /// A part of the tower that was knocked out: bounces about until it breaks.
    pub fn tower_part(&mut self, k: usize) {
        /// After so many bounces it breaks.
        const BREAKS: u8 = 3;
        /// Turns that they take.
        const PAUSE: u8 = 10;
        const RISES: u8 = 16;
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xyz(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_velocity_z(k, RISES);
            self.game.set_sprite_z(k, 0);
        }
        if self.bounce_from_tile_collision(k) != 0 {
            self.sfx2(k, noise::STAMPS);
        }
        if self.game.sprite(k).scratch_g() >= BREAKS {
            self.game.set_sprite_state(k, DIES);
            self.game.set_sprite_main_delay(k, PAUSE);
            self.game.set_sprite_flags5(k, 0);
            self.sfx2(k, noise::CRACKS);
        }
    }

    /// Hops along in one piece, and loses its lowest part with each hit.
    /// Field A counts the parts, and field B says how high one is.
    pub fn tower(&mut self, k: usize, loses_part: &mut impl FnMut(&mut Self, usize)) {
        /// The engine's recoil just after a hit.
        const IS_HIT: u8 = 15;
        const FASTER: i8 = 4;
        /// What it does, in this order.
        const SITS: u8 = 0;
        const HOPS: u8 = 1;
        /// Turns that they take.
        const SITS_FOR: u8 = 15;
        const RISES: u8 = 16;
        const HEALTH: u8 = 17;
        const RECOILS: u8 = 6;
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_a() != 0 && self.game.sprite(k).scratch_f() == IS_HIT {
            self.game.set_sprite_scratch_f(k, RECOILS);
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
                self.game.set_sprite_health(k, HEALTH);
            }
            let xv = self.game.sprite(k).velocity_x();
            let yv = self.game.sprite(k).velocity_y();
            self.game.set_sprite_velocity_x(
                k,
                xv.wrapping_add_signed(if (xv as i8) < 0 { -FASTER } else { FASTER }),
            );
            self.game.set_sprite_velocity_y(
                k,
                yv.wrapping_add_signed(if (yv as i8) < 0 { -FASTER } else { FASTER }),
            );
            loses_part(self, k);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            SITS => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, HOPS);
                    self.game.set_sprite_velocity_z(k, RISES);
                } else {
                    const B: [u8; 8] = [8, 7, 6, 5, 4, 5, 6, 7];
                    self.game.set_sprite_scratch_b(
                        k,
                        B[(self.game.sprite(k).main_delay() >> 1) as usize],
                    );
                }
            }
            HOPS => {
                self.move_xyz(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, SITS);
                    self.game.set_sprite_main_delay(k, SITS_FOR);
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
    let product = (u16::from(magnitude) * u16::from(b)).to_le_bytes()[1];
    if (lo as i8) < 0 {
        !(product as u16)
    } else {
        product as u16
    }
}
