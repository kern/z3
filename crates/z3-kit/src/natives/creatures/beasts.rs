//! Large and heavy ones: lizards, statues, rocks, towers and the chained.

use crate::natives::trails::{chain_link, set_chain_link};
use crate::natives::{Mind, RING_X, RING_Y};
use z3_engine::characters::sprite::SpriteHooks;
use z3_engine::characters::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Walks and breathes fire.
    pub fn lizard(
        &mut self,
        k: usize,
        turns: &mut impl FnMut(&mut Self, usize),
        spits: &mut impl FnMut(&mut Self, usize),
    ) {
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
            0 => {
                self.game.set_sprite_ai_state(k, 1);
                let d = self.random() & 3;
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_flags(k, 176);
                loop {
                    let j = self.game.sprite(k).scratch_d() as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j]);
                    if self.check_tile_collision(k) == 0 {
                        break;
                    }
                    self.game.set_sprite_scratch_d(k, (j as u8 + 1) & 3);
                }
                turns(self, k);
            }
            1 => {
                self.move_xy(k);
                if self.check_tile_collision(k) != 0 {
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d() ^ 1);
                    turns(self, k);
                }
                if self.game.sprite(k).x_low() & 0x1f == 4
                    && self.game.sprite(k).y_low() & 0x1f == 0x1b
                    && self.random() & 3 == 0
                {
                    self.game.set_sprite_main_delay(k, 111);
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let j = ((s & 4) | self.game.sprite(k).scratch_d()) as usize;
                self.game.set_sprite_graphics(k, G[j]);
                self.game
                    .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() & !0x40 | F[j]);
            }
            2 => {
                let t = self.game.sprite(k).main_delay();
                if t == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                }
                let j = t.wrapping_sub(0x20) < 0x30;
                if j && t & 0xf == 0 {
                    spits(self, k);
                }
                self.game.set_sprite_graphics(
                    k,
                    FG[(j as usize) * 4 + self.game.sprite(k).scratch_d() as usize],
                );
            }
            _ => {}
        }
    }

    /// Wakes when it is touched, and hops after the hero.
    pub fn statue(&mut self, slot: usize, stops_dash: &mut impl FnMut(&mut Self)) {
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
                .set_sprite_flags3(slot, self.game.sprite(slot).flags3() | 0x40);
            let delay = self.game.sprite(slot).main_delay();
            if delay == 1 {
                self.game
                    .set_sprite_flags3(slot, self.game.sprite(slot).flags3() & !0x40);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game
                    .set_sprite_flags2(slot, self.game.sprite(slot).flags2() & !0x80);
                self.game.set_sprite_cel_flags(slot, 0xb);
            } else {
                if (((slot as u8) ^ self.game.scene().frame) & 3) == 0
                    && self
                        .game
                        .hero()
                        .x
                        .wrapping_sub(self.game.cast().x)
                        .wrapping_add(31)
                        < 62
                    && self
                        .game
                        .hero()
                        .y
                        .wrapping_add(8)
                        .wrapping_sub(self.game.cast().y)
                        .wrapping_add(48)
                        < 88
                    && delay == 0
                {
                    self.game.set_sprite_main_delay(slot, 48);
                    self.sfx2(slot, 0x22);
                }
                if self.check_damage_same_layer(slot) {
                    self.nullify_hookshot_drag();
                    stops_dash(self);
                }
                let delay = self.game.sprite(slot).main_delay();
                if delay != 0 {
                    self.game.set_sprite_cel_flags(
                        slot,
                        self.game.sprite(slot).cel_flags() ^ (delay >> 1 & 0xe),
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
                self.game.set_sprite_main_delay(slot, 8);
                self.game.set_sprite_velocity_z(slot, 16);
                self.apply_speed_towards_link(slot, 12);
            }
        }
    }

    /// Paces along its line and throws.
    pub fn centaur(
        &mut self,
        k: usize,
        throws: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
    ) {
        const ATTACK: [u8; 4] = [5, 2, 8, 10];
        const GFX: [u8; 8] = [3, 0, 6, 9, 4, 1, 7, 10];
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        let d = self.direction_to_face_link(k);
        self.game.set_sprite_scratch_d(k, d);
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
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
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 80);
                }
                let i = ((self.game.sprite(k).subtype2() & 4) | d) as usize;
                self.game.set_sprite_graphics(k, GFX[i]);
            }
            1 => {
                let mut advance = self.game.sprite(k).main_delay() == 0;
                if !advance {
                    if ((k as u8) ^ self.game.scene().frame) & 3 == 0 {
                        let x = u16::from_le_bytes([
                            self.game.sprite(k).scratch_a(),
                            self.game.sprite(k).scratch_b(),
                        ]);
                        let y = u16::from_le_bytes([
                            self.game.sprite(k).scratch_c(),
                            self.game.sprite(k).scratch_e(),
                        ]);
                        advance = x.wrapping_sub(self.game.cast().x).wrapping_add(5) < 10
                            && y.wrapping_sub(self.game.cast().y).wrapping_add(5) < 10;
                        if !advance {
                            let (xv, yv) = self.aim_at(k, (x, y), 24);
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
                                .set_sprite_graphics(k, GFX[((s & 4) | d) as usize]);
                        }
                    }
                }
                if advance {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game.set_sprite_main_delay(k, 32);
                }
            }
            2 => {
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    let next = (self.random() & 15) + 16;
                    self.game.set_sprite_main_delay(k, next);
                    self.game.set_sprite_ai_state(k, 0);
                    return;
                }
                if delay == 16
                    && let Some(j) = throws(self, k)
                    && self.game.pack().shield != 3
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
        const Y_VELOCITY: [i8; 4] = [0, 0, 32, -32];
        const X_VELOCITY: [i8; 4] = [32, -32, 0, 0];
        if self.return_if_inactive(k) {
            return;
        }
        let f = self.game.sprite(k).scratch_f();
        if f == 0 && self.check_damage_from_link(k) & 1 != 0 && self.game.sounds().effect_a == 0 {
            self.sfx2(k, 0x0b);
        }
        if self.check_damage_same_layer(k) {
            self.nullify_hookshot_drag();
            stops_dash(self);
        }
        if f == 14 {
            self.game.set_sprite_ai_state(k, 2);
            self.game.set_sprite_aux1_delay(k, 255);
            self.game.set_sprite_aux2_delay(k, 64);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() & !0x80);
                self.game
                    .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() & !4);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() & !0x40);
                self.game.set_sprite_ai_state(k, 1);
                let delay = (self.random() & 31).wrapping_add(32);
                self.game.set_sprite_main_delay(k, delay);
                let b = self.game.sprite(k).scratch_b().wrapping_add(1);
                let direction = if b == 4 {
                    self.game.set_sprite_scratch_b(k, 0);
                    self.direction_to_face_link(k)
                } else {
                    self.game.set_sprite_scratch_b(k, b);
                    self.random() & 3
                };
                self.rock_beast_goes(k, direction, &X_VELOCITY, &Y_VELOCITY);
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 32);
                } else {
                    self.move_xy(k);
                    if self.check_tile_collision(k) != 0 {
                        let direction = self.game.sprite(k).scratch_d() ^ 1;
                        self.rock_beast_goes(k, direction, &X_VELOCITY, &Y_VELOCITY);
                        // C jumps to the `set_dir` label in case 0, whose
                        // trailing `break` skips the walking-animation update.
                        return;
                    }
                    let subtype = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, subtype);
                    self.game.set_sprite_scratch_a(
                        k,
                        (self.game.sprite(k).scratch_d() << 1) | ((subtype >> 2) & 1),
                    );
                }
            }
            2 => {
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() | 0x80);
                self.game
                    .set_sprite_deflection_bits(k, self.game.sprite(k).deflection_bits() | 4);
                self.game
                    .set_sprite_flags3(k, self.game.sprite(k).flags3() | 0x40);
                if self.game.scene().frame & 1 == 0 {
                    let aux1 = self.game.sprite(k).aux1_delay();
                    if aux1 == 0 {
                        self.game.set_sprite_ai_state(k, 0);
                        self.game.set_sprite_main_delay(k, 16);
                    } else if aux1 == 0x20 {
                        self.game.set_sprite_aux2_delay(k, 0x40);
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
        x_velocity: &[i8; 4],
        y_velocity: &[i8; 4],
    ) {
        self.game.set_sprite_scratch_d(k, direction);
        let j = usize::from(direction);
        self.game.set_sprite_velocity_x(k, x_velocity[j] as u8);
        self.game.set_sprite_velocity_y(k, y_velocity[j] as u8);
    }

    /// Strains at its chain, and lunges at the hero as far as that goes.
    pub fn chained_beast(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.chain_follows(k);
        if ((k as u8) ^ self.game.scene().frame) & 3 == 0
            && (self.game.sprite(k).velocity_x() | self.game.sprite(k).velocity_y()) != 0
        {
            let a = Self::convert_velocity_to_angle(
                self.game.sprite(k).velocity_x(),
                self.game.sprite(k).velocity_y(),
            ) & 15;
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
        let close = self.game.cast().x.wrapping_sub(x).wrapping_add(48) < 96
            && self.game.cast().y.wrapping_sub(y).wrapping_add(48) < 96;
        self.game.set_sprite_animation_clock(k, u8::from(close));
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if s == 4 {
                        let j = (self.random() & 15) as usize;
                        self.game.set_sprite_subtype2(k, 0);
                        self.game.set_sprite_ai_state(k, 2);
                        self.game
                            .set_sprite_velocity_x(k, RING_X[j].wrapping_mul(4) as u8);
                        self.game
                            .set_sprite_velocity_y(k, RING_Y[j].wrapping_mul(4) as u8);
                        let _ = self.random();
                        self.apply_speed_towards_link(k, 64);
                        self.sfx3(k, 4);
                    } else {
                        let delay = (self.random() & 31) + 16;
                        let j = (self.random() & 15) as usize;
                        self.game.set_sprite_main_delay(k, delay);
                        self.game.set_sprite_velocity_x(k, RING_X[j] as u8);
                        self.game.set_sprite_velocity_y(k, RING_Y[j] as u8);
                        self.game.set_sprite_ai_state(k, 1);
                    }
                } else {
                    self.game.set_sprite_velocity_x(k, 0);
                    self.game.set_sprite_velocity_y(k, 0);
                }
            }
            1 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ai_state(k, 0);
                }
                if self.game.sprite(k).main_delay() & 15 == 0 {
                    self.chain_settles(k);
                }
                if self.game.sprite(k).z() == 0 {
                    self.game.set_sprite_velocity_z(k, 16);
                }
                if !close {
                    let (xv, yv) = self.aim_at(k, (x, y), 16);
                    self.game.set_sprite_velocity_x(k, xv);
                    self.game.set_sprite_velocity_y(k, yv);
                    self.move_xy(k);
                    self.game.set_sprite_main_delay(k, 12);
                }
            }
            2 => {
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
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_aux1_delay(k, 48);
                }
                self.chain_settles(k);
                self.chain_settles(k);
            }
            3 => {
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 48);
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
        let mut p = k * 8;
        let dx = self.chain_hist_x(p).wrapping_sub(x);
        let dy = self.chain_hist_y(p).wrapping_sub(y);
        p += 1;
        for _ in 0..6 {
            let x3 = x.wrapping_add(share(dx, M[(p & 7) - 1]));
            let y3 = y.wrapping_add(share(dy, M[(p & 7) - 1]));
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
        let mut p = k * 8;
        self.set_chain_hist_x(p, self.game.cast().x);
        self.set_chain_hist_y(p, self.game.cast().y);
        for _ in 0..6 {
            let x = self.chain_hist_x(p).wrapping_sub(self.chain_hist_x(p + 1));
            if (x.wrapping_sub(8) as i16) >= 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_sub(8));
            } else if (x.wrapping_add(8) as i16) < 0 {
                self.set_chain_hist_x(p + 1, self.chain_hist_x(p).wrapping_add(8));
            }
            let y = self.chain_hist_y(p).wrapping_sub(self.chain_hist_y(p + 1));
            if (y.wrapping_sub(8) as i16) >= 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_sub(8));
            } else if (y.wrapping_add(8) as i16) < 0 {
                self.set_chain_hist_y(p + 1, self.chain_hist_y(p).wrapping_add(8));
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
        if self.return_if_inactive(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        self.move_xyz(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_velocity_z(k, 16);
            self.game.set_sprite_z(k, 0);
        }
        if self.bounce_from_tile_collision(k) != 0 {
            self.sfx2(k, 0x21);
        }
        if self.game.sprite(k).scratch_g() >= 3 {
            self.game.set_sprite_state(k, 6);
            self.game.set_sprite_main_delay(k, 10);
            self.game.set_sprite_flags5(k, 0);
            self.sfx2(k, 0x1e);
        }
    }

    /// Hops along in one piece, and loses its lowest part with each hit.
    /// Field A counts the parts, and field B says how high one is.
    pub fn tower(&mut self, k: usize, loses_part: &mut impl FnMut(&mut Self, usize)) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).scratch_a() != 0 && self.game.sprite(k).scratch_f() == 15 {
            self.game.set_sprite_scratch_f(k, 6);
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
                self.game.set_sprite_health(k, 17);
            }
            let xv = self.game.sprite(k).velocity_x();
            let yv = self.game.sprite(k).velocity_y();
            self.game
                .set_sprite_velocity_x(k, xv.wrapping_add(if (xv as i8) < 0 { 252 } else { 4 }));
            self.game
                .set_sprite_velocity_y(k, yv.wrapping_add(if (yv as i8) < 0 { 252 } else { 4 }));
            loses_part(self, k);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        match self.game.sprite(k).ai_state() {
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_velocity_z(k, 16);
                } else {
                    const B: [u8; 8] = [8, 7, 6, 5, 4, 5, 6, 7];
                    self.game.set_sprite_scratch_b(
                        k,
                        B[(self.game.sprite(k).main_delay() >> 1) as usize],
                    );
                }
            }
            1 => {
                self.move_xyz(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 15);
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
    let product = ((magnitude as u16 * b as u16) >> 8) as u8;
    if (lo as i8) < 0 {
        !(product as u16)
    } else {
        product as u16
    }
}
