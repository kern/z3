//! A king with a trident who throws it, comes and goes as a shadow, lets bats
//! of fire circle around him, and breaks the floor.
//!
//! He has slot 0 and the bats have the next eight. Where he goes is where the
//! first serpent would go: see [`SERPENT_AIMS`].

use crate::natives::orbit::{ring, swing};
use crate::natives::words::{
    CIRCLE, GONE, HIT_TURNS, QUARTER, REGULARLY, SOMETIMES, UNTOUCHABLE, WAYS, noise, voice,
};
use crate::natives::{Mind, SERPENT_AIMS};
use z3_engine::characters::sprite::SpriteHooks;

/// What a quest shows and tells while the king fights.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum King {
    /// Speaks as the fight begins.
    Greets,
    /// His song begins.
    Sings,
    /// Speaks once the floor is broken.
    Threatens,
    /// Shakes the whole place, or no longer.
    Shakes(bool),
    /// Lets the floor fall at the next side, if one is left.
    BreaksFloor,
    /// A light goes out, slowly or at once.
    Darkens(bool),
}

/// The numbers of a quest's characters that the king makes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KingsCast {
    /// The king, and he as he is while a blow has stunned him.
    pub king: u8,
    pub stunned: u8,
    /// Trident, bats and fire: the animation clock says which.
    pub weapon: u8,
}

/// What the king does, in this order.
const GREETS: u8 = 0;
const THROWS: u8 = 1;
const AWAITS: u8 = 2;
const CATCHES: u8 = 3;
const LAUGHS: u8 = 4;
const WARPS: u8 = 5;
const IS_GLAD: u8 = 6;
const CALLS_BATS: u8 = 7;
const SENDS_BATS: u8 = 8;
const MOCKS: u8 = 9;
const WARPS_TO_BATS: u8 = 10;
const COMES_BACK: u8 = 11;
const THROWS_FIRE: u8 = 12;
const WARPS_TO_FIRE: u8 = 13;
const APPEARS: u8 = 14;
const JUMPS: u8 = 15;
const STOMPS: u8 = 16;
const FIGHTS_ON: u8 = 17;
const WARPS_IN_DARK: u8 = 18;
const IS_STUNNED: u8 = 19;

