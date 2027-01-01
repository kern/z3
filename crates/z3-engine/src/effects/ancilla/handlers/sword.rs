//! Sparks and beams of the sword, and the circling spark.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn byrna_windup_spark_transmute_to_normal(&mut self, k: usize) {
        self.byrna_windup_transmute(k);
    }

    pub fn spin_attack_sparkle_a_transmute_to_next_spark(&mut self, k: usize) {
        self.spin_attack_sparkle_a_transmute(k);
    }

    /// Exact port of `SpinSpark_Draw`, including its deliberately mismatched
    /// 32-entry character table and 29-entry companion tables. The `0xff`
    /// character sentinel prevents the three out-of-bounds companion reads.
    pub fn spin_spark_draw(&mut self, k: usize, offs: i32) {
        let (x, y) = self.prep_cel_coord(k);
        let mut cel_index = self.current_cel_index();
        let base = (i32::from(self.item_to_link(k)) + offs) * 4;
        assert!((0..32).contains(&base));
        for i in 0..4 {
            let t = (base + i) as usize;
            let charnum = SPIN_CHAR[t];
            if charnum != 0xff {
                let flags = (SPIN_FLAGS[t] & !0x30) | (self.game.drawing().priority >> 8) as u8;
                self.set_cel(
                    cel_index,
                    x.wrapping_add(SPIN_X[t] as u16),
                    y.wrapping_add(i16::from(SPIN_Y[t]) as u16),
                    charnum,
                    flags,
                    0,
                );
                cel_index += 1;
            }
        }
    }

    /// Exact port of `AncillaAdd_ChargedSpinAttackSparkle`.
    pub fn add_charged_spin_attack_sparkle(&mut self) -> Option<usize> {
        let k = (0..10)
            .rev()
            .find(|&slot| matches!(self.kind(slot), 0 | 0x3c))?;
        self.set_kind(k, 13);
        self.set_floor(k, self.game.hero().layer);
        self.set_timer(k, 6);
        Some(k)
    }

    pub fn add_sword_charge_sparkle_from(&mut self, source: usize) {
        self.add_sword_charge_sparkle(source);
    }

    /// Exact port of `AncillaSpawn_SwordChargeSparkle`.
    pub fn spawn_sword_charge_sparkle(&mut self) -> Option<usize> {
        const A: [u8; 4] = [0, 0, 7, 7];
        const B: [u8; 4] = [0x70, 0x70, 0, 0];
        const X: [u8; 4] = [0, 3, 4, 5];
        const Y: [u8; 4] = [5, 12, 8, 8];
        let k = self.alloc_high()?;
        self.set_kind(k, 0x3c);
        self.set_item_to_link(k, 0);
        self.set_timer(k, 4);
        self.set_floor(k, self.game.hero().layer);
        let direction = usize::from(self.game.hero().facing >> 1);
        let mut x = 0_i8;
        let mut y = 0_i8;
        let y_mask = A[direction];
        if y_mask == 0 {
            y = (self.game.hero().spin_step >> 2) as i8;
            if direction == 0 {
                y = y.wrapping_neg();
            }
        }
        let x_mask = B[direction];
        if x_mask == 0 {
            x = (self.game.hero().spin_step >> 2) as i8;
            if direction == 2 {
                x = x.wrapping_neg();
            }
        }
        let random = frame_support::get_random_number(self.game);
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(x) as u16)
                .wrapping_add(u16::from(X[direction]))
                .wrapping_add(u16::from((random & x_mask) >> 4)),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(y) as u16)
                .wrapping_add(u16::from(Y[direction]))
                .wrapping_add(u16::from(random & y_mask)),
        );
        Some(k)
    }

    pub fn add_victory_spin(&mut self) -> Option<usize> {
        if self.game.pack().sword.wrapping_add(1) & 0xfe == 0 {
            return None;
        }
        let k = self.add_ancilla(0x3b, 0)?;
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 1);
        self.set_aux_timer(k, 34);
        Some(k)
    }

    pub fn add_sword_swing_sparkle(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 1);
        self.set_direction(k, self.game.hero().facing >> 1);
        self.set_xy(k, self.game.hero().x, self.game.hero().y);
        Some(k)
    }

    pub fn add_spin_attack_init_spark(&mut self, kind: u8, step: u8, limit: u8) -> Option<usize> {
        const Y: [i8; 4] = [32, -8, 10, 20];
        const X: [i8; 4] = [10, 7, 28, -10];
        let k = self.add_ancilla(kind, limit)?;
        for slot in (0..=4).rev() {
            if self.kind(slot) == 0x31 {
                self.clear(slot);
            }
        }
        self.set_item_to_link(k, 0);
        self.set_step(k, step);
        self.set_timer(k, 4);
        self.set_aux_timer(k, 3);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(X[direction]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(Y[direction]) as u16),
        );
        Some(k)
    }

    pub fn beam_hit(&mut self, k: usize) {
        const X: [i8; 16] = [-12, 20, -12, 20, -8, 16, -8, 16, -4, 12, -4, 12, 0, 8, 0, 8];
        const Y: [i8; 16] = [-12, -12, 20, 20, -8, -8, 16, 16, -4, -4, 12, 12, 0, 0, 8, 8];
        const CHAR: [u8; 16] = [
            0x53, 0x53, 0x53, 0x53, 0x53, 0x53, 0x53, 0x53, 0x53, 0x53, 0x53, 0x53, 0x54, 0x54,
            0x54, 0x54,
        ];
        const FLAGS: [u8; 16] = [
            0x40, 0, 0xc0, 0x80, 0x40, 0, 0xc0, 0x80, 0x40, 0, 0xc0, 0x80, 0, 0x40, 0x80, 0xc0,
        ];
        let Some(info) = self.return_if_outside_bounds(k) else {
            return;
        };
        if self.timer(k) == 0 {
            self.clear(k);
            return;
        }
        let index = self.current_cel_index();
        let frame = usize::from(self.timer(k) >> 1) * 4;
        let ancilla_x = self.get_x(k);
        let ancilla_y = self.get_y(k);
        let r7 = ancilla_x.wrapping_sub(self.game.camera().back_x) as u8;
        let r6 = ancilla_y.wrapping_sub(self.game.camera().back_y) as u8;
        for (cel_offset, i) in (0..4).rev().enumerate() {
            let m = frame + i;
            let x = info.x.wrapping_add(X[m] as u8);
            let y = info.y.wrapping_add(Y[m] as u8);
            let x_adjusted = ancilla_x
                .wrapping_add(i16::from(x.wrapping_sub(r7) as i8) as u16)
                .wrapping_sub(self.game.camera().back_x);
            let y_adjusted = ancilla_y
                .wrapping_add(i16::from(y.wrapping_sub(r6) as i8) as u16)
                .wrapping_sub(self.game.camera().back_y)
                .wrapping_add(0x10);
            cel::set_plain(
                self.game,
                index + cel_offset,
                x,
                if y_adjusted >= 0x100 { 0xf0 } else { y },
                CHAR[m].wrapping_add(0x82),
                FLAGS[m] | 2 | info.flags,
                u8::from(x_adjusted >= 0x100),
            );
        }
    }

    pub(super) fn add_sword_charge_sparkle(&mut self, source: usize) {
        let Some(k) = (0..10).rev().find(|&slot| self.kind(slot) == 0) else {
            return;
        };
        self.set_kind(k, 60);
        self.set_floor(k, self.game.hero().layer);
        self.set_item_to_link(k, 0);
        self.set_timer(k, 4);
        let random = frame_support::get_random_number(self.game);
        let mut z = self.height(source);
        if z >= 0xf8 {
            z = 0;
        }
        self.set_xy(
            k,
            self.get_x(source).wrapping_add(2 + u16::from(random >> 5)),
            self.get_y(source)
                .wrapping_sub(2)
                .wrapping_sub(u16::from(z))
                .wrapping_add(u16::from(random & 0x0f)),
        );
    }

    pub fn sword_wall_hit(&mut self, k: usize) {
        self.game.cast_mut().are_alert = 3;
        let countdown = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, countdown);
        if (countdown as i8) < 0 {
            let frame = self.item_to_link(k).wrapping_add(1);
            if frame == 8 {
                self.clear(k);
                return;
            }
            self.set_item_to_link(k, frame);
            self.set_aux_timer(k, 1);
        }
        self.wall_hit_draw(k);
    }

    pub fn sword_swing_sparkle(&mut self, k: usize) {
        const X: [i8; 48] = [
            5, 10, -1, 5, 10, -4, 5, 10, -4, -4, -1, -1, 0, 5, -1, 0, 5, 14, 0, 5, 14, 14, -1, -1,
            -23, -27, -1, -23, -27, -22, -23, -27, -22, -22, -1, -1, 32, 35, -1, 32, 35, 30, 32,
            35, 30, 30, -1, -1,
        ];
        const Y: [i8; 48] = [
            -22, -18, -1, -22, -18, -17, -22, -18, -17, -17, -1, -1, 35, 40, -1, 35, 40, 37, 35,
            40, 37, 37, -1, -1, 2, 7, -1, 2, 7, 19, 2, 7, 19, 19, -1, -1, 2, 7, -1, 2, 7, 19, 2, 7,
            19, 19, -1, -1,
        ];
        const CHAR: [u8; 48] = [
            0xb7, 0xb7, 0xff, 0x80, 0x80, 0xb7, 0x83, 0x83, 0x80, 0x83, 0xff, 0xff, 0xb7, 0xb7,
            0xff, 0x80, 0x80, 0xb7, 0x83, 0x83, 0x80, 0x83, 0xff, 0xff, 0xb7, 0xb7, 0xff, 0x80,
            0x80, 0xb7, 0x83, 0x83, 0x80, 0x83, 0xff, 0xff, 0xb7, 0xb7, 0xff, 0x80, 0x80, 0xb7,
            0x83, 0x83, 0x80, 0x83, 0xff, 0xff,
        ];
        const FLAGS: [u8; 48] = [
            0, 0, 0xff, 0, 0, 0, 0x80, 0x80, 0, 0x80, 0xff, 0xff, 0, 0, 0xff, 0, 0, 0, 0x80, 0x80,
            0, 0x80, 0xff, 0xff, 0, 0, 0xff, 0, 0, 0, 0x80, 0x80, 0, 0x80, 0xff, 0xff, 0, 0, 0xff,
            0, 0, 0, 0x80, 0x80, 0, 0x80, 0xff, 0xff,
        ];
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 0);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 4 {
                self.clear(k);
                return;
            }
        }
        self.set_xy(k, self.game.hero().x, self.game.hero().y);
        let (x, y) = self.prep_cel_coord(k);
        let mut table_index =
            usize::from(self.item_to_link(k)) * 3 + usize::from(self.direction(k)) * 12;
        let mut cel_index = self.current_cel_index();
        for _ in 0..3 {
            if CHAR[table_index] != 0xff {
                self.set_cel(
                    cel_index,
                    x.wrapping_add(i16::from(X[table_index]) as u16),
                    y.wrapping_add(i16::from(Y[table_index]) as u16),
                    CHAR[table_index],
                    FLAGS[table_index] | 4 | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
            }
            table_index += 1;
            cel_index += 1;
        }
    }

    pub fn spin_attack_full_charge_spark(&mut self, k: usize) {
        const Y: [i8; 4] = [-8, 27, 12, 12];
        const X: [i8; 4] = [4, 4, -13, 20];
        const PRIORITY: [u8; 4] = [0x20, 0x10, 0x30, 0x20];
        self.allocate_cel_from_region_a_d_f(k, 4);
        self.set_cel_index(k, cel::CelPointers::legacy_primary_low_byte(self.game));
        if self.timer(k) == 0 {
            self.clear(k);
            return;
        }
        let direction = usize::from(self.game.hero().facing >> 1);
        let x = self
            .game
            .hero()
            .x
            .wrapping_add(i16::from(X[direction]) as u16)
            .wrapping_sub(self.game.camera().back_x);
        let y = self
            .game
            .hero()
            .y
            .wrapping_add(i16::from(Y[direction]) as u16)
            .wrapping_sub(self.game.camera().back_y);
        let priority = PRIORITY[usize::from(self.floor(k))];
        self.game.drawing_mut().priority = u16::from(priority) << 8;
        self.set_cel(self.current_cel_index(), x, y, 0xd7, priority | 2, 0);
    }

    pub(super) fn sparkle_prep_cel_from_radial(
        &self,
        radial: super::super::AncillaRadialProjection,
    ) -> (u16, u16) {
        let y_offset = if radial.r2 != 0 {
            -i16::from(radial.r0)
        } else {
            i16::from(radial.r0)
        };
        let x_offset = if radial.r6 != 0 {
            -i16::from(radial.r4)
        } else {
            i16::from(radial.r4)
        };
        (
            self.game
                .shared::<Ring>()
                .center_x
                .wrapping_add(x_offset as u16)
                .wrapping_sub(4)
                .wrapping_sub(self.game.camera().back_x),
            self.game
                .shared::<Ring>()
                .center_y
                .wrapping_add(y_offset as u16)
                .wrapping_sub(4)
                .wrapping_sub(self.game.camera().back_y),
        )
    }

    pub fn sword_beam(&mut self, k: usize) {
        const CHAR: [u8; 4] = [0xd7, 0xb7, 0x80, 0x83];
        const TRAIL_CHAR: [u8; 3] = [0xb7, 0x80, 0x83];
        let mut flags = 2;
        if self.game.scene().step == 0 {
            self.set_xy(
                k,
                self.game.shared::<Ring>().center_x,
                self.game.shared::<Ring>().center_y,
            );
            self.move_x(k);
            self.move_y(k);
            self.game
                .put(|ring: &mut Ring| &mut ring.center_x, self.get_x(k));
            self.game
                .put(|ring: &mut Ring| &mut ring.center_y, self.get_y(k));
            let cycle = self.state_g(k);
            self.set_state_g(k, cycle.wrapping_add(1));
            if cycle & 0x0f == 0 {
                let sound = SoundRequest::at_world_x(self.game, 1, self.get_x(k));
                SoundPort::EffectsB.overwrite(self.game, sound);
            }
            if self.check_sprite_collision(k).is_some() || self.check_tile_collision(k) != 0 {
                const Y_OFFSET: [i8; 4] = [0, 0, -6, -6];
                const X_OFFSET: [i8; 4] = [-8, -10, 0, 0];
                let direction = usize::from(self.direction(k));
                self.set_xy(
                    k,
                    self.get_x(k)
                        .wrapping_add(i16::from(X_OFFSET[direction]) as u16),
                    self.get_y(k)
                        .wrapping_add(i16::from(Y_OFFSET[direction]) as u16),
                );
                self.set_kind(k, 4);
                self.set_timer(k, 7);
                self.set_sprite_count(k, 0x10);
                return;
            }
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                flags = 4;
                self.set_aux_timer(k, 2);
            }
        }
        let original = self.current_cel_index();
        let spin = self.state_s(k);
        let priority = (self.game.drawing().priority >> 8) as u8;
        for i in (0..4).rev() {
            if self.game.scene().step == 0 {
                self.game.put(
                    |ring: &mut Ring| &mut ring.angles[i],
                    self.game.shared::<Ring>().angles[i].wrapping_add(spin) & 0x3f,
                );
            }
            let radial = Self::radial_projection(
                self.game.shared::<Ring>().angles[i],
                self.game.shared::<Ring>().radius,
            );
            let (x, y) = self.sparkle_prep_cel_from_radial(radial);
            self.set_cel(original + (3 - i), x, y, CHAR[i], flags | priority, 0);
        }
        let mut draw_trail = true;
        if self.game.scene().step == 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if (timer as i8) < 0 {
                self.set_arr3(k, 0);
                let trail = self.arr1(k).wrapping_add(1) & 3;
                self.set_arr1(k, trail);
                if trail == 3 {
                    self.game.put(
                        |ring: &mut Ring| &mut ring.angles[4],
                        self.game.shared::<Ring>().angles[4].wrapping_add(spin) & 0x3f,
                    );
                }
            } else {
                draw_trail = false;
            }
        }
        let trail = self.arr1(k);
        if draw_trail && trail != 3 {
            let radial = Self::radial_projection(
                self.game.shared::<Ring>().angles[4],
                self.game.shared::<Ring>().radius,
            );
            let (x, y) = self.sparkle_prep_cel_from_radial(radial);
            self.set_cel(
                original + 4,
                x,
                y,
                TRAIL_CHAR[usize::from(trail)],
                4 | priority,
                0,
            );
        }
        if (0..4).all(|i| cel::read(self.game, original + i).y == 0xf0) {
            self.clear(k);
        }
    }

    pub(super) fn add_sword_beam(&mut self, limit: u8) {
        const X: [i8; 4] = [-8, -10, -22, 4];
        const Y: [i8; 4] = [-24, 8, -6, -6];
        const SPIN: [i8; 4] = [-8, -8, -8, 8];
        const ANGLES: [u8; 16] = [
            0x21, 0x1d, 0x19, 0x15, 3, 0x3e, 0x3a, 0x36, 0x12, 0x0e, 0x0a, 6, 0x31, 0x2d, 0x29,
            0x25,
        ];
        const Y_VELOCITY: [i8; 4] = [-64, 64, 0, 0];
        const X_VELOCITY: [i8; 4] = [0, 0, -64, 64];
        let Some(k) = self.add_ancilla(0x0c, limit) else {
            return;
        };
        let facing = usize::from(self.game.hero().facing);
        for i in 0..4 {
            self.game.put(
                |ring: &mut Ring| &mut ring.angles[i],
                ANGLES[facing * 2 + i],
            );
        }
        self.game.put(
            |ring: &mut Ring| &mut ring.angles[4],
            ANGLES[facing * 2 + 3],
        );
        self.set_aux_timer(k, 2);
        self.set_item_to_link(k, 0x4c);
        self.set_arr3(k, 8);
        self.set_step(k, 0);
        self.set_state_l(k, 0);
        self.set_state_g(k, 0);
        self.set_arr1(k, 0);
        self.game.put(|ring: &mut Ring| &mut ring.radius, 14);
        let direction = facing >> 1;
        self.set_direction(k, direction as u8);
        self.set_y_velocity(k, Y_VELOCITY[direction] as u8);
        self.set_x_velocity(k, X_VELOCITY[direction] as u8);
        self.set_state_s(k, SPIN[direction] as u8);
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            self.game.hero().y.wrapping_add(12),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_x,
            self.game.hero().x.wrapping_add(8),
        );
        if self.check_initial_tile_a(k) >= 0 {
            self.set_xy(
                k,
                self.game
                    .shared::<Ring>()
                    .center_x
                    .wrapping_add(i16::from(X[direction]) as u16),
                self.game
                    .shared::<Ring>()
                    .center_y
                    .wrapping_add(i16::from(Y[direction]) as u16),
            );
            let sound = SoundRequest::at_world_x(self.game, 1, self.get_x(k));
            SoundPort::EffectsB.overwrite(self.game, sound);
            self.set_kind(k, 4);
            self.set_timer(k, 7);
            self.set_sprite_count(k, 16);
        }
    }

    pub fn spawn_sword_beam(&mut self, limit: u8) {
        self.add_sword_beam(limit);
    }

    pub(super) fn spin_attack_sparkle_b_closer(&mut self, k: usize) {
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 1);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 3 {
                self.clear(k);
            }
        }
        self.spin_spark_draw(k, 4);
    }

    pub(super) fn spin_attack_sparkle_a_transmute(&mut self, k: usize) {
        const ANGLES: [u8; 16] = [
            0x21, 0x20, 0x1f, 0x1e, 3, 2, 1, 0, 0x12, 0x11, 0x10, 0x0f, 0x31, 0x30, 0x2f, 0x2e,
        ];
        const X: [i8; 4] = [-3, 21, 25, -8];
        const Y: [i8; 4] = [28, -2, 24, 6];
        self.set_kind(k, 0x2b);
        let facing = usize::from(self.game.hero().facing);
        for i in 0..4 {
            self.game.put(
                |ring: &mut Ring| &mut ring.angles[i],
                ANGLES[facing * 2 + i],
            );
        }
        self.game.put(
            |ring: &mut Ring| &mut ring.angles[4],
            ANGLES[facing * 2 + 3],
        );
        self.set_aux_timer(k, 2);
        self.set_item_to_link(k, 0x4c);
        self.set_arr3(k, 8);
        self.set_step(k, 0);
        self.set_state_l(k, 0);
        self.set_arr1(k, 0xff);
        self.game.put(|ring: &mut Ring| &mut ring.radius, 20);
        self.game.put(
            |ring: &mut Ring| &mut ring.center_x,
            self.game.hero().x.wrapping_add(8),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            self.game.hero().y.wrapping_add(12),
        );
        let direction = facing >> 1;
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(X[direction]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(Y[direction]) as u16),
        );
        self.spin_attack_sparkle_b(k);
    }

    pub fn spin_attack_sparkle_a(&mut self, k: usize) {
        const TIMER: [u8; 6] = [4, 2, 3, 3, 2, 1];
        if self.game.scene().step == 0 {
            let auxiliary = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, auxiliary);
            if (auxiliary as i8) < 0 {
                self.set_aux_timer(k, 0);
                if self.timer(k) == 0 {
                    let frame = self.item_to_link(k).wrapping_add(1);
                    self.set_item_to_link(k, frame);
                    self.set_timer(k, TIMER[usize::from(frame)]);
                    if frame == 5 {
                        if self.step(k) != 0 {
                            self.add_sword_beam(frame);
                        } else {
                            self.spin_attack_sparkle_a_transmute(k);
                        }
                        return;
                    }
                }
            }
        }
        if self.item_to_link(k) != 0 {
            self.spin_spark_draw(k, -1);
        }
    }

    pub fn spin_attack_sparkle_b(&mut self, k: usize) {
        const CHAR: [u8; 4] = [0xd7, 0xb7, 0x80, 0x83];
        const TRAIL_CHAR: [u8; 3] = [0xb7, 0x80, 0x83];
        if self.state_l(k) != 0 {
            self.spin_attack_sparkle_b_closer(k);
            return;
        }
        let mut flags = 2;
        if self.game.scene().step == 0 {
            let radius = self.item_to_link(k).wrapping_sub(3);
            self.set_item_to_link(k, radius);
            if radius < 13 {
                self.set_aux_timer(k, 1);
                self.set_state_l(k, 1);
                self.set_item_to_link(k, 0);
                self.spin_attack_sparkle_b_closer(k);
                return;
            }
            self.set_step(
                k,
                if radius < 0x42 {
                    3
                } else if radius == 0x46 {
                    1
                } else if radius == 0x43 {
                    2
                } else {
                    0
                },
            );
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                flags = 4;
                self.set_aux_timer(k, 2);
            }
        }
        let original = self.current_cel_index();
        let step = usize::from(self.step(k));
        let priority = (self.game.drawing().priority >> 8) as u8;
        let mut index = original;
        for i in (0..=step).rev() {
            if self.game.scene().step == 0 {
                self.game.put(
                    |ring: &mut Ring| &mut ring.angles[i],
                    self.game.shared::<Ring>().angles[i].wrapping_add(4) & 0x3f,
                );
            }
            let radial = Self::radial_projection(
                self.game.shared::<Ring>().angles[i],
                self.game.shared::<Ring>().radius,
            );
            let (x, y) = self.sparkle_prep_cel_from_radial(radial);
            self.set_cel(index, x, y, CHAR[i], flags | priority, 0);
            index += 1;
        }
        let mut draw_trail = true;
        if self.game.scene().step == 0 {
            let timer = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, timer);
            if (timer as i8) < 0 {
                self.set_arr3(k, 0);
                let trail = self.arr1(k).wrapping_add(1) & 3;
                self.set_arr1(k, trail);
                if trail == 3 {
                    self.game.put(
                        |ring: &mut Ring| &mut ring.angles[4],
                        self.game.shared::<Ring>().angles[4].wrapping_add(9) & 0x3f,
                    );
                }
            } else {
                draw_trail = false;
            }
        }
        let trail = self.arr1(k);
        if draw_trail && trail != 3 {
            let radial = Self::radial_projection(
                self.game.shared::<Ring>().angles[4],
                self.game.shared::<Ring>().radius,
            );
            let (x, y) = self.sparkle_prep_cel_from_radial(radial);
            self.set_cel(index, x, y, TRAIL_CHAR[usize::from(trail)], 4 | priority, 0);
        }
        if self.item_to_link(k) == 7 {
            cel::set_size(self.game, original + 3, 1);
        }
    }

    pub(super) fn byrna_windup_transmute(&mut self, k: usize) {
        const ANGLES: [u8; 16] = [
            0x34, 0x33, 0x32, 0x31, 0x16, 0x15, 0x14, 0x13, 0x2a, 0x29, 0x28, 0x27, 0x10, 0x0f,
            0x0e, 0x0d,
        ];
        self.set_kind(k, 0x31);
        let facing = usize::from(self.game.hero().facing);
        for i in 0..4 {
            self.game.put(
                |ring: &mut Ring| &mut ring.angles[i],
                ANGLES[facing * 2 + i],
            );
        }
        self.set_aux_timer(k, 0x17);
        self.set_state_g(k, 0);
        self.set_item_to_link(k, 0);
        self.set_arr3(k, 8);
        self.set_step(k, 0);
        self.set_state_l(k, 0);
        self.set_arr1(k, 2);
        self.set_timer(k, 21);
        self.game.put(|ring: &mut Ring| &mut ring.radius, 20);
        frame_support::ancilla_sfx3_near(self.game, 0x30);
        self.byrna_spark(k);
    }

    pub fn byrna_windup_spark(&mut self, k: usize) {
        const X: [i8; 16] = [3, 1, 0, 0, 13, 16, 12, 12, 24, 7, -4, -10, -8, 9, 22, 26];
        const Y: [i8; 16] = [5, 0, -3, -6, -8, -3, 12, 28, 5, 0, 8, 16, 5, 0, 8, 16];
        const DRAW_X: [i8; 16] = [-4, 0, 0, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0];
        const DRAW_Y: [i8; 16] = [-4, 0, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0];
        const CHAR: [u8; 16] = [
            0x92, 0xff, 0xff, 0xff, 0x8c, 0x8c, 0x8c, 0x8c, 0xd6, 0xd6, 0xd6, 0xd6, 0x93, 0x93,
            0x93, 0x93,
        ];
        const FLAGS: [u8; 16] = [
            0x22, 0xff, 0xff, 0xff, 0x22, 0x62, 0xa2, 0xe2, 0x24, 0x64, 0xa4, 0xe4, 0x22, 0x62,
            0xa2, 0xe2,
        ];
        if self.game.scene().step == 0 {
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if (timer as i8) < 0 {
                self.set_aux_timer(k, 1);
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                if frame == 17 {
                    self.byrna_windup_transmute(k);
                    return;
                }
            }
        }
        if self.item_to_link(k) == 0 {
            return;
        }
        let mut pose = self.game.hero().action_step;
        if pose == 2 {
            let value = self.arr3(k).wrapping_sub(1);
            if (value as i8) < 0 {
                self.set_arr3(k, 0);
                pose = 3;
            } else {
                self.set_arr3(k, value);
            }
        }
        let j = usize::from(pose) + usize::from(self.game.hero().facing) * 2;
        self.set_xy(
            k,
            self.game.hero().x.wrapping_add(i16::from(X[j]) as u16),
            self.game.hero().y.wrapping_add(i16::from(Y[j]) as u16),
        );
        let (x, y) = self.prep_cel_coord(k);
        let frame = self.item_to_link(k).wrapping_sub(1) & 0x0f;
        let mut table = if frame == 0 {
            0
        } else if frame == 15 {
            12
        } else {
            usize::from((frame & 1) + 1) * 4
        };
        let priority = (self.game.drawing().priority >> 8) as u8;
        let mut index = self.current_cel_index();
        for _ in 0..4 {
            if CHAR[table] != 0xff {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(DRAW_X[table]) as u16),
                    y.wrapping_add(i16::from(DRAW_Y[table]) as u16),
                    CHAR[table],
                    FLAGS[table] & !0x30 | priority,
                    0,
                );
                index += 1;
            }
            table += 1;
        }
    }

    pub fn byrna_spark(&mut self, k: usize) {
        const MAGIC: [u8; 3] = [4, 2, 1];
        const CHAR: [u8; 4] = [0xd7, 0xb7, 0x80, 0x83];
        let mut flags = 2;
        if self.game.scene().step == 0 {
            if self.game.hero().item_in_use != 13 {
                self.game.hero_mut().untouchable = 0;
                self.clear(k);
                self.game.hero_mut().damage = 0;
                return;
            }
            self.game.hero_mut().untouchable = 1;
            let timer = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, timer);
            if timer == 0 {
                self.set_aux_timer(k, 1);
                let cost = MAGIC[usize::from(self.game.pack().magic_savings)];
                let remaining = self.game.magic_after(cost);
                let Some(remaining) = remaining.filter(|_| self.game.amount(Amount::Magic) != 0)
                else {
                    self.game.hero_mut().untouchable = 0;
                    self.clear(k);
                    self.game.hero_mut().damage = 0;
                    return;
                };
                let magic_timer = self.state_g(k).wrapping_sub(1);
                self.set_state_g(k, magic_timer);
                if (magic_timer as i8) < 0 {
                    self.set_state_g(k, 0x17);
                    self.game.set_amount(Amount::Magic, remaining);
                }
                if self.game.buttons().pressed & 0x40 != 0 {
                    self.game.hero_mut().untouchable = 0;
                    self.clear(k);
                    self.game.hero_mut().damage = 0;
                    return;
                }
            }
            if self.step(k) != 3 {
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                self.set_step(
                    k,
                    if frame >= 4 {
                        3
                    } else if frame == 2 {
                        1
                    } else if frame == 3 {
                        2
                    } else {
                        0
                    },
                );
            }
            let draw_timer = self.arr1(k).wrapping_sub(1);
            self.set_arr1(k, draw_timer);
            if (draw_timer as i8) < 0 {
                self.set_arr1(k, 2);
                flags = 4;
            }
        }
        let mut z = i16::from(self.game.hero().z_low() as i8);
        if z == -1 {
            z = 0;
        }
        self.game.put(
            |ring: &mut Ring| &mut ring.center_y,
            self.game.hero().y.wrapping_add(12).wrapping_sub(z as u16),
        );
        self.game.put(
            |ring: &mut Ring| &mut ring.center_x,
            self.game.hero().x.wrapping_add(8),
        );
        if self.timer(k) == 0 {
            self.set_timer(k, 21);
            frame_support::ancilla_sfx3_near(self.game, 0x30);
        }
        let priority = (self.game.drawing().priority >> 8) as u8;
        let mut index = self.current_cel_index();
        for i in (0..=usize::from(self.step(k))).rev() {
            if self.game.scene().step == 0 {
                self.game.put(
                    |ring: &mut Ring| &mut ring.angles[i],
                    self.game.shared::<Ring>().angles[i].wrapping_add(3) & 0x3f,
                );
            }
            let radial = Self::radial_projection(
                self.game.shared::<Ring>().angles[i],
                self.game.shared::<Ring>().radius,
            );
            let (x, y) = self.sparkle_prep_cel_from_radial(radial);
            self.set_cel(index, x, y, CHAR[i], flags | priority, 0);
            self.set_xy(
                k,
                x.wrapping_add(self.game.camera().back_x),
                y.wrapping_add(self.game.camera().back_y),
            );
            self.set_direction(k, 0);
            self.check_sprite_collision(k);
            index += 1;
        }
    }

    pub fn add_occasional_sparkle(&mut self, k: usize) {
        if self.game.scene().frame & 7 == 0 {
            self.add_sword_charge_sparkle(k);
        }
    }

    pub fn sword_up_sparkle(&mut self, k: usize) {
        const X: [i8; 16] = [16, 0, 0, 0, 8, 16, 8, 16, 9, 15, 0, 0, 12, 0, 0, 0];
        const Y: [i8; 16] = [-7, 0, 0, 0, -11, -11, -3, -3, -7, -7, 0, 0, -7, 0, 0, 0];
        const CHAR: [u8; 16] = [
            0x92, 0xff, 0xff, 0xff, 0x93, 0x93, 0x93, 0x93, 0xf9, 0xf9, 0xff, 0xff, 0x80, 0xff,
            0xff, 0xff,
        ];
        const FLAGS: [u8; 16] = [
            0, 0xff, 0xff, 0xff, 0, 0x40, 0x80, 0xc0, 0, 0x40, 0xff, 0xff, 0, 0xff, 0xff, 0xff,
        ];
        if self.aux_timer(k) != 0 {
            self.set_aux_timer(k, self.aux_timer(k).wrapping_sub(1));
            return;
        }
        let delay = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, delay);
        if (delay as i8) < 0 {
            self.set_arr3(k, 1);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 4 {
                self.clear(k);
                self.set_aux_timer(k, self.aux_timer(k).wrapping_sub(1));
                return;
            }
        }
        self.prep_cel_coord(k);
        let mut frame = usize::from(self.item_to_link(k)) * 4;
        let mut index = self.current_cel_index();
        for _ in 0..4 {
            if CHAR[frame] != 0xff {
                self.set_cel(
                    index,
                    self.game
                        .hero()
                        .x
                        .wrapping_add(i16::from(X[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_x),
                    self.game
                        .hero()
                        .y
                        .wrapping_add(i16::from(Y[frame]) as u16)
                        .wrapping_sub(self.game.camera().back_y),
                    CHAR[frame],
                    FLAGS[frame] | 4 | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
                index += 1;
            }
            frame += 1;
        }
    }

    pub fn spin_attack_charge_sparkle(&mut self, k: usize) {
        const CHAR: [u8; 3] = [0xb7, 0x80, 0x83];
        const FLAGS: [u8; 3] = [4, 4, 0x84];
        if self.game.scene().step == 0 && self.timer(k) == 0 {
            self.set_timer(k, 4);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 3 {
                self.clear(k);
                return;
            }
        }
        self.allocate_cel_from_region_a_d_f(k, 4);
        self.set_cel_index(k, cel::CelPointers::legacy_primary_low_byte(self.game));
        let (x, y) = self.prep_cel_coord(k);
        let frame = usize::from(self.item_to_link(k));
        self.set_cel(
            self.current_cel_index(),
            x,
            y,
            CHAR[frame],
            FLAGS[frame] | (self.game.drawing().priority >> 8) as u8,
            0,
        );
    }
}
