//! The boomerang.

use super::*;

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn boomerang_cheat_when_no_ones_looking(&self, k: usize, speed: &mut ProjectSpeed) {
        self.boomerang_cheat(k, speed);
    }

    pub fn boomerang_cheat(&self, k: usize, speed: &mut ProjectSpeed) {
        boomerang_cheat(self, k, speed);
    }

    /// Exact port of `AncillaAdd_Boomerang`. The returned byte intentionally
    /// preserves the C function's `-1` to `uint8` conversion on a clear path.
    pub fn add_boomerang(&mut self, kind: u8, limit: u8) -> u8 {
        const SPEED: [u8; 4] = [0x20, 0x18, 0x30, 0x28];
        const STEP: [u8; 2] = [0x20, 0x60];
        const ARR3: [u8; 2] = [3, 2];
        const DIRECTION_MASK: [u8; 4] = [8, 4, 2, 1];
        const INPUT: [u8; 8] = [8, 4, 2, 1, 9, 5, 10, 6];
        const ARR1: [u8; 8] = [2, 3, 3, 2, 2, 3, 3, 3];
        const Y_NEAR: [i8; 8] = [-10, -8, -9, -9, -10, -8, -9, -9];
        const X_NEAR: [i8; 8] = [-10, 11, 8, -8, -10, 11, 8, -8];
        const Y_FAR: [i8; 8] = [-16, 6, 0, 0, -8, 8, -8, 8];
        const X_FAR: [i8; 8] = [0, 0, -8, 8, 8, 8, -8, -8];

        let Some(k) = self.add_ancilla(kind, limit) else {
            return 0;
        };
        self.set_aux_timer(k, 0);
        self.set_item_to_link(k, 0);
        self.set_state_k(k, 0);
        self.set_height(k, 0);
        self.set_state_l(k, self.sprite_count(k));
        self.game.hero_mut().boomerang_is_out = 1;
        let boomerang = self.game.pack().boomerang.wrapping_sub(1);
        self.set_state_g(k, boomerang);
        self.set_step(k, STEP[usize::from(boomerang)]);
        self.set_arr3(k, ARR3[usize::from(boomerang)]);

        let joy = self.game.buttons().held;
        let diagonal = (joy & 0x0c != 0 && joy & 3 != 0) as usize;
        let speed_index = usize::from(boomerang) * 2 + diagonal;
        let speed = SPEED[speed_index];
        self.set_state_h(k, speed);
        let input = if joy & 0x0f != 0 {
            joy & 0x0f
        } else {
            DIRECTION_MASK[usize::from(self.game.hero().facing >> 1)]
        };
        self.game.hero_mut().hookshot_effect = 0;
        if input & 0x0c != 0 {
            let velocity = if input & 8 != 0 {
                speed.wrapping_neg()
            } else {
                speed
            };
            self.set_y_velocity(k, velocity);
            let direction = usize::from((velocity as i8) >= 0);
            self.set_direction(k, direction as u8);
            self.game.hero_mut().hookshot_effect = DIRECTION_MASK[direction];
        }
        self.set_state_s(k, 0);
        if input & 3 != 0 {
            if input & 2 == 0 {
                self.set_state_s(k, 1);
            }
            let velocity = if input & 2 != 0 {
                speed.wrapping_neg()
            } else {
                speed
            };
            self.set_x_velocity(k, velocity);
            let direction = if (velocity as i8) < 0 { 2 } else { 3 };
            self.set_direction(k, direction as u8);
            self.game.hero_mut().hookshot_effect |= DIRECTION_MASK[direction];
        }

        let mut offset = INPUT.iter().position(|&value| value == input).unwrap_or(0);
        self.set_arr1(k, ARR1[offset]);
        self.set_arr23(k, (offset * 2) as u8);
        if self.game.hero().sword_step >= 9 {
            self.set_aux_timer(k, self.aux_timer(k).wrapping_add(1));
        } else if speed_index != 0 || joy & 0x0f == 0 {
            offset = usize::from(self.game.hero().facing >> 1);
        }

        let collision = self.check_initial_tile_a(k);
        if collision < 0 {
            let (x_offset, y_offset) = if self.aux_timer(k) != 0 {
                (X_FAR[offset], Y_FAR[offset])
            } else {
                (X_NEAR[offset], Y_NEAR[offset])
            };
            self.set_xy(
                k,
                self.game.hero().x.wrapping_add(i16::from(x_offset) as u16),
                self.game
                    .hero()
                    .y
                    .wrapping_add(8)
                    .wrapping_add(i16::from(y_offset) as u16),
            );
        } else {
            self.clear(k);
            self.game.hero_mut().boomerang_is_out = 0;
            let sfx = if self.tile_attribute(k) != 0xf0 { 5 } else { 6 };
            self.game.sounds_mut().effect_a =
                frame_support::calculate_sfx_pan(self.game, self.get_x(k)) | sfx;
            self.add_boomerang_wall_clink(k);
        }
        collision as u8
    }

    pub fn add_boomerang_wall_clink_from(&mut self, source: usize) {
        self.add_boomerang_wall_clink(source);
    }

    pub(super) fn add_boomerang_wall_clink(&mut self, source: usize) {
        const X: [i8; 8] = [8, 8, 0, 10, 12, 8, 4, 0];
        const Y: [i8; 8] = [0, 8, 8, 8, 4, 8, 12, 8];
        const OFFSET: [u8; 16] = [0, 6, 4, 0, 2, 10, 12, 0, 0, 8, 14, 0, 0, 0, 0, 0];
        let x = self.get_x(source);
        let y = self.get_y(source);
        self.game.hero_mut().boomerang_goal_x = x;
        self.game.hero_mut().boomerang_goal_y = y;
        if let Some(k) = self.add_ancilla(6, 1) {
            self.set_item_to_link(k, 0);
            self.set_arr3(k, 1);
            let direction = usize::from(OFFSET[usize::from(self.game.hero().hookshot_effect)] >> 1);
            self.set_xy(
                k,
                x.wrapping_add(i16::from(X[direction]) as u16),
                y.wrapping_add(i16::from(Y[direction]) as u16),
            );
        }
    }

    #[must_use]
    pub fn boomerang_screen_edge(&self, k: usize) -> bool {
        let x = self.get_x(k);
        let y = self.get_y(k);
        let effect = self.game.hero().hookshot_effect;
        if effect & 3 != 0 {
            let adjusted = x
                .wrapping_add(if effect & 1 != 0 { 16 } else { 0 })
                .wrapping_sub(self.game.camera().back_x);
            if adjusted >= 0x100 {
                return true;
            }
        }
        if effect & 12 != 0 {
            let adjusted = y
                .wrapping_add(if effect & 4 != 0 { 16 } else { 0 })
                .wrapping_sub(self.game.camera().back_y);
            if adjusted >= 0xe2 {
                return true;
            }
        }
        false
    }

    pub fn boomerang_terminate(&mut self, k: usize) {
        self.clear(k);
        self.game.hero_mut().boomerang_is_out = 0;
        if self.game.hero().item_in_hand & 0x80 != 0 {
            self.game.hero_mut().item_in_hand = 0;
            self.game.hero_mut().tool_buttons &= !0x40;
            if self.game.hero().tool_buttons & 0x80 == 0 {
                self.game.hero_mut().keeps_facing &= !1;
            }
        }
    }

    pub fn boomerang_stop_offscreen(&mut self, k: usize) {
        let x = self.get_x(k).wrapping_add(8);
        let y = self.get_y(k).wrapping_add(8);
        let link_x = self.game.hero().x;
        let link_y = self.game.hero().y;
        if x >= link_x && x < link_x.wrapping_add(16) && y >= link_y && y < link_y.wrapping_add(24)
        {
            self.boomerang_terminate(k);
        }
    }

    pub fn boomerang_draw(&mut self, k: usize) {
        const FLAGS: [u8; 8] = [0xa4, 0xe4, 0x64, 0x24, 0xa2, 0xe2, 0x62, 0x22];
        const XY: [i8; 8] = [2, -2, 2, 2, -2, 2, -2, -2];
        let (x0, y0) = self.prep_cel_coord(k);
        if self.item_to_link(k) != 0 {
            let floor = self.game.hero().layer;
            self.set_floor(k, floor);
            self.game.drawing_mut().priority =
                u16::from([0x20_u8, 0x10, 0x30, 0x20][usize::from(floor)]) << 8;
        }
        if self.object_priority(k) != 0 {
            self.game.drawing_mut().priority = 0x3000;
        }
        if self.game.scene().step == 0 && self.aux_timer(k) != 0 {
            let countdown = self.arr3(k).wrapping_sub(1);
            self.set_arr3(k, countdown);
            if (countdown as i8) < 0 {
                self.set_arr3(k, [3, 2][usize::from(self.state_g(k))]);
                let delta = if self.state_s(k) != 0 { 0xff } else { 1 };
                self.set_arr1(k, self.arr1(k).wrapping_add(delta) & 3);
            }
        }
        let frame = usize::from(self.arr1(k));
        let x = x0.wrapping_add(i16::from(XY[frame * 2 + 1]) as u16);
        let y = y0.wrapping_add(i16::from(XY[frame * 2]) as u16);
        if self.aux_timer(k) == 0 {
            let offset = [0x180_u16, 0xd0][usize::from(self.game.drawing().sorts)];
            cel::CelPointers::for_cursor(cel::CelCursor::from_byte_offset(usize::from(offset)))
                .publish_extended_first(self.game);
        }
        self.set_cel_safe(
            self.current_cel_index(),
            x,
            y,
            0x26,
            (FLAGS[usize::from(self.state_g(k)) * 4 + frame] & !0x30)
                | (self.game.drawing().priority >> 8) as u8,
            2,
        );
    }

    pub fn boomerang(&mut self, k: usize) {
        const X: [i8; 8] = [0, 0, -8, 8, 8, 8, -8, -8];
        const Y: [i8; 8] = [-16, 6, 0, 0, -8, 8, -8, 8];
        if (0..=4).any(|slot| self.kind(slot) == 0x22) || self.game.scene().step != 0 {
            self.boomerang_draw(k);
            return;
        }
        if self.game.scene().frame & 7 == 0 {
            self.sfx2_pan(k, 9);
        }
        if self.aux_timer(k) == 0 {
            if self.game.hero().sword_step < 9 && self.game.hero().action_step == 0 {
                let features = self.game.settings().features;
                if self.game.hero().looks_like_bunny != 0
                    || self.game.hero().recoil != 0
                    || (self.game.hero().item_in_hand == 0 && features & 4096 != 0)
                {
                    self.boomerang_terminate(k);
                    return;
                }
                self.boomerang_draw(k);
                return;
            }
            let direction = usize::from(self.arr23(k) >> 1);
            self.set_xy(
                k,
                self.game
                    .hero()
                    .x
                    .wrapping_add(i16::from(X[direction]) as u16),
                self.game
                    .hero()
                    .y
                    .wrapping_add(8)
                    .wrapping_add(i16::from(Y[direction]) as u16),
            );
            self.set_aux_timer(k, 1);
        }
        if self.state_g(k) != 0 && self.game.scene().frame & 1 == 0 {
            self.add_sword_charge_sparkle(k);
        }
        if self.item_to_link(k) != 0 {
            if self.state_k(k) != 0 {
                self.set_state_k(k, self.state_k(k).wrapping_add(1));
            }
            let old_link_y = self.game.hero().y;
            self.set_carried_player_y(k, old_link_y);
            self.game.hero_mut().y = old_link_y.wrapping_add(8);
            let mut speed = self.project_speed_towards_player(k, self.state_h(k));
            self.boomerang_cheat(k, &mut speed);
            self.set_x_velocity(k, speed.x);
            self.set_y_velocity(k, speed.y);
            self.game.hero_mut().y = self.carried_player_y(k);
        }
        if self.y_velocity(k) != 0 {
            self.set_y_velocity(k, self.y_velocity(k).wrapping_add(self.state_k(k)));
        }
        self.move_y(k);
        if self.x_velocity(k) != 0 {
            self.set_x_velocity(k, self.x_velocity(k).wrapping_add(self.state_k(k)));
        }
        self.move_x(k);
        let hit_sprite = self.check_sprite_collision(k).is_some();
        if self.item_to_link(k) == 0 {
            if hit_sprite {
                self.set_item_to_link(k, 1);
            } else if self.check_tile_collision(k) != 0 {
                self.add_boomerang_wall_clink(k);
                self.sfx2_pan(k, if self.tile_attribute(k) == 0xf0 { 6 } else { 5 });
                self.set_item_to_link(k, 1);
            } else if self.boomerang_screen_edge(k) {
                self.set_item_to_link(k, 1);
            } else {
                let step = self.step(k).wrapping_sub(1);
                self.set_step(k, step);
                if step == 0 {
                    self.set_item_to_link(k, 1);
                } else if step < 5 {
                    self.set_state_k(k, self.state_k(k).wrapping_sub(1));
                }
            }
        } else {
            let priority = self.object_priority(k);
            let floor = self.floor(k);
            self.set_floor(k, 0);
            self.check_tile_collision(k);
            self.set_floor(k, floor);
            self.set_object_priority(k, priority);
            self.boomerang_stop_offscreen(k);
        }
        self.boomerang_draw(k);
    }
}
