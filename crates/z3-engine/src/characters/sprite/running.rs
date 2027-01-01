//! Runs every character once in a turn.

use super::*;

impl<'a, 'h, H: SpriteHooks> Sprite<'a, 'h, H> {
    pub fn sprite_return_if_inactive(&self, slot: usize) -> bool {
        self.game.sprite(slot).state() != 9
            || self.game.cast().are_paused != 0
            || self.game.scene().step != 0
            || self.game.sprite(slot).deflection_bits() & 0x80 == 0
                && self.game.sprite(slot).pause() != 0
    }
    pub fn sprite_return_if_paused(&self, slot: usize) -> bool {
        self.game.cast().are_paused != 0
            || self.game.scene().step != 0
            || self.game.sprite(slot).deflection_bits() & 0x80 == 0
                && self.game.sprite(slot).pause() != 0
    }
    pub fn sprite_check_if_overlords_clear(&self) -> bool {
        self.game.controllers().room_clear()
    }
    pub fn sprite_check_if_room_is_clear(&self) -> bool {
        (0..16)
            .all(|i| self.game.sprite(i).state() == 0 || self.game.sprite(i).flags4() & 0x40 != 0)
            && self.sprite_check_if_overlords_clear()
            && !blocks_other_groups(&self.game, false)
    }
    pub fn sprite_check_if_screen_is_clear(&self) -> bool {
        (0..16).all(|i| {
            self.game.sprite(i).state() == 0
                || self.game.sprite(i).flags4() & 0x40 != 0
                || self.sprite_get_x(i).wrapping_sub(self.game.camera().back_x) >= 256
                || self.sprite_get_y(i).wrapping_sub(self.game.camera().back_y) >= 256
        }) && self.sprite_check_if_overlords_clear()
            && !blocks_other_groups(&self.game, true)
    }
    pub fn sprite_check_if_link_is_busy(&self) -> bool {
        if self.game.hero().recoil
            | self.game.hero().receive_pose
            | (self.game.hero().carries & 0x80)
            != 0
        {
            return true;
        }
        (0..5)
            .rev()
            .any(|slot| self.game.ancilla(slot).kind() == 0x27)
    }
    pub fn sprite_inactive_sprite(&mut self, slot: usize) {
        if self.game.scene().indoors == 0 {
            self.game.set_sprite_scratch_n_word(slot, 0xffff);
        } else {
            self.game.set_sprite_scratch_n(slot, 0xff);
        }
    }
    pub fn sprite_func3(&mut self, slot: usize) {
        self.game.set_sprite_state(slot, 6);
        self.game.set_sprite_main_delay(slot, 31);
        self.game.set_sprite_flags2(slot, 3);
    }
    pub fn sprite_func18(&mut self, slot: usize, new_type: u8) {
        self.game.set_sprite_kind(slot, new_type);
        self.sprite_prep_load_properties(slot);
        self.hooks.sprite_spawn_poof_garnish(&mut self.game, slot);
        self.game.sounds_mut().effect_b = 0;
        self.hooks.sprite_sfx3_with_pan(&mut self.game, slot, 0x32);
        self.game.set_sprite_hit_timer(slot, 0);
        self.game.set_sprite_damage(slot, 0);
    }
    pub fn sprite_hit_timer31(&mut self, slot: usize) {
        if self.game.amount(Amount::CharacterHealth(slot as u8)) <= self.hit_strength(slot)
            && let Some(message) = self
                .game
                .quest()
                .last_words(self.game.memory(), self.game.sprite(slot).kind())
        {
            self.game.dialogue_mut().number = message;
            self.sprite_show_message_minimal();
        }
    }
    pub fn sprite_timers_and_cel(&mut self, slot: usize) {
        self.sprite_get_16_bit_coords(slot);
        let bytes = (self.game.sprite(slot).flags2() & 0x1f).wrapping_add(1) * 4;
        if self.game.drawing().sorts != 0 {
            if self.game.sprite(slot).floor() != 0 {
                self.cel_allocate_from_region_f(bytes);
            } else {
                self.cel_allocate_from_region_d(bytes);
            }
        } else {
            self.cel_allocate_from_region_a(bytes);
        }
        if self.game.scene().step | self.game.cast().are_paused == 0 {
            self.game.sprite_mut(slot).tick_action_delays();
            let timer = self.game.sprite(slot).hit_timer() & 0x7f;
            if timer != 0 {
                if self.game.sprite(slot).state() >= 9 && timer == 31 {
                    self.sprite_hit_timer31(slot);
                } else if self.game.sprite(slot).state() >= 9 && timer == 24 {
                    self.sprite_segment_recoil(slot);
                }
                if self.game.sprite(slot).damage() < 251 {
                    self.game.set_sprite_object_priority(
                        slot,
                        self.game.sprite(slot).hit_timer().wrapping_mul(2) & 0xe,
                    );
                }
                self.game
                    .set_sprite_hit_timer(slot, self.game.sprite(slot).hit_timer().wrapping_sub(1));
            } else {
                self.game.set_sprite_hit_timer(slot, 0);
                self.game.set_sprite_object_priority(slot, 0);
            }
            self.game.sprite_mut(slot).tick_last_delay();
        }
        const PRIORITIES: [u8; 4] = [0x20, 0x10, 0x30, 0x30];
        let mut floor = self.game.hero().layer;
        if floor != 3 {
            floor = self.game.sprite(slot).floor();
        }
        self.game.set_sprite_object_priority(
            slot,
            self.game.sprite(slot).object_priority() & 0xcf | PRIORITIES[usize::from(floor)],
        );
    }
    pub fn sprite_execute_single(&mut self, slot: usize) {
        self.draw_near_character(slot);
        let state = self.game.sprite(slot).state();
        if state != 0 {
            self.sprite_timers_and_cel(slot);
        }
        match SPRITE_EXECUTE_SINGLE[usize::from(state)] {
            0 => self.sprite_inactive_sprite(slot),
            1 => self.sprite_module_fall1(slot),
            2 => self.sprite_module_poof(slot),
            3 => self.sprite_module_drown(slot),
            4 => self.sprite_module_explode(slot),
            5 => self.sprite_module_fall2(slot),
            6 => self.sprite_module_die(slot),
            7 => self.sprite_module_burn(slot),
            8 => self.run_sprite_module_initialize(slot),
            9 => self.run_sprite_active_main(slot),
            10 => self.sprite_module_carried(slot),
            11 => self.sprite_module_stunned(slot),
            _ => unreachable!("invalid sprite state"),
        }
    }

