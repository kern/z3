//! The people of the prologue and the sanctuary.

use super::*;

impl<R: FolkRuntime> Folk<'_, '_, R> {
    pub fn sprite_ee_movable_mantle(&mut self, slot: usize) {
        self.runtime.movable_mantle_draw(self.game, slot);
        if self.body().sprite_return_if_inactive(slot)
            || !self.body().sprite_check_damage_to_link_same_layer(slot)
        {
            return;
        }
        self.body().sprite_nullify_hookshot_drag();
        self.runtime.sprite_repel_dash(self.game);
        if self.game.companion().kind != 1
            || self.game.pack().lamp == 0
            || self.game.hero().is_running != 0
            || self.game.sprite(slot).scratch_g() == 0x90
            || (self.game.hero().speed_x.cast_unsigned().wrapping_sub(24) as i8) < 0
        {
            return;
        }
        self.game.world_state_mut().starting_point = 4;
        let subtype = self.game.sprite(slot).subtype2().wrapping_add(1);
        self.game.set_sprite_subtype2(slot, subtype);
        if subtype & 1 == 0 {
            let progress = self.game.sprite(slot).scratch_g().wrapping_add(1);
            self.game.set_sprite_scratch_g(slot, progress);
        }
        if self.game.sprite(slot).scratch_g() < 8 {
            return;
        }
        if self.game.sounds().effect_a == 0 {
            self.game.sounds_mut().effect_a = 34;
        }
        self.game.set_sprite_velocity_x(slot, 2);
        self.body().sprite_move_xy(slot);
    }

    pub fn priest_spawn_mantle(&mut self, slot: usize) {
        self.game
            .set_sprite_state(15, self.game.sprite(15).state().wrapping_add(1));
        let spawned = self
            .runtime
            .sprite_spawn_dynamically(self.game, slot, 0x73)
            .map(|(spawned, _)| spawned);
        self.game.set_sprite_state(15, 0);
        let Some(spawned) = spawned else { return };
        self.game
            .set_sprite_flags2(spawned, (self.game.sprite(spawned).flags2() & 0xf0) | 3);
        self.game.set_sprite_x_low(spawned, 0xf0);
        self.game.set_sprite_x_high(spawned, 4);
        self.game.set_sprite_y_low(spawned, 0x37);
        self.game.set_sprite_y_high(spawned, 2);
        self.game.set_sprite_scratch_e(spawned, 2);
        self.game.set_sprite_flags4(spawned, 11);
        self.game.set_sprite_deflection_bits(
            spawned,
            self.game.sprite(spawned).deflection_bits() | 0x20,
        );
        self.game.set_sprite_subtype2(spawned, 1);
        if self.game.hero().y < self.sprite_y(spawned) {
            self.game.set_sprite_scratch_c(spawned, 1);
        }
    }

    pub fn sprite_sanctuary_mantle(&mut self, slot: usize) {
        self.sage_mantle_draw(slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).scratch_c() != 0 {
            self.game.set_sprite_scratch_a(slot, 0x40);
            self.sanctuary_mantle_state(slot);
            return;
        }
        if self.body().sprite_check_damage_to_link_same_layer(slot) {
            self.body().sprite_nullify_hookshot_drag();
            self.game.hero_mut().gait = 0;
            self.runtime.sprite_repel_dash(self.game);
            self.game.set_sprite_aux1_delay(slot, 7);
            self.sanctuary_mantle_drag(slot);
            self.sanctuary_mantle_state(slot);
        } else if self.game.sprite(slot).aux1_delay() != 0 {
            self.sanctuary_mantle_drag(slot);
            self.sanctuary_mantle_state(slot);
        } else if self.game.sprite(slot).subtype2() == 0 {
            self.game.set_sprite_scratch_a(slot, 0);
            self.game.hero_mut().pushes = 0;
            self.game.hero_mut().gait = 0;
            self.game
                .set_sprite_subtype2(slot, self.game.sprite(slot).subtype2().wrapping_add(1));
        }
    }

