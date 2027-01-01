//! What the tiles under the hero do.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn flag_moving_into_slopes_y(&mut self) {
        let state = self.game.ground().diagonal_side as u8;
        let r12 = self.game.work().slopes;
        let x = self.game.hero().x;
        let pos = self.game.ground().probes[0] as u8;
        let o = state
            .wrapping_mul(4)
            .wrapping_add(x.wrapping_sub(if r12 & 4 != 0 { 1 } else { 0 }) as u8 & 7)
            as usize;
        let mut y = (pos & 7) as i8;
        if self.game.ground().diagonal & 5 != 0 {
            let mut ym = (pos & 7) as i8;
            if self.runtime.enhanced_features0() & 4096 != 0 {
                if state & 2 != 0 {
                    ym = -ym
                } else {
                    ym = AVOID_JUDDER[o] - (8 - ym)
                }
            } else {
                if state & 2 == 0 {
                    ym = 8 - ym
                } else {
                    ym += 8
                }
                ym = AVOID_JUDDER[o] - ym
            }
            let vel = self.game.hero().step_y.cast_unsigned();
            if vel == 0 {
                return;
            }
            if (vel as i8) < 0 {
                ym = -ym
            }
            y = ym
        } else {
            y = AVOID_JUDDER[o] - y
        }
        let vel = self.game.hero().step_y.cast_unsigned();
        if (vel as i8) < 0 {
            if y <= 0 {
                return;
            }
            self.game.hero_mut().y = add_i8(self.game.hero().y, y);
            self.game.hero_mut().slides_along = 8
        } else {
            if y >= 0 {
                return;
            }
            self.game.hero_mut().y = add_i8(self.game.hero().y, y);
            self.game.hero_mut().slides_along = 4
        }
        self.game.hero_mut().slides_along =
            self.game.hero().slides_along | if r12 & 4 != 0 { 0x12 } else { 0x11 }
    }

    pub fn flag_moving_into_slopes_x(&mut self) {
        let state = self.game.ground().diagonal_side as u8;
        let r12 = self.game.work().slopes;
        let coord = self.game.hero().x;
        let mut x = (coord.wrapping_sub((state == 6) as u16) & 7) as i8;
        let probe = self.game.ground().probes[usize::from(r12 & 4 != 0)];
        let o = state.wrapping_mul(4).wrapping_add(probe as u8 & 7) as usize;
        if self.game.ground().diagonal & 5 != 0 {
            let mut xm = (coord & 7) as i8;
            if state != 4 && state != 6 {
                xm = -xm
            } else {
                xm = AVOID_JUDDER[o] - (8 - xm)
            }
            let vel = self.game.hero().step_x.cast_unsigned();
            if vel == 0 {
                return;
            }
            if (vel as i8) < 0 {
                xm = -xm
            }
            x = xm
        } else {
            x = AVOID_JUDDER[o] - x
        }
        let vel = self.game.hero().step_x.cast_unsigned();
        if (vel as i8) < 0 {
            if x <= 0 {
                return;
            }
            self.game.hero_mut().x = add_i8(self.game.hero().x, x);
            self.game.hero_mut().slides_along = 2
        } else {
            if x >= 0 {
                return;
            }
            self.game.hero_mut().x = add_i8(self.game.hero().x, x);
            self.game.hero_mut().slides_along = 1
        }
        self.game.hero_mut().slides_along =
            self.game.hero().slides_along | if state & 2 != 0 { 0x28 } else { 0x24 }
    }

    pub fn tile_detect_main_handler(&mut self, item: u8) {
        const X: [i8; 40] = [
            8, 8, 8, 8, 6, 8, -1, 22, 19, 19, 0, 19, 6, 8, -1, 22, 8, 8, 8, 8, 8, 8, 0, 15, 6, 8,
            -10, 29, 6, 8, -6, 22, 6, 8, -4, 22, -4, 22, -4, 22,
        ];
        const Y: [i8; 40] = [
            20, 20, 20, 20, 4, 28, 16, 16, 22, 22, 22, 22, 4, 24, 16, 16, 16, 16, 16, 16, 20, 20,
            23, 23, -4, 36, 16, 16, 4, 28, 16, 16, 4, 28, 16, 16, 4, 4, 28, 28,
        ];
        self.game.ground_mut().pit = 0;
        self.runtime.tile_detect_reset_state(self.game);
        let mut offset = if item == 8 {
            let a = self.game.hero().spell_frame.wrapping_sub(2);
            if a >= 8 {
                return;
            }
            [10u8, 6, 14, 2, 12, 4, 8, 0][a as usize] + 0x40
        } else {
            item.wrapping_mul(8).wrapping_add(self.game.hero().facing)
        };
        offset >>= 1;
        let mask = self.game.room().tile_mask;
        let x = add_i8(self.game.hero().x, X[offset as usize]) & mask;
        let y = add_i8(self.game.hero().y, Y[offset as usize]) & mask;
        if matches!(item, 1 | 2 | 3 | 6 | 7 | 8) {
            self.tile_behavior_handle_item_and_execute(x >> 3, y);
            return;
        }
        self.runtime.tile_detection_execute(self.game, x >> 3, y, 1);
        if item == 5 {
            return;
        }
        self.tile_detect_main_handler_post_detection();
    }

    pub(super) fn tile_detect_main_handler_post_detection(&mut self) {
        if self.game.ground().grass & 0x10 != 0 {
            let tx = self.game.hero().x as u8 & 0xf;
            let ty = self.game.hero().y.wrapping_add(8) as u8 & 0xf;
            if !(4..11).contains(&ty)
                && !(4..12).contains(&tx)
                && self.game.hero().blinks_for == 0
                && self.game.hero().recoil == 0
            {
                if self.game.scene().indoors != 0 {
                    self.runtime.dungeon_flag_room_data_quadrants(self.game);
                    self.runtime.ancilla_sfx2_near(self.game, 0x33);
                    self.game.hero_mut().gait = 0;
                    self.game.scene_mut().step = 21;
                    at::put_low(
                        self.game.room().number.to_le_bytes()[0],
                        &mut self.game.room_mut().previous,
                    );
                    at::put_low(
                        self.game.room().destinations[0],
                        &mut self.game.room_mut().number,
                    );
                    self.handle_layer_of_destination();
                } else if self.game.hero().caught_by_whirlpool == 0 {
                    self.do_sword_interaction_with_tiles_mirror()
                }
            }
        } else {
            self.game.hero_mut().caught_by_whirlpool = 0;
            if self.game.ground().grass & 1 != 0 {
                self.game.hero_mut().wades_in = 2;
                if !self.link_permission_for_slosh_sounds() && self.game.hero().recoil == 0 {
                    self.runtime.ancilla_sfx2_near(self.game, 26);
                }
                return;
            }
            if self.game.ground().shallow_water & 1 != 0 {
                self.game.hero_mut().wades_in = 1;
                if self.game.scene().indoors == 0
                    && self.game.hero().in_deep_water != 0
                    && self.game.hero().looks_like_bunny == 0
                {
                    if self.game.pack().flippers != 0 {
                        self.game.hero_mut().in_deep_water = 0;
                        self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                        self.game.hero_mut().action = 0
                    }
                } else if !self.link_permission_for_slosh_sounds() {
                    if self
                        .game
                        .quest()
                        .is_swamp(self.game.area().number.to_le_bytes()[0])
                    {
                        self.runtime.ancilla_sfx2_near(self.game, 27);
                    } else if self.game.hero().recoil == 0 {
                        self.runtime.ancilla_sfx2_near(self.game, 28);
                    }
                }
                return;
            }
            if self.game.scene().indoors == 0
                && self.game.hero().in_deep_water == 0
                && self.game.ground().deep_water & 1 != 0
            {
                self.game.hero_mut().wades_in = 1;
                if !self.link_permission_for_slosh_sounds() {
                    if self
                        .game
                        .quest()
                        .is_swamp(self.game.area().number.to_le_bytes()[0])
                    {
                        self.runtime.ancilla_sfx2_near(self.game, 27);
                    } else if self.game.hero().recoil == 0 {
                        self.runtime.ancilla_sfx2_near(self.game, 28);
                    }
                }
                return;
            }
        }
        self.game.hero_mut().wades_in = 0;
        if self.game.ground().spike_floor & 1 != 0 {
            self.game.hero_mut().can_pray = 1;
            return;
        }
        self.game.hero_mut().can_pray = 0;
        if self.game.ground().spike_floor & 0x10 != 0 {
            self.game.hero_mut().damage = 0;
            if self.game.hero().wears_cape == 0
                && !self.search_for_byrna_spark()
                && self.game.hero().blinks_for == 0
            {
                self.game.hero_mut().wants_poof = 0;
                self.game.hero_mut().bunny_for = 0;
                if self.game.hero_keeps_shape() {
                    self.game.hero_mut().is_bunny = 0;
                    self.game.hero_mut().looks_like_bunny = 0
                }
                self.game.hero_mut().damage = 8;
                self.link_cancel_dash();
                return;
            }
        }
        if self.game.ground().ice & 0x11 != 0 {
            if self.game.hero().on_ice != 0 {
                if self.game.hero().slants != 0 {
                    self.game.hero_mut().last_direction = self.game.hero().carried_direction
                }
            } else {
                let direction = self.game.hero().direction;
                if direction & 0xc != 0 {
                    self.game.set_swim_speed(SwimAxis::Vertical, 0x180)
                }
                if direction & 3 != 0 {
                    self.game.set_swim_speed(SwimAxis::Vertical, 0x180)
                }
                self.game.hero_mut().on_ice = if self.game.ground().ice & 1 != 0 {
                    1
                } else {
                    2
                };
                self.game.hero_mut().carried_direction = self.game.hero().last_direction;
                self.link_reset_swimming_state()
            }
        } else {
            if self.game.hero().action != PlayerState::Swimming as u8 {
                if self.game.hero().on_ice != 0 {
                    self.game.hero_mut().last_direction = self.game.hero().carried_direction
                }
                self.link_reset_swimming_state()
            }
            self.game.hero_mut().on_ice = 0
        }
        if self.game.ground().spikes & 0x10 != 0 && self.game.hero().blinks_for == 0 {
            self.game.hero_mut().blinks_for = 58
        }
    }

    pub fn link_permission_for_slosh_sounds(&self) -> bool {
        if self.game.hero().direction & 0xf == 0 {
            true
        } else if self.game.hero().action != PlayerState::StartDash as u8 {
            self.game.scene().frame & 0xf != 0
        } else {
            self.game.scene().frame & 7 != 0
        }
    }

    pub(super) fn tile_behavior_handle_item_and_execute(&mut self, x: u16, y: u16) {
        let tile = self
            .runtime
            .handle_item_tile_action_overworld(self.game, x, y);
        self.runtime
            .tile_detect_execute_inner(self.game, tile, 0, 1, false)
    }

    pub(super) fn handle_layer_of_destination(&mut self) {
        let plane = self.game.room().hole_plane;
        self.game.hero_mut().collision_layer = (plane >= 1) as u8;
        self.game.hero_mut().layer = (plane >= 2) as u8
    }

    pub(super) fn do_sword_interaction_with_tiles_mirror(&mut self) {
        if self.game.scene().indoors != 0 {
            if self.game.menu().is_blocked != 0 {
                return;
            }
            self.runtime.mirror_save_room_data(self.game);
            if self.game.sounds().effect_a != 60 {
                self.game.movables_mut().held[0] = 0;
                self.game.movables_mut().held[0x1] = 0
            }
        } else if self.game.scene().module != 11 {
            let world = self.game.area().number.to_le_bytes()[0] & 0x40;
            self.game.area_mut().last_world = world;
            if world != 0 {
                let y = self.game.hero().y;
                let x = self.game.hero().x;
                self.game.maps_mut().set_mark(Maps::PORTAL, (x, y));
            }
            self.game.scene_mut().step = 35;
            self.game.hero_mut().pulls_character = 0;
            self.game.hero_mut().caught_by_whirlpool = 1;
            self.game.scene_mut().substep = 0;
            self.game.hero_mut().speed_x = 0;
            self.game.hero_mut().speed_y = 0;
            self.game.hero_mut().action = PlayerState::Mirror as u8
        }
    }
}
