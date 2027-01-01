//! Stairs of every kind.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_detect_staircase(&mut self) {
        const BUGGY_LOOKUP: [i16; 8] = [7, 24, 8, 8, 0, 0, -1, 17];
        let direction = self.game.hero().direction & 12;
        if direction == 0 {
            return;
        }
        let y = self
            .game
            .hero()
            .y
            .wrapping_add_signed(BUGGY_LOOKUP[usize::from(direction >> 1)]);
        let position = usize::from(
            ((y & 0x1f8) << 3)
                | ((self.game.hero().x & 0x1f8) >> 3)
                | if self.game.hero().layer != 0 {
                    0x1000
                } else {
                    0
                },
        );
        let attribute = self.collision_attribute(TileWordIndex::new(
            position + if direction == 4 { 0x80 } else { 0 },
        ));
        if !matches!(attribute, 0x26 | 0x38 | 0x39 | 0x5e | 0x5f) {
            return;
        }
        let staircase = self.collision_attribute(TileWordIndex::new(position + xy(0, 1)));
        if staircase & 0xf8 != 0x30 {
            return;
        }
        if self.game.hero().carries & 0x80 != 0 {
            self.game.hero_mut().y = self.game.hero().previous_y;
            return;
        }
        self.game.room_mut().stairs = staircase;
        self.game.room_mut().stairs_row = (position >> 8) as u8;
        self.game.room_mut().previous = self.game.room().number;
        self.dungeon_flag_room_data_quadrants();
        if matches!(attribute, 0x38 | 0x39) {
            self.game.room_mut().stairs_timer = 0x20;
            if attribute == 0x38 {
                self.dungeon_start_inter_room_trans_up();
            } else {
                self.dungeon_start_inter_room_trans_down();
            }
        }
        let index = usize::from(staircase & 3);
        at::put_low(
            self.game.room().destinations[0x1 + index],
            &mut self.game.room_mut().number,
        );
        self.game.room_mut().stairs_plane = self.game.room().stairs_planes[index];
        self.game.room_mut().arrives_in_front =
            if self.game.hero().layer != 0 || self.game.hero().collision_layer != 0 {
                2
            } else {
                0
            };
        self.game.scene_mut().substep = 0;
        self.game.hero_mut().pushes = 0;
        self.game.hero_mut().swing_delay = 0;
        self.game.hero_mut().tool_buttons = 0;
        self.game.hero_mut().sword_step = 0;
        self.game.hero_mut().keeps_facing &= !1;
        match attribute {
            0x26 => {
                self.game.scene_mut().step = 6;
                self.game.sounds_mut().effect_a = if self.game.room().stairs_plane < 0x34 {
                    22
                } else {
                    24
                };
            }
            0x38 | 0x39 => {
                self.game.scene_mut().step = if attribute == 0x38 { 18 } else { 19 };
                self.game.hero_mut().push_delay = 7;
            }
            _ => {
                self.used_for_straight_inter_room_staircase();
                self.game.scene_mut().step = 14;
            }
        }
    }

    pub fn spiral_stairs_make_nearby_walls_high_priority_entering(&mut self) {
        let index = usize::from(self.game.room().stairs & 3);
        let position = usize::from(self.game.stairs().places[index]).wrapping_sub(4);
        self.game.room_mut().stairs_position = (position as u16).wrapping_mul(2);
        self.spiral_stairs_set_nearby_wall_priority(position, true);
    }

    pub fn spiral_stairs_make_nearby_walls_low_priority(&mut self) {
        let position = usize::from(self.game.room().stairs_position >> 1);
        self.spiral_stairs_set_nearby_wall_priority(position, false);
    }

    pub(super) fn spiral_stairs_set_nearby_wall_priority(&mut self, position: usize, high: bool) {
        for column in 0..5 {
            for row in 0..4 {
                let index = position + xy(column, row);
                if high {
                    self.raise_tile(index);
                } else {
                    self.set_tile(index, self.tile(index) & !IN_FRONT);
                }
            }
        }
        let transfer = self.hooks.dungeon_prep_overlay_transfer_next(
            &mut self.game,
            0,
            (position as u16).wrapping_mul(2),
        );
        self.hooks.dungeon_prep_overlay_transfer_next(
            &mut self.game,
            transfer,
            (position as u16).wrapping_mul(2).wrapping_add(8),
        );
        self.game.display_mut().pending_tile_edits = 1;
    }

    pub fn module07_06_fat_inter_room_stairs(&mut self) {
        let state = self.game.scene().substep;
        if state >= 3 {
            self.dungeon_load_attribute_selectable();
        }
        let mut skip_moving_animation = false;
        if state >= 13 {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
            let timer = self.game.room().stairs_timer;
            if timer != 0 {
                self.game.room_mut().stairs_timer = timer.wrapping_sub(1);
                if timer == 0x10 {
                    self.game.hero_mut().gait_change = 2;
                }
                self.game.hero_mut().direction = if self.game.room().stairs & 4 != 0 {
                    4
                } else {
                    8
                };
                self.hooks.link_handle_velocity(&mut self.game);
                self.dungeon_handle_camera();
            } else {
                // C's `goto table` skips Link_HandleMovingAnimation once
                // staircase_var1 reaches zero.
                skip_moving_animation = true;
            }
        }
        if !skip_moving_animation {
            self.hooks
                .link_handle_moving_animation_full_long_entry(&mut self.game);
        }
        match state {
            0 => self.reset_transition_props_and_advance_reset_interface(),
            1 => {
                self.hooks.apply_palette_filter_bounce(&mut self.game);
                if self.game.look().countdown.to_le_bytes()[0] != 0 {
                    self.hooks.apply_palette_filter_bounce(&mut self.game);
                }
            }
            2 => self.dungeon_initialize_room_from_special(),
            3 => self.dungeon_transition_trigger_bgc34_update_and_advance(),
            4 => self.dungeon_transition_trigger_bgc56_update_and_advance(),
            5 => self.dungeon_transition_load_sprite_gfx(),
            6 => self.dungeon_transition_adjust_for_fat_stair_scroll(),
            7 | 9 => self.dungeon_inter_room_trans_state4(),
            8 => self.dungeon_inter_room_trans_not_dark_room(),
            10 | 12 => self.dungeon_spiral_staircase11(),
            11 | 13 => self.dungeon_spiral_staircase12(),
            14 => self.dungeon_double_apply_and_increment_grayscale(),
            15 => self.dungeon_staircase14(),
            16 if self.game.look().direction.to_le_bytes()[0]
                | self.game.look().countdown.to_le_bytes()[0]
                == 0
                && self.game.area().load_step == 5 =>
            {
                self.reset_then_cache_room_entry_properties()
            }
            _ => {}
        }
    }

    pub fn dungeon_spiral_staircase11(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_inter_room_trans_state9(&mut self) {
        if self.game.room().is_dark | self.game.room().was_dark != 0 {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
        }
        self.dungeon_inter_room_trans_state4();
    }

    pub fn dungeon_spiral_staircase12(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.dungeon_prepare_next_room_quadrant_upload();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_spiral_staircase17(&mut self) {
        self.spiral_stairs_find_landing_spot();
        let timer = self.game.room().stairs_timer.wrapping_sub(1);
        self.game.room_mut().stairs_timer = timer;
        if timer == 0 {
            self.game.room_mut().stairs_timer = if self.game.room().stairs & 4 != 0 {
                10
            } else {
                24
            };
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        }
    }

    pub fn dungeon_spiral_staircase18(&mut self) {
        self.spiral_stairs_find_landing_spot();
        let timer = self.game.room().stairs_timer.wrapping_sub(1);
        self.game.room_mut().stairs_timer = timer;
        if timer == 0 {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
            self.game.area_mut().load_step = 0;
        }
    }

    pub fn module07_0e_13_set_room_and_layer_and_cache(&mut self) {
        let plane = usize::from(self.game.room().stairs_plane);
        self.game.hero_mut().collision_layer = TELEPORT_PIT_LEVEL1[plane] as u8;
        self.game.hero_mut().layer = TELEPORT_PIT_LEVEL2[plane] as u8;
        self.game.display_mut().visible_layers |= 0x10;
        self.game.display_mut().blend_layers &= 0x0f;
        if self.game.room().stairs & 4 == 0 {
            self.spiral_stairs_make_nearby_walls_low_priority();
        }
        at::put_low(
            self.game.room().number.to_le_bytes()[0],
            &mut self.game.room_mut().shown,
        );
        self.reset_then_cache_room_entry_properties();
    }

    pub fn dungeon_sync_backgrounds_from_spiral_stairs(&mut self) {
        if self
            .game
            .quest()
            .follower_leaves_on_stairs(self.game.companion().kind, self.game.room().number)
        {
            self.game.companion_mut().kind = 0;
        }
        let old_layer = self.game.hero().layer;
        let descending = self.game.room().stairs & 4 != 0;
        self.game.hero_mut().y =
            self.game
                .hero()
                .y
                .wrapping_add(if descending { 48 } else { 0xffd0 });
        let plane = usize::from(self.game.room().stairs_plane);
        self.game.hero_mut().layer = TELEPORT_PIT_LEVEL2[plane] as u8;
        self.spiral_stairs_make_nearby_walls_high_priority_exiting();
        self.game.hero_mut().layer = old_layer;
        self.game.hero_mut().y =
            self.game
                .hero()
                .y
                .wrapping_add(if descending { 0xffd0 } else { 48 });
        self.game.camera_mut().front_x = self.game.camera().back_x;
        self.game.camera_mut().front_y = self.game.camera().back_y;
        self.dungeon_adjust_for_room_layout();
        let mut sub = SPIRAL_TAB1[usize::from(self.game.room().back_layer)] as u8;
        let mut main = 0x16;
        if sub & 0x80 != 0 {
            main = 0x17;
            sub = 0;
        }
        if self.game.room().back_layer == 2 {
            sub = 3;
        }
        self.game.display_mut().visible_layers = main;
        self.game.display_mut().blend_layers = sub;
        self.game.room_mut().floor =
            self.game
                .room()
                .floor
                .wrapping_add(if descending { 0xff } else { 1 });
        self.game.room_mut().stairs_timer = 24;
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.hooks.hud_restore_torch_background(&mut self.game);
        self.dungeon_inter_room_trans_not_dark_room();
    }

    pub fn dungeon_transition_adjust_for_fat_stair_scroll(&mut self) {
        self.game.camera_mut().front_x = self.game.camera().back_x;
        self.game.camera_mut().front_y = self.game.camera().back_y;
        self.dungeon_adjust_for_room_layout();
        let mut sub = SPIRAL_TAB1[usize::from(self.game.room().back_layer)] as u8;
        let mut main = 0x16;
        if sub & 0x80 != 0 {
            main = 0x17;
            sub = 0;
        }
        self.game.display_mut().visible_layers = main;
        self.game.display_mut().blend_layers = sub;
        self.game.hero_mut().gait_change = 1;
        if self.game.room().stairs & 4 != 0 {
            self.game.room_mut().floor = self.game.room().floor.wrapping_sub(1);
            self.game.room_mut().stairs_timer = 32;
            self.game.sounds_mut().effect_a = 0x19;
        } else {
            self.game.room_mut().floor = self.game.room().floor.wrapping_add(1);
            self.game.room_mut().stairs_timer = 48;
            self.game.sounds_mut().effect_a = 0x17;
        }
        self.game.sounds_mut().effect_b = 0x24;
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.dungeon_inter_room_trans_not_dark_room();
    }

    pub fn module07_08_00_init_stairs(&mut self) {
        self.game.hero_mut().wades_in = 0;
        let (timer, sound) = if self.game.hero().direction & 8 != 0 {
            self.game.hero_mut().collision_layer = 0;
            if self.game.room().inner_stairs as u8 != 2 {
                self.game.hero_mut().layer = 0;
            }
            (0x38, 23)
        } else {
            (0x3c, 25)
        };
        self.game.room_mut().stairs_timer = timer;
        self.game.sounds_mut().effect_a = sound;
        self.game.hero_mut().gait_change = 1;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_08_01_climb_stairs(&mut self) {
        if self.game.room().stairs_timer != 0 {
            return;
        }
        if self.game.hero().direction & 4 != 0 {
            self.game.hero_mut().collision_layer = 1;
            if self.game.room().inner_stairs as u8 != 2 {
                self.game.hero_mut().layer = 1;
            }
        }
        self.game.scene_mut().substep = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.scene_mut().step = 0;
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn module07_10_00_init_stairs(&mut self) {
        let (timer, sound) = if self.game.hero().direction & 4 != 0 {
            self.game.hero_mut().collision_layer ^= 1;
            if self.game.room().inner_stairs as u8 != 2 {
                self.game.hero_mut().layer ^= 1;
            }
            (0x38, 23)
        } else {
            (0x3c, 25)
        };
        self.game.room_mut().stairs_timer = timer;
        self.game.sounds_mut().effect_a = sound;
        self.game.hero_mut().gait_change = 1;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_10_01_climb_stairs(&mut self) {
        if self.game.room().stairs_timer != 0 {
            return;
        }
        if self.game.hero().direction & 8 != 0 {
            self.game.hero_mut().collision_layer ^= 1;
            if self.game.room().inner_stairs as u8 != 2 {
                self.game.hero_mut().layer ^= 1;
            }
        }
        self.game.scene_mut().substep = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.scene_mut().step = 0;
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn module07_08_north_intra_room_stairs(&mut self) {
        let timer = self.game.room().stairs_timer;
        if timer != 0 {
            self.game.room_mut().stairs_timer = timer.wrapping_sub(1);
            if timer == 20 {
                self.game.hero_mut().gait_change = 2;
            }
            self.hooks.link_handle_velocity(&mut self.game);
            self.hooks.apply_links_movement_to_camera(&mut self.game);
            self.dungeon_handle_camera();
            self.hooks
                .link_handle_moving_animation_full_long_entry(&mut self.game);
        }
        match self.game.scene().substep {
            0 => self.module07_08_00_init_stairs(),
            1 => self.module07_08_01_climb_stairs(),
            _ => panic!("invalid north intra-room stair state"),
        }
    }

    pub fn module07_10_south_intra_room_stairs(&mut self) {
        let timer = self.game.room().stairs_timer;
        if timer != 0 {
            self.game.room_mut().stairs_timer = timer.wrapping_sub(1);
            if timer == 20 {
                self.game.hero_mut().gait_change = 2;
            }
            self.hooks.link_handle_velocity(&mut self.game);
            self.hooks.apply_links_movement_to_camera(&mut self.game);
            self.dungeon_handle_camera();
            self.hooks
                .link_handle_moving_animation_full_long_entry(&mut self.game);
        }
        match self.game.scene().substep {
            0 => self.module07_10_00_init_stairs(),
            1 => self.module07_10_01_climb_stairs(),
            _ => panic!("invalid south intra-room stair state"),
        }
    }

    pub fn module07_11_0b_prep_destination(&mut self) {
        let mut sub = SPIRAL_TAB1[usize::from(self.game.room().back_layer)] as u8;
        let mut main = 0x16;
        if sub & 0x80 != 0 {
            main = 0x17;
            sub = 0;
        }
        self.game.display_mut().visible_layers = main;
        self.game.display_mut().blend_layers = sub;
        self.game.hero_mut().gait_change = 1;
        let descending = self.game.room().stairs & 4 != 0;
        self.game.room_mut().floor =
            self.game
                .room()
                .floor
                .wrapping_add(if descending { 0xff } else { 1 });
        self.game.room_mut().stairs_timer = if descending { 0x32 } else { 0x3c };
        self.game.sounds_mut().effect_a = if descending { 25 } else { 23 };
        let mut changed_layer = false;
        let direction_adjust = if self.game.scene().step == 18 {
            0xffe0
        } else {
            32
        };
        if self.game.hero().layer != 0 {
            self.game.hero_mut().y = self.game.hero().y.wrapping_add(direction_adjust);
            changed_layer = true;
        }
        let plane = usize::from(self.game.room().stairs_plane);
        self.game.hero_mut().collision_layer = TELEPORT_PIT_LEVEL1[plane] as u8;
        self.game.hero_mut().layer = TELEPORT_PIT_LEVEL2[plane] as u8;
        if self.game.hero().layer != 0 {
            self.game.hero_mut().y = self.game.hero().y.wrapping_add(direction_adjust);
            changed_layer = true;
        }
        if !changed_layer {
            let adjustment = if self.game.scene().step == 18 {
                if descending { 0xffe8 } else { 0xfff8 }
            } else {
                12
            };
            self.game.hero_mut().y = self.game.hero().y.wrapping_add(adjustment);
        }
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.hooks.hud_restore_torch_background(&mut self.game);
        self.dungeon_inter_room_trans_not_dark_room();
    }

    pub fn module07_0e_01_handle_music_and_reset_props(&mut self) {
        let room = self.game.room().number;
        if let Some(approach) = self.game.quest().approach_song(self.game.memory(), room)
            && approach.cleared == Some(false)
            && !(approach.keep_if_playing && self.hooks.is_playing_music_track_here(approach.song))
        {
            self.game.sounds_mut().song = 0xf1;
        }
        self.game.room_mut().stairs_timer = if self.game.room().stairs & 4 != 0 {
            106
        } else {
            88
        };
        self.game.area_mut().load_step = 0;
        self.reset_transition_props_and_advance_submodule();
    }

    pub fn module07_0e_02_apply_filter_if(&mut self) {
        let staircase = self.game.room().stairs_timer;
        if staircase < 9 {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
            if self.game.look().countdown != 0 {
                self.hooks.apply_palette_filter_bounce(&mut self.game);
            }
        }
        if staircase != 0 {
            self.game.room_mut().stairs_timer = staircase.wrapping_sub(1);
        } else {
            self.game.companion_mut().waits = 12;
            self.game.hero_mut().hidden = 12;
        }
    }

    pub fn module07_0e_spiral_stairs(&mut self) {
        let state = self.game.scene().substep;
        if state >= 7 {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
            self.dungeon_load_attribute_selectable();
        }
        self.handle_link_on_spiral_stairs();
        match state {
            0 => self.module07_0e_00_init_priority_and_screens(),
            1 => self.module07_0e_01_handle_music_and_reset_props(),
            2 => self.module07_0e_02_apply_filter_if(),
            3 => self.dungeon_initialize_room_from_special(),
            4 => self.dungeon_transition_trigger_bgc34_update_and_advance(),
            5 => self.dungeon_transition_trigger_bgc56_update_and_advance(),
            6 => self.dungeon_transition_load_sprite_gfx(),
            7 => self.dungeon_sync_backgrounds_from_spiral_stairs(),
            8 | 10 => self.dungeon_inter_room_trans_state4(),
            9 => self.dungeon_inter_room_trans_not_dark_room(),
            11 | 13 => self.dungeon_spiral_staircase11(),
            12 | 14 => self.dungeon_spiral_staircase12(),
            15 => self.dungeon_double_apply_and_increment_grayscale(),
            16 => self.dungeon_advance_then_set_boss_music_unorthodox(),
            17 => self.dungeon_spiral_staircase17(),
            18 => self.dungeon_spiral_staircase18(),
            19 => self.module07_0e_13_set_room_and_layer_and_cache(),
            _ => panic!("invalid spiral-stair transition state"),
        }
    }

    pub fn module07_0e_00_init_priority_and_screens(&mut self) {
        self.spiral_stairs_make_nearby_walls_high_priority_entering();
        if self.game.hero().layer != 0 {
            self.game.display_mut().visible_layers &= 0xf;
            self.game.display_mut().blend_layers |= 0x10;
            self.game.hero_mut().layer = 3;
        }
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn spiral_stairs_make_nearby_walls_high_priority_exiting(&mut self) {
        if self.game.room().stairs & 4 != 0 {
            return;
        }
        let target = self.game.room().stairs_position.wrapping_add(8) & 0x7f;
        // The search goes on behind the list if no staircase of the room fits.
        const BEHIND: usize = 0x8000;
        let Some(staircase) = (0..BEHIND)
            .map(|index| {
                self.game
                    .get_u16(at::DUNG_INTER_STARCASES.unbounded() + index * 2)
            })
            .find(|&position| position.wrapping_mul(2) & 0x7f == target)
        else {
            return;
        };
        let position = usize::from(staircase.wrapping_sub(4));
        self.game.room_mut().stairs_position = (position as u16).wrapping_mul(2);
        for column in 0..5 {
            for row in 0..4 {
                self.raise_tile(position + xy(column, row));
            }
        }
    }

    pub fn module07_11_0a_scroll_camera(&mut self) {
        self.game.hero_mut().hidden = 12;
        self.game.companion_mut().waits = 12;
        let mut direction = usize::from(self.game.area().transition.to_le_bytes()[0]);
        let value = self
            .game
            .camera()
            .back_y
            .wrapping_add(STAIRCASE_TAB3[direction] as u16)
            & !3;
        self.game.camera_mut().front_y = value;
        self.game.camera_mut().back_y = value;
        if value & 0x1fc == self.game.camera().targets[direction] {
            if self.game.scene().step >= 18 {
                direction += 2;
            }
            self.game.hero_mut().y = self
                .game
                .hero()
                .y
                .wrapping_add(STAIRCASE_TAB5[direction] as u16);
            self.game.hero_mut().hidden = 0;
            self.game.companion_mut().waits = 0;
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        }
    }

    pub fn module07_11_11_keep_sliding(&mut self) {
        if self.game.room().stairs_timer == 0 {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        } else {
            self.apply_grayscale_fixed_incremental();
        }
    }

    pub fn module07_11_00_prep_and_reset(&mut self) {
        if self.game.hero().is_running != 0 {
            self.game.hero_mut().is_running = 0;
            self.game.hero_mut().gait = 2;
        }
        self.game.sounds_mut().effect_a = if self.game.room().stairs & 4 != 0 {
            24
        } else {
            22
        };
        if self
            .game
            .quest()
            .staircase_song(self.game.room().number)
            .is_some()
        {
            self.game.sounds_mut().song = 0xf1;
        }
        self.reset_transition_props_and_advance_reset_interface();
    }

    pub fn module07_11_straight_interroom_stairs(&mut self) {
        let state = self.game.scene().substep;
        if state >= 3 {
            self.dungeon_load_attribute_selectable();
        }
        if state >= 13 {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
        }
        let timer = self.game.room().stairs_timer;
        if timer != 0 {
            self.game.room_mut().stairs_timer = timer.wrapping_sub(1);
            if timer == 16 {
                self.game.hero_mut().gait_change = 2;
            }
            self.game.hero_mut().direction = if self.game.scene().step == 18 { 8 } else { 4 };
            self.hooks.link_handle_velocity(&mut self.game);
        }
        self.hooks
            .link_handle_moving_animation_full_long_entry(&mut self.game);
        match state {
            0 => self.module07_11_00_prep_and_reset(),
            1 => self.module07_11_01_fade_out(),
            2 => self.module07_11_02_load_and_prep_room(),
            3 => self.module07_11_03_filter_and_load_bg_chars(),
            4 => self.module07_11_04_filter_do_bg_and_reset_sprites(),
            5 | 7 => self.dungeon_spiral_staircase11(),
            6 | 8 => self.dungeon_spiral_staircase12(),
            9 => self.module07_11_09_load_sprite_graphics(),
            10 => self.module07_11_0a_scroll_camera(),
            11 => self.module07_11_0b_prep_destination(),
            12 | 14 => self.dungeon_inter_room_trans_state4(),
            13 => self.dungeon_inter_room_trans_not_dark_room(),
            15 => self.dungeon_double_apply_and_increment_grayscale(),
            16 => self.module07_11_19_set_song_and_filter(),
            17 => self.module07_11_11_keep_sliding(),
            18 => self.reset_then_cache_room_entry_properties(),
            _ => panic!("invalid straight-stair transition state"),
        }
    }

    pub fn module07_11_02_load_and_prep_room(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.dungeon_load_room();
        self.hooks.dungeon_restore_star_tile_chr(&mut self.game);
        self.hooks.dungeon_transition_aux_gfx(&mut self.game);
        self.dungeon_load_custom_tile_attr();
        self.dungeon_adjust_for_room_layout();
        self.hooks.follower_initialize(&mut self.game);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_11_01_fade_out(&mut self) {
        if self.game.room().stairs_timer < 9 {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
            if self.game.look().countdown.to_le_bytes()[0] == 23 {
                self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
            }
        }
    }

    pub fn module07_11_03_filter_and_load_bg_chars(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.dungeon_transition_trigger_bgc34_update_and_advance();
    }

    pub fn module07_11_04_filter_do_bg_and_reset_sprites(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.dungeon_transition_trigger_bgc56_update_and_advance();
        at::put_low(
            self.game.room().number.to_le_bytes()[0],
            &mut self.game.room_mut().shown,
        );
        self.hooks.dungeon_reset_sprites(&mut self.game);
    }

    pub fn module07_11_09_load_sprite_graphics(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_sub(1);
        self.hooks.load_new_sprite_gfx_set(&mut self.game);
        self.hooks
            .dungeon_handle_translucency_and_palette(&mut self.game);
    }

    pub fn module07_11_19_set_song_and_filter(&mut self) {
        if self.game.area().load_step == 5 && self.game.look().direction.to_le_bytes()[0] == 0 {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
            if let Some(song) = self.game.quest().staircase_song(self.game.room().number) {
                self.game.sounds_mut().song = song;
            }
        }
        self.apply_grayscale_fixed_incremental();
    }

    pub fn used_for_straight_inter_room_staircase(&mut self) {
        for index in (0..10).rev() {
            if self.game.ancilla(index).kind() == 13 {
                self.game.set_ancilla_kind(index, 0);
            }
        }
        if self.game.hero().pose_step >= 5 {
            self.game.hero_mut().pose_step = 0;
        }
        self.game.hero_mut().fraction_x = 0;
        self.game.hero_mut().fraction_y = 0;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().push_delay = 28;
        self.game.hero_mut().stairs_delay = 32;
        self.game.hero_mut().untouchable = 1;
        let descending = self.game.room().stairs & 4 != 0;
        self.hooks
            .ancilla_sfx2_near(&mut self.game, if descending { 0x18 } else { 0x16 });
        self.game.ground_mut().probes[1] =
            self.game
                .hero()
                .x
                .wrapping_add(if descending { 0xfff1 } else { 16 });
        self.game.ground_mut().probes[0] = self.game.hero().y;
    }

    pub fn reposition_link_after_spiral_stairs(&mut self) {
        const X: [i16; 4] = [-28, -28, 24, 24];
        const Y: [i16; 4] = [16, -10, -10, -32];

        self.game.hero_mut().hidden = 0;
        self.game.companion_mut().waits = 0;
        let plane = self.game.room().stairs_plane;
        let shape = self.game.room().arrives_in_front;
        let index = usize::from(plane == 0 && shape != 0)
            + if self.game.room().stairs & 4 != 0 {
                2
            } else {
                0
            };
        self.game.hero_mut().x = self.game.hero().x.wrapping_add_signed(X[index]);
        self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(Y[index]);

        if self.game.display().visible_layers & 0x10 != 0 {
            if plane == 2 {
                self.game.hero_mut().layer = 3;
                self.game.display_mut().visible_layers &= 0x0f;
                self.game.display_mut().blend_layers |= 0x10;
                if shape != 2 {
                    self.game.hero_mut().y = self.game.hero().y.wrapping_add(24);
                }
            }
        } else if plane != 2 {
            self.game.display_mut().visible_layers |= 0x10;
            self.game.display_mut().blend_layers &= 0x0f;
            if shape != 2 {
                self.game.hero_mut().y = self.game.hero().y.wrapping_sub(24);
            }
        }
        self.hooks.follower_initialize(&mut self.game);
    }

    pub fn handle_link_on_spiral_stairs(&mut self) {
        self.game.hero_mut().previous_x = self.game.hero().x;
        self.game.hero_mut().previous_y = self.game.hero().y;
        if self.game.hero().tool_step != 0 {
            return;
        }
        self.game.hero_mut().damage = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().recoil = 0;

        let descending = self.game.room().stairs & 4 != 0;
        self.game.hero_mut().speed_y = -2;
        let timer = self.game.hero().push_delay.wrapping_sub(1);
        self.game.hero_mut().push_delay = timer;
        if timer & 0x80 != 0 {
            self.game.hero_mut().push_delay = 0;
            self.game.hero_mut().speed_x = if descending { -2 } else { 2 };
            self.game.hero_mut().speed_y = if descending { 0 } else { -2 };
        }
        self.hooks.link_move_position(&mut self.game);
        self.hooks
            .link_handle_moving_animation_start_with_dash(&mut self.game);
        if self.game.hero().push_delay == 0 {
            let countdown = self.game.hero().stairs_delay.wrapping_sub(1);
            self.game.hero_mut().stairs_delay = countdown;
            if countdown & 0x80 != 0 {
                self.game.hero_mut().stairs_delay = 0;
                self.game.hero_mut().facing = if descending { 4 } else { 6 };
            }
        }

        let delta =
            (self.game.hero().x as u8).wrapping_sub(self.game.ground().probes[1] as u8) as i8;
        if delta.unsigned_abs() != 0 {
            return;
        }
        self.reposition_link_after_spiral_stairs();
        if self.game.companion().kind != 0 {
            self.hooks.follower_initialize(&mut self.game);
        }
        self.game.ground_mut().probes[1] =
            self.game
                .hero()
                .x
                .wrapping_add(if descending { 0xfff8 } else { 12 });
        self.game.hero_mut().tool_step = 1;
        self.game.hero_mut().stairs_delay = 6;
        self.hooks
            .ancilla_sfx2_near(&mut self.game, if descending { 25 } else { 23 });
    }

    pub fn spiral_stairs_find_landing_spot(&mut self) {
        self.game.hero_mut().damage = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().untouchable = 0;
        self.game.hero_mut().previous_x = self.game.hero().x;
        self.game.hero_mut().previous_y = self.game.hero().y;
        let countdown = self.game.hero().stairs_delay.wrapping_sub(1);
        self.game.hero_mut().stairs_delay = countdown;
        if countdown & 0x80 != 0 {
            self.game.hero_mut().stairs_delay = 0;
            self.game.hero_mut().facing = 2;
        }
        let descending = self.game.room().stairs & 4 != 0;
        self.game.hero_mut().speed_x = if descending { -4 } else { 4 };
        self.game.hero_mut().speed_y = if descending { 2 } else { 0 };
        if self.game.hero().tool_step == 2 {
            self.game.hero_mut().speed_x = 0;
            self.game.hero_mut().speed_y = 16;
        }
        self.hooks.link_move_position(&mut self.game);
        self.hooks
            .link_handle_moving_animation_start_with_dash(&mut self.game);
        if self.game.hero().x as u8 == self.game.ground().probes[1] as u8 {
            self.game.hero_mut().tool_step = 2;
        }
    }
}
