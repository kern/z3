//! Walls, doors, slopes and blocks in the way.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_handle_diagonal_collision(&mut self) {
        if self.check_if_room_needs_double_layer_check() {
            self.player_limit_directions_inner();
            self.create_velocity_from_moving_background()
        }
        self.game.hero_mut().direction &= 0xf;
        self.player_limit_directions_inner()
    }
    pub fn player_limit_directions_inner(&mut self) {
        const MASK: [u8; 4] = [7, 0xb, 0xd, 0xe];
        self.game.hero_mut().open_ways_a = 0xf;
        self.game.hero_mut().open_ways_b = 0xf;
        self.game.hero_mut().slants = 0;
        let mut dir = self.game.hero().direction;
        if dir & 0xc != 0 {
            self.game.hero_mut().slants = self.game.hero().slants.wrapping_add(1);
            let toward = if dir & 8 != 0 { 0 } else { 1 };
            self.game.hero_mut().moves_towards = toward;
            self.runtime
                .tile_detect_movement_vertical_slopes(self.game, toward);
            let r14 = self.game.work().walls;
            if r14 & 0x30 != 0
                && self.game.ground().door_side & 2 == 0
                && (((r14 & 0x30) >> 4) as u8 & dir) == 0
                && dir & 3 != 0
            {
                self.game.hero_mut().open_ways_a = MASK[if dir & 2 != 0 { 2 } else { 3 }]
            } else {
                // Whoever is thrown back keeps to the slope.
                let thrown = self.game.room().collision == 0
                    && self.game.hero().recoil != 0
                    && self.game.work().slopes & 3 != 0;
                if thrown || r14 & 3 != 0 {
                    if !thrown {
                        self.game.hero_mut().slides_along = 0;
                        if self.game.hero().on_ice != 0
                            && self.game.ground().spikes & 3 == 0
                            && dir & 3 != 0
                        {
                            self.game.clear_blocked_swim_axis(SwimAxis::Vertical);
                        }
                    }
                    self.game.hero_mut().bumps = 1;
                    self.game.hero_mut().open_ways_a = MASK[toward as usize]
                }
            }
            if dir & 3 != 0 {
                self.game.hero_mut().slants = self.game.hero().slants.wrapping_add(1);
                let toward = if dir & 2 != 0 { 2 } else { 3 };
                self.game.hero_mut().moves_towards = toward;
                self.runtime
                    .tile_detect_movement_horizontal_slopes(self.game, toward);
                let r14 = self.game.work().walls;
                if r14 & 0x30 != 0
                    && self.game.ground().door_side & 2 != 0
                    && (((r14 & 0x30) >> 2) as u8 & dir) == 0
                    && dir & 0xc != 0
                {
                    self.game.hero_mut().open_ways_b = MASK[if dir & 8 != 0 { 0 } else { 1 }]
                } else {
                    // Whoever is thrown back keeps to the slope.
                    let thrown = self.game.room().collision == 0
                        && self.game.hero().recoil != 0
                        && self.game.work().slopes & 3 != 0;
                    if thrown || r14 & 3 != 0 {
                        if !thrown {
                            self.game.hero_mut().slides_along = 0;
                            if self.game.hero().on_ice != 0
                                && self.game.ground().spikes & 3 == 0
                                && dir & 0xc != 0
                            {
                                self.game.clear_blocked_swim_axis(SwimAxis::Horizontal);
                            }
                        }
                        self.game.hero_mut().bumps = 1;
                        self.game.hero_mut().open_ways_b = MASK[toward as usize]
                    }
                }
                dir &= self.game.hero().open_ways_a & self.game.hero().open_ways_b;
                self.game.hero_mut().direction = dir
            }
        }
        dir = self.game.hero().direction;
        let diag = self.game.hero().slides_along;
        if dir & 0xf != 0 && diag & 0xf != 0 {
            self.game.hero_mut().direction = diag & 0xf
        }
        if self.game.hero().slants == 2 {
            self.game.hero_mut().slants = if self.game.hero().facing & 4 != 0 {
                2
            } else {
                1
            }
        } else {
            self.game.hero_mut().slants = 0
        }
    }
    pub fn check_if_room_needs_double_layer_check(&mut self) -> bool {
        let c = self.game.room().collision;
        if c == 0 || c == 4 {
            return false;
        }
        if c >= 2 {
            self.game.hero_mut().y = self.game.hero().y.wrapping_add(
                self.game
                    .camera()
                    .front_y
                    .wrapping_sub(self.game.camera().back_y),
            );
            self.game.hero_mut().ride_start_y = self.game.hero().y;
            self.game.hero_mut().x = self.game.hero().x.wrapping_add(
                self.game
                    .camera()
                    .front_x
                    .wrapping_sub(self.game.camera().back_x),
            );
            self.game.hero_mut().ride_start_x = self.game.hero().x
        }
        self.game.hero_mut().layer = 1;
        true
    }

    pub fn flag67_with_directions(&mut self) {
        let mut direction = 0;
        let y = self.game.hero().speed_y.cast_unsigned();
        if y != 0 {
            direction |= if (y as i8) < 0 { 8 } else { 4 }
        }
        let x = self.game.hero().speed_x.cast_unsigned();
        if x != 0 {
            direction |= if (x as i8) < 0 { 2 } else { 1 }
        }
        self.game.hero_mut().direction = direction
    }
    pub fn link_handle_cardinal_collision(&mut self) {
        self.game.ground_mut().diagonal_side = 0;
        self.game.ground_mut().diagonal = 0;

        let can_check_second_layer = if self.game.hero().slides_along & 0x30 != 0 {
            true
        } else {
            self.link_handle_diagonal_kickback();
            self.game.hero().stuck_on_slant == 0
        };
        if can_check_second_layer && self.check_if_room_needs_double_layer_check() {
            let collision = self.game.room().collision;
            let vertical_first = if collision < 2 || collision == 3 {
                true
            } else {
                self.game.hero_mut().tile_layers = 2;
                self.runtime.player_tile_detect_nearby(self.game);
                let nearby = self.game.work().walls as u8;
                self.game.ground_mut().nearby = nearby;
                if nearby == 0 {
                    true
                } else {
                    self.game.hero_mut().step_y = self
                        .game
                        .hero()
                        .step_y
                        .cast_unsigned()
                        .wrapping_add(self.game.room().floor_speed_y.to_le_bytes()[0])
                        .cast_signed();
                    self.game.hero_mut().step_x = self
                        .game
                        .hero()
                        .step_x
                        .cast_unsigned()
                        .wrapping_add(self.game.room().floor_speed_x.to_le_bytes()[0])
                        .cast_signed();
                    match self.game.work().walls as u8 {
                        12 | 3 => true,
                        10 | 5 => false,
                        a if a & 0xc == 0 && a & 3 == 0 => true,
                        _ if self.game.hero().step_y != 0 => false,
                        _ if self.game.hero().step_x == 0 => true,
                        _ => (self.game.room().floor_speed_y.to_le_bytes()[0] as i8) < 0,
                    }
                }
            };
            if vertical_first {
                self.run_slope_collision_checks_vertical_first()
            } else {
                self.run_slope_collision_checks_horizontal_first()
            }
            self.create_velocity_from_moving_background();
        }

        match self.game.room().collision {
            2 => {
                self.runtime.player_tile_detect_nearby(self.game);
                if (self.game.work().walls as u8) | self.game.ground().nearby == 0xf {
                    if self.game.hero().blinks_for == 0 {
                        self.game.hero_mut().blinks_for = 58
                    }
                    if self.game.hero().direction == 0 {
                        if self.game.room().floor_speed_y.to_le_bytes()[0] != 0 {
                            self.game.hero_mut().step_y = 0u8
                                .wrapping_sub(self.game.hero().step_y.cast_unsigned())
                                .cast_signed()
                        }
                        if self.game.room().floor_speed_x.to_le_bytes()[0] != 0 {
                            self.game.hero_mut().step_x = 0u8
                                .wrapping_sub(self.game.hero().step_x.cast_unsigned())
                                .cast_signed()
                        }
                    }
                }
                self.game.hero_mut().tile_layers = 1;
                self.run_slope_collision_checks_vertical_first()
            }
            3 => {
                self.game.hero_mut().tile_layers = 1;
                self.run_slope_collision_checks_horizontal_first()
            }
            4 => {
                self.game.hero_mut().tile_layers = 1;
                self.run_slope_collision_checks_vertical_first()
            }
            _ if self.game.hero().step_x | self.game.hero().step_y != 0 => {
                self.game.hero_mut().tile_layers = 1;
                self.run_slope_collision_checks_vertical_first()
            }
            _ => {
                let state = self.game.hero().action;
                if !matches!(state, 19 | 8 | 9 | 10 | 3) {
                    self.runtime.player_tile_detect_nearby(self.game);
                    if self.game.ground().pit & 0xf != 0 {
                        self.game.hero_mut().action = PlayerState::FallingIntoHole as u8;
                        if self.game.hero().is_running == 0 {
                            self.game.hero_mut().gait = 4
                        }
                    }
                }
            }
        }

        self.tile_detect_main_handler(0);
        if self.game.hero().slants != 0 {
            self.game.hero_mut().slides_along = 0
        }
        if self.game.hero().action != 11 {
            let vel = self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.hero().safe_y_low as u16) as u8;
            self.game.hero_mut().step_y = vel.cast_signed();
            if vel != 0 {
                self.game.hero_mut().direction =
                    (self.game.hero().direction & 3) | if (vel as i8) < 0 { 8 } else { 4 }
            }
        }
        let vel = self
            .game
            .hero()
            .x
            .wrapping_sub(self.game.hero().safe_x_low as u16) as u8;
        self.game.hero_mut().step_x = vel.cast_signed();
        if vel != 0 {
            self.game.hero_mut().direction =
                (self.game.hero().direction & 0xc) | if (vel as i8) < 0 { 2 } else { 1 }
        }

        if self.game.scene().indoors == 0
            || self.game.room().collision != 4
            || self.game.hero().action != PlayerState::Swimming as u8
        {
            return;
        }
        let floor_y = self.game.room().floor_speed_y.to_le_bytes()[0];
        if floor_y != 0
            && self
                .game
                .hero()
                .step_y
                .cast_unsigned()
                .wrapping_sub(floor_y)
                == 0
        {
            let mask = if (floor_y as i8) < 0 { !8 } else { !4 };
            self.game.hero_mut().direction &= mask
        }
        let floor_x = self.game.room().floor_speed_x.to_le_bytes()[0];
        if floor_x != 0
            && self
                .game
                .hero()
                .step_x
                .cast_unsigned()
                .wrapping_sub(floor_x)
                == 0
        {
            let mask = if (floor_x as i8) < 0 { !2 } else { !1 };
            self.game.hero_mut().direction &= mask
        }
    }

    pub fn run_slope_collision_checks_vertical_first(&mut self) {
        if self.game.hero().slides_along & 0x20 == 0 {
            self.start_movement_collision_checks_y()
        }
        if self.game.hero().slides_along & 0x10 == 0 {
            self.start_movement_collision_checks_x()
        }
    }

    pub fn run_slope_collision_checks_horizontal_first(&mut self) {
        if self.game.hero().slides_along & 0x10 == 0 {
            self.start_movement_collision_checks_x()
        }
        if self.game.hero().slides_along & 0x20 == 0 {
            self.start_movement_collision_checks_y()
        }
    }

    pub(super) fn start_movement_collision_checks_y(&mut self) {
        let vel = self.game.hero().step_y.cast_unsigned();
        if vel == 0 {
            return;
        }
        let direction = if self.game.hero().in_doorway == 1 {
            if self.game.hero().y_low() < 0x80 {
                0
            } else {
                1
            }
        } else if (vel as i8) < 0 {
            0
        } else {
            1
        };
        self.game.hero_mut().moves_towards = direction;
        self.runtime.tile_detect_movement_y(self.game, direction);
        if self.game.scene().indoors != 0 {
            self.start_movement_collision_checks_y_handle_indoors()
        } else {
            self.start_movement_collision_checks_y_handle_outdoors()
        }
    }

    pub(super) fn start_movement_collision_checks_x(&mut self) {
        let vel = self.game.hero().step_x.cast_unsigned();
        if vel == 0 {
            return;
        }
        let direction = if self.game.hero().in_doorway == 2 {
            if self.game.hero().x_low() < 0x80 {
                2
            } else {
                3
            }
        } else if (vel as i8) < 0 {
            2
        } else {
            3
        };
        self.game.hero_mut().moves_towards = direction;
        self.runtime.tile_detect_movement_x(self.game, direction);
        if self.game.scene().indoors != 0 {
            self.start_movement_collision_checks_x_handle_indoors()
        } else {
            self.start_movement_collision_checks_x_handle_outdoors()
        }
    }

    pub(super) fn start_movement_collision_checks_y_handle_indoors(&mut self) {
        let mut r14 = self.game.work().walls;
        if (self.game.hero().carries as i8) < 0 || self.game.hero().knocked_back_for != 0 {
            r14 |= r14 >> 4;
            self.game.work_mut().walls = r14
        } else {
            if self.game.hero().in_doorway == 2 {
                if self.game.hero().slants == 0 {
                    if self.game.room().collision != 3 || self.game.hero().layer == 0 {
                        self.link_add_in_velocity_y();
                        self.change_axis_of_perpendicular_door_movement_y();
                        return;
                    }
                    self.finish_indoor_collision_y();
                    return;
                } else if self.game.ground().door_side != 0 {
                    self.link_add_in_velocity_y();
                    self.clear_door_axis_state();
                    self.finish_indoor_collision_y();
                    return;
                }
            }
            r14 = self.game.work().walls;
            if r14 & 0x70 != 0 {
                if r14 >> 8 & 7 != 0 {
                    self.game.hero_mut().forced_direction =
                        if (self.game.hero().step_y) < 0 { 8 } else { 4 }
                }
                self.game.hero_mut().in_doorway = 1;
                self.game.hero_mut().on_conveyor_belt = 0;
                if r14 & 0x70 != 0x70 {
                    if r14 & 5 != 0 {
                        self.game.hero_mut().slides_along = 0;
                        self.link_add_in_velocity_y_falling();
                        self.calculate_snap_scratch_y();
                        self.game.hero_mut().in_doorway = 0;
                        if r14 & 0x20 != 0 && r14 & 1 == 0 && self.game.hero().x & 7 == 1 {
                            self.game.hero_mut().x = self.game.hero().x & !7
                        }
                        if self.game.hero().tile_layers & 2 == 0 {
                            self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !2
                        }
                        return;
                    }
                    if r14 & 0x20 == 0 {
                        self.clear_door_axis_state();
                    } else {
                        if self.game.hero().tile_layers & 2 == 0 {
                            self.game.hero_mut().keeps_facing &= !2
                        }
                        return;
                    }
                } else {
                    if self.game.hero().tile_layers & 2 == 0 {
                        self.game.hero_mut().keeps_facing &= !2
                    }
                    return;
                }
            }
        }
        if self.game.hero().tile_layers & 2 == 0 {
            self.game.hero_mut().in_doorway = 0;
            self.clear_door_axis_state()
        }
        self.finish_indoor_collision_y()
    }

    pub(super) fn clear_door_axis_state(&mut self) {
        if self.game.hero().tile_layers & 2 == 0 {
            self.game.hero_mut().keeps_facing &= !2;
            self.game.room_mut().turns_around = 0;
            self.game.hero_mut().forced_direction = 0
        }
    }

    pub(super) fn finish_indoor_collision_y(&mut self) {
        let r14 = self.game.work().walls;
        if r14 & 7 == 0 && self.game.work().slopes & 5 != 0 {
            self.game.hero_mut().on_conveyor_belt = 0;
            self.flag_moving_into_slopes_y();
            if self.game.hero().slides_along & 0xf != 0 {
                return;
            }
        }
        self.game.hero_mut().slides_along = 0;
        if self.game.ground().lock_or_grave & 0x20 != 0 {
            let bak = self.game.work().walls;
            let tile = self.game.ground().kind;
            self.runtime.open_chest_for_item(self.game, tile);
            self.game.ground_mut().kind = 0;
            self.game.work_mut().walls = bak
        }
        self.handle_indoor_floor_markers();
        let mut hopped = false;
        if self.game.ground().ledge_across & 7 == 7 && self.run_ledge_hop_timer() {
            self.link_cancel_dash();
            at::count(&mut self.game.hero_mut().changes_layer);
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().recoil = 2;
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            hopped = true;
        } else if self.game.ground().deep_water & 7 == 7 && self.game.hero().in_deep_water == 0 {
            self.link_cancel_dash();
            if self.game.display().blend_layers == 0 {
                self.dungeon_handle_layer_change()
            } else {
                self.enter_deep_water();
                self.runtime.ancilla_sfx2_near(self.game, 0x20);
            }
            hopped = true;
        } else if self.game.ground().plain & 2 != 0 && self.game.hero().in_deep_water != 0 {
            if self.game.hero().recoil != 0 {
                self.game.work_mut().walls = 7
            } else {
                self.link_cancel_dash();
                self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                self.game.hero_mut().in_deep_water = 0;
                if self.runtime.ancilla_add_splash(self.game, 0x15, 0) {
                    self.game.hero_mut().in_deep_water = 1;
                    self.game.work_mut().walls = 7
                } else {
                    self.game.hero_mut().untouchable = 1;
                    self.link_hop_in_or_out_of_water_y()
                }
            }
        }
        if hopped {
            self.game.hero_mut().untouchable = 1;
            self.link_hop_in_or_out_of_water_y()
        }
        if self.handle_stairs_and_pits_y() {
            return;
        }
        self.handle_spikes_and_push_y()
    }

    pub(super) fn start_movement_collision_checks_x_handle_indoors(&mut self) {
        let mut r14 = self.game.work().walls;
        if (self.game.hero().carries as i8) < 0 || self.game.hero().knocked_back_for != 0 {
            r14 |= r14 >> 4;
            self.game.work_mut().walls = r14
        } else {
            if self.game.hero().slants == 0 {
                self.game.hero_mut().gait_change = 0
            }
            if self.game.hero().in_doorway == 1 && self.game.hero().slants == 0 {
                if self.game.room().collision != 3 || self.game.hero().layer == 0 {
                    self.snap_on_x();
                    let speed = self.change_axis_of_perpendicular_door_movement_x();
                    self.runtime.handle_nudging_in_a_door(self.game, speed);
                    return;
                }
                self.finish_indoor_collision_x();
                return;
            }
            r14 = self.game.work().walls;
            if r14 & 0x70 != 0 {
                if r14 >> 8 & 7 != 0 {
                    self.game.hero_mut().forced_direction =
                        if (self.game.hero().step_x) < 0 { 2 } else { 1 }
                }
                self.game.hero_mut().in_doorway = 2;
                self.game.hero_mut().on_conveyor_belt = 0;
                if r14 & 0x70 != 0x70 && r14 & 7 != 0 {
                    self.game.hero_mut().slides_along = 0;
                    self.game.hero_mut().in_doorway = 0;
                    self.snap_on_x();
                    self.calculate_snap_scratch_x();
                    return;
                }
                if self.game.hero().tile_layers & 2 == 0 {
                    self.game.hero_mut().keeps_facing &= !2
                }
                return;
            }
        }
        if self.game.hero().tile_layers & 2 == 0 {
            self.game.hero_mut().in_doorway = 0;
            self.clear_door_axis_state()
        }
        self.finish_indoor_collision_x()
    }

    pub(super) fn finish_indoor_collision_x(&mut self) {
        if self.game.work().walls & 2 == 0 && self.game.work().slopes & 5 != 0 {
            self.game.hero_mut().on_conveyor_belt = 0;
            self.flag_moving_into_slopes_x();
            if self.game.hero().slides_along & 0xf != 0 {
                return;
            }
        }
        self.game.hero_mut().slides_along = 0;
        self.handle_indoor_floor_markers();
        let mut hopped = false;
        if self.game.ground().ledge_up & 7 == 7 && self.run_ledge_hop_timer() {
            self.link_cancel_dash();
            at::count(&mut self.game.hero_mut().changes_layer);
            self.game.hero_mut().recoil = 2;
            hopped = true;
        } else if self.game.ground().deep_water & 7 == 7
            && self.game.hero().in_deep_water == 0
            && self.game.hero().action != PlayerState::RecoilOther as u8
        {
            self.game.hero_mut().y =
                u16::from_le_bytes([self.game.hero().safe_y_low, self.game.hero().safe_y_high]);
            self.game.hero_mut().x =
                u16::from_le_bytes([self.game.hero().safe_x_low, self.game.hero().safe_x_high]);
            self.link_cancel_dash();
            if self.game.display().blend_layers == 0 {
                self.dungeon_handle_layer_change()
            } else {
                self.enter_deep_water()
            }
            hopped = true;
        } else if self.game.ground().plain & 7 == 7 && self.game.hero().in_deep_water != 0 {
            if self.game.hero().recoil != 0 {
                self.game.work_mut().walls = 7
            } else {
                self.link_cancel_dash();
                self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                self.game.hero_mut().in_deep_water = 0;
                self.runtime.ancilla_add_splash(self.game, 0x15, 0);
                self.game.hero_mut().untouchable = 1;
                self.link_hop_in_or_out_of_water_x()
            }
        }
        if hopped {
            self.game.hero_mut().untouchable = 1;
            self.link_hop_in_or_out_of_water_x();
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
        }
        if self.handle_pit() {
            return;
        }
        self.game.hero_mut().pit_state = 0;
        self.handle_spikes_and_push_x()
    }

    pub(super) fn handle_indoor_floor_markers(&mut self) {
        let r14 = self.game.work().walls;
        if self.game.hero().layer == 0 {
            if self.game.ground().water_stairs & 7 != 0 {
                self.game.hero_mut().move_checks = self.game.hero().move_checks | 1
            } else if self.game.ground().spikes & 7 == 0 && r14 & 2 == 0 {
                self.game.hero_mut().move_checks = self.game.hero().move_checks & !1
            }
        } else if self.game.ground().moving_floor & 7 != 0 {
            self.game.hero_mut().move_checks = self.game.hero().move_checks | 2
        } else {
            self.game.hero_mut().move_checks = self.game.hero().move_checks & !2
        }
        let misc = self.game.ground().misc;
        if misc & 0x2200 != 0 {
            const DX: [u16; 4] = [8, 8, 0, 15];
            const DY: [u16; 4] = [8, 24, 16, 16];
            let direction = self.game.hero().moves_towards as usize;
            self.game.add_amount(Amount::Money, 5);
            let y = self
                .game
                .hero()
                .y
                .wrapping_add(DY[direction])
                .wrapping_sub(if misc & 0x2000 != 0 { 8 } else { 0 });
            let x = self.game.hero().x.wrapping_add(DX[direction]);
            self.runtime.dungeon_delete_rupee_tile(self.game, x, y);
            self.runtime.ancilla_sfx3_near(self.game, 10)
        }
        let var4 = self.game.ground().conveyor;
        if var4 & 0x22 != 0 {
            self.game.hero_mut().on_conveyor_belt = if var4 & 0x20 != 0 { 2 } else { 1 }
        } else if var4 & 0x2200 != 0 {
            self.game.hero_mut().on_conveyor_belt = if var4 & 0x2000 != 0 { 4 } else { 3 }
        } else if self.game.ground().spikes & 7 == 0 && r14 & 2 == 0 {
            self.game.hero_mut().on_conveyor_belt = 0
        }
    }

    pub(super) fn handle_stairs_and_pits_y(&mut self) -> bool {
        if self.game.ground().stairs & 7 == 7 {
            if self.game.hero().knocked_back_for != 0 {
                self.game.work_mut().walls =
                    (self.game.work().walls & !0xff) | u16::from(self.game.ground().stairs & 7);
                self.handle_pushing_bonking_snaps_y();
                return true;
            }
            let stairs = self.game.get_u16(at::TILEDETECT_INROOM_STAIRCASE);
            if stairs & 0x77 != 0 {
                self.game.scene_mut().step = if stairs & 0x70 != 0 { 16 } else { 8 };
                self.game.scene_mut().module = 7;
                self.link_cancel_dash()
            } else if self.runtime.enhanced_features0() & 4 != 0 {
                self.link_cancel_dash()
            }
            if self.game.hero().moves_towards & 2 == 0 {
                self.game.hero_mut().gait = 2;
                self.game.hero_mut().gait_change = 1;
                return true;
            }
        }
        if self.game.hero().gait == 2 {
            self.game.hero_mut().gait = if self.game.hero().is_running != 0 {
                16
            } else {
                0
            }
        }
        if self.game.hero().gait_change == 1 {
            self.game.hero_mut().gait_change = 2
        }
        self.handle_pit()
    }

    pub(super) fn handle_pit(&mut self) -> bool {
        if self.game.ground().pit & 5 != 0 && self.game.work().walls & 2 == 0 {
            if !matches!(self.game.hero().action, 5 | 2) {
                self.game.hero_mut().fall_delay = 9;
                self.game.hero_mut().fall_step = 0;
                self.game.hero_mut().pit_state = 1;
                self.game.hero_mut().action = PlayerState::FallingIntoHole as u8
            }
            true
        } else {
            false
        }
    }

    pub(super) fn start_movement_collision_checks_y_handle_outdoors(&mut self) {
        if self.game.hero().gait == 2 {
            self.game.hero_mut().gait = if self.game.hero().is_running != 0 {
                16
            } else {
                0
            }
        }
        if self.handle_pit() {
            return;
        }
        self.game.hero_mut().lift_kind = if self.game.ground().readable & 2 != 0 {
            self.game.hero().found_lift_kind >> 1
        } else {
            0
        };
        if self.game.ground().deep_water & 2 != 0
            && self.game.hero().in_deep_water == 0
            && self.game.hero().recoil == 0
        {
            self.link_reset_sword_and_item_usage();
            self.link_cancel_dash();
            self.enter_deep_water();
            if self.game.hero().wades_in == 1 {
                self.link_force_unequip_cape_quietly();
                if self.game.pack().flippers != 0 {
                    if self.game.hero().looks_like_bunny == 0 {
                        self.game.hero_mut().action = PlayerState::Swimming as u8
                    }
                } else {
                    self.outdoor_water_recoil_y()
                }
            } else {
                self.outdoor_water_recoil_y()
            }
        }
        if self.game.hero().in_deep_water != 0 {
            if self.game.ground().ledge_across & 7 != 0 {
                self.game.work_mut().walls = u16::from(self.game.ground().ledge_across & 7);
                self.handle_pushing_bonking_snaps_y();
                return;
            }
            if self.game.ground().stairs & 7 == 7 || self.game.ground().plain & 7 == 7 {
                self.link_cancel_dash();
                self.game.hero_mut().in_deep_water = 0;
                if self.game.hero().recoil == 0 {
                    self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                    self.game.hero_mut().untouchable = 1;
                    self.runtime.ancilla_add_splash(self.game, 0x15, 0);
                    self.link_hop_in_or_out_of_water_y();
                    return;
                }
            }
        }
        if self.game.ground().ledge_up & 2 != 0 || self.game.ground().ledge_corner & 0x22 != 0 {
            self.game.work_mut().walls = 7;
            self.handle_pushing_bonking_snaps_y();
            return;
        }
        if self.game.ground().ledge_across & 0x70 != 0 && self.run_ledge_hop_timer() {
            self.link_cancel_dash();
            self.game.hero_mut().untouchable = 1;
            self.game.camera_mut().follows_height = 1;
            self.game.hero_mut().action = 11;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().jump_z = 0xffff;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            let z = if self.game.hero().in_deep_water != 0 {
                14
            } else {
                20
            };
            self.game.hero_mut().jump_speed_z = z;
            self.game.hero_mut().jump_speed_z_first = z;
            self.game.hero_mut().recoil = if self.game.hero().in_deep_water != 0 {
                4
            } else {
                2
            };
            return;
        }
        if self.game.ground().ledge_across & 7 != 0 && self.run_ledge_hop_timer() {
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.game.hero_mut().untouchable = 1;
            self.link_cancel_dash();
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            self.link_find_valid_landing_tile_north();
            return;
        }
        if self.game.hero().in_deep_water == 0 {
            let down_ledge = self.game.ground().ledge_down_side;
            if down_ledge & 7 != 0 && self.game.ground().ledge_across & 0x77 == 0 {
                let mask = if self.game.ground().number == 0x2f {
                    4
                } else {
                    1
                };
                if down_ledge & mask != 0 && self.run_ledge_hop_timer() {
                    self.link_cancel_dash();
                    self.game.hero_mut().speed_x = if down_ledge & 4 != 0 { 16 } else { -16 };
                    self.game.hero_mut().untouchable = 1;
                    self.game.hero_mut().pushes = 0;
                    self.game.hero_mut().gait = 0;
                    self.game.camera_mut().follows_height = 1;
                    self.game.hero_mut().recoil = 2;
                    self.game.hero_mut().jump_speed_z = 20;
                    self.game.hero_mut().jump_speed_z_first = 20;
                    self.game.hero_mut().jump_z |= 0xff;
                    self.game.hero_mut().knocked_back_for = 0;
                    self.game.hero_mut().action = PlayerState::JumpOffLedgeDiag as u8;
                    return;
                }
            }
            if self.game.ground().ledge_up & 0x70 != 0
                && self.game.ground().ledge_across & 0x77 == 0
                && self.run_ledge_hop_timer()
            {
                self.link_cancel_dash();
                self.runtime.ancilla_sfx2_near(self.game, 0x20);
                self.game.hero_mut().moves_towards = if self.game.ground().ledge_up & 0x40 != 0 {
                    3
                } else {
                    2
                };
                self.game.hero_mut().untouchable = 1;
                self.game.hero_mut().pushes = 0;
                self.game.hero_mut().gait = 0;
                self.link_find_valid_landing_tile_diagonal_north();
                return;
            }
        }
        if self.game.ground().stairs & 7 == 7 {
            if self.game.hero().knocked_back_for != 0 {
                self.game.work_mut().walls = u16::from(self.game.ground().stairs & 7);
                self.handle_pushing_bonking_snaps_y();
                return;
            } else if self.game.hero().moves_towards & 2 == 0 {
                self.game.hero_mut().gait = 2;
                self.game.hero_mut().gait_change = 1;
                return;
            }
        }
        if self.game.hero().gait == 2 {
            self.game.hero_mut().gait = if self.game.hero().is_running != 0 {
                16
            } else {
                0
            }
        }
        if self.game.hero().gait_change == 1 {
            self.game.hero_mut().gait_change = 2
        }
        if self.game.work().walls & 7 == 0 && self.game.work().slopes & 5 != 0 {
            self.flag_moving_into_slopes_y();
            if self.game.hero().slides_along & 0xf != 0 {
                return;
            }
        }
        self.game.hero_mut().slides_along = 0;
        if self.game.ground().lock_or_grave & 2 != 0 && self.game.hero().moves_towards == 0 {
            let trigger = if self.game.hero().is_running != 0 {
                true
            } else {
                let timeout = self.game.hero().grave_push_delay.wrapping_sub(1);
                self.game.hero_mut().grave_push_delay = timeout;
                (timeout as i8) < 0
            };
            if trigger {
                let bak = self.game.work().walls;
                self.runtime.ancilla_add_gravestone(self.game);
                self.game.work_mut().walls = bak;
                self.game.hero_mut().grave_push_delay = 52
            }
        } else {
            self.game.hero_mut().grave_push_delay = 52
        }
        self.handle_spikes_and_push_y()
    }

    pub(super) fn start_movement_collision_checks_x_handle_outdoors(&mut self) {
        if self.game.hero().slants == 0 {
            self.game.hero_mut().gait_change = 0;
            if self.game.hero().gait == 2 {
                self.game.hero_mut().gait = 0
            }
        }
        if self.handle_pit() {
            return;
        }
        self.game.hero_mut().diagonal_lift_kind = if self.game.ground().readable & 2 != 0 {
            self.game.hero().found_lift_kind >> 1
        } else {
            0
        };
        if self.game.ground().deep_water & 4 != 0
            && self.game.hero().in_deep_water == 0
            && self.game.hero().recoil == 0
        {
            self.link_cancel_dash();
            self.link_reset_sword_and_item_usage();
            self.enter_deep_water();
            if self.game.hero().wades_in == 1 {
                self.link_force_unequip_cape_quietly();
                if self.game.pack().flippers != 0 {
                    if self.game.hero().looks_like_bunny == 0 {
                        self.game.hero_mut().action = PlayerState::Swimming as u8
                    }
                } else {
                    self.outdoor_water_recoil_x()
                }
            } else {
                self.outdoor_water_recoil_x()
            }
        }
        let blocks = if self.game.hero().in_deep_water != 0 {
            self.game.ground().ledge_up & 7 == 7
        } else {
            self.game.ground().ledge_across & 0x42 != 0
        };
        if blocks {
            self.game.work_mut().walls = 7;
            self.handle_pushing_bonking_snaps_x();
            return;
        }
        if self.game.ground().plain & 7 == 7 && self.game.hero().in_deep_water != 0 {
            self.link_cancel_dash();
            if self.game.hero().recoil == 0 {
                self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                self.game.hero_mut().in_deep_water = 0;
                self.runtime.ancilla_add_splash(self.game, 0x15, 0);
                self.game.hero_mut().untouchable = 1;
                self.link_hop_in_or_out_of_water_x();
                return;
            }
        }
        if self.game.ground().ledge_up & 7 != 0 && self.run_ledge_hop_timer() {
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.game.hero_mut().speed_x = if self.game.hero().moves_towards & 1 != 0 {
                16
            } else {
                -16
            };
            self.link_cancel_dash();
            self.game.hero_mut().recoil = 2;
            self.game.hero_mut().jump_speed_z = 20;
            self.game.hero_mut().jump_speed_z_first = 20;
            self.game.hero_mut().jump_z |= 0xff;
            self.game.hero_mut().action = PlayerState::FallOfLeftRightLedge as u8;
            self.game.hero_mut().untouchable = 1;
            self.game.camera_mut().follows_height = 1;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            if self.game.scene().indoors == 0 {
                self.game.hero_mut().layer = 2
            }
            let saved_x = self.game.hero().x;
            let offset = (self.game.hero().moves_towards & !2).wrapping_mul(2);
            let found = self.link_hopping_horizontally_find_tile_x(offset);
            self.game.hero_mut().moves_towards = 1;
            if found != 0xff {
                self.link_hopping_horizontally_find_tile_y()
            } else {
                self.link_hop_find_tile_to_land_on_south()
            }
            self.game.hero_mut().x = saved_x;
            return;
        }
        if self.game.ground().ledge_corner & 0x77 != 0 && self.run_ledge_hop_timer() {
            let sound = self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.game.hero_mut().action = if sound & 7 == 0 { 16 } else { 15 };
            self.game.hero_mut().speed_x = if self.game.hero().moves_towards & 1 != 0 {
                16
            } else {
                -16
            };
            self.link_cancel_dash();
            self.game.hero_mut().recoil = 2;
            self.game.hero_mut().jump_speed_z = 20;
            self.game.hero_mut().jump_speed_z_first = 20;
            self.game.hero_mut().jump_z |= 0xff;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().untouchable = 1;
            self.game.camera_mut().follows_height = 1;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            return;
        }
        if self.game.ground().ledge_up & 0x70 != 0
            && self.game.ground().ledge_up & 7 == 0
            && self.game.ground().ledge_corner & 0x77 == 0
            && self.game.hero().action != 13
            && self.run_ledge_hop_timer()
        {
            self.runtime.ancilla_sfx2_near(self.game, 0x20);
            self.link_cancel_dash();
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            self.link_find_valid_landing_tile_diagonal_north();
            return;
        }
        if self.game.ground().ledge_down_side & 7 != 0
            && self.game.ground().ledge_up & 7 == 0
            && self.game.ground().ledge_corner & 0x77 == 0
            && self.run_ledge_hop_timer()
        {
            self.game.hero_mut().speed_x = if self.game.hero().moves_towards & 1 != 0 {
                16
            } else {
                -16
            };
            self.link_cancel_dash();
            self.game.hero_mut().recoil = 2;
            self.game.hero_mut().jump_speed_z = 20;
            self.game.hero_mut().jump_speed_z_first = 20;
            self.game.hero_mut().jump_z |= 0xff;
            self.game.hero_mut().action = PlayerState::JumpOffLedgeDiag as u8;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().untouchable = 1;
            self.game.camera_mut().follows_height = 1;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            return;
        }
        if self.game.work().walls & 2 == 0 && self.game.work().slopes & 5 != 0 {
            let skip = self.game.hero().is_running != 0 && self.game.hero().facing & 4 == 0;
            if !skip || self.runtime.enhanced_features0() & 4096 != 0 {
                self.flag_moving_into_slopes_x();
                if self.game.hero().slides_along & 0xf != 0 {
                    return;
                }
            }
        }
        self.game.hero_mut().slides_along = 0;
        self.handle_spikes_and_push_x()
    }

    pub(super) fn handle_spikes_and_push_y(&mut self) {
        self.game.hero_mut().fall_step = 0;
        if self.handle_spike_rebound(false) {
            return;
        }
        self.handle_moving_push_blocks(false);
        self.handle_pushing_bonking_snaps_y()
    }

    pub(super) fn handle_spikes_and_push_x(&mut self) {
        if self.handle_spike_rebound(true) {
            return;
        }
        self.handle_moving_push_blocks(true);
        if self.game.hero().slants == 0 {
            self.game.hero_mut().gait_change = 0;
            if self.game.hero().gait == 2 {
                self.game.hero_mut().gait = 0
            }
        }
        self.handle_pushing_bonking_snaps_x()
    }

    pub(super) fn handle_moving_push_blocks(&mut self, horizontal: bool) {
        if self.game.scene().indoors == 0
            || !matches!(self.game.room().collision, 0 | 4) && self.game.hero().layer != 0
        {
            return;
        }
        let bits = self.game.ground().replaceable;
        if bits != 0 && self.game.hero().slants == 0 {
            self.game.ground_mut().pushed_against = bits as u8;
            let timer = self.game.hero().grave_push_delay.wrapping_sub(1);
            self.game.hero_mut().grave_push_delay = timer;
            if (timer as i8) >= 0 {
                return;
            }
            {
                let mut scan = bits;
                for object in (0..16).rev() {
                    if scan & 0x8000 != 0 {
                        let slot = self.find_free_moving_block_slot(object);
                        if slot != 0xff {
                            self.game.work_mut().walls = u16::from(slot);
                            if !self.initialize_push_block(slot, object * 2) {
                                self.sprite_dungeon_draw_single_push_block(slot * 2);
                                self.game.work_mut().walls = 4;
                                let direction = u16::from(self.game.hero().moves_towards) * 2;
                                self.game.movables_mut().push_facings[usize::from(slot)] =
                                    direction;
                                self.game.movables_mut().push_direction = direction as u8;
                                let movables = self.game.movables();
                                let coord = if horizontal {
                                    movables.pushed_x(usize::from(slot))
                                } else {
                                    movables.pushed_y(usize::from(slot))
                                };
                                let subtract = if horizontal {
                                    self.game.hero().moves_towards != 2
                                } else {
                                    self.game.hero().moves_towards == 1
                                };
                                self.game.movables_mut().push_ends[usize::from(slot)] =
                                    coord.wrapping_sub(subtract as u16) & 0xf;
                            }
                        }
                    }
                    scan <<= 1;
                }
            }
        }
        self.game.hero_mut().grave_push_delay = 21
    }

    pub(super) fn find_free_moving_block_slot(&mut self, object: u8) -> u8 {
        if self.game.movables().held[0x1] == 0 {
            self.game.movables_mut().held[0x1] = object.wrapping_add(1);
            1
        } else if self.game.movables().held[0] == 0 {
            self.game.movables_mut().held[0] = object.wrapping_add(1);
            0
        } else {
            0xff
        }
    }

    pub(super) fn initialize_push_block(&mut self, slot: u8, object_index: u8) -> bool {
        let object = usize::from(object_index >> 1);
        let pos = self.game.movables().places[object];
        let x = ((pos & 0x007e) << 2).wrapping_add(self.game.room().corner_x & 0xff00);
        let y = ((pos & 0x1f80) >> 4).wrapping_add(self.game.room().corner_y & 0xff00);
        self.game.movables_mut().start_push(usize::from(slot), x, y);
        if self.game.room().tags[0] != 38
            && self.game.movables().states[object] == 0
            && !self.push_block_attempt_to_push_the_block(0, x, y)
        {
            self.runtime.ancilla_sfx2_near(self.game, 0x22);
            self.game.movables_mut().states[object] = 1;
            return false;
        }
        self.game.movables_mut().held[usize::from(slot)] = 0;
        true
    }

    pub fn push_block_attempt_to_push_the_block(&self, what: u8, x: u16, y: u16) -> bool {
        const Y0: [i8; 4] = [-4, 20, 4, 4];
        const Y1: [i8; 4] = [-4, 20, 12, 12];
        const X0: [i8; 4] = [4, 4, -4, 20];
        const X1: [i8; 4] = [12, 12, -4, 20];
        let index = usize::from(
            what.wrapping_mul(4)
                .wrapping_add(self.game.hero().moves_towards),
        );
        let mask = self.game.room().tile_mask;
        for (dx, dy) in [(X0[index], Y0[index]), (X1[index], Y1[index])] {
            let new_x = (add_i8(x, dx) & mask) >> 3;
            let new_y = add_i8(y, dy) & mask;
            let tile = self.push_block_get_target_tile_flag(new_x, new_y);
            if PUSH_BLOCK_TILE_SOLID[usize::from(tile)] != 0 && tile != 9 {
                return true;
            }
        }
        false
    }

    pub(super) fn push_block_get_target_tile_flag(&self, x: u16, y: u16) -> u8 {
        let index = usize::from((y & !7).wrapping_mul(8).wrapping_add(x & 0x3f))
            + if self.game.hero().layer != 0 {
                0x1000
            } else {
                0
            };
        self.game.tiles().kinds[index]
    }

    pub(super) fn handle_spike_rebound(&mut self, horizontal: bool) -> bool {
        if self.game.ground().spikes & 7 == 0 {
            return false;
        }
        if self.game.hero().knocked_back_for
            | self.game.hero().blinks_for
            | self.game.hero().wears_cape
            == 0
        {
            let direction = self.game.hero().moves_towards;
            let coord = self.game.hero().place(!horizontal);
            let on_edge = if horizontal {
                if direction == 2 {
                    coord & 4 == 0
                } else {
                    coord & 4 != 0
                }
            } else if direction == 0 {
                coord & 4 == 0
            } else {
                coord & 4 != 0
            };
            if on_edge {
                self.game.hero_mut().damage = 8;
                self.link_cancel_dash();
                if !horizontal || self.game.scene().indoors != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_apply_tile_rebound();
                return true;
            }
        } else {
            self.game.work_mut().walls =
                (self.game.work().walls & !0xff) | u16::from(self.game.ground().spikes & 7)
        }
        false
    }

    pub(super) fn handle_pushing_bonking_snaps_y(&mut self) {
        let r14 = self.game.work().walls;
        if r14 & 7 != 0 {
            let mut reached_nudge = false;
            if self.game.hero().action == PlayerState::Swimming as u8 {
                if self.game.room().floor_speed_y.to_le_bytes()[0] == 0 {
                    self.reset_all_acceleration()
                }
                if self.game.hero().slants != 0 {
                    self.link_add_in_velocity_y_falling();
                    reached_nudge = true;
                }
            }
            if !reached_nudge {
                if r14 & 2 != 0 || r14 & 5 == 5 {
                    let bak = r14;
                    self.link_bonk_and_smash();
                    self.repel_dash();
                    self.game.work_mut().walls = bak
                }
                self.game.hero_mut().bumps = 1;
                if r14 & 2 == 2 {
                    self.link_add_in_velocity_y_falling()
                } else {
                    if self.game.hero().slants == 1 {
                        self.reset_push_timer_and_drag();
                        return;
                    }
                    self.link_add_in_velocity_y_falling();
                    if self.game.hero().slants == 2 {
                        self.reset_push_timer_and_drag();
                        return;
                    }
                }
            }
            {
                if r14 & 5 == 5 {
                    self.link_bonk_and_smash();
                    self.repel_dash()
                } else {
                    let vel = self.game.hero().step_y.cast_unsigned();
                    let tt = if r14 & 4 != 0 {
                        if (vel as i8) < 0 {
                            vel
                        } else {
                            0u8.wrapping_sub(vel)
                        }
                    } else if (vel as i8) < 0 {
                        0u8.wrapping_sub(vel)
                    } else {
                        vel
                    };
                    let nudge = if (tt as i8) < 0 { -1 } else { 1 };
                    if r14 & 2 == 0 {
                        if self.game.hero().x & 7 != 0 {
                            self.game.hero_mut().x = add_i8(self.game.hero().x, nudge);
                            self.handle_nudging(nudge);
                            return;
                        }
                        self.link_bonk_and_smash();
                        self.repel_dash()
                    }
                }
                if self.update_drag_state() {
                    return;
                }
            }
        } else {
            if self.game.hero().layer != 0 {
                return;
            }
            self.game.hero_mut().pushes = self.game.hero().pushes & !9
        }
        self.reset_push_timer_and_drag()
    }

    pub(super) fn handle_pushing_bonking_snaps_x(&mut self) {
        let r14 = self.game.work().walls;
        if r14 & 7 != 0 {
            if self.game.hero().action == PlayerState::Swimming as u8
                && self.game.room().floor_speed_x.to_le_bytes()[0] == 0
            {
                self.reset_all_acceleration()
            }
            if r14 & 2 != 0 {
                let bak = r14;
                self.link_bonk_and_smash();
                self.repel_dash();
                self.game.work_mut().walls = bak
            }
            self.game.hero_mut().bumps = 1;
            if r14 & 7 == 7 {
                self.snap_on_x()
            } else {
                if self.game.hero().slants == 2 {
                    self.reset_push_timer_and_drag();
                    return;
                }
                self.snap_on_x();
                if self.game.hero().slants == 1 {
                    self.reset_push_timer_and_drag();
                    return;
                }
            }
            {
                if r14 & 5 == 5 {
                    self.link_bonk_and_smash();
                    self.repel_dash()
                } else {
                    let vel = self.game.hero().step_x.cast_unsigned();
                    let tt = if r14 & 4 != 0 {
                        if (vel as i8) < 0 {
                            vel
                        } else {
                            0u8.wrapping_sub(vel)
                        }
                    } else if (vel as i8) < 0 {
                        0u8.wrapping_sub(vel)
                    } else {
                        vel
                    };
                    let nudge = if (tt as i8) < 0 { -1 } else { 1 };
                    if r14 & 2 == 0 {
                        if self.game.hero().y & 7 != 0 {
                            self.game.hero_mut().y = add_i8(self.game.hero().y, nudge);
                            self.handle_nudging(nudge);
                            return;
                        }
                        self.link_bonk_and_smash();
                        self.repel_dash()
                    }
                }
                if self.update_drag_state() {
                    return;
                }
            }
        } else {
            if self.game.hero().layer != 0 {
                return;
            }
            self.game.hero_mut().pushes &= !9
        }
        self.reset_push_timer_and_drag()
    }

    pub(super) fn reset_push_timer_and_drag(&mut self) {
        self.game.hero_mut().push_delay = 32;
        self.game.hero_mut().pushes = self.game.hero().pushes & !2
    }

    pub(super) fn update_drag_state(&mut self) -> bool {
        if self.game.hero().moves_towards.wrapping_mul(2) == self.game.hero().facing {
            self.game.hero_mut().pushes =
                self.game.hero().pushes | ((self.game.hero().tile_layers & 1) << 1);
            if self.game.hero().sword_step == 0 {
                let timer = self.game.hero().push_delay.wrapping_sub(1);
                self.game.hero_mut().push_delay = timer;
                if (timer as i8) >= 0 {
                    return true;
                }
            }
            let bits = if self.game.ground().misc & 0x20 != 0 {
                self.game.hero().tile_layers << 3
            } else {
                self.game.hero().tile_layers
            };
            self.game.hero_mut().pushes |= bits
        }
        false
    }

    pub(super) fn link_bonk_and_smash(&mut self) {
        if self.game.hero().is_running != 0
            && self.game.hero().dash_count != 64
            && self.game.ground().breaks_when_run_into & 0x70 != 0
        {
            const LIFT_TILE: [u8; 9] = [0x54, 0x52, 0x50, 0xff, 0x51, 0x53, 0x55, 0x56, 0x57];
            for second in [false, true] {
                if let Some((tile, x, y)) =
                    self.runtime.overworld_smash_rock_pile(self.game, second)
                    && let Some(kind) = LIFT_TILE.iter().position(|&value| value == tile)
                {
                    if matches!(kind, 2 | 4) {
                        self.runtime.ancilla_sfx3_near(self.game, 0x32)
                    }
                    self.runtime
                        .sprite_spawn_immediately_smashed_terrain(self.game, kind as u8, x, y)
                }
            }
        }
    }

    pub(super) fn handle_nudging(&mut self, amount: i8) {
        const Y0: [u16; 8] = [8, 8, 23, 23, 8, 23, 8, 23];
        const X0: [u16; 8] = [0, 15, 0, 15, 0, 0, 15, 15];
        const Y1: [u16; 8] = [23, 23, 8, 8, 8, 23, 8, 23];
        const X1: [u16; 8] = [0, 15, 0, 15, 15, 15, 0, 0];
        let direction = self.game.hero().moves_towards;
        let p = if direction & 2 == 0 {
            if direction & 1 != 0 { 4 } else { 0 }
        } else if direction & 1 != 0 {
            12
        } else {
            8
        };
        let offset = if self.game.work().walls & 4 != 0 {
            0
        } else {
            2
        };
        let index = ((offset + p) >> 1) as usize;
        self.game.ground_mut().pit = 0;
        self.runtime.tile_detect_reset_state(self.game);
        let mask = self.game.room().tile_mask;
        let y0 = self.game.hero().y.wrapping_add(Y0[index]) & mask;
        let x0 = (self.game.hero().x.wrapping_add(X0[index]) & mask) >> 3;
        let y1 = self.game.hero().y.wrapping_add(Y1[index]) & mask;
        let x1 = (self.game.hero().x.wrapping_add(X1[index]) & mask) >> 3;
        self.runtime.tile_detection_execute(self.game, x0, y0, 1);
        self.runtime.tile_detection_execute(self.game, x1, y1, 2);
        if (self.game.work().walls | u16::from(self.game.ground().ledge_up)) & 3 != 0
            || (self.game.ground().ledge_across | self.game.ground().ledge_corner) & 0x33 != 0
        {
            if direction & 2 != 0 {
                self.game.hero_mut().y = add_i8(self.game.hero().y, -amount)
            } else {
                self.game.hero_mut().x = add_i8(self.game.hero().x, -amount)
            }
        }
    }

    pub(super) fn link_add_in_velocity_y_falling(&mut self) {
        // Integer promotion in the C expression preserves a negative offset.
        // Treating it as `u8` turns -6 into 250 and crosses a coordinate page.
        let delta = (self.game.ground().probes[0] & 7).cast_signed()
            - if (self.game.hero().step_y) < 0 { 8 } else { 0 };
        self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(-delta)
    }

    pub(super) fn calculate_snap_scratch_y(&mut self) {
        let mut vel = self.game.hero().step_y.cast_unsigned();
        if self.game.work().walls & 4 != 0 {
            if (vel as i8) >= 0 {
                vel = 0u8.wrapping_sub(vel)
            }
        } else if (vel as i8) < 0 {
            vel = 0u8.wrapping_sub(vel)
        }
        self.game.hero_mut().x = add_i8(self.game.hero().x, if (vel as i8) >= 0 { 1 } else { -1 })
    }

    pub(super) fn link_add_in_velocity_y(&mut self) {
        self.game.hero_mut().y = self
            .game
            .hero()
            .y
            .wrapping_sub(self.game.hero().step_y as i16 as u16)
    }

    pub(super) fn change_axis_of_perpendicular_door_movement_y(&mut self) {
        self.game.hero_mut().keeps_facing |= 2;
        let r14 = self.game.work().walls;
        if (r14 | r14 >> 4) & 7 == 0 {
            self.game.hero_mut().in_doorway = 0;
            return;
        }
        let high_half = self.game.hero().x_low() >= 0x80;
        let delta = if high_half { -1 } else { 1 };
        if self.game.hero().keeps_facing & 1 == 0 {
            self.game.hero_mut().facing = if high_half { 4 } else { 6 }
        }
        self.game.hero_mut().x = add_i8(self.game.hero().x, delta)
    }

    pub(super) fn snap_on_x(&mut self) {
        let x = self.game.hero().x;
        let delta = (x & 7).wrapping_sub(if (self.game.hero().step_x) < 0 { 8 } else { 0 });
        self.game.hero_mut().x = x.wrapping_sub(delta)
    }

    pub(super) fn calculate_snap_scratch_x(&mut self) {
        let mut vel = self.game.hero().step_x;
        if self.game.work().walls & 4 != 0 {
            if vel >= 0 {
                vel = vel.wrapping_neg()
            }
        } else if vel < 0 {
            vel = vel.wrapping_neg()
        }
        self.game.hero_mut().y = add_i8(self.game.hero().y, if vel < 0 { -1 } else { 1 })
    }

    pub(super) fn change_axis_of_perpendicular_door_movement_x(&mut self) -> i8 {
        self.game.hero_mut().keeps_facing |= 2;
        let r14 = self.game.work().walls;
        let low = ((r14 | r14 >> 4) & 0xf) as u8;
        if low & 7 == 0 {
            self.game.hero_mut().in_doorway = 0;
            return low as i8;
        }
        let high_half = self.game.hero().y_low() >= 0x80;
        let mut vel = self.game.hero().step_x;
        if high_half {
            if vel >= 0 {
                vel = vel.wrapping_neg()
            }
        } else if vel < 0 {
            vel = vel.wrapping_neg()
        }
        if self.game.hero().keeps_facing & 1 == 0 {
            self.game.hero_mut().facing = if high_half { 0 } else { 2 }
        }
        self.game.hero_mut().y = add_i8(self.game.hero().y, vel);
        vel
    }

    pub(super) fn link_apply_tile_rebound(&mut self) {
        const Y: [i8; 4] = [24, -24, 0, 0];
        const X: [i8; 4] = [0, 0, 24, -24];
        const SW11_Y: [u16; 4] = [1, 0, 0, 0];
        const SW11_X: [u16; 4] = [0, 0, 1, 0];
        const SW7_Y: [u16; 8] = [384, 384, 0, 0, 256, 256, 0, 0];
        const SW7_X: [u16; 8] = [0, 0, 384, 384, 0, 0, 256, 256];
        const DIRECTION: [u8; 4] = [8, 4, 2, 1];
        let direction = self.game.hero().moves_towards as usize;
        self.game.hero_mut().speed_y = (Y[direction] as u8).cast_signed();
        self.game.hero_mut().speed_x = (X[direction] as u8).cast_signed();
        self.game.hero_mut().knocked_back_for = 24;
        self.game.hero_mut().speed_z = 36;
        self.game.hero_mut().recoil_speed_z = 36;
        let moving = self.game.hero().on_ice;
        if moving != 0 {
            self.game.hero_mut().carried_direction = DIRECTION[direction];
            self.game.hero_mut().direction = DIRECTION[direction];
            self.game
                .set_swim_direction_selector(SwimAxis::Vertical, SW11_Y[direction]);
            self.game
                .set_swim_direction_selector(SwimAxis::Horizontal, SW11_X[direction]);
            let index = (moving as usize - 1) * 4 + direction;
            self.game.set_swim_speed(SwimAxis::Vertical, SW7_Y[index]);
            self.game.set_swim_speed(SwimAxis::Horizontal, SW7_X[index])
        }
        self.game.hero_mut().recoil = 1;
        self.game.hero_mut().dash_makes_noise = 1;
        at::put_low(0, &mut self.game.work_mut().looked_at[1]);
        self.game.hero_mut().electrocuted = 0;
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.game.hero_mut().slides_along = 0;
        if direction & 2 != 0 {
            self.game.hero_mut().step_y = 0
        } else {
            self.game.hero_mut().step_x = 0
        }
    }

    pub fn link_handle_diagonal_kickback(&mut self) {
        let x_vel = self.game.hero().step_x.cast_unsigned();
        let y_vel = self.game.hero().step_y.cast_unsigned();
        let mut deadlocked = false;
        if x_vel != 0 && y_vel != 0 {
            let old_y = self.game.hero().y;
            let old_x = self.game.hero().x;
            self.game.hero_mut().slid_from_y = old_y;
            self.game.hero_mut().slid_from_x = old_x;
            self.runtime
                .tile_detect_movement_x(self.game, if (x_vel as i8) < 0 { 2 } else { 3 });
            if self.game.work().slopes & 5 != 0 {
                self.flag_moving_into_slopes_x();
                if self.game.hero().slides_along & 0xf != 0 {
                    let xd = self.game.hero().x.wrapping_sub(old_x) as u8;
                    self.game.hero_mut().x = old_x;
                    self.game.hero_mut().step_x = xd.cast_signed();
                    self.runtime
                        .tile_detect_movement_y(self.game, if (y_vel as i8) < 0 { 0 } else { 1 });
                    if self.game.work().slopes & 5 != 0 {
                        self.flag_moving_into_slopes_y();
                        if self.game.hero().slides_along & 0xf != 0 {
                            let moving = self.game.hero().slides_along;
                            self.game.hero_mut().stuck_on_slant = moving;
                            let yd = self.game.hero().y.wrapping_sub(old_y) as u8;
                            self.game.hero_mut().step_y = yd.cast_signed();
                            const X0: [i8; 10] = [0, 1, 1, 1, 2, 2, 2, 3, 3, 3];
                            const X1: [i8; 10] = [0, -1, -1, -1, -2, -2, -2, -3, -3, -3];
                            const Y0: [i8; 10] = [0, 0, 0, 1, 1, 1, 2, 2, 2, 3];
                            const Y1: [i8; 16] =
                                [0, 1, 1, 2, 2, 2, 3, 3, 3, 3, -91, 48, -16, 4, -91, 49];
                            let dx = if (xd as i8) < 0 {
                                X1[(0u8.wrapping_sub(xd)) as usize]
                            } else {
                                X0[xd as usize]
                            };
                            let dy = if (yd as i8) < 0 {
                                Y1[(0u8.wrapping_sub(yd)) as usize]
                            } else {
                                Y0[yd as usize]
                            };
                            self.game.hero_mut().x = add_i8(self.game.hero().x, dx);
                            self.game.hero_mut().y = add_i8(self.game.hero().y, dy);
                            deadlocked = true;
                        }
                    }
                }
            }
        }
        if !deadlocked {
            self.game.hero_mut().stuck_on_slant = 0
        }
        self.game.hero_mut().slides_along = 0
    }
}
