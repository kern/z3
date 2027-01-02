//! The tools that the hero uses.

use super::*;

/// Most tools are used in three steps.
const STEPS: u8 = 3;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn handle_somaria_and_graves(&mut self) {
        if self.game.scene().indoors == 0 && self.game.hero().moves_grave != 0 {
            for k in (0..effect::COUNT).rev() {
                if self.game.ancilla(k).kind() == effect::GRAVE {
                    self.gravestone_move(k)
                }
            }
        }
        for k in (0..effect::COUNT).rev() {
            if self.game.ancilla(k).kind() == effect::BLOCK {
                self.somaria_block_handle_player_interaction(k);
                return;
            }
        }
    }

    pub fn somaria_block_handle_player_interaction(&mut self, k: usize) {
        /// How near the hero must be to push it.
        const TOUCHES: u8 = 4;
        const PUSHED: i8 = 16;
        const RUBS_EVERY: u8 = 8;
        /// The speed up of the first bounce, and the bounces.
        const UP: u8 = 48;
        const BOUNCES: u8 = 3;
        /// A bit below the ground is on it.
        const NEAR: u8 = 252;
        const YV: [i8; towards::COUNT] = [-40, 40, 0, 0];
        const XV: [i8; towards::COUNT] = [0, 0, -40, 40];
        const ZV: [u8; 4] = [48, 24, 16, 8];
        self.game.cast_mut().slot = k as u8;
        if self.game.ancilla(k).state_g() != 0 {
            return;
        }
        if self.game.ancilla(k).state_h() == 0 {
            let z = self.game.ancilla(k).height();
            if self.game.hero().recoil != 0
                || self.game.hero().carries & 1 != 0
                || !matches!(z, 0 | ON_GROUND)
                || self.game.ancilla(k).state_k() != 0
                || self.game.ancilla(k).state_l() != 0
            {
                return;
            }
            let input = self.game.buttons().held & way::ALL;
            if input == 0 {
                self.game.set_ancilla_arr3(k, 0);
                self.game.hero_mut().pushes = 0;
                self.game.set_ancilla_state_a(k, u8::MAX);
                if self.game.hero().is_running == 0 {
                    self.game.hero_mut().gait = 0;
                    return;
                }
            } else if input == self.game.ancilla(k).arr3() {
                if self.game.hero().gait == gait::PUSHES {
                    self.game.hero_mut().pushes |= push::BLOCK | push::WALL;
                }
            } else {
                self.game.set_ancilla_arr3(k, input);
                self.game.hero_mut().gait = 0;
            }
            if !self
                .runtime
                .ancilla_check_link_collision(self.game, k, TOUCHES)
                || self.game.ancilla(k).floor() != self.game.hero().layer
            {
                return;
            }
            if self.game.hero().is_running == 0 || self.game.hero().dash_count == RUN_BEGINS {
                self.game.set_ancilla_x_velocity(k, 0);
                self.game.set_ancilla_y_velocity(k, 0);
                self.game.set_ancilla_arr3(k, input);
                if input & way::ACROSS != 0 {
                    self.game.set_ancilla_x_velocity(
                        k,
                        if input & way::RIGHT != 0 {
                            PUSHED
                        } else {
                            -PUSHED
                        } as u8,
                    );
                    self.game.set_ancilla_direction(
                        k,
                        if input & way::RIGHT != 0 {
                            towards::RIGHT
                        } else {
                            towards::LEFT
                        },
                    );
                } else {
                    self.game.set_ancilla_y_velocity(
                        k,
                        if input & way::UP != 0 {
                            -PUSHED
                        } else {
                            PUSHED
                        } as u8,
                    );
                    self.game.set_ancilla_direction(
                        k,
                        if input & way::UP != 0 {
                            towards::UP
                        } else {
                            towards::DOWN
                        },
                    );
                }
                if self.game.hero().speed_y == 0 || self.game.hero().speed_x == 0 {
                    if !self
                        .runtime
                        .ancilla_check_tile_collision_class2(self.game, k)
                    {
                        self.runtime.ancilla_move_y(self.game, k);
                        self.runtime.ancilla_move_x(self.game, k);
                        let a = self.game.ancilla(k).state_a().wrapping_add(1);
                        self.game.set_ancilla_state_a(k, a);
                        if self.game.hero().carries & OVERHEAD == 0 && a.is_multiple_of(RUBS_EVERY)
                        {
                            self.runtime.ancilla_sfx2_pan(self.game, k, act::PUSHES);
                        }
                    }
                    self.game.hero_mut().pushes = push::BLOCK | push::WALL;
                    self.game.hero_mut().gait = gait::PUSHES;
                }
                self.runtime.sprite_nullify_hookshot_drag(self.game);
                return;
            }
            if self.game.hero().near_effect == (k + 1) as u8 {
                self.game.hero_mut().near_effect = 0;
            }
            self.link_cancel_dash();
            self.runtime.ancilla_sfx3_pan(self.game, k, noise::BREAKS);
            let d = usize::from(self.game.hero().facing >> 1);
            self.game.set_ancilla_direction(k, d as u8);
            self.game.set_ancilla_y_velocity(k, YV[d] as u8);
            self.game.set_ancilla_x_velocity(k, XV[d] as u8);
            self.game.set_ancilla_z_velocity(k, UP);
            self.game.set_ancilla_state_h(k, 1);
            self.game.set_ancilla_height(k, 0);
        }
        self.game
            .set_ancilla_z_velocity(k, self.game.ancilla(k).z_velocity().wrapping_sub(2));
        self.runtime.ancilla_move_y(self.game, k);
        self.runtime.ancilla_move_x(self.game, k);
        self.runtime.ancilla_move_z(self.game, k);
        let z = self.game.ancilla(k).height();
        if z != 0 && z < NEAR {
            return;
        }
        self.runtime.ancilla_sfx2_pan(self.game, k, act::LANDS);
        self.game.set_ancilla_height(k, 0);
        let phase = self.game.ancilla(k).state_h();
        self.game.set_ancilla_state_h(k, phase.wrapping_add(1));
        if phase == BOUNCES {
            self.game.set_ancilla_arr4(k, 0);
            self.game.set_ancilla_state_h(k, 0);
        } else {
            self.game
                .set_ancilla_z_velocity(k, ZV[usize::from(phase - 1)]);
            self.game
                .set_ancilla_y_velocity(k, (self.game.ancilla(k).y_velocity() as i8 / 2) as u8);
            self.game
                .set_ancilla_x_velocity(k, (self.game.ancilla(k).x_velocity() as i8 / 2) as u8);
        }
    }

    pub fn sprite_dungeon_draw_single_push_block(&mut self, index: u8) {
        const KIND: [u8; 9] = [0, 1, 2, 3, 4, 0, 0, 0, 0];
        const CHARACTER: [u8; 4] = [0xc, 0xc, 0xc, 0xff];
        let slot = usize::from(index >> 1);
        let y = self
            .game
            .movables()
            .pushed_y(slot)
            .wrapping_sub(self.game.camera().back_y.wrapping_add(1));
        let x = self
            .game
            .movables()
            .pushed_x(slot)
            .wrapping_sub(self.game.camera().back_x);
        let character = CHARACTER[usize::from(KIND[usize::from(self.game.movables().fall_step)])];
        if character != NONE {
            self.runtime
                .draw_push_block_cel(self.game, x as i16, y as i16, character);
        }
    }

    pub fn gravestone_move(&mut self, k: usize) {
        /// The speed of a stone that is pushed.
        const UP: i8 = -8;
        /// Most graves have only earth below them. Two have stairs, or a hole.
        const WITH_STAIRS: u16 = 0x532;
        const WITH_HOLE: u16 = 0x488;
        /// What is drawn in the place of the stone.
        const EARTH: u16 = 0x40;
        const STAIRS: u16 = 0x48;
        const HOLE: u16 = 0x60;
        if self.game.scene().step != 0 {
            return;
        }
        self.game.set_ancilla_y_velocity(k, UP.cast_unsigned());
        self.runtime.ancilla_move_y(self.game, k);
        self.gravestone_act_as_barrier(k);
        let target = u16::from_be_bytes([
            self.game.ancilla(k).state_b(),
            self.game.ancilla(k).state_a(),
        ]);
        let current =
            u16::from_le_bytes([self.game.ancilla(k).y_low(), self.game.ancilla(k).y_high()]);
        if current >= target {
            return;
        }
        self.game.set_ancilla_kind(k, 0);
        self.game.hero_mut().moves_grave = 0;
        self.game.hero_mut().pushes &= !push::GRAVE;
        let starting_address = self.game.doors().grave(k);
        self.game.work_mut().looked_at[0] = starting_address;
        self.game.area_mut().changed_place = starting_address;
        self.game.room_mut().door_counter = match starting_address {
            WITH_STAIRS => STAIRS,
            WITH_HOLE => HOLE,
            _ => EARTH,
        };
        self.runtime.overworld_do_map_update_32x32_b(self.game)
    }

    pub fn gravestone_act_as_barrier(&mut self, k: usize) {
        const WIDE: u16 = 32;
        const TALL: u16 = 24;
        /// The middle of the hero.
        const MIDDLE: u16 = TILE;
        let x = u16::from_le_bytes([self.game.ancilla(k).x_low(), self.game.ancilla(k).x_high()]);
        let y = u16::from_le_bytes([self.game.ancilla(k).y_low(), self.game.ancilla(k).y_high()]);
        let right = x.wrapping_add(WIDE);
        let bottom = y.wrapping_add(TALL);
        let link_x = self.game.hero().x.wrapping_add(MIDDLE);
        let link_y = self.game.hero().y.wrapping_add(MIDDLE);
        if link_y >= y && link_y < bottom && link_x >= x && link_x < right {
            let displacement = link_y.abs_diff(bottom);
            self.game.hero_mut().y = self.game.hero().y.wrapping_add(displacement);
            self.game.hero_mut().step_y = (self
                .game
                .hero()
                .step_y
                .cast_unsigned()
                .wrapping_add(displacement as u8))
            .cast_signed();
            self.game.hero_mut().pushes = self.game.hero().pushes | push::GRAVE
        }
        if self.game.hero().facing != 0 {
            self.game.hero_mut().facing = self.game.hero().facing & !faces::LEFT
        }
    }

    pub fn ancilla_add_cane_of_byrna_init_spark(&mut self, type_: u8, arg: u8) {
        const TURNS: u8 = 9;
        for k in (0..effect::COUNT).rev() {
            if self.game.ancilla(k).kind() == effect::CANE_SPARKS {
                self.game.set_ancilla_kind(k, 0)
            }
        }
        if let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) {
            self.game.set_ancilla_item_to_link(k, 0);
            self.game.set_ancilla_aux_timer(k, TURNS);
            self.game.hero_mut().untouchable = 1;
            self.game.set_ancilla_arr3(k, 2)
        }
    }

    pub fn ancilla_add_shovel_dirt(&mut self, type_: u8, arg: u8) {
        const TURNS: u8 = 20;
        if let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) {
            self.game.set_ancilla_item_to_link(k, 0);
            self.game.set_ancilla_timer(k, TURNS);
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.runtime.ancilla_set_xy(self.game, k, x, y)
        }
    }

    pub fn ancilla_add_hookshot(&mut self, type_: u8, arg: u8) {
        const TURNS: u8 = 3;
        const Y_VELOCITY: [i8; 4] = [-64, 64, 0, 0];
        const X_VELOCITY: [i8; 4] = [0, 0, -64, 64];
        const Y_OFFSET: [i8; 4] = [4, 20, 8, 8];
        const X_OFFSET: [i8; 4] = [0, 0, -4, 11];
        let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) else {
            return;
        };
        self.game.set_ancilla_aux_timer(k, TURNS);
        self.game.set_ancilla_item_to_link(k, 0);
        self.game.set_ancilla_step(k, 0);
        self.game.set_ancilla_state_l(k, 0);
        self.game.hero_mut().is_on_hookshot = 0;
        self.game.hero_mut().hookshot_effect = k as u8;
        self.game.set_ancilla_state_k(k, 0);
        self.game.set_ancilla_state_g(k, u8::MAX);
        self.game.set_ancilla_arr1(k, 0);
        self.game.set_ancilla_timer(k, 0);
        let direction = usize::from(self.game.hero().facing >> 1);
        self.game.set_ancilla_direction(k, direction as u8);
        self.game
            .set_ancilla_x_velocity(k, X_VELOCITY[direction] as u8);
        self.game
            .set_ancilla_y_velocity(k, Y_VELOCITY[direction] as u8);
        let x = add_i8(self.game.hero().x, X_OFFSET[direction]);
        let y = add_i8(self.game.hero().y, Y_OFFSET[direction]);
        self.runtime.ancilla_set_xy(self.game, k, x, y)
    }

    pub fn link_item_bombs(&mut self) {
        /// Bombs that can lie around at a time, counted from none.
        const MORE: u8 = 3;
        if self.game.hero().in_doorway != 0
            || self.game.quest().bomb_follower(self.game.companion().kind)
            || !self.check_y_button_press()
        {
            return;
        }
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        let count = if self.runtime.enhanced_features0() & FEATURE_MORE_ACTIVE_BOMBS != 0 {
            MORE
        } else {
            1
        };
        self.runtime
            .ancilla_add_bomb(self.game, effect::BOMB, count);
        self.game.hero_mut().item_in_hand = 0
    }

    pub fn link_item_bottle(&mut self) {
        const FILLS_AFTER: u8 = 7;
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        let index = usize::from(self.game.pack().bottle.wrapping_sub(1));
        let contents = self.game.pack().bottles[index];
        if contents == bottle::NONE {
            return;
        }
        let health = self.game.amount(Amount::Health);
        let healthy = self.game.amount(Amount::MaxHealth) == health;
        let full_of_magic = self.game.amount(Amount::Magic) == self.game.magic_limit();
        let fail = match contents {
            bottle::NONE..=bottle::EMPTY => true,
            bottle::HEARTS if healthy => true,
            bottle::MAGIC if full_of_magic => true,
            bottle::BOTH if healthy && full_of_magic => true,
            bottle::HEARTS..=bottle::BOTH => {
                self.game.pack_mut().bottles[index] = bottle::EMPTY;
                self.game.hero_mut().item_in_hand = 0;
                self.game.scene_mut().step = match contents {
                    bottle::HEARTS => opens::HEARTS_FILL,
                    bottle::MAGIC => opens::MAGIC_FILLS,
                    _ => opens::BOTH_FILL,
                };
                self.game.scene_mut().interrupted = self.game.scene().module;
                self.game.scene_mut().module = scene::MENU;
                self.game.menu_mut().heart_countdown = FILLS_AFTER;
                self.runtime.hud_rebuild(self.game);
                false
            }
            bottle::FAIRY => {
                self.game.hero_mut().item_in_hand = 0;
                if !self.runtime.release_fairy(self.game) {
                    true
                } else {
                    self.game.pack_mut().bottles[index] = bottle::EMPTY;
                    self.runtime.hud_rebuild(self.game);
                    false
                }
            }
            bottle::BEE | bottle::GOOD_BEE => {
                if !self.runtime.release_bee_from_bottle(self.game, index) {
                    true
                } else {
                    self.game.pack_mut().bottles[index] = bottle::EMPTY;
                    self.runtime.hud_rebuild(self.game);
                    false
                }
            }
            _ => false,
        };
        if fail {
            self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
        }
    }

    pub fn link_item_lamp(&mut self) {
        if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
            return;
        }
        if self.game.pack().lamp != 0 && self.link_check_magic_cost(magic::LAMP) {
            self.runtime
                .ancilla_add_magic_powder(self.game, effect::POWDER, 0);
            self.runtime.dungeon_light_torch(self.game);
            self.runtime
                .ancilla_add_lamp_flame(self.game, effect::LAMP_FLAME, 2)
        }
        self.game.hero_mut().item_in_hand = 0;
        self.game.hero_mut().tool_buttons = 0;
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().keeps_facing = 0
    }

    pub fn link_item_book(&mut self) {
        if self.game.hero().tool_buttons & button::TOOL != 0
            || self.game.hero().in_doorway != 0
            || !self.check_y_button_press()
        {
            return;
        }
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        if self.game.hero().can_pray != 0 {
            self.link_perform_prayer()
        } else {
            self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
        }
    }

    pub fn link_item_powder(&mut self) {
        /// Powder flies in this step, and lands in the last.
        const THROWS: u8 = 4;
        const ANIMATION_DELAYS: [u8; 10] = [2, 1, 1, 3, 2, 2, 2, 2, 6, 0];
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            if self.game.pack().mushroom != 2 {
                self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
                self.link_item_powder_finish();
                return;
            }
            if !self.link_check_magic_cost(magic::POWDER) {
                self.link_item_powder_finish();
                return;
            }
            self.game.hero_mut().swing_delay = ANIMATION_DELAYS[0];
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().direction &= !way::ALL;
            self.game.hero_mut().item_in_hand = holds::POWDER
        }
        let hero = self.game.hero_mut();
        hero.step_x = 0;
        hero.step_y = 0;
        hero.fraction_x = 0;
        hero.fraction_y = 0;
        let hero = self.game.hero_mut();
        hero.direction = 0;
        hero.slides_along = 0;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        self.game.hero_mut().swing_delay = ANIMATION_DELAYS[usize::from(phase)];
        if phase == THROWS {
            self.runtime
                .ancilla_add_magic_powder(self.game, effect::POWDER, 0)
        }
        if usize::from(phase) != ANIMATION_DELAYS.len() - 1 {
            return;
        }
        if self.game.scene().step == 0 {
            self.tile_detect_main_handler(looks::TOOL)
        }
        self.link_item_powder_finish()
    }

    pub(super) fn link_item_powder_finish(&mut self) {
        self.game.hero_mut().item_in_hand = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons & !button::TOOL
    }

    pub fn link_item_flute(&mut self) {
        /// Turns until it can be played again.
        const RESTS: u8 = 128;
        if self.game.hero().tool_buttons & button::TOOL != 0 {
            let countdown = self.game.hero().flute_delay.wrapping_sub(1);
            self.game.hero_mut().flute_delay = countdown;
            if countdown != 0 {
                return;
            }
            self.game.hero_mut().tool_buttons &= !button::TOOL
        }
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().flute_delay = RESTS;
        self.runtime.ancilla_sfx2_near(self.game, act::FLUTE);
        if self.game.scene().indoors != 0
            || self.game.area().number & OTHER_WORLD != 0
            || self.game.scene().module == scene::SPECIAL_OUTDOORS
        {
            return;
        }
        for i in (0..effect::COUNT).rev() {
            if self.game.ancilla(i).kind() == effect::BIRD {
                return;
            }
        }
        if self.game.pack().flute == 2 {
            let y = self.game.hero().y;
            let x = self.game.hero().x;
            let screen = self.game.area().number;
            if self.game.quest().flute_opens_landmark(screen, x, y) {
                self.game.scene_mut().step = outdoors::LANDMARK_BURSTS;
                self.runtime
                    .ancilla_add_exploding_landmark(self.game, effect::LANDMARK_BURSTS, 0)
            }
        } else {
            self.runtime
                .ancilla_add_duck_take_off(self.game, effect::BIRD, effect::ANY);
            self.game.hero_mut().pulls_character = 0
        }
    }

    pub fn link_item_rod(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 5];
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            if !self.link_check_magic_cost(magic::ROD) {
                self.game.hero_mut().tool_buttons &= !button::TOOL;
                return;
            }
            self.game.hero_mut().rod_is_out = 1;
            if self.game.hero().rod == 1 {
                self.runtime
                    .ancilla_add_fire_rod_shot(self.game, effect::FIRE_SHOT, 1)
            } else {
                self.runtime
                    .ancilla_add_ice_rod_shot(self.game, effect::ICE_SHOT, 1)
            }
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = holds::ROD
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase != STEPS {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
            return;
        }
        self.game.hero_mut().rod_is_out = 0;
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().item_in_hand &= !holds::ROD;
        self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons & !button::TOOL
    }

    pub fn link_item_bow(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 8];
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = holds::BOW
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase != STEPS {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
            return;
        }
        let direction = self.game.hero().facing;
        let x = self.game.hero().x;
        let y = self.game.hero().y;
        if let Some(object) =
            self.runtime
                .ancilla_add_arrow(self.game, effect::ARROW, direction, 2, x, y)
        {
            if self.game.cast().borrowed_arrows != 0 {
                self.game.cast_mut().borrowed_arrows =
                    self.game.cast().borrowed_arrows.wrapping_sub(1);
                // The original's game of archery resets the count every turn.
                let lent = if self.game.limits().is_some() { 1 } else { 2 };
                self.game.add_amount(Amount::Arrows, lent)
            }
            if self.game.cast().borrowed_arrows_gone == 0 && self.game.amount(Amount::Arrows) != 0 {
                let arrows = self.game.amount(Amount::Arrows) - 1;
                self.game.set_amount(Amount::Arrows, arrows);
                if arrows == 0 {
                    self.runtime.hud_refresh_icon(self.game)
                }
            } else {
                self.game.set_ancilla_kind(object, 0);
                self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
            }
        }
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        self.game.hero_mut().keeps_facing &= !1;
        self.game.hero_mut().item_in_hand &= !holds::BOW;
        if self.game.hero().sword_step >= HELD_OUT {
            self.game.hero_mut().sword_step = HELD_OUT
        }
    }

    pub fn link_item_boomerang(&mut self) {
        const THROWS: u8 = 7;
        const STANDS: u8 = 5;
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0
                || !self.check_y_button_press()
                || self.game.hero().boomerang_is_out != 0
            {
                return;
            }
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().item_in_hand = holds::BOOMERANG;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().swing_delay = THROWS;
            let result = self
                .runtime
                .ancilla_add_boomerang(self.game, effect::BOOMERANG, 0);
            if self.game.hero().sword_step >= HELD_OUT {
                self.link_reset_boomerang_y_stuff();
                return;
            }
            if result == 0 {
                self.game.hero_mut().last_direction = self.game.buttons().held & way::ALL
            } else {
                self.game.hero_mut().keeps_facing |= 1
            }
        } else {
            self.game.hero_mut().keeps_facing |= 1
        }
        if self.game.hero().item_in_hand != 0 {
            self.halt_link_when_using_items();
            self.game.hero_mut().direction &= !way::ALL;
            let delay = self.game.hero().swing_delay.wrapping_sub(1);
            self.game.hero_mut().swing_delay = delay;
            if (delay as i8) >= 0 {
                return;
            }
            self.game.hero_mut().swing_delay = STANDS;
            if at::count(&mut self.game.hero_mut().action_step) != 2 {
                return;
            }
        }
        self.link_reset_boomerang_y_stuff()
    }

    pub fn link_item_hammer(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 16];
        if self.game.hero().item_in_hand & holds::BOW != 0 {
            return;
        }
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0 || self.game.buttons().pressed & button::TOOL == 0 {
                return;
            }
            self.game.hero_mut().tool_buttons |= button::TOOL;
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = holds::HAMMER
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase < STEPS {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)]
        }
        if phase == 1 {
            self.tile_detect_main_handler(looks::HAMMER);
            self.runtime
                .ancilla_add_hit_stars(self.game, effect::HIT_STARS, 0);
            if self.game.sounds().effect_a == 0 {
                self.runtime.ancilla_sfx2_near(self.game, act::HAMMER);
                self.spawn_hammer_water_splash()
            }
        } else if phase == STEPS {
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().swing_delay = 0;
            self.game.hero_mut().tool_buttons &= !button::TOOL;
            self.game.hero_mut().keeps_facing &= !1;
            self.game.hero_mut().item_in_hand &= !holds::HAMMER
        }
    }

    pub fn spawn_hammer_water_splash(&mut self) {
        const X_OFFSET: [i8; 4] = [0, 12, -8, 24];
        const Y_OFFSET: [i8; 4] = [8, 32, 24, 24];
        if self.game.scene().step | self.game.hero().is_held | self.game.cast().are_paused != 0 {
            return;
        }
        let direction = usize::from(self.game.hero().facing >> 1);
        let x = add_i8(self.game.hero().x, X_OFFSET[direction]);
        let y = add_i8(self.game.hero().y, Y_OFFSET[direction]);
        let tile = if self.game.scene().indoors != 0 {
            let layer = if self.game.hero().layer >= 1 {
                Tiles::FRONT
            } else {
                0
            };
            let [column, row] = [x, y].map(|place| usize::from(place % ROOM_DOTS / TILE));
            let index = layer + row * usize::from(ROOM_TILES) + column;
            self.game.tiles().kinds[index]
        } else {
            self.runtime
                .overworld_read_tile_attribute(self.game, x / TILE, y)
        };
        if matches!(tile, ground::DEEP_WATER | ground::SHALLOW_WATER)
            && let Some(slot) = self.runtime.sprite_spawn_small_splash(self.game, 0)
        {
            self.runtime
                .sprite_set_x(self.game, slot, x.wrapping_sub(TILE));
            self.runtime
                .sprite_set_y(self.game, slot, y.wrapping_sub(2 * TILE));
            self.game.set_sprite_floor(slot, self.game.hero().layer);
            self.game.set_sprite_z(slot, 0)
        }
    }

    pub fn link_item_mirror(&mut self) {
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if !self.check_y_button_press() {
                return;
            }
            let follower = self.game.companion().kind;
            if let Some(message) = self.game.quest().mirror_refusal(follower) {
                self.game.dialogue_mut().number = message;
                self.runtime.main_show_text_message(self.game);
                return;
            }
        }
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        if self.game.hero().in_doorway != 0
            || (self.game.hero().walks_through_walls == 0
                && self.runtime.enhanced_features0() & FEATURE_MIRROR_TO_DARKWORLD == 0
                && self.game.scene().indoors == 0
                && self.game.area().number & OTHER_WORLD == 0)
        {
            self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
            return;
        }
        self.do_sword_interaction_with_tiles_mirror()
    }

    pub fn link_item_hookshot(&mut self) {
        const SHOOTS: u8 = 7;
        /// The last slot that it may use.
        const SLOT: u8 = 3;
        if self.game.hero().tool_buttons & button::TOOL != 0
            || self.game.hero().in_doorway != 0
            || self.game.hero().pushes & 2 != 0
            || !self.check_y_button_press()
        {
            return;
        }
        self.reset_all_acceleration();
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = SHOOTS;
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().direction &= !way::ALL;
        self.game.hero_mut().item_pose = stance::HOOKSHOT;
        self.game.hero_mut().action = doing::PULLED_BY_HOOKSHOT;
        self.game.hero_mut().untouchable = 1;
        self.ancilla_add_hookshot(effect::HOOKSHOT, SLOT)
    }

    pub fn link_item_cane_of_somaria(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 5];
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().on_platform != 0
                || self.game.hero().in_doorway != 0
                || !self.check_y_button_press()
            {
                return;
            }
            let existing = (0..effect::COUNT)
                .rev()
                .any(|i| self.game.ancilla(i).kind() == effect::BLOCK);
            let mut charged = false;
            if !existing {
                if !self.link_check_magic_cost(magic::BLOCK) {
                    if self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0 {
                        self.game.hero_mut().tool_buttons &= !button::TOOL
                    }
                    return;
                }
                charged = true
            }
            self.game.hero_mut().rod_is_out = 1;
            if !self
                .runtime
                .ancilla_add_somaria_block(self.game, effect::BLOCK, 1)
                && (charged || self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES == 0)
            {
                self.refund_magic(magic::BLOCK)
            }
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = 0;
            self.game.hero_mut().item_pose |= stance::CANE
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase != STEPS {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
            return;
        }
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().rod_is_out = 0;
        self.game.hero_mut().item_pose &= !stance::CANE;
        self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons & !button::TOOL
    }

    pub fn link_item_cane_of_byrna(&mut self) {
        const DELAYS: [u8; 4] = [19, 7, 13, 32];
        if self.search_for_byrna_spark() {
            return;
        }
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            if !self.link_check_magic_cost(magic::SPARKS) {
                self.link_item_byrna_finish();
                return;
            }
            self.ancilla_add_cane_of_byrna_init_spark(effect::CANE_WAKES, 0);
            self.game.hero_mut().spin_step = 0;
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_pose = stance::CANE;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
        if phase == 1 {
            self.runtime
                .ancilla_sfx3_near(self.game, noise::SPARKS_TURN)
        } else if phase == STEPS {
            self.link_item_byrna_finish()
        }
    }

    pub(super) fn link_item_byrna_finish(&mut self) {
        self.game.hero_mut().item_step = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().tool_buttons &= button::SWORD;
        self.game.hero_mut().item_pose = 0;
        self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !1
    }

    pub fn search_for_byrna_spark(&self) -> bool {
        if self.game.hero().item_pose & stance::CANE != 0 {
            return false;
        }
        (0..effect::COUNT)
            .rev()
            .any(|i| self.game.ancilla(i).kind() == effect::CANE_SPARKS)
    }

    pub fn link_item_net(&mut self) {
        /// Pictures of a swing, and turns of each.
        const PICTURES: u8 = 10;
        const TURNS: u8 = 3;
        const TIMERS: [u8; 40] = [
            11, 6, 7, 8, 1, 2, 3, 4, 5, 6, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 9, 4, 5, 6, 7, 8, 1, 2, 3,
            4, 10, 8, 1, 2, 3, 4, 5, 6, 7, 8,
        ];
        let base = usize::from(self.game.hero().facing >> 1) * usize::from(PICTURES);
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().action_step = TIMERS[base];
            self.game.hero_mut().swing_delay = TURNS;
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().item_pose = stance::NET;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
            self.runtime.ancilla_sfx2_near(self.game, act::NET);
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().item_step);
        self.game.hero_mut().swing_delay = TURNS;
        // C reads one byte past kBugNetTimers for the final facing/phase,
        // then immediately clears this timer below; that transient read is unobservable.
        if phase != PICTURES {
            self.game.hero_mut().action_step = TIMERS[base + usize::from(phase)];
        }
        if phase == PICTURES {
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().tool_buttons &= button::SWORD;
            self.game.hero_mut().item_pose = 0;
            self.game.hero_mut().keeps_facing &= !1;
            self.game.hero_mut().put_sword_away()
        }
    }

    pub fn link_item_shovel_and_flute(&mut self) {
        match self.game.pack().flute {
            1 => self.link_item_shovel(),
            2..=u8::MAX => self.link_item_flute(),
            _ => {}
        }
    }

    pub fn link_item_shovel(&mut self) {
        const DELAYS: [u8; 6] = [7, 18, 16, 7, 18, 16];
        const POSES: [u8; 6] = [0, 1, 2, 0, 1, 2];
        if self.game.hero().tool_buttons & button::TOOL == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_pose = stance::SHOVEL;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !way::ALL;
        let timer = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = timer;
        if (timer as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().item_step);
        self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
        self.game.hero_mut().action_step = POSES[usize::from(phase)];
        if self.game.hero().action_step == 1 {
            self.tile_detect_main_handler(looks::SHOVEL);
            if self.game.area().touched_tile.to_le_bytes()[0] != 0 {
                self.runtime.ancilla_sfx3_near(self.game, noise::SECRET);
                self.runtime.dig_up_buried_item(self.game);
            }
            if (self.game.ground().grass | self.game.ground().rubble) & 1 == 0 {
                self.runtime
                    .ancilla_add_hit_stars(self.game, effect::HIT_STARS, 0);
                self.runtime.ancilla_sfx2_near(self.game, act::TAPS);
            } else {
                self.ancilla_add_shovel_dirt(effect::DUG_EARTH, 0);
                if self.game.hero().plays_game != 0 {
                    self.runtime.dig_for_prize(self.game);
                }
                self.runtime.ancilla_sfx2_near(self.game, act::DIGS);
            }
        }
        if phase == STEPS {
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().tool_buttons &= button::SWORD;
            self.game.hero_mut().item_pose = 0;
            self.game.hero_mut().keeps_facing &= !1;
        }
    }

    pub fn link_handle_y_item(&mut self) {
        /// Steps of a swing in which no tool is used.
        const SWING: core::ops::Range<u8> = 1..HELD_OUT;
        if SWING.contains(&self.game.hero().sword_step) {
            return;
        }
        let mut item = self.game.hero().item_in_use;
        if self.game.hero().looks_like_bunny != 0 && !matches!(item, tool::BOTTLE | tool::MIRROR) {
            return;
        }
        if self.game.hero().plays_game != 0 && self.game.hero().looks_like_bunny == 0 {
            if self.game.hero().plays_game == 2 {
                self.link_item_bow()
            } else {
                self.link_item_shovel()
            }
            return;
        }
        let old_down = self.game.buttons().held;
        let old_pressed = self.game.buttons().pressed;
        let old_bottle = self.game.pack().bottle;
        if self.game.hero().item_in_hand | self.game.hero().item_pose == 0
            && old_down & button::TOOL == 0
            && let Some((override_item, bottle, pressed)) =
                self.runtime.current_item_button_override(self.game)
        {
            item = override_item;
            if let Some(index) = bottle {
                self.game.pack_mut().bottle = index;
            }
            self.game.buttons_mut().held = old_down | button::TOOL;
            self.game.buttons_mut().pressed = old_pressed | if pressed { button::TOOL } else { 0 };
        }
        if item != self.game.hero().active_item {
            if self.game.hero().active_item == tool::FLUTE && self.game.pack().flute & 2 != 0 {
                self.game.hero_mut().tool_buttons &= !button::TOOL;
            }
            if self.game.hero().active_item == tool::CAPE && self.game.hero().wears_cape != 0 {
                self.link_force_unequip_cape();
            }
        }
        if self.game.hero().item_in_hand | self.game.hero().item_pose == 0 {
            self.game.hero_mut().active_item = item;
        }
        let active = self.game.hero().active_item;
        if matches!(active, tool::FIRE_ROD | tool::ICE_ROD) {
            self.game.hero_mut().rod = active - tool::FIRE_ROD + 1;
        }
        match active {
            0 => {}
            _ if self.runtime.use_quest_tool(self.game, active) => {}
            tool::BOMBS => self.link_item_bombs(),
            tool::BOOMERANG => self.link_item_boomerang(),
            tool::BOW => self.link_item_bow(),
            tool::HAMMER => self.link_item_hammer(),
            tool::FIRE_ROD | tool::ICE_ROD => self.link_item_rod(),
            tool::NET => self.link_item_net(),
            tool::FLUTE => self.link_item_shovel_and_flute(),
            tool::LAMP => self.link_item_lamp(),
            tool::POWDER => self.link_item_powder(),
            tool::BOTTLE => self.link_item_bottle(),
            tool::BOOK => self.link_item_book(),
            tool::SPARK_CANE => self.link_item_cane_of_byrna(),
            tool::HOOKSHOT => self.link_item_hookshot(),
            tool::BOMBOS => self.link_item_bombos(),
            tool::ETHER => self.link_item_ether(),
            tool::QUAKE => self.link_item_quake(),
            tool::BLOCK_CANE => self.link_item_cane_of_somaria(),
            tool::CAPE => self.link_item_cape(),
            tool::MIRROR => self.link_item_mirror(),
            tool::SHOVEL => self.link_item_shovel(),
            _ => panic!("invalid active item"),
        }
        self.game.buttons_mut().held = old_down;
        self.game.buttons_mut().pressed = old_pressed;
        self.game.pack_mut().bottle = old_bottle;
    }

    pub fn link_state_hookshotting(&mut self) {
        const LEDGE_TURNS: u8 = 3;
        /// Nearer than this is there.
        const NEAR: u16 = 2;
        const YA: [i8; 4] = [-8, -16, 0, 0];
        const XA: [i8; 4] = [0, 0, 4, -12];
        const YV: [i8; 4] = [-64, 64, 0, 0];
        const XV: [i8; 4] = [0, 0, -64, 64];
        self.game.hero_mut().damage = 0;
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().knocked_back_for = 0;
        let slot = (0..effect::COUNT)
            .rev()
            .find(|&i| self.game.ancilla(i).kind() == effect::HOOKSHOT);
        let Some(_slot) = slot else {
            let delay = self.game.hero().swing_delay.wrapping_sub(1);
            self.game.hero_mut().swing_delay = delay;
            if (delay as i8) >= 0 {
                return;
            }
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().tool_buttons &= !button::TOOL;
            self.game.hero_mut().keeps_facing &= !1;
            self.game.hero_mut().item_pose &= !stance::HOOKSHOT;
            self.game.hero_mut().action = doing::STANDS;
            if self.game.hero().sword_step >= HELD_OUT {
                self.game.hero_mut().sword_step = HELD_OUT;
            }
            return;
        };
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = if (delay as i8) < 0 { 0 } else { delay };
        if self.game.hero().is_on_hookshot == 0 {
            let [x, y] = [self.game.hero().x, self.game.hero().y];
            self.game.hero_mut().safe_y_low = y as u8;
            self.game.hero_mut().safe_x_low = x as u8;
            self.game.hero_mut().step_y = 0;
            self.game.hero_mut().step_x = 0;
            self.link_handle_cardinal_collision();
            return;
        }
        self.game.hero_mut().on_platform = 0;
        let effect = usize::from(self.game.hero().hookshot_effect);
        let timer = self.game.ancilla(effect).item_to_link().wrapping_sub(1);
        self.game.set_ancilla_item_to_link(effect, timer);
        if (timer as i8) >= 0 {
            let direction = usize::from(self.game.ancilla(effect).direction());
            let x = u16::from_le_bytes([
                self.game.ancilla(effect).x_low(),
                self.game.ancilla(effect).x_high(),
            ]);
            let y = u16::from_le_bytes([
                self.game.ancilla(effect).y_low(),
                self.game.ancilla(effect).y_high(),
            ]);
            self.game.hero_mut().speed_y = 0;
            self.game.hero_mut().speed_x = 0;
            let yd = add_i8(y, YA[direction]).wrapping_sub(self.game.hero().y) as i16;
            if yd.unsigned_abs() >= NEAR {
                self.game.hero_mut().speed_y = (YV[direction] as u8).cast_signed();
            }
            let xd = add_i8(x, XA[direction]).wrapping_sub(self.game.hero().x) as i16;
            if xd.unsigned_abs() >= NEAR {
                self.game.hero_mut().speed_x = (XV[direction] as u8).cast_signed();
            }
            if self.game.hero().speed_y | self.game.hero().speed_x != 0 {
                self.link_move_position();
                self.tile_detect_main_handler(looks::LANDS);
                if self.game.scene().indoors != 0 {
                    let ledges = points::second(self.game.ground().ledge_across)
                        | u16::from(self.game.ground().ledge_across)
                        | u16::from(self.game.ground().ledge_up);
                    if ledges & 1 != 0 {
                        let t = self.game.hero().hookshot_ledge_delay.wrapping_sub(1);
                        self.game.hero_mut().hookshot_ledge_delay = t;
                        if (t as i8) < 0 {
                            self.game.hero_mut().hookshot_ledge_delay = LEDGE_TURNS;
                            self.game.hero_mut().is_on_hookshot ^= 2;
                        }
                    }
                }
                self.game.hero_mut().wades_in = 0;
                if self.game.hero().is_on_hookshot & 2 == 0 {
                    if self.game.ground().grass & 1 != 0 {
                        self.game.hero_mut().wades_in = 2;
                        if !self.link_permission_for_slosh_sounds() {
                            self.runtime.ancilla_sfx2_near(self.game, act::IN_GRASS);
                        }
                    } else if (self.game.ground().shallow_water | self.game.ground().deep_water) & 1
                        != 0
                    {
                        self.game.hero_mut().wades_in = 1;
                        self.runtime.ancilla_sfx2_near(
                            self.game,
                            if self
                                .game
                                .quest()
                                .is_swamp(self.game.area().number.to_le_bytes()[0])
                            {
                                act::IN_SWAMP
                            } else {
                                act::IN_WATER
                            },
                        );
                    }
                }
                self.handle_indoor_camera_and_doors();
                return;
            }
        } else {
            self.game.set_ancilla_item_to_link(effect, 0);
        }
        self.game.set_ancilla_kind(effect, 0);
        self.game.companion_mut().pulled_to = self.game.companion().newest_step;
        let hero = self.game.hero_mut();
        hero.action_step = 0;
        hero.swing_delay = 0;
        hero.untouchable = 0;
        self.game.hero_mut().is_on_hookshot = 0;
        self.game.hero_mut().action = doing::STANDS;
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        self.game.hero_mut().keeps_facing &= !1;
        self.game.hero_mut().item_pose &= !stance::HOOKSHOT;
        if self.game.ancilla(effect).arr1() != 0 {
            self.game.hero_mut().collision_layer ^= 1;
            self.game.room_mut().floor = self.game.room().floor.wrapping_sub(1);
            if self.game.room().inner_stairs == 0 {
                at::put_low(
                    self.game.room().number.to_le_bytes()[0],
                    &mut self.game.room_mut().shown,
                );
                at::put_low(
                    self.game.room().number.to_le_bytes()[0].wrapping_add(FLOOR_BELOW),
                    &mut self.game.room_mut().number,
                );
            }
            if self.game.room().inner_stairs != 2 {
                self.game.hero_mut().layer ^= 1;
            }
            self.runtime.dungeon_flag_room_data_quadrants(self.game);
        }
        self.runtime.player_tile_detect_nearby(self.game);
        if points::at_corner(self.game.ground().deep_water) && self.game.hero().in_deep_water == 0 {
            self.game.hero_mut().in_deep_water = 1;
            self.game.hero_mut().carried_direction = self.game.hero().last_direction;
            self.link_reset_swimming_state();
            self.runtime
                .ancilla_add_splash(self.game, effect::SPLASH, 0);
            self.game.hero_mut().action = doing::SWIMS;
            self.link_force_unequip_cape_quietly();
            let hero = self.game.hero_mut();
            hero.carries = 0;
            hero.lift_state = 0;
            hero.grabs_wall = 0;
            hero.gait = 0;
            if self.game.scene().indoors != 0 {
                self.game.hero_mut().layer = 1;
            }
            if self.game.hero().sword_step >= HELD_OUT {
                self.game.hero_mut().sword_step = HELD_OUT;
            }
        } else if points::at_corner(self.game.ground().pit) {
            self.game.hero_mut().fall_delay = FALL_TURNS;
            self.game.hero_mut().fall_step = 0;
            self.game.hero_mut().pit_state = 1;
            self.game.hero_mut().action = doing::FALLS;
            if self.game.hero().sword_step >= HELD_OUT {
                self.game.hero_mut().sword_step = HELD_OUT;
            }
        } else {
            self.save_safe_return_coordinates();
            self.link_handle_cardinal_collision();
            self.handle_indoor_camera_and_doors();
        }
    }

    pub fn link_reset_boomerang_y_stuff(&mut self) {
        self.game.hero_mut().item_in_hand = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().tool_buttons &= !button::TOOL;
        if self.game.hero().tool_buttons & button::SWORD == 0 {
            self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !1
        }
    }

    pub fn check_y_button_press(&mut self) -> bool {
        if self.game.hero().tool_buttons & button::TOOL != 0
            || self.game.hero().knocked_back_for != 0
            || self.game.buttons().pressed & button::TOOL == 0
        {
            false
        } else {
            self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons | button::TOOL;
            true
        }
    }

    pub fn link_check_magic_cost(&mut self, item: u8) -> bool {
        let cost = LINK_ITEM_MAGIC_COSTS
            [usize::from(item) * magic::SAVINGS + usize::from(self.game.pack().magic_savings)];
        if self.game.use_magic(cost) {
            return true;
        }
        if item != magic::UNTOLD {
            self.runtime.ancilla_sfx2_near(self.game, act::REFUSED);
            let message = self.game.quest().system_message(SystemMessage::NoMagic);
            self.game.dialogue_mut().number = message;
            self.runtime.main_show_text_message(self.game)
        }
        false
    }

    pub fn refund_magic(&mut self, item: u8) {
        let cost = LINK_ITEM_MAGIC_COSTS
            [usize::from(item) * magic::SAVINGS + usize::from(self.game.pack().magic_savings)];
        let mut magic = self.game.amount(Amount::Magic) + i64::from(cost);
        if self.runtime.enhanced_features0() & FEATURE_MISC_BUG_FIXES != 0 {
            magic = magic.min(self.game.magic_limit());
        }
        self.game.set_amount(Amount::Magic, magic);
    }

    pub fn link_item_reset_from_overworld_things(&mut self) {
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().act_buttons = 0;
        self.game.hero_mut().carries = 0;
        self.game.hero_mut().lift_state = 0;
        self.game.hero_mut().grabs_wall = 0;
        self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !1
    }
}
