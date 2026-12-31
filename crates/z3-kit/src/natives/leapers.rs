use super::Mind;
use z3_engine::fields as at;
use z3_engine::numbers::Amount;
use z3_engine::sprite::SpriteHooks;
use z3_engine::sprite_state::SpriteField;

impl<H: SpriteHooks> Mind<'_, '_, H> {
    /// Sits, then hops off somewhere.
    pub fn hopper(&mut self, k: usize) {
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.check_damage_to_and_from_link(k);
        let subtype = self.game.sprite(k).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(k, subtype);
        self.game.set_sprite_graphics(k, (subtype >> 3) & 3);
        match self.game.sprite(k).ai_state() {
            0 if self.game.sprite(k).main_delay() == 0 => {
                self.apply_speed_towards_link(k, 16);
                let z_velocity = (self.random() & 15).wrapping_add(20);
                self.game.set_sprite_velocity_z(k, z_velocity);
                self.game.set_sprite_ai_state(k, 1);
            }
            1 => {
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
                    self.game.set_sprite_main_delay(k, 48);
                    self.game.set_sprite_ai_state(k, 0);
                }
            }
            _ => {}
        }
    }

    /// Hops high on long legs.
    pub fn strider(&mut self, k: usize) {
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
            0 => {
                const DIR: [u8; 4] = [3, 2, 1, 0];
                const XV: [u8; 4] = [16, 240, 16, 240];
                const YV: [u8; 4] = [16, 16, 240, 240];
                let direction = self.direction_to_face_link(k);
                let (_, dx, dy) = self.direction_and_deltas(k);
                if dx.wrapping_add(40) < 80
                    && dy.wrapping_add(40) < 80
                    && self.game.get_u8(at::PLAYER_CEL_Y_OFFSET) != 0x80
                    && self.game.sprite(k).z() | self.game.sprite(k).pause() == 0
                    && self.game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) == self.game.sprite(k).floor()
                    && direction
                        != DIR[usize::from(self.game.get_u8(at::LINK_DIRECTION_FACING) >> 1)]
                {
                    let (x, y) = self.aim(k, 32);
                    self.game.set_sprite_velocity_x(k, x.wrapping_neg());
                    self.game.set_sprite_velocity_y(k, y.wrapping_neg());
                    self.game.set_sprite_velocity_z(k, 16);
                    self.game.set_sprite_ai_state(k, 1);
                    return;
                }
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let hops = self.game.sprite(k).scratch_b().wrapping_add(1);
                    self.game.set_sprite_scratch_b(k, hops);
                    let j = if hops == 4 {
                        self.game.set_sprite_scratch_b(k, 0);
                        self.game.set_sprite_ai_state(k, 2);
                        let timer = (self.random() & 63) + 48;
                        self.game.set_sprite_main_delay(k, timer);
                        self.game.set_sprite_velocity_z(k, 12);
                        usize::from(self.is_below_link(k)) * 2
                            + usize::from(self.is_right_of_link(k))
                    } else {
                        let zv = (self.random() & 7) + 24;
                        self.game.set_sprite_velocity_z(k, zv);
                        usize::from(self.random() & 3)
                    };
                    self.game.set_sprite_velocity_x(k, XV[j]);
                    self.game.set_sprite_velocity_y(k, YV[j]);
                } else {
                    self.game.set_sprite_graphics(k, delay >> 4 & 1);
                }
            }
            1 => {
                if self.game.sprite(k).z() == 0 {
                    self.strider_rests(k);
                } else {
                    self.game.set_sprite_graphics(k, 2);
                }
            }
            2 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.strider_rests(k);
                } else {
                    if self.game.sprite(k).z() == 0 {
                        self.game.set_sprite_velocity_z(k, 12);
                        self.game.set_sprite_z(k, 1);
                        self.game.set_sprite_aux1_delay(k, 8);
                    }
                    self.game.set_sprite_graphics(k, 2);
                }
            }
            _ => {}
        }
    }

    /// Waddles, then slides on its belly.
    pub fn penguin(&mut self, k: usize) {
        if self.game.sprite(k).scratch_f() != 0 || self.game.sprite(k).wall_collision() & 15 != 0 {
            self.game.set_sprite_ai_state(k, 0);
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
            0 => {
                let d = self.direction_to_face_link(k);
                self.game.set_sprite_scratch_d(k, d);
                self.game.set_sprite_ai_state(k, 1)
            }
            1 => {
                if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 3 == 0 {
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
                        self.game.set_sprite_main_delay(k, 15);
                        self.game.set_sprite_ai_state(k, 2)
                    }
                }
                self.game
                    .set_sprite_scratch_a(k, (self.game.get_u8(at::FRAME_COUNTER) & 4) >> 2)
            }
            2 => {
                const J: [u8; 4] = [4, 4, 3, 2];
                let delay = self.game.sprite(k).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 3)
                } else if delay == 5 {
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 24)
                }
                self.game.set_sprite_scratch_a(k, J[(delay >> 2) as usize])
            }
            3 if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0
                && self.game.sprite(k).z() == 0 =>
            {
                const GX: [i8; 8] = [4, 4, 4, 4, 0, 4, 8, 12];
                const GY: [i8; 8] = [8, 10, 12, 14, 12, 12, 12, 12];
                let d = self.game.sprite(k).scratch_d();
                let ix = (self.random() & 3) as usize + usize::from(d >= 2) * 4;
                let iy = (self.random() & 3) as usize + usize::from(d >= 2) * 4;
                self.body()
                    .sprite_garnish_spawn_sparkle_limited(k, GX[ix] as u16, GY[iy] as u16)
            }
            _ => {}
        }
    }

    /// How a [`Self::strider`] gathers for the next hop.
    pub fn strider_rests(&mut self, k: usize) {
        self.game.set_sprite_ai_state(k, 0);
        let delay = (self.random() & 63) + 72;
        self.game.set_sprite_main_delay(k, delay);
        self.game.set_sprite_velocity_x(k, 0);
        self.game.set_sprite_velocity_y(k, 0);
    }

    /// Bursts out of the floor under the hero, and then hops after them.
    pub fn slime(&mut self, k: usize, speed: u8) {
        if self.return_if_inactive(k) {
            return;
        }
        if self.game.sprite(k).ai_state() >= 2 {
            self.check_damage_from_link(k);
        }
        if self.return_if_recoiling(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                let bak = self.game.sprite(k).flags4();
                self.game.set_sprite_flags4(k, bak | 9);
                self.game
                    .set_sprite_flags2(k, self.game.sprite(k).flags2() | 0x80);
                let hit = self.check_damage_to_link(k);
                self.game.set_sprite_flags4(k, bak);
                if hit {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game.set_sprite_main_delay(k, 127);
                    self.game
                        .set_sprite_flags2(k, self.game.sprite(k).flags2() & !0x80);
                    self.set_sprite_x(k, self.game.get_u16(at::LINK_X_COORD));
                    self.set_sprite_y(k, self.game.get_u16(at::LINK_Y_COORD).wrapping_add(8));
                    self.game.set_sprite_aux4_delay(k, 48);
                    self.game.set_sprite_ignore_projectile(k, 0);
                }
            }
            1 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.game.set_sprite_ai_state(k, 2);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                    self.apply_speed_towards_link(k, 16);
                    self.sfx3(k, 0x30);
                } else {
                    const G: [u8; 16] = [0, 1, 7, 7, 6, 6, 5, 5, 6, 6, 5, 5, 4, 4, 4, 4];
                    self.game.set_sprite_graphics(k, G[(d >> 3) as usize]);
                }
            }
            2 => {
                let d = self.game.sprite(k).main_delay();
                if d == 0 {
                    self.check_damage_from_link(k);
                    self.move_xy(k);
                    self.check_tile_collision(k);
                    let old = self.game.sprite(k).z();
                    self.move_z(k);
                    let zv = self.game.sprite(k).signed_field(SpriteField::VelocityZ);
                    if zv >= -64 {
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
                        self.game.set_sprite_main_delay(k, 31);
                        self.game.set_sprite_head_direction(k, 8);
                    }
                } else if d == 1 {
                    self.game.set_sprite_main_delay(k, 32);
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_graphics(k, 0);
                } else {
                    self.game
                        .set_sprite_graphics(k, if (d - 1) >> 4 == 0 { 0 } else { 1 });
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::VelocityX,
                        if self.game.get_u8(at::FRAME_COUNTER) >> 1 & 1 == 0 {
                            -8
                        } else {
                            8
                        },
                    );
                    self.move_x(k);
                }
            }
            3 => {
                self.check_damage_to_link(k);
                if self.game.sprite(k).aux1_delay() == 0 {
                    self.apply_speed_towards_link(k, speed);
                    let r = self.random();
                    self.game.set_sprite_aux1_delay(k, r & 63 | 96);
                    let f = self.game.sprite(k).cel_flags() & 0x3f
                        | if self.game.sprite(k).signed_field(SpriteField::VelocityX) < 0 {
                            0x40
                        } else {
                            0
                        };
                    self.game.set_sprite_cel_flags(k, f);
                }
                if self.game.sprite(k).aux2_delay() == 0 {
                    let s = self.game.sprite(k).subtype2().wrapping_add(1);
                    self.game.set_sprite_subtype2(k, s);
                    if (s & 14) == 0 && self.game.sprite(k).wall_collision() == 0 {
                        self.move_xy(k);
                        let g = self.game.sprite(k).scratch_g().wrapping_add(1);
                        self.game.set_sprite_scratch_g(k, g);
                        if g == self.game.sprite(k).head_direction() {
                            self.game.set_sprite_scratch_g(k, 0);
                            let r = self.random();
                            self.game.set_sprite_aux2_delay(k, (r & 31) + 64);
                            let r = self.random();
                            self.game.set_sprite_head_direction(k, r & 31 | 16);
                        }
                    }
                    self.check_tile_collision(k);
                    self.game.set_sprite_graphics(k, (s & 8) >> 3);
                } else {
                    self.game.set_sprite_graphics(
                        k,
                        u8::from(self.game.sprite(k).aux2_delay() & 0x10 != 0),
                    );
                }
            }
            _ => {}
        }
    }

    /// Runs off in hops.
    pub fn squirrel(&mut self, slot: usize) {
        if self.return_if_inactive(slot) {
            return;
        }
        self.move_xy(slot);
        self.move_z(slot);
        self.game
            .set_sprite_velocity_z(slot, self.game.sprite(slot).velocity_z().wrapping_sub(2));
        if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
            self.game.set_sprite_z(slot, 0);
            self.game.set_sprite_velocity_z(slot, 16);
            self.game.set_sprite_main_delay(slot, 12);
        }
        self.game
            .set_sprite_graphics(slot, u8::from(self.game.sprite(slot).main_delay() != 0));
    }

    /// Struts and hops.
    pub fn ostrich(&mut self, k: usize) {
        const GFX: [u8; 4] = [0, 1, 0, 2];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.game.set_sprite_graphics(
                    k,
                    if self.game.get_u8(at::FRAME_COUNTER) & 0x18 != 0 {
                        3
                    } else {
                        0
                    },
                );
                if self.game.get_u8(at::ANIMALS_LEAVING) != 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, -8);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, -16);
                }
            }
            1 => {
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
                        .set_sprite_signed_field(k, SpriteField::VelocityZ, 32);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_subtype2(k, 0);
                    self.game.set_sprite_scratch_a(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                let a = self.game.sprite(k).scratch_a();
                if s & 7 == 0 && a != 3 {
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
        const X_OFFSET: [i8; 4] = [-32, 32, 0, 0];
        const Y_OFFSET: [i8; 4] = [0, 0, -32, 32];
        let state = self.game.sprite(slot).ai_state();
        if self.return_if_inactive(slot) {
            return;
        }
        match state {
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 1);
                    self.game.set_sprite_main_delay(slot, 8);
                    let direction = usize::from(self.random() & 3);
                    let home_x = u16::from(self.game.sprite(slot).scratch_a())
                        | (u16::from(self.game.sprite(slot).scratch_b()) << 8);
                    let home_y = u16::from(self.game.sprite(slot).scratch_c())
                        | (u16::from(self.game.sprite(slot).head_direction()) << 8);
                    self.set_sprite_x(slot, home_x.wrapping_add(X_OFFSET[direction] as i16 as u16));
                    self.set_sprite_y(slot, home_y.wrapping_add(Y_OFFSET[direction] as i16 as u16));
                }
            }
            1 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 2);
                    self.game.set_sprite_main_delay(slot, 16);
                } else {
                    self.game.set_sprite_graphics(slot, delay >> 2 & 1);
                    checks_hole(self, slot);
                }
            }
            2 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(slot, 3);
                    self.game.set_sprite_velocity_z(slot, 64);
                }
                self.game.set_sprite_graphics(slot, 2);
                checks_hole(self, slot);
            }
            3 => {
                self.check_damage_to_and_from_link(slot);
                self.move_z(slot);
                self.game.set_sprite_velocity_z(
                    slot,
                    self.game.sprite(slot).velocity_z().wrapping_sub(2),
                );
                if self.game.sprite(slot).signed_field(SpriteField::Z) < 0 {
                    self.game.set_sprite_z(slot, 0);
                    self.game.set_sprite_ai_state(slot, 4);
                    self.game.set_sprite_main_delay(slot, 16);
                    checks_hole(self, slot);
                }
            }
            4 => {
                let delay = self.game.sprite(slot).main_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(slot, 0);
                    self.game.set_sprite_main_delay(slot, 32);
                } else {
                    self.game.set_sprite_graphics(slot, delay >> 2 & 1);
                }
                checks_hole(self, slot);
            }
            5 => is_caught(self, slot),
            _ => {}
        }
    }

    /// Flaps on land until it is back in the water.
    pub fn fish(
        &mut self,
        k: usize,
        splashes: &mut impl FnMut(&mut Self, usize) -> Option<usize>,
        spawns: &mut impl FnMut(&mut Self, usize, u8) -> Option<usize>,
        puts_there: &mut impl FnMut(&mut Self, usize),
    ) {
        const XV: [i8; 8] = [0, 12, 16, 12, 0, -12, -16, -12];
        const YV: [i8; 8] = [-16, -12, 0, 12, 16, 12, 0, -12];
        const TAB: [u8; 2] = [2, 0];
        const G: [u8; 3] = [1, 5, 3];
        const G2: [u8; 17] = [5, 5, 6, 6, 5, 5, 4, 4, 3, 7, 7, 8, 8, 7, 7, 8, 8];
        if self.return_if_inactive(k) {
            return;
        }
        match self.game.sprite(k).ai_state() {
            0 => {
                self.check_tile_collision(k);
                if self.game.get_u8(at::SPRITE_TILETYPE) == 8 {
                    self.game.set_sprite_state(k, 0);
                } else {
                    self.game.set_sprite_ai_state(k, 1);
                }
            }
            1 => {
                self.return_if_lifted_permissive(k);
                self.bounce_from_tile_collision(k);
                self.move_xyz(k);
                self.game
                    .set_sprite_velocity_z(k, self.game.sprite(k).velocity_z().wrapping_sub(2));
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    let tile = self.game.get_u8(at::SPRITE_TILETYPE);
                    if tile == 9 {
                        splashes(self, k);
                    } else if tile == 8 {
                        self.game.set_sprite_state(k, 0);
                        splashes(self, k);
                    }
                    let zv = (self.random() & 15) + 16;
                    self.game.set_sprite_velocity_z(k, zv);
                    let j = usize::from(self.random() & 7);
                    self.game.set_sprite_velocity_x(k, XV[j] as u8);
                    self.game.set_sprite_velocity_y(k, YV[j] as u8);
                    self.game
                        .set_sprite_scratch_d(k, self.game.sprite(k).scratch_d().wrapping_add(1));
                    self.game.set_sprite_subtype2(k, 3);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                if s & 7 == 0 {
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
                        + (self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1),
                );
            }
            2 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    self.game.set_sprite_velocity_z(k, 48);
                    splashes(self, k);
                }
            }
            3 => {
                self.move_z(k);
                let zv = self.game.sprite(k).velocity_z().wrapping_sub(2);
                self.game.set_sprite_velocity_z(k, zv);
                if zv == 0 && self.game.sprite(k).scratch_a() != 0 {
                    self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x176);
                    self.show_message_minimal();
                }
                if (self.game.sprite(k).z() as i8) < 0 {
                    self.game.set_sprite_z(k, 0);
                    splashes(self, k);
                    if self.game.sprite(k).scratch_a() != 0
                        && let Some(j) = spawns(self, k, 0xdb)
                    {
                        puts_there(self, j);
                        self.game
                            .set_sprite_x_low(j, self.game.sprite(j).x_low().wrapping_add(4));
                        self.game.set_sprite_stunned(j, 255);
                        self.game.set_sprite_velocity_z(j, 48);
                        self.game.set_sprite_aux3_delay(j, 48);
                        self.apply_speed_towards_link(j, 16);
                    }
                    self.game.set_sprite_state(k, 0);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, G2[usize::from(s >> 2)]);
            }
            4 => {
                if self.game.sprite(k).z() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                }
                self.move_xy(k);
                self.thrown_sprite_tile_and_sprite_interaction(k);
            }
            _ => {}
        }
    }

    /// Falls and splashes.
    pub fn water_drop(&mut self, k: usize) {
        if self.return_if_inactive(k) || self.return_if_recoiling(k) {
            return;
        }
        self.game.set_sprite_ignore_projectile(k, 1);
        let state = self.game.sprite(k).ai_state();
        let delay = self.game.sprite(k).main_delay();
        match state {
            0 => {
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let delay = (self.random() & 63) + 96;
                    self.game.set_sprite_main_delay(k, delay);
                    self.game
                        .set_sprite_x_low(k, self.game.sprite(k).scratch_a());
                    self.game
                        .set_sprite_x_high(k, self.game.sprite(k).scratch_b());
                    self.game
                        .set_sprite_y_low(k, self.game.sprite(k).scratch_c());
                    self.game
                        .set_sprite_y_high(k, self.game.sprite(k).head_direction());
                    self.game.set_sprite_subtype2(k, 5);
                    self.game.set_sprite_graphics(k, 8)
                }
            }
            1 => {
                if delay == 0 {
                    self.game.set_sprite_main_delay(k, 31);
                    self.game.set_sprite_ai_state(k, 2)
                }
                let s = self.game.sprite(k).subtype2().wrapping_sub(1);
                self.game.set_sprite_subtype2(k, s);
                if (s as i8) < 0 {
                    self.game.set_sprite_subtype2(k, 5);
                    self.game.set_sprite_graphics(
                        k,
                        self.game.sprite(k).graphics().wrapping_add(1) & 3 | 8,
                    )
                }
            }
            2 => {
                const G: [i8; 8] = [4, 7, 14, 13, 12, 6, 6, 5];
                const X: [i8; 4] = [32, -32, 32, -32];
                const Y: [i8; 4] = [32, 32, -32, -32];
                if delay == 0 {
                    self.game.set_sprite_ai_state(k, 3);
                    let j = (self.is_below_link(k) * 2 + self.is_right_of_link(k)) as usize;
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityX, X[j]);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::VelocityY, Y[j])
                } else {
                    if delay == 7 {
                        self.set_sprite_y(k, self.sprite_y(k).wrapping_sub(29))
                    }
                    self.game.set_sprite_signed_field(
                        k,
                        SpriteField::Graphics,
                        G[(delay >> 2) as usize],
                    )
                }
            }
            3 => {
                const G: [u8; 4] = [3, 2, 1, 0];
                self.game.set_sprite_ignore_projectile(k, 0);
                let mut disperse = self.check_damage_to_and_from_link(k);
                if !disperse {
                    self.move_xy(k);
                    let c = self.check_tile_collision(k);
                    if c & 3 != 0 {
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
                    if c & 12 != 0 {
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
                    disperse = self.game.sprite(k).animation_clock() >= 3
                }
                if disperse {
                    self.game.set_sprite_ai_state(k, 4);
                    self.game.set_sprite_main_delay(k, 15);
                    self.sfx2(k, 0x28)
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, G[(s >> 3 & 3) as usize]);
                if (k ^ self.game.get_u8(at::FRAME_COUNTER) as usize) & 7 == 0 {
                    let x = (self.random() & 15).wrapping_sub(4) as i8;
                    let y = (self.random() & 15).wrapping_sub(4) as i8;
                    self.spawn_sparkle(k, x, y)
                }
            }
            4 => {
                if delay == 0 {
                    self.game.set_sprite_animation_clock(k, 0);
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_z(k, 0);
                    self.game.set_sprite_main_delay(k, 64)
                } else {
                    self.game.set_sprite_graphics(k, (delay >> 2) + 15)
                }
            }
            _ => {}
        }
    }

    /// Hops about, and snatches something from the hero with its long tongue.
    pub fn snatcher(&mut self, k: usize) {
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
            0 => {
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_ai_state(k, 1);
                    let c = self.game.sprite(k).scratch_c().wrapping_add(1);
                    self.game.set_sprite_scratch_c(k, c);
                    let j = if c == 4 {
                        self.game.set_sprite_scratch_c(k, 0);
                        self.direction_to_face_link(k)
                    } else {
                        self.random() & 3
                    };
                    self.game
                        .set_sprite_velocity_x(k, [16u8, 240, 0, 0][j as usize]);
                    self.game
                        .set_sprite_velocity_y(k, [0u8, 0, 16, 240][j as usize]);
                    let r = self.random();
                    self.game.set_sprite_velocity_z(k, (r & 7) + 19);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s >> 3 & 1);
            }
            1 => {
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
                    let sprite_x = u16::from(self.game.sprite(k).x_low())
                        | (u16::from(self.game.sprite(k).x_high()) << 8);
                    let dx = self.game.get_u16(at::LINK_X_COORD).wrapping_sub(sprite_x) as u8;
                    let dy = self
                        .game
                        .get_u8(at::LINK_Y_COORD)
                        .wrapping_add(8)
                        .wrapping_add(self.game.sprite(k).z())
                        .wrapping_sub(self.game.sprite(k).y_low());
                    if dx.wrapping_add(48) < 96 && dy.wrapping_add(48) < 96 {
                        self.game.set_sprite_ai_state(k, 2);
                        let (xv, yv) = self.aim(k, 31);
                        self.game
                            .set_sprite_scratch_d(k, Self::convert_velocity_to_angle(xv, yv) >> 1);
                        self.game.set_sprite_main_delay(k, 95);
                        return;
                    }
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 16);
                }
                let s = self.game.sprite(k).subtype2().wrapping_add(1);
                self.game.set_sprite_subtype2(k, s);
                self.game.set_sprite_graphics(k, s >> 3 & 1);
            }
            2 => {
                let mut j = self.game.sprite(k).main_delay();
                if j == 0 {
                    self.game.set_sprite_ai_state(k, 0);
                    self.game.set_sprite_main_delay(k, 16);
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
                        .get_u16(at::CUR_SPRITE_X)
                        .wrapping_add_signed(xo as i16)
                        .wrapping_sub(self.game.get_u16(at::LINK_X_COORD))
                        .wrapping_add(12)
                        < 24
                    && self
                        .game
                        .get_u16(at::CUR_SPRITE_Y)
                        .wrapping_add_signed(yo as i16)
                        .wrapping_sub(self.game.get_u16(at::LINK_Y_COORD))
                        .wrapping_add(12)
                        < 32
                    && self.game.sprite(k).main_delay() < 46
                {
                    let p = self.sound_pan(k);
                    self.game.set_u8(at::SOUND_EFFECT_1, p | 0x26);
                    let item = (self.random() & 3) + 1;
                    self.game.set_sprite_scratch_e(k, item);
                    self.game.set_sprite_scratch_g(k, item);
                    let addr = match item {
                        1 => at::LINK_ITEM_BOMBS,
                        2 => at::LINK_NUM_ARROWS,
                        3 => at::LINK_RUPEES_GOAL,
                        _ => at::LINK_SHIELD_TYPE,
                    };
                    if item == 4 {
                        // The shield is remembered on the Pikit so its stolen-item
                        // draw uses the right palette, then removed wholesale from
                        // Link.  Level 3 is intentionally immune to theft.
                        let shield = self.game.get_u8(addr);
                        self.game.set_sprite_subtype(k, shield);
                        if shield != 0 && shield != 3 {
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
        if self.return_if_inactive(k) {
            return;
        }
        says(self, k);
        self.game.set_sprite_cel_flags(
            k,
            self.game.sprite(k).cel_flags() & !0x80 | self.game.sprite(k).head_direction(),
        );
        self.move_xyz(k);
        let t = self.check_tile_collision(k);
        if t != 0 {
            let mut sound = false;
            if t & 3 == 0 {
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
            if z & 0xfc != 0 {
                self.ball_sounds(k);
            }
            self.ball_slows(k);
        }
        let f = (k as u8) ^ self.game.get_u8(at::FRAME_COUNTER);
        if self.game.sprite(k).scratch_e() == 0 {
            if self.game.sprite(k).head_direction() == 0 {
                fears(self, k);
                self.game.set_sprite_graphics(k, f >> 3 & 1);
                if f & 0x3f == 0 {
                    let x = (self.game.get_u16(at::LINK_X_COORD) & 0xff00) | self.random() as u16;
                    let y = (self.game.get_u16(at::LINK_Y_COORD) & 0xff00) | self.random() as u16;
                    let (xv, yv) = self.aim_at_signed(k, x, y, 8);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::ScratchB, xv);
                    self.game
                        .set_sprite_signed_field(k, SpriteField::ScratchA, yv);
                    if yv != 0 {
                        let q = (self.game.sprite(k).cel_flags() | 64)
                            ^ (self.game.sprite(k).velocity_x() >> 1 & 64);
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
            self.game.set_sprite_head_direction(k, f << 2 & 128);
        }
    }

    /// What the ball sounds like on the ground.
    pub fn ball_sounds(&mut self, k: usize) {
        self.sfx3(k, 0x32);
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
