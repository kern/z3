//! Blocks made by the cane.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn somarian_blast_draw(&mut self, k: usize) {
        self.somaria_blast_draw(k);
    }

    /// Exact port of `SomariaBlock_CheckForTransitTile`. The reverse scan is
    /// observable when more than one probe touches a transit line.
    pub fn somaria_block_check_for_transit_tile(&mut self, k: usize) {
        const X: [i8; 12] = [-8, 0, 8, -8, 0, 8, -16, -16, -16, 16, 16, 16];
        const Y: [i8; 12] = [-16, -16, -16, 16, 16, 16, -8, 0, 8, -8, 0, 8];
        if self.game.room().has_rails == 0 {
            return;
        }
        for j in (0..12).rev() {
            let x = self.get_x(k).wrapping_add(i16::from(X[j]) as u16);
            let y = self.get_y(k).wrapping_add(i16::from(Y[j]) as u16);
            let priority = self.object_priority(k);
            self.check_tile_collision_targeted(k, x, y);
            self.set_object_priority(k, priority);
            if matches!(self.tile_attribute(k), 0xb6 | 0xbc) {
                self.set_xy(k, x, y);
                self.add_somaria_platform_poof(k);
                return;
            }
        }
    }

    #[must_use]
    pub fn somarian_block_check_empty(&self, first: usize) -> bool {
        somarian_block_check_empty(self, first)
    }

    /// Exact port of `AncillaAdd_ExplodingSomariaBlock`.
    pub fn add_exploding_somaria_block(&mut self, k: usize) {
        self.set_kind(k, 0x2e);
        self.set_sprite_count(k, PFLAGS[0x2e]);
        self.set_aux_timer(k, 3);
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 0);
        self.set_arr1(k, 0);
        self.set_state_r(k, 0);
        self.set_object_priority(k, 0);
        self.game.room_mut().block_on_switch = 0;
        self.game.sounds_mut().effect_b =
            frame_support::calculate_sfx_pan(self.game, self.get_x(k)) | 1;
    }

    /// Exact port of `AncillaAdd_SomariaBlock`. This constructor was hidden by
    /// the old suffix-based audit because the exploding-block constructor had
    /// a similar name.
    pub fn ancilla_add_somaria_block(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const X: [i8; 4] = [8, 8, -8, 23];
        const Y: [i8; 4] = [-8, 31, 17, 17];
        let k = self.add_ancilla(kind, limit)?;
        for j in (0..=4).rev() {
            if j == k || self.kind(j) != 0x2c {
                continue;
            }
            if usize::from(self.game.hero().near_effect) == j + 1 {
                self.game.hero_mut().near_effect = 0;
            }
            self.add_exploding_somaria_block(j);
            self.clear(k);
            self.game.room_mut().block_on_switch = 0;
            if self.game.hero().gait == 0x12 {
                self.game.hero_mut().pushes = 0;
                self.game.hero_mut().gait = 0;
            }
            return Some(k);
        }

        frame_support::ancilla_sfx3_near(self.game, 0x2a);
        self.set_step(k, 0);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 0);
        self.set_arr3(k, 0);
        self.set_arr1(k, 0);
        self.set_state_h(k, 0);
        self.set_state_g(k, 12);
        self.set_timer(k, 18);
        self.set_state_l(k, 0);
        self.set_height(k, 0);
        self.set_state_k(k, 0);
        self.set_state_r(k, 0);
        self.set_arr4(k, 0);
        self.set_state_s(k, 9);
        self.set_state_t(k, 0);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        let link_x = self.game.hero().x;
        let link_y = self.game.hero().y;
        if self.check_initial_tile_collision_class2(k) {
            self.set_xy(k, link_x.wrapping_add(8), link_y.wrapping_add(16));
        } else {
            self.set_xy(
                k,
                link_x.wrapping_add(i16::from(X[direction]) as u16),
                link_y.wrapping_add(i16::from(Y[direction]) as u16),
            );
            self.somaria_block_check_for_transit_tile(k);
        }
        Some(k)
    }

    pub fn somaria_block_spawn_bullets(&mut self, k: usize) {
        const X: [i8; 4] = [-8, -8, -9, -4];
        const Y: [i8; 4] = [-15, -4, -8, -8];
        const X_VEL: [i8; 4] = [0, 0, -40, 40];
        const Y_VEL: [i8; 4] = [-40, 40, 0, 0];
        let z = match self.height(k) {
            0xff => 0,
            z => z,
        };
        let x = self.get_x(k);
        let y = self.get_y(k).wrapping_sub(u16::from(z));
        for direction in (0..4).rev() {
            if let Some(j) = self.alloc_init(1, 4) {
                self.set_kind(j, 1);
                self.set_sprite_count(j, PFLAGS[1]);
                self.set_step(j, 4);
                self.set_item_to_link(j, 0);
                self.set_object_priority(j, 0);
                self.set_direction(j, direction as u8);
                self.set_xy(
                    j,
                    x.wrapping_add(i16::from(X[direction]) as u16),
                    y.wrapping_add(i16::from(Y[direction]) as u16),
                );
                self.terminate_if_offscreen(j);
                self.set_x_velocity(j, X_VEL[direction] as u8);
                self.set_y_velocity(j, Y_VEL[direction] as u8);
                self.set_floor(j, self.floor(k));
                self.set_floor2(j, self.game.hero().collision_layer);
            }
        }
        self.game.cast_mut().counter = 0xff;
    }

    pub fn somaria_block_fizz(&mut self, k: usize) {
        const X: [i8; 6] = [-4, -1, -8, 0, -6, -2];
        const Y: [i8; 6] = [-4, -1, -4, -4, -4, -4];
        const CHAR: [u8; 6] = [0x92, 0xff, 0xf9, 0xf9, 0xf9, 0xf9];
        const FLAGS: [u8; 6] = [6, 0xff, 0x86, 0xc6, 0x86, 0xc6];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 3);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 3 {
                self.clear(k);
                return;
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let mut z = self.height(k);
        if z == 0xff {
            z = 0;
        }
        let y = y.wrapping_sub(i16::from(z as i8) as u16);
        let mut j = usize::from(self.item_to_link(k)) * 2;
        let mut index = self.current_cel_index();
        for _ in 0..2 {
            if CHAR[j] != 0xff {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[j]) as u16),
                    y.wrapping_add(i16::from(Y[j]) as u16),
                    CHAR[j],
                    FLAGS[j] & !0x30 | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
            }
            index += 1;
            j += 1;
        }
    }

    pub fn somaria_block_fission(&mut self, k: usize) {
        const X: [i8; 16] = [-8, 0, -8, 0, -10, -10, 2, 2, -8, 0, -8, 0, -12, -12, 4, 4];
        const Y: [i8; 16] = [-10, -10, 2, 2, -8, 0, -8, 0, -12, -12, 4, 4, -8, 0, -8, 0];
        const CHAR: [u8; 16] = [
            0xc6, 0xc6, 0xc6, 0xc6, 0xc4, 0xc4, 0xc4, 0xc4, 0xd2, 0xd2, 0xd2, 0xd2, 0xc5, 0xc5,
            0xc5, 0xc5,
        ];
        const FLAGS: [u8; 16] = [
            0xc6, 0x86, 0x46, 6, 0x46, 0xc6, 6, 0x86, 0xc6, 0x86, 0x46, 6, 0x46, 0xc6, 6, 0x86,
        ];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 3);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 2 {
                self.clear(k);
                self.somaria_block_spawn_bullets(k);
                return;
            }
        }
        let (x, y) = self.prep_adjusted_cel_coord(k);
        let mut z = self.height(k);
        if self.state_k(k) == 3 && self.game.hero().z_low() != 0xff {
            z = z.wrapping_add(self.game.hero().z_low());
        }
        let mut j = usize::from(self.item_to_link(k)) * 8;
        let mut index = self.current_cel_index();
        for _ in 0..8 {
            self.set_cel(
                index,
                x.wrapping_add(i16::from(X[j]) as u16),
                y.wrapping_add(i16::from(Y[j]) as u16)
                    .wrapping_sub(i16::from(z as i8) as u16),
                CHAR[j],
                FLAGS[j] & !0x30 | (self.game.drawing().priority >> 8) as u8,
                0,
            );
            index += 1;
            j += 1;
        }
    }

    pub fn add_somaria_platform_poof(&mut self, k: usize) {
        self.set_kind(k, 0x39);
        self.set_aux_timer(k, 7);
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..16).rev() {
                if self.game.sprite(sprite).kind() == props::PLATFORM {
                    self.game.set_sprite_state(sprite, 0);
                    self.game.hero_mut().on_platform = 0;
                }
            }
            self.game.leave_group(group);
        }
        self.runtime.player_tile_detect_nearby(self.game);
    }

    pub(super) fn somaria_block_check_for_switch(&mut self, k: usize) -> bool {
        const X: [i8; 4] = [0, 0, -4, 4];
        const Y: [i8; 4] = [-4, 4, 0, 0];
        self.game.room_mut().block_on_switch = 0;
        self.set_arr24(k, 0);
        for j in (0..4).rev() {
            let x = self.get_x(k).wrapping_add(i16::from(X[j]) as u16);
            let y = self.get_y(k).wrapping_add(i16::from(Y[j]) as u16);
            let priority = self.object_priority(k);
            self.check_tile_collision_targeted(k, x, y);
            self.set_object_priority(k, priority);
            if matches!(self.tile_attribute(k), 0x23 | 0x24 | 0x25 | 0x3b) {
                self.set_arr24(k, self.arr24(k).wrapping_add(1));
            }
        }
        self.arr24(k) != 4
    }

    pub(super) fn somaria_block_fizzle_away(&mut self, k: usize) {
        if self.game.hero().gait == 18 {
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
        }
        self.game.room_mut().block_on_switch = 0;
        self.set_kind(k, 0x2d);
        self.set_aux_timer(k, 0);
        self.set_step(k, 0);
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 0);
        self.set_arr1(k, 0);
        self.set_state_r(k, 0);
        if usize::from(self.game.hero().near_effect) == k + 1 {
            self.game.hero_mut().near_effect = 0;
            self.game.hero_mut().carries &= 0x80;
        }
        self.somaria_block_fizz(k);
    }

    pub(super) fn somaria_block_draw(&mut self, k: usize) {
        const X: [i8; 12] = [-8, 0, -8, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        const Y: [i8; 12] = [-8, -8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        const FLAGS: [u8; 12] = [
            0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0x80, 0xc0,
        ];
        let picked = usize::from(self.game.hero().near_effect) == k + 1;
        if picked
            && self.game.hero().carries & 0x80 != 0
            && self.state_k(k) != 3
            && self.game.hero().facing == 0
        {
            self.runtime.allocate_cel_region(
                self.game,
                if self.game.drawing().sorts == 0 {
                    b'B'
                } else {
                    b'E'
                },
                self.sprite_count(k),
            );
        } else if self.game.drawing().sorts != 0
            && self.floor(k) != 0
            && (self.state_l(k) != 0 || picked && self.game.hero().carries & 0x80 != 0)
        {
            cel::CelPointers::for_cursor(cel::CelCursor::from_byte_offset(0xd0))
                .publish_entry_first(self.game);
        }
        let (x, mut y) = self.prep_adjusted_cel_coord(k);
        let z = self.height(k) as i8;
        if z != 0 && z != -1 && self.state_k(k) != 3 && self.object_priority(k) != 0 {
            self.game.drawing_mut().priority = 0x3000;
        }
        y = y.wrapping_sub(i16::from(z) as u16);
        let original = self.current_cel_index();
        let mut table = usize::from(self.arr1(k)) * 4;
        let priority = (self.game.drawing().priority >> 8) as u8;
        for i in 0..4 {
            self.set_cel_safe(
                original + i,
                x.wrapping_add(i16::from(X[table]) as u16),
                y.wrapping_add(i16::from(Y[table]) as u16),
                0xe9,
                FLAGS[table] & !0x30 | 2 | priority,
                0,
            );
            table += 1;
        }
        if self.somarian_block_check_empty(original) {
            self.game.room_mut().block_on_switch = 0;
            self.clear(k);
            if picked {
                self.game.hero_mut().near_effect = 0;
                if self.game.hero().carries & 0x80 != 0 {
                    self.game.hero_mut().carries = 0;
                }
            }
        }
    }

    pub fn somaria_block(&mut self, k: usize) {
        const COLLISION_X: [i8; 12] = [0, 0, -8, 8, 0, 0, 0, 0, 8, -8, -8, 8];
        const COLLISION_Y: [i8; 12] = [-8, 8, 0, 0, 0, 0, 0, 0, -8, 8, -8, 8];
        let cycle = self.state_g(k).wrapping_sub(1);
        self.set_state_g(k, cycle);
        if (cycle as i8) >= 0 {
            return;
        }
        self.set_state_g(k, 0);
        let mut picked = usize::from(self.game.hero().near_effect) == k + 1;
        if self.state_h(k) == 0 {
            if matches!(self.game.scene().step, 0 | 8 | 16) {
                self.handle_lift_logic(k);
                picked = usize::from(self.game.hero().near_effect) == k + 1;
            } else if picked && self.state_k(k) != 0 {
                if self.state_k(k) != 3 {
                    self.latch_link_coordinates(k, 3);
                    self.latch_altitude_above_link(k);
                    self.set_state_k(k, 3);
                }
                self.latch_carried_position(k);
            }
            if self.game.scene().indoors != 0 {
                if self.state_k(k) == 0
                    && self.game.hero().carries & 0x80 == 0
                    && matches!(self.height(k), 0 | 0xff)
                {
                    if self.game.room().has_rails != 0 {
                        let mut j = usize::from(self.game.scene().frame & 3);
                        while j < 12 {
                            let priority = self.object_priority(k);
                            let x = self.get_x(k).wrapping_add(i16::from(COLLISION_X[j]) as u16);
                            let y = self.get_y(k).wrapping_add(i16::from(COLLISION_Y[j]) as u16);
                            self.check_tile_collision_targeted(k, x, y);
                            self.set_object_priority(k, priority);
                            if matches!(self.tile_attribute(k), 0xb6 | 0xbc) {
                                self.set_xy(k, x, y);
                                self.add_somaria_platform_poof(k);
                                if picked {
                                    self.game.hero_mut().near_effect = 0;
                                }
                                return;
                            }
                            j += 4;
                        }
                    } else if !self.somaria_block_check_for_switch(k)
                        && matches!(self.height(k), 0 | 0xff)
                    {
                        self.game.room_mut().block_on_switch =
                            self.game.room().block_on_switch.wrapping_add(1);
                    }
                } else if picked {
                    self.game.room_mut().block_on_switch = 0;
                }
            }
        } else if picked {
            self.game.room_mut().block_on_switch = 0;
        }
        let mut old_y = self.latch_y_coord_to_z(k);
        let old_direction = self.direction(k);
        let mut old_priority = self.object_priority(k);
        self.set_object_priority(k, 0);
        let collision = self.check_tile_collision_class2(k);
        if self.game.scene().indoors != 0 && self.state_l(k) != 0 && self.tile_attribute(k) == 0x1c
        {
            self.set_state_t(k, 1);
        }
        if collision && (self.game.hero().carries & 0x80 == 0 || self.game.hero().lift_state != 0) {
            if old_priority == 0 && self.arr4(k) == 0 && self.height(k) != 0 {
                self.set_arr4(k, 1);
                let y_speed = if self.direction(k) == 1 { 16 } else { 4 };
                if self.y_velocity(k) != 0 {
                    self.set_y_velocity(
                        k,
                        if (self.y_velocity(k) as i8) < 0 {
                            y_speed
                        } else {
                            (-(y_speed as i8)) as u8
                        },
                    );
                }
                if self.x_velocity(k) != 0 {
                    self.set_x_velocity(
                        k,
                        if (self.x_velocity(k) as i8) < 0 {
                            4
                        } else {
                            (-4_i8) as u8
                        },
                    );
                }
                if self.direction(k) == 1 {
                    self.set_y_velocity(k, (-4_i8) as u8);
                    self.set_state_l(k, 2);
                }
            }
        } else if self.game.hero().carries & 0x80 == 0 && matches!(self.height(k), 0 | 0xff) {
            self.set_direction(k, 16);
            let priority = self.object_priority(k);
            self.check_tile_collision(k);
            self.set_object_priority(k, priority);
            let attribute = self.tile_attribute(k);
            if attribute == 0x26 {
                if old_priority == 0 && self.arr4(k) == 0 && self.height(k) != 0 {
                    self.set_arr4(k, 1);
                    let y_speed = if self.direction(k) == 1 { 16 } else { 4 };
                    if self.y_velocity(k) != 0 {
                        self.set_y_velocity(
                            k,
                            if (self.y_velocity(k) as i8) < 0 {
                                y_speed
                            } else {
                                (-(y_speed as i8)) as u8
                            },
                        );
                    }
                    if self.x_velocity(k) != 0 {
                        self.set_x_velocity(
                            k,
                            if (self.x_velocity(k) as i8) < 0 {
                                4
                            } else {
                                (-4_i8) as u8
                            },
                        );
                    }
                    if self.direction(k) == 1 {
                        self.set_y_velocity(k, (-4_i8) as u8);
                        self.set_state_l(k, 2);
                    }
                }
            } else if matches!(attribute, 0x0c | 0x1c) {
                if self.game.room().collision != 3 {
                    if self.floor(k) == 0 && !matches!(self.height(k), 0 | 0xff) {
                        self.set_floor(k, 1);
                    }
                } else {
                    old_y = self.get_y(k).wrapping_add(self.game.room().floor_speed_y);
                    self.set_x(
                        k,
                        self.get_x(k).wrapping_add(self.game.room().floor_speed_x),
                    );
                }
            } else if attribute == 0x20
                || attribute & 0xf0 == 0xb0 && !matches!(attribute, 0xb6 | 0xbc)
            {
                if self.game.hero().carries & 0x80 == 0 {
                    if picked {
                        self.game.hero_mut().near_effect = 0;
                    }
                    if self.timer(k) == 0 {
                        if self.game.hero().gait == 18 {
                            self.game.hero_mut().gait = 0;
                            self.game.hero_mut().pushes = 0;
                        }
                        self.clear(k);
                        return;
                    }
                }
            } else if attribute == 8 {
                if picked {
                    self.game.hero_mut().near_effect = 0;
                }
                if self.timer(k) == 0 {
                    self.set_y(k, self.get_y(k).wrapping_sub(24));
                    self.transmute_to_splash(k);
                    return;
                }
            } else if matches!(attribute, 0x68..=0x6b) {
                self.apply_conveyor(k);
                old_y = self.get_y(k);
            } else {
                self.set_timer(
                    k,
                    if self.state_l(k) | self.state_h(k) != 0 {
                        0
                    } else {
                        2
                    },
                );
            }
        }
        old_priority |= self.object_priority(k);
        if self.game.hero().carries & 0x80 == 0 {
            let timer = self.state_s(k).wrapping_sub(1);
            self.set_state_s(k, timer);
            if timer == 0 {
                self.set_state_s(k, 1);
                self.set_object_priority(k, 0);
                if self.check_basic_sprite_collision(k).is_some() {
                    self.set_state_s(k, 7);
                    let step = self.step(k).wrapping_add(1);
                    self.set_step(k, step);
                    if step == 5 {
                        self.somaria_block_fizzle_away(k);
                        return;
                    }
                }
            }
        }
        self.set_y(k, old_y);
        self.set_direction(k, old_direction);
        self.set_object_priority(k, old_priority);
        self.somaria_block_draw(k);
    }

    pub fn somaria_platform_poof(&mut self, k: usize) {
        const DIRECTION: [u8; 4] = [1, 0, 3, 2];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) >= 0 {
            return;
        }
        self.clear(k);
        let x = self.get_x(k) & !7 | 4;
        let y = self.get_y(k) & !7 | 4;
        let floor = self.floor(k);
        if let Some(sprite) = self.runtime.spawn_sprite_dynamically(self.game, k, 0xed) {
            self.game.hero_mut().on_platform = 0;
            let [x_lo, x_hi] = x.to_le_bytes();
            let [y_lo, y_hi] = y.to_le_bytes();
            self.game.set_sprite_x_low(sprite, x_lo);
            self.game.set_sprite_x_high(sprite, x_hi);
            self.game.set_sprite_y_low(sprite, y_lo);
            self.game.set_sprite_y_high(sprite, y_hi);
            let position = usize::from((x & 0x1f8) >> 3)
                + usize::from((y & 0x1f8) << 3)
                + if floor >= 1 { 0x1000 } else { 0 };
            let mut direction = 0;
            if self.game.tiles().kinds[position - 64] & 0xf0 != 0xb0 {
                direction += 1;
                if self.game.tiles().kinds[position + 64] & 0xf0 != 0xb0 {
                    direction += 1;
                    if self.game.tiles().kinds[position - 1] & 0xf0 != 0xb0 {
                        direction += 1;
                    }
                }
            }
            self.game.set_sprite_scratch_d(sprite, DIRECTION[direction]);
            self.game.set_sprite_floor(sprite, 0);
        } else {
            self.somaria_block_draw(k);
        }
    }

    pub fn somaria_bullet(&mut self, k: usize) {
        const MASK: [u8; 6] = [7, 3, 1, 0, 0, 0];
        if self.game.scene().step == 0 {
            if self.game.scene().frame & MASK[usize::from(self.step(k))] == 0 {
                self.move_x(k);
                self.move_y(k);
            }
            if self.timer(k) == 0 {
                self.set_timer(k, 3);
                let mut step = self.step(k).wrapping_add(1);
                if step >= 6 {
                    step = 4;
                }
                self.set_step(k, step);
            }
            let sprite_hit = self.check_sprite_collision(k).is_some();
            let tile_hit =
                ((self.game.scene().frame ^ k as u8) & 1) != 0 && self.check_tile_collision(k) != 0;
            if sprite_hit || tile_hit {
                self.set_kind(k, 4);
                self.set_timer(k, 7);
                self.set_sprite_count(k, 16);
            }
        }
        self.somaria_blast_draw(k);
    }

    pub(super) fn somaria_blast_draw(&mut self, k: usize) {
        const X0: [i8; 24] = [
            0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const X1: [i8; 24] = [
            8, 8, 8, 8, 4, 4, 8, 8, 8, 8, 4, 4, 0, 0, 0, 0, 8, 8, 0, 0, 0, 0, 8, 8,
        ];
        const Y0: [u8; 24] = [
            0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 0, 0, 0, 0, 4, 4,
        ];
        const Y1: [u8; 24] = [
            0, 0, 0, 0, 8, 8, 0x80, 0, 0, 0, 8, 8, 0x80, 8, 8, 8, 4, 4, 0x80, 8, 8, 8, 4, 4,
        ];
        const FLAGS0: [u8; 24] = [
            0xc0, 0xc0, 0xc0, 0xc0, 0x80, 0xc0, 0x40, 0x40, 0x40, 0x40, 0, 0x40, 0x40, 0x40, 0x40,
            0x40, 0x40, 0xc0, 0, 0, 0, 0, 0, 0x80,
        ];
        const FLAGS1: [u8; 24] = [
            0x80, 0x80, 0x80, 0x80, 0x80, 0xc0, 0, 0, 0, 0, 0, 0x40, 0xc0, 0xc0, 0xc0, 0xc0, 0x40,
            0xc0, 0x80, 0x80, 0x80, 0x80, 0, 0x80,
        ];
        const CHAR0: [u8; 24] = [
            0x50, 0x50, 0x44, 0x44, 0x52, 0x52, 0x50, 0x50, 0x44, 0x44, 0x51, 0x51, 0x43, 0x43,
            0x42, 0x42, 0x41, 0x41, 0x43, 0x43, 0x42, 0x42, 0x40, 0x40,
        ];
        const CHAR1: [u8; 24] = [
            0x50, 0x50, 0x44, 0x44, 0x51, 0x51, 0x50, 0x50, 0x44, 0x44, 0x52, 0x52, 0x43, 0x43,
            0x42, 0x42, 0x40, 0x40, 0x43, 0x43, 0x42, 0x42, 0x41, 0x41,
        ];
        let Some(mut info) = self.return_if_outside_bounds(k) else {
            return;
        };
        info.flags |= [2, 6][usize::from(self.item_to_link(k))];
        if self.object_priority(k) != 0 {
            info.flags |= 0x30;
        }
        let frame = usize::from(self.direction(k)) * 6 + usize::from(self.step(k));
        let index = self.current_cel_index();
        cel::set_plain(
            self.game,
            index,
            info.x.wrapping_add(X0[frame] as u8),
            if (Y0[frame] as i8) < 0 {
                0xf0
            } else {
                info.y.wrapping_add(Y0[frame])
            },
            0x82_u8.wrapping_add(CHAR0[frame]),
            info.flags | FLAGS0[frame],
            0,
        );
        cel::set_plain(
            self.game,
            index + 1,
            info.x.wrapping_add(X1[frame] as u8),
            if (Y1[frame] as i8) < 0 {
                0xf0
            } else {
                info.y.wrapping_add(Y1[frame])
            },
            0x82_u8.wrapping_add(CHAR1[frame]),
            info.flags | FLAGS1[frame],
            0,
        );
    }
}
