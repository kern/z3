//! The tools that the hero uses.

use super::*;

impl<R: PlayerRuntime> Player<'_, '_, R> {
    pub fn handle_somaria_and_graves(&mut self) {
        if self.game.scene().indoors == 0 && self.game.hero().moves_grave != 0 {
            for k in (0..5).rev() {
                if self.game.ancilla(k).kind() == 0x24 {
                    self.gravestone_move(k)
                }
            }
        }
        for k in (0..5).rev() {
            if self.game.ancilla(k).kind() == 0x2c {
                self.somaria_block_handle_player_interaction(k);
                return;
            }
        }
    }

    pub fn somaria_block_handle_player_interaction(&mut self, k: usize) {
        const YV: [i8; 4] = [-40, 40, 0, 0];
        const XV: [i8; 4] = [0, 0, -40, 40];
        const ZV: [u8; 4] = [48, 24, 16, 8];
        self.game.cast_mut().slot = k as u8;
        if self.game.ancilla(k).state_g() != 0 {
            return;
        }
        if self.game.ancilla(k).state_h() == 0 {
            let z = self.game.ancilla(k).height();
            if self.game.hero().recoil != 0
                || self.game.hero().carries & 1 != 0
                || !matches!(z, 0 | 0xff)
                || self.game.ancilla(k).state_k() != 0
                || self.game.ancilla(k).state_l() != 0
            {
                return;
            }
            let input = self.game.buttons().held & 0xf;
            if input == 0 {
                self.game.set_ancilla_arr3(k, 0);
                self.game.hero_mut().pushes = 0;
                self.game.set_ancilla_state_a(k, 0xff);
                if self.game.hero().is_running == 0 {
                    self.game.hero_mut().gait = 0;
                    return;
                }
            } else if input == self.game.ancilla(k).arr3() {
                if self.game.hero().gait == 18 {
                    self.game.hero_mut().pushes |= 0x81;
                }
            } else {
                self.game.set_ancilla_arr3(k, input);
                self.game.hero_mut().gait = 0;
            }
            if !self.runtime.ancilla_check_link_collision(self.game, k, 4)
                || self.game.ancilla(k).floor() != self.game.hero().layer
            {
                return;
            }
            if self.game.hero().is_running == 0 || self.game.hero().dash_count == 64 {
                self.game.set_ancilla_x_velocity(k, 0);
                self.game.set_ancilla_y_velocity(k, 0);
                self.game.set_ancilla_arr3(k, input);
                if input & 3 != 0 {
                    self.game
                        .set_ancilla_x_velocity(k, if input & 1 != 0 { 16 } else { 0xf0 });
                    self.game
                        .set_ancilla_direction(k, if input & 1 != 0 { 3 } else { 2 });
                } else {
                    self.game
                        .set_ancilla_y_velocity(k, if input & 8 != 0 { 0xf0 } else { 16 });
                    self.game
                        .set_ancilla_direction(k, if input & 8 != 0 { 0 } else { 1 });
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
                        if self.game.hero().carries & 0x80 == 0 && a & 7 == 0 {
                            self.runtime.ancilla_sfx2_pan(self.game, k, 0x22);
                        }
                    }
                    self.game.hero_mut().pushes = 0x81;
                    self.game.hero_mut().gait = 0x12;
                }
                self.runtime.sprite_nullify_hookshot_drag(self.game);
                return;
            }
            if self.game.hero().near_effect == (k + 1) as u8 {
                self.game.hero_mut().near_effect = 0;
            }
            self.link_cancel_dash();
            self.runtime.ancilla_sfx3_pan(self.game, k, 0x32);
            let d = usize::from(self.game.hero().facing >> 1);
            self.game.set_ancilla_direction(k, d as u8);
            self.game.set_ancilla_y_velocity(k, YV[d] as u8);
            self.game.set_ancilla_x_velocity(k, XV[d] as u8);
            self.game.set_ancilla_z_velocity(k, 48);
            self.game.set_ancilla_state_h(k, 1);
            self.game.set_ancilla_height(k, 0);
        }
        self.game
            .set_ancilla_z_velocity(k, self.game.ancilla(k).z_velocity().wrapping_sub(2));
        self.runtime.ancilla_move_y(self.game, k);
        self.runtime.ancilla_move_x(self.game, k);
        self.runtime.ancilla_move_z(self.game, k);
        let z = self.game.ancilla(k).height();
        if z != 0 && z < 252 {
            return;
        }
        self.runtime.ancilla_sfx2_pan(self.game, k, 0x21);
        self.game.set_ancilla_height(k, 0);
        let phase = self.game.ancilla(k).state_h();
        self.game.set_ancilla_state_h(k, phase.wrapping_add(1));
        if phase == 3 {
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
        if character != 0xff {
            self.runtime
                .draw_push_block_cel(self.game, x as i16, y as i16, character);
        }
    }

