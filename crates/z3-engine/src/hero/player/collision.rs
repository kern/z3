//! Walls, doors, slopes and blocks in the way.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_handle_diagonal_collision(&mut self) {
        if self.check_if_room_needs_double_layer_check() {
            self.player_limit_directions_inner();
            self.create_velocity_from_moving_background()
        }
        self.game.hero_mut().direction &= way::ALL;
        self.player_limit_directions_inner()
    }
    pub fn player_limit_directions_inner(&mut self) {
        /// The ways left once something is in each of them.
        const MASK: [u8; towards::COUNT] = [
            !way::UP & way::ALL,
            !way::DOWN & way::ALL,
            !way::LEFT & way::ALL,
            !way::RIGHT & way::ALL,
        ];
        self.game.hero_mut().open_ways_a = way::ALL;
        self.game.hero_mut().open_ways_b = way::ALL;
        self.game.hero_mut().slants = 0;
        let mut dir = self.game.hero().direction;
        if dir & way::DOWN_OR_UP != 0 {
            self.game.hero_mut().slants = self.game.hero().slants.wrapping_add(1);
            let toward = if dir & way::UP != 0 { 0 } else { 1 };
            self.game.hero_mut().moves_towards = toward;
            self.runtime
                .tile_detect_movement_vertical_slopes(self.game, toward);
            let r14 = self.game.work().walls;
            if points::at_pair(points::second(r14))
                && self.game.ground().door_side & 2 == 0
                && (points::second(r14) & points::PAIR) as u8 & dir == 0
                && dir & way::ACROSS != 0
            {
                self.game.hero_mut().open_ways_a = MASK[usize::from(if dir & way::LEFT != 0 {
                    towards::LEFT
                } else {
                    towards::RIGHT
                })]
            } else {
                // Whoever is thrown back keeps to the slope.
                let thrown = self.game.room().collision == floors::ONE
                    && self.game.hero().recoil != 0
                    && points::at_pair(self.game.work().slopes);
                if thrown || points::at_pair(r14) {
                    if !thrown {
                        self.game.hero_mut().slides_along = 0;
                        if self.game.hero().on_ice != 0
                            && !points::at_pair(self.game.ground().spikes)
                            && dir & way::ACROSS != 0
                        {
                            self.game.clear_blocked_swim_axis(SwimAxis::Vertical);
                        }
                    }
                    self.game.hero_mut().bumps = 1;
                    self.game.hero_mut().open_ways_a = MASK[toward as usize]
                }
            }
            if dir & way::ACROSS != 0 {
                self.game.hero_mut().slants = self.game.hero().slants.wrapping_add(1);
                let toward = if dir & way::LEFT != 0 {
                    towards::LEFT
                } else {
                    towards::RIGHT
                };
                self.game.hero_mut().moves_towards = toward;
                self.runtime
                    .tile_detect_movement_horizontal_slopes(self.game, toward);
                let r14 = self.game.work().walls;
                if points::at_pair(points::second(r14))
                    && self.game.ground().door_side & 2 != 0
                    && ((points::second(r14) & points::PAIR) as u8 * way::DOWN) & dir == 0
                    && dir & way::DOWN_OR_UP != 0
                {
                    self.game.hero_mut().open_ways_b = MASK[if dir & way::UP != 0 { 0 } else { 1 }]
                } else {
                    // Whoever is thrown back keeps to the slope.
                    let thrown = self.game.room().collision == floors::ONE
                        && self.game.hero().recoil != 0
                        && points::at_pair(self.game.work().slopes);
                    if thrown || points::at_pair(r14) {
                        if !thrown {
                            self.game.hero_mut().slides_along = 0;
                            if self.game.hero().on_ice != 0
                                && !points::at_pair(self.game.ground().spikes)
                                && dir & way::DOWN_OR_UP != 0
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
        if dir & way::ALL != 0 && diag & way::ALL != 0 {
            self.game.hero_mut().direction = diag & way::ALL
        }
        if self.game.hero().slants == 2 {
            self.game.hero_mut().slants = if self.game.hero().facing & faces::LEFT != 0 {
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
        if matches!(c, floors::ONE | floors::WATER_MOVES) {
            return false;
        }
        if c >= floors::BACK_MOVES {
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
        let hero = self.game.hero_mut();
        hero.direction = way::by_speed_down(hero.speed_y) | way::by_speed_across(hero.speed_x);
    }
    pub fn link_handle_cardinal_collision(&mut self) {
        self.game.ground_mut().diagonal_side = 0;
        self.game.ground_mut().diagonal = 0;

        let can_check_second_layer =
            if self.game.hero().slides_along & (slant::LED_DOWN | slant::LED_ACROSS) != 0 {
                true
            } else {
                self.link_handle_diagonal_kickback();
                self.game.hero().stuck_on_slant == 0
            };
        if can_check_second_layer && self.check_if_room_needs_double_layer_check() {
            let collision = self.game.room().collision;
            let vertical_first =
                if collision < floors::BACK_MOVES || collision == floors::FLOOR_MOVES {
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
                        // The corners above, below, to the left and to the right.
                        const SIDES_ACROSS: [u8; 2] = [0b1100, 0b0011];
                        const SIDES_DOWN: [u8; 2] = [0b1010, 0b0101];
                        let walls = self.game.work().walls as u8;
                        if SIDES_ACROSS.contains(&walls) {
                            true
                        } else if SIDES_DOWN.contains(&walls) {
                            false
                        } else if !points::at_corner(walls) {
                            true
                        } else if self.game.hero().step_y != 0 {
                            false
                        } else {
                            self.game.hero().step_x == 0
                                || (self.game.room().floor_speed_y.to_le_bytes()[0] as i8) < 0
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
            floors::BACK_MOVES => {
                self.runtime.player_tile_detect_nearby(self.game);
                if points::at_all_corners(
                    (self.game.work().walls as u8) | self.game.ground().nearby,
                ) {
                    if self.game.hero().blinks_for == 0 {
                        self.game.hero_mut().blinks_for = SAFE_FOR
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
            floors::FLOOR_MOVES => {
                self.game.hero_mut().tile_layers = 1;
                self.run_slope_collision_checks_horizontal_first()
            }
            floors::WATER_MOVES => {
                self.game.hero_mut().tile_layers = 1;
                self.run_slope_collision_checks_vertical_first()
            }
            _ if self.game.hero().step_x | self.game.hero().step_y != 0 => {
                self.game.hero_mut().tile_layers = 1;
                self.run_slope_collision_checks_vertical_first()
            }
            _ => {
                let state = self.game.hero().action;
                if !matches!(
                    state,
                    doing::PULLED_BY_HOOKSHOT | doing::CASTS_ETHER
                        ..=doing::CASTS_QUAKE | doing::SPINS
                ) {
                    self.runtime.player_tile_detect_nearby(self.game);
                    if points::at_corner(self.game.ground().pit) {
                        self.game.hero_mut().action = doing::FALLS;
                        if self.game.hero().is_running == 0 {
                            self.game.hero_mut().gait = gait::AT_PIT
                        }
                    }
                }
            }
        }

        self.tile_detect_main_handler(looks::BELOW);
        if self.game.hero().slants != 0 {
            self.game.hero_mut().slides_along = 0
        }
        if self.game.hero().action != doing::HOPS_DOWN {
            let vel = self
                .game
                .hero()
                .y
                .wrapping_sub(self.game.hero().safe_y_low as u16) as u8;
            self.game.hero_mut().step_y = vel.cast_signed();
            if vel != 0 {
                self.game.hero_mut().direction =
                    (self.game.hero().direction & way::ACROSS) | way::by_speed_down(vel as i8)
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
                (self.game.hero().direction & way::DOWN_OR_UP) | way::by_speed_across(vel as i8)
        }

        if self.game.scene().indoors == 0
            || self.game.room().collision != floors::WATER_MOVES
            || self.game.hero().action != doing::SWIMS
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
            self.game.hero_mut().direction &= !way::by_speed_down(floor_y as i8)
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
            self.game.hero_mut().direction &= !way::by_speed_across(floor_x as i8)
        }
    }

    pub fn run_slope_collision_checks_vertical_first(&mut self) {
        if self.game.hero().slides_along & slant::LED_DOWN == 0 {
            self.start_movement_collision_checks_y()
        }
        if self.game.hero().slides_along & slant::LED_ACROSS == 0 {
            self.start_movement_collision_checks_x()
        }
    }

    pub fn run_slope_collision_checks_horizontal_first(&mut self) {
        if self.game.hero().slides_along & slant::LED_ACROSS == 0 {
            self.start_movement_collision_checks_x()
        }
        if self.game.hero().slides_along & slant::LED_DOWN == 0 {
            self.start_movement_collision_checks_y()
        }
    }

    pub(super) fn start_movement_collision_checks_y(&mut self) {
        let vel = self.game.hero().step_y.cast_unsigned();
        if vel == 0 {
            return;
        }
        let direction = if self.game.hero().in_doorway == 1 {
            if self.game.hero().y_low() < HALF {
                towards::UP
            } else {
                towards::DOWN
            }
        } else {
            towards::by_speed_down(vel as i8)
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
            if self.game.hero().x_low() < HALF {
                towards::LEFT
            } else {
                towards::RIGHT
            }
        } else {
            towards::by_speed_across(vel as i8)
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
            r14 = points::either(r14);
            self.game.work_mut().walls = r14
        } else {
            if self.game.hero().in_doorway == 2 {
                if self.game.hero().slants == 0 {
                    if self.game.room().collision != floors::FLOOR_MOVES
                        || self.game.hero().layer == 0
                    {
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
            if points::any(points::second(r14)) {
                if points::any(points::third(r14)) {
                    self.game.hero_mut().forced_direction =
                        u16::from(way::by_speed_down(self.game.hero().step_y))
                }
                self.game.hero_mut().in_doorway = 1;
                self.game.hero_mut().on_conveyor_belt = 0;
                if !points::all(points::second(r14)) {
                    if points::at_end(r14) {
                        self.game.hero_mut().slides_along = 0;
                        self.link_add_in_velocity_y_falling();
                        self.calculate_snap_scratch_y();
                        self.game.hero_mut().in_doorway = 0;
                        if points::second(r14) & 2 != 0
                            && r14 & 1 == 0
                            && self.game.hero().x & IN_TILE == 1
                        {
                            self.game.hero_mut().x = self.game.hero().x & !IN_TILE
                        }
                        if self.game.hero().tile_layers & 2 == 0 {
                            self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !2
                        }
                        return;
                    }
                    if points::second(r14) & 2 == 0 {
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
        if !points::any(r14) && points::at_end(self.game.work().slopes) {
            self.game.hero_mut().on_conveyor_belt = 0;
            self.flag_moving_into_slopes_y();
            if self.game.hero().slides_along & way::ALL != 0 {
                return;
            }
        }
        self.game.hero_mut().slides_along = 0;
        if points::second(self.game.ground().lock_or_grave) & 2 != 0 {
            let bak = self.game.work().walls;
            let tile = self.game.ground().kind;
            self.runtime.open_chest_for_item(self.game, tile);
            self.game.ground_mut().kind = 0;
            self.game.work_mut().walls = bak
        }
        self.handle_indoor_floor_markers();
        let mut hopped = false;
        if points::all(self.game.ground().ledge_across) && self.run_ledge_hop_timer() {
            self.link_cancel_dash();
            at::count(&mut self.game.hero_mut().changes_layer);
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().recoil = 2;
            self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            hopped = true;
        } else if points::all(self.game.ground().deep_water) && self.game.hero().in_deep_water == 0
        {
            self.link_cancel_dash();
            if self.game.display().blend_layers == 0 {
                self.dungeon_handle_layer_change()
            } else {
                self.enter_deep_water();
                self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            }
            hopped = true;
        } else if self.game.ground().plain & 2 != 0 && self.game.hero().in_deep_water != 0 {
            if self.game.hero().recoil != 0 {
                self.game.work_mut().walls = points::ALL
            } else {
                self.link_cancel_dash();
                self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                self.game.hero_mut().in_deep_water = 0;
                if self
                    .runtime
                    .ancilla_add_splash(self.game, effect::SPLASH, 0)
                {
                    self.game.hero_mut().in_deep_water = 1;
                    self.game.work_mut().walls = points::ALL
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
            r14 = points::either(r14);
            self.game.work_mut().walls = r14
        } else {
            if self.game.hero().slants == 0 {
                self.game.hero_mut().gait_change = 0
            }
            if self.game.hero().in_doorway == 1 && self.game.hero().slants == 0 {
                if self.game.room().collision != floors::FLOOR_MOVES || self.game.hero().layer == 0
                {
                    self.snap_on_x();
                    let speed = self.change_axis_of_perpendicular_door_movement_x();
                    self.runtime.handle_nudging_in_a_door(self.game, speed);
                    return;
                }
                self.finish_indoor_collision_x();
                return;
            }
            r14 = self.game.work().walls;
            if points::any(points::second(r14)) {
                if points::any(points::third(r14)) {
                    self.game.hero_mut().forced_direction =
                        u16::from(way::by_speed_across(self.game.hero().step_x))
                }
                self.game.hero_mut().in_doorway = 2;
                self.game.hero_mut().on_conveyor_belt = 0;
                if !points::all(points::second(r14)) && points::any(r14) {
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
        if self.game.work().walls & 2 == 0 && points::at_end(self.game.work().slopes) {
            self.game.hero_mut().on_conveyor_belt = 0;
            self.flag_moving_into_slopes_x();
            if self.game.hero().slides_along & way::ALL != 0 {
                return;
            }
        }
        self.game.hero_mut().slides_along = 0;
        self.handle_indoor_floor_markers();
        let mut hopped = false;
        if points::all(self.game.ground().ledge_up) && self.run_ledge_hop_timer() {
            self.link_cancel_dash();
            at::count(&mut self.game.hero_mut().changes_layer);
            self.game.hero_mut().recoil = 2;
            hopped = true;
        } else if points::all(self.game.ground().deep_water)
            && self.game.hero().in_deep_water == 0
            && self.game.hero().action != doing::HOPS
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
        } else if points::all(self.game.ground().plain) && self.game.hero().in_deep_water != 0 {
            if self.game.hero().recoil != 0 {
                self.game.work_mut().walls = points::ALL
            } else {
                self.link_cancel_dash();
                self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                self.game.hero_mut().in_deep_water = 0;
                self.runtime
                    .ancilla_add_splash(self.game, effect::SPLASH, 0);
                self.game.hero_mut().untouchable = 1;
                self.link_hop_in_or_out_of_water_x()
            }
        }
        if hopped {
            self.game.hero_mut().untouchable = 1;
            self.link_hop_in_or_out_of_water_x();
            self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
        }
        if self.handle_pit() {
            return;
        }
        self.game.hero_mut().pit_state = 0;
        self.handle_spikes_and_push_x()
    }

    pub(super) fn handle_indoor_floor_markers(&mut self) {
        /// What a gem on the floor is worth.
        const GEM: i64 = 5;
        let r14 = self.game.work().walls;
        if self.game.hero().layer == 0 {
            if points::any(self.game.ground().water_stairs) {
                self.game.hero_mut().move_checks = self.game.hero().move_checks | 1
            } else if !points::any(self.game.ground().spikes) && r14 & 2 == 0 {
                self.game.hero_mut().move_checks = self.game.hero().move_checks & !1
            }
        } else if points::any(self.game.ground().moving_floor) {
            self.game.hero_mut().move_checks = self.game.hero().move_checks | 2
        } else {
            self.game.hero_mut().move_checks = self.game.hero().move_checks & !2
        }
        // A gem is two tiles high: this is its upper tile, or its lower one.
        let (upper, lower) = {
            let misc = self.game.ground().misc;
            (points::third(misc) & 2 != 0, points::fourth(misc) & 2 != 0)
        };
        if upper || lower {
            const DX: [u16; towards::COUNT] = [8, 8, 0, 15];
            const DY: [u16; towards::COUNT] = [8, 24, 16, 16];
            let direction = self.game.hero().moves_towards as usize;
            self.game.add_amount(Amount::Money, GEM);
            let y = self
                .game
                .hero()
                .y
                .wrapping_add(DY[direction])
                .wrapping_sub(if lower { TILE } else { 0 });
            let x = self.game.hero().x.wrapping_add(DX[direction]);
            self.runtime.dungeon_delete_rupee_tile(self.game, x, y);
            self.runtime.ancilla_sfx3_near(self.game, noise::MONEY)
        }
        let var4 = self.game.ground().conveyor;
        if points::either(var4) & 2 != 0 {
            self.game.hero_mut().on_conveyor_belt = if points::second(var4) & 2 != 0 {
                belt::DOWN
            } else {
                belt::UP
            }
        } else if points::either(points::third(var4)) & 2 != 0 {
            self.game.hero_mut().on_conveyor_belt = if points::fourth(var4) & 2 != 0 {
                belt::RIGHT
            } else {
                belt::LEFT
            }
        } else if !points::any(self.game.ground().spikes) && r14 & 2 == 0 {
            self.game.hero_mut().on_conveyor_belt = 0
        }
    }

    pub(super) fn handle_stairs_and_pits_y(&mut self) -> bool {
        if points::all(self.game.ground().stairs) {
            if self.game.hero().knocked_back_for != 0 {
                self.game.work_mut().walls = self.game.work().walls & !u16::from(u8::MAX)
                    | u16::from(self.game.ground().stairs) & points::ALL;
                self.handle_pushing_bonking_snaps_y();
                return true;
            }
            let stairs = self.game.get_u16(at::TILEDETECT_INROOM_STAIRCASE);
            if points::any(points::either(stairs)) {
                self.game.scene_mut().step = if points::any(points::second(stairs)) {
                    busy::TAKES_STEPS_SOUTH
                } else {
                    busy::TAKES_STEPS_NORTH
                };
                self.game.scene_mut().module = scene::INDOORS;
                self.link_cancel_dash()
            } else if self.runtime.enhanced_features0() & FEATURE_TURN_WHILE_DASHING != 0 {
                self.link_cancel_dash()
            }
            if self.game.hero().moves_towards & 2 == 0 {
                self.game.hero_mut().gait = gait::ON_STAIRS;
                self.game.hero_mut().gait_change = 1;
                return true;
            }
        }
        if self.game.hero().gait == gait::ON_STAIRS {
            self.game.hero_mut().gait = if self.game.hero().is_running != 0 {
                gait::RUNS
            } else {
                gait::WALKS
            }
        }
        if self.game.hero().gait_change == 1 {
            self.game.hero_mut().gait_change = 2
        }
        self.handle_pit()
    }

    pub(super) fn handle_pit(&mut self) -> bool {
        if points::at_end(self.game.ground().pit) && self.game.work().walls & 2 == 0 {
            if !matches!(self.game.hero().action, doing::SLIDES | doing::RECOILS) {
                self.game.hero_mut().fall_delay = FALL_TURNS;
                self.game.hero_mut().fall_step = 0;
                self.game.hero_mut().pit_state = 1;
                self.game.hero_mut().action = doing::FALLS
            }
            true
        } else {
            false
        }
    }

    /// What every hop from a ledge begins with.
    fn hop_off(&mut self) {
        self.link_cancel_dash();
        let hero = self.game.hero_mut();
        hero.untouchable = 1;
        hero.recoil = recoil::HOPS;
        hero.jump_speed_z = HOP;
        hero.jump_speed_z_first = HOP;
        hero.jump_z |= u16::from(u8::MAX);
        hero.pushes = 0;
        hero.gait = gait::WALKS;
        self.game.camera_mut().follows_height = 1;
    }

    /// The speed of a hop to where the hero goes.
    fn hop_across(&mut self) {
        let hero = self.game.hero_mut();
        hero.speed_x = if hero.moves_towards & 1 != 0 {
            HOP_ACROSS
        } else {
            -HOP_ACROSS
        };
    }

    pub(super) fn start_movement_collision_checks_y_handle_outdoors(&mut self) {
        const HOP_IN_WATER: u8 = 14;
        if self.game.hero().gait == gait::ON_STAIRS {
            self.game.hero_mut().gait = if self.game.hero().is_running != 0 {
                gait::RUNS
            } else {
                gait::WALKS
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
                        self.game.hero_mut().action = doing::SWIMS
                    }
                } else {
                    self.outdoor_water_recoil_y()
                }
            } else {
                self.outdoor_water_recoil_y()
            }
        }
        if self.game.hero().in_deep_water != 0 {
            if points::any(self.game.ground().ledge_across) {
                self.game.work_mut().walls =
                    u16::from(self.game.ground().ledge_across) & points::ALL;
                self.handle_pushing_bonking_snaps_y();
                return;
            }
            if points::all(self.game.ground().stairs) || points::all(self.game.ground().plain) {
                self.link_cancel_dash();
                self.game.hero_mut().in_deep_water = 0;
                if self.game.hero().recoil == 0 {
                    self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                    self.game.hero_mut().untouchable = 1;
                    self.runtime
                        .ancilla_add_splash(self.game, effect::SPLASH, 0);
                    self.link_hop_in_or_out_of_water_y();
                    return;
                }
            }
        }
        if self.game.ground().ledge_up & 2 != 0
            || points::either(self.game.ground().ledge_corner) & 2 != 0
        {
            self.game.work_mut().walls = points::ALL;
            self.handle_pushing_bonking_snaps_y();
            return;
        }
        if points::any(points::second(self.game.ground().ledge_across))
            && self.run_ledge_hop_timer()
        {
            self.link_cancel_dash();
            self.game.hero_mut().untouchable = 1;
            self.game.camera_mut().follows_height = 1;
            self.game.hero_mut().action = doing::HOPS_DOWN;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().jump_z = Hero::ON_GROUND;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            let z = if self.game.hero().in_deep_water != 0 {
                HOP_IN_WATER
            } else {
                HOP
            };
            self.game.hero_mut().jump_speed_z = z;
            self.game.hero_mut().jump_speed_z_first = z;
            self.game.hero_mut().recoil = if self.game.hero().in_deep_water != 0 {
                recoil::HOPS_IN_WATER
            } else {
                recoil::HOPS
            };
            return;
        }
        if points::any(self.game.ground().ledge_across) && self.run_ledge_hop_timer() {
            self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            self.game.hero_mut().untouchable = 1;
            self.link_cancel_dash();
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            self.link_find_valid_landing_tile_north();
            return;
        }
        if self.game.hero().in_deep_water == 0 {
            let down_ledge = self.game.ground().ledge_down_side;
            if points::any(down_ledge)
                && !points::any(points::either(self.game.ground().ledge_across))
            {
                let mask = if self.game.ground().number == u16::from(ground::LEDGE_DOWN_LEFT) {
                    points::LAST
                } else {
                    1
                };
                if u16::from(down_ledge) & mask != 0 && self.run_ledge_hop_timer() {
                    self.hop_off();
                    self.game.hero_mut().speed_x = if points::at_last(down_ledge) {
                        HOP_ACROSS
                    } else {
                        -HOP_ACROSS
                    };
                    self.game.hero_mut().knocked_back_for = 0;
                    self.game.hero_mut().action = doing::HOPS_DOWN_ASKEW;
                    return;
                }
            }
            if points::any(points::second(self.game.ground().ledge_up))
                && !points::any(points::either(self.game.ground().ledge_across))
                && self.run_ledge_hop_timer()
            {
                self.link_cancel_dash();
                self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
                self.game.hero_mut().moves_towards =
                    if points::at_last(points::second(self.game.ground().ledge_up)) {
                        towards::RIGHT
                    } else {
                        towards::LEFT
                    };
                self.game.hero_mut().untouchable = 1;
                self.game.hero_mut().pushes = 0;
                self.game.hero_mut().gait = 0;
                self.link_find_valid_landing_tile_diagonal_north();
                return;
            }
        }
        if points::all(self.game.ground().stairs) {
            if self.game.hero().knocked_back_for != 0 {
                self.game.work_mut().walls = u16::from(self.game.ground().stairs) & points::ALL;
                self.handle_pushing_bonking_snaps_y();
                return;
            } else if self.game.hero().moves_towards & 2 == 0 {
                self.game.hero_mut().gait = gait::ON_STAIRS;
                self.game.hero_mut().gait_change = 1;
                return;
            }
        }
        if self.game.hero().gait == gait::ON_STAIRS {
            self.game.hero_mut().gait = if self.game.hero().is_running != 0 {
                gait::RUNS
            } else {
                gait::WALKS
            }
        }
        if self.game.hero().gait_change == 1 {
            self.game.hero_mut().gait_change = 2
        }
        if !points::any(self.game.work().walls) && points::at_end(self.game.work().slopes) {
            self.flag_moving_into_slopes_y();
            if self.game.hero().slides_along & way::ALL != 0 {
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
                self.game.hero_mut().grave_push_delay = GRAVE_FOR
            }
        } else {
            self.game.hero_mut().grave_push_delay = GRAVE_FOR
        }
        self.handle_spikes_and_push_y()
    }

    pub(super) fn start_movement_collision_checks_x_handle_outdoors(&mut self) {
        /// Of two numbers for the same hop, the second is this rare.
        const ONE_IN: u8 = 8;
        if self.game.hero().slants == 0 {
            self.game.hero_mut().gait_change = 0;
            if self.game.hero().gait == gait::ON_STAIRS {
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
        if points::at_last(self.game.ground().deep_water)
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
                        self.game.hero_mut().action = doing::SWIMS
                    }
                } else {
                    self.outdoor_water_recoil_x()
                }
            } else {
                self.outdoor_water_recoil_x()
            }
        }
        let blocks = if self.game.hero().in_deep_water != 0 {
            points::all(self.game.ground().ledge_up)
        } else {
            u16::from(self.game.ground().ledge_across) & (2 | points::LAST << points::KIND) != 0
        };
        if blocks {
            self.game.work_mut().walls = points::ALL;
            self.handle_pushing_bonking_snaps_x();
            return;
        }
        if points::all(self.game.ground().plain) && self.game.hero().in_deep_water != 0 {
            self.link_cancel_dash();
            if self.game.hero().recoil == 0 {
                self.game.hero_mut().last_direction = self.game.hero().carried_direction;
                self.game.hero_mut().in_deep_water = 0;
                self.runtime
                    .ancilla_add_splash(self.game, effect::SPLASH, 0);
                self.game.hero_mut().untouchable = 1;
                self.link_hop_in_or_out_of_water_x();
                return;
            }
        }
        if points::any(self.game.ground().ledge_up) && self.run_ledge_hop_timer() {
            self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            self.hop_across();
            self.hop_off();
            self.game.hero_mut().action = doing::HOPS_ACROSS;
            if self.game.scene().indoors == 0 {
                self.game.hero_mut().layer = 2
            }
            let saved_x = self.game.hero().x;
            let offset = (self.game.hero().moves_towards & !2).wrapping_mul(2);
            let found = self.link_hopping_horizontally_find_tile_x(offset);
            self.game.hero_mut().moves_towards = 1;
            if found != NONE {
                self.link_hopping_horizontally_find_tile_y()
            } else {
                self.link_hop_find_tile_to_land_on_south()
            }
            self.game.hero_mut().x = saved_x;
            return;
        }
        if points::any(points::either(self.game.ground().ledge_corner))
            && self.run_ledge_hop_timer()
        {
            let sound = self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            self.game.hero_mut().action = if sound.is_multiple_of(ONE_IN) {
                doing::HOPS_AT_CORNER_TOO
            } else {
                doing::HOPS_AT_CORNER
            };
            self.hop_across();
            self.hop_off();
            self.game.hero_mut().knocked_back_for = 0;
            return;
        }
        if points::any(points::second(self.game.ground().ledge_up))
            && !points::any(self.game.ground().ledge_up)
            && !points::any(points::either(self.game.ground().ledge_corner))
            && self.game.hero().action != doing::HOPS_UP_ASKEW
            && self.run_ledge_hop_timer()
        {
            self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            self.link_cancel_dash();
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            self.link_find_valid_landing_tile_diagonal_north();
            return;
        }
        if points::any(self.game.ground().ledge_down_side)
            && !points::any(self.game.ground().ledge_up)
            && !points::any(points::either(self.game.ground().ledge_corner))
            && self.run_ledge_hop_timer()
        {
            self.hop_across();
            self.hop_off();
            self.game.hero_mut().action = doing::HOPS_DOWN_ASKEW;
            self.game.hero_mut().knocked_back_for = 0;
            return;
        }
        if self.game.work().walls & 2 == 0 && points::at_end(self.game.work().slopes) {
            let skip =
                self.game.hero().is_running != 0 && self.game.hero().facing & faces::LEFT == 0;
            if !skip || self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0 {
                self.flag_moving_into_slopes_x();
                if self.game.hero().slides_along & way::ALL != 0 {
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
            if self.game.hero().gait == gait::ON_STAIRS {
                self.game.hero_mut().gait = 0
            }
        }
        self.handle_pushing_bonking_snaps_x()
    }

    pub(super) fn handle_moving_push_blocks(&mut self, horizontal: bool) {
        /// The bit of the last block.
        const FIRST: u16 = 1 << (u16::BITS - 1);
        /// Dots within a block, which is two tiles wide.
        const IN_BLOCK: u16 = 2 * TILE - 1;
        if self.game.scene().indoors == 0
            || !matches!(
                self.game.room().collision,
                floors::ONE | floors::WATER_MOVES
            ) && self.game.hero().layer != 0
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
                for object in (0..u16::BITS as u8).rev() {
                    if scan & FIRST != 0 {
                        let slot = self.find_free_moving_block_slot(object);
                        if slot != NONE {
                            self.game.work_mut().walls = u16::from(slot);
                            if !self.initialize_push_block(slot, object * 2) {
                                self.sprite_dungeon_draw_single_push_block(slot * 2);
                                self.game.work_mut().walls = points::LAST;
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
                                    coord.wrapping_sub(subtract as u16) & IN_BLOCK;
                            }
                        }
                    }
                    scan <<= 1;
                }
            }
        }
        self.game.hero_mut().grave_push_delay = BLOCK_FOR
    }

    pub(super) fn find_free_moving_block_slot(&mut self, object: u8) -> u8 {
        if self.game.movables().held[0x1] == 0 {
            self.game.movables_mut().held[0x1] = object.wrapping_add(1);
            1
        } else if self.game.movables().held[0] == 0 {
            self.game.movables_mut().held[0] = object.wrapping_add(1);
            0
        } else {
            NONE
        }
    }

    pub(super) fn initialize_push_block(&mut self, slot: u8, object_index: u8) -> bool {
        /// A place has its column and its row, each times two.
        const COLUMN: u16 = (ROOM_TILES - 1) * 2;
        const ROW: u16 = COLUMN * ROOM_TILES;
        /// Where the half of the room begins that a place is in.
        const HALVES: u16 = !(HALF_ROOM - 1);
        let object = usize::from(object_index >> 1);
        let pos = self.game.movables().places[object];
        let x = ((pos & COLUMN) / 2 * TILE).wrapping_add(self.game.room().corner_x & HALVES);
        let y = ((pos & ROW) / (2 * ROOM_TILES) * TILE)
            .wrapping_add(self.game.room().corner_y & HALVES);
        self.game.movables_mut().start_push(usize::from(slot), x, y);
        if self.game.room().tags[0] != tag::BEATEN_FREES_BLOCK
            && self.game.movables().states[object] == 0
            && !self.push_block_attempt_to_push_the_block(0, x, y)
        {
            self.runtime.ancilla_sfx2_near(self.game, act::PUSHES);
            self.game.movables_mut().states[object] = 1;
            return false;
        }
        self.game.movables_mut().held[usize::from(slot)] = 0;
        true
    }

    pub fn push_block_attempt_to_push_the_block(&self, what: u8, x: u16, y: u16) -> bool {
        const Y0: [i8; towards::COUNT] = [-4, 20, 4, 4];
        const Y1: [i8; towards::COUNT] = [-4, 20, 12, 12];
        const X0: [i8; towards::COUNT] = [4, 4, -4, 20];
        const X1: [i8; towards::COUNT] = [12, 12, -4, 20];
        let index = usize::from(
            what.wrapping_mul(towards::COUNT as u8)
                .wrapping_add(self.game.hero().moves_towards),
        );
        let mask = self.game.room().tile_mask;
        for (dx, dy) in [(X0[index], Y0[index]), (X1[index], Y1[index])] {
            let new_x = (add_i8(x, dx) & mask) / TILE;
            let new_y = add_i8(y, dy) & mask;
            let tile = self.push_block_get_target_tile_flag(new_x, new_y);
            if PUSH_BLOCK_TILE_SOLID[usize::from(tile)] != 0 && tile != ground::SHALLOW_WATER {
                return true;
            }
        }
        false
    }

    pub(super) fn push_block_get_target_tile_flag(&self, x: u16, y: u16) -> u8 {
        let index = usize::from(
            (y & !IN_TILE)
                .wrapping_mul(ROOM_TILES / TILE)
                .wrapping_add(x % ROOM_TILES),
        ) + if self.game.hero().layer != 0 {
            Tiles::FRONT
        } else {
            0
        };
        self.game.tiles().kinds[index]
    }

    pub(super) fn handle_spike_rebound(&mut self, horizontal: bool) -> bool {
        /// The half of a tile that is further along.
        const FAR_HALF: u16 = TILE / 2;
        if !points::any(self.game.ground().spikes) {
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
                    coord & FAR_HALF == 0
                } else {
                    coord & FAR_HALF != 0
                }
            } else if direction == 0 {
                coord & FAR_HALF == 0
            } else {
                coord & FAR_HALF != 0
            };
            if on_edge {
                self.game.hero_mut().damage = HEART;
                self.link_cancel_dash();
                if !horizontal || self.game.scene().indoors != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_apply_tile_rebound();
                return true;
            }
        } else {
            self.game.work_mut().walls = self.game.work().walls & !u16::from(u8::MAX)
                | u16::from(self.game.ground().spikes) & points::ALL
        }
        false
    }

    pub(super) fn handle_pushing_bonking_snaps_y(&mut self) {
        let r14 = self.game.work().walls;
        if points::any(r14) {
            let mut reached_nudge = false;
            if self.game.hero().action == doing::SWIMS {
                if self.game.room().floor_speed_y.to_le_bytes()[0] == 0 {
                    self.reset_all_acceleration()
                }
                if self.game.hero().slants != 0 {
                    self.link_add_in_velocity_y_falling();
                    reached_nudge = true;
                }
            }
            if !reached_nudge {
                if r14 & 2 != 0 || points::at_both_ends(r14) {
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
                if points::at_both_ends(r14) {
                    self.link_bonk_and_smash();
                    self.repel_dash()
                } else {
                    let vel = self.game.hero().step_y.cast_unsigned();
                    let tt = if points::at_last(r14) {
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
                        if self.game.hero().x & IN_TILE != 0 {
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
            self.game.hero_mut().pushes = self.game.hero().pushes & !push::WALLS
        }
        self.reset_push_timer_and_drag()
    }

    pub(super) fn handle_pushing_bonking_snaps_x(&mut self) {
        let r14 = self.game.work().walls;
        if points::any(r14) {
            if self.game.hero().action == doing::SWIMS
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
            if points::all(r14) {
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
                if points::at_both_ends(r14) {
                    self.link_bonk_and_smash();
                    self.repel_dash()
                } else {
                    let vel = self.game.hero().step_x.cast_unsigned();
                    let tt = if points::at_last(r14) {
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
                        if self.game.hero().y & IN_TILE != 0 {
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
            self.game.hero_mut().pushes &= !push::WALLS
        }
        self.reset_push_timer_and_drag()
    }

    pub(super) fn reset_push_timer_and_drag(&mut self) {
        self.game.hero_mut().push_delay = PUSHES_FOR;
        self.game.hero_mut().pushes = self.game.hero().pushes & !2
    }

    pub(super) fn update_drag_state(&mut self) -> bool {
        /// Turns what is a wall into what sounds hollow.
        const HOLLOW: u8 = push::HOLLOW / push::WALL;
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
            let bits = if points::second(self.game.ground().misc) & 2 != 0 {
                self.game.hero().tile_layers * HOLLOW
            } else {
                self.game.hero().tile_layers
            };
            self.game.hero_mut().pushes |= bits
        }
        false
    }

    pub(super) fn link_bonk_and_smash(&mut self) {
        if self.game.hero().is_running != 0
            && self.game.hero().dash_count != RUN_BEGINS
            && points::any(points::second(self.game.ground().breaks_when_run_into))
        {
            for second in [false, true] {
                if let Some((tile, x, y)) =
                    self.runtime.overworld_smash_rock_pile(self.game, second)
                    && let Some(kind) = ground::LIFTABLE.iter().position(|&value| value == tile)
                {
                    if matches!(tile, ground::BUSH | ground::DARK_BUSH) {
                        self.runtime.ancilla_sfx3_near(self.game, noise::BREAKS)
                    }
                    self.runtime
                        .sprite_spawn_immediately_smashed_terrain(self.game, kind as u8, x, y)
                }
            }
        }
    }

    pub(super) fn handle_nudging(&mut self, amount: i8) {
        const Y0: [u16; 2 * towards::COUNT] = [8, 8, 23, 23, 8, 23, 8, 23];
        const X0: [u16; 2 * towards::COUNT] = [0, 15, 0, 15, 0, 0, 15, 15];
        const Y1: [u16; 2 * towards::COUNT] = [23, 23, 8, 8, 8, 23, 8, 23];
        const X1: [u16; 2 * towards::COUNT] = [0, 15, 0, 15, 15, 15, 0, 0];
        let direction = self.game.hero().moves_towards;
        // Two for each way: one if a wall is at the last point, and one if not.
        let index =
            usize::from(direction) * 2 + usize::from(!points::at_last(self.game.work().walls));
        self.game.ground_mut().pit = 0;
        self.runtime.tile_detect_reset_state(self.game);
        let mask = self.game.room().tile_mask;
        let y0 = self.game.hero().y.wrapping_add(Y0[index]) & mask;
        let x0 = (self.game.hero().x.wrapping_add(X0[index]) & mask) / TILE;
        let y1 = self.game.hero().y.wrapping_add(Y1[index]) & mask;
        let x1 = (self.game.hero().x.wrapping_add(X1[index]) & mask) / TILE;
        self.runtime.tile_detection_execute(self.game, x0, y0, 1);
        self.runtime.tile_detection_execute(self.game, x1, y1, 2);
        if points::at_pair(self.game.work().walls | u16::from(self.game.ground().ledge_up))
            || points::at_pair(points::either(
                self.game.ground().ledge_across | self.game.ground().ledge_corner,
            ))
        {
            if direction & way::LEFT != 0 {
                self.game.hero_mut().y = add_i8(self.game.hero().y, -amount)
            } else {
                self.game.hero_mut().x = add_i8(self.game.hero().x, -amount)
            }
        }
    }

    pub(super) fn link_add_in_velocity_y_falling(&mut self) {
        // Integer promotion in the C expression preserves a negative offset.
        // Treating it as `u8` turns -6 into 250 and crosses a coordinate page.
        let delta = (self.game.ground().probes[0] & IN_TILE).cast_signed()
            - if (self.game.hero().step_y) < 0 {
                TILE.cast_signed()
            } else {
                0
            };
        self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(-delta)
    }

    pub(super) fn calculate_snap_scratch_y(&mut self) {
        let mut vel = self.game.hero().step_y.cast_unsigned();
        if points::at_last(self.game.work().walls) {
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
        if !points::any(points::either(r14)) {
            self.game.hero_mut().in_doorway = 0;
            return;
        }
        let high_half = self.game.hero().x_low() >= HALF;
        let delta = if high_half { -1 } else { 1 };
        if self.game.hero().keeps_facing & 1 == 0 {
            self.game.hero_mut().facing = if high_half { faces::LEFT } else { faces::RIGHT }
        }
        self.game.hero_mut().x = add_i8(self.game.hero().x, delta)
    }

    pub(super) fn snap_on_x(&mut self) {
        let x = self.game.hero().x;
        let delta = (x & IN_TILE).wrapping_sub(if (self.game.hero().step_x) < 0 {
            TILE
        } else {
            0
        });
        self.game.hero_mut().x = x.wrapping_sub(delta)
    }

    pub(super) fn calculate_snap_scratch_x(&mut self) {
        let mut vel = self.game.hero().step_x;
        if points::at_last(self.game.work().walls) {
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
        let low = (points::either(r14) & points::CORNERS) as u8;
        if !points::any(low) {
            self.game.hero_mut().in_doorway = 0;
            return low as i8;
        }
        let high_half = self.game.hero().y_low() >= HALF;
        let mut vel = self.game.hero().step_x;
        if high_half {
            if vel >= 0 {
                vel = vel.wrapping_neg()
            }
        } else if vel < 0 {
            vel = vel.wrapping_neg()
        }
        if self.game.hero().keeps_facing & 1 == 0 {
            self.game.hero_mut().facing = if high_half { faces::UP } else { faces::DOWN }
        }
        self.game.hero_mut().y = add_i8(self.game.hero().y, vel);
        vel
    }

    pub(super) fn link_apply_tile_rebound(&mut self) {
        const TURNS: u8 = 24;
        const UP: u8 = 36;
        const Y: [i8; towards::COUNT] = [24, -24, 0, 0];
        const X: [i8; towards::COUNT] = [0, 0, 24, -24];
        const SW11_Y: [u16; towards::COUNT] = [1, 0, 0, 0];
        const SW11_X: [u16; towards::COUNT] = [0, 0, 1, 0];
        const SW7_Y: [u16; 2 * towards::COUNT] = [384, 384, 0, 0, 256, 256, 0, 0];
        const SW7_X: [u16; 2 * towards::COUNT] = [0, 0, 384, 384, 0, 0, 256, 256];
        let direction = self.game.hero().moves_towards as usize;
        self.game.hero_mut().speed_y = (Y[direction] as u8).cast_signed();
        self.game.hero_mut().speed_x = (X[direction] as u8).cast_signed();
        self.game.hero_mut().knocked_back_for = TURNS;
        self.game.hero_mut().speed_z = UP.cast_signed();
        self.game.hero_mut().recoil_speed_z = UP;
        let moving = self.game.hero().on_ice;
        if moving != 0 {
            self.game.hero_mut().carried_direction = towards::WAYS[direction];
            self.game.hero_mut().direction = towards::WAYS[direction];
            self.game
                .set_swim_direction_selector(SwimAxis::Vertical, SW11_Y[direction]);
            self.game
                .set_swim_direction_selector(SwimAxis::Horizontal, SW11_X[direction]);
            let index = (moving as usize - 1) * towards::COUNT + direction;
            self.game.set_swim_speed(SwimAxis::Vertical, SW7_Y[index]);
            self.game.set_swim_speed(SwimAxis::Horizontal, SW7_X[index])
        }
        self.game.hero_mut().recoil = recoil::THROWN_BACK;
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
                .tile_detect_movement_x(self.game, towards::by_speed_across(x_vel as i8));
            if points::at_end(self.game.work().slopes) {
                self.flag_moving_into_slopes_x();
                if self.game.hero().slides_along & way::ALL != 0 {
                    let xd = self.game.hero().x.wrapping_sub(old_x) as u8;
                    self.game.hero_mut().x = old_x;
                    self.game.hero_mut().step_x = xd.cast_signed();
                    self.runtime
                        .tile_detect_movement_y(self.game, towards::by_speed_down(y_vel as i8));
                    if points::at_end(self.game.work().slopes) {
                        self.flag_moving_into_slopes_y();
                        if self.game.hero().slides_along & way::ALL != 0 {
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