/// What he throws and calls, in the animation clock of each.
const TRIDENT: u8 = 2;
const FIRE: u8 = 3;
const BAT: u8 = 4;
const FIRE_IN_THE_DARK: u8 = 5;
/// How much health he keeps in each part of the fight.
const KEEPS_FIRST: u8 = 208;
const KEEPS_SECOND: u8 = 160;
const KEEPS_THIRD: u8 = 96;
/// So many bats circle around him, and they have the slots up to this one.
const BATS: usize = 8;
/// How much his weapons hurt.
const DAMAGE: u8 = 7;
/// His pictures, for each hand that can hold the trident.
const STANDING: [u8; 2] = [2, 10];
const EMPTY_HANDED: [u8; 2] = [0, 8];
const JUMPING: [u8; 2] = [6, 14];
const THROWING: [u8; 2] = [7, 10];
const STUNNED: [u8; 2] = [5, 13];

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Where a bat is while it circles, beside the hand that holds the trident.
    pub fn bat_circles(&mut self, k: usize) {
        const X: [i16; 2] = [20, -18];
        const UP: u16 = 20;
        let hand = usize::from(self.game.sprite(0).scratch_d());
        let (x, y) = ring::place(self.game, k);
        self.set_sprite_x(k, x.wrapping_add_signed(X[hand]));
        self.set_sprite_y(k, y.wrapping_sub(UP));
    }

    /// Whether the one who has a turn is at a place, or almost.
    pub fn is_there(&self, x: u16, y: u16) -> bool {
        /// How far away it still notices someone.
        const NEAR_X: u16 = 4;
        const NEAR_Y: u16 = 4;
        self.game.cast().x.wrapping_sub(x).wrapping_add(NEAR_X) < NEAR_X * 2
            && self.game.cast().y.wrapping_sub(y).wrapping_add(NEAR_Y) < NEAR_Y * 2
    }

    /// Lets eight bats circle around the king.
    pub fn bats_circle(&mut self, _k: usize) {
        const TURNS_BY: u16 = 4;
        const APART: usize = CIRCLE as usize / BATS;
        /// Each of the speeds is for so many steps of the circle.
        const STEP: u16 = 32;
        const BELOW: u16 = 0x80;
        const X: [i8; 16] = [
            0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
        ];
        const Y: [i8; 16] = [
            32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16, 0, 16, 24, 28,
        ];
        let phase = ring::phase(self.game).wrapping_sub(TURNS_BY);
        ring::set_phase(self.game, phase);
        for i in 0..8 {
            let t = phase.wrapping_add((i * APART) as u16) % CIRCLE;
            if self.game.sprite(i + 1).ai_state() != 2 {
                let j = usize::from((t / STEP).wrapping_sub(QUARTER / STEP)) % X.len();
                self.game.set_sprite_velocity_x(i + 1, (X[j] >> 2) as u8);
                self.game.set_sprite_velocity_y(i + 1, (Y[j] >> 2) as u8);
            }
            let x = self
                .sprite_x(0)
                .wrapping_add_signed(swing(t, ring::radius(self.game)) as i16);

            let y = self
                .sprite_y(0)
                .wrapping_add_signed(swing(t.wrapping_add(BELOW), ring::radius(self.game)) as i16);
            ring::set_place(self.game, i + 1, (x, y));
        }
        self.game.cast_mut().counter = BATS as u8;
    }

    /// One more bat.
    pub fn makes_bat(&mut self, k: usize, cast: KingsCast) {
        const HIGHEST: i32 = 8;
        const IS_PROOF: u8 = 0x80;
        const AWAY: u8 = 128;
        /// Turns that they take.
        const PAUSE: u8 = 48;
        const COLOR: u8 = 3;
        const HURTS: u8 = 7;
        if let Some(j) = self.spawn_below(k, cast.weapon, HIGHEST) {
            self.game.set_sprite_animation_clock(j, BAT);
            self.game.set_sprite_cel_flags(j, COLOR);
            self.game.set_sprite_flags3(j, UNTOUCHABLE);
            self.game.set_sprite_flags2(j, 1);
            self.game.set_sprite_deflection_bits(j, IS_PROOF);
            self.game.set_sprite_y_high(j, AWAY);
            self.game.set_sprite_main_delay(j, PAUSE);
            self.game.set_sprite_bump_damage(j, HURTS);
            self.game.set_sprite_ignore_projectile(j, DAMAGE);
        }
    }

    /// A strong blow stuns the king.
    pub fn king_stunned(&mut self, k: usize, cast: KingsCast) {
        const STUNS: u8 = 26;
        /// Turns that they take.
        const IS_STUNNED_FOR: u8 = 127;
        if self.game.sprite(k).hit_timer() & HIT_TURNS == STUNS {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, IS_STUNNED);
            self.game.set_sprite_main_delay(k, IS_STUNNED_FOR);
            self.game.set_sprite_kind(k, cast.stunned);
        }
    }

    /// Throws fire at the hero. The number says which kind.
    pub fn throws_fire(&mut self, k: usize, t: u8, cast: KingsCast) {
        const HIGHEST: i32 = 8;
        const PASSES_ALL: u8 = 0x40;
        const UP: i16 = -16;
        /// Turns that they take.
        const PAUSE: u8 = 16;
        const SPEED: u8 = 32;
        const COLOR: u8 = 3;
        const PARTS: u8 = 0x21;
        const HURTS: u8 = 7;
        self.game.cast_mut().counter = t;
        let Some(j) = self.spawn_below(k, cast.weapon, HIGHEST) else {
            return;
        };
        self.sfx2(k, noise::BURNS);

        self.game.set_sprite_ignore_projectile(j, t);
        self.game.set_sprite_animation_clock(j, t);
        self.game.set_sprite_cel_flags(j, COLOR);
        self.game.set_sprite_flags3(j, UNTOUCHABLE);
        self.game.set_sprite_flags2(j, PARTS);
        self.game.set_sprite_deflection_bits(j, PASSES_ALL);
        self.set_sprite_y(
            j,
            self.sprite_y(j)
                .wrapping_add_signed(if self.game.sprite(k).scratch_d() != 0 {
                    UP
                } else {
                    0
                }),
        );
        self.apply_speed_towards_link(j, SPEED);
        self.game.set_sprite_main_delay(j, PAUSE);
        self.game
            .set_sprite_scratch_a(j, self.game.sprite(0).x_low());
        self.game
            .set_sprite_scratch_b(j, self.game.sprite(0).x_high());
        self.game
            .set_sprite_scratch_c(j, self.game.sprite(0).y_low());
        self.game
            .set_sprite_scratch_e(j, self.game.sprite(0).y_high());
        self.game.set_sprite_bump_damage(j, HURTS);
        self.game.set_sprite_ignore_projectile(j, DAMAGE);
    }

    /// Spins the trident.
    pub fn spins_trident(&mut self, k: usize) {
        /// So many pictures for each hand.
        const ROW: u8 = 8;
        /// Turns that each picture stays.
        const STAYS: u8 = 4;
        const LOOKS: u8 = 8;
        const GF: [u8; 16] = [8, 7, 6, 5, 4, 3, 2, 1, 8, 7, 6, 5, 4, 3, 2, 1];
        const GX: [u8; 16] = [0, 0, 1, 1, 0, 0, 1, 1, 8, 8, 9, 9, 8, 8, 9, 9];
        let j = ((self.game.sprite(k).main_delay() / STAYS % LOOKS)
            + if self.game.sprite(k).scratch_d() != 0 {
                ROW
            } else {
                0
            }) as usize;
        self.game.set_sprite_scratch_g(k, GF[j]);
        self.game.set_sprite_graphics(k, GX[j]);
        self.swishes(k);
    }

    /// Holds the trident.
    pub fn holds_trident(&mut self, k: usize) {
        const HOLDING: [u8; 2] = [9, 10];
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game.set_sprite_scratch_g(k, HOLDING[d]);
        self.game.set_sprite_graphics(k, STANDING[d]);
    }

    /// Goes to one of eight places as a shadow, the other side of the room each time.
    pub fn king_warps(&mut self, k: usize, state: u8) {
        /// Turns that they take.
        const PAUSE: u8 = 48;
        const NEXT: [u8; 32] = [
            4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0,
            1, 2, 3,
        ];
        const Y: [u8; 8] = [0x40, 0x30, 0x30, 0x40, 0xb0, 0xc0, 0xc0, 0xb0];
        const X: [u8; 8] = [0x30, 0x50, 0xa0, 0xc0, 0x40, 0x60, 0x90, 0xb0];
        let j =
            NEXT[((self.random() % WAYS) | self.game.sprite(k).subtype().wrapping_shl(2)) as usize];
        self.game.set_sprite_subtype(k, j);
        self.game.set_u8(SERPENT_AIMS[0], X[j as usize]);
        self.game.set_u8(SERPENT_AIMS[2], Y[j as usize]);
        self.game.set_sprite_ai_state(k, state);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
        self.game.set_sprite_main_delay(k, PAUSE);
        self.sfx3(k, voice::WARPS);
    }

    /// Shakes with laughter.
    pub fn king_laughs(&mut self, k: usize) {
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const H: [u8; 18] = [0, 0, 0, 1, 2, 2, 2, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 16];
        self.game
            .set_sprite_head_direction(k, H[(self.game.sprite(k).main_delay() / STAYS) as usize]);
    }

    /// Does not lose more health than that yet.
    pub fn king_keeps(&mut self, k: usize, floor: u8) {
        if self.game.sprite(k).health() < floor.wrapping_add(1) {
            self.game.set_sprite_health(k, floor);
        }
    }

    /// A sound every 16 turns.
    pub fn swishes(&mut self, k: usize) {
        if self.game.scene().frame.is_multiple_of(SOMETIMES) {
            self.sfx3(k, voice::SWISHES);
        }
    }

    /// What he does once the bats are gone: throws fire, breaks the floor, and hides
    /// in the dark.
    pub fn king_later(
        &mut self,
        k: usize,
        state: u8,
        cast: KingsCast,
        does: &mut impl FnMut(&mut Self, usize, King),
    ) {
        const OTHER_HAND: usize = 3;
        const LOOKS: [u8; 6] = [5, 6, 7, 13, 14, 10];
        /// So many sides of the floor fall.
        const SIDES: u8 = 4;
        const IS_SEEN: std::ops::Range<u8> = 40..72;
        /// Turns that they take.
        const THROWS_FIRE_FOR: u8 = 127;
        const JUMPS_PAUSE: u8 = 32;
        const STOMPS_PAUSE: u8 = 96;
        const DARKENS_FOR: u8 = 224;
        const RISES: u8 = 24;
        const STOMPS_BY: u8 = 160;
        const COLOR: u8 = 5;
        const HEALTH: u8 = 96;
        const THROWS_FIRE_AT: u8 = 66;
        const THROWS_AT: u8 = 52;
        const THROWS_FIRE_UNTIL: u8 = 96;
        const UNTIL: u8 = 72;
        const FIGHTS_ON_UNTIL: u8 = 52;
        let delay = self.game.sprite(k).main_delay();
        match state {
            THROWS_FIRE => {
                if delay == 0 {
                    self.king_warps(k, WARPS_TO_FIRE);
                    return;
                }
                let mut frame = 0usize;
                if delay < THROWS_FIRE_UNTIL {
                    frame = 1;
                    if delay < UNTIL {
                        if delay == THROWS_FIRE_AT {
                            self.throws_fire(k, FIRE, cast);
                        }
                        frame = 2;
                    }
                }
                if self.game.sprite(k).scratch_d() != 0 {
                    frame += OTHER_HAND;
                }
                self.game.set_sprite_graphics(k, LOOKS[frame]);
                if self.game.sprite(k).hit_timer() & HIT_TURNS == 1 {
                    self.game.set_sprite_ai_state(k, JUMPS);
                    self.game.set_sprite_velocity_z(k, RISES);
                    self.game.set_sprite_main_delay(k, 0);
                }
            }
            APPEARS => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                self.holds_trident(k);
                self.game.set_sprite_scratch_g(k, 0);
                if delay == 0 {
                    if self.random() & 1 != 0 {
                        self.king_warps(k, WARPS_TO_FIRE);
                    } else {
                        self.game.set_sprite_main_delay(k, THROWS_FIRE_FOR);
                        self.game.set_sprite_ai_state(k, THROWS_FIRE);
                    }
                } else if delay & 1 != 0 {
                    self.game.set_sprite_graphics(k, u8::MAX);
                }
            }
            JUMPS => {
                if delay != 0 {
                    if delay == 1 {
                        self.game.set_sprite_ai_state(k, STOMPS);
                        self.game.set_sprite_velocity_z(k, STOMPS_BY);
                        return;
                    }
                } else {
                    self.move_z(k);
                    let z = self.game.sprite(k).velocity_z().wrapping_sub(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 0 {
                        self.game.set_sprite_main_delay(k, JUMPS_PAUSE);
                    }
                }
                self.game
                    .set_sprite_graphics(k, JUMPING[self.game.sprite(k).scratch_d() as usize]);
            }
            STOMPS => {
                self.game.camera_mut().shake_y = 0;
                if delay != 0 {
                    if delay == 1 {
                        does(self, k, King::Shakes(false));
                        self.king_warps(k, WARPS_TO_FIRE);
                        self.game.hero_mut().is_held = 0;
                        does(self, k, King::BreaksFloor);
                        if self.game.sprite(k).animation_clock() >= SIDES {
                            self.king_warps(k, WARPS_TO_BATS);
                            self.game.set_sprite_health(k, HEALTH);
                            self.game.set_sprite_aux2_delay(k, DARKENS_FOR);
                            does(self, k, King::Threatens);
                        }
                    } else {
                        self.game.camera_mut().shake_y = if delay.wrapping_sub(1) & 1 != 0 {
                            u16::MAX
                        } else {
                            1
                        };
                        self.game.hero_mut().is_held = 1;
                    }
                } else {
                    self.move_z(k);
                    if (self.game.sprite(k).z() as i8) < 0 {
                        self.game.set_sprite_velocity_z(k, 0);
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_main_delay(k, STOMPS_PAUSE);
                        does(self, k, King::Shakes(true));
                        self.sfx2(k, noise::BURSTS);
                    }
                    self.game
                        .set_sprite_graphics(k, STANDING[self.game.sprite(k).scratch_d() as usize]);
                }
            }
            FIGHTS_ON => {
                self.game
                    .set_sprite_graphics(k, JUMPING[self.game.sprite(k).scratch_d() as usize]);
                if delay == 0 {
                    self.king_warps(k, WARPS_IN_DARK);
                    return;
                } else if delay == THROWS_AT {
                    self.throws_fire(k, FIRE_IN_THE_DARK, cast);
                } else if delay < FIGHTS_ON_UNTIL {
                    self.game
                        .set_sprite_graphics(k, THROWING[self.game.sprite(k).scratch_d() as usize]);
                }
                if !IS_SEEN.contains(&delay) {
                    self.game.set_sprite_ignore_projectile(
                        k,
                        self.game.sprite(k).ignore_projectile().wrapping_add(1),
                    );
                    if delay & 1 != 0 {
                        self.game.set_sprite_graphics(k, u8::MAX);
                    }
                }
                self.king_stunned(k, cast);
            }
            IS_STUNNED => {
                self.game.set_sprite_cel_flags(k, COLOR);
                self.game.set_sprite_flags(k, 2);
                if delay == 0 {
                    self.game.set_sprite_cel_flags(k, 1);
                    self.king_warps(k, WARPS_IN_DARK);
                    self.game.set_sprite_kind(k, cast.king);
                    self.game.set_sprite_hit_timer(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, STUNNED[self.game.sprite(k).scratch_d() as usize]);
                }
            }
            _ => {}
        }
    }

    /// An image that he leaves behind. True in the turns that it is seen.
    pub fn kings_image(&mut self, k: usize) -> bool {
        if self.return_if_inactive(k) {
            return false;
        }
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_state(k, GONE);
        }
        self.game.sprite(k).main_delay() & 1 == 0
    }

    /// A king with a trident. `is_here` says whether the hero is where he fights.
    pub fn trident_king(
        &mut self,
        k: usize,
        cast: KingsCast,
        is_here: bool,
        does: &mut impl FnMut(&mut Self, usize, King),
    ) {
        const DARKENS_AT: u8 = 16;
        const THROWS_IT_AT: u8 = 64;
        const IS_PROOF: u8 = 0x84;
        /// How long he is there after he went somewhere.
        const AWAITS_FOR: u8 = 32;
        const APPEARS_FOR: u8 = 40;
        const FIGHTS_FOR: u8 = 104;
        const IMAGE_FOR: u8 = 24;
        const RADIUS: u8 = 40;
        const CALLS_FROM: u8 = 0xc0;
        /// Turns that they take.
        const THROWS_FOR: u8 = 128;
        const THROWS_PAUSE: u8 = 112;
        const IS_GLAD_FOR: u8 = 127;
        const WARPS_PAUSE: u8 = 24;
        const MOCKS_FOR: u8 = 127;
        /// Turns that each picture stays.
        const STAYS: u8 = 16;
        /// How far away it still notices someone.
        const NEAR: u8 = 32;
        const LOOK: u8 = 15;
        const SPEED: u8 = 31;
        const WARPS_SPEED: u8 = 32;
        const HEALTH: u8 = 100;
        const PARTS: u8 = 4;
        const HURTS: u8 = 7;
        const LOOKS: u8 = 16;
        /// Once in so many turns.
        const EVERY: u8 = 16;
        const SINGS_AT: u8 = 32;
        const GREETS_AT: u8 = 64;
        let state = self.game.sprite(k).ai_state();
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_graphics(k, LOOK);
            self.king_stunned(k, cast);
            self.check_damage_to_and_from_link(k);
            return;
        }
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).aux2_delay() {
            1 => does(self, k, King::Darkens(false)),
            DARKENS_AT => does(self, k, King::Darkens(true)),
            _ => {}
        }
        let (side, delta) = self.beside_link(k);
        const HEAD: [u8; 2] = [2, 0];
        self.game.set_sprite_head_direction(
            k,
            if delta.wrapping_add(NEAR) < NEAR * 2 {
                1
            } else {
                HEAD[side as usize]
            },
        );
        if self.game.sprite(k).aux4_delay() != 0 {
            self.game
                .set_sprite_ignore_projectile(k, self.game.sprite(k).aux4_delay());
            if self.return_if_recoiling(k) {
                return;
            }
            self.game.set_sprite_main_delay(k, 0);
            return;
        }
        if self.game.sprite(k).ignore_projectile() | self.game.hero().is_held == 0 && is_here {
            self.check_damage_to_and_from_link(k);
        }
        self.game.set_sprite_ignore_projectile(k, 0);
        match state {
            GREETS => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, THROWS);
                    self.game.set_sprite_main_delay(k, THROWS_FOR);
                } else if d == SINGS_AT {
                    does(self, k, King::Sings);
                } else if d == GREETS_AT {
                    does(self, k, King::Greets);
                }
            }
            THROWS => {
                self.king_keeps(k, KEEPS_FIRST);
                let d = self.game.sprite(k).main_delay();
                if d < THROWS_IT_AT {
                    if d == 0 {
                        self.king_warps(k, WARPS);
                    } else {
                        self.game.set_sprite_graphics(
                            k,
                            STANDING[self.game.sprite(k).scratch_d() as usize],
                        );
                    }
                } else if d != THROWS_IT_AT {
                    self.spins_trident(k);
                } else {
                    const X: [i8; 2] = [24, -16];
                    const Y: [i8; 2] = [4, 4];
                    const XV: [i8; 16] = [
                        32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16, 0, 16, 24, 28,
                    ];
                    const YV: [i8; 16] = [
                        0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
                    ];
                    self.game.set_sprite_scratch_g(k, 0);
                    if let Some(j) = self.spawn_on_ground(k, cast.weapon) {
                        let side = self.game.sprite(k).scratch_d() as usize;
                        self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(X[side] as i16));
                        self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(Y[side] as i16));
                        self.apply_speed_towards_link(k, SPEED);
                        let a = Self::convert_velocity_to_angle(
                            self.game.sprite(k).velocity_x(),
                            self.game.sprite(k).velocity_y(),
                        )
                        .wrapping_sub(2)
                            % XV.len() as u8;
                        self.game.set_sprite_velocity_x(j, XV[a as usize] as u8);
                        self.game.set_sprite_velocity_y(j, YV[a as usize] as u8);
                        self.game.set_sprite_main_delay(j, THROWS_PAUSE);
                        self.game.set_sprite_animation_clock(j, TRIDENT);
                        self.game.set_sprite_cel_flags(j, 1);
                        self.game.set_sprite_flags2(j, PARTS);
                        self.game.set_sprite_deflection_bits(j, IS_PROOF);
                        self.game.set_sprite_scratch_d(j, 2);
                        self.game.set_sprite_bump_damage(j, HURTS);
                        self.game.set_sprite_ignore_projectile(j, DAMAGE);
                    }
                }
            }
            AWAITS => {
                self.king_keeps(k, KEEPS_FIRST);
                self.game
                    .set_sprite_graphics(k, EMPTY_HANDED[self.game.sprite(k).scratch_d() as usize]);
                if self.game.sprite(k).main_delay() != 0 {
                    self.game.set_sprite_ignore_projectile(
                        k,
                        self.game.sprite(k).ignore_projectile().wrapping_add(1),
                    );
                    if self.game.sprite(k).main_delay() & 1 != 0 {
                        self.game.set_sprite_graphics(k, u8::MAX);
                    }
                }
            }
            CATCHES => {
                self.king_keeps(k, KEEPS_FIRST);
                if self.game.sprite(k).main_delay() != 0 {
                    self.spins_trident(k);
                } else {
                    self.game.set_sprite_ai_state(k, IS_GLAD);
                    self.game.set_sprite_main_delay(k, IS_GLAD_FOR);
                    self.holds_trident(k);
                }
            }
            LAUGHS => {
                self.king_keeps(k, KEEPS_FIRST);
                if self.game.sprite(k).main_delay() != 0 {
                    self.king_laughs(k);
                } else {
                    self.king_warps(k, WARPS);
                }
            }
            WARPS | WARPS_TO_BATS | WARPS_TO_FIRE | WARPS_IN_DARK => {
                if state == WARPS_TO_FIRE {
                    self.game.set_sprite_health(k, HEALTH);
                }
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                let x = u16::from_le_bytes([
                    self.game.get_u8(SERPENT_AIMS[0]),
                    self.game.sprite(k).x_high(),
                ]);
                let y = u16::from_le_bytes([
                    self.game.get_u8(SERPENT_AIMS[2]),
                    self.game.sprite(k).y_high(),
                ]);
                if self.is_there(x, y) {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).subtype() >> 2);
                    let hp = self.game.sprite(k).health();
                    let (ns, delay) = if state == WARPS {
                        (AWAITS, AWAITS_FOR)
                    } else if hp > KEEPS_SECOND {
                        (COMES_BACK, APPEARS_FOR)
                    } else if hp > KEEPS_THIRD {
                        (APPEARS, APPEARS_FOR)
                    } else {
                        (FIGHTS_ON, FIGHTS_FOR)
                    };
                    self.game.set_sprite_ai_state(k, ns);
                    self.game.set_sprite_main_delay(k, delay);
                } else {
                    let (xv, yv) = self.aim_at(k, (x, y), WARPS_SPEED);
                    self.approach_target_speed(k, xv, yv);
                    self.move_xy(k);
                    if self.game.sprite(k).main_delay() == 0 || self.game.scene().frame & 1 != 0 {
                        self.game.set_sprite_graphics(k, u8::MAX);
                        return;
                    }
                    self.game
                        .set_sprite_graphics(k, STANDING[self.game.sprite(k).scratch_d() as usize]);
                    if self.game.scene().frame.is_multiple_of(REGULARLY)
                        && let Some(j) = self.spawn(k, cast.king)
                    {
                        self.game.set_sprite_ignore_projectile(j, IMAGE_FOR);
                        self.game.set_sprite_main_delay(j, WARPS_PAUSE);
                        self.game.set_sprite_ai_state(j, u8::MAX);
                        self.game
                            .set_sprite_graphics(j, self.game.sprite(k).graphics());
                        self.game
                            .set_sprite_head_direction(j, self.game.sprite(k).head_direction());
                    }
                }
            }
            IS_GLAD => {
                self.king_keeps(k, KEEPS_FIRST);
                if self.game.sprite(k).main_delay() == 0 {
                    if self.game.sprite(k).health() > KEEPS_FIRST {
                        self.game.set_sprite_ai_state(k, THROWS);
                        self.game.set_sprite_main_delay(k, THROWS_FOR);
                    } else {
                        self.game.set_sprite_main_delay(k, u8::MAX);
                        self.game.set_sprite_ai_state(k, CALLS_BATS);
                    }
                } else {
                    self.king_laughs(k);
                }
            }
            CALLS_BATS => {
                self.king_keeps(k, KEEPS_SECOND);
                ring::set_radius(self.game, RADIUS);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, SENDS_BATS);
                    self.game.set_sprite_main_delay(k, u8::MAX);
                } else {
                    if d < CALLS_FROM && d.is_multiple_of(EVERY) {
                        self.makes_bat(k, cast);
                    }
                    self.spins_trident(k);
                    self.bats_circle(k);
                }
            }
            SENDS_BATS => {
                const TAB: [i8; 16] = [0, 0, 0, 0, -1, -1, -2, -1, 0, 0, 0, 0, 1, 2, 1, 1];
                const DEL: [u8; 8] = [0x10, 0x30, 0x50, 0x70, 0x90, 0xb0, 0xd0, 0xbd];
                self.king_keeps(k, KEEPS_SECOND);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, MOCKS);
                    self.game.set_sprite_main_delay(k, MOCKS_FOR);
                    self.holds_trident(k);
                    for j in (1..=BATS).rev() {
                        self.game.set_sprite_ai_state(j, AWAITS);
                        self.game.set_sprite_main_delay(j, DEL[j - 1]);
                    }
                } else {
                    let radius = ring::radius(self.game)
                        .wrapping_add_signed(TAB[(d / STAYS % LOOKS) as usize]);
                    ring::set_radius(self.game, radius);
                    self.spins_trident(k);
                    self.bats_circle(k);
                }
            }
            MOCKS => {
                self.king_keeps(k, KEEPS_SECOND);
                if self.game.sprite(k).main_delay() == 0 {
                    self.king_warps(k, WARPS_TO_BATS);
                } else {
                    self.king_laughs(k);
                }
            }
            COMES_BACK => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                self.holds_trident(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, u8::MAX);
                    self.game.set_sprite_ai_state(k, CALLS_BATS);
                } else if self.game.sprite(k).main_delay() & 1 != 0 {
                    self.game.set_sprite_graphics(k, u8::MAX);
                }
            }
            _ => self.king_later(k, state, cast, does),
        }
    }
}
