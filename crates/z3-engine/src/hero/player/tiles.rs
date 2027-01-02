//! What the tiles under the hero do.

use super::*;

/// The sides of a slope, in the order of the numbers of its tile.
mod slope {
    /// How many dots of a tile's side each has in the list.
    pub const DOTS: u8 = 4;
    /// Walls are below it, or to the right.
    pub const BELOW: u8 = 2;
    pub const LEFT_BELOW: u8 = 4;
    pub const RIGHT_BELOW: u8 = 6;
}

const WHOLE: i8 = TILE as i8;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn flag_moving_into_slopes_y(&mut self) {
        let state = self.game.ground().diagonal_side as u8;
        let r12 = self.game.work().slopes;
        let x = self.game.hero().x;
        let pos = self.game.ground().probes[0] as u8;
        let o = state
            .wrapping_mul(slope::DOTS)
            .wrapping_add((x.wrapping_sub(u16::from(points::at_last(r12))) & IN_TILE) as u8)
            as usize;
        let mut y = (pos & IN_TILE as u8) as i8;
        if points::at_end(self.game.ground().diagonal) {
            let mut ym = (pos & IN_TILE as u8) as i8;
            if self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0 {
                if state & slope::BELOW != 0 {
                    ym = -ym
                } else {
                    ym = AVOID_JUDDER[o] - (WHOLE - ym)
                }
            } else {
                if state & slope::BELOW == 0 {
                    ym = WHOLE - ym
                } else {
                    ym += WHOLE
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
            self.game.hero_mut().slides_along = way::UP
        } else {
            if y >= 0 {
                return;
            }
            self.game.hero_mut().y = add_i8(self.game.hero().y, y);
            self.game.hero_mut().slides_along = way::DOWN
        }
        self.game.hero_mut().slides_along = self.game.hero().slides_along
            | slant::LED_ACROSS
            | if points::at_last(r12) {
                way::LEFT
            } else {
                way::RIGHT
            }
    }

    pub fn flag_moving_into_slopes_x(&mut self) {
        let state = self.game.ground().diagonal_side as u8;
        let r12 = self.game.work().slopes;
        let coord = self.game.hero().x;
        let mut x = (coord.wrapping_sub(u16::from(state == slope::RIGHT_BELOW)) & IN_TILE) as i8;
        let probe = self.game.ground().probes[usize::from(points::at_last(r12))];
        let o = state
            .wrapping_mul(slope::DOTS)
            .wrapping_add((probe & IN_TILE) as u8) as usize;
        if points::at_end(self.game.ground().diagonal) {
            let mut xm = (coord & IN_TILE) as i8;
            if !matches!(state, slope::LEFT_BELOW | slope::RIGHT_BELOW) {
                xm = -xm
            } else {
                xm = AVOID_JUDDER[o] - (WHOLE - xm)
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
            self.game.hero_mut().slides_along = way::LEFT
        } else {
            if x >= 0 {
                return;
            }
            self.game.hero_mut().x = add_i8(self.game.hero().x, x);
            self.game.hero_mut().slides_along = way::RIGHT
        }
        self.game.hero_mut().slides_along = self.game.hero().slides_along
            | slant::LED_DOWN
            | if state & slope::BELOW != 0 {
                way::UP
            } else {
                way::DOWN
            }
    }

    pub fn tile_detect_main_handler(&mut self, item: u8) {
        /// Four places for each of `looks`, by where the hero looks, and four more at a slant
        /// for the spin.
        const PLACES: usize = (looks::SPINS as usize + 2) * towards::COUNT;
        /// The first picture of a spin that has a place, and the place of each.
        const FIRST_SPIN: u8 = 2;
        const SPIN: [usize; 8] = [5, 3, 7, 1, 6, 2, 4, 0];
        const X: [i8; PLACES] = [
            8, 8, 8, 8, 6, 8, -1, 22, 19, 19, 0, 19, 6, 8, -1, 22, 8, 8, 8, 8, 8, 8, 0, 15, 6, 8,
            -10, 29, 6, 8, -6, 22, 6, 8, -4, 22, -4, 22, -4, 22,
        ];
        const Y: [i8; PLACES] = [
            20, 20, 20, 20, 4, 28, 16, 16, 22, 22, 22, 22, 4, 24, 16, 16, 16, 16, 16, 16, 20, 20,
            23, 23, -4, 36, 16, 16, 4, 28, 16, 16, 4, 28, 16, 16, 4, 4, 28, 28,
        ];
        self.game.ground_mut().pit = 0;
        self.runtime.tile_detect_reset_state(self.game);
        let offset = if item == looks::SPINS {
            let step = self.game.hero().spell_frame.wrapping_sub(FIRST_SPIN);
            let Some(&place) = SPIN.get(usize::from(step)) else {
                return;
            };
            usize::from(looks::SPINS) * towards::COUNT + place
        } else {
            usize::from(item) * towards::COUNT + usize::from(self.game.hero().facing >> 1)
        };
        let mask = self.game.room().tile_mask;
        let x = add_i8(self.game.hero().x, X[offset]) & mask;
        let y = add_i8(self.game.hero().y, Y[offset]) & mask;
        if matches!(
            item,
            looks::TOOL | looks::SHOVEL | looks::HAMMER | looks::SWORD | looks::RUNS | looks::SPINS
        ) {
            self.tile_behavior_handle_item_and_execute(x / TILE, y);
            return;
        }
        self.runtime
            .tile_detection_execute(self.game, x / TILE, y, 1);
        if item == looks::LANDS {
            return;
        }
        self.tile_detect_main_handler_post_detection();
    }

    pub(super) fn tile_detect_main_handler_post_detection(&mut self) {
        /// A hole in the ground pulls only one who is near its middle.
        const SQUARE: u16 = 2 * TILE - 1;
        const NEAR_DOWN: core::ops::Range<u16> = 4..11;
        const NEAR_ACROSS: core::ops::Range<u16> = 4..12;
        if points::second(self.game.ground().grass) & 1 != 0 {
            let tx = self.game.hero().x & SQUARE;
            let ty = self.game.hero().y.wrapping_add(TILE) & SQUARE;
            if !NEAR_DOWN.contains(&ty)
                && !NEAR_ACROSS.contains(&tx)
                && self.game.hero().blinks_for == 0
                && self.game.hero().recoil == 0
            {
                if self.game.scene().indoors != 0 {
                    self.runtime.dungeon_flag_room_data_quadrants(self.game);
                    self.runtime.ancilla_sfx2_near(self.game, act::MIRROR);
                    self.game.hero_mut().gait = 0;
                    self.game.scene_mut().step = busy::WARPS;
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
                    self.runtime.ancilla_sfx2_near(self.game, act::IN_GRASS);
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
                        self.game.hero_mut().action = doing::STANDS
                    }
                } else if !self.link_permission_for_slosh_sounds() {
                    if self
                        .game
                        .quest()
                        .is_swamp(self.game.area().number.to_le_bytes()[0])
                    {
                        self.runtime.ancilla_sfx2_near(self.game, act::IN_SWAMP);
                    } else if self.game.hero().recoil == 0 {
                        self.runtime.ancilla_sfx2_near(self.game, act::IN_WATER);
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
                        self.runtime.ancilla_sfx2_near(self.game, act::IN_SWAMP);
                    } else if self.game.hero().recoil == 0 {
                        self.runtime.ancilla_sfx2_near(self.game, act::IN_WATER);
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
        if points::second(self.game.ground().spike_floor) & 1 != 0 {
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
                self.game.hero_mut().damage = HEART;
                self.link_cancel_dash();
                return;
            }
        }
        if points::either(self.game.ground().ice) & 1 != 0 {
            if self.game.hero().on_ice != 0 {
                if self.game.hero().slants != 0 {
                    self.game.hero_mut().last_direction = self.game.hero().carried_direction
                }
            } else {
                let direction = self.game.hero().direction;
                if direction & way::DOWN_OR_UP != 0 {
                    self.game.set_swim_speed(SwimAxis::Vertical, SWIM_FULL)
                }
                if direction & way::ACROSS != 0 {
                    self.game.set_swim_speed(SwimAxis::Vertical, SWIM_FULL)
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
            if self.game.hero().action != doing::SWIMS {
                if self.game.hero().on_ice != 0 {
                    self.game.hero_mut().last_direction = self.game.hero().carried_direction
                }
                self.link_reset_swimming_state()
            }
            self.game.hero_mut().on_ice = 0
        }
        if points::second(self.game.ground().spikes) & 1 != 0 && self.game.hero().blinks_for == 0 {
            self.game.hero_mut().blinks_for = SAFE_FOR
        }
    }

    pub fn link_permission_for_slosh_sounds(&self) -> bool {
        const WALKS: u8 = 16;
        const RUNS: u8 = 8;
        if self.game.hero().direction & way::ALL == 0 {
            true
        } else if self.game.hero().action != doing::RUNS {
            !self.game.scene().frame.is_multiple_of(WALKS)
        } else {
            !self.game.scene().frame.is_multiple_of(RUNS)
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
            if self.game.sounds().effect_a != act::REFUSED {
                self.game.movables_mut().held[0] = 0;
                self.game.movables_mut().held[0x1] = 0
            }
        } else if self.game.scene().module != scene::SPECIAL_OUTDOORS {
            let world = (self.game.area().number & OTHER_WORLD) as u8;
            self.game.area_mut().last_world = world;
            if world != 0 {
                let y = self.game.hero().y;
                let x = self.game.hero().x;
                self.game.maps_mut().set_mark(Maps::PORTAL, (x, y));
            }
            self.game.scene_mut().step = outdoors::CHANGES_WORLDS;
            self.game.hero_mut().pulls_character = 0;
            self.game.hero_mut().caught_by_whirlpool = 1;
            self.game.scene_mut().substep = 0;
            self.game.hero_mut().speed_x = 0;
            self.game.hero_mut().speed_y = 0;
            self.game.hero_mut().action = doing::CHANGES_WORLDS
        }
    }
}
