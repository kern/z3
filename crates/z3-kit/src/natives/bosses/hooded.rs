//! Someone in a hood who loses one head after another, each of which goes on
//! alone.

use crate::natives::Mind;
use crate::natives::words::{
    BACK, BURSTS, GONE, HALF, IS_HARD, OFTEN, REGULARLY, SHIELD_STOPS, voice,
};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::fields as at;

/// What a quest shows and tells while the hooded one fights.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Hooded {
    /// Speaks as the fight begins.
    Greets,
    /// Comes out of a cloud.
    Appears,
    /// Looks for the hero, one way of 64.
    Looks(u8),
}

/// A head looks in so many ways.
const ANGLES: u8 = 16;
/// Which side of the room it is at: the upper one or the lower one.
const ABOVE: u8 = 2;
const BELOW: u8 = 3;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Hurts whoever comes close, and throws them back.
    pub fn hood_bumps(&mut self, k: usize) {
        const TALL: u16 = 28;
        const DAMAGE: u8 = 8;
        /// How far away it still notices someone.
        const NEAR_X: u16 = 14;
        const THROWN_FOR: u8 = 16;
        if self.game.sprite(k).aux4_delay() | self.game.sprite(k).scratch_f() == 0 {
            self.check_damage_to_and_from_link(k);
        }
        if self
            .game
            .hero()
            .x
            .wrapping_sub(self.game.cast().x)
            .wrapping_add(NEAR_X)
            < NEAR_X * 2
            && self.game.hero().y.wrapping_sub(self.game.cast().y) < TALL
            && self.game.hero().blinks_for | self.game.hero().untouchable == 0
        {
            self.game.hero_mut().recoil = 1;
            self.game.hero_mut().damage = DAMAGE;
            self.game.hero_mut().knocked_back_for = THROWN_FOR;
            self.game.hero_mut().speed_x = !self.game.hero().speed_x;
            self.game.hero_mut().speed_y = !self.game.hero().speed_y;
        }
    }

    /// Loses a head, which flies about on its own.
    pub fn hood_loses_head(&mut self, k: usize) {
        /// What the engine keeps of a head that is on its own.
        const ON_ITS_OWN: u8 = 0x5b;
        /// Turns that they take.
        const PAUSE: u8 = 48;
        const COLOR: u8 = 0xb;
        const BELOW: u8 = 23;
        const ABOVE: u8 = 23;
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            self.game.set_sprite_flags3(j, ON_ITS_OWN);
            self.game.set_sprite_cel_flags(j, COLOR);
            self.game.set_sprite_deflection_bits(j, IS_HARD);
            self.game.set_sprite_scratch_a(j, 2);
            self.game.set_sprite_flags2(j, 1);
            self.game.set_sprite_flags4(j, 0);
            self.game.set_sprite_flags(j, 0);
            self.game.set_sprite_z(j, ABOVE);
            self.game
                .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(BELOW));
            self.game
                .set_sprite_scratch_g(j, self.game.sprite(j).x_low() / HALF);
            self.game.set_sprite_animation_clock(
                j,
                self.game.sprite(j).y_low().wrapping_sub(ABOVE) / HALF,
            );
            self.game.set_sprite_main_delay(j, PAUSE);
        }
    }

    /// Turns the head and spits fire all around.
    pub fn hood_flurry(
        &mut self,
        k: usize,
        a: u8,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        const PALETTES: u8 = 8;
        const SLOWEST: u8 = 5;
        const SPITS_EVERY: u8 = 16;
        /// Once in so many turns.
        const EVERY: u8 = 32;
        self.game
            .set_sprite_wall_collision(k, self.game.sprite(k).wall_collision().wrapping_sub(1));
        self.game.set_sprite_cel_flags(k, (a % PALETTES) * 2 + 1);
        let e = self.game.sprite(k).scratch_e().wrapping_sub(1);
        self.game.set_sprite_scratch_e(k, e);
        if (e as i8) < 0 {
            self.game
                .set_sprite_scratch_e(k, self.game.sprite(k).subtype());
            self.game.set_sprite_head_direction(
                k,
                self.game.sprite(k).head_direction().wrapping_add(1) % ANGLES,
            );
        }
        if self.game.sprite(k).subtype2().is_multiple_of(EVERY)
            && self.game.sprite(k).subtype() != SLOWEST
        {
            self.game
                .set_sprite_subtype(k, self.game.sprite(k).subtype().wrapping_add(1));
        }
        self.hood_robe(k);
        let _ = self.hood_spits(k, SPITS_EVERY, spits);
    }

    /// Spits fire where the head looks, in some turns.
    pub fn hood_spits(
        &mut self,
        k: usize,
        every: u8,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) -> Option<usize> {
        const HURTS: u8 = 4;
        const X: [i8; 16] = [
            -32, -28, -24, -16, 0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28,
        ];
        const Y: [i8; 16] = [
            0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
        ];
        if !self.game.sprite(k).subtype2().is_multiple_of(every) {
            return None;
        }
        let j = spits(self, k)?;
        self.sfx3(k, voice::SPITS);
        let i = self.game.sprite(k).head_direction() as usize;
        self.game.set_sprite_velocity_x(j, X[i] as u8);
        self.game.set_sprite_velocity_y(j, Y[i] as u8);
        self.game
            .set_sprite_deflection_bits(j, self.game.sprite(j).deflection_bits() | SHIELD_STOPS);
        self.game.set_sprite_bump_damage(j, HURTS);
        Some(j)
    }

    /// Looks at the hero with a beam.
    pub fn hood_glares(&mut self, k: usize) {
        const LASTS: u8 = 128;
        const REACH: u8 = 0x14;
        const PARTS: u8 = 0x40;
        const LASTS_FOR: u8 = 128;
        const ASIDE: u8 = 4;
        const X: [i8; 16] = [-8, -8, -8, -4, 0, 4, 8, 8, 8, 8, 8, 4, 0, -4, -8, -8];
        const Y: [i8; 16] = [0, 0, 4, 8, 8, 8, 4, 0, 0, 0, -4, -8, -8, -8, -4, 0];
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            let sound = self.sound_pan(k) | voice::BLAZES;
            self.game.sounds_mut().effect_b = sound;

            self.game
                .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(ASIDE));
            let i = self.game.sprite(k).head_direction() as usize;
            self.game.set_sprite_head_direction(j, i as u8);
            self.game.set_sprite_velocity_x(j, X[i] as u8);
            self.game.set_sprite_velocity_y(j, Y[i] as u8);
            self.game.set_sprite_scratch_a(j, LASTS_FOR);
            self.game.set_sprite_ignore_projectile(j, LASTS);
            self.game.set_sprite_flags2(j, PARTS);
            self.game.set_sprite_flags4(j, REACH);
        }
    }

    /// Turns the head to where the hero is.
    pub fn hood_looks(&mut self, k: usize) {
        /// The head turns further for each such part of the screen.
        const STRIPE: u8 = 32;
        /// It sways from side to side, one look after the other.
        const LOOKS: u8 = 8;
        const STAYS: u8 = 8;
        const SHIFTS: u8 = 4;
        const H: [u8; 17] = [0, 1, 2, 3, 4, 3, 2, 1, 0, 15, 14, 13, 12, 13, 14, 15, 0];
        const T: [u8; 8] = [0, 1, 1, 2, 2, 3, 3, 4];
        if self.game.sprite(k).wall_collision() == 0 {
            let mut t = T[(self.game.hero().x_low() / STRIPE) as usize] as i8;
            if self.game.sprite(k).scratch_d() == BELOW {
                t = -t;
            }
            let base = usize::from(self.game.sprite(k).scratch_d().wrapping_sub(ABOVE) * LOOKS);
            let q = self.game.cast().maiden_step;
            let idx = usize::from(q / STAYS % LOOKS + q / SHIFTS % 2) + base;
            self.game
                .set_sprite_head_direction(k, H[idx].wrapping_add_signed(t) % ANGLES);
        }
        self.hood_robe(k);
    }

    /// Moves the robe.
    pub fn hood_robe(&mut self, k: usize) {
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LOOKS: u8 = 4;
        const G: [u8; 8] = [7, 8, 9, 8, 0, 1, 2, 1];
        let i = (self.game.sprite(k).subtype2() / STAYS % LOOKS)
            + self
                .game
                .sprite(k)
                .scratch_d()
                .wrapping_sub(2)
                .wrapping_shl(2);
        self.game.set_sprite_graphics(k, G[i as usize]);
    }

    /// Comes to rest, across.
    pub fn hood_slows_across(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        let v = self.game.sprite(k).velocity_x();
        if v != 0 {
            self.game.set_sprite_velocity_x(
                k,
                v.wrapping_add(if (v as i8) < 0 { 2 } else { (-2i8) as u8 }),
            );
        }
        self.hood_robe(k);
        let w = self.game.sprite(k).wall_collision();
        if w != 0 {
            self.hood_flurry(k, w, spits);
        }
    }

    /// Comes to rest, up or down.
    pub fn hood_slows_down(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        const SLOWS: i8 = 4;
        let v = self.game.sprite(k).velocity_y();
        if v != 0 {
            self.game.set_sprite_velocity_y(
                k,
                v.wrapping_add_signed(if (v as i8) < 0 { SLOWS } else { -SLOWS }),
            );
        }
        self.move_y(k);
        let w = self.game.sprite(k).wall_collision();
        if w != 0 {
            self.hood_flurry(k, w, spits);
        }
    }

    /// Someone in a hood. After three blows a head flies off, and the third time
    /// nothing is left.
    pub fn hooded(
        &mut self,
        k: usize,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
        does: &mut impl FnMut(&mut Self, usize, Hooded),
    ) {
        /// So many blows before a head flies off, and so many heads.
        const HEADS: u8 = 3;
        const REELS_FOR: u8 = 96;
        /// The engine's picture of what stands below.
        const LANTERN: u8 = 0xa0;
        const MOVES_FROM: u8 = 64;
        const SLIDES: i8 = -8;
        const LOOKS_DOWN: u8 = 4;
        const DECIDES_EVERY: u8 = 128;
        const TURNS_BEFORE: u8 = 0x78;
        const SPEEDS_UP: i8 = 2;
        const LAST_LOOKS: [u8; 2] = [0, 9];
        const SHINES: u8 = 0x65;
        const LOOKS_ASIDE: u8 = 12;
        const GROANS: u8 = 0x13;
        const SINKS_FROM: u8 = 224;
        const SINKS: [u8; 4] = [14, 13, 12, 10];
        const RISES: [u8; 5] = [10, 11, 12, 13, 14];
        /// What it does, in this order.
        const APPEARS: u8 = 0;
        const COMES_IN: u8 = 1;
        const SWAYS: u8 = 2;
        const CROSSES: u8 = 3;
        const TURNS_AROUND: u8 = 4;
        const SPITS_ALL: u8 = 5;
        const LOSES_HEAD: u8 = 6;
        const STANDS_UP: u8 = 7;
        /// Turns that they take.
        const SWAYS_FOR: u8 = 254;
        const SWAYS_AGAIN_FOR: u8 = 128;
        const GLARES_FOR: u8 = 16;
        const COMES_IN_FOR: u8 = 96;
        const CROSSES_FOR: u8 = 0x30;
        const STANDS_UP_FOR: u8 = 39;
        const REELING_FOR: u8 = 48;
        /// Turns that each picture stays.
        const STAYS: u8 = 8;
        const LOOK: u8 = 9;
        const IS_LOW: u8 = 14;
        const HEALTH: u8 = 128;
        const STUNNED_FOR: u8 = 128;
        const GLARES_AT: u8 = 8;
        /// Once in so many turns.
        const EVERY: u8 = 8;
        /// The engine\'s recoil after a hit that took all health.
        const IS_BEATEN: u8 = 11;
        const GREETS_AT: u8 = 80;
        const BURSTS_OUT_AT: u8 = 24;
        if self.return_if_inactive(k) {
            return;
        }
        let a = self.game.sprite(k).scratch_f();
        if a != 0 {
            self.game.set_sprite_scratch_f(k, a - 1);
        }
        if a == IS_BEATEN {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_wall_collision(k, 0);
            if self.game.sprite(k).aux4_delay() == 0 {
                self.game.set_sprite_health(k, HEALTH);
                self.game.set_sprite_aux4_delay(k, REELING_FOR);
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 1);
                let heads = self.game.sprite(k).subpixel_z().wrapping_add(1);
                self.game.set_sprite_subpixel_z(k, heads);
                if heads < HEADS {
                    self.game.set_sprite_wall_collision(k, REELS_FOR);
                    self.game.set_sprite_subtype(k, 1);
                } else {
                    self.game.set_sprite_subpixel_z(k, 0);
                    let defeated = self.game.cast().limited.wrapping_add(1);
                    self.game.cast_mut().limited = defeated;
                    if defeated == HEADS {
                        self.kill_friends();
                        self.game.set_sprite_state(k, BURSTS);
                        self.game.set_sprite_scratch_a(k, 0);
                        self.game.set_sprite_main_delay(k, u8::MAX);
                        self.game.set_sprite_hit_timer(k, u8::MAX);
                        self.game.menu_mut().is_blocked =
                            self.game.menu().is_blocked.wrapping_add(1);
                        self.sfx3(k, voice::ROARS);
                        return;
                    }
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_scratch_c(k, LOSES_HEAD);
                    self.game.set_sprite_aux2_delay(k, u8::MAX);
                    self.game.set_sprite_ignore_projectile(k, u8::MAX);
                    self.hood_loses_head(k);
                }
            }
        }
        if self.game.sprite(k).scratch_a() != 0 {
            const G: [u8; 7] = [20, 19, 18, 17, 16, 15, 15];
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_state(k, GONE);
            }
            self.game
                .set_sprite_graphics(k, G[(self.game.sprite(k).main_delay() / STAYS) as usize]);
            return;
        }
        self.game
            .set_sprite_subtype2(k, self.game.sprite(k).subtype2().wrapping_add(1));
        if self.game.sprite(k).subtype2() & 1 == 0 {
            self.game
                .set_sprite_main_delay(k, self.game.sprite(k).main_delay().wrapping_add(1));
        }
        if self.game.sprite(k).aux1_delay() != 0 {
            self.game.set_sprite_ai_state(k, 0);
            if self.game.sprite(k).aux1_delay() == GLARES_AT {
                self.hood_glares(k);
            }
            self.hood_bumps(k);
            return;
        }
        self.game.cast_mut().maiden_step = self.game.cast().maiden_step.wrapping_add(1);
        if self.game.sprite(k).stunned() == 0 {
            if self.game.sprite(k).ai_state() != 0 {
                self.game.set_sprite_aux1_delay(k, GLARES_FOR);
                self.game.set_sprite_stunned(k, STUNNED_FOR);
                self.game.set_sprite_ai_state(k, 0);
            }
        } else {
            self.game
                .set_sprite_stunned(k, self.game.sprite(k).stunned().wrapping_sub(1));
            self.game.set_sprite_ai_state(k, 0);
        }
        self.game
            .set_sprite_x_high(k, self.game.hero().x.to_le_bytes()[1]);
        self.game
            .set_sprite_y_high(k, self.game.hero().y.to_le_bytes()[1]);
        match self.game.sprite(k).scratch_c() {
            APPEARS => {
                at::put_low(0, &mut self.game.motion_mut().companion_picture);
                at::put_low(LANTERN, &mut self.game.motion_mut().companion_picture_below);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, COMES_IN);
                    self.game.set_sprite_aux2_delay(k, COMES_IN_FOR);
                } else if d == GREETS_AT {
                    does(self, k, Hooded::Greets);
                } else if d == BURSTS_OUT_AT {
                    does(self, k, Hooded::Appears);
                }
            }
            COMES_IN => {
                self.hood_bumps(k);
                self.game.set_sprite_graphics(k, LOOK);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, SWAYS);
                    self.game.set_sprite_main_delay(k, u8::MAX);
                    self.game.set_sprite_ignore_projectile(k, 0);
                } else if d < MOVES_FROM {
                    self.game.set_sprite_velocity_y(k, SLIDES.cast_unsigned());
                    self.move_y(k);
                }
                self.hood_looks(k);
                self.game.set_sprite_head_direction(k, LOOKS_DOWN);
            }
            SWAYS => {
                const YV: [u8; 2] = [18, (-18i8) as u8];
                const XV: [u8; 2] = [24, (-24i8) as u8];
                const XP: [u8; 2] = [164, 76];
                self.hood_bumps(k);
                self.hood_looks(k);
                let subtype2 = self.game.sprite(k).subtype2();
                let change_wall = ((subtype2.is_multiple_of(DECIDES_EVERY)
                    && self.is_below_link(k).wrapping_add(2) != self.game.sprite(k).scratch_d())
                    || self.game.sprite(k).main_delay() == 0)
                    && self.game.sprite(k).x_low() < TURNS_BEFORE;
                if change_wall {
                    self.game.set_sprite_scratch_c(k, CROSSES);
                    self.game
                        .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() & !1);
                    self.game
                        .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() & !1);
                    self.game.set_sprite_aux2_delay(k, CROSSES_FOR);
                    return;
                }
                let j = (self.game.sprite(k).scratch_b() & 1) as usize;
                let y =
                    self.game
                        .sprite(k)
                        .velocity_y()
                        .wrapping_add(if j != 0 { u8::MAX } else { 1 });
                self.game.set_sprite_velocity_y(k, y);
                if y == YV[j] {
                    self.game
                        .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                }
                let j = (self.game.sprite(k).scratch_g() & 1) as usize;
                let x = self.game.sprite(k).velocity_x();
                if x != XV[j] {
                    self.game
                        .set_sprite_velocity_x(k, x.wrapping_add(if j != 0 { u8::MAX } else { 1 }));
                }
                if self.game.sprite(k).x_low() & !1 == XP[j] {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
                }
                self.move_xy(k);
                let wallcoll = self.game.sprite(k).wall_collision();
                if wallcoll != 0 {
                    self.hood_flurry(k, wallcoll, spits);
                } else if subtype2.is_multiple_of(REGULARLY) {
                    let way = self.game.sprite(k).head_direction() << 2;
                    does(self, k, Hooded::Looks(way));
                }
            }
            CROSSES => {
                self.hood_bumps(k);
                if self.game.sprite(k).aux2_delay() != 0 {
                    self.hood_slows_across(k, spits);
                    self.move_x(k);
                    self.hood_slows_down(k, spits);
                } else {
                    const YV: [u8; 2] = [64, (-64i8) as u8];
                    const YP: [u8; 2] = [0x90, 0x50];
                    let j = self.game.sprite(k).scratch_d().wrapping_sub(2) as usize;
                    let y = self.game.sprite(k).velocity_y();
                    if y != YV[j] {
                        self.game.set_sprite_velocity_y(
                            k,
                            y.wrapping_add_signed(if j != 0 { -SPEEDS_UP } else { SPEEDS_UP }),
                        );
                    }
                    if self.game.sprite(k).y_low() & !(OFTEN - 1) == YP[j] {
                        self.game.set_sprite_scratch_c(k, TURNS_AROUND);
                        self.game.set_sprite_scratch_b(
                            k,
                            self.game.sprite(k).scratch_d().wrapping_sub(1),
                        );
                    }
                    self.move_xy(k);
                    self.hood_slows_across(k, spits);
                }
            }
            TURNS_AROUND => {
                self.hood_bumps(k);
                if self.game.sprite(k).subtype2().is_multiple_of(EVERY) {
                    let j = self.game.sprite(k).scratch_d().wrapping_sub(2) as usize;
                    let gfx = LAST_LOOKS[j];
                    if self.game.sprite(k).graphics() == gfx {
                        self.game.set_sprite_main_delay(k, SWAYS_FOR);
                        self.game.set_sprite_scratch_c(k, SWAYS);
                        self.game
                            .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ BACK);
                        self.game
                            .set_sprite_scratch_g(k, self.game.sprite(k).x_low() / HALF);
                    } else {
                        self.game.set_sprite_graphics(
                            k,
                            self.game.sprite(k).graphics().wrapping_add(if j != 0 {
                                1
                            } else {
                                u8::MAX
                            }),
                        );
                    }
                }
                self.hood_slows_down(k, spits);
            }
            SPITS_ALL => self.hood_flurry(k, SHINES, spits),
            LOSES_HEAD => {
                self.game.set_sprite_hit_timer(k, 0);
                self.game.set_sprite_head_direction(k, LOOKS_ASIDE);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, STANDS_UP);
                    self.game.set_sprite_aux2_delay(k, STANDS_UP_FOR);
                    self.sfx1(k, GROANS);
                } else if d >= SINKS_FROM {
                    self.game
                        .set_sprite_graphics(k, SINKS[((d - SINKS_FROM) / STAYS) as usize]);
                } else {
                    self.game.set_sprite_graphics(k, IS_LOW);
                }
            }
            STANDS_UP => {
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, SWAYS);
                    self.game.set_sprite_main_delay(k, SWAYS_AGAIN_FOR);
                    self.game.set_sprite_scratch_d(
                        k,
                        (self.game.sprite(k).y_low() / HALF).wrapping_add(ABOVE),
                    );
                    let x = self.game.sprite(k).x_low();
                    self.game
                        .set_sprite_scratch_g(k, x.wrapping_shl(2) | (x / HALF));
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_ignore_projectile(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, RISES[(d / STAYS) as usize]);
                }
            }
            _ => {}
        }
    }
}
