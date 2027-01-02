//! Sleeping, praying, receiving, being a bunny or hidden by the cape.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn link_state_crossing_worlds(&mut self) {
        /// The corners below the hero, or above.
        const ACROSS: u16 = 0b1100;
        /// So many corners are too many.
        const HALF_IN: u8 = 2;
        self.link_reset_properties_b();
        self.runtime.tile_check_for_mirror_bonk(self.game);
        let changed_world =
            self.game.area().number & OTHER_WORLD != u16::from(self.game.area().last_world);
        let diagonal = self.game.work().slopes | self.game.work().walls;
        if changed_world && diagonal & ACROSS != 0 && bit_sum4(diagonal as u8) >= HALF_IN {
            self.link_crossing_worlds_restart_mirror();
            return;
        }
        if bit_sum4(self.game.ground().deep_water.to_le_bytes()[0]) >= HALF_IN {
            if self.game.pack().flippers != 0 {
                self.game.hero_mut().in_deep_water = 1;
                self.game.hero_mut().carried_direction = self.game.hero().last_direction;
                self.link_reset_swimming_state();
                self.game.hero_mut().action = doing::SWIMS;
                self.link_force_unequip_cape_quietly();
                self.game.hero_mut().gait = 0;
                return;
            }
            if changed_world {
                self.link_crossing_worlds_restart_mirror();
                return;
            }
            self.check_ability_to_swim()
        }
        if self.game.hero().in_deep_water != 0 {
            self.game.hero_mut().in_deep_water = 0;
            self.game.hero_mut().last_direction = self.game.hero().carried_direction
        }
        let hero = self.game.hero_mut();
        hero.speed_y = 0;
        let hero = self.game.hero_mut();
        hero.dash_delay = 0;
        hero.is_running = 0;
        hero.gait = 0;
        hero.tool_buttons = 0;
        hero.sword_step = 0;
        hero.keeps_facing = 0;
        self.game.set_swim_acceleration_mode(
            SwimAxis::Vertical,
            self.game.swim_axis(SwimAxis::Vertical).acceleration_mode() & !u16::from(u8::MAX),
        );
        if changed_world {
            self.game.room_mut().remembered_tiles_end = 0
        }
        self.game.hero_mut().action =
            if self.game.hero_keeps_shape() || self.game.area().number & OTHER_WORLD == 0 {
                doing::STANDS
            } else {
                doing::IS_BUNNY
            }
    }

    pub(super) fn link_crossing_worlds_restart_mirror(&mut self) {
        self.game.scene_mut().step = outdoors::CHANGES_WORLDS_BACK;
        self.game.hero_mut().pulls_character = 0;
        self.game.hero_mut().caught_by_whirlpool = 1;
        self.game.scene_mut().substep = 0;
        self.game.hero_mut().speed_x = 0;
        self.game.hero_mut().speed_y = 0;
        self.game.hero_mut().action = doing::CHANGES_WORLDS
    }

    pub fn handle_followers_after_mirroring(&mut self) {
        /// A bomb that is as good as new.
        const ALL_ITS_TIME: u8 = 0xfe;
        self.tile_detect_main_handler(looks::BELOW);
        self.game.hero_mut().pose_step = 0;
        let follower = self.game.companion().kind;
        let quest = self.game.quest();
        if quest.bomb_follower(follower) {
            self.game.companion_mut().bomb_seconds = ALL_ITS_TIME;
            self.game.companion_mut().bomb_frames = 0
        }
        match quest.follower_after_mirror(follower) {
            MirroredFollower::Same => {}
            MirroredFollower::Leaves => self.game.companion_mut().kind = 0,
            MirroredFollower::LeavesIfSetDown => {
                if self.game.companion().was_left != 0 {
                    self.game.companion_mut().was_left = 0;
                    self.game.companion_mut().kind = 0
                }
            }
            MirroredFollower::Becomes(other) => {
                self.game.companion_mut().kind = other;
                self.runtime.load_follower_graphics(self.game);
                self.runtime.ancilla_add_vanishing_character(
                    self.game,
                    effect::FOLLOWER_CHANGES,
                    effect::ANY,
                )
            }
        }
        if !self.game.hero_keeps_shape() {
            self.runtime
                .ancilla_add_bunny_poof(self.game, effect::POOF, effect::ANY);
            self.link_force_unequip_cape_quietly();
            self.game.hero_mut().transforms_for = 0
        } else if self.game.hero().wears_cape != 0 {
            self.link_force_unequip_cape();
            self.game.hero_mut().transforms_for = 0
        }
    }

    pub fn link_state_temporary_bunny(&mut self) {
        /// Turns until the cape can be worn again.
        const RESTS: u8 = 32;
        let timer = self.game.hero().bunny_for;
        if timer == 0 {
            self.runtime
                .ancilla_add_cape_poof(self.game, effect::POOF, effect::ANY);
            self.runtime
                .ancilla_sfx2_near(self.game, act::CHANGES_SHAPE);
            self.game.hero_mut().transforms_for = RESTS;
            self.game.hero_mut().action = doing::STANDS;
            self.link_reset_properties_c();
            self.game.hero_mut().wants_poof = 0;
            self.game.hero_mut().is_bunny = 0;
            self.game.hero_mut().looks_like_bunny = 0;
            self.runtime.load_actual_gear_palettes(self.game);
            self.game.hero_mut().wants_poof = 0;
            self.link_state_default();
        } else {
            self.game.hero_mut().bunny_for = timer.wrapping_sub(1);
            self.player_handler_17_bunny();
        }
    }

    pub fn player_handler_17_bunny(&mut self) {
        self.cache_camera_properties_if_outdoors();
        self.game.hero_mut().bump_step = 0;
        if self.game.hero().in_deep_water == 0 {
            if self.game.hero().recoil == 0 {
                self.link_temp_bunny_func2();
                return;
            }
            if self.game.hero_keeps_shape() {
                self.game.hero_mut().looks_like_bunny = 0;
            }
        }
        self.link_state_bunny_recache();
    }

    pub fn link_temp_bunny_func2(&mut self) {
        if self.game.hero().knocked_back_for != 0 {
            self.link_handle_recoil_and_timer(false);
            return;
        }
        self.game.hero_mut().z = Hero::ON_GROUND;
        self.game.hero_mut().speed_z = -1;
        self.game.hero_mut().recoil_bounces = 0;
        if self.game.hero().on_ice != 0 {
            self.game
                .set_swim_speed_limit(SwimAxis::Vertical, SWIM_FULL);
            self.game
                .set_swim_speed_limit(SwimAxis::Horizontal, SWIM_FULL);
            self.link_handle_swim_movements();
            return;
        }
        self.reset_all_acceleration();
        self.link_handle_y_item();
        let mut direction = self.game.hero().forced_direction as u8 & way::ALL;
        if direction == 0 {
            direction = self.game.buttons().held & way::ALL;
        }
        if direction == 0 {
            let hero = self.game.hero_mut();
            hero.step_x = 0;
            hero.step_y = 0;
            let hero = self.game.hero_mut();
            hero.direction = 0;
            hero.last_direction = 0;
            hero.pose_step = 0;
            self.game.hero_mut().pushes &= !push::WALLS;
            self.game.hero_mut().push_delay = PUSHES_FOR;
            self.game.hero_mut().ledge_delay = LEDGE_FOR;
        } else {
            self.game.hero_mut().direction = direction;
            if direction != self.game.hero().last_direction {
                self.game.hero_mut().last_direction = direction;
                let hero = self.game.hero_mut();
                hero.fraction_x = 0;
                hero.fraction_y = 0;
                let hero = self.game.hero_mut();
                hero.slides_along = 0;
                hero.pushes = 0;
                self.game.hero_mut().push_delay = PUSHES_FOR;
                self.game.hero_mut().ledge_delay = LEDGE_FOR;
            }
        }
        self.link_handle_diagonal_collision();
        self.link_handle_velocity();
        self.link_handle_cardinal_collision();
        self.link_handle_moving_animation_full_long_entry();
        self.game.hero_mut().bumps = 0;
        self.handle_indoor_camera_and_doors();
    }

    pub fn link_state_praying(&mut self) {
        let timer = self.game.hero().sword_step.wrapping_sub(1);
        self.game.hero_mut().sword_step = timer;
        if timer == 0 {
            self.game.hero_mut().action = doing::STANDS;
            self.link_perform_prayer()
        }
    }

    pub fn link_perform_prayer(&mut self) {
        /// Turns until the hero kneels.
        const STANDS: u8 = 22;
        self.game.scene_mut().step = opens::PRAYS;
        self.game.scene_mut().interrupted = self.game.scene().module;
        self.game.scene_mut().module = scene::MENU;
        self.game.cast_mut().are_paused = 1;
        self.game.hero_mut().tool_timer = STANDS;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().carries = 2;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().direction &= !way::ALL;
        self.game.sounds_mut().ambient = ambient::PRAYER;
        self.game.sounds_mut().song = song::HALF_LOUD;
    }

    pub fn link_state_bunny_recache(&mut self) {
        self.game.hero_mut().wants_poof = 0;
        self.game.hero_mut().bunny_for = 0;
        if self.game.hero_keeps_shape() {
            self.game.hero_mut().is_bunny = 0;
            self.game.hero_mut().recoil = 0
        }
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().is_transforming = 0;
        self.game.hero_mut().keeps_facing = 0;
        self.link_reset_swimming_state();
        self.game.hero_mut().action = doing::RECOILS;
        if self.game.hero_keeps_shape() {
            self.game.hero_mut().action = doing::STANDS;
            self.runtime.load_actual_gear_palettes(self.game)
        }
    }

    pub fn link_handle_bunny_transformation(&mut self) -> bool {
        if self.game.hero().bunny_for == 0 {
            return false;
        }
        if self.game.hero().wants_poof == 0 {
            if matches!(
                self.game.hero().action,
                x if x == doing::IS_BUNNY || x == doing::IS_BUNNY_FOR_NOW
            ) {
                self.game.hero_mut().bunny_for = 0;
                return false;
            }
            if self.game.hero().lift_state & 2 != 0 {
                self.game.hero_mut().carries = 0
            }
            let carrying = self.game.hero().carries & OVERHEAD;
            self.link_reset_properties_a();
            self.game.hero_mut().carries = carrying;
            for i in (0..effect::COUNT).rev() {
                if matches!(
                    self.game.ancilla(i).kind(),
                    effect::CANE_WAKES | effect::CANE_SPARKS
                ) {
                    self.game.set_ancilla_kind(i, 0)
                }
            }
            self.link_cancel_dash();
            self.runtime
                .ancilla_add_cape_poof(self.game, effect::POOF, effect::ANY);
            self.runtime.ancilla_sfx2_near(self.game, act::IS_CHANGED);
            self.game.hero_mut().transforms_for = CHANGE_TURNS;
            self.game.hero_mut().untouchable = 1;
            self.game.hero_mut().wants_poof = 1;
            self.game.hero_mut().hidden = HIDDEN
        }
        let timer = self.game.hero().transforms_for.wrapping_sub(1);
        self.game.hero_mut().transforms_for = timer;
        if (timer as i8) < 0 {
            self.game.hero_mut().action = doing::IS_BUNNY_FOR_NOW;
            self.game.hero_mut().looks_like_bunny = 1;
            self.game.hero_mut().is_bunny = 1;
            self.runtime.load_gear_palettes_bunny(self.game);
            self.game.hero_mut().hidden = 0;
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().wants_poof = 0
        }
        true
    }

    pub fn link_state_zapped(&mut self) {
        const FLASHES: u8 = 8;
        self.cache_camera_properties_if_outdoors();
        self.runtime.link_zap_handle_mosaic(self.game);
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        self.game.hero_mut().swing_delay = 2;
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase & 1 != 0 {
            self.runtime.palette_electro_themed_gear(self.game)
        } else {
            self.runtime.load_actual_gear_palettes(self.game)
        }
        if phase == FLASHES {
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().action = doing::STANDS;
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().electrocuted = 0;
            self.game.hero_mut().recoil = 0;
            self.runtime.player_set_custom_mosaic_level(self.game, 0)
        }
    }

    pub fn player_handler_15_hold_item(&mut self) {}

    pub fn link_receive_item(&mut self, item: u8, chest_position: i32) {
        /// What a shield sounds like when it comes back.
        const THE_SHIELD: u8 = 0x3e;
        const SHOWN_FOR: u8 = 96;
        if self.game.hero().recoil != 0 {
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().blinks_for = 0;
            self.game.hero_mut().carries = 0
        }
        self.game.hero_mut().received_item = item;
        let prize = self.game.quest().celebration(item);
        if item == THE_SHIELD {
            self.runtime
                .ancilla_sfx3_near(self.game, noise::SHIELD_BACK)
        }
        self.game.hero_mut().receive_delay = SHOWN_FOR;
        if matches!(
            self.game.hero().receipt_method,
            receipt::BY_HAND | receipt::AFTER_TEXT
        ) {
            let hero = self.game.hero_mut();
            hero.carries = 0;
            hero.tool_buttons = 0;
            hero.act_buttons = 0;
            hero.sword_step = 0;
            hero.gait = 0;
            hero.keeps_facing = 0;
            hero.item_in_hand = 0;
            hero.item_pose = 0;
            hero.action_step = 0;
            self.game.hero_mut().action = doing::HOLDS_UP_ITEM;
            self.game.hero_mut().receive_pose = if prize == Celebration::GrandPrize {
                2
            } else {
                1
            };
            self.game.hero_mut().untouchable = 1
        }
        self.runtime.ancilla_add_item_receipt(
            self.game,
            effect::RECEIPT,
            effect::ANY,
            chest_position,
        );
        if prize == Celebration::Ordinary {
            self.runtime.hud_refresh_icon(self.game)
        }
        self.link_cancel_dash()
    }

    pub fn link_tuck_into_bed(&mut self) {
        /// Turns until a button wakes the hero.
        const DEEP_SLEEP: u8 = 3;
        let (x, y) = self.game.quest().bed();
        self.game.hero_mut().y = y;
        self.game.hero_mut().x = x;
        self.game.hero_mut().action = doing::SLEEPS;
        self.game.hero_mut().bed_state = 0;
        self.game.hero_mut().bed_pose = 0;
        self.game.hero_mut().dash_delay = DEEP_SLEEP;
        self.runtime.ancilla_add_blanket(self.game, effect::BLANKET)
    }

    pub fn link_state_sleeping(&mut self) {
        /// All buttons of the second group.
        const BUTTONS: u8 = button::ACT | button::MAP | button::LEFT_EDGE | button::RIGHT_EDGE;
        const SNORES_EVERY: u8 = 32;
        /// Turns until the one who woke up leaves the bed.
        const SITS_UP: u8 = 4;
        /// The leap out of bed.
        const DOWN: i8 = 4;
        const ACROSS: i8 = 21;
        const UP: u8 = 24;
        const LEAPS_FOR: u8 = 16;
        match self.game.hero().bed_state {
            0 => {
                if self.game.scene().frame.is_multiple_of(SNORES_EVERY) {
                    self.runtime
                        .ancilla_add_snoring(self.game, effect::SNORE, 1)
                }
            }
            1 => {
                if self.game.scene().step != 0 {
                    return;
                }
                let countdown = self.game.hero().dash_delay.wrapping_sub(1);
                self.game.hero_mut().dash_delay = countdown;
                if (countdown as i8) < 0 {
                    self.game.hero_mut().dash_delay = 0;
                    let high = self.game.buttons().pressed;
                    let second = self.game.buttons().pressed_more;
                    if high & !button::START != 0 || second & BUTTONS != 0 {
                        self.game.hero_mut().bed_pose = self.game.hero().bed_pose.wrapping_add(1);
                        self.game.hero_mut().facing = faces::RIGHT;
                        self.game.hero_mut().bed_state = self.game.hero().bed_state.wrapping_add(1);
                        self.game.hero_mut().dash_delay = SITS_UP
                    }
                }
            }
            2 => {
                let countdown = self.game.hero().dash_delay.wrapping_sub(1);
                self.game.hero_mut().dash_delay = countdown;
                if (countdown as i8) < 0 {
                    self.game.hero_mut().speed_y = DOWN;
                    self.game.hero_mut().speed_x = ACROSS;
                    self.game.hero_mut().speed_z = UP.cast_signed();
                    self.game.hero_mut().recoil_speed_z = UP;
                    self.game.hero_mut().knocked_back_for = LEAPS_FOR;
                    self.game.hero_mut().recoil = recoil::HOPS;
                    self.game.hero_mut().action = doing::HOPS
                }
            }
            _ => {}
        }
    }

    pub fn link_item_cape(&mut self) {
        if self.game.hero().wears_cape == 0 {
            let timer = self.game.hero().transforms_for.wrapping_sub(1);
            self.game.hero_mut().transforms_for = timer;
            if (timer as i8) >= 0 {
                self.game.hero_mut().direction &= !way::ALL;
                self.halt_link_when_using_items();
                return;
            }
            self.game.hero_mut().transforms_for = 0;
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().tool_buttons &= !button::TOOL;
            if self.game.amount(Amount::Magic) == 0 {
                self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
                let message = self.game.quest().system_message(SystemMessage::NoMagic);
                self.game.dialogue_mut().number = message;
                self.runtime.main_show_text_message(self.game);
                return;
            }
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().wears_cape = 1;
            self.game.hero_mut().cape_cost_delay =
                CAPE_DEPLETION_TIMERS[usize::from(self.game.pack().magic_savings)];
            self.game.hero_mut().transforms_for = CHANGE_TURNS;
            self.runtime
                .ancilla_add_cape_poof(self.game, effect::POOF, effect::ANY);
            self.runtime.ancilla_sfx2_near(self.game, act::IS_CHANGED);
        } else {
            self.game.hero_mut().untouchable = 1;
            self.halt_link_when_using_items();
            self.game.hero_mut().direction &= !way::ALL;
            let depletion = self.game.hero().cape_cost_delay.wrapping_sub(1);
            self.game.hero_mut().cape_cost_delay = depletion;
            if depletion == 0 {
                self.game.hero_mut().cape_cost_delay =
                    CAPE_DEPLETION_TIMERS[usize::from(self.game.pack().magic_savings)];
                let magic = self.game.amount(Amount::Magic);
                let keeps_nothing = self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0
                    || self.game.limits().is_some();
                if (magic == 0 && keeps_nothing) || {
                    self.game.set_amount(Amount::Magic, magic - 1);
                    magic == 1
                } {
                    self.link_force_unequip_cape();
                    return;
                }
            }
            let timer = self.game.hero().transforms_for.wrapping_sub(1);
            self.game.hero_mut().transforms_for = timer;
            if (timer as i8) < 0 {
                self.game.hero_mut().transforms_for = 0;
                if self.game.buttons().pressed & button::TOOL != 0 {
                    self.link_force_unequip_cape()
                }
            }
        }
    }

    pub fn link_force_unequip_cape(&mut self) {
        self.runtime
            .ancilla_add_cape_poof(self.game, effect::POOF, effect::ANY);
        self.runtime
            .ancilla_sfx2_near(self.game, act::CHANGES_SHAPE);
        self.link_force_unequip_cape_quietly()
    }

    pub fn halt_link_when_using_items(&mut self) {
        if self.game.room().second_collision == floors::BACK_MOVES
            && self.game.hero().move_checks & ON_BOTH == ON_BOTH
        {
            let hero = self.game.hero_mut();
            hero.step_y = 0;
            hero.step_x = 0;
            hero.fraction_y = 0;
            hero.fraction_x = 0;
            let hero = self.game.hero_mut();
            hero.direction = 0;
            hero.slides_along = 0;
        }
        if self.game.hero().on_platform != 0 {
            self.game.hero_mut().direction = 0
        }
    }

    pub fn link_handle_cape_passive_lift_check(&mut self) {
        if self.game.hero().carries & OVERHEAD != 0
            || (self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0
                && self.game.hero().grabs_wall != 0)
        {
            self.player_check_handle_cape_stuff()
        }
    }

    pub fn player_check_handle_cape_stuff(&mut self) {
        if self.game.hero().wears_cape == 0 || self.game.hero().active_item != tool::CAPE {
            return;
        }
        if self.game.hero().active_item == self.game.hero().item_in_use {
            let depletion = self.game.hero().cape_cost_delay.wrapping_sub(1);
            self.game.hero_mut().cape_cost_delay = depletion;
            if depletion != 0 {
                return;
            }
            self.game.hero_mut().cape_cost_delay =
                CAPE_DEPLETION_TIMERS[usize::from(self.game.pack().magic_savings)];
            let magic = self.game.amount(Amount::Magic);
            if magic == 0 {
                return;
            }
            let magic = magic - 1;
            self.game.set_amount(Amount::Magic, magic);
            if magic != 0 {
                return;
            }
        }
        self.link_force_unequip_cape()
    }

    pub(super) fn link_force_unequip_cape_quietly(&mut self) {
        /// Turns until the cape can be worn again.
        const RESTS: u8 = 32;
        self.game.hero_mut().transforms_for = RESTS;
        self.game.hero_mut().untouchable = 0;
        self.game.hero_mut().wears_cape = 0;
        self.game.hero_mut().electrocuted = 0
    }
}
