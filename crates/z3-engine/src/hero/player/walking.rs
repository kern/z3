//! Standing, walking, running and how the hero comes to a halt.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_perform_dash(&mut self) {
        /// Turns of running in place.
        const STARTS: u8 = 29;
        /// Turns until one who was shaken off comes back.
        const REJOINS: u8 = 64;
        if self.game.hero().on_platform != 0
            || self.game.hero().near_character | self.game.hero().near_effect != 0
            || self.game.hero().carries & OVERHEAD != 0
        {
            return;
        }
        self.game.hero_mut().act_buttons = 0;
        self.game.hero_mut().dash_delay = STARTS;
        self.game.hero_mut().dash_count = RUN_BEGINS;
        self.game.hero_mut().action = doing::RUNS;
        self.game.hero_mut().is_running = 1;
        self.game.hero_mut().tool_buttons &= button::SWORD;
        let hero = self.game.hero_mut();
        hero.carries = 0;
        hero.item_in_hand = 0;
        hero.pushes = 0;
        hero.slides_along = 0;
        let follower = self.game.companion().kind;
        if self
            .game
            .quest()
            .follower_shaken_off_by_dash(follower)
            .is_some()
        {
            self.game.hero_mut().gait = 0;
            self.game.companion_mut().rejoins_in = REJOINS
        }
    }

    pub fn link_state_default(&mut self) {
        self.cache_camera_properties_if_outdoors();
        if self.link_handle_bunny_transformation() {
            if self.game.hero().action == doing::IS_BUNNY {
                self.player_handler_17_bunny();
            }
            return;
        }
        self.game.hero_mut().bump_step = 0;
        if self.game.hero().recoil != 0 {
            self.handle_link_from_1d();
        } else {
            self.player_handler_00_ground_3();
        }
    }

    pub fn player_handler_00_ground_3(&mut self) {
        /// Nobody sets this bit.
        const RUNS_ANYWAY: u8 = 0x20;
        self.applied_movement_to_camera = false;
        self.game.hero_mut().z = Hero::ON_GROUND;
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().recoil_bounces = 0;
        if !self.link_handle_toss() {
            self.link_handle_a_press();
            if self.game.hero().carries | self.game.hero().grabs_wall == 0
                && self.game.hero().raised_sword_pose == 0
                && self.game.hero().action != doing::RUNS
            {
                self.link_handle_y_item();
                if self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0
                    && ((self.game.scene().module == scene::MENU
                        && self.game.scene().step != opens::TEXT)
                        || matches!(
                            self.game.hero().action,
                            doing::CASTS_ETHER..=doing::CASTS_QUAKE
                        ))
                {
                    return self.stop_and_follow_with_camera();
                }
                if self.game.quest().hero_is_armed(self.game.memory()) {
                    self.link_handle_sword_cooldown();
                    if self.game.hero().action == doing::SPINS {
                        return self.stop_and_follow_with_camera();
                    }
                }
            }
        }
        self.link_handle_cape_passive_lift_check();
        if self.game.hero().knocked_back_for != 0 {
            self.game.hero_mut().slides_along = 0;
            let hero = self.game.hero_mut();
            hero.item_step = 0;
            hero.item_picture = 0;
            hero.act_buttons = 0;
            hero.lift_state = 0;
            hero.carries = 0;
            hero.grabs_wall = 0;
            self.game.hero_mut().tool_step = 0;
            if self.game.hero().tool_buttons & button::SWORD == 0 {
                self.game.hero_mut().keeps_facing &= !1;
            }
            self.link_handle_recoil_and_timer(false);
            return;
        }
        if self.game.hero().raised_sword_pose != 0 {
            self.game.hero_mut().direction = 0;
        } else if self.game.hero().is_transforming == 0
            && self.game.hero().grabs_wall & !2 == 0
            && self.game.hero().carries & !OVERHEAD == 0
            && (self.game.hero().carries & OVERHEAD == 0 || self.game.hero().lift_state & 1 == 0)
            && self.game.hero().item_in_hand == 0
            && self.game.hero().item_pose == 0
            && (self.game.hero().sword_step >= HELD_OUT
                || self.game.hero().tool_buttons & RUNS_ANYWAY != 0
                || self.game.hero().tool_buttons & button::SWORD == 0)
        {
            if self.game.hero().on_ice != 0 {
                self.game
                    .set_swim_speed_limit(SwimAxis::Vertical, SWIM_FULL);
                self.game
                    .set_swim_speed_limit(SwimAxis::Horizontal, SWIM_FULL);
                self.link_handle_swim_movements();
                return;
            }
            self.reset_all_acceleration();
            let mut direction = self.game.hero().forced_direction as u8 & way::ALL;
            if direction == 0 && self.game.hero().grabs_wall & 2 == 0 {
                direction = self.game.buttons().held & way::ALL;
                if direction == 0 {
                    let hero = self.game.hero_mut();
                    hero.step_x = 0;
                    hero.step_y = 0;
                    let hero = self.game.hero_mut();
                    hero.direction = 0;
                    hero.last_direction = 0;
                    hero.pose_step = 0;
                    self.game.hero_mut().pushes &= !push::ALL_BUT_BLOCK;
                    self.game.hero_mut().push_delay = PUSHES_FOR;
                    self.game.hero_mut().ledge_delay = LEDGE_FOR;
                }
            }
            if direction != 0 {
                self.game.hero_mut().direction = direction;
                if direction != self.game.hero().last_direction {
                    self.game.hero_mut().last_direction = direction;
                    self.game.hero_mut().slides_along = 0;
                    let hero = self.game.hero_mut();
                    hero.fraction_x = 0;
                    hero.fraction_y = 0;
                    self.game.hero_mut().pushes = 0;
                    self.game.hero_mut().push_delay = PUSHES_FOR;
                    self.game.hero_mut().ledge_delay = LEDGE_FOR;
                }
            }
        }
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        if self.game.hero().raised_sword_pose != 0 {
            self.stop_and_follow_with_camera();
        } else {
            self.follow_with_camera();
        }
    }

    pub(super) fn stop_and_follow_with_camera(&mut self) {
        self.game.hero_mut().step_y = 0;
        self.game.hero_mut().step_x = 0;
        self.follow_with_camera();
    }

    pub(super) fn follow_with_camera(&mut self) {
        self.game.hero_mut().bumps = 0;
        // Moving the picture twice in one turn puts it in the wrong place.
        if self.applied_movement_to_camera
            && self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0
        {
            return;
        }
        self.handle_indoor_camera_and_doors();
    }

    pub fn handle_link_from_1d(&mut self) {
        let hero = self.game.hero_mut();
        hero.item_in_hand = 0;
        hero.item_pose = 0;
        hero.item_step = 0;
        hero.item_picture = 0;
        hero.act_buttons = 0;
        hero.carries = 0;
        hero.lift_state = 0;
        hero.grabs_wall = 0;
        hero.pushes = 0;
        let hero = self.game.hero_mut();
        hero.tool_mark = 0;
        hero.rod_is_out = 0;
        self.game.set_u8(at::SOME_ANIMATION_TIMER_STEPS, 0);
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        self.link_reset_swimming_state();
        self.game.hero_mut().keeps_facing &= !1;
        self.game.hero_mut().set_z_high(0);
        if self.game.hero().electrocuted != 0 {
            if self.game.hero().wears_cape != 0 {
                self.link_force_unequip_cape_quietly();
            }
            self.link_reset_sword_and_item_usage();
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().swing_delay = 2;
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().direction &= !way::ALL;
            self.runtime.ancilla_sfx3_near(self.game, noise::SHOCK);
            self.game.hero_mut().action = doing::SHOCKED;
            self.link_state_zapped();
        } else {
            self.game.hero_mut().slides_along = 0;
            self.game.hero_mut().action = doing::RECOILS;
            self.link_state_recoil();
        }
    }

    pub fn link_state_exiting_dash(&mut self) {
        const SLIDES_FOR: u8 = 16;
        self.cache_camera_properties_if_outdoors();
        if self.game.buttons().held & way::ALL != 0 || self.game.hero().dash_delay >= SLIDES_FOR {
            self.game.hero_mut().dash_delay = 0;
            self.game.hero_mut().gait = 0;
            self.game.hero_mut().action = doing::STANDS;
            self.game.hero_mut().is_running = 0;
            self.game.set_swim_acceleration_mode(
                SwimAxis::Vertical,
                self.game.swim_axis(SwimAxis::Vertical).acceleration_mode() & !u16::from(u8::MAX),
            );
            if self.game.hero().sword_step < HELD_OUT {
                self.game.hero_mut().keeps_facing = 0;
            }
        } else {
            self.game.hero_mut().dash_delay = self.game.hero().dash_delay.wrapping_add(1);
        }
        self.link_handle_moving_animation_full_long_entry();
    }

    pub fn link_state_dashing(&mut self) {
        /// The sound of steps comes this often, by how far the start of the run is.
        const SOUND_MASK: [u8; 3] = [7, 15, 15];
        const PART_OF_START: u8 = 16;
        /// Later than any slide ends, so the hero halts at once.
        const AT_ONCE: u8 = 17;
        /// The way to turn to, for each set of buttons.
        const TURN: [u8; 1 << towards::COUNT] = [0, 1, 2, 0, 4, 4, 4, 0, 8, 8, 8, 0, 0, 0, 0, 0];
        self.cache_camera_properties_if_outdoors();
        if self.link_handle_bunny_transformation() {
            if self.game.hero().action == doing::IS_BUNNY {
                self.player_handler_17_bunny();
            }
            return;
        }
        if self.game.hero().is_running == 0 {
            let hero = self.game.hero_mut();
            hero.untouchable = 0;
            hero.dash_delay = 0;
            hero.gait = 0;
            hero.keeps_facing = 0;
            self.game.hero_mut().action = doing::STANDS;
            return;
        }
        if self.game.hero().tool_buttons & button::SWORD != 0
            && self.game.hero().sword_step >= HELD_OUT
        {
            self.game.hero_mut().sword_step = HELD_OUT;
        }
        self.game.hero_mut().bump_step = 0;
        if self.game.hero().recoil != 0 {
            let hero = self.game.hero_mut();
            hero.untouchable = 0;
            hero.dash_delay = 0;
            hero.gait = 0;
            hero.keeps_facing = 0;
            hero.is_running = 0;
            hero.pushes = 0;
            if self.game.hero().electrocuted != 0 {
                if self.game.hero().wears_cape != 0 {
                    self.link_force_unequip_cape_quietly();
                }
                self.link_reset_sword_and_item_usage();
                self.game.hero_mut().untouchable = 1;
                self.game.hero_mut().action_step = 0;
                self.game.hero_mut().swing_delay = 2;
                self.game.hero_mut().pose_step = 0;
                self.game.hero_mut().direction &= !way::ALL;
                self.runtime.ancilla_sfx3_near(self.game, noise::SHOCK);
                self.game.hero_mut().action = doing::SHOCKED;
                self.link_state_zapped();
            } else {
                self.game.hero_mut().action = doing::RECOILS;
                self.link_state_recoil();
            }
            return;
        }
        let countdown = self.game.hero().dash_delay;
        let mut sound = countdown;
        if sound == 0 {
            sound = self.game.hero().dash_sound_step;
            self.game.hero_mut().dash_sound_step = sound.wrapping_sub(1);
        }
        if SOUND_MASK[usize::from(countdown / PART_OF_START)] & sound == 0 {
            self.runtime.ancilla_sfx2_near(self.game, act::RUNS);
        }
        let countdown = countdown.wrapping_sub(1);
        self.game.hero_mut().dash_delay = countdown;
        if (countdown as i8) >= 0 {
            self.game.hero_mut().dash_sound_step = 0;
            if self.game.buttons().held_more & button::ACT == 0 {
                let hero = self.game.hero_mut();
                hero.pose_step = 0;
                hero.dash_delay = 0;
                hero.gait = 0;
                hero.is_running = 0;
                self.game.hero_mut().action = doing::STANDS;
                if self.game.hero().tool_buttons & button::SWORD == 0 {
                    self.game.hero_mut().keeps_facing = 0;
                }
                return;
            }
            self.runtime
                .ancilla_add_dash_dust(self.game, true, effect::DUST, 0);
            self.game.hero_mut().step_y = 0;
            self.game.hero_mut().step_x = 0;
            self.game.hero_mut().dash_count = RUN_BEGINS;
            self.game.hero_mut().gait = gait::RUNS;
            let mut d = self.game.buttons().held & way::ALL;
            if self.game.hero().tool_buttons & button::SWORD != 0
                || self.game.hero().in_doorway != 0
                || d == 0
            {
                d = towards::WAYS[usize::from(self.game.hero().facing >> 1)];
            }
            self.game.hero_mut().carried_direction = d;
            self.game.hero_mut().direction = d;
            self.game.hero_mut().last_direction = d;
            self.game.hero_mut().slides_along = 0;
            self.link_handle_moving_animation_full_long_entry();
            let ox = self.game.hero().x;
            let oy = self.game.hero().y;
            self.save_safe_return_coordinates();
            self.link_handle_moving_floor();
            self.link_apply_conveyor();
            if self.game.hero().on_platform != 0 {
                self.link_handle_velocity_and_sand_drag(ox, oy);
            }
            self.game.hero_mut().step_y = (self
                .game
                .hero()
                .y
                .wrapping_sub(u16::from(self.game.hero().safe_y_low))
                as u8)
                .cast_signed();
            self.game.hero_mut().step_x = (self
                .game
                .hero()
                .x
                .wrapping_sub(u16::from(self.game.hero().safe_x_low))
                as u8)
                .cast_signed();
            self.link_handle_cardinal_collision();
            self.handle_indoor_camera_and_doors();
            return;
        }
        self.game.hero_mut().dash_delay = 0;
        let follower = self.game.companion().kind;
        if let Some(left_behind) = self.game.quest().follower_shaken_off_by_dash(follower) {
            self.game.companion_mut().kind = left_behind;
        }
        if self.game.hero().pose_step >= RUN_PICTURES {
            self.game.hero_mut().pose_step = 0;
        }
        let dash = self.game.hero().dash_count.wrapping_sub(1);
        self.game.hero_mut().dash_count = dash.max(RUN_IS_FAST);
        self.runtime
            .ancilla_add_dash_dust(self.game, false, effect::DUST, 0);
        self.game.hero_mut().spin_step = 0;
        if !matches!(self.game.pack().sword, 0 | u8::MAX) {
            self.tile_detect_main_handler(looks::RUNS);
        }
        if self.game.quest().hero_is_armed(self.game.memory()) {
            self.game.hero_mut().tool_buttons |= button::SWORD;
            self.game.hero_mut().sword_step = HELD_OUT;
        }
        self.game.hero_mut().knocked_back_for = 0;
        let turning = self.runtime.enhanced_features0() & FEATURE_TURN_WHILE_DASHING != 0;
        let stop = if turning {
            if self.game.buttons().held_more & button::ACT == 0 {
                self.game.hero_mut().dash_delay = AT_ONCE;
                true
            } else {
                let d = TURN[usize::from(self.game.buttons().held & way::ALL)];
                if d != 0 && d != self.game.hero().last_direction {
                    self.game.hero_mut().direction = d;
                    self.game.hero_mut().last_direction = d;
                    self.game.hero_mut().carried_direction = d;
                    self.link_handle_moving_animation_full_long_entry();
                }
                false
            }
        } else {
            let d = self.game.buttons().held & way::ALL;
            d != 0 && d != towards::WAYS[usize::from(self.game.hero().facing >> 1)]
        };
        if stop {
            self.game.hero_mut().action = doing::STOPS_RUNNING;
            self.game.hero_mut().tool_buttons &= !button::SWORD;
            self.game.hero_mut().sword_step = 0;
            self.game.hero_mut().swing_delay = 0;
            self.link_state_exiting_dash();
            return;
        }
        if self.game.hero().gait == 0 && turning {
            self.game.hero_mut().gait = gait::RUNS;
        }
        let mut d = self.game.hero().forced_direction as u8 & way::ALL;
        if d == 0 {
            d = towards::WAYS[usize::from(self.game.hero().facing >> 1)];
        }
        self.game.hero_mut().direction = d;
        self.game.hero_mut().last_direction = d;
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.hero_mut().bumps = 0;
        self.handle_indoor_camera_and_doors();
    }

    pub fn sprite_repel_dash(&mut self) {
        self.game.hero_mut().moves_towards = self.game.hero().facing >> 1;
        self.repel_dash()
    }

    /// Where one who goes this way looks: up or down, if that is a part of the way.
    const fn looks_along(way: u8) -> u8 {
        if way & way::DOWN != 0 {
            faces::DOWN
        } else if way & way::UP != 0 {
            faces::UP
        } else if way & way::RIGHT != 0 {
            faces::RIGHT
        } else {
            faces::LEFT
        }
    }

    /// The same for one in a doorway, who looks only along it.
    const fn looks_through(doorway: u8, way: u8) -> u8 {
        match doorway {
            1 if way & way::DOWN != 0 => faces::DOWN,
            1 => faces::UP,
            _ if way & way::RIGHT != 0 => faces::RIGHT,
            _ => faces::LEFT,
        }
    }

    pub fn link_handle_moving_animation_full_long_entry(&mut self) {
        if self.game.hero().action == doing::SWIMS {
            self.link_handle_moving_animation_swimming();
            return;
        }
        let mut direction = self.game.hero().last_direction;
        if direction == 0 {
            return;
        }
        if self.game.hero().on_ice != 0 {
            direction = self.game.hero().carried_direction
        }
        if self.game.hero().keeps_facing == 0 {
            let doorway = self.game.hero().in_doorway;
            let facing = if self.game.hero().slants == 0 {
                Self::looks_along(direction)
            } else if doorway != 0 {
                Self::looks_through(doorway, direction)
            } else {
                if direction & towards::WAYS[usize::from(self.game.hero().facing >> 1)] != 0 {
                    self.link_handle_moving_animation_start_with_dash();
                    return;
                }
                Self::looks_along(direction)
            };
            self.game.hero_mut().facing = facing
        }
        self.link_handle_moving_animation_start_with_dash()
    }

    pub fn link_handle_moving_animation_start_with_dash(&mut self) {
        /// Turns of a picture, by where the hero looks: as usual, in haste, and when it is hard.
        const HASTE: u8 = 4;
        const HARD: u8 = 12;
        /// The same for one who walks, who has more pictures.
        const WALK_HASTE: u8 = 8;
        const BUNNY_PICTURES: u8 = 4;
        const SLOW_DELAYS: [u8; 16] = [4, 4, 4, 4, 1, 1, 1, 1, 2, 2, 2, 2, 8, 8, 8, 8];
        const WALK_DELAYS: [u8; 24] = [
            1, 2, 3, 2, 2, 2, 3, 2, 1, 1, 2, 1, 1, 1, 2, 1, 2, 2, 3, 2, 2, 2, 3, 2,
        ];
        if self.game.hero().is_running != 0 {
            self.link_handle_moving_animation_dash();
            return;
        }
        let mut delay_index = self.game.hero().facing >> 1;
        if self.game.hero().gait == gait::LEAVES_PIT {
            delay_index = delay_index.wrapping_add(HASTE)
        } else if self.game.hero().on_ice != 0 {
            if self.game.buttons().held & way::ALL == 0 {
                self.game.hero_mut().pose_step = 0;
                return;
            }
            delay_index = delay_index.wrapping_add(HASTE)
        }

        let state = self.game.hero().action;
        if state == doing::IS_BUNNY
            || (self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0
                && state == doing::IS_BUNNY_FOR_NOW)
        {
            if self.game.hero().pose_step < BUNNY_PICTURES && self.game.hero().on_platform != 2 {
                let counter = at::count(&mut self.game.hero_mut().pose_delay);
                if counter >= SLOW_DELAYS[delay_index as usize] {
                    self.game.hero_mut().pose_delay = 0;
                    if at::count(&mut self.game.hero_mut().pose_step) == BUNNY_PICTURES {
                        self.game.hero_mut().pose_step = 0
                    }
                }
            } else {
                self.game.hero_mut().pose_step = 0
            }
            return;
        }

        if matches!(
            self.game.scene().step,
            busy::TAKES_STAIRS_NORTH | busy::TAKES_STAIRS_SOUTH
        ) {
            delay_index = HARD
        } else if self.game.scene().step != busy::TAKES_SPIRAL_STAIRS
            && self.game.hero().carries & OVERHEAD == 0
        {
            if self.game.hero().pushes & push::ALL != 0 {
                delay_index = HARD
            } else if self.game.hero().wades_in == 0 && self.game.hero().sword_step == 0 {
                let mut index = self.game.hero().pose_step;
                if self.game.hero().gait == gait::LEAVES_PIT {
                    index = index.wrapping_add(WALK_HASTE)
                }
                if self.game.hero().on_ice != 0 {
                    index = index.wrapping_add(WALK_HASTE)
                }
                if self.game.hero().on_platform == 2 {
                    return;
                }
                if at::count(&mut self.game.hero_mut().pose_delay) >= WALK_DELAYS[index as usize] {
                    self.game.hero_mut().pose_delay = 0;
                    if at::count(&mut self.game.hero_mut().pose_step) == WALK_PICTURES {
                        self.game.hero_mut().pose_step = 1
                    }
                }
                return;
            }
        }

        if self.game.hero().pose_step < RUN_PICTURES && self.game.hero().on_platform != 2 {
            if at::count(&mut self.game.hero_mut().pose_delay) >= SLOW_DELAYS[delay_index as usize]
            {
                self.game.hero_mut().pose_delay = 0;
                if at::count(&mut self.game.hero_mut().pose_step) == RUN_PICTURES {
                    self.game.hero_mut().pose_step = 0
                }
            }
        } else {
            self.game.hero_mut().pose_step = 0
        }
    }

    pub fn link_handle_moving_animation_swimming(&mut self) {
        let direction = self.game.hero().carried_direction;
        if direction == 0 || self.game.hero().keeps_facing != 0 {
            return;
        }
        let doorway = self.game.hero().in_doorway;
        let facing = if self.game.hero().slants == 0 {
            Self::looks_along(direction)
        } else if doorway != 0 {
            Self::looks_through(doorway, direction)
        } else {
            if direction & towards::WAYS[usize::from(self.game.hero().facing >> 1)] != 0 {
                return;
            }
            Self::looks_along(direction)
        };
        self.game.hero_mut().facing = facing
    }

    pub fn link_handle_moving_animation_dash(&mut self) {
        /// Turns of each picture, for each part of the run. Only the first is read.
        const PICTURES: usize = 8;
        const DASH_THRESHOLDS: [u8; 7] = [48, 36, 24, 16, 12, 8, 4];
        const DASH_DELAYS: [u8; 56] = [
            3, 3, 5, 3, 3, 3, 5, 3, 2, 2, 4, 2, 2, 2, 4, 2, 2, 2, 3, 2, 2, 2, 3, 2, 1, 1, 2, 1, 1,
            1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        ];
        const FAST_DELAYS: [u8; 7] = [1, 2, 2, 2, 2, 2, 2];
        let mut tier = DASH_THRESHOLDS.len() - 1;
        while self.game.hero().dash_delay >= DASH_THRESHOLDS[tier] && tier != 0 {
            tier -= 1
        }
        if self.game.hero().sword_step < HELD_OUT && self.game.hero().wades_in == 0 {
            if at::count(&mut self.game.hero_mut().pose_delay) >= DASH_DELAYS[tier * PICTURES] {
                self.game.hero_mut().pose_delay = 0;
                if at::count(&mut self.game.hero_mut().pose_step) == WALK_PICTURES {
                    self.game.hero_mut().pose_step = 1
                }
            }
        } else if at::count(&mut self.game.hero_mut().pose_delay) >= FAST_DELAYS[tier] {
            self.game.hero_mut().pose_delay = 0;
            if at::count(&mut self.game.hero_mut().pose_step) >= RUN_PICTURES {
                self.game.hero_mut().pose_step = 0
            }
        }
    }

    pub(super) fn repel_dash(&mut self) {
        if self.game.hero().is_running != 0 && self.game.hero().dash_count != RUN_BEGINS {
            self.link_reset_swimming_state();
            self.runtime.ancilla_add_dash_tremor(self.game);
            self.runtime.prepare_apply_rumble_to_sprites(self.game);
            if !matches!(
                self.game.sounds().effect_b & act::WHICH,
                noise::SECRET | noise::BREAKS
            ) {
                self.runtime.ancilla_sfx3_near(self.game, noise::BUMPS)
            }
            self.link_apply_tile_rebound()
        }
    }

    pub(super) fn link_cancel_dash(&mut self) {
        if self.game.hero().is_running == 0 {
            return;
        }
        for i in 0..effect::COUNT {
            if self.game.ancilla(i).kind() == effect::DUST {
                self.game.set_ancilla_kind(i, 0)
            }
        }
        self.game.hero_mut().dash_delay = 0;
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().is_running = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.game.set_swim_acceleration_mode(SwimAxis::Vertical, 0)
    }
}
