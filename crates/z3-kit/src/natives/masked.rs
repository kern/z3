//! A horned beast behind a mask that has to be broken first, with a long tail.

use super::Mind;
use super::orbit::swing;
use super::places::Places;
use z3_engine::fields as at;
use z3_engine::sprite::{Sprite, SpriteHitBox, SpriteHooks};

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Lets a cloud burst at the place that is looked at now.
    pub fn bursts_quietly(&mut self, k: usize) {
        if let Some((j, _)) = self.spawn_from(k, 0) {
            self.game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 11);
            self.game.set_sprite_state(j, 4);
            self.game.set_sprite_flags2(j, 3);
            self.game.set_sprite_cel_flags(j, 12);
            self.set_sprite_x(j, self.game.get_u16(at::CUR_SPRITE_X));
            self.set_sprite_y(j, self.game.get_u16(at::CUR_SPRITE_Y));
            self.game.set_sprite_main_delay(j, 31);
            self.game.set_sprite_scratch_a(j, 31);
            self.game.set_sprite_floor(j, 2);
        }
    }

    /// Lets a cloud burst with a bang.
    pub fn bursts(&mut self, k: usize) {
        self.sfx2(k, 0xc);
        self.bursts_quietly(k);
    }

    /// Lets someone large die: slowly, in many clouds.
    pub fn large_one_dies(&mut self, k: usize) {
        self.game.set_sprite_state(k, 4);
        self.game.set_sprite_scratch_a(k, 0);
        self.game.set_sprite_main_delay(k, 224);
    }

    /// Prepares the beast and its tail.
    pub fn beast_begins(&mut self, k: usize) {
        self.game.set_tail_radius(0x30);
        self.game.set_tail_phase(0x80);
        self.game.set_tail_swing_state(0);
        self.game.set_tail_next(0);
        self.game.set_tail_velocity(0);
        self.beast_legs(k);
    }

    /// Lets the legs step.
    pub fn beast_legs(&mut self, k: usize) {
        const T: [u8; 32] = [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4,
            3, 2, 1,
        ];
        let t = self.game.sprite(k).subtype2() as usize;
        for i in (0..4).rev() {
            self.game.set_tail_leg_frame(i, T[(t + i * 8) & 31]);
        }
    }

    /// Swings the tail, and lets it strike at the hero.
    pub fn tail_swings(&mut self, k: usize) {
        self.game
            .set_tail_animation_clock(self.game.tail_animation_clock().wrapping_add(1));
        self.beast_legs(k);
        let mask = if self.game.sprite(k).animation_clock() != 0 {
            0
        } else {
            1
        };
        if self.game.get_u8(at::FRAME_COUNTER) & mask == 0 {
            let j = self.game.sprite(k).scratch_d() & 1;
            let v = self
                .game
                .tail_swing_state()
                .wrapping_add(if j != 0 { 255 } else { 1 });
            self.game.set_tail_swing_state(v);
            if v == [16u8, 240][j as usize] {
                self.game
                    .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
            }
            self.game
                .set_tail_phase(self.game.tail_phase().wrapping_add_signed(v as i8 as i16));
        }
        let a = self.game.sprite(k).animation_clock();
        if a == 0 {
            return;
        }
        if self.game.tail_swing_state() == 0 {
            self.sfx3(k, 6);
        }
        if a == 2 {
            let j = self.game.sprite(k).head_direction();
            let v = self
                .game
                .tail_velocity()
                .wrapping_add_signed(if j != 0 { -4 } else { 4 });
            self.game.set_tail_velocity(v);
            if v as u8 == if j != 0 { 132 } else { 124 } {
                self.game.set_sprite_animation_clock(k, 3);
            }
            self.game
                .set_tail_radius(self.game.tail_radius().wrapping_add(3));
        } else if a == 3 {
            let j = self.game.sprite(k).head_direction() ^ 1;
            let v = self
                .game
                .tail_velocity()
                .wrapping_add_signed(if j != 0 { -4 } else { 4 });
            self.game.set_tail_velocity(v);
            if v == 0 {
                self.game.set_sprite_animation_clock(k, 0);
            }
            self.game
                .set_tail_radius(self.game.tail_radius().wrapping_sub(3));
        } else if self.game.tail_swing_state() | self.game.sprite(k).aux3_delay() == 0 {
            let hd = self.game.tail_turn() & 1;
            self.game.set_sprite_head_direction(k, hd);
            let (r, _) = self.beside_link(k);
            if (r ^ 1) == hd {
                self.game.set_sprite_animation_clock(k, 2);
                let p = self.sound_pan(k);
                self.game.set_u8(at::SOUND_EFFECT_2, p | 0x26);
            }
        }
    }

    /// Walks, faster without the mask.
    pub fn beast_walks(&mut self, k: usize) {
        let mut n = 1
            + usize::from(self.game.get_u8(at::FRAME_COUNTER) & 3 == 0)
            + usize::from(self.game.sprite(k).scratch_c() >= 3);
        while n != 0 {
            let s = self.game.sprite(k).subtype2().wrapping_add(1);
            self.game.set_sprite_subtype2(k, s);
            if s & 15 == 0 {
                self.game.set_u8(at::SOUND_EFFECT_1, 0x21);
            }
            n -= 1;
        }
        self.move_xy(k);
    }

    /// Hurts whoever comes too close.
    pub fn beast_tramples(&mut self, k: usize) {
        if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0
            && self
                .game
                .hero()
                .x
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_X))
                .wrapping_add(36)
                < 72
            && self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.get_u16(at::CUR_SPRITE_Y))
                .wrapping_add(40)
                < 64
        {
            self.attempt_damage_to_link_plus_recoil(k);
        }
    }

    /// Now and then strikes or spits. True if it does.
    pub fn beast_strikes(&mut self, k: usize) -> bool {
        let s = self.game.sprite(k).subtype().wrapping_add(1);
        self.game.set_sprite_subtype(k, s);
        if s != 4 {
            return false;
        }
        self.game.set_sprite_subtype(k, 0);
        if self.random() & 1 != 0 {
            self.game.set_sprite_aux2_delay(k, 127);
            self.sfx3(k, 0x2a);
        } else {
            self.game.set_sprite_aux1_delay(k, 160);
        }
        true
    }

    /// A piece of the mask breaks off.
    pub fn mask_chips(&mut self, k: usize) {
        self.game.set_u8(
            at::TMP_COUNTER,
            self.game.sprite(k).scratch_c().wrapping_add(7),
        );
        self.mask_piece(k);
        self.sfx2(k, 0x1f);
    }

    /// What is left of the mask flies apart.
    pub fn mask_bursts(&mut self, k: usize) {
        for j in 1..16 {
            self.game.set_sprite_state(j, 0);
        }
        self.game.set_u8(at::TMP_COUNTER, 7);
        loop {
            self.mask_piece(k);
            let t = self.game.get_u8(at::TMP_COUNTER).wrapping_sub(1);
            self.game.set_u8(at::TMP_COUNTER, t);
            if (t as i8) < 0 {
                break;
            }
        }
        self.sfx2(k, 0x1f);
    }

    /// Spits a ball of fire.
    pub fn beast_spits(&mut self, k: usize, fire: u8) {
        if let Some(j) = self.spawn(k, fire) {
            self.set_sprite_y(j, self.sprite_y(j).wrapping_add(28));
            self.game.set_sprite_main_delay(j, 32);
            self.game.set_sprite_ignore_projectile(j, 32);
        }
    }

    /// The hammer breaks the mask, and throws the hero back.
    pub fn mask_meets_hammer(&mut self, k: usize) {
        if self.game.sprite(k).scratch_c() >= 3
            || self.game.get_u8(at::LINK_ITEM_IN_HAND) & 10 == 0
            || self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) == 0x80
        {
            return;
        }
        if !self.hammer_overlaps(k) {
            return;
        }
        self.game
            .set_sprite_health(k, self.game.sprite(k).health().wrapping_sub(1));
        self.game.set_u8(at::SOUND_EFFECT_2, 0x21);
        let (x, y) = self.aim(k, 0x30);
        self.game.hero_mut().speed_y = y.cast_signed();
        self.game.hero_mut().speed_x = x.cast_signed();
        self.game.set_u8(at::LINK_INCAPACITATED_TIMER, 8);
        if self.game.get_u8(at::REPULSESPARK_TIMER) == 0 {
            self.game.set_u8(at::REPULSESPARK_X_LO, y);
            self.game.set_u8(at::REPULSESPARK_Y_LO, x);
            self.game.set_u8(at::REPULSESPARK_TIMER, 5);
        }
        self.sfx2(k, 5);
    }

    /// One of ten pieces of the mask, as the counter says.
    pub fn mask_piece(&mut self, k: usize) {
        const X: [i8; 10] = [-16, 0, 16, -16, 0, 16, -8, 8, -16, 16];
        const Y: [i8; 10] = [24, 27, 24, 24, 27, 24, 27, 27, 24, 24];
        const Z: [i8; 10] = [29, 32, 29, 13, 16, 13, 0, 0, 13, 13];
        const XV: [i8; 10] = [-16, -4, 14, -12, 4, 18, -2, 2, -12, 18];
        const YV: [i8; 10] = [-8, -4, -6, 4, 2, 7, 6, 8, 4, 7];
        const ZV: [i8; 10] = [32, 40, 36, 37, 39, 34, 30, 33, 37, 34];
        const F: [u8; 10] = [0, 0, 0x40, 0, 0, 0x40, 0, 0x40, 0, 0x40];
        const G: [u8; 10] = [0, 1, 0, 2, 3, 2, 4, 4, 5, 5];
        let own = self.game.sprite(k).kind();
        if let Some(j) = self.spawn(k, own) {
            let i = self.game.get_u8(at::TMP_COUNTER) as usize;
            self.set_sprite_x(j, self.sprite_x(j).wrapping_add_signed(X[i] as i16));
            self.set_sprite_y(j, self.sprite_y(j).wrapping_add_signed(Y[i] as i16));
            self.game.set_sprite_z(j, Z[i] as u8);
            self.game.set_sprite_velocity_x(j, XV[i] as u8);
            self.game.set_sprite_velocity_y(j, YV[i] as u8);
            self.game.set_sprite_velocity_z(j, ZV[i] as u8);
            self.game.set_sprite_cel_flags(j, F[i] | 13);
            self.game.set_sprite_graphics(j, G[i]);
            self.game.set_sprite_scratch_c(j, 128);
            self.game.set_sprite_flags2(j, 0);
            self.game.set_sprite_aux1_delay(j, 12);
            self.game.set_sprite_ignore_projectile(j, 12);
            self.game.set_sprite_subtype(j, i as u8);
        }
    }

    /// Whether the head of the hammer is on the mask.
    pub fn hammer_overlaps(&mut self, k: usize) -> bool {
        let mut hitbox = SpriteHitBox::default();
        self.body().player_setup_action_hit_box(&mut hitbox);
        let y = self.game.sprite(k).y_low();
        self.game.set_sprite_y_low(k, y.wrapping_add(8));
        self.setup_sprite_hit_box(k, &mut hitbox);
        self.game.set_sprite_y_low(k, y);
        Sprite::<H>::check_if_hit_boxes_overlap(&hitbox)
    }

    /// Says where each of the sixteen parts of the tail is.
    pub fn tail_bends(&mut self, k: usize) {
        const M: [u8; 32] = [
            0xff, 0xf0, 0xe0, 0xd0, 0xc0, 0xb0, 0xa0, 0x90, 0x80, 0x70, 0x60, 0x50, 0x40, 0x30,
            0x20, 0x10, 0xff, 0xf8, 0xf0, 0xe8, 0xe0, 0xd8, 0xd0, 0xc8, 0xbc, 0xb0, 0xa0, 0x90,
            0x70, 0x40, 0x20, 0x10,
        ];
        const MB: [u8; 16] = [
            0xff, 0xf0, 0xe0, 0xd0, 0xc0, 0xb0, 0xa0, 0x90, 0x80, 0x70, 0x60, 0x50, 0x40, 0x30,
            0x20, 0x10,
        ];
        for (i, far) in MB.into_iter().enumerate() {
            let strikes = self.game.sprite(k).animation_clock() != 0;
            let j = i + if strikes { 16 } else { 0 };
            let rs = self
                .game
                .tail_phase()
                .wrapping_add(self.game.tail_velocity());
            let f = ((rs >> 8) as u8).wrapping_sub(1);
            let bend = if (f as i8) < 0 {
                0u16.wrapping_sub(rs)
            } else {
                rs
            };
            let r6 = ((u16::from(bend as u8) * u16::from(M[j])) >> 8) as u8;
            let angle = (rs & 0xff00)
                | if (f as i8) < 0 {
                    (r6 ^ 0xff) as u16
                } else {
                    r6 as u16
                };
            let r15 = ((self.game.tail_radius() as u16 * u16::from(far)) >> 8) as u8;
            self.game.set_tail_x(i, swing(angle, r15) as u8);
            self.game.set_tail_y(
                i,
                swing(angle.wrapping_add(0x80), r15).wrapping_sub(40) as u8,
            );
        }
    }

    /// A piece of the mask that flies off, bounces and is gone.
    pub fn flying_piece(&mut self, k: usize) {
        if self.return_if_inactive(k) {
            return;
        }
        if (self.game.get_u8(at::FRAME_COUNTER) & 7) | self.game.sprite(k).aux1_delay() == 0 {
            self.game
                .set_sprite_cel_flags(k, self.game.sprite(k).cel_flags() ^ 0x40);
        }
        self.move_xyz(k);
        self.game
            .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
        if (self.game.sprite(k).z() as i8) < 0 {
            self.game.set_sprite_z(k, 0);
            self.game.set_sprite_main_delay(k, 12);
            self.game.set_sprite_velocity_z(k, 24);
            self.game.set_sprite_graphics(k, 6);
        }
    }

    /// A beast behind a mask, which field C counts the pieces of. It walks to and
    /// fro, strikes with its tail and spits `fire`.
    pub fn masked_beast(&mut self, k: usize, fire: u8) {
        if self.game.sprite(k).state() == 6 {
            let t = self.game.sprite(k).main_delay();
            if t == 0 {
                self.game.set_sprite_state(k, 4);
                self.game.set_sprite_scratch_a(k, 0);
                self.game.set_sprite_main_delay(k, 224);
                return;
            }
            self.game.set_sprite_hit_timer(k, t | 240);
            let j = self.game.tail_next();
            if t < 128 && t & 7 == 0 && j != 16 {
                self.game.set_tail_next(j + 1);
                self.game.set_u16(
                    at::CUR_SPRITE_X,
                    self.sprite_x(k)
                        .wrapping_add_signed(self.game.tail_x(j as usize) as i8 as i16),
                );
                self.game.set_u16(
                    at::CUR_SPRITE_Y,
                    self.sprite_y(k)
                        .wrapping_add_signed(self.game.tail_y(j as usize) as i8 as i16),
                );
                self.bursts(k);
            }
            return;
        }
        if self.return_if_inactive(k) {
            return;
        }
        const TAB: [u8; 13] = [3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 1, 1, 0];
        let t = TAB[(self.game.sprite(k).health() >> 2) as usize];
        self.game.set_sprite_scratch_c(k, t);
        if t != self.game.sprite(k).scratch_e() {
            if t == 3 {
                self.game.set_sprite_hit_timer(k, 0);
                self.mask_bursts(k);
            } else {
                self.mask_chips(k);
            }
        }
        self.game.set_sprite_scratch_e(k, t);
        let _ = self.check_damage_from_link(k) != 0;
        self.tail_swings(k);
        self.beast_tramples(k);
        self.mask_meets_hammer(k);
        let a1 = self.game.sprite(k).aux1_delay();
        let a2 = self.game.sprite(k).aux2_delay();
        if a1 == 0 && a2 != 0 {
            if a2 == 0x40 {
                self.beast_spits(k, fire);
                if t >= 3 && self.game.sprite(k).animation_clock() == 0 {
                    self.game.set_sprite_animation_clock(k, 1);
                    self.game.set_sprite_aux3_delay(k, 32);
                }
            }
            return;
        } else if a1 != 0 {
            if a1 == 96 && self.game.sprite(k).animation_clock() == 0 {
                self.game.set_sprite_animation_clock(k, 1);
                self.game.set_sprite_aux3_delay(k, 32);
            }
            return;
        }
        const XV: [i8; 8] = [-12, -12, -4, 0, 4, 12, 12, 0];
        const YV: [i8; 8] = [0, 4, 12, 12, 12, 4, 0, 12];
        match self.game.sprite(k).ai_state() {
            0 => {
                if (self.game.sprite(k).hit_timer() != 0 || self.game.sprite(k).main_delay() == 0)
                    && !self.beast_strikes(k)
                {
                    let j = (self.random() & 7) as usize;
                    self.game.set_sprite_velocity_x(k, XV[j] as u8);
                    self.game.set_sprite_velocity_y(k, YV[j] as u8);
                    self.game.set_sprite_main_delay(k, 64);
                    if t >= 3 {
                        self.game
                            .set_sprite_velocity_x(k, self.game.sprite(k).velocity_x() << 1);
                        self.game
                            .set_sprite_velocity_y(k, self.game.sprite(k).velocity_y() << 1);
                        self.game
                            .set_sprite_main_delay(k, self.game.sprite(k).main_delay() >> 1);
                    }
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                self.beast_walks(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ai_state(k, 2);
                }
            }
            2 => {
                if (self.game.sprite(k).hit_timer() != 0 || self.game.sprite(k).main_delay() == 0)
                    && !self.beast_strikes(k)
                {
                    self.game.set_sprite_main_delay(
                        k,
                        if self.game.sprite(k).scratch_e() >= 3 {
                            32
                        } else {
                            64
                        },
                    );
                    self.game.set_sprite_velocity_x(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_x()),
                    );
                    self.game.set_sprite_velocity_y(
                        k,
                        0u8.wrapping_sub(self.game.sprite(k).velocity_y()),
                    );
                    self.game.set_sprite_ai_state(k, 3);
                }
            }
            3 => {
                self.beast_walks(k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 64);
                }
            }
            _ => {}
        }
    }

    /// Fire that bursts into three.
    pub fn splits_in_three(&mut self, k: usize) {
        const X: [i8; 3] = [0, 28, -28];
        const Y: [i8; 3] = [-32, 24, 24];
        const D: [u8; 6] = [32, 80, 128, 32, 80, 128];
        self.sfx3(k, 0x36);
        self.game.set_sprite_state(k, 0);
        let r = self.random();
        self.game.set_u8(at::CHARACTER_TEMP, r);
        let own = self.game.sprite(k).kind();
        for i in (0..3).rev() {
            if let Some(j) = self.spawn(k, own) {
                self.game.set_sprite_velocity_x(j, X[i] as u8);
                self.game.set_sprite_velocity_y(j, Y[i] as u8);
                self.game.set_sprite_ai_state(j, 3);
                self.game.set_sprite_ignore_projectile(j, 3);
                self.game
                    .set_sprite_main_delay(j, D[((r & 3) as usize) + i]);
                self.game.set_sprite_head_direction(j, 0);
                self.game.set_sprite_graphics(j, 1);
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 255);
    }

    /// Fire that bursts into four.
    pub fn splits_in_four(&mut self, k: usize) {
        const X: [i8; 4] = [32, 32, -32, -32];
        const Y: [i8; 4] = [-32, 32, -32, 32];
        self.sfx3(k, 0x36);
        self.game.set_sprite_state(k, 0);
        let own = self.game.sprite(k).kind();
        for i in (0..4).rev() {
            if let Some(j) = self.spawn(k, own) {
                self.game.set_sprite_velocity_x(j, X[i] as u8);
                self.game.set_sprite_velocity_y(j, Y[i] as u8);
                self.game.set_sprite_ai_state(j, 4);
                self.game.set_sprite_ignore_projectile(j, 4);
            }
        }
        self.game.set_u8(at::TMP_COUNTER, 255);
    }
}