    pub fn gravestone_move(&mut self, k: usize) {
        if self.game.scene().step != 0 {
            return;
        }
        self.game.set_ancilla_y_velocity(k, (-8i8) as u8);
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
        self.game.hero_mut().pushes &= !4;
        let starting_address = self.game.doors().grave(k);
        self.game.work_mut().looked_at[0] = starting_address;
        self.game.area_mut().changed_place = starting_address;
        self.game.room_mut().door_counter = match starting_address {
            0x532 => 0x48,
            0x488 => 0x60,
            _ => 0x40,
        };
        self.runtime.overworld_do_map_update_32x32_b(self.game)
    }

    pub fn gravestone_act_as_barrier(&mut self, k: usize) {
        let x = u16::from_le_bytes([self.game.ancilla(k).x_low(), self.game.ancilla(k).x_high()]);
        let y = u16::from_le_bytes([self.game.ancilla(k).y_low(), self.game.ancilla(k).y_high()]);
        let right = x.wrapping_add(0x20);
        let bottom = y.wrapping_add(0x18);
        let link_x = self.game.hero().x.wrapping_add(8);
        let link_y = self.game.hero().y.wrapping_add(8);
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
            self.game.hero_mut().pushes = self.game.hero().pushes | 4
        }
        if self.game.hero().facing != 0 {
            self.game.hero_mut().facing = self.game.hero().facing & !4
        }
    }

    pub fn ancilla_add_cane_of_byrna_init_spark(&mut self, type_: u8, arg: u8) {
        for k in (0..5).rev() {
            if self.game.ancilla(k).kind() == 0x31 {
                self.game.set_ancilla_kind(k, 0)
            }
        }
        if let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) {
            self.game.set_ancilla_item_to_link(k, 0);
            self.game.set_ancilla_aux_timer(k, 9);
            self.game.hero_mut().untouchable = 1;
            self.game.set_ancilla_arr3(k, 2)
        }
    }

    pub fn ancilla_add_shovel_dirt(&mut self, type_: u8, arg: u8) {
        if let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) {
            self.game.set_ancilla_item_to_link(k, 0);
            self.game.set_ancilla_timer(k, 20);
            let x = self.game.hero().x;
            let y = self.game.hero().y;
            self.runtime.ancilla_set_xy(self.game, k, x, y)
        }
    }

    pub fn ancilla_add_hookshot(&mut self, type_: u8, arg: u8) {
        const Y_VELOCITY: [i8; 4] = [-64, 64, 0, 0];
        const X_VELOCITY: [i8; 4] = [0, 0, -64, 64];
        const Y_OFFSET: [i8; 4] = [4, 20, 8, 8];
        const X_OFFSET: [i8; 4] = [0, 0, -4, 11];
        let Some(k) = self.runtime.ancilla_add(self.game, type_, arg) else {
            return;
        };
        self.game.set_ancilla_aux_timer(k, 3);
        self.game.set_ancilla_item_to_link(k, 0);
        self.game.set_ancilla_step(k, 0);
        self.game.set_ancilla_state_l(k, 0);
        self.game.hero_mut().is_on_hookshot = 0;
        self.game.hero_mut().hookshot_effect = k as u8;
        self.game.set_ancilla_state_k(k, 0);
        self.game.set_ancilla_state_g(k, 0xff);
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
        if self.game.hero().in_doorway != 0
            || self.game.quest().bomb_follower(self.game.companion().kind)
            || !self.check_y_button_press()
        {
            return;
        }
        self.game.hero_mut().tool_buttons &= !0x40;
        let count = if self.runtime.enhanced_features0() & 512 != 0 {
            3
        } else {
            1
        };
        self.runtime.ancilla_add_bomb(self.game, 7, count);
        self.game.hero_mut().item_in_hand = 0
    }

    pub fn link_item_bottle(&mut self) {
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().tool_buttons &= !0x40;
        let index = usize::from(self.game.pack().bottle.wrapping_sub(1));
        let contents = self.game.pack().bottles[index];
        if contents == 0 {
            return;
        }
        let health = self.game.amount(Amount::Health);
        let healthy = self.game.amount(Amount::MaxHealth) == health;
        let full_of_magic = self.game.amount(Amount::Magic) == self.game.magic_limit();
        let fail = match contents {
            0..=2 => true,
            3 if healthy => true,
            4 if full_of_magic => true,
            5 if healthy && full_of_magic => true,
            3..=5 => {
                self.game.pack_mut().bottles[index] = 2;
                self.game.hero_mut().item_in_hand = 0;
                self.game.scene_mut().step = match contents {
                    3 => 4,
                    4 => 8,
                    _ => 9,
                };
                self.game.scene_mut().interrupted = self.game.scene().module;
                self.game.scene_mut().module = 14;
                self.game.menu_mut().heart_countdown = 7;
                self.runtime.hud_rebuild(self.game);
                false
            }
            6 => {
                self.game.hero_mut().item_in_hand = 0;
                if !self.runtime.release_fairy(self.game) {
                    true
                } else {
                    self.game.pack_mut().bottles[index] = 2;
                    self.runtime.hud_rebuild(self.game);
                    false
                }
            }
            7 | 8 => {
                if !self.runtime.release_bee_from_bottle(self.game, index) {
                    true
                } else {
                    self.game.pack_mut().bottles[index] = 2;
                    self.runtime.hud_rebuild(self.game);
                    false
                }
            }
            _ => false,
        };
        if fail {
            self.runtime.ancilla_sfx2_near(self.game, 60);
        }
    }

    pub fn link_item_lamp(&mut self) {
        if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
            return;
        }
        if self.game.pack().lamp != 0 && self.link_check_magic_cost(6) {
            self.runtime.ancilla_add_magic_powder(self.game, 0x1a, 0);
            self.runtime.dungeon_light_torch(self.game);
            self.runtime.ancilla_add_lamp_flame(self.game, 0x2f, 2)
        }
        self.game.hero_mut().item_in_hand = 0;
        self.game.hero_mut().tool_buttons = 0;
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().keeps_facing = 0
    }

    pub fn link_item_book(&mut self) {
        if self.game.hero().tool_buttons & 0x40 != 0
            || self.game.hero().in_doorway != 0
            || !self.check_y_button_press()
        {
            return;
        }
        self.game.hero_mut().tool_buttons &= !0x40;
        if self.game.hero().can_pray != 0 {
            self.link_perform_prayer()
        } else {
            self.runtime.ancilla_sfx2_near(self.game, 60);
        }
    }

    pub fn link_item_powder(&mut self) {
        const ANIMATION_DELAYS: [u8; 10] = [2, 1, 1, 3, 2, 2, 2, 2, 6, 0];
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            if self.game.pack().mushroom != 2 {
                self.runtime.ancilla_sfx2_near(self.game, 60);
                self.link_item_powder_finish();
                return;
            }
            if !self.link_check_magic_cost(2) {
                self.link_item_powder_finish();
                return;
            }
            self.game.hero_mut().swing_delay = ANIMATION_DELAYS[0];
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().direction &= !0xf;
            self.game.hero_mut().item_in_hand = 0x40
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
        if phase == 4 {
            self.runtime.ancilla_add_magic_powder(self.game, 26, 0)
        }
        if phase != 9 {
            return;
        }
        if self.game.scene().step == 0 {
            self.tile_detect_main_handler(1)
        }
        self.link_item_powder_finish()
    }

    pub(super) fn link_item_powder_finish(&mut self) {
        self.game.hero_mut().item_in_hand = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons & !0x40
    }

    pub fn link_item_flute(&mut self) {
        if self.game.hero().tool_buttons & 0x40 != 0 {
            let countdown = self.game.hero().flute_delay.wrapping_sub(1);
            self.game.hero_mut().flute_delay = countdown;
            if countdown != 0 {
                return;
            }
            self.game.hero_mut().tool_buttons &= !0x40
        }
        if !self.check_y_button_press() {
            return;
        }
        self.game.hero_mut().flute_delay = 128;
        self.runtime.ancilla_sfx2_near(self.game, 19);
        if self.game.scene().indoors != 0
            || self.game.area().number & 0x40 != 0
            || self.game.scene().module == 11
        {
            return;
        }
        for i in (0..5).rev() {
            if self.game.ancilla(i).kind() == 0x27 {
                return;
            }
        }
        if self.game.pack().flute == 2 {
            let y = self.game.hero().y;
            let x = self.game.hero().x;
            let screen = self.game.area().number;
            if self.game.quest().flute_opens_landmark(screen, x, y) {
                self.game.scene_mut().step = 45;
                self.runtime
                    .ancilla_add_exploding_landmark(self.game, 55, 0)
            }
        } else {
            self.runtime.ancilla_add_duck_take_off(self.game, 39, 4);
            self.game.hero_mut().pulls_character = 0
        }
    }

    pub fn link_item_rod(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 5];
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            if !self.link_check_magic_cost(0) {
                self.game.hero_mut().tool_buttons &= !0x40;
                return;
            }
            self.game.hero_mut().rod_is_out = 1;
            if self.game.hero().rod == 1 {
                self.runtime.ancilla_add_fire_rod_shot(self.game, 2, 1)
            } else {
                self.runtime.ancilla_add_ice_rod_shot(self.game, 11, 1)
            }
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = 1
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase != 3 {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
            return;
        }
        self.game.hero_mut().rod_is_out = 0;
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().item_in_hand &= !1;
        self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons & !0x40
    }

    pub fn link_item_bow(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 8];
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = 16
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase != 3 {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
            return;
        }
        let direction = self.game.hero().facing;
        let x = self.game.hero().x;
        let y = self.game.hero().y;
        if let Some(object) = self
            .runtime
            .ancilla_add_arrow(self.game, 9, direction, 2, x, y)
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
                self.runtime.ancilla_sfx2_near(self.game, 60);
            }
        }
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().tool_buttons &= !0x40;
        self.game.hero_mut().keeps_facing &= !1;
        self.game.hero_mut().item_in_hand &= !0x10;
        if self.game.hero().sword_step >= 9 {
            self.game.hero_mut().sword_step = 9
        }
    }

    pub fn link_item_boomerang(&mut self) {
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0
                || !self.check_y_button_press()
                || self.game.hero().boomerang_is_out != 0
            {
                return;
            }
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().item_in_hand = 0x80;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().swing_delay = 7;
            let result = self.runtime.ancilla_add_boomerang(self.game, 5, 0);
            if self.game.hero().sword_step >= 9 {
                self.link_reset_boomerang_y_stuff();
                return;
            }
            if result == 0 {
                self.game.hero_mut().last_direction = self.game.buttons().held & 0xf
            } else {
                self.game.hero_mut().keeps_facing |= 1
            }
        } else {
            self.game.hero_mut().keeps_facing |= 1
        }
        if self.game.hero().item_in_hand != 0 {
            self.halt_link_when_using_items();
            self.game.hero_mut().direction &= !0xf;
            let delay = self.game.hero().swing_delay.wrapping_sub(1);
            self.game.hero_mut().swing_delay = delay;
            if (delay as i8) >= 0 {
                return;
            }
            self.game.hero_mut().swing_delay = 5;
            if at::count(&mut self.game.hero_mut().action_step) != 2 {
                return;
            }
        }
        self.link_reset_boomerang_y_stuff()
    }

    pub fn link_item_hammer(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 16];
        if self.game.hero().item_in_hand & 0x10 != 0 {
            return;
        }
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0 || self.game.buttons().pressed & 0x40 == 0 {
                return;
            }
            self.game.hero_mut().tool_buttons |= 0x40;
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = 2
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase < 3 {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)]
        }
        if phase == 1 {
            self.tile_detect_main_handler(3);
            self.runtime.ancilla_add_hit_stars(self.game, 22, 0);
            if self.game.sounds().effect_a == 0 {
                self.runtime.ancilla_sfx2_near(self.game, 16);
                self.spawn_hammer_water_splash()
            }
        } else if phase == 3 {
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().swing_delay = 0;
            self.game.hero_mut().tool_buttons &= !0x40;
            self.game.hero_mut().keeps_facing &= !1;
            self.game.hero_mut().item_in_hand &= !2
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
            let mut index = if self.game.hero().layer >= 1 {
                0x1000
            } else {
                0
            };
            index += usize::from((x & 0x1f8) >> 3);
            index += usize::from((y & 0x1f8) << 3);
            self.game.tiles().kinds[index]
        } else {
            self.runtime
                .overworld_read_tile_attribute(self.game, x >> 3, y)
        };
        if matches!(tile, 8 | 9)
            && let Some(slot) = self.runtime.sprite_spawn_small_splash(self.game, 0)
        {
            self.runtime
                .sprite_set_x(self.game, slot, x.wrapping_sub(8));
            self.runtime
                .sprite_set_y(self.game, slot, y.wrapping_sub(16));
            self.game.set_sprite_floor(slot, self.game.hero().layer);
            self.game.set_sprite_z(slot, 0)
        }
    }

    pub fn link_item_mirror(&mut self) {
        if self.game.hero().tool_buttons & 0x40 == 0 {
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
        self.game.hero_mut().tool_buttons &= !0x40;
        if self.game.hero().in_doorway != 0
            || (self.game.hero().walks_through_walls == 0
                && self.runtime.enhanced_features0() & 8 == 0
                && self.game.scene().indoors == 0
                && self.game.area().number & 0x40 == 0)
        {
            self.runtime.ancilla_sfx2_near(self.game, 60);
            return;
        }
        self.do_sword_interaction_with_tiles_mirror()
    }

    pub fn link_item_hookshot(&mut self) {
        if self.game.hero().tool_buttons & 0x40 != 0
            || self.game.hero().in_doorway != 0
            || self.game.hero().pushes & 2 != 0
            || !self.check_y_button_press()
        {
            return;
        }
        self.reset_all_acceleration();
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().keeps_facing |= 1;
        self.game.hero_mut().swing_delay = 7;
        self.game.hero_mut().pose_step = 0;
        self.game.hero_mut().direction &= !0xf;
        self.game.hero_mut().item_pose = 4;
        self.game.hero_mut().action = PlayerState::Hookshot as u8;
        self.game.hero_mut().untouchable = 1;
        self.ancilla_add_hookshot(31, 3)
    }

    pub fn link_item_cane_of_somaria(&mut self) {
        const DELAYS: [u8; 3] = [3, 3, 5];
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().on_platform != 0
                || self.game.hero().in_doorway != 0
                || !self.check_y_button_press()
            {
                return;
            }
            let existing = (0..5).rev().any(|i| self.game.ancilla(i).kind() == 0x2c);
            let mut charged = false;
            if !existing {
                if !self.link_check_magic_cost(4) {
                    if self.runtime.enhanced_features0() & 4096 != 0 {
                        self.game.hero_mut().tool_buttons &= !0x40
                    }
                    return;
                }
                charged = true
            }
            self.game.hero_mut().rod_is_out = 1;
            if !self.runtime.ancilla_add_somaria_block(self.game, 0x2c, 1)
                && (charged || self.runtime.enhanced_features0() & 4096 == 0)
            {
                self.refund_magic(4)
            }
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().pose_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_in_hand = 0;
            self.game.hero_mut().item_pose |= 8
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        if phase != 3 {
            self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
            return;
        }
        self.game.hero_mut().gait = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().rod_is_out = 0;
        self.game.hero_mut().item_pose &= !8;
        self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons & !0x40
    }

    pub fn link_item_cane_of_byrna(&mut self) {
        const DELAYS: [u8; 4] = [19, 7, 13, 32];
        if self.search_for_byrna_spark() {
            return;
        }
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            if !self.link_check_magic_cost(8) {
                self.link_item_byrna_finish();
                return;
            }
            self.ancilla_add_cane_of_byrna_init_spark(48, 0);
            self.game.hero_mut().spin_step = 0;
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_pose = 8;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().action_step);
        self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
        if phase == 1 {
            self.runtime.ancilla_sfx3_near(self.game, 42)
        } else if phase == 3 {
            self.link_item_byrna_finish()
        }
    }

    pub(super) fn link_item_byrna_finish(&mut self) {
        self.game.hero_mut().item_step = 0;
        self.game.hero_mut().action_step = 0;
        self.game.hero_mut().tool_buttons &= 0x80;
        self.game.hero_mut().item_pose = 0;
        self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !1
    }

    pub fn search_for_byrna_spark(&self) -> bool {
        if self.game.hero().item_pose & 8 != 0 {
            return false;
        }
        (0..5).rev().any(|i| self.game.ancilla(i).kind() == 0x31)
    }

    pub fn link_item_net(&mut self) {
        const TIMERS: [u8; 40] = [
            11, 6, 7, 8, 1, 2, 3, 4, 5, 6, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 9, 4, 5, 6, 7, 8, 1, 2, 3,
            4, 10, 8, 1, 2, 3, 4, 5, 6, 7, 8,
        ];
        let base = usize::from(self.game.hero().facing >> 1) * 10;
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().action_step = TIMERS[base];
            self.game.hero_mut().swing_delay = 3;
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().item_pose = 16;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
            self.runtime.ancilla_sfx2_near(self.game, 50);
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let delay = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = delay;
        if (delay as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().item_step);
        self.game.hero_mut().swing_delay = 3;
        // C reads one byte past kBugNetTimers for the final facing/phase,
        // then immediately clears this timer below; that transient read is unobservable.
        if phase != 10 {
            self.game.hero_mut().action_step = TIMERS[base + usize::from(phase)];
        }
        if phase == 10 {
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().tool_buttons &= 0x80;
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
        if self.game.hero().tool_buttons & 0x40 == 0 {
            if self.game.hero().in_doorway != 0 || !self.check_y_button_press() {
                return;
            }
            self.game.hero_mut().swing_delay = DELAYS[0];
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().item_pose = 1;
            self.game.hero_mut().keeps_facing |= 1;
            self.game.hero_mut().pose_step = 0;
        }
        self.halt_link_when_using_items();
        self.game.hero_mut().direction &= !0xf;
        let timer = self.game.hero().swing_delay.wrapping_sub(1);
        self.game.hero_mut().swing_delay = timer;
        if (timer as i8) >= 0 {
            return;
        }
        let phase = at::count(&mut self.game.hero_mut().item_step);
        self.game.hero_mut().swing_delay = DELAYS[usize::from(phase)];
        self.game.hero_mut().action_step = POSES[usize::from(phase)];
        if self.game.hero().action_step == 1 {
            self.tile_detect_main_handler(2);
            if self.game.area().touched_tile.to_le_bytes()[0] != 0 {
                self.runtime.ancilla_sfx3_near(self.game, 27);
                self.runtime.dig_up_buried_item(self.game);
            }
            if (self.game.ground().grass | self.game.ground().rubble) & 1 == 0 {
                self.runtime.ancilla_add_hit_stars(self.game, 22, 0);
                self.runtime.ancilla_sfx2_near(self.game, 5);
            } else {
                self.ancilla_add_shovel_dirt(23, 0);
                if self.game.hero().plays_game != 0 {
                    self.runtime.dig_for_prize(self.game);
                }
                self.runtime.ancilla_sfx2_near(self.game, 18);
            }
        }
        if phase == 3 {
            self.game.hero_mut().item_step = 0;
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().tool_buttons &= 0x80;
            self.game.hero_mut().item_pose = 0;
            self.game.hero_mut().keeps_facing &= !1;
        }
    }

    pub fn link_handle_y_item(&mut self) {
        if (1..9).contains(&self.game.hero().sword_step) {
            return;
        }
        let mut item = self.game.hero().item_in_use;
        if self.game.hero().looks_like_bunny != 0 && !matches!(item, 11 | 20) {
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
            && old_down & 0x40 == 0
            && let Some((override_item, bottle, pressed)) =
                self.runtime.current_item_button_override(self.game)
        {
            item = override_item;
            if let Some(index) = bottle {
                self.game.pack_mut().bottle = index;
            }
            self.game.buttons_mut().held = old_down | 0x40;
            self.game.buttons_mut().pressed = old_pressed | if pressed { 0x40 } else { 0 };
        }
        if item != self.game.hero().active_item {
            if self.game.hero().active_item == 8 && self.game.pack().flute & 2 != 0 {
                self.game.hero_mut().tool_buttons &= !0x40;
            }
            if self.game.hero().active_item == 19 && self.game.hero().wears_cape != 0 {
                self.link_force_unequip_cape();
            }
        }
        if self.game.hero().item_in_hand | self.game.hero().item_pose == 0 {
            self.game.hero_mut().active_item = item;
        }
        let active = self.game.hero().active_item;
        if matches!(active, 5 | 6) {
            self.game.hero_mut().rod = active - 4;
        }
        match active {
            0 => {}
            _ if self.runtime.use_quest_tool(self.game, active) => {}
            1 => self.link_item_bombs(),
            2 => self.link_item_boomerang(),
            3 => self.link_item_bow(),
            4 => self.link_item_hammer(),
            5 | 6 => self.link_item_rod(),
            7 => self.link_item_net(),
            8 => self.link_item_shovel_and_flute(),
            9 => self.link_item_lamp(),
            10 => self.link_item_powder(),
            11 => self.link_item_bottle(),
            12 => self.link_item_book(),
            13 => self.link_item_cane_of_byrna(),
            14 => self.link_item_hookshot(),
            15 => self.link_item_bombos(),
            16 => self.link_item_ether(),
            17 => self.link_item_quake(),
            18 => self.link_item_cane_of_somaria(),
            19 => self.link_item_cape(),
            20 => self.link_item_mirror(),
            21 => self.link_item_shovel(),
            _ => panic!("invalid active item"),
        }
        self.game.buttons_mut().held = old_down;
        self.game.buttons_mut().pressed = old_pressed;
        self.game.pack_mut().bottle = old_bottle;
    }

    pub fn link_state_hookshotting(&mut self) {
        const YA: [i8; 4] = [-8, -16, 0, 0];
        const XA: [i8; 4] = [0, 0, 4, -12];
        const YV: [i8; 4] = [-64, 64, 0, 0];
        const XV: [i8; 4] = [0, 0, -64, 64];
        self.game.hero_mut().damage = 0;
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().knocked_back_for = 0;
        let slot = (0..5).rev().find(|&i| self.game.ancilla(i).kind() == 0x1f);
        let Some(_slot) = slot else {
            let delay = self.game.hero().swing_delay.wrapping_sub(1);
            self.game.hero_mut().swing_delay = delay;
            if (delay as i8) >= 0 {
                return;
            }
            self.game.hero_mut().action_step = 0;
            self.game.hero_mut().untouchable = 0;
            self.game.hero_mut().tool_buttons &= !0x40;
            self.game.hero_mut().keeps_facing &= !1;
            self.game.hero_mut().item_pose &= !4;
            self.game.hero_mut().action = PlayerState::Ground as u8;
            if self.game.hero().sword_step >= 9 {
                self.game.hero_mut().sword_step = 9;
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
            if yd.unsigned_abs() >= 2 {
                self.game.hero_mut().speed_y = (YV[direction] as u8).cast_signed();
            }
            let xd = add_i8(x, XA[direction]).wrapping_sub(self.game.hero().x) as i16;
            if xd.unsigned_abs() >= 2 {
                self.game.hero_mut().speed_x = (XV[direction] as u8).cast_signed();
            }
            if self.game.hero().speed_y | self.game.hero().speed_x != 0 {
                self.link_move_position();
                self.tile_detect_main_handler(5);
                if self.game.scene().indoors != 0 {
                    let ledges = (self.game.ground().ledge_across >> 4)
                        | self.game.ground().ledge_across
                        | self.game.ground().ledge_up;
                    if ledges & 1 != 0 {
                        let t = self.game.hero().hookshot_ledge_delay.wrapping_sub(1);
                        self.game.hero_mut().hookshot_ledge_delay = t;
                        if (t as i8) < 0 {
                            self.game.hero_mut().hookshot_ledge_delay = 3;
                            self.game.hero_mut().is_on_hookshot ^= 2;
                        }
                    }
                }
                self.game.hero_mut().wades_in = 0;
                if self.game.hero().is_on_hookshot & 2 == 0 {
                    if self.game.ground().grass & 1 != 0 {
                        self.game.hero_mut().wades_in = 2;
                        if !self.link_permission_for_slosh_sounds() {
                            self.runtime.ancilla_sfx2_near(self.game, 26);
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
                                27
                            } else {
                                28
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
        self.game.hero_mut().action = PlayerState::Ground as u8;
        self.game.hero_mut().tool_buttons &= !0x40;
        self.game.hero_mut().keeps_facing &= !1;
        self.game.hero_mut().item_pose &= !4;
        if self.game.ancilla(effect).arr1() != 0 {
            self.game.hero_mut().collision_layer ^= 1;
            self.game.room_mut().floor = self.game.room().floor.wrapping_sub(1);
            if self.game.room().inner_stairs == 0 {
                at::put_low(
                    self.game.room().number.to_le_bytes()[0],
                    &mut self.game.room_mut().shown,
                );
                at::put_low(
                    self.game.room().number.to_le_bytes()[0].wrapping_add(0x10),
                    &mut self.game.room_mut().number,
                );
            }
            if self.game.room().inner_stairs != 2 {
                self.game.hero_mut().layer ^= 1;
            }
            self.runtime.dungeon_flag_room_data_quadrants(self.game);
        }
        self.runtime.player_tile_detect_nearby(self.game);
        if self.game.ground().deep_water & 0xf != 0 && self.game.hero().in_deep_water == 0 {
            self.game.hero_mut().in_deep_water = 1;
            self.game.hero_mut().carried_direction = self.game.hero().last_direction;
            self.link_reset_swimming_state();
            self.runtime.ancilla_add_splash(self.game, 21, 0);
            self.game.hero_mut().action = PlayerState::Swimming as u8;
            self.link_force_unequip_cape_quietly();
            let hero = self.game.hero_mut();
            hero.carries = 0;
            hero.lift_state = 0;
            hero.grabs_wall = 0;
            hero.gait = 0;
            if self.game.scene().indoors != 0 {
                self.game.hero_mut().layer = 1;
            }
            if self.game.hero().sword_step >= 9 {
                self.game.hero_mut().sword_step = 9;
            }
        } else if self.game.get_u16(at::TILEDETECT_PIT_TILE) & 0xf != 0 {
            self.game.hero_mut().fall_delay = 9;
            self.game.hero_mut().fall_step = 0;
            self.game.hero_mut().pit_state = 1;
            self.game.hero_mut().action = PlayerState::FallingIntoHole as u8;
            if self.game.hero().sword_step >= 9 {
                self.game.hero_mut().sword_step = 9;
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
        self.game.hero_mut().tool_buttons &= !0x40;
        if self.game.hero().tool_buttons & 0x80 == 0 {
            self.game.hero_mut().keeps_facing = self.game.hero().keeps_facing & !1
        }
    }

    pub fn check_y_button_press(&mut self) -> bool {
        if self.game.hero().tool_buttons & 0x40 != 0
            || self.game.hero().knocked_back_for != 0
            || self.game.buttons().pressed & 0x40 == 0
        {
            false
        } else {
            self.game.hero_mut().tool_buttons = self.game.hero().tool_buttons | 0x40;
            true
        }
    }

    pub fn link_check_magic_cost(&mut self, item: u8) -> bool {
        let cost = LINK_ITEM_MAGIC_COSTS
            [usize::from(item) * 3 + usize::from(self.game.pack().magic_savings)];
        if self.game.use_magic(cost) {
            return true;
        }
        if item != 3 {
            self.runtime.ancilla_sfx2_near(self.game, 60);
            let message = self.game.quest().system_message(SystemMessage::NoMagic);
            self.game.dialogue_mut().number = message;
            self.runtime.main_show_text_message(self.game)
        }
        false
    }

    pub fn refund_magic(&mut self, item: u8) {
        let cost = LINK_ITEM_MAGIC_COSTS
            [usize::from(item) * 3 + usize::from(self.game.pack().magic_savings)];
        let mut magic = self.game.amount(Amount::Magic) + i64::from(cost);
        if self.runtime.enhanced_features0() & 4096 != 0 {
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