    pub fn execute_cached_sprites(&mut self) {
        if self.game.scene().indoors == 0
            || self.game.scene().step == 0
            || self.game.scene().step == 14
            || self.game.cast().shows_last_screen == 0
        {
            self.game.cast_mut().shows_last_screen = 0;
            return;
        }
        for slot in SpriteSlot::all().rev() {
            let slot = slot.index();
            self.game.cast_mut().slot = slot as u8;
            if self.game.cached_sprite_present(slot) {
                self.uncache_and_execute_sprite(slot);
            }
        }
    }

    pub fn sprite_main(&mut self) {
        if self.game.scene().indoors == 0 {
            for slot in 0..5 {
                self.game.set_ancilla_floor(slot, 0);
            }
            self.sprite_proximity_activation();
        }
        self.game.cast_mut().in_second_world = u8::from(self.game.world_state().world != 0);
        if self.game.scene().step == 0 {
            self.game.hero_mut().dragged_x = 0;
            self.game.hero_mut().dragged_y = 0;
        }
        self.cel_reset_region_bases();
        self.garnish_execute_upper_slots();
        let (x, y) = (self.game.hero().x, self.game.hero().y);
        self.game.draw_near(x, y);
        self.hooks.follower_main(&mut self.game);
        self.game.stop_drawing_near();
        self.game.hero_mut().touched_character = self.game.hero().near_character;
        self.game.hero_mut().near_character = 0;
        self.game.work_mut().part_offset[1] = 0x80;
        let damage_timer = self.game.hero().recoils_from_hit;
        self.game.hero_mut().recoils_from_hit = if damage_timer & 0x7f != 0 {
            damage_timer.wrapping_sub(1)
        } else {
            0
        };
        self.game.hero_mut().cannot_lift = 0;
        self.game.hero_mut().raised_sword_pose = 0;
        self.game.hero_mut().cannot_move = 0;
        if self.game.cast().are_alert != 0 {
            self.game.cast_mut().are_alert = self.game.cast().are_alert.wrapping_sub(1);
        }
        self.hooks.ancilla_main(&mut self.game);
        self.hooks.overlord_main(&mut self.game);
        self.game.cast_mut().borrowed_arrows_gone = 0;
        for slot in SpriteSlot::all().rev() {
            let slot = slot.index();
            self.game.cast_mut().slot = slot as u8;
            self.sprite_execute_single(slot);
        }
        self.game.stop_drawing_near();
        self.garnish_execute_lower_slots();
        self.game.camera_mut().last_step[0] = 0;
        self.game.camera_mut().last_step[0x1] = 0;
        self.execute_cached_sprites();
        self.game.stop_drawing_near();
        self.run_other_groups();
        if self.game.look().half_slot != 0 {
            self.game.look_mut().loaded_characters = self.game.look().half_slot;
        }
    }

