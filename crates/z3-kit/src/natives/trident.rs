//! A king with a trident who throws it, comes and goes as a shadow, lets bats
//! of fire circle around him, and breaks the floor.
//!
//! He has slot 0 and the bats have the next eight. Where he goes is where the
//! first serpent would go: see [`SERPENT_AIMS`].

use super::orbit::{ring, swing};
use super::{Mind, SERPENT_AIMS};
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;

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
        self.game
            .get_u16(at::CUR_SPRITE_X)
            .wrapping_sub(x)
            .wrapping_add(4)
            < 8
            && self
                .game
                .get_u16(at::CUR_SPRITE_Y)
                .wrapping_sub(y)
                .wrapping_add(4)
                < 8
    }

    /// Lets eight bats circle around the king.
    pub fn bats_circle(&mut self, _k: usize) {
        const X: [i8; 16] = [
            0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
        ];
        const Y: [i8; 16] = [
            32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16, 0, 16, 24, 28,
        ];
        let phase = ring::phase(self.game).wrapping_sub(4);
        ring::set_phase(self.game, phase);
        for i in 0..8 {
            let t = phase.wrapping_add((i * 64) as u16) & 0x1ff;
            if self.game.sprite(i + 1).ai_state() != 2 {
                let j = (((t >> 5).wrapping_sub(4)) & 15) as usize;
                self.game.set_sprite_velocity_x(i + 1, (X[j] >> 2) as u8);
                self.game.set_sprite_velocity_y(i + 1, (Y[j] >> 2) as u8);
            }
            let x = self
                .sprite_x(0)
                .wrapping_add_signed(swing(t, ring::radius(self.game)) as i16);

            let y = self
                .sprite_y(0)
                .wrapping_add_signed(swing(t.wrapping_add(0x80), ring::radius(self.game)) as i16);
            ring::set_place(self.game, i + 1, (x, y));
        }
        self.game.set_u8(at::TMP_COUNTER, 8);
    }

    /// One more bat.
    pub fn makes_bat(&mut self, k: usize, cast: KingsCast) {
        if let Some(j) = self.spawn_below(k, cast.weapon, 8) {
            self.game.set_sprite_animation_clock(j, 4);
            self.game.set_sprite_cel_flags(j, 3);
            self.game.set_sprite_flags3(j, 0x40);
            self.game.set_sprite_flags2(j, 1);
            self.game.set_sprite_deflection_bits(j, 0x80);
            self.game.set_sprite_y_high(j, 128);
            self.game.set_sprite_main_delay(j, 48);
            self.game.set_sprite_bump_damage(j, 7);
            self.game.set_sprite_ignore_projectile(j, 7);
        }
    }

    /// A strong blow stuns the king.
    pub fn king_stunned(&mut self, k: usize, cast: KingsCast) {
        if self.game.sprite(k).hit_timer() & 127 == 26 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_ai_state(k, 19);
            self.game.set_sprite_main_delay(k, 127);
            self.game.set_sprite_kind(k, cast.stunned);
        }
    }

    /// Throws fire at the hero. The number says which kind.
    pub fn throws_fire(&mut self, k: usize, t: u8, cast: KingsCast) {
        self.game.set_u8(at::TMP_COUNTER, t);
        let Some(j) = self.spawn_below(k, cast.weapon, 8) else {
            return;
        };
        self.sfx2(k, 0x2a);

        self.game.set_sprite_ignore_projectile(j, t);
        self.game.set_sprite_animation_clock(j, t);
        self.game.set_sprite_cel_flags(j, 3);
        self.game.set_sprite_flags3(j, 0x40);
        self.game.set_sprite_flags2(j, 0x21);
        self.game.set_sprite_deflection_bits(j, 0x40);
        self.set_sprite_y(
            j,
            self.sprite_y(j)
                .wrapping_add_signed(if self.game.sprite(k).scratch_d() != 0 {
                    -16
                } else {
                    0
                }),
        );
        self.apply_speed_towards_link(j, 32);
        self.game.set_sprite_main_delay(j, 16);
        self.game
            .set_sprite_scratch_a(j, self.game.sprite(0).x_low());
        self.game
            .set_sprite_scratch_b(j, self.game.sprite(0).x_high());
        self.game
            .set_sprite_scratch_c(j, self.game.sprite(0).y_low());
        self.game
            .set_sprite_scratch_e(j, self.game.sprite(0).y_high());
        self.game.set_sprite_bump_damage(j, 7);
        self.game.set_sprite_ignore_projectile(j, 7);
    }

    /// Spins the trident.
    pub fn spins_trident(&mut self, k: usize) {
        const GF: [u8; 16] = [8, 7, 6, 5, 4, 3, 2, 1, 8, 7, 6, 5, 4, 3, 2, 1];
        const GX: [u8; 16] = [0, 0, 1, 1, 0, 0, 1, 1, 8, 8, 9, 9, 8, 8, 9, 9];
        let j = ((self.game.sprite(k).main_delay() >> 2 & 7)
            + if self.game.sprite(k).scratch_d() != 0 {
                8
            } else {
                0
            }) as usize;
        self.game.set_sprite_scratch_g(k, GF[j]);
        self.game.set_sprite_graphics(k, GX[j]);
        self.swishes(k);
    }

    /// Holds the trident.
    pub fn holds_trident(&mut self, k: usize) {
        let d = self.game.sprite(k).scratch_d() as usize;
        self.game.set_sprite_scratch_g(k, [9, 10][d]);
        self.game.set_sprite_graphics(k, [2, 10][d]);
    }

    /// Goes to one of eight places as a shadow, the other side of the room each time.
    pub fn king_warps(&mut self, k: usize, state: u8) {
        const NEXT: [u8; 32] = [
            4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 4, 5, 6, 7, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0,
            1, 2, 3,
        ];
        const Y: [u8; 8] = [0x40, 0x30, 0x30, 0x40, 0xb0, 0xc0, 0xc0, 0xb0];
        const X: [u8; 8] = [0x30, 0x50, 0xa0, 0xc0, 0x40, 0x60, 0x90, 0xb0];
        let j =
            NEXT[((self.random() & 3) | self.game.sprite(k).subtype().wrapping_shl(2)) as usize];
        self.game.set_sprite_subtype(k, j);
        self.game.set_u8(SERPENT_AIMS[0], X[j as usize]);
        self.game.set_u8(SERPENT_AIMS[2], Y[j as usize]);
        self.game.set_sprite_ai_state(k, state);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
        self.game.set_sprite_main_delay(k, 48);
        self.sfx3(k, 0x28);
    }

    /// Shakes with laughter.
    pub fn king_laughs(&mut self, k: usize) {
        const H: [u8; 18] = [0, 0, 0, 1, 2, 2, 2, 1, 0, 0, 0, 1, 1, 1, 1, 1, 0, 16];
        self.game
            .set_sprite_head_direction(k, H[(self.game.sprite(k).main_delay() >> 3) as usize]);
    }

    /// Does not lose more health than that yet.
    pub fn king_keeps(&mut self, k: usize, floor: u8) {
        if self.game.sprite(k).health() < floor.wrapping_add(1) {
            self.game.set_sprite_health(k, floor);
        }
    }

    /// A sound every 16 turns.
    pub fn swishes(&mut self, k: usize) {
        if self.game.get_u8(at::FRAME_COUNTER) & 15 == 0 {
            self.sfx3(k, 6);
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
        let delay = self.game.sprite(k).main_delay();
        match state {
            12 => {
                if delay == 0 {
                    self.king_warps(k, 13);
                    return;
                }
                let mut frame = 0usize;
                if delay < 96 {
                    frame = 1;
                    if delay < 72 {
                        if delay == 66 {
                            self.throws_fire(k, 3, cast);
                        }
                        frame = 2;
                    }
                }
                if self.game.sprite(k).scratch_d() != 0 {
                    frame += 3;
                }
                self.game
                    .set_sprite_graphics(k, [5, 6, 7, 13, 14, 10][frame]);
                if self.game.sprite(k).hit_timer() & 127 == 1 {
                    self.game.set_sprite_ai_state(k, 15);
                    self.game.set_sprite_velocity_z(k, 24);
                    self.game.set_sprite_main_delay(k, 0);
                }
            }
            14 => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                self.holds_trident(k);
                self.game.set_sprite_scratch_g(k, 0);
                if delay == 0 {
                    if self.random() & 1 != 0 {
                        self.king_warps(k, 13);
                    } else {
                        self.game.set_sprite_main_delay(k, 127);
                        self.game.set_sprite_ai_state(k, 12);
                    }
                } else if delay & 1 != 0 {
                    self.game.set_sprite_graphics(k, 255);
                }
            }
            15 => {
                if delay != 0 {
                    if delay == 1 {
                        self.game.set_sprite_ai_state(k, 16);
                        self.game.set_sprite_velocity_z(k, 160);
                        return;
                    }
                } else {
                    self.move_z(k);
                    let z = self.game.sprite(k).velocity_z().wrapping_sub(1);
                    self.game.set_sprite_velocity_z(k, z);
                    if z == 0 {
                        self.game.set_sprite_main_delay(k, 32);
                    }
                }
                self.game
                    .set_sprite_graphics(k, [6, 14][self.game.sprite(k).scratch_d() as usize]);
            }
            16 => {
                self.game.set_u16(at::BG1_Y_OFFSET, 0);
                if delay != 0 {
                    if delay == 1 {
                        does(self, k, King::Shakes(false));
                        self.king_warps(k, 13);
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
                        does(self, k, King::BreaksFloor);
                        if self.game.sprite(k).animation_clock() >= 4 {
                            self.king_warps(k, 10);
                            self.game.set_sprite_health(k, 96);
                            self.game.set_sprite_aux2_delay(k, 224);
                            does(self, k, King::Threatens);
                        }
                    } else {
                        self.game.set_u16(
                            at::BG1_Y_OFFSET,
                            if delay.wrapping_sub(1) & 1 != 0 {
                                u16::MAX
                            } else {
                                1
                            },
                        );
                        self.game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 1);
                    }
                } else {
                    self.move_z(k);
                    if (self.game.sprite(k).z() as i8) < 0 {
                        self.game.set_sprite_velocity_z(k, 0);
                        self.game.set_sprite_z(k, 0);
                        self.game.set_sprite_main_delay(k, 96);
                        does(self, k, King::Shakes(true));
                        self.sfx2(k, 0xc);
                    }
                    self.game
                        .set_sprite_graphics(k, [2, 10][self.game.sprite(k).scratch_d() as usize]);
                }
            }
            17 => {
                self.game
                    .set_sprite_graphics(k, [6, 14][self.game.sprite(k).scratch_d() as usize]);
                if delay == 0 {
                    self.king_warps(k, 18);
                    return;
                } else if delay == 52 {
                    self.throws_fire(k, 5, cast);
                } else if delay < 52 {
                    self.game
                        .set_sprite_graphics(k, [7, 10][self.game.sprite(k).scratch_d() as usize]);
                }
                if !(40..72).contains(&delay) {
                    self.game.set_sprite_ignore_projectile(
                        k,
                        self.game.sprite(k).ignore_projectile().wrapping_add(1),
                    );
                    if delay & 1 != 0 {
                        self.game.set_sprite_graphics(k, 255);
                    }
                }
                self.king_stunned(k, cast);
            }
            19 => {
                self.game.set_sprite_cel_flags(k, 5);
                self.game.set_sprite_flags(k, 2);
                if delay == 0 {
                    self.game.set_sprite_cel_flags(k, 1);
                    self.king_warps(k, 18);
                    self.game.set_sprite_kind(k, cast.king);
                    self.game.set_sprite_hit_timer(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, [5, 13][self.game.sprite(k).scratch_d() as usize]);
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
            self.game.set_sprite_state(k, 0);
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
        let state = self.game.sprite(k).ai_state();
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_graphics(k, 15);
            self.king_stunned(k, cast);
            self.check_damage_to_and_from_link(k);
            return;
        }
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).aux2_delay() {
            1 => does(self, k, King::Darkens(false)),
            16 => does(self, k, King::Darkens(true)),
            _ => {}
        }
        let (side, delta) = self.beside_link(k);
        const HEAD: [u8; 2] = [2, 0];
        self.game.set_sprite_head_direction(
            k,
            if delta.wrapping_add(32) < 64 {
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
        if self.game.sprite(k).ignore_projectile() | self.game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
            == 0
            && is_here
        {
            self.check_damage_to_and_from_link(k);
        }
        self.game.set_sprite_ignore_projectile(k, 0);
        match state {
            0 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 128);
                } else if d == 32 {
                    does(self, k, King::Sings);
                } else if d == 64 {
                    does(self, k, King::Greets);
                }
            }
            1 => {
                self.king_keeps(k, 208);
                let d = self.game.sprite(k).main_delay();
                if d < 64 {
                    if d == 0 {
                        self.king_warps(k, 5);
                    } else {
                        self.game.set_sprite_graphics(
                            k,
                            [2, 10][self.game.sprite(k).scratch_d() as usize],
                        );
                    }
                } else if d != 64 {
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
                        self.apply_speed_towards_link(k, 31);
                        let a = Self::convert_velocity_to_angle(
                            self.game.sprite(k).velocity_x(),
                            self.game.sprite(k).velocity_y(),
                        )
                        .wrapping_sub(2)
                            & 15;
                        self.game.set_sprite_velocity_x(j, XV[a as usize] as u8);
                        self.game.set_sprite_velocity_y(j, YV[a as usize] as u8);
                        self.game.set_sprite_main_delay(j, 112);
                        self.game.set_sprite_animation_clock(j, 2);
                        self.game.set_sprite_cel_flags(j, 1);
                        self.game.set_sprite_flags2(j, 4);
                        self.game.set_sprite_deflection_bits(j, 0x84);
                        self.game.set_sprite_scratch_d(j, 2);
                        self.game.set_sprite_bump_damage(j, 7);
                        self.game.set_sprite_ignore_projectile(j, 7);
                    }
                }
            }
            2 => {
                self.king_keeps(k, 208);
                self.game
                    .set_sprite_graphics(k, [0, 8][self.game.sprite(k).scratch_d() as usize]);
                if self.game.sprite(k).main_delay() != 0 {
                    self.game.set_sprite_ignore_projectile(
                        k,
                        self.game.sprite(k).ignore_projectile().wrapping_add(1),
                    );
                    if self.game.sprite(k).main_delay() & 1 != 0 {
                        self.game.set_sprite_graphics(k, 255);
                    }
                }
            }
            3 => {
                self.king_keeps(k, 208);
                if self.game.sprite(k).main_delay() != 0 {
                    self.spins_trident(k);
                } else {
                    self.game.set_sprite_ai_state(k, 6);
                    self.game.set_sprite_main_delay(k, 127);
                    self.holds_trident(k);
                }
            }
            4 => {
                self.king_keeps(k, 208);
                if self.game.sprite(k).main_delay() != 0 {
                    self.king_laughs(k);
                } else {
                    self.king_warps(k, 5);
                }
            }
            5 | 10 | 13 | 18 => {
                if state == 13 {
                    self.game.set_sprite_health(k, 100);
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
                    let (ns, delay) = if state == 5 {
                        (2, 32)
                    } else if hp >= 161 {
                        (11, 40)
                    } else if hp >= 97 {
                        (14, 40)
                    } else {
                        (17, 104)
                    };
                    self.game.set_sprite_ai_state(k, ns);
                    self.game.set_sprite_main_delay(k, delay);
                } else {
                    let (xv, yv) = self.aim_at(k, (x, y), 32);
                    self.approach_target_speed(k, xv, yv);
                    self.move_xy(k);
                    if self.game.sprite(k).main_delay() == 0
                        || self.game.get_u8(at::FRAME_COUNTER) & 1 != 0
                    {
                        self.game.set_sprite_graphics(k, 255);
                        return;
                    }
                    self.game
                        .set_sprite_graphics(k, [2, 10][self.game.sprite(k).scratch_d() as usize]);
                    if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0
                        && let Some(j) = self.spawn(k, cast.king)
                    {
                        self.game.set_sprite_ignore_projectile(j, 24);
                        self.game.set_sprite_main_delay(j, 24);
                        self.game.set_sprite_ai_state(j, 255);
                        self.game
                            .set_sprite_graphics(j, self.game.sprite(k).graphics());
                        self.game
                            .set_sprite_head_direction(j, self.game.sprite(k).head_direction());
                    }
                }
            }
            6 => {
                self.king_keeps(k, 208);
                if self.game.sprite(k).main_delay() == 0 {
                    if self.game.sprite(k).health() >= 209 {
                        self.game.set_sprite_ai_state(k, 1);
                        self.game.set_sprite_main_delay(k, 128);
                    } else {
                        self.game.set_sprite_main_delay(k, 255);
                        self.game.set_sprite_ai_state(k, 7);
                    }
                } else {
                    self.king_laughs(k);
                }
            }
            7 => {
                self.king_keeps(k, 160);
                ring::set_radius(self.game, 40);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 8);
                    self.game.set_sprite_main_delay(k, 255);
                } else {
                    if d < 0xc0 && d & 15 == 0 {
                        self.makes_bat(k, cast);
                    }
                    self.spins_trident(k);
                    self.bats_circle(k);
                }
            }
            8 => {
                const TAB: [i8; 16] = [0, 0, 0, 0, -1, -1, -2, -1, 0, 0, 0, 0, 1, 2, 1, 1];
                const DEL: [u8; 8] = [0x10, 0x30, 0x50, 0x70, 0x90, 0xb0, 0xd0, 0xbd];
                self.king_keeps(k, 160);
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 9);
                    self.game.set_sprite_main_delay(k, 127);
                    self.holds_trident(k);
                    for j in (1..=8).rev() {
                        self.game.set_sprite_ai_state(j, 2);
                        self.game.set_sprite_main_delay(j, DEL[j - 1]);
                    }
                } else {
                    let radius =
                        ring::radius(self.game).wrapping_add_signed(TAB[(d >> 4 & 15) as usize]);
                    ring::set_radius(self.game, radius);
                    self.spins_trident(k);
                    self.bats_circle(k);
                }
            }
            9 => {
                self.king_keeps(k, 160);
                if self.game.sprite(k).main_delay() == 0 {
                    self.king_warps(k, 10);
                } else {
                    self.king_laughs(k);
                }
            }
            11 => {
                self.game.set_sprite_ignore_projectile(
                    k,
                    self.game.sprite(k).ignore_projectile().wrapping_add(1),
                );
                self.holds_trident(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_sprite_ai_state(k, 7);
                } else if self.game.sprite(k).main_delay() & 1 != 0 {
                    self.game.set_sprite_graphics(k, 255);
                }
            }
            _ => self.king_later(k, state, cast, does),
        }
    }
}
