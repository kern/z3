//! A beast in a shell with two more heads on long necks. Without them it leaves
//! the shell and hunts as a serpent.
//!
//! The one in the shell has slot 0, the heads have slots 1 and 2.

use super::places::Places;
use super::{CHAIN_X, CHAIN_Y, Mind};
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;

/// What a quest shows while one of the heads is there.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Head {
    /// Its breath glitters at a place next to it.
    Breathes(i8, i8),
    /// Breathes out what hurts.
    Exhales,
    /// The shell takes the color of the head that was hurt, or its own again.
    Colors(bool),
}

/// The bytes of a neck: how far each of nine parts of each head is out, and
/// which way.
const NECK_ANGLE: at::Field = at::ALT_SPRITE_TYPE;
const NECK_TURN: at::Field = at::ALT_SPRITE_X_HI;
const NECK_LENGTH: at::Field = at::ALT_SPRITE_Y_HI;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Lets all 128 places of a trail be where someone is.
    pub fn trail_begins(&mut self, k: usize) {
        for i in 0..128 {
            self.game.set_u8(CHAIN_X + i, self.game.sprite(k).x_low());
            self.game
                .set_u8(CHAIN_X + 128 + i, self.game.sprite(k).x_high());
            self.game.set_u8(CHAIN_Y + i, self.game.sprite(k).y_low());
            self.game
                .set_u8(CHAIN_Y + 128 + i, self.game.sprite(k).y_high());
        }
    }

    /// Notes the place, which the necks hang on.
    pub fn notes_place(&mut self, k: usize) {
        self.game
            .set_sprite_scratch_a(k, self.game.sprite(k).x_low());
        self.game
            .set_sprite_scratch_b(k, self.game.sprite(k).x_high());
        self.game
            .set_sprite_scratch_c(k, self.game.sprite(k).y_low());
        self.game
            .set_sprite_scratch_g(k, self.game.sprite(k).y_high());
    }

    /// Goes back to the place that was noted.
    pub fn goes_back(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ])
        .wrapping_add(12);
        self.set_sprite_y(k, y);
    }

    /// Wags the tail behind the shell.
    pub fn shell_wags(&mut self, _k: usize) {
        if self.game.shell_delay() == 0 {
            let v = self.game.shell_clock().wrapping_add(1);
            self.game.set_shell_clock(v);
            if v & 3 == 0 {
                let j = self.game.shell_direction() & 1;
                let p = self
                    .game
                    .shell_bend()
                    .wrapping_add(if j != 0 { 255 } else { 1 });
                self.game.set_shell_bend(p);
                if p == if j != 0 { 0 } else { 6 } {
                    self.game
                        .set_shell_direction(self.game.shell_direction().wrapping_add(1));
                    self.game.set_shell_delay(8);
                }
            }
        } else {
            self.game
                .set_shell_delay(self.game.shell_delay().wrapping_sub(1));
        }
    }

    /// Throws back whoever runs into the shell.
    pub fn shell_bumps(&mut self, k: usize) {
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ]);
        if x.wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
            .wrapping_add(40)
            < 80
            && y.wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                .wrapping_add(16)
                < 64
            && (self.game.get_u8(at::COUNTDOWN_FOR_BLINK)
                | self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE))
                == 0
        {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 8);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
            let (xv, yv) = self.aim(k, 32);
            self.game.set_u8(at::LINK_ACTUAL_VEL_X, xv);
            self.game.set_u8(at::LINK_ACTUAL_VEL_Y, yv);
        }
    }

    /// A neck bursts, part by part.
    pub fn neck_bursts(&mut self, k: usize) {
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_main_delay(k, 12);
            if self.game.sprite(k).subtype2() == 1 {
                self.game.set_sprite_state(k, 0);
            }
            self.game
                .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_sub(1));
            self.game.set_u8(
                at::CUR_SPRITE_X,
                self.game
                    .get_u8(at::CUR_SPRITE_X)
                    .wrapping_add(self.game.get_u8(at::BACK_SCROLL_X)),
            );
            self.game.set_u8(
                at::CUR_SPRITE_Y,
                self.game
                    .get_u8(at::CUR_SPRITE_Y)
                    .wrapping_add(self.game.get_u8(at::BACK_SCROLL_Y)),
            );
            self.bursts(k);
        }
    }

    /// Prepares the one in the shell.
    pub fn shell_begins(&mut self, k: usize) {
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(8));
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(16));
        self.notes_place(k);
        self.game.set_shell_bend(0);
        self.game.set_shell_direction(0);
        self.game.set_shell_delay(0);
        self.game
            .set_shell_tail_phase(self.game.shell_tail_phase() & 0xff00);
        self.game.set_shell_ready(0);
        self.game.set_shell_startup_delay(255);
        self.goes_back(k);
    }

    /// Prepares the necks of both heads.
    pub fn neck_begins(&mut self, k: usize) {
        for j in (0..=0x1a).rev() {
            self.game.set_u8(NECK_ANGLE + j, 0x40);
            self.game.set_u8(NECK_TURN + j, 0);
            self.game.set_u8(NECK_LENGTH + j, 0);
        }
        self.game.set_sprite_subtype2(k, 1);
        self.notes_place(k);
    }

    /// The one in the shell: walks about, and lunges now and then. Without the
    /// other heads it leaves the shell, which `shell_ready` says.
    pub fn shelled_beast(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            let a = self.game.sprite(k).ai_state();
            self.game.set_u8(at::FLAG_BLOCK_LINK_MENU, a);
            let d = self.game.sprite(k).main_delay();
            if d == 0 {
                self.game.set_shell_ready(1);
                self.trail_begins(k);
                self.game.set_sprite_subtype2(k, 0);
                self.game.set_sprite_head_direction(k, 0);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                self.game.set_sprite_deflection_bits(k, 0x80);
                self.game.set_sprite_ai_state(k, 0);
                self.game.set_sprite_scratch_d(k, 0);
                self.game.set_sprite_animation_clock(k, 16);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
                self.game.set_sprite_scratch_a(k, 128);
                self.game.set_u8(at::DUNG_FLOOR_Y_VEL + 1, 255);
            } else if d < 0xe0 {
                if d & 3 == 0 {
                    self.sfx2(k, 0xc);
                }
                if d & 1 == 0 {
                    const O: [i8; 8] = [0, 8, 16, 24, -24, -16, -8, 0];
                    let rx = (self.random() & 7) as usize;
                    let ry = (self.random() & 7) as usize;
                    self.game.set_u16(
                        at::CUR_SPRITE_X,
                        self.sprite_x(k).wrapping_add_signed(O[rx] as i16),
                    );
                    self.game.set_u16(
                        at::CUR_SPRITE_Y,
                        self.sprite_y(k)
                            .wrapping_add_signed(O[ry] as i16)
                            .wrapping_sub(8),
                    );
                    self.bursts_quietly(k);
                }
                self.game.set_sprite_head_direction(k, 255);
            } else if d < 255 {
                if d & 3 == 0 {
                    self.game.set_u16(at::DUNG_FLOOR_Y_VEL, u16::MAX);
                    self.game.set_u8(at::DUNG_HDR_COLLISION_2_MIRROR, 1);
                }
                self.game.set_sprite_velocity_y(k, 248);
                self.move_y(k);
                self.notes_place(k);
                self.game
                    .set_sprite_scratch_c(k, self.game.sprite(k).y_low().wrapping_sub(12));
                self.game
                    .set_shell_tail_phase(self.game.shell_tail_phase().wrapping_add(2));
            }
            return;
        }
        if (self.game.sprite(1).state() | self.game.sprite(2).state()) == 0
            && self.game.sprite(k).ai_state() < 2
        {
            self.game.set_sprite_main_delay(k, 255);
            self.game.set_sprite_ai_state(k, 255);
            self.game.set_u8(at::SOUND_EFFECT_2, 0x22);
            return;
        }
        self.shell_wags(k);
        self.shell_bumps(k);
        self.check_damage_to_and_from_link(k);
        if self.game.get_u8(at::FRAME_COUNTER) & 63 == 0 {
            let (a, b) = self.beside_link(k);
            self.game.set_sprite_graphics(
                k,
                if b.wrapping_add(24) < 48 {
                    0
                } else if a != 0 {
                    1
                } else {
                    7
                },
            );
        }
        if self.game.shell_startup_delay() != 0 {
            if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                self.game
                    .set_shell_startup_delay(self.game.shell_startup_delay().wrapping_sub(1));
            }
            return;
        }
        if (self.game.sprite(1).state() != 0 && self.game.sprite(1).ai_state() == 3)
            || (self.game.sprite(2).state() != 0 && self.game.sprite(2).ai_state() == 3)
        {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let j = self.random() & 3;
                    if self.game.sprite(k).subtype() & 0x7f == j {
                        return;
                    }
                    let a = self.game.sprite(k).animation_clock().wrapping_add(1);
                    self.game.set_sprite_animation_clock(k, a);
                    if a == 2 {
                        self.game.set_sprite_animation_clock(k, 0);
                        self.game.set_sprite_ai_state(k, 2);
                        self.game.set_sprite_main_delay(k, 80);
                        return;
                    }
                    self.game
                        .set_shell_target_x_low([0x60, 0x78, 0x78, 0x90][j as usize]);
                    self.game
                        .set_shell_target_y_low([0x80, 0x70, 0x60, 0x80][j as usize]);
                    let r = self.random();
                    self.game
                        .set_sprite_subtype(k, j + u8::from(r & 3 == 0) * 0x80);
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                if self.game.sprite(k).subtype() == 0xff
                    && (self.game.sprite(k).main_delay() == 0 || self.is_below_link(k) == 0)
                {
                    self.game.set_sprite_subtype(k, 0);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
                } else {
                    let x = (self.game.sprite(k).x_high() as u16) << 8
                        | self.game.shell_target_x_low() as u16;
                    let y = (self.game.sprite(k).y_high() as u16) << 8
                        | self.game.shell_target_y_low() as u16;
                    let speed = if (self.game.sprite(k).subtype() as i8) < 0 {
                        16
                    } else {
                        8
                    };
                    let (xv, yv) = self.aim_at(k, (x, y), speed);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                    let bx = self.game.sprite(k).x_low();
                    let by = self.game.sprite(k).y_low();
                    self.move_xy(k);
                    self.game.set_u16(
                        at::DUNG_FLOOR_Y_VEL,
                        (by.wrapping_sub(self.game.sprite(k).y_low()) as i8 as i16) as u16,
                    );
                    self.game.set_u16(
                        at::DUNG_FLOOR_X_VEL,
                        (bx.wrapping_sub(self.game.sprite(k).x_low()) as i8 as i16) as u16,
                    );
                    self.game.set_u8(at::DUNG_HDR_COLLISION_2_MIRROR, 1);
                    self.notes_place(k);
                    self.game
                        .set_sprite_scratch_c(k, self.game.sprite(k).y_low().wrapping_sub(12));
                    if self
                        .game
                        .shell_target_x_low()
                        .wrapping_sub(self.game.sprite(k).x_low())
                        .wrapping_add(2)
                        < 4
                        && self
                            .game
                            .shell_target_y_low()
                            .wrapping_sub(self.game.sprite(k).y_low())
                            .wrapping_add(2)
                            < 4
                    {
                        self.game.set_sprite_ai_state(k, 0);
                        self.game.set_sprite_main_delay(k, 48);
                    }
                }
                let steps = if (self.game.sprite(k).subtype() as i8) < 0 {
                    2
                } else {
                    1
                };
                for _ in 0..steps {
                    let delta = if (self.game.sprite(k).velocity_x() as i8) < 0 {
                        1
                    } else {
                        255
                    };
                    let subtype2 = self.game.sprite(k).subtype2().wrapping_add(delta);
                    self.game.set_sprite_subtype2(k, subtype2);
                    if subtype2 & 0xf == 0 {
                        self.sfx2(k, 0x21);
                    }
                }
            }
            2 => {
                self.shell_wags(k);
                self.shell_wags(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.apply_speed_towards_link(k, 48);
                    self.game.set_sprite_main_delay(k, 64);
                    self.game.set_u8(at::SOUND_EFFECT_2, 0x26);
                }
            }
            3 => {
                self.move_xy(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.goes_back(k);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
                } else if self.game.sprite(k).main_delay() == 0x20 {
                    self.game.set_sprite_velocity_x(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_x()),
                    );
                    self.game.set_sprite_velocity_y(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_y()),
                    );
                }
            }
            _ => {}
        }
    }

    /// Hangs a neck on the place of the one in the shell, some way aside.
    pub fn neck_hangs(&mut self, k: usize, aside: i16) {
        let xx = u16::from_le_bytes([
            self.game.sprite(0).scratch_a(),
            self.game.sprite(0).scratch_b(),
        ])
        .wrapping_add_signed(aside);
        let yy = u16::from_le_bytes([
            self.game.sprite(0).scratch_c(),
            self.game.sprite(0).scratch_g(),
        ])
        .wrapping_sub(0x20);
        let [xl, xh] = xx.to_le_bytes();
        let [yl, yh] = yy.to_le_bytes();
        self.game.set_sprite_scratch_a(k, xl);
        self.game.set_sprite_scratch_b(k, xh);
        self.game.set_sprite_scratch_c(k, yl);
        self.game.set_sprite_scratch_g(k, yh);
    }

    /// A head on a long neck: looks here and there, and breathes on the hero. Hurt,
    /// it is out of its mind for a while.
    pub fn neck_head(&mut self, k: usize, does: &mut impl FnMut(&mut Self, usize, Head)) {
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            self.game
                .set_sprite_ignore_projectile(k, self.game.sprite(k).ai_state());
            self.neck_bursts(k);
            return;
        }
        if self.game.sprite(k).hit_timer() != 0 && self.game.sprite(k).ai_state() != 4 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_main_delay(k, 128);
            self.game.set_sprite_ai_state(k, 4);
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).cel_flags());
            self.game.set_sprite_cel_flags(k, 3);
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | 4);
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 0x40);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_subtype2(k, 9);
                    self.game
                        .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let i = (self.random() & 7) + 1;
                    let old = self.game.sprite(k).scratch_d();
                    if i < 5 && old != i {
                        self.game.set_sprite_scratch_d(k, i);
                        self.game.set_sprite_ai_state(k, 2);
                        if old == 1 && self.random() & 1 == 0 && self.game.sprite(0).ai_state() < 2
                        {
                            self.game.set_sprite_graphics(k, 0);
                            self.game.set_sprite_ai_state(k, 3);
                            self.game.set_sprite_main_delay(k, 127);
                        }
                    }
                }
            }
            2 => {
                const T0: [u8; 45] = [
                    0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x58, 0x64, 0x6a, 0x6f,
                    0x74, 0x7a, 0x7e, 0x80, 0x80, 0x39, 0x48, 0x52, 0x5c, 0x65, 0x73, 0x77, 0x7a,
                    0x80, 0x1e, 0x24, 0x29, 0x2e, 0x34, 0x3a, 0x44, 0x4d, 0x80, 0x0a, 0x11, 0x17,
                    0x1c, 0x22, 0x2a, 0x36, 0x3a, 0x80,
                ];
                const T1: [u8; 45] = [
                    0x30, 0x28, 0x23, 0x1e, 0x19, 0x13, 0x0c, 6, 0, 0x2f, 0x26, 0x21, 0x1d, 0x18,
                    0x12, 0x0c, 6, 0, 0x2f, 0x27, 0x22, 0x1d, 0x18, 0x12, 0x0c, 6, 0, 0x2f, 0x27,
                    0x22, 0x1d, 0x18, 0x12, 0x0c, 6, 0, 0x48, 0x3a, 0x32, 0x29, 0x22, 0x19, 0x10,
                    7, 0,
                ];
                let mut j = self.game.sprite(k).scratch_d() as usize * 9;
                let mut f = k * 9;
                let mut n = 0;
                for _ in (0..9).rev() {
                    for _ in 0..2 {
                        let v = self.game.get_u8(NECK_ANGLE + f);
                        if v != T0[j] {
                            self.game.set_u8(
                                NECK_ANGLE + f,
                                v.wrapping_add(if (v.wrapping_sub(T0[j]) as i8) < 0 {
                                    1
                                } else {
                                    255
                                }),
                            );
                            n += 1;
                        }
                    }
                    let v = self.game.get_u8(NECK_LENGTH + f);
                    if v != T1[j] {
                        self.game.set_u8(
                            NECK_LENGTH + f,
                            v.wrapping_add(if (v.wrapping_sub(T1[j]) as i8) < 0 {
                                1
                            } else {
                                255
                            }),
                        );
                        n += 1;
                    }
                    j += 1;
                    f += 1;
                }
                if n == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let r = self.random();
                    self.game.set_sprite_main_delay(k, r & 15);
                }
            }
            3 => {
                const M: [u8; 8] = [1, 1, 3, 3, 7, 15, 31, 31];
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 32);
                    return;
                }
                if j == 64 {
                    does(self, k, Head::Exhales);
                }
                self.game.set_sprite_subtype(
                    k,
                    if j < 8 {
                        j
                    } else if j < 121 {
                        8
                    } else {
                        !j.wrapping_add(0x80)
                    },
                );
                if j >= 64 && self.game.get_u8(at::FRAME_COUNTER) & M[((j - 64) >> 3) as usize] == 0
                {
                    let x = (self.random() & 15) as i8 - 3;
                    let y = (self.random() & 15) as i8 + 12;
                    does(self, k, Head::Breathes(x, y));
                }
            }
            4 => {
                self.game
                    .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() & !4);
                self.game.set_sprite_subtype(k, 0);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 32);
                    self.game
                        .set_sprite_cel_flags(k, self.game.sprite(k).velocity_z());
                    self.game.set_sprite_hit_timer(k, 0);
                }
                if (63..78).contains(&j) {
                    does(self, k, Head::Colors(true));
                } else if j < 15 {
                    does(self, k, Head::Colors(false));
                }
            }
            _ => {}
        }
    }

    /// Says which way the serpent looks.
    pub fn serpent_looks(&mut self, k: usize) {
        const G3: [u8; 8] = [6, 7, 0, 1, 2, 3, 4, 5];
        const G: [u8; 8] = [7, 7, 1, 1, 3, 3, 5, 5];
        let j = (Self::convert_velocity_to_angle(
            self.game.sprite(k).velocity_x(),
            self.game.sprite(k).velocity_y(),
        ) >> 1) as usize;
        let gfx = G3[j];
        self.game.set_sprite_graphics(
            k,
            if self.game.sprite(k).aux1_delay() != 0 {
                G[gfx as usize]
            } else {
                gfx
            },
        );
    }

    /// A long serpent: goes along the walls, then after the hero. Only its middle
    /// can be hurt. The trail says where it was.
    pub fn freed_serpent(&mut self, k: usize) {
        const XV: [i8; 4] = [0, -31, 0, 31];
        const YV: [i8; 4] = [31, 0, -31, 0];
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            let t = self.game.sprite(k).main_delay();
            self.game.set_sprite_hit_timer(k, t | 0xe0);
            if t == 0 {
                self.game.set_sprite_main_delay(k, 12);
                if self.game.sprite(k).animation_clock() == 0 {
                    self.game.set_sprite_hit_timer(k, 255);
                    self.large_one_dies(k);
                } else {
                    self.game.set_sprite_animation_clock(
                        k,
                        self.game.sprite(k).animation_clock().wrapping_sub(1),
                    );
                    self.bursts(k);
                }
            }
            return;
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
            self.sfx3(k, 0x31);
        }
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        let q = (s & 0x7f) as usize;
        self.game.set_u8(CHAIN_X + q, self.game.sprite(k).x_low());
        self.game.set_u8(CHAIN_Y + q, self.game.sprite(k).y_low());
        self.game
            .set_u8(CHAIN_X + 128 + q, self.game.sprite(k).x_high());
        self.game
            .set_u8(CHAIN_Y + 128 + q, self.game.sprite(k).y_high());
        if self.game.sprite(k).scratch_f() == 14 {
            self.game.set_sprite_scratch_f(k, 8);
            if self.game.sprite(k).ai_state() == 0 {
                self.game.set_sprite_ai_state(k, 2);
            }
        }
        self.move_xy(k);
        self.check_damage_to_and_from_link(k);
        if self.game.sprite(k).ai_state() == 0 {
            let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
            self.game.set_sprite_scratch_a(k, a);
            if a == 0 {
                self.game.set_sprite_ai_state(k, 1);
                self.game.set_sprite_main_delay(k, 192);
            }
            self.get_16bit_coords(k);
            if self.check_tile_collision(k) != 0 {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1) & 3);
                self.game.set_sprite_aux1_delay(k, 8);
            }
            let d = self.game.sprite(k).scratch_d() as usize;
            self.game.set_sprite_velocity_x(k, XV[d] as u8);
            self.game.set_sprite_velocity_y(k, YV[d] as u8);
        } else if self.game.sprite(k).ai_state() == 1
            && self.game.get_u8(at::FRAME_COUNTER) & 1 == 0
        {
            let (x, y) = self.aim(k, 31);
            self.approach_target_speed(k, x, y);
        }
    }
}
