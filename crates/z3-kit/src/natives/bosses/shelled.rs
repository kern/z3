//! A beast in a shell with two more heads on long necks. Without them it leaves
//! the shell and hunts as a serpent.
//!
//! The one in the shell has slot 0, the heads have slots 1 and 2.

use crate::natives::places::Places;
use crate::natives::words::{
    FLICKERS, GONE, HALF, IS_HARD, OFTEN, RARELY, REGULARLY, UNTOUCHABLE, WAYS, noise, voice,
};
use crate::natives::{Mind, trails};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::fields as at;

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

/// So many parts each neck has, and so many bytes the necks of all three heads take.
const PARTS: usize = 9;
const NECKS: usize = PARTS * 3;
/// The trail of a long one has so many places.
const TRAIL: u8 = 128;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Lets all 128 places of a trail be where someone is.
    pub fn trail_begins(&mut self, k: usize) {
        for i in 0..128 {
            trails::WORMS.keep_sprite(self.game, i, k);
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
        const BELOW: u16 = 12;
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ])
        .wrapping_add(BELOW);
        self.set_sprite_y(k, y);
    }

    /// Wags the tail behind the shell.
    pub fn shell_wags(&mut self, _k: usize) {
        const WAGS: u8 = 6;
        const RESTS_FOR: u8 = 8;
        if self.game.shell_delay() == 0 {
            let v = self.game.shell_clock().wrapping_add(1);
            self.game.set_shell_clock(v);
            if v.is_multiple_of(OFTEN) {
                let j = self.game.shell_direction() & 1;
                let p = self
                    .game
                    .shell_bend()
                    .wrapping_add(if j != 0 { u8::MAX } else { 1 });
                self.game.set_shell_bend(p);
                if p == if j != 0 { 0 } else { WAGS } {
                    self.game
                        .set_shell_direction(self.game.shell_direction().wrapping_add(1));
                    self.game.set_shell_delay(RESTS_FOR);
                }
            }
        } else {
            self.game
                .set_shell_delay(self.game.shell_delay().wrapping_sub(1));
        }
    }

    /// Throws back whoever runs into the shell.
    pub fn shell_bumps(&mut self, k: usize) {
        const DAMAGE: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 40;
        const FROM_Y: u16 = 16;
        const WITHIN_Y: u16 = 64;
        const SPEED: u8 = 32;
        const THROWN_FOR: u8 = 16;
        let x = u16::from_le_bytes([
            self.game.sprite(k).scratch_a(),
            self.game.sprite(k).scratch_b(),
        ]);
        let y = u16::from_le_bytes([
            self.game.sprite(k).scratch_c(),
            self.game.sprite(k).scratch_g(),
        ]);
        if x.wrapping_sub(self.game.hero().x).wrapping_add(NEAR_X) < NEAR_X * 2
            && y.wrapping_sub(self.game.hero().y).wrapping_add(FROM_Y) < WITHIN_Y
            && (self.game.hero().blinks_for | self.game.hero().untouchable) == 0
        {
            self.game.hero_mut().recoil = 1;
            self.game.hero_mut().damage = DAMAGE;
            self.game.hero_mut().knocked_back_for = THROWN_FOR;
            let (xv, yv) = self.aim(k, SPEED);
            self.game.hero_mut().speed_x = xv.cast_signed();
            self.game.hero_mut().speed_y = yv.cast_signed();
        }
    }

    /// A neck bursts, part by part.
    pub fn neck_bursts(&mut self, k: usize) {
        /// Turns that they take.
        const PAUSE: u8 = 12;
        if self.game.sprite(k).main_delay() == 0 {
            self.game.set_sprite_main_delay(k, PAUSE);
            if self.game.sprite(k).subtype2() == 1 {
                self.game.set_sprite_state(k, GONE);
            }
            self.game
                .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_sub(1));
            at::put_low(
                self.game.cast().x.to_le_bytes()[0]
                    .wrapping_add(self.game.camera().back_x.to_le_bytes()[0]),
                &mut self.game.cast_mut().x,
            );
            at::put_low(
                self.game.cast().y.to_le_bytes()[0]
                    .wrapping_add(self.game.camera().back_y.to_le_bytes()[0]),
                &mut self.game.cast_mut().y,
            );
            self.bursts(k);
        }
    }

    /// Prepares the one in the shell.
    pub fn shell_begins(&mut self, k: usize) {
        const ASIDE: u8 = 8;
        const BELOW: u8 = 16;
        self.game
            .set_sprite_x_low(k, self.game.sprite(k).x_low().wrapping_add(ASIDE));
        self.game
            .set_sprite_y_low(k, self.game.sprite(k).y_low().wrapping_add(BELOW));
        self.notes_place(k);
        self.game.set_shell_bend(0);
        self.game.set_shell_direction(0);
        self.game.set_shell_delay(0);
        self.game
            .set_shell_tail_phase(self.game.shell_tail_phase() & !u16::from(u8::MAX));
        self.game.set_shell_ready(0);
        self.game.set_shell_startup_delay(u8::MAX);
        self.goes_back(k);
    }

    /// Prepares the necks of both heads.
    pub fn neck_begins(&mut self, k: usize) {
        const DOWN: u8 = 0x40;
        for j in (0..NECKS).rev() {
            self.game.set_u8(NECK_ANGLE + j, DOWN);
            self.game.set_u8(NECK_TURN + j, 0);
            self.game.set_u8(NECK_LENGTH + j, 0);
        }
        self.game.set_sprite_subtype2(k, 1);
        self.notes_place(k);
    }

    /// The one in the shell: walks about, and lunges now and then. Without the
    /// other heads it leaves the shell, which `shell_ready` says.
    pub fn shelled_beast(&mut self, k: usize) {
        const IS_PROOF: u8 = 0x80;
        /// The serpent bursts in so many parts.
        const LENGTH: u8 = 16;
        const EMPTY_FROM: u8 = 0xe0;
        const SHELL_SLIDES: i8 = -8;
        const LOOKS_ASIDE: u8 = 7;
        /// The places that it walks to.
        const PLACES_X: [u8; WAYS as usize] = [0x60, 0x78, 0x78, 0x90];
        const PLACES_Y: [u8; WAYS as usize] = [0x80, 0x70, 0x60, 0x80];
        /// It hurries to such a place, by chance.
        const HURRIES: u8 = 0x80;
        const HURRYING_SPEED: u8 = 16;
        const WALKING_SPEED: u8 = 8;
        const STEP: u8 = 16;
        /// What it does, in this order.
        const CHOOSES: u8 = 0;
        const WALKS: u8 = 1;
        const GATHERS: u8 = 2;
        const LUNGES: u8 = 3;
        /// Turns that they take.
        const GATHERS_FOR: u8 = 80;
        const CHOOSES_FOR: u8 = 48;
        const LUNGES_FOR: u8 = 64;
        /// How far away it still notices someone.
        const NEAR: u8 = 24;
        const NEAR_X: u8 = 2;
        const NEAR_Y: u8 = 2;
        const SPEED: u8 = 48;
        const FOLLOWS_WALLS_FOR: u8 = 128;
        const ROAR_SOUND: u8 = 0x22;
        const LUNGE_SOUND: u8 = 0x26;
        const TURNS_BACK_AT: u8 = 0x20;
        /// Once in so many turns.
        const EVERY: u8 = 4;
        const ABOVE: u16 = 8;
        const FARTHER_ABOVE: u8 = 12;
        const WALKS_ABOVE: u8 = 12;
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            let a = self.game.sprite(k).ai_state();
            self.game.menu_mut().is_blocked = a;
            let d = self.game.sprite(k).main_delay();
            if d == 0 {
                self.game.set_shell_ready(1);
                self.trail_begins(k);
                self.game.set_sprite_subtype2(k, 0);
                self.game.set_sprite_head_direction(k, 0);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
                self.game.set_sprite_deflection_bits(k, IS_PROOF);
                self.game.set_sprite_ai_state(k, CHOOSES);
                self.game.set_sprite_scratch_d(k, 0);
                self.game.set_sprite_animation_clock(k, LENGTH);
                self.game.set_sprite_velocity_x(k, 0);
                self.game.set_sprite_velocity_y(k, 0);
                self.game.set_sprite_scratch_a(k, FOLLOWS_WALLS_FOR);
                self.game.set_u8(at::DUNG_FLOOR_Y_VEL + 1, u8::MAX);
            } else if d < EMPTY_FROM {
                if d.is_multiple_of(EVERY) {
                    self.sfx2(k, noise::BURSTS);
                }
                if d & 1 == 0 {
                    const O: [i8; 8] = [0, 8, 16, 24, -24, -16, -8, 0];
                    let rx = usize::from(self.random()) % O.len();
                    let ry = usize::from(self.random()) % O.len();
                    self.game.cast_mut().x = self.sprite_x(k).wrapping_add_signed(O[rx] as i16);
                    self.game.cast_mut().y = self
                        .sprite_y(k)
                        .wrapping_add_signed(O[ry] as i16)
                        .wrapping_sub(ABOVE);
                    self.bursts_quietly(k);
                }
                self.game.set_sprite_head_direction(k, u8::MAX);
            } else if d < u8::MAX {
                if d.is_multiple_of(EVERY) {
                    self.game.room_mut().floor_speed_y = u16::MAX;
                    self.game.room_mut().front_follows_floor = 1;
                }
                self.game
                    .set_sprite_velocity_y(k, SHELL_SLIDES.cast_unsigned());
                self.move_y(k);
                self.notes_place(k);
                self.game.set_sprite_scratch_c(
                    k,
                    self.game.sprite(k).y_low().wrapping_sub(FARTHER_ABOVE),
                );
                self.game
                    .set_shell_tail_phase(self.game.shell_tail_phase().wrapping_add(2));
            }
            return;
        }
        if (self.game.sprite(1).state() | self.game.sprite(2).state()) == 0
            && self.game.sprite(k).ai_state() < GATHERS
        {
            self.game.set_sprite_main_delay(k, u8::MAX);
            self.game.set_sprite_ai_state(k, u8::MAX);
            self.game.sounds_mut().effect_b = ROAR_SOUND;
            return;
        }
        self.shell_wags(k);
        self.shell_bumps(k);
        self.check_damage_to_and_from_link(k);
        if self.game.scene().frame.is_multiple_of(RARELY) {
            let (a, b) = self.beside_link(k);
            self.game.set_sprite_graphics(
                k,
                if b.wrapping_add(NEAR) < NEAR * 2 {
                    0
                } else if a != 0 {
                    1
                } else {
                    LOOKS_ASIDE
                },
            );
        }
        if self.game.shell_startup_delay() != 0 {
            if self.game.scene().frame & 1 == 0 {
                self.game
                    .set_shell_startup_delay(self.game.shell_startup_delay().wrapping_sub(1));
            }
            return;
        }
        if (self.game.sprite(1).state() != GONE && self.game.sprite(1).ai_state() == LUNGES)
            || (self.game.sprite(2).state() != GONE && self.game.sprite(2).ai_state() == LUNGES)
        {
            return;
        }
        match self.game.sprite(k).ai_state() {
            CHOOSES => {
                if self.game.sprite(k).main_delay() == 0 {
                    let j = self.random() % WAYS;
                    if self.game.sprite(k).subtype() & !HURRIES == j {
                        return;
                    }
                    let a = self.game.sprite(k).animation_clock().wrapping_add(1);
                    self.game.set_sprite_animation_clock(k, a);
                    if a == 2 {
                        self.game.set_sprite_animation_clock(k, 0);
                        self.game.set_sprite_ai_state(k, GATHERS);
                        self.game.set_sprite_main_delay(k, GATHERS_FOR);
                        return;
                    }
                    self.game.set_shell_target_x_low(PLACES_X[j as usize]);
                    self.game.set_shell_target_y_low(PLACES_Y[j as usize]);
                    let r = self.random();
                    self.game
                        .set_sprite_subtype(k, j + u8::from(r.is_multiple_of(OFTEN)) * HURRIES);
                    self.game.set_sprite_ai_state(k, WALKS);
                }
            }
            WALKS => {
                if self.game.sprite(k).subtype() == u8::MAX
                    && (self.game.sprite(k).main_delay() == 0 || self.is_below_link(k) == 0)
                {
                    self.game.set_sprite_subtype(k, 0);
                    self.game.set_sprite_ai_state(k, CHOOSES);
                    self.game.set_sprite_main_delay(k, CHOOSES_FOR);
                } else {
                    let x = u16::from_le_bytes([
                        self.game.shell_target_x_low(),
                        self.game.sprite(k).x_high(),
                    ]);
                    let y = u16::from_le_bytes([
                        self.game.shell_target_y_low(),
                        self.game.sprite(k).y_high(),
                    ]);
                    let speed = if (self.game.sprite(k).subtype() as i8) < 0 {
                        HURRYING_SPEED
                    } else {
                        WALKING_SPEED
                    };
                    let (xv, yv) = self.aim_at(k, (x, y), speed);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                    let bx = self.game.sprite(k).x_low();
                    let by = self.game.sprite(k).y_low();
                    self.move_xy(k);
                    self.game.room_mut().floor_speed_y =
                        (by.wrapping_sub(self.game.sprite(k).y_low()) as i8 as i16) as u16;
                    self.game.room_mut().floor_speed_x =
                        (bx.wrapping_sub(self.game.sprite(k).x_low()) as i8 as i16) as u16;
                    self.game.room_mut().front_follows_floor = 1;
                    self.notes_place(k);
                    self.game.set_sprite_scratch_c(
                        k,
                        self.game.sprite(k).y_low().wrapping_sub(WALKS_ABOVE),
                    );
                    if self
                        .game
                        .shell_target_x_low()
                        .wrapping_sub(self.game.sprite(k).x_low())
                        .wrapping_add(NEAR_X)
                        < NEAR_X * 2
                        && self
                            .game
                            .shell_target_y_low()
                            .wrapping_sub(self.game.sprite(k).y_low())
                            .wrapping_add(NEAR_Y)
                            < NEAR_Y * 2
                    {
                        self.game.set_sprite_ai_state(k, CHOOSES);
                        self.game.set_sprite_main_delay(k, CHOOSES_FOR);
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
                        u8::MAX
                    };
                    let subtype2 = self.game.sprite(k).subtype2().wrapping_add(delta);
                    self.game.set_sprite_subtype2(k, subtype2);
                    if subtype2.is_multiple_of(STEP) {
                        self.sfx2(k, noise::STAMPS);
                    }
                }
            }
            GATHERS => {
                self.shell_wags(k);
                self.shell_wags(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, LUNGES);
                    self.apply_speed_towards_link(k, SPEED);
                    self.game.set_sprite_main_delay(k, LUNGES_FOR);
                    self.game.sounds_mut().effect_b = LUNGE_SOUND;
                }
            }
            LUNGES => {
                self.move_xy(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.goes_back(k);
                    self.game.set_sprite_ai_state(k, CHOOSES);
                    self.game.set_sprite_main_delay(k, CHOOSES_FOR);
                } else if self.game.sprite(k).main_delay() == TURNS_BACK_AT {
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
        const UP: u16 = 0x20;
        let xx = u16::from_le_bytes([
            self.game.sprite(0).scratch_a(),
            self.game.sprite(0).scratch_b(),
        ])
        .wrapping_add_signed(aside);
        let yy = u16::from_le_bytes([
            self.game.sprite(0).scratch_c(),
            self.game.sprite(0).scratch_g(),
        ])
        .wrapping_sub(UP);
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
        /// It bends in so many ways.
        const LOOKS_ABOUT: u8 = 5;
        const WAITS_LONGER: u8 = 16;
        /// Its mouth opens in so many steps, and is open until it shuts.
        const OPENS: u8 = 8;
        const SHUTS: u8 = 121;
        /// Its breath glitters somewhere here.
        const WIDE: u8 = 16;
        const LEFT: i8 = 3;
        const BELOW: i8 = 12;
        /// When the shell takes its color, and when it gives it back.
        const SHOWS_HURT: std::ops::Range<u8> = 63..78;
        const IS_WELL: u8 = 15;
        const BREATH_FROM: u8 = 64;
        /// What it does, in this order.
        const BEGINS: u8 = 0;
        const WAITS: u8 = 1;
        const BENDS: u8 = 2;
        const BREATHES: u8 = 3;
        const IS_HURT: u8 = 4;
        /// Turns that they take.
        const IS_HURT_FOR: u8 = 128;
        const BREATHES_FOR: u8 = 127;
        const BEGINS_FOR: u8 = 32;
        const WAITS_FOR: u8 = 32;
        const COLOR: u8 = 3;
        const FORM: u8 = 9;
        const BENDS_LEAST: u8 = 1;
        const BENDS_LONGER: u8 = 8;
        const EXHALES_AT: u8 = 64;
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            self.game
                .set_sprite_ignore_projectile(k, self.game.sprite(k).ai_state());
            self.neck_bursts(k);
            return;
        }
        if self.game.sprite(k).hit_timer() != 0 && self.game.sprite(k).ai_state() != IS_HURT {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_main_delay(k, IS_HURT_FOR);
            self.game.set_sprite_ai_state(k, IS_HURT);
            self.game
                .set_sprite_velocity_z(k, self.game.sprite(k).cel_flags());
            self.game.set_sprite_cel_flags(k, COLOR);
        }
        self.check_damage_to_and_from_link(k);
        self.game
            .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | IS_HARD);
        match self.game.sprite(k).ai_state() {
            BEGINS => {
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | UNTOUCHABLE);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, BENDS);
                    self.game.set_sprite_subtype2(k, FORM);
                    self.game
                        .set_sprite_flags3(k, self.game.sprite(k).flags3() & !UNTOUCHABLE);
                }
            }
            WAITS => {
                if self.game.sprite(k).main_delay() == 0 {
                    let i = self.some_turns(BENDS_LEAST, BENDS_LONGER);
                    let old = self.game.sprite(k).scratch_d();
                    if i < LOOKS_ABOUT && old != i {
                        self.game.set_sprite_scratch_d(k, i);
                        self.game.set_sprite_ai_state(k, BENDS);
                        if old == 1
                            && self.random() & 1 == 0
                            && self.game.sprite(0).ai_state() < BENDS
                        {
                            self.game.set_sprite_graphics(k, 0);
                            self.game.set_sprite_ai_state(k, BREATHES);
                            self.game.set_sprite_main_delay(k, BREATHES_FOR);
                        }
                    }
                }
            }
            BENDS => {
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
                let mut j = self.game.sprite(k).scratch_d() as usize * PARTS;
                let mut f = k * PARTS;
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
                                    u8::MAX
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
                                u8::MAX
                            }),
                        );
                        n += 1;
                    }
                    j += 1;
                    f += 1;
                }
                if n == 0 {
                    self.game.set_sprite_ai_state(k, WAITS);
                    let r = self.random();
                    self.game.set_sprite_main_delay(k, r % WAITS_LONGER);
                }
            }
            BREATHES => {
                const M: [u8; 8] = [1, 1, 3, 3, 7, 15, 31, 31];
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, BEGINS);
                    self.game.set_sprite_main_delay(k, BEGINS_FOR);
                    return;
                }
                if j == EXHALES_AT {
                    does(self, k, Head::Exhales);
                }
                self.game.set_sprite_subtype(
                    k,
                    if j < OPENS {
                        j
                    } else if j < SHUTS {
                        OPENS
                    } else {
                        !j.wrapping_add(HALF)
                    },
                );
                if j >= BREATH_FROM
                    && self.game.scene().frame & M[usize::from((j - BREATH_FROM) / OPENS)] == 0
                {
                    let x = (self.random() % WIDE) as i8 - LEFT;
                    let y = (self.random() % WIDE) as i8 + BELOW;
                    does(self, k, Head::Breathes(x, y));
                }
            }
            IS_HURT => {
                self.game.set_sprite_deflection_bits(
                    k,
                    self.game.sprite(k).deflection_bits() & !IS_HARD,
                );
                self.game.set_sprite_subtype(k, 0);
                let j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, WAITS);
                    self.game.set_sprite_main_delay(k, WAITS_FOR);
                    self.game
                        .set_sprite_cel_flags(k, self.game.sprite(k).velocity_z());
                    self.game.set_sprite_hit_timer(k, 0);
                }
                if SHOWS_HURT.contains(&j) {
                    does(self, k, Head::Colors(true));
                } else if j < IS_WELL {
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
        /// The engine's recoil just after a hit.
        const IS_HIT: u8 = 14;
        /// What it does, in this order.
        const FOLLOWS_WALLS: u8 = 0;
        const CHASES: u8 = 1;
        const IS_HURT: u8 = 2;
        /// Turns that they take.
        const PAUSE: u8 = 12;
        const CHASES_FOR: u8 = 192;
        const TURNS_FOR: u8 = 8;
        const SPEED: u8 = 31;
        const RECOILS: u8 = 8;
        const XV: [i8; 4] = [0, -31, 0, 31];
        const YV: [i8; 4] = [31, 0, -31, 0];
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.sprite(k).ai_state() as i8) < 0 {
            let t = self.game.sprite(k).main_delay();
            self.game.set_sprite_hit_timer(k, t | FLICKERS);
            if t == 0 {
                self.game.set_sprite_main_delay(k, PAUSE);
                if self.game.sprite(k).animation_clock() == 0 {
                    self.game.set_sprite_hit_timer(k, u8::MAX);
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
        if self.game.scene().frame.is_multiple_of(REGULARLY) {
            self.sfx3(k, voice::SLITHERS);
        }
        let s = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, s);
        let q = (s % TRAIL) as usize;
        trails::WORMS.keep_sprite(self.game, q, k);
        if self.game.sprite(k).scratch_f() == IS_HIT {
            self.game.set_sprite_scratch_f(k, RECOILS);
            if self.game.sprite(k).ai_state() == FOLLOWS_WALLS {
                self.game.set_sprite_ai_state(k, IS_HURT);
            }
        }
        self.move_xy(k);
        self.check_damage_to_and_from_link(k);
        if self.game.sprite(k).ai_state() == FOLLOWS_WALLS {
            let a = self.game.sprite(k).scratch_a().wrapping_sub(1);
            self.game.set_sprite_scratch_a(k, a);
            if a == 0 {
                self.game.set_sprite_ai_state(k, CHASES);
                self.game.set_sprite_main_delay(k, CHASES_FOR);
            }
            self.get_16bit_coords(k);
            if self.check_tile_collision(k) != 0 {
                self.game.set_sprite_scratch_d(
                    k,
                    self.game.sprite(k).scratch_d().wrapping_add(1) % WAYS,
                );
                self.game.set_sprite_aux1_delay(k, TURNS_FOR);
            }
            let d = self.game.sprite(k).scratch_d() as usize;
            self.game.set_sprite_velocity_x(k, XV[d] as u8);
            self.game.set_sprite_velocity_y(k, YV[d] as u8);
        } else if self.game.sprite(k).ai_state() == CHASES && self.game.scene().frame & 1 == 0 {
            let (x, y) = self.aim(k, SPEED);
            self.approach_target_speed(k, x, y);
        }
    }
}