    /// Runs the characters the original had no room for, each group with its
    /// own pictures.
    pub(super) fn run_other_groups(&mut self) {
        for number in 1..self.game.group_count() {
            let cursor = self.game.picture_cursor();
            let group = self.game.enter_group(number);
            self.game.exchange_pictures(group);
            self.cel_reset_region_bases();
            for slot in SpriteSlot::all().rev() {
                self.game.cast_mut().slot = slot.index() as u8;
                self.sprite_execute_single(slot.index());
            }
            self.execute_cached_sprites();
            self.game.stop_drawing_near();
            self.game.exchange_pictures(group);
            self.game.leave_group(group);
            self.game.restore_picture_cursor(&cursor);
        }
    }

    /// Does the same for every group of characters. The number is 0 for the
    /// one that is in the working slots now.
    pub(super) fn in_every_group(&mut self, mut run: impl FnMut(&mut Self, usize)) {
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            run(self, number);
            self.game.leave_group(group);
        }
    }

    pub fn uncache_and_execute_sprite(&mut self, slot: usize) {
        let backup = self.game.activate_cached_sprite(slot);
        self.sprite_execute_single(slot);
        if self.game.sprite(slot).pause() != 0 {
            self.game.clear_cached_sprite(slot);
        }
        self.game.restore_sprite_transient(slot, backup);
    }

    pub fn sprite_return_if_phasing_out(&mut self, slot: usize) -> bool {
        if self.game.sprite(slot).stunned() == 0
            || self.game.scene().step | self.game.cast().are_paused != 0
        {
            return false;
        }
        if self.game.scene().frame & 1 == 0 {
            self.game
                .set_sprite_stunned(slot, self.game.sprite(slot).stunned().wrapping_sub(1));
        }
        let timer = self.game.sprite(slot).stunned();
        if timer == 0 {
            self.game.set_sprite_state(slot, 0);
        } else if timer >= 0x28 || timer & 1 != 0 {
            return false;
        }
        let mut info = PrepCelCoordsRet::default();
        self.sprite_prep_cel_coord_or_double_ret(slot, &mut info);
        true
    }

    pub fn sprite_return_if_recoiling(&mut self, slot: usize) -> bool {
        let mut timer = self.game.sprite(slot).scratch_f();
        if timer == 0 {
            return false;
        }
        if timer & 0x7f == 0 {
            self.game.set_sprite_scratch_f(slot, 0);
            return false;
        }
        let old_y = self.game.sprite(slot).velocity_y();
        let old_x = self.game.sprite(slot).velocity_x();
        timer = timer.wrapping_sub(1);
        self.game.set_sprite_scratch_f(slot, timer);
        if timer == 0
            && (self.game.sprite(slot).recoil_x().wrapping_add(0x20) >= 0x40
                || self.game.sprite(slot).recoil_y().wrapping_add(0x20) >= 0x40)
        {
            timer = 144;
            self.game.set_sprite_scratch_f(slot, timer);
        }
        if (timer as i8) >= 0
            && self.game.scene().frame & SPRITE2_RETURN_IF_RECOILING_MASKS[usize::from(timer >> 2)]
                == 0
        {
            self.game
                .set_sprite_velocity_y(slot, self.game.sprite(slot).recoil_y());
            self.game
                .set_sprite_velocity_x(slot, self.game.sprite(slot).recoil_x());
            let collision = if (self.game.sprite(slot).bump_damage() as i8) >= 0 {
                self.sprite_check_tile_collision(slot) & 0xf
            } else {
                0
            };
            if collision != 0 {
                if collision < 4 {
                    self.game.set_sprite_recoil_x(slot, 0);
                    self.game.set_sprite_velocity_x(slot, 0);
                } else {
                    self.game.set_sprite_recoil_y(slot, 0);
                    self.game.set_sprite_velocity_y(slot, 0);
                }
            } else {
                self.sprite_move_xy(slot);
            }
        }
        self.game.set_sprite_velocity_y(slot, old_y);
        self.game.set_sprite_velocity_x(slot, old_x);
        !self.game.character_rules(slot).acts_while_recoiling
    }
}
