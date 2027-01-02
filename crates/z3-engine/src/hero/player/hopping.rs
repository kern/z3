//! Hopping off ledges, in and out of water.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_hop_hopping_south_ow(&mut self) {
        self.game.hero_mut().moves_towards = 1;
        self.game.hero_mut().keeps_facing = 0;
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().wades_in = 0;
        if self.game.hero().knocked_back_for == 0 && self.game.hero().jump_speed_z == 0 {
            self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            self.link_hop_find_tile_to_land_on_south();
            if self.game.scene().indoors == 0 {
                self.game.hero_mut().layer = 2
            }
        }
        self.game.hero_mut().speed_z = self.game.hero().jump_speed_z.cast_signed();
        self.game.hero_mut().recoil_speed_z = self.game.hero().jump_speed_z_first;
        self.game.hero_mut().z = self.game.hero().jump_z;
        self.game.hero_mut().speed_z = self
            .game
            .hero()
            .speed_z
            .cast_unsigned()
            .wrapping_sub(2)
            .cast_signed();
        self.link_move_position();
        if (self.game.hero().speed_z) < 0 {
            if self.game.hero().speed_z < FALLS_AT_MOST {
                self.game.hero_mut().speed_z = FALLS_AT_MOST
            }
            if self.game.hero().z >= LANDED {
                self.game.hero_mut().z = 0;
                self.link_splash_upon_landing();
                if self.game.hero().pit_state != 0 {
                    self.game.hero_mut().action = doing::FALLS
                }
                if self.game.hero().action != doing::SWIMS
                    && self.game.hero().action != doing::FALLS
                    && self.game.hero().in_deep_water == 0
                {
                    self.runtime.ancilla_sfx2_near(self.game, act::LANDS);
                }
                self.game.hero_mut().untouchable = 0;
                self.game.camera_mut().follows_height = 0;
                self.game.hero_mut().recoil = 0;
                self.game.hero_mut().speed_z = -1;
                self.game.hero_mut().z = Hero::ON_GROUND;
                self.game.hero_mut().knocked_back_for = 0;
                if self.game.scene().indoors == 0 {
                    self.game.hero_mut().layer = 0
                }
            } else {
                self.game.hero_mut().step_y =
                    (self.game.hero().jump_z.wrapping_sub(self.game.hero().z) as u8).cast_signed()
            }
        } else {
            self.game.hero_mut().step_y =
                (self.game.hero().jump_z.wrapping_sub(self.game.hero().z) as u8).cast_signed()
        }
        self.game.hero_mut().jump_speed_z = self.game.hero().speed_z.cast_unsigned();
        self.game.hero_mut().jump_speed_z_first = self.game.hero().recoil_speed_z;
        self.game.hero_mut().jump_z = self.game.hero().z
    }

    pub fn link_state_handling_jump(&mut self) {
        self.game.hero_mut().speed_z = self.game.hero().jump_speed_z.cast_signed();
        self.game.hero_mut().recoil_speed_z = self.game.hero().jump_speed_z_first;
        let height = self.game.hero().jump_z_low();
        self.game.hero_mut().set_z_low(height);
        let vz = self.game.hero().speed_z.cast_unsigned().wrapping_sub(2);
        self.game.hero_mut().speed_z = vz.cast_signed();
        self.link_move_position();
        if (vz as i8) < 0 {
            if vz.cast_signed() < FALLS_AT_MOST {
                self.game.hero_mut().speed_z = FALLS_AT_MOST;
            }
            if self.game.hero().z_low() >= LANDED as u8 {
                self.game.hero_mut().z = 0;
                if matches!(
                    self.game.hero().action,
                    doing::HOPS_ACROSS | doing::HOPS_DOWN_ASKEW
                ) {
                    self.tile_detect_main_handler(looks::BELOW);
                    if self.game.ground().deep_water & 1 != 0 {
                        self.game.hero_mut().action = doing::SWIMS;
                        self.link_set_to_deep_water();
                        self.link_reset_sword_and_item_usage();
                        self.runtime
                            .ancilla_add_splash(self.game, effect::SPLASH, 0);
                    } else if self.game.ground().pit & 1 != 0 {
                        self.game.hero_mut().fall_delay = FALL_TURNS;
                        self.game.hero_mut().fall_step = 0;
                        self.game.hero_mut().pit_state = 1;
                        self.game.hero_mut().action = doing::FALLS;
                        self.link_finish_jump_landing();
                        return;
                    }
                }
                self.link_splash_upon_landing();
                if self.game.hero().action != doing::SWIMS && self.game.hero().in_deep_water == 0 {
                    self.runtime.ancilla_sfx2_near(self.game, act::LANDS);
                }
                self.link_finish_jump_landing();
                return;
            }
        }
        self.game.hero_mut().step_y = self
            .game
            .hero()
            .jump_z_low()
            .wrapping_sub(self.game.hero().z_low())
            .cast_signed();
        self.game.hero_mut().jump_speed_z = self.game.hero().speed_z.cast_unsigned();
        self.game.hero_mut().jump_speed_z_first = self.game.hero().recoil_speed_z;
        let height = self.game.hero().z_low();
        self.game.hero_mut().set_jump_z_low(height);
    }

    pub(super) fn link_finish_jump_landing(&mut self) {
        if self.game.hero().action != doing::SWIMS || self.game.hero().looks_like_bunny == 0 {
            self.game.hero_mut().untouchable = 0;
        }
        self.game.camera_mut().follows_height = 0;
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().z = Hero::ON_GROUND;
        self.game.hero_mut().knocked_back_for = 0;
        if self.game.scene().indoors == 0 {
            self.game.hero_mut().layer = 0;
        }
        self.game.hero_mut().jump_speed_z = self.game.hero().speed_z.cast_unsigned();
        self.game.hero_mut().jump_speed_z_first = self.game.hero().recoil_speed_z;
        let height = self.game.hero().z_low();
        self.game.hero_mut().set_jump_z_low(height);
    }

    pub fn link_state_hopping_horizontally_ow(&mut self) {
        self.game.hero_mut().direction = if (self.game.hero().speed_x) < 0 {
            way::DOWN | way::LEFT
        } else {
            way::DOWN | way::RIGHT
        };
        self.game.hero_mut().keeps_facing = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().wades_in = 0;
        self.link_state_handling_jump();
    }

    pub fn link_state_0f(&mut self) {
        panic!("unreachable player state 0x0f")
    }

    pub fn link_state_hopping_diagonally_up_ow(&mut self) {
        self.game.hero_mut().wades_in = 0;
        self.player_change_z(2);
        self.link_move_position();
        if (self.game.hero().z_low() as i8) < 0 {
            self.link_splash_upon_landing();
            if self.game.hero().action != doing::SWIMS && self.game.hero().in_deep_water == 0 {
                self.runtime.ancilla_sfx2_near(self.game, act::LANDS);
            }
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().speed_z = -1;
            self.game.hero_mut().z = Hero::ON_GROUND;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().keeps_facing = 0;
        }
    }

    pub fn link_state_hopping_diagonally_down_ow(&mut self) {
        const VX: [u8; 24] = [
            4, 4, 4, 10, 10, 10, 11, 18, 18, 18, 20, 20, 20, 20, 22, 22, 26, 26, 26, 26, 28, 28,
            28, 28,
        ];
        let direction = towards::by_speed_across(self.game.hero().speed_x);
        self.game.hero_mut().moves_towards = direction;
        self.game.hero_mut().keeps_facing = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().wades_in = 0;
        if self.game.hero().knocked_back_for == 0 && self.game.hero().jump_speed_z == 0 {
            self.game.hero_mut().moves_towards = 1;
            let old_x = self.game.hero().x;
            self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
            self.link_hop_find_landing_spot_diagonally_down();
            self.game.hero_mut().x = old_x;
            let distance = self.game.hero().y.wrapping_sub(self.game.hero().landing_y);
            let velocity = VX[usize::from(distance / TILE).min(VX.len() - 1)];
            self.game.hero_mut().speed_x = (if direction != 2 {
                velocity
            } else {
                0u8.wrapping_sub(velocity)
            })
            .cast_signed();
            if self.game.scene().indoors == 0 {
                self.game.hero_mut().layer = 2;
            }
        }
        self.link_state_handling_jump();
    }

    pub fn link_splash_upon_landing(&mut self) {
        if self.game.hero().looks_like_bunny != 0 {
            if self.game.hero().in_deep_water != 0 {
                self.runtime
                    .ancilla_add_splash(self.game, effect::SPLASH, 0);
                self.link_state_bunny_recache();
                return;
            }
            self.game.hero_mut().action = if self.game.hero_keeps_shape() {
                doing::IS_BUNNY_FOR_NOW
            } else {
                doing::IS_BUNNY
            }
        } else if self.game.hero().in_deep_water != 0 {
            if self.game.hero().action != doing::HOPS {
                self.runtime
                    .ancilla_add_splash(self.game, effect::SPLASH, 0);
            }
            self.link_force_unequip_cape_quietly();
            self.game.hero_mut().action = doing::SWIMS
        } else {
            self.game.hero_mut().action = doing::STANDS
        }
    }

    pub(super) fn run_ledge_hop_timer(&mut self) -> bool {
        let mut result = false;
        if self.game.hero().recoil != 1 {
            if self.game.hero().is_running == 0 {
                let timer = self.game.hero().ledge_delay.wrapping_sub(1);
                self.game.hero_mut().ledge_delay = timer;
                if (timer as i8) < 0 {
                    self.game.hero_mut().ledge_delay = LEDGE_FOR;
                    return true;
                }
            } else {
                result = true
            }
        }
        self.game.hero_mut().y = self.game.hero().previous_y;
        self.game.hero_mut().x = self.game.hero().previous_x;
        self.game.hero_mut().fraction_y = 0;
        self.game.hero_mut().fraction_x = 0;
        result
    }

    pub(super) fn link_hop_in_or_out_of_water_y(&mut self) {
        const IN_AIR: u8 = 16;
        const VELOCITY: [i8; 3] = [24, 16, 16];
        const VELOCITY_Z: [u8; 3] = [36, 24, 24];
        let index = if self.game.scene().indoors == 0 {
            2
        } else if self.game.hero().changes_layer != 0 {
            0
        } else {
            self.game.display().blend_layers as usize
        };
        let mut velocity = VELOCITY[index];
        if self.game.hero().moves_towards == 0 {
            velocity = -velocity
        }
        self.game.hero_mut().speed_y = (velocity as u8).cast_signed();
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_z = VELOCITY_Z[index].cast_signed();
        self.game.hero_mut().recoil_speed_z = VELOCITY_Z[index];
        self.game.hero_mut().z = 0;
        self.game.hero_mut().knocked_back_for = IN_AIR;
        if self.game.hero().recoil != 2 {
            self.game.hero_mut().recoil = 1;
            self.game.hero_mut().electrocuted = 0
        }
        self.game.hero_mut().action = doing::HOPS
    }

    pub(super) fn link_hop_in_or_out_of_water_x(&mut self) {
        const IN_AIR: u8 = 16;
        const VELOCITY: [i8; 3] = [28, 24, 16];
        const VELOCITY_Z: [u8; 3] = [32, 24, 24];
        let index = if self.game.scene().indoors == 0 {
            2
        } else if self.game.hero().changes_layer != 0 {
            0
        } else {
            self.game.display().blend_layers as usize
        };
        let mut velocity = VELOCITY[index];
        if self.game.hero().moves_towards & 1 == 0 {
            velocity = -velocity
        }
        self.game.hero_mut().speed_x = (velocity as u8).cast_signed();
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().speed_z = VELOCITY_Z[index].cast_signed();
        self.game.hero_mut().recoil_speed_z = VELOCITY_Z[index];
        self.game.hero_mut().knocked_back_for = IN_AIR;
        if self.game.hero().recoil != 2 {
            self.game.hero_mut().recoil = 1;
            self.game.hero_mut().electrocuted = 0
        }
        self.game.hero_mut().action = doing::HOPS
    }

    pub(super) fn outdoor_water_recoil_y(&mut self) {
        self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
        self.restore_safe_coordinates();
        self.game.hero_mut().untouchable = 1;
        self.link_hop_in_or_out_of_water_y()
    }

    pub(super) fn link_hop_find_tile_to_land_on_south(&mut self) {
        const Y: [i8; 2] = [-8, 8];
        const Y2: [i8; 2] = [-16, 16];
        let original = self.game.hero().y;
        self.game.hero_mut().landing_y = original;
        self.game.hero_mut().step_y =
            (original.wrapping_sub(u16::from(self.game.hero().safe_y_low)) as u8).cast_signed();
        loop {
            let direction = self.game.hero().moves_towards as usize;
            self.game.hero_mut().y = add_i8(self.game.hero().y, Y[direction]);
            self.runtime
                .tile_detect_movement_y(self.game, direction as u8);
            let tiles = self.game.ground().plain
                | u16::from(self.game.ground().pit)
                | self.game.ground().rubble
                | self.game.ground().grass
                | self.game.ground().deep_water;
            if points::all(tiles) {
                break;
            }
        }
        if points::any(self.game.ground().deep_water) {
            self.game.hero_mut().in_deep_water = 1;
            if self.game.hero().recoil != recoil::HOPS_IN_WATER {
                self.game.hero_mut().recoil = 2
            }
            self.game.hero_mut().carried_direction = self.game.hero().last_direction;
            self.link_reset_swimming_state();
            self.game.hero_mut().grabs_wall = 0;
            self.game.hero_mut().gait = 0
        }
        if points::any(self.game.ground().pit) {
            self.game.hero_mut().fall_delay = FALL_TURNS;
            self.game.hero_mut().fall_step = 0;
            self.game.hero_mut().pit_state = 1
        }
        let direction = self.game.hero().moves_towards as usize;
        self.game.hero_mut().y = add_i8(self.game.hero().y, Y2[direction]);
        let y = self.game.hero().y;
        self.game.hero_mut().safe_y_low = y as u8;
        self.game.hero_mut().safe_y_high = y.to_le_bytes()[1];
        self.game.hero_mut().knocked_back_for = 1;
        let z = if self.game.hero().z_low() >= LANDED as u8 {
            0
        } else {
            self.game.hero().z_low()
        };
        let z = y.wrapping_sub(original).wrapping_add(u16::from(z));
        self.game.hero_mut().z = z;
        self.game.hero_mut().jump_z = z
    }

    pub(super) fn link_hopping_horizontally_find_tile_y(&mut self) {
        /// The speeds are for every so much of the speed before.
        const SPEEDS: u8 = 16;
        const Y: [i8; 2] = [-8, 8];
        const Y2: [i8; 2] = [-16, 16];
        const VEL_Z: [u8; 8] = [32, 32, 32, 40, 48, 56, 64, 72];
        const VEL_X: [u8; 8] = [16, 28, 28, 28, 28, 28, 28, 28];
        let original = self.game.hero().y;
        self.game.hero_mut().landing_y = original;
        self.game.hero_mut().step_y =
            (original.wrapping_sub(u16::from(self.game.hero().safe_y_low)) as u8).cast_signed();
        let direction = self.game.hero().moves_towards as usize;
        self.game.hero_mut().y = add_i8(original, Y[direction]);
        self.runtime
            .tile_detect_movement_y(self.game, direction as u8);
        let tiles = self.game.ground().plain
            | self.game.ground().rubble
            | self.game.ground().grass
            | self.game.ground().deep_water;
        if !points::all(tiles) {
            self.game.hero_mut().y = original;
            self.game.hero_mut().knocked_back_for = 1;
            let original_vel = self.game.hero().speed_x;
            let index = (original_vel.unsigned_abs() / SPEEDS) as usize;
            self.game.hero_mut().jump_speed_z = VEL_Z[index];
            self.game.hero_mut().jump_speed_z_first = VEL_Z[index];
            let vel = VEL_X[index];
            self.game.hero_mut().speed_x = (if original_vel < 0 {
                0u8.wrapping_sub(vel)
            } else {
                vel
            })
            .cast_signed()
        } else {
            self.game.hero_mut().y = add_i8(self.game.hero().y, Y2[direction]);
            let y = self.game.hero().y;
            self.game.hero_mut().safe_y_low = y as u8;
            self.game.hero_mut().safe_y_high = y.to_le_bytes()[1];
            self.game.hero_mut().knocked_back_for = 1;
            let z = if self.game.hero().z_low() == ON_GROUND {
                0
            } else {
                self.game.hero().z_low()
            };
            let z = y.wrapping_sub(original).wrapping_add(u16::from(z));
            self.game.hero_mut().jump_z = z;
            self.game.hero_mut().z = z
        }
        if points::any(self.game.ground().deep_water) {
            self.game.hero_mut().recoil = 2;
            self.enter_deep_water()
        }
    }

    pub(super) fn link_hopping_horizontally_find_tile_x(&mut self, offset: u8) -> u8 {
        /// Tiles that the hero leaps over at most, besides the first.
        const AT_MOST: u8 = 7;
        const STEP: [i8; 2] = [-8, 8];
        const FALLBACK: [i8; 2] = [-32, 32];
        const EXTRA: [i8; 2] = [-16, 16];
        const VEL_X: [u8; 24] = [
            20, 20, 20, 24, 24, 24, 24, 28, 28, 36, 36, 36, 36, 36, 36, 38, 38, 38, 38, 38, 38, 38,
            40, 40,
        ];
        const VEL_Z: [u8; 24] = [
            20, 20, 20, 20, 20, 20, 20, 24, 24, 32, 32, 32, 36, 36, 36, 38, 38, 38, 38, 38, 38, 38,
            40, 40,
        ];
        let side = usize::from(offset >> 1);
        let original = self.game.hero().x;
        self.game.hero_mut().landing_y = original;
        let mut remaining = AT_MOST;
        loop {
            self.game.hero_mut().x = add_i8(self.game.hero().x, STEP[side]);
            let direction = self.game.hero().moves_towards;
            self.runtime.tile_detect_movement_x(self.game, direction);
            let tiles = self.game.ground().plain
                | self.game.ground().rubble
                | self.game.ground().grass
                | self.game.ground().deep_water
                | u16::from(self.game.ground().pit);
            if points::all(tiles) {
                if points::all(self.game.ground().deep_water) {
                    self.game.hero_mut().in_deep_water = 1;
                    self.game.hero_mut().recoil = 2;
                    self.game.hero_mut().carried_direction = self.game.hero().last_direction;
                    self.game.hero_mut().swim_delay = 0;
                    self.game.hero_mut().gait = 0;
                    self.game.hero_mut().grabs_wall = 0;
                    self.reset_all_acceleration()
                }
                break;
            }
            if remaining == 0 {
                self.game.hero_mut().x = add_i8(original, FALLBACK[side]);
                remaining = NONE;
                break;
            }
            remaining = remaining.wrapping_sub(1);
        }
        self.game.hero_mut().x = add_i8(self.game.hero().x, EXTRA[side]);
        let distance = original.abs_diff(self.game.hero().x) / TILE;
        let mut velocity = VEL_X[distance as usize];
        if offset != 2 {
            velocity = 0u8.wrapping_sub(velocity)
        }
        self.game.hero_mut().speed_x = velocity.cast_signed();
        self.game.hero_mut().jump_speed_z = VEL_Z[distance as usize];
        self.game.hero_mut().jump_speed_z_first = VEL_Z[distance as usize];
        remaining
    }

    pub(super) fn outdoor_water_recoil_x(&mut self) {
        self.restore_safe_coordinates();
        self.game.hero_mut().untouchable = 1;
        self.link_hop_in_or_out_of_water_x();
        self.runtime.ancilla_sfx2_near(self.game, act::FALLS);
    }

    pub(super) fn restore_safe_coordinates(&mut self) {
        self.game.hero_mut().y =
            u16::from_le_bytes([self.game.hero().safe_y_low, self.game.hero().safe_y_high]);
        self.game.hero_mut().x =
            u16::from_le_bytes([self.game.hero().safe_x_low, self.game.hero().safe_x_high])
    }

    pub(super) fn link_find_valid_landing_tile_north(&mut self) {
        /// Dots from one place to look at to the next.
        const STEP: u16 = 2 * TILE;
        const DY: [u8; 32] = [
            16, 16, 20, 20, 24, 24, 28, 28, 32, 32, 36, 36, 40, 40, 44, 44, 48, 48, 48, 48, 48, 48,
            48, 48, 48, 48, 48, 48, 48, 48, 48, 48,
        ];
        const DZ: [u8; 32] = [
            24, 24, 24, 24, 28, 28, 28, 28, 32, 32, 32, 32, 36, 36, 36, 36, 40, 40, 40, 40, 44, 44,
            44, 44, 48, 48, 48, 48, 52, 52, 52, 52,
        ];
        const TIMER: [u8; 32] = [
            16, 16, 20, 20, 24, 24, 28, 28, 32, 32, 36, 36, 40, 40, 44, 44, 48, 48, 48, 48, 48, 48,
            48, 48, 48, 48, 48, 48, 48, 48, 48, 48,
        ];
        let original = self.game.hero().y;
        self.game.hero_mut().landing_y = original;
        loop {
            self.game.hero_mut().y = self.game.hero().y.wrapping_sub(STEP);
            let direction = self.game.hero().moves_towards;
            self.runtime.tile_detect_movement_y(self.game, direction);
            let tiles = self.game.ground().plain
                | self.game.ground().rubble
                | self.game.ground().grass
                | self.game.ground().deep_water;
            if points::all(tiles) {
                break;
            }
        }
        if points::any(self.game.ground().deep_water) {
            self.game.hero_mut().recoil = 1;
            self.game.hero_mut().electrocuted = 0;
            self.game.hero_mut().in_deep_water = 1;
            self.game.hero_mut().carried_direction = self.game.hero().last_direction;
            self.link_reset_swimming_state();
            self.game.hero_mut().grabs_wall = 0;
            self.game.hero_mut().gait = 0
        }
        self.game.hero_mut().y = self.game.hero().y.wrapping_sub(STEP);
        let distance = original.wrapping_sub(self.game.hero().y);
        self.game.hero_mut().landing_y = distance;
        self.game.hero_mut().y = original;
        let index = usize::from(distance as u8 / TILE as u8);
        let mut dy = DY[index] as i8;
        if self.game.hero().moves_towards == 0 {
            dy = -dy
        }
        self.game.hero_mut().speed_y = (dy as u8).cast_signed();
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_z = DZ[index].cast_signed();
        self.game.hero_mut().recoil_speed_z = DZ[index];
        self.game.hero_mut().z = 0;
        self.game.hero_mut().knocked_back_for = TIMER[index];
        self.game.hero_mut().recoil = 2;
        self.game.hero_mut().electrocuted = 0;
        self.game.hero_mut().action = doing::HOPS
    }

    pub(super) fn link_find_valid_landing_tile_diagonal_north(&mut self) {
        const DX: [u8; 32] = [
            8, 8, 8, 8, 16, 16, 16, 16, 24, 24, 24, 24, 16, 16, 16, 16, 8, 20, 20, 20, 24, 24, 24,
            24, 28, 28, 28, 28, 32, 32, 32, 32,
        ];
        const DY: [u8; 32] = [
            8, 8, 8, 8, 16, 16, 20, 20, 24, 24, 24, 24, 32, 32, 32, 32, 8, 20, 20, 20, 24, 24, 24,
            24, 28, 28, 28, 28, 32, 32, 32, 32,
        ];
        const DZ: [u8; 32] = [
            32, 32, 32, 32, 32, 32, 32, 32, 36, 36, 36, 36, 40, 40, 40, 40, 32, 40, 40, 40, 44, 44,
            44, 44, 48, 48, 48, 48, 52, 52, 52, 52,
        ];
        let saved_y_safe = self.game.hero().safe_y_low;
        let saved_x = self.game.hero().x;
        let direction = self.game.hero().moves_towards;
        self.game.hero_mut().speed_x = if direction != 2 { 1 } else { -1 };
        self.game.hero_mut().moves_towards = 0;
        self.link_hop_find_landing_spot_diagonally_down();
        self.game.hero_mut().x = saved_x;
        self.game.hero_mut().safe_y_low = saved_y_safe;
        let original_y = self.game.hero().landing_y;
        let distance = original_y.wrapping_sub(self.game.hero().y);
        let index = usize::from(distance / TILE);
        self.game.hero_mut().y = original_y;
        self.game.hero_mut().speed_y = 0u8.wrapping_sub(DY[index]).cast_signed();
        self.game.hero_mut().speed_x = (if direction != 2 {
            DX[index]
        } else {
            0u8.wrapping_sub(DX[index])
        })
        .cast_signed();
        self.game.hero_mut().speed_z = DZ[index].cast_signed();
        self.game.hero_mut().recoil_speed_z = DZ[index];
        self.game.hero_mut().z = 0;
        self.game.hero_mut().set_jump_z_low(0);
        self.game.hero_mut().recoil = 2;
        self.game.hero_mut().electrocuted = 0;
        self.game.hero_mut().action = doing::HOPS_UP_ASKEW
    }

    pub(super) fn link_hop_find_landing_spot_diagonally_down(&mut self) {
        const DX: [i8; 2] = [-8, 8];
        const DY: [i8; 2] = [-9, 9];
        const BITS: [u8; 2] = [6, 3];
        const DY2: [i8; 2] = [-24, 24];
        let original = self.game.hero().y;
        self.game.hero_mut().landing_y = original;
        self.game.hero_mut().step_y =
            (original.wrapping_sub(u16::from(self.game.hero().safe_y_low)) as u8).cast_signed();
        let bits = loop {
            let side = usize::from((self.game.hero().speed_x) >= 0);
            self.game.hero_mut().x = add_i8(self.game.hero().x, DX[side]);
            let direction = self.game.hero().moves_towards as usize;
            self.game.hero_mut().y = add_i8(self.game.hero().y, DY[direction]);
            self.runtime
                .tile_detect_movement_y(self.game, direction as u8);
            let bits = BITS[side];
            let tiles = self.game.ground().plain
                | self.game.ground().rubble
                | self.game.ground().grass
                | self.game.ground().deep_water;
            if tiles as u8 & bits == bits {
                break bits;
            }
        };
        if self.game.ground().deep_water as u8 & bits != 0 {
            self.game.hero_mut().in_deep_water = 1;
            self.game.hero_mut().recoil = 2;
            self.game.hero_mut().carried_direction = self.game.hero().last_direction;
            self.link_reset_swimming_state();
            self.game.hero_mut().gait = 0;
            self.game.hero_mut().grabs_wall = 0
        }
        let direction = self.game.hero().moves_towards as usize;
        self.game.hero_mut().y = add_i8(self.game.hero().y, DY2[direction]);
        let y = self.game.hero().y;
        self.game.hero_mut().safe_y_low = y as u8;
        self.game.hero_mut().safe_y_high = y.to_le_bytes()[1];
        self.game.hero_mut().knocked_back_for = 1;
        let mirror = y
            .wrapping_sub(original)
            .wrapping_add(u16::from(self.game.hero().z_low()));
        self.game.hero_mut().jump_z = mirror;
        self.game.hero_mut().z = mirror
    }
}
