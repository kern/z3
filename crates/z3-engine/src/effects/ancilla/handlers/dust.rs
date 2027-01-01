//! Splashes, dust, smoke and stars.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn ancilla_add_dash_dust_charging(&mut self, kind: u8, limit: u8) -> Option<usize> {
        self.add_dashing_dust_ex(kind, limit, 0)
    }

    /// Exact port of `AddDashingDustEx`.
    pub fn add_dashing_dust_ex(&mut self, kind: u8, limit: u8, flag: u8) -> Option<usize> {
        const X: [i8; 4] = [4, 4, 6, 0];
        const Y: [i8; 4] = [20, 4, 16, 16];
        let k = self.add_ancilla(kind, limit)?;
        self.set_step(k, flag);
        self.set_item_to_link(k, 0);
        self.set_timer(k, 3);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        let link_x = self.game.hero().x;
        let link_y = self.game.hero().y;
        if flag == 0 {
            self.set_xy(k, link_x, link_y.wrapping_add(20));
        } else {
            self.set_xy(
                k,
                link_x.wrapping_add(i16::from(X[direction]) as u16),
                link_y.wrapping_add(i16::from(Y[direction]) as u16),
            );
        }
        Some(k)
    }

    pub fn add_hit_stars(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const XY: [i8; 12] = [21, -11, 21, 11, 3, -6, 21, 5, 16, -14, 16, 14];
        const X2: [i8; 6] = [-3, 19, 2, 13, -6, 22];
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 2);
        self.set_arr3(k, 1);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        let step = if self.game.hero().item_in_hand != 0 {
            usize::from(self.game.hero().facing >> 1) + 2
        } else if self.game.hero().item_pose != 0 {
            usize::from(u8::from(self.game.hero().facing != 4))
        } else {
            usize::from(kind)
        };
        self.set_step(k, step as u8);
        let x2 = self.game.hero().x.wrapping_add(i16::from(X2[step]) as u16);
        self.set_state_a(k, x2 as u8);
        self.set_state_b(k, (x2 >> 8) as u8);
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(XY[step * 2 + 1]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(XY[step * 2]) as u16),
        );
        Some(k)
    }

    pub fn add_bunny_poof(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.game.hero_mut().hidden = 0x0c;
        self.set_step(k, 0);
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x)
                | if self.game.hero().looks_like_bunny == 0 {
                    0x14
                } else {
                    0x15
                };
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 7);
        self.set_xy(k, self.game.hero().x, self.game.hero().y.wrapping_add(4));
        Some(k)
    }

    pub fn add_cape_poof(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.add_ancilla(kind, limit)?;
        self.set_step(k, 1);
        self.game.hero_mut().is_transforming = 1;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().direction = 0;
        self.game.hero_mut().last_direction = 0;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 7);
        self.set_xy(k, self.game.hero().x, self.game.hero().y.wrapping_add(4));
        Some(k)
    }

    pub fn add_bush_poof(&mut self, x: u16, y: u16) -> Option<usize> {
        if self.game.hero().item_in_hand & 0x40 == 0 {
            return None;
        }
        let k = self.add_ancilla(0x3f, 4)?;
        self.set_item_to_link(k, 0);
        self.set_timer(k, 7);
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x) | 21;
        self.set_xy(k, x, y.wrapping_sub(2));
        Some(k)
    }

    pub fn add_magic_powder(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const X: [i8; 4] = [-2, -2, -12, 12];
        const Y: [i8; 4] = [0, 20, 16, 16];
        const X1: [i8; 4] = [10, 10, -8, 28];
        const Y1: [i8; 4] = [1, 40, 22, 22];
        const FRAME: [u8; 4] = [13, 10, 16, 7];
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 0);
        self.set_height(k, 0);
        self.set_aux_timer(k, 1);
        self.game.drawing_mut().item_picture = 80;
        let direction = usize::from(self.game.hero().facing >> 1);
        self.set_direction(k, direction as u8);
        self.set_arr25(k, FRAME[direction]);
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
        self.check_tile_collision(k);
        self.game.movables_mut().torch = self.tile_attribute(k);
        if self.game.hero().active_item == 9 {
            self.clear(k);
            return Some(k);
        }
        self.game.sounds_mut().effect_a =
            frame_support::calculate_sfx_pan(self.game, self.game.hero().x) | 0x0d;
        self.set_xy(
            k,
            self.game
                .hero()
                .x
                .wrapping_add(i16::from(X1[direction]) as u16),
            self.game
                .hero()
                .y
                .wrapping_add(i16::from(Y1[direction]) as u16),
        );
        Some(k)
    }

    pub fn add_wall_tap_spark(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const X: [i8; 4] = [11, 10, -12, 29];
        const Y: [i8; 4] = [-4, 32, 17, 17];
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 5);
        self.set_aux_timer(k, 1);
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

    pub fn add_dash_tremor(&mut self, kind: u8, limit: u8) -> Option<usize> {
        const DIRECTION: [u8; 4] = [2, 2, 0, 0];
        const EDGE: [u8; 2] = [0x80, 0x78];
        if (0..10).any(|slot| self.kind(slot) == kind) {
            return None;
        }
        let k = self.add_ancilla(kind, limit)?;
        self.set_item_to_link(k, 16);
        self.set_state_l(k, 0);
        let direction = DIRECTION[usize::from(self.game.hero().facing >> 1)];
        self.set_direction(k, direction);
        let screen_y = self.game.hero().y.wrapping_sub(self.game.camera().back_y) as u8;
        let screen_x = self.game.hero().x.wrapping_sub(self.game.camera().back_x) as u8;
        self.set_y(
            k,
            if (if direction != 0 { screen_y } else { screen_x })
                < EDGE[usize::from(direction >> 1)]
            {
                3
            } else {
                (-3_i16) as u16
            },
        );
        Some(k)
    }

    /// Exact port of `AncillaAdd_Splash`; the return value is true only when
    /// allocation failed, matching the inverted C result.
    pub fn add_splash(&mut self, kind: u8, limit: u8) -> bool {
        let Some(k) = self.add_ancilla(kind, limit) else {
            return true;
        };
        self.game.sounds_mut().effect_a = frame_support::link_calculate_sfx_pan(self.game) | 0x24;
        self.set_item_to_link(k, 0);
        self.set_aux_timer(k, 2);
        if self.game.scene().indoors != 0 && self.game.hero().in_deep_water == 0 {
            self.game.hero_mut().layer = 0;
        }
        self.set_xy(
            k,
            self.game.hero().x.wrapping_sub(11),
            self.game.hero().y.wrapping_add(8),
        );
        false
    }

    /// Exact port of `AncillaAdd_WaterfallSplash`.
    pub fn add_waterfall_splash(&mut self) -> Option<usize> {
        if (0..=5).any(|k| self.kind(k) == 0x41) {
            return None;
        }
        let k = self.add_ancilla(0x41, 4)?;
        self.set_timer(k, 2);
        self.set_item_to_link(k, 0);
        Some(k)
    }

    pub fn dash_tremor_twiddle_offset_from(&mut self, k: usize) -> u16 {
        self.dash_tremor_twiddle_offset(k)
    }

    pub fn wall_hit_draw(&mut self, k: usize) {
        const X: [i8; 32] = [
            -4, 0, 0, 0, -4, 0, 0, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -4, 0, 0, 0, -4, 0,
            0, 0, -8, 0, 0, 0,
        ];
        const Y: [i8; 32] = [
            -4, 0, 0, 0, -4, 0, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -4, 0, 0, 0, -4, 0,
            0, 0, -8, 0, 0, 0,
        ];
        const CHAR: [u8; 32] = [
            0x80, 0, 0, 0, 0x92, 0, 0, 0, 0x81, 0x81, 0x81, 0x81, 0x82, 0x82, 0x82, 0x82, 0x93,
            0x93, 0x93, 0x93, 0x92, 0, 0, 0, 0xb9, 0, 0, 0, 0x90, 0x90, 0, 0,
        ];
        const FLAGS: [u8; 32] = [
            0x32, 0, 0, 0, 0x32, 0, 0, 0, 0x32, 0x72, 0xb2, 0xf2, 0x32, 0x72, 0xb2, 0xf2, 0x32,
            0x72, 0xb2, 0xf2, 0x32, 0, 0, 0, 0x72, 0, 0, 0, 0x32, 0xf2, 0, 0,
        ];
        let (x, y) = self.prep_cel_coord(k);
        let mut frame = usize::from(self.item_to_link(k)) * 4;
        let mut index = self.current_cel_index();
        for _ in (0..4).rev() {
            if CHAR[frame] != 0 {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[frame]) as u16),
                    y.wrapping_add(i16::from(Y[frame]) as u16),
                    CHAR[frame],
                    (FLAGS[frame] & !0x30) | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
                index += 1;
            }
            index = self.allocate_cel_from_custom_region(index);
            frame += 1;
        }
    }

    pub fn wall_hit(&mut self, k: usize) {
        let countdown = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, countdown);
        if (countdown as i8) < 0 {
            let frame = self.item_to_link(k).wrapping_add(1);
            if frame == 5 {
                self.clear(k);
                return;
            }
            self.set_item_to_link(k, frame);
            self.set_arr3(k, 1);
        }
        self.wall_hit_draw(k);
    }

    pub fn transmute_to_splash(&mut self, k: usize) {
        self.set_kind(k, 0x3d);
        self.set_item_to_link(k, 0);
        self.set_timer(k, 6);
        self.set_xy(
            k,
            self.get_x(k).wrapping_sub(8),
            self.get_y(k).wrapping_add(12),
        );
        self.sfx2_pan(k, 0x28);
        self.item_splash(k);
    }

    pub fn object_splash_draw(&mut self, k: usize) {
        const X: [i8; 10] = [0, 0, 0, 0, 11, -3, 15, -7, 15, -7];
        const Y: [i8; 10] = [0, 0, -6, 0, -13, -8, -17, -4, -17, -4];
        const CHAR: [u8; 10] = [0xc0, 0xff, 0xe7, 0xff, 0xaf, 0xbf, 0x80, 0x80, 0x83, 0x83];
        const FLAGS: [u8; 10] = [0, 0xff, 0, 0xff, 0x40, 0, 0x40, 0, 0xc0, 0x80];
        const EXT: [u8; 10] = [2, 0, 2, 0, 0, 0, 0, 0, 0, 0];
        let (x, y) = self.prep_cel_coord(k);
        let mut frame = usize::from(self.item_to_link(k)) * 2;
        let mut index = self.current_cel_index();
        for _ in 0..2 {
            if CHAR[frame] != 0xff {
                self.set_cel(
                    index,
                    x.wrapping_add(i16::from(X[frame]) as u16),
                    y.wrapping_add(i16::from(Y[frame]) as u16),
                    CHAR[frame],
                    FLAGS[frame] | 0x24,
                    EXT[frame],
                );
                index += 1;
            }
            frame += 1;
        }
    }

    pub fn item_splash(&mut self, k: usize) {
        self.allocate_cel_from_region_a_d_f(k, 8);
        if self.game.scene().step == 0 && self.timer(k) == 0 {
            self.set_timer(k, 6);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 5 {
                self.clear(k);
                return;
            }
        }
        self.object_splash_draw(k);
    }

    pub fn morph_poof_draw(&mut self, k: usize) {
        const X: [i8; 12] = [0, 0, 0, 0, 0, 8, 0, 8, -4, 12, -4, 12];
        const Y: [i8; 12] = [0, 0, 0, 0, 0, 0, 8, 8, -4, -4, 12, 12];
        const FLAGS: [u8; 12] = [
            0, 0xff, 0xff, 0xff, 0x40, 0, 0xc0, 0x80, 0, 0x40, 0x80, 0xc0,
        ];
        const CHAR: [u8; 3] = [0x86, 0xa9, 0x9b];
        const EXT: [u8; 3] = [2, 0, 0];
        if self.game.drawing().sorts != 0
            && self.floor(k) != 0
            && (self.game.hero().boomerang_is_out == 0 || self.game.scene().frame & 1 != 0)
        {
            cel::CelPointers::for_cursor(cel::CelCursor::from_byte_offset(0xd0))
                .publish_entry_first(self.game);
        }
        let (x, y) = self.prep_cel_coord(k);
        let frame = usize::from(self.item_to_link(k));
        let ext = EXT[frame];
        let mut index = self.current_cel_index();
        for i in 0..4 {
            let j = frame * 4 + i;
            self.set_cel(
                index,
                x.wrapping_add(i16::from(X[j]) as u16),
                y.wrapping_add(i16::from(Y[j]) as u16),
                CHAR[frame],
                FLAGS[j] | 4 | (self.game.drawing().priority >> 8) as u8,
                ext,
            );
            index += 1;
            if ext == 2 {
                break;
            }
        }
    }

    pub fn link_poof(&mut self, k: usize) {
        let timer = self.aux_timer(k).wrapping_sub(1);
        self.set_aux_timer(k, timer);
        if (timer as i8) < 0 {
            self.set_aux_timer(k, 7);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 3 {
                self.clear(k);
                self.game.hero_mut().is_transforming = 0;
                self.game.hero_mut().keeps_facing = 0;
                if self.step(k) == 0 {
                    self.game.hero_mut().pose_step = 0;
                    self.game.hero_mut().hidden = 0;
                    let bunny = u8::from(self.game.area().number as u8 & 0x40 != 0);
                    self.game.hero_mut().is_bunny = bunny;
                    self.game.hero_mut().looks_like_bunny = bunny;
                    if bunny != 0 {
                        self.runtime.load_gear_palettes_bunny(self.game);
                    } else {
                        self.runtime.load_actual_gear_palettes(self.game);
                    }
                }
                return;
            }
        }
        self.morph_poof_draw(k);
    }

    pub fn bush_poof(&mut self, k: usize) {
        const X: [i8; 16] = [0, 8, 0, 8, 0, 8, 0, 8, 0, 8, 0, 8, -2, 10, -2, 10];
        const Y: [i8; 16] = [0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, -2, -2, 10, 10];
        const CHAR: [u8; 16] = [
            0x86, 0x87, 0x96, 0x97, 0xa9, 0xa9, 0xa9, 0xa9, 0x8a, 0x8b, 0x9a, 0x9b, 0x9b, 0x9b,
            0x9b, 0x9b,
        ];
        const FLAGS: [u8; 16] = [
            0, 0, 0, 0, 0, 0x40, 0x80, 0xc0, 0, 0, 0, 0, 0xc0, 0x80, 0x40, 0,
        ];
        if self.timer(k) == 0 {
            self.set_timer(k, 7);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 4 {
                self.clear(k);
                return;
            }
        }
        self.runtime.allocate_cel_region(self.game, b'C', 0x10);
        let (x, y) = self.prep_cel_coord(k);
        let mut index = self.current_cel_index();
        let mut j = usize::from(self.item_to_link(k)) * 4;
        for _ in 0..4 {
            self.set_cel(
                index,
                x.wrapping_add(i16::from(X[j]) as u16),
                y.wrapping_add(i16::from(Y[j]) as u16),
                CHAR[j],
                FLAGS[j] | 4 | (self.game.drawing().priority >> 8) as u8,
                0,
            );
            index += 1;
            j += 1;
        }
    }

    pub fn jump_splash(&mut self, k: usize) {
        const CHAR: [u8; 2] = [0xac, 0xae];
        if self.game.scene().step == 0 {
            let delay = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, delay);
            if (delay as i8) < 0 {
                self.set_aux_timer(k, 0);
                self.set_item_to_link(k, 1);
            }
            if self.item_to_link(k) != 0 {
                let velocity = self.y_velocity(k).wrapping_sub(4);
                self.set_y_velocity(k, velocity);
                self.set_x_velocity(k, velocity);
                if velocity < 232 {
                    self.clear(k);
                    if (self.game.hero().looks_like_bunny != 0 || self.game.hero().action == 4)
                        && self.game.hero().in_deep_water != 0
                    {
                        self.runtime.check_ability_to_swim(self.game);
                    }
                    return;
                }
                self.move_x(k);
                self.move_y(k);
            }
        }
        let (mut x, y) = self.prep_cel_coord(k);
        let reflected_x = self
            .game
            .hero()
            .x
            .wrapping_mul(2)
            .wrapping_sub(self.get_x(k))
            .wrapping_sub(self.game.camera().back_x);
        let third_x = self
            .get_x(k)
            .wrapping_add(12)
            .wrapping_sub(self.game.camera().back_x);
        let frame = usize::from(self.item_to_link(k));
        let mut flags = 0;
        let mut index = self.current_cel_index();
        for _ in 0..2 {
            self.set_cel(index, x, y, CHAR[frame], 0x24 | flags, 2);
            index = self.allocate_cel_from_custom_region(index + 1);
            x = reflected_x;
            flags = 0x40;
        }
        self.set_cel(
            index,
            third_x,
            y,
            0xc0,
            0x24,
            if frame == 1 { 1 } else { 2 },
        );
    }

    /// Compatibility entry point for `HitStars_UpdateCelBufferPosition`.
    pub fn hit_stars_update_cel_buffer_position(&mut self, index: usize) -> usize {
        cel::EffectCelLayout::from_sort_setting(self.game.drawing().sorts)
            .wrap_hit_stars_cursor(self.game, cel::CelCursor::from_index(index))
            .index()
    }

    pub fn hit_stars(&mut self, k: usize) {
        const CHAR: [u8; 2] = [0x90, 0x91];
        let divider = self.arr3(k).wrapping_sub(1);
        self.set_arr3(k, divider);
        if (divider as i8) >= 0 {
            return;
        }
        self.set_arr3(k, 0);
        if self.game.scene().step == 0 {
            let delay = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, delay);
            if (delay as i8) < 0 {
                self.set_aux_timer(k, 0);
                self.set_item_to_link(k, 1);
            }
            if self.item_to_link(k) != 0 {
                let velocity = self.y_velocity(k).wrapping_sub(4);
                self.set_y_velocity(k, velocity);
                self.set_x_velocity(k, velocity);
                if velocity < 232 {
                    self.clear(k);
                    return;
                }
                self.move_y(k);
                self.move_x(k);
            }
        }
        let (mut x, y) = self.prep_cel_coord(k);
        let anchor = u16::from_le_bytes([self.state_a(k), self.state_b(k)]);
        let reflected_x = anchor
            .wrapping_mul(2)
            .wrapping_sub(self.get_x(k))
            .wrapping_sub(8)
            .wrapping_sub(self.game.camera().back_x);
        if self.step(k) == 2 {
            self.runtime.allocate_cel_region(
                self.game,
                if self.game.drawing().sorts == 0 {
                    b'B'
                } else {
                    b'E'
                },
                8,
            );
        }
        let mut index = self.current_cel_index();
        let mut flags = 0;
        for _ in (0..2).rev() {
            self.set_cel(
                index,
                x,
                y,
                CHAR[usize::from(self.item_to_link(k))],
                (self.game.drawing().priority >> 8) as u8 | 4 | flags,
                0,
            );
            flags = 0x40;
            x = (x & 0xff00) | (reflected_x & 0x00ff);
            index = self.hit_stars_update_cel_buffer_position(index + 1);
        }
    }

    pub fn shovel_dirt(&mut self, k: usize) {
        const XY: [i8; 8] = [18, -13, -9, 4, 18, 13, -9, -11];
        const CHAR: [u8; 2] = [0x40, 0x50];
        let (mut x, mut y) = self.prep_cel_coord(k);
        if self.timer(k) == 0 {
            self.set_timer(k, 8);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 2 {
                self.clear(k);
                return;
            }
        }
        let frame = usize::from(self.item_to_link(k));
        let direction = frame + if self.game.hero().facing == 4 { 0 } else { 2 };
        x = x.wrapping_add(i16::from(XY[direction * 2 + 1]) as u16);
        y = y.wrapping_add(i16::from(XY[direction * 2]) as u16);
        let mut index = self.current_cel_index();
        for i in 0..2 {
            self.set_cel(
                index,
                x.wrapping_add(i * 8),
                y,
                CHAR[frame].wrapping_add(i as u8),
                4 | (self.game.drawing().priority >> 8) as u8,
                0,
            );
            index = self.allocate_cel_from_custom_region(index + 1);
        }
    }

    pub(super) fn magic_powder_draw(&mut self, k: usize) {
        const X: [i8; 76] = [
            -5, -12, 2, -9, -7, -10, -6, -2, -6, -12, 1, -6, -6, -12, 1, -6, -6, -12, 1, -6, -6,
            -12, 1, -6, -6, -12, 1, -6, -17, -23, -14, -19, -11, -18, -9, -13, -4, -13, -1, -8, -3,
            -9, 0, -5, -3, -10, -1, -5, -4, -13, -1, -8, -3, -9, 0, -5, -3, -10, -1, -5, -3, -13,
            -1, -8, 9, 15, 6, 11, 3, 10, 1, 5, -4, 5, -7, 0,
        ];
        const Y: [i8; 76] = [
            -20, -15, -13, -7, -18, -13, -13, -13, -20, -13, -13, -8, -20, -13, -13, -8, -19, -12,
            -12, -7, -18, -11, -11, -6, -17, -10, -10, -5, -16, -14, -12, -9, -17, -14, -12, -8,
            -18, -14, -13, -6, -33, -31, -29, -26, -28, -25, -23, -19, -22, -18, -17, -10, -2, 0,
            2, 5, -9, -6, -4, 0, -16, -12, -11, -4, -16, -14, -12, -9, -17, -14, -12, -8, -18, -14,
            -13, -6,
        ];
        const CHAR: [u8; 19] = [9, 10, 10, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9];
        const FLAGS: [u8; 76] = [
            0x68, 0x24, 0xa2, 0x28, 0x68, 0xe2, 0x28, 0xa4, 0x68, 0xe2, 0xa4, 0x28, 0x22, 0xa4,
            0xe8, 0x62, 0x24, 0xa8, 0xe2, 0x64, 0x28, 0xa2, 0xe4, 0x68, 0x22, 0xa4, 0xe8, 0x62,
            0xe2, 0xa4, 0xe8, 0x64, 0xe8, 0xa8, 0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68, 0xe2, 0xa4,
            0xe8, 0x64, 0xe8, 0xa8, 0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68, 0xe2, 0xa4, 0xe8, 0x64,
            0xe8, 0xa8, 0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68, 0xe2, 0xa4, 0xe8, 0x64, 0xe8, 0xa8,
            0xe4, 0x62, 0xe4, 0xa8, 0xe2, 0x68,
        ];
        let (x, y) = self.prep_cel_coord(k);
        let frame = usize::from(self.arr25(k));
        let index = self.current_cel_index();
        for i in 0..4 {
            let table = frame * 4 + i;
            self.set_cel(
                index + i,
                x.wrapping_add(i16::from(X[table]) as u16),
                y.wrapping_add(i16::from(Y[table]) as u16),
                CHAR[frame],
                (FLAGS[table] & !0x30) | (self.game.drawing().priority >> 8) as u8,
                0,
            );
        }
    }

    pub(super) fn powder_apply_damage_to_sprites(&mut self, k: usize) {
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            for sprite in (0..16).rev() {
                if ((self.game.scene().frame ^ sprite as u8) & 3) != 0
                    || self.game.sprite(sprite).state() != 9
                    || self.game.sprite(sprite).bump_damage() & 0x20 != 0
                {
                    continue;
                }
                let hitbox = self.setup_basic_hitbox(k);
                if !self
                    .runtime
                    .sprite_hitbox_overlaps(self.game, sprite, hitbox)
                {
                    continue;
                }
                let kind = self.game.sprite(sprite).kind();
                match self.game.quest().powder_effect(self.game.memory(), kind) {
                    PowderEffect::Damage => {
                        self.runtime
                            .check_damage_to_sprite_preset(self.game, sprite, 10);
                        continue;
                    }
                    PowderEffect::TransformsOnce
                        if self.game.sprite(sprite).head_direction() != 0 =>
                    {
                        continue;
                    }
                    _ => {}
                }
                self.game.set_sprite_head_direction(sprite, 1);
                self.runtime.sprite_spawn_poof_garnish(self.game, sprite);
            }
            self.game.leave_group(group);
        }
    }

    pub fn powder_dust(&mut self, k: usize) {
        const FRAMES: [u8; 40] = [
            13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 10, 11, 12, 0, 1, 2, 3, 4, 5, 6, 16, 17, 18, 0, 1, 2,
            3, 4, 5, 6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6,
        ];
        if self.game.scene().step == 0 {
            self.powder_apply_damage_to_sprites(k);
            let delay = self.aux_timer(k).wrapping_sub(1);
            self.set_aux_timer(k, delay);
            if (delay as i8) < 0 {
                self.set_aux_timer(k, 1);
                let direction = usize::from(self.direction(k));
                if self.item_to_link(k) == 9 {
                    self.clear(k);
                    self.game.movables_mut().torch = 0;
                    return;
                }
                let frame = self.item_to_link(k).wrapping_add(1);
                self.set_item_to_link(k, frame);
                self.set_arr25(k, FRAMES[usize::from(frame) + direction * 10]);
            }
        }
        self.runtime.allocate_cel_region(
            self.game,
            if self.game.drawing().sorts == 0 {
                b'B'
            } else {
                b'E'
            },
            self.sprite_count(k),
        );
        self.magic_powder_draw(k);
    }

    pub(super) fn dash_tremor_twiddle_offset(&mut self, k: usize) -> u16 {
        let direction = self.direction(k);
        let value = self.get_y(k).wrapping_neg();
        self.set_y(k, value);
        if self.game.scene().indoors != 0 {
            return value;
        }
        let (start, end, scroll) = if direction == 2 {
            (
                self.game.camera().bounds_y[0].wrapping_add(1),
                self.game.camera().bounds_y[1].wrapping_sub(1),
                self.game.camera().back_y,
            )
        } else {
            (
                self.game.camera().bounds_y[2].wrapping_add(1),
                self.game.camera().bounds_y[3].wrapping_sub(1),
                self.game.camera().back_x,
            )
        };
        let absolute = value.wrapping_add(scroll);
        if absolute <= start || absolute >= end {
            0
        } else {
            value
        }
    }

    pub fn screen_shake(&mut self, k: usize) {
        if self.game.scene().step == 0 {
            let timer = self.item_to_link(k).wrapping_sub(1);
            self.set_item_to_link(k, timer);
            if (timer as i8) < 0 {
                self.game.camera_mut().shake_x = 0;
                self.game.camera_mut().shake_y = 0;
                self.clear(k);
                return;
            }
            let offset = self.dash_tremor_twiddle_offset(k);
            if self.direction(k) == 0 {
                self.game.camera_mut().shake_x = offset;
                self.game.hero_mut().step_x = (self
                    .game
                    .hero()
                    .step_x
                    .cast_unsigned()
                    .wrapping_add(offset as u8))
                .cast_signed();
            } else {
                self.game.camera_mut().shake_y = offset;
                self.game.hero_mut().step_y = (self
                    .game
                    .hero()
                    .step_y
                    .cast_unsigned()
                    .wrapping_add(offset as u8))
                .cast_signed();
            }
        }
        self.game.cast_mut().are_alert = 3;
    }

    pub(super) fn dash_dust_motive(&mut self, k: usize) {
        const CHAR: [u8; 3] = [0xa9, 0xcf, 0xdf];
        if self.timer(k) == 0 {
            self.set_timer(k, 3);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 3 {
                self.clear(k);
                return;
            }
        }
        if self.game.hero().facing == 2 {
            self.runtime.allocate_cel_region(self.game, b'B', 4);
        }
        let (x, y) = self.prep_cel_coord(k);
        self.set_cel(
            self.current_cel_index(),
            x,
            y,
            CHAR[usize::from(self.item_to_link(k))],
            4 | (self.game.drawing().priority >> 8) as u8,
            0,
        );
    }

    pub fn dash_dust(&mut self, k: usize) {
        const X_ADJUST: [i8; 4] = [0, 0, 4, -4];
        const X: [i16; 30] = [
            10, 5, -1, 0, 10, 5, 0, 5, -1, 0, -1, -1, 9, -1, -1, 10, 5, -1, 0, 10, 5, 0, 5, -1, 0,
            -1, -1, 9, -1, -1,
        ];
        const Y: [i16; 30] = [
            -2, 0, -1, -3, -2, 0, -3, 0, -1, -3, -1, -1, -2, -1, -1, -2, 0, -1, -3, -2, 0, -3, 0,
            -1, -3, -1, -1, -2, -1, -1,
        ];
        const CHAR: [u8; 30] = [
            0xcf, 0xa9, 0xff, 0xa9, 0xdf, 0xcf, 0xcf, 0xdf, 0xff, 0xdf, 0xff, 0xff, 0xa9, 0xff,
            0xff, 0xcf, 0xcf, 0xff, 0xcf, 0xdf, 0xcf, 0xcf, 0xdf, 0xff, 0xdf, 0xff, 0xff, 0xcf,
            0xff, 0xff,
        ];
        if self.step(k) != 0 {
            self.dash_dust_motive(k);
            return;
        }
        if self.timer(k) == 0 {
            self.set_timer(k, 3);
            let frame = self.item_to_link(k).wrapping_add(1);
            self.set_item_to_link(k, frame);
            if frame == 5 {
                return;
            }
            if frame == 6 {
                self.clear(k);
                return;
            }
        }
        if self.item_to_link(k) == 5 {
            return;
        }
        let (x, y) = self.prep_cel_coord(k);
        let adjustment = i16::from(X_ADJUST[usize::from(self.game.hero().facing >> 1)]);
        let mut frame = 3
            * (usize::from(self.item_to_link(k))
                + if self.game.hero().wades_in == 1 { 5 } else { 0 });
        let mut index = self.current_cel_index();
        for _ in (0..3).rev() {
            if CHAR[frame] != 0xff {
                self.set_cel(
                    index,
                    x.wrapping_add(adjustment.wrapping_add(X[frame]) as u16),
                    y.wrapping_add(Y[frame] as u16),
                    CHAR[frame],
                    4 | (self.game.drawing().priority >> 8) as u8,
                    0,
                );
                index += 1;
            }
            frame += 1;
        }
    }
}