    pub(super) fn sanctuary_mantle_drag(&mut self, slot: usize) {
        self.game.set_sprite_subtype2(slot, 0);
        self.game.hero_mut().pushes = 0x81;
        self.game.hero_mut().gait = 8;
    }

    pub(super) fn sanctuary_mantle_state(&mut self, slot: usize) {
        match self.game.sprite(slot).ai_state() {
            0 => {
                let x = self.sprite_x(slot);
                self.set_sprite_x(slot, x.wrapping_add(19));
                let direction = self.body().sprite_direction_to_face_link(slot).0;
                self.set_sprite_x(slot, x);
                if direction == 1 || direction == 3 {
                    let count = self.game.sprite(slot).scratch_a().wrapping_add(1);
                    self.game.set_sprite_scratch_a(slot, count);
                    if count >= 64 {
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                        self.game.hero_mut().is_held = 1;
                    }
                }
            }
            1 => {
                self.runtime.queue_sfx3_with_pan(self.game, slot, 24);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game.set_sprite_main_delay(slot, 168);
                self.game.set_sprite_velocity_x(slot, 3);
                self.game.set_sprite_aux1_delay(slot, 2);
            }
            2 => {
                self.body().sprite_move_xy(slot);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.hero_mut().is_held = 0;
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_scratch_c(slot, 0);
                } else {
                    self.game.set_sprite_aux1_delay(slot, 2);
                }
            }
            _ => {}
        }
    }

    pub fn sage_mantle_draw(&mut self, slot: usize) {
        const PIECES: [DrawMultipleData; 4] = [
            DrawMultipleData {
                x: 0,
                y: 0,
                char_flags: 0x162c,
                ext: 2,
            },
            DrawMultipleData {
                x: 16,
                y: 0,
                char_flags: 0x562c,
                ext: 2,
            },
            DrawMultipleData {
                x: 0,
                y: 16,
                char_flags: 0x062e,
                ext: 2,
            },
            DrawMultipleData {
                x: 16,
                y: 16,
                char_flags: 0x462e,
                ext: 2,
            },
        ];
        if self.game.sprite(slot).scratch_c() == 0 {
            self.body().cel_allocate_from_region_b(0x10);
        }
        self.runtime.draw_multiple(self.game, slot, &PIECES);
    }

    pub fn sprite_priest(&mut self, slot: usize) {
        if self.game.sprite(slot).scratch_a() == 0 {
            self.runtime.priest_draw(self.game, slot);
        }
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_behave_as_barrier(slot);
        if self.body().sprite_track_body_to_head(slot) {
            self.body().sprite_move_xy(slot);
        }
        match self.game.sprite(slot).subtype2() {
            0 => self.priest_dying(slot),
            1 => self.priest_run_rescue_cutscene(slot),
            2 => self.priest_chillin(slot),
            _ => {}
        }
    }

    pub fn priest_dying(&mut self, slot: usize) {
        self.game.set_sprite_head_direction(slot, 4);
        self.game.set_sprite_scratch_d(slot, 4);
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.body().sprite_show_solicited_message(slot, 0x1b) & 0x100 != 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.set_sprite_graphics(
                        slot,
                        self.game.sprite(slot).graphics().wrapping_add(1),
                    );
                    self.game.story_mut().events = self.game.story().events | 2;
                    self.game.set_sprite_aux2_delay(slot, 128);
                }
            }
            1 => {
                self.game.set_sprite_graphics(slot, 0);
                let delay = self.game.sprite(slot).aux2_delay();
                if delay == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                }
                self.game
                    .set_sprite_scratch_a(slot, self.game.scene().frame & 2);
                if delay & 7 == 0 {
                    self.runtime.queue_sfx2_with_pan(self.game, slot, 0x33);
                }
            }
            2 => self.game.set_sprite_state(slot, 0),
            _ => {}
        }
    }

    pub fn priest_run_rescue_cutscene(&mut self, slot: usize) {
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.set_sprite_head_direction(slot, 0);
                self.game.set_sprite_scratch_d(slot, 0);
                if self.game.sprite(slot).main_delay() == 0 {
                    self.body().sprite_show_message_unconditional(0x17);
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.change(|data: &mut Rescue| data.stage = 1);
                    self.priest_spawn_rescued_princess();
                    self.game.hero_mut().is_held = 1;
                    self.game.story_mut().map_marker = 1;
                }
            }
            1 => {
                if self.game.shared::<Rescue>().stage == 2 {
                    self.body().sprite_show_message_unconditional(0x18);
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                }
            }
            2 => {
                if self.mind().hears_yes() {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.game.hero_mut().is_held = 0;
                } else {
                    self.game.set_sprite_ai_state(slot, 1);
                }
            }
            3 => {
                let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
                self.game.set_sprite_head_direction(slot, direction);
                let message = self.body().sprite_show_solicited_message(slot, 0x16);
                if message & 0x100 != 0 {
                    self.game.set_sprite_scratch_d(slot, message as u8);
                    self.game.set_sprite_head_direction(slot, message as u8);
                }
            }
            _ => {}
        }
    }

    pub fn priest_chillin(&mut self, slot: usize) {
        let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
        self.game.set_sprite_head_direction(slot, direction);
        let message_id = if self.game.pack().pendants & 7 == 7 {
            0x1a
        } else if self.game.story().map_marker >= 3 {
            0x19
        } else {
            0x16
        };
        let message = self.body().sprite_show_solicited_message(slot, message_id);
        if message & 0x100 != 0 {
            self.game.set_sprite_scratch_d(slot, message as u8);
            self.game.set_sprite_head_direction(slot, message as u8);
            self.game.set_amount(Amount::HealthRefill, 0xa0);
        }
    }

    pub fn priest_spawn_rescued_princess(&mut self) {
        let Some((spawned, _)) = self.runtime.sprite_spawn_dynamically(self.game, 0, 0x76) else {
            return;
        };
        let layer = self
            .game
            .trail_look(usize::from(self.game.companion().step))
            & 3;
        self.game.set_sprite_scratch_d(spawned, layer);
        self.game.set_sprite_head_direction(spawned, layer);
        self.set_sprite_x(spawned, self.game.hero().x);
        self.set_sprite_y(spawned, self.game.hero().y);
        self.game.set_sprite_subtype2(spawned, 1);
        self.game.companion_mut().kind = 0;
        self.game.set_sprite_ignore_projectile(
            spawned,
            self.game
                .sprite(spawned)
                .ignore_projectile()
                .wrapping_add(1),
        );
        self.game.set_sprite_flags4(spawned, 3);
    }

    pub fn sprite_uncle(&mut self, slot: usize) {
        self.runtime.uncle_draw(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        if self.game.sprite(slot).subtype2() == 0 {
            self.uncle_at_house(slot);
        } else {
            self.uncle_in_passage(slot);
        }
    }

    pub fn uncle_at_house(&mut self, slot: usize) {
        const DELAY: [u8; 2] = [64, 224];
        const DIRECTION: [u8; 2] = [2, 1];
        const X_VELOCITY: [i8; 4] = [0, 0, -12, 12];
        const Y_VELOCITY: [i8; 4] = [-12, 12, 0, 0];
        self.body().sprite_move_xy(slot);
        match self.game.sprite(slot).ai_state() {
            0 => {
                self.game.hero_mut().previous_x = 0x940;
                self.game.hero_mut().previous_y = 0x215a;
                self.body().sprite_show_message_unconditional(0x1f);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
            }
            1 => {
                if self.game.scene().frame & 3 != 0 {
                    return;
                }
                if self.game.display().tint_red != 32 {
                    self.game.display_mut().tint_red = self.game.display().tint_red.wrapping_sub(1);
                    self.game.display_mut().tint_green =
                        self.game.display().tint_green.wrapping_sub(1);
                    return;
                }
                self.game.hero_mut().bed_pose = self.game.hero().bed_pose.wrapping_add(1);
                self.game.hero_mut().bed_state = self.game.hero().bed_state.wrapping_add(1);
                self.game.hero_mut().y = 0x2157;
                self.game.hero_mut().is_held = 1;
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
            }
            2 => {
                self.body().sprite_show_message_unconditional(0x0d);
                self.game.sounds_mut().song = 3;
                self.game.set_sprite_graphics(slot, 1);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
            }
            3 => {
                self.game
                    .set_sprite_graphics(slot, self.game.scene().frame >> 3 & 1);
                if self.game.sprite(slot).main_delay() == 0 {
                    let phase = usize::from(self.game.sprite(slot).scratch_a());
                    if phase == 2 {
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                    } else {
                        self.game.set_sprite_scratch_a(slot, phase as u8 + 1);
                        if phase == 0 {
                            self.game.set_sprite_y_low(
                                slot,
                                self.game.sprite(slot).y_low().wrapping_sub(2),
                            );
                        }
                        self.game.set_sprite_main_delay(slot, DELAY[phase]);
                        let direction = usize::from(DIRECTION[phase]);
                        self.game.set_sprite_scratch_d(slot, direction as u8);
                        self.game.set_sprite_signed_field(
                            slot,
                            SpriteField::VelocityX,
                            X_VELOCITY[direction],
                        );
                        self.game.set_sprite_signed_field(
                            slot,
                            SpriteField::VelocityY,
                            Y_VELOCITY[direction],
                        );
                    }
                }
            }
            4 => {
                self.game.companion_mut().kind = 5;
                self.game.companion_mut().speaks_in = 0xdf3;
                self.game.story_mut().events = self.game.story().events | 0x10;
                self.game.set_sprite_state(slot, 0);
                self.game.hero_mut().is_held = 0;
            }
            _ => {}
        }
    }

    pub fn uncle_in_passage(&mut self, slot: usize) {
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.body().sprite_check_damage_to_link_same_layer(slot) {
                    self.runtime.link_cancel_dash(self.game);
                }
                if self.body().sprite_show_message_on_contact(slot, 0xe) & 0x100 != 0 {
                    self.game.companion_mut().kind = 0;
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                }
            }
            1 => {
                self.game.hero_mut().receipt_method = 0;
                self.runtime.link_receive_item(self.game, 0, 0);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game.set_sprite_graphics(slot, 1);
                self.game.world_state_mut().starting_point = 3;
                self.game.story_mut().events = self.game.story().events | 1;
                self.game.story_mut().progress = 1;
            }
            _ => {}
        }
    }

    pub fn sprite_76_zelda(&mut self, slot: usize) {
        self.runtime.crystal_maiden_draw(self.game, slot);
        if self.body().sprite_return_if_inactive(slot) {
            return;
        }
        self.body().sprite_behave_as_barrier(slot);
        if self.body().sprite_track_body_to_head(slot) {
            self.body().sprite_move_xy(slot);
        }
        match self.game.sprite(slot).subtype2() {
            0 => self.zelda_in_cell(slot),
            1 => self.zelda_entering_sanctuary(slot),
            2 => self.zelda_at_sanctuary(slot),
            _ => {}
        }
    }

    pub fn zelda_in_cell(&mut self, slot: usize) {
        const X_VELOCITY: [i8; 4] = [0, 0, -9, 9];
        const Y_VELOCITY: [i8; 4] = [-9, 9, 0, 0];
        let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
        self.game.set_sprite_head_direction(slot, direction);
        match self.game.sprite(slot).ai_state() {
            0 => {
                if !self.body().sprite_check_damage_to_link_same_layer(slot) {
                    return;
                }
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game.hero_mut().is_held = self.game.hero().is_held.wrapping_add(1);
                let direction = usize::from(self.game.sprite(slot).head_direction());
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityX,
                    X_VELOCITY[direction],
                );
                self.game.set_sprite_signed_field(
                    slot,
                    SpriteField::VelocityY,
                    Y_VELOCITY[direction],
                );
                self.game.set_sprite_main_delay(slot, 16);
            }
            1 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.body().sprite_show_message_unconditional(0x1c);
                    self.game.set_sprite_velocity_x(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                    self.game.sounds_mut().song = 25;
                }
                self.game
                    .set_sprite_graphics(slot, self.game.scene().frame >> 3 & 1);
            }
            2 => {
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.body().sprite_show_message_unconditional(0x25);
            }
            3 => {
                if !self.mind().hears_yes() {
                    self.game.set_sprite_ai_state(slot, 2);
                } else {
                    self.game.set_sprite_ai_state(
                        slot,
                        self.game.sprite(slot).ai_state().wrapping_add(1),
                    );
                    self.body().sprite_show_message_unconditional(0x24);
                }
            }
            4 => {
                self.game.hero_mut().is_held = 0;
                self.game.world_state_mut().starting_point = 2;
                self.runtime.save_palace_deaths(self.game);
                self.game.companion_mut().kind = 1;
                self.runtime.dungeon_flag_room_data_quadrants(self.game);
                self.runtime.sprite_become_follower(self.game, slot);
                self.game.set_sprite_state(slot, 0);
                self.game.sounds_mut().song = 16;
            }
            _ => {}
        }
    }

    pub fn zelda_entering_sanctuary(&mut self, slot: usize) {
        const DELAY: [u8; 4] = [38, 26, 44, 1];
        const DIRECTION: [u8; 4] = [1, 3, 1, 2];
        const X_VELOCITY: [i8; 4] = [0, 0, -9, 9];
        const Y_VELOCITY: [i8; 4] = [-9, 9, 0, 0];
        match self.game.sprite(slot).ai_state() {
            0 => {
                if self.game.sprite(slot).main_delay() == 0 {
                    let phase = usize::from(self.game.sprite(slot).scratch_a());
                    if phase >= 4 {
                        self.game.set_sprite_ai_state(
                            slot,
                            self.game.sprite(slot).ai_state().wrapping_add(1),
                        );
                        self.game.set_sprite_head_direction(slot, 0);
                        self.game.set_sprite_scratch_d(slot, 0);
                        self.game.set_sprite_velocity_x(slot, 0);
                        self.game.set_sprite_velocity_y(slot, 0);
                        return;
                    }
                    self.game.set_sprite_main_delay(slot, DELAY[phase]);
                    let direction = usize::from(DIRECTION[phase]);
                    self.game.set_sprite_scratch_d(slot, direction as u8);
                    self.game.set_sprite_head_direction(slot, direction as u8);
                    self.game.set_sprite_scratch_a(slot, phase as u8 + 1);
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityX,
                        X_VELOCITY[direction],
                    );
                    self.game.set_sprite_signed_field(
                        slot,
                        SpriteField::VelocityY,
                        Y_VELOCITY[direction],
                    );
                }
                self.game
                    .set_sprite_graphics(slot, self.game.scene().frame >> 3 & 1);
            }
            1 => {
                self.body().sprite_show_message_unconditional(0x1d);
                self.game
                    .set_sprite_ai_state(slot, self.game.sprite(slot).ai_state().wrapping_add(1));
                self.game.change(|data: &mut Rescue| data.stage = 2);
                self.game.world_state_mut().starting_point = 1;
                self.runtime.save_palace_deaths(self.game);
                self.game.story_mut().progress = 2;
                self.runtime
                    .sprite_load_graphics_properties_light_world_only(self.game);
            }
            2 => {
                let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
                self.game.set_sprite_head_direction(slot, direction);
                let message = self.body().sprite_show_solicited_message(slot, 0x1e);
                if message & 0x100 != 0 {
                    self.game.set_sprite_scratch_d(slot, message as u8);
                    self.game.set_sprite_head_direction(slot, message as u8);
                }
            }
            _ => {}
        }
    }

    pub fn zelda_at_sanctuary(&mut self, slot: usize) {
        let direction = self.body().sprite_direction_to_face_link(slot).0 ^ 3;
        self.game.set_sprite_head_direction(slot, direction);
        let message_id = if self.game.pack().pendants & 7 == 7 {
            0x27
        } else if self.game.story().map_marker >= 3 {
            0x26
        } else {
            0x1e
        };
        let message = self.body().sprite_show_solicited_message(slot, message_id);
        if message & 0x100 != 0 {
            self.game.set_sprite_scratch_d(slot, message as u8);
            self.game.set_sprite_head_direction(slot, message as u8);
            self.game.set_amount(Amount::HealthRefill, 0xa0);
        }
    }
}
