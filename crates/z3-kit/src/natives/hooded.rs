//! Someone in a hood who loses one head after another, each of which goes on
//! alone.

use super::Mind;
use z3_engine::fields as at;
use z3_engine::sprite::SpriteHooks;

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

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Hurts whoever comes close, and throws them back.
    pub fn hood_bumps(&mut self, k: usize) {
        if self.game.sprite(k).aux4_delay() | self.game.sprite(k).scratch_f() == 0 {
            self.check_damage_to_and_from_link(k);
        }
        if self
            .game
            .get_u16(at::LINK_X_COORD)
            .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
            .wrapping_add(14)
            < 28
            && self
                .game
                .get_u16(at::LINK_Y_COORD)
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                < 28
            && self.game.get_u8(at::COUNTDOWN_FOR_BLINK)
                | self.game.get_u8(at::LINK_DISABLE_SPRITE_DAMAGE)
                == 0
        {
            self.game.set_u8(at::LINK_AUXILIARY_STATE, 1);
            self.game.set_u8(at::LINK_GIVE_DAMAGE, 8);
            self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 16);
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_X,
                self.game.get_u8(at::LINK_ACTUAL_VEL_X) ^ 255,
            );
            self.game.set_u8(
                at::LINK_ACTUAL_VEL_Y,
                self.game.get_u8(at::LINK_ACTUAL_VEL_Y) ^ 255,
            );
        }
    }

    /// Loses a head, which flies about on its own.
    pub fn hood_loses_head(&mut self, k: usize) {
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            self.game.set_sprite_flags3(j, 0x5b);
            self.game.set_sprite_cel_flags(j, 0xb);
            self.game.set_sprite_deflection_bits(j, 4);
            self.game.set_sprite_scratch_a(j, 2);
            self.game.set_sprite_flags2(j, 1);
            self.game.set_sprite_flags4(j, 0);
            self.game.set_sprite_flags(j, 0);
            self.game.set_sprite_z(j, 23);
            self.game
                .set_sprite_y_low(j, self.game.sprite(j).y_low().wrapping_add(23));
            self.game
                .set_sprite_scratch_g(j, (self.game.sprite(j).x_low() >> 7) & 1);
            self.game.set_sprite_animation_clock(
                j,
                (self.game.sprite(j).y_low().wrapping_sub(23) >> 7) & 1,
            );
            self.game.set_sprite_main_delay(j, 48);
        }
    }

    /// Turns the head and spits fire all around.
    pub fn hood_flurry(
        &mut self,
        k: usize,
        a: u8,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        self.game
            .set_sprite_wall_collision(k, self.game.sprite(k).wall_collision().wrapping_sub(1));
        self.game.set_sprite_cel_flags(k, (a & 7) * 2 + 1);
        let e = self.game.sprite(k).scratch_e().wrapping_sub(1);
        self.game.set_sprite_scratch_e(k, e);
        if (e as i8) < 0 {
            self.game
                .set_sprite_scratch_e(k, self.game.sprite(k).subtype());
            self.game.set_sprite_head_direction(
                k,
                self.game.sprite(k).head_direction().wrapping_add(1) & 15,
            );
        }
        if self.game.sprite(k).subtype2() & 31 == 0 && self.game.sprite(k).subtype() != 5 {
            self.game
                .set_sprite_subtype(k, self.game.sprite(k).subtype().wrapping_add(1));
        }
        self.hood_robe(k);
        let _ = self.hood_spits(k, 15, spits);
    }

    /// Spits fire where the head looks, in some turns.
    pub fn hood_spits(
        &mut self,
        k: usize,
        mask: u8,
        spits: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) -> Option<usize> {
        const X: [i8; 16] = [
            -32, -28, -24, -16, 0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28,
        ];
        const Y: [i8; 16] = [
            0, 16, 24, 28, 32, 28, 24, 16, 0, -16, -24, -28, -32, -28, -24, -16,
        ];
        if self.game.sprite(k).subtype2() & mask != 0 {
            return None;
        }
        let j = spits(self, k)?;
        self.sfx3(k, 0x19);
        let i = self.game.sprite(k).head_direction() as usize;
        self.game.set_sprite_velocity_x(j, X[i] as u8);
        self.game.set_sprite_velocity_y(j, Y[i] as u8);
        self.game
            .set_sprite_deflection_bits(j, self.game.sprite(j).deflection_bits() | 8);
        self.game.set_sprite_bump_damage(j, 4);
        Some(j)
    }

    /// Looks at the hero with a beam.
    pub fn hood_glares(&mut self, k: usize) {
        const X: [i8; 16] = [-8, -8, -8, -4, 0, 4, 8, 8, 8, 8, 8, 4, 0, -4, -8, -8];
        const Y: [i8; 16] = [0, 0, 4, 8, 8, 8, 4, 0, 0, 0, -4, -8, -8, -8, -4, 0];
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            let sound = self.sound_pan(k) | 0x26;
            self.game.set_u8(at::SOUND_EFFECT_2, sound);

            self.game
                .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(4));
            let i = self.game.sprite(k).head_direction() as usize;
            self.game.set_sprite_head_direction(j, i as u8);
            self.game.set_sprite_velocity_x(j, X[i] as u8);
            self.game.set_sprite_velocity_y(j, Y[i] as u8);
            self.game.set_sprite_scratch_a(j, 128);
            self.game.set_sprite_ignore_projectile(j, 128);
            self.game.set_sprite_flags2(j, 0x40);
            self.game.set_sprite_flags4(j, 0x14);
        }
    }

    /// Turns the head to where the hero is.
    pub fn hood_looks(&mut self, k: usize) {
        const H: [u8; 17] = [0, 1, 2, 3, 4, 3, 2, 1, 0, 15, 14, 13, 12, 13, 14, 15, 0];
        const T: [u8; 8] = [0, 1, 1, 2, 2, 3, 3, 4];
        if self.game.sprite(k).wall_collision() == 0 {
            let mut t = T[(self.game.get_u8(at::LINK_X_COORD) >> 5) as usize] as i8;
            if self.game.sprite(k).scratch_d() == 3 {
                t = -t;
            }
            let base = (self.game.sprite(k).scratch_d().wrapping_sub(2) * 8) as usize;
            let q = self.game.get_u8(at::BLIND_MAIDEN_STATE);
            let idx = (q >> 3 & 7) as usize + (q >> 2 & 1) as usize + base;
            self.game
                .set_sprite_head_direction(k, H[idx].wrapping_add_signed(t) & 15);
        }
        self.hood_robe(k);
    }

    /// Moves the robe.
    pub fn hood_robe(&mut self, k: usize) {
        const G: [u8; 8] = [7, 8, 9, 8, 0, 1, 2, 1];
        let i = (self.game.sprite(k).subtype2() >> 3 & 3)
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
        let v = self.game.sprite(k).velocity_y();
        if v != 0 {
            self.game.set_sprite_velocity_y(
                k,
                v.wrapping_add(if (v as i8) < 0 { 4 } else { (-4i8) as u8 }),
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
        if self.return_if_inactive(k) {
            return;
        }
        let a = self.game.sprite(k).scratch_f();
        if a != 0 {
            self.game.set_sprite_scratch_f(k, a - 1);
        }
        if a == 11 {
            self.game.set_sprite_hit_timer(k, 0);
            self.game.set_sprite_wall_collision(k, 0);
            if self.game.sprite(k).aux4_delay() == 0 {
                self.game.set_sprite_health(k, 128);
                self.game.set_sprite_aux4_delay(k, 48);
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & 1);
                let heads = self.game.sprite(k).subpixel_z().wrapping_add(1);
                self.game.set_sprite_subpixel_z(k, heads);
                if heads < 3 {
                    self.game.set_sprite_wall_collision(k, 96);
                    self.game.set_sprite_subtype(k, 1);
                } else {
                    self.game.set_sprite_subpixel_z(k, 0);
                    let defeated = self.game.get_u8(at::SPRITE_LIMIT_INSTANCE).wrapping_add(1);
                    self.game.set_u8(at::SPRITE_LIMIT_INSTANCE, defeated);
                    if defeated == 3 {
                        self.kill_friends();
                        self.game.set_sprite_state(k, 4);
                        self.game.set_sprite_scratch_a(k, 0);
                        self.game.set_sprite_main_delay(k, 255);
                        self.game.set_sprite_hit_timer(k, 255);
                        self.game.set_u8(
                            at::FLAG_BLOCK_LINK_MENU,
                            self.game.get_u8(at::FLAG_BLOCK_LINK_MENU).wrapping_add(1),
                        );
                        self.sfx3(k, 0x22);
                        return;
                    }
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_scratch_c(k, 6);
                    self.game.set_sprite_aux2_delay(k, 255);
                    self.game.set_sprite_ignore_projectile(k, 255);
                    self.hood_loses_head(k);
                }
            }
        }
        if self.game.sprite(k).scratch_a() != 0 {
            const G: [u8; 7] = [20, 19, 18, 17, 16, 15, 15];
            if self.game.sprite(k).main_delay() == 0 {
                self.game.set_sprite_state(k, 0);
            }
            self.game
                .set_sprite_graphics(k, G[(self.game.sprite(k).main_delay() >> 3) as usize]);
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
            if self.game.sprite(k).aux1_delay() == 8 {
                self.hood_glares(k);
            }
            self.hood_bumps(k);
            return;
        }
        self.game.set_u8(
            at::BLIND_MAIDEN_STATE,
            self.game.get_u8(at::BLIND_MAIDEN_STATE).wrapping_add(1),
        );
        if self.game.sprite(k).stunned() == 0 {
            if self.game.sprite(k).ai_state() != 0 {
                self.game.set_sprite_aux1_delay(k, 16);
                self.game.set_sprite_stunned(k, 128);
                self.game.set_sprite_ai_state(k, 0);
            }
        } else {
            self.game
                .set_sprite_stunned(k, self.game.sprite(k).stunned().wrapping_sub(1));
            self.game.set_sprite_ai_state(k, 0);
        }
        self.game
            .set_sprite_x_high(k, (self.game.get_u16(at::LINK_X_COORD) >> 8) as u8);
        self.game
            .set_sprite_y_high(k, (self.game.get_u16(at::LINK_Y_COORD) >> 8) as u8);
        match self.game.sprite(k).scratch_c() {
            0 => {
                self.game.set_u8(at::TRANSFER_VAR6, 0);
                self.game.set_u8(at::TRANSFER_VAR7, 0xa0);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 1);
                    self.game.set_sprite_aux2_delay(k, 96);
                } else if d == 80 {
                    does(self, k, Hooded::Greets);
                } else if d == 24 {
                    does(self, k, Hooded::Appears);
                }
            }
            1 => {
                self.hood_bumps(k);
                self.game.set_sprite_graphics(k, 9);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 2);
                    self.game.set_sprite_main_delay(k, 255);
                    self.game.set_sprite_ignore_projectile(k, 0);
                } else if d < 64 {
                    self.game.set_sprite_velocity_y(k, (-8i8) as u8);
                    self.move_y(k);
                }
                self.hood_looks(k);
                self.game.set_sprite_head_direction(k, 4);
            }
            2 => {
                const YV: [u8; 2] = [18, (-18i8) as u8];
                const XV: [u8; 2] = [24, (-24i8) as u8];
                const XP: [u8; 2] = [164, 76];
                self.hood_bumps(k);
                self.hood_looks(k);
                let subtype2 = self.game.sprite(k).subtype2();
                let change_wall = ((subtype2 & 127 == 0
                    && self.is_below_link(k).wrapping_add(2) != self.game.sprite(k).scratch_d())
                    || self.game.sprite(k).main_delay() == 0)
                    && self.game.sprite(k).x_low() < 0x78;
                if change_wall {
                    self.game.set_sprite_scratch_c(k, 3);
                    self.game
                        .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() & !1);
                    self.game
                        .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() & !1);
                    self.game.set_sprite_aux2_delay(k, 0x30);
                    return;
                }
                let j = (self.game.sprite(k).scratch_b() & 1) as usize;
                let y = self
                    .game
                    .sprite(k)
                    .velocity_y()
                    .wrapping_add(if j != 0 { 255 } else { 1 });
                self.game.set_sprite_velocity_y(k, y);
                if y == YV[j] {
                    self.game
                        .set_sprite_scratch_b(k, self.game.sprite(k).scratch_b().wrapping_add(1));
                }
                let j = (self.game.sprite(k).scratch_g() & 1) as usize;
                let x = self.game.sprite(k).velocity_x();
                if x != XV[j] {
                    self.game
                        .set_sprite_velocity_x(k, x.wrapping_add(if j != 0 { 255 } else { 1 }));
                }
                if self.game.sprite(k).x_low() & !1 == XP[j] {
                    self.game
                        .set_sprite_scratch_g(k, self.game.sprite(k).scratch_g().wrapping_add(1));
                }
                self.move_xy(k);
                let wallcoll = self.game.sprite(k).wall_collision();
                if wallcoll != 0 {
                    self.hood_flurry(k, wallcoll, spits);
                } else if subtype2 & 7 == 0 {
                    let way = self.game.sprite(k).head_direction() << 2;
                    does(self, k, Hooded::Looks(way));
                }
            }
            3 => {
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
                        self.game
                            .set_sprite_velocity_y(k, y.wrapping_add(if j != 0 { 254 } else { 2 }));
                    }
                    if self.game.sprite(k).y_low() & !3 == YP[j] {
                        self.game.set_sprite_scratch_c(k, 4);
                        self.game.set_sprite_scratch_b(
                            k,
                            self.game.sprite(k).scratch_d().wrapping_sub(1),
                        );
                    }
                    self.move_xy(k);
                    self.hood_slows_across(k, spits);
                }
            }
            4 => {
                self.hood_bumps(k);
                if self.game.sprite(k).subtype2() & 7 == 0 {
                    let j = self.game.sprite(k).scratch_d().wrapping_sub(2) as usize;
                    let gfx = [0, 9][j];
                    if self.game.sprite(k).graphics() == gfx {
                        self.game.set_sprite_main_delay(k, 254);
                        self.game.set_sprite_scratch_c(k, 2);
                        self.game
                            .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ 1);
                        self.game
                            .set_sprite_scratch_g(k, self.game.sprite(k).x_low() >> 7);
                    } else {
                        self.game.set_sprite_graphics(
                            k,
                            self.game.sprite(k).graphics().wrapping_add(if j != 0 {
                                1
                            } else {
                                255
                            }),
                        );
                    }
                }
                self.hood_slows_down(k, spits);
            }
            5 => self.hood_flurry(k, 0x65, spits),
            6 => {
                self.game.set_sprite_hit_timer(k, 0);
                self.game.set_sprite_head_direction(k, 12);
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 7);
                    self.game.set_sprite_aux2_delay(k, 39);
                    self.sfx1(k, 0x13);
                } else if d >= 224 {
                    self.game
                        .set_sprite_graphics(k, [14, 13, 12, 10][((d - 224) >> 3) as usize]);
                } else {
                    self.game.set_sprite_graphics(k, 14);
                }
            }
            7 => {
                let d = self.game.sprite(k).aux2_delay();
                if d == 0 {
                    self.game.set_sprite_scratch_c(k, 2);
                    self.game.set_sprite_main_delay(k, 128);
                    self.game.set_sprite_scratch_d(
                        k,
                        (self.game.sprite(k).y_low() >> 7).wrapping_add(2),
                    );
                    let x = self.game.sprite(k).x_low();
                    self.game
                        .set_sprite_scratch_g(k, x.wrapping_shl(2) | (x >> 7));
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                    self.game.set_sprite_ignore_projectile(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, [10, 11, 12, 13, 14][(d >> 3) as usize]);
                }
            }
            _ => {}
        }
    }
}
