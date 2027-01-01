//! The steps of a turn indoors.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn module_pre_dungeon_set_ambient_sfx(&mut self) {
        if self.game.quest().is_raining(self.game.memory()) {
            self.game.sounds_mut().ambient = 5;
            if self.game.room().floor & 0x80 == 0
                && !self
                    .game
                    .quest()
                    .rain_is_loud_on_entry(self.game.room().number)
            {
                self.game.sounds_mut().ambient = 3;
            }
        }
    }

    pub fn module_pre_dungeon(&mut self) {
        self.game.sounds_mut().ambient = 5;
        self.game.sounds_mut().effect_a = 0;
        self.game.room_mut().number = 0;
        self.game.room_mut().previous = 0;
        self.game.room_mut().progress = 0;
        self.game.history_mut().pots[0xa4..0xa7].fill(0);
        self.dungeon_load_entrance();
        let palace = self.game.room().dungeon as u8;
        take_keys(&mut self.game, palace);
        self.hooks.hud_rebuild(&mut self.game);
        self.game.room_mut().lit_torches = 0;
        self.game.room_mut().needs_lamp = 0;
        self.dungeon_load_and_draw_room();
        self.dungeon_load_custom_tile_attr();
        let theme = usize::from(self.game.look().more_tiles);
        self.hooks
            .decompress_animated_dungeon_tiles(&mut self.game, DUNG_ANIMATED_TILES[theme]);
        self.dungeon_load_attribute_table();
        self.game.look_mut().more_characters = 10;
        self.hooks.initialize_tilesets(&mut self.game);
        self.game.look_mut().character_colors_6_indoors = 10;
        self.hooks.dungeon_load_palettes(&mut self.game);
        if self.game.hero().is_bunny | self.game.hero().looks_like_bunny != 0 {
            self.hooks.load_gear_palettes_bunny(&mut self.game);
        }
        self.game.room_mut().corner_x = (self.game.room().number & 0xf) << 9;
        self.game.room_mut().corner_y = ((self.game.room().number & 0xff0) >> 3).swap_bytes();
        if self
            .game
            .quest()
            .room_is_lit(self.game.memory(), self.game.room().number)
        {
            self.game.set_u16(at::DUNG_WANT_LIGHTS_OUT, 0);
        }
        self.set_and_save_visited_quadrant_flags();
        self.game.display_mut().blend_control = 2;
        self.game.display_mut().blend_mode = 0xb3;
        let mut lit = self.game.room().lit_torches;
        if self.game.room().is_dark == 0 {
            lit = 3;
            self.game.display_mut().blend_mode = match self.game.room().back_layer {
                7 => 0x32,
                4 => 0x62,
                _ => 0x20,
            };
        }
        self.game.look_mut().tint_change = LIT_TORCHES_COLOR_PLUS[usize::from(lit)];
        self.dungeon_approach_fixed_color_variable(self.game.look().tint_change);
        at::put_low(0x1f, &mut self.game.look_mut().countdown);
        self.game.look_mut().target = 0;
        at::put_low(2, &mut self.game.look_mut().direction);
        self.game.look_mut().palette_target = 0;
        self.game.hero_mut().gait_change = 0;
        self.game.hero_mut().tool_buttons = 0;
        self.game.hero_mut().sword_step = 0;
        self.dungeon_reset_torch_background_and_player();
        self.link_check_bunny_status();
        self.reset_then_cache_room_entry_properties();
        if self.game.quest().bomb_follower(self.game.companion().kind) {
            self.game.companion_mut().kind = 0;
            at::put_low(0, &mut self.game.companion_mut().left_y);
            self.hooks.hud_remove_super_bomb_indicator(&mut self.game);
        }
        self.game.display_mut().layer_mode = 9;
        self.hooks.follower_initialize(&mut self.game);
        self.hooks.sprite_reset_all(&mut self.game);
        self.hooks.dungeon_reset_sprites(&mut self.game);
        self.game.cast_mut().switch_was_pulled = 0;
        self.game.room_mut().skips_tags = self.game.room().skips_tags.wrapping_add(1);
        if self.game.quest().wakes_in_bed(self.game.memory()) {
            self.game.display_mut().tint_red = 0x30;
            self.game.display_mut().tint_green = 0x50;
            self.game.display_mut().tint_blue = 0x80;
            self.game.set_u16(at::DUNG_WANT_LIGHTS_OUT, 0);
            self.game.room_mut().was_dark = 0;
            self.hooks.link_tuck_into_bed(&mut self.game);
        }
        self.game.scene_mut().interrupted = 7;
        self.game.scene_mut().module = 7;
        self.game.scene_mut().step = 15;
        self.dungeon_load_song_bank_if_needed();
        self.module_pre_dungeon_set_ambient_sfx();
    }

    pub fn module07_dungeon(&mut self) {
        self.dungeon_handle_layer_effect();
        match self.game.scene().step {
            0 => self.module07_00_player_control(),
            1 => self.module07_01_subtile_transition(),
            2 => self.module07_02_supertile_transition(),
            3 => self.module07_03_overlay_change(),
            4 => self.module07_04_unlock_door(),
            5 => self.module07_05_control_shutters(),
            6 => self.module07_06_fat_inter_room_stairs(),
            7 => self.module07_07_falling_transition(),
            8 => self.module07_08_north_intra_room_stairs(),
            9 => self.module07_09_open_cracked_door(),
            10 => self.module07_0a_change_brightness(),
            11 => self.module07_0b_drain_pool(),
            12 => self.module07_0c_flood_room(),
            13 => self.module07_0d_flood_dam(),
            14 => self.module07_0e_spiral_stairs(),
            15 => self.module07_0f_landing_wipe(),
            16 => self.module07_10_south_intra_room_stairs(),
            17..=19 => self.module07_11_straight_interroom_stairs(),
            20 => self.module07_14_recover_from_fall(),
            21 => self.module07_15_warp_pad(),
            22 => self.module07_16_update_pegs(),
            23 => self.module07_17_pressure_plate(),
            25 => self.module07_19_mirror_fade(),
            submodule @ (24 | 26) => self.hooks.run_scene_submodule(&mut self.game, submodule),
            state => panic!("invalid dungeon submodule {state}"),
        }
        if !self.hooks.misc_bug_fixes_enabled() || self.game.scene().module == 7 {
            self.game.room_mut().objects_end = 0;
            self.dungeon_push_block_handler();
            if self.game.scene().step == 0 {
                self.hooks.graphics_load_chr_half_slot(&mut self.game);
                self.dungeon_handle_camera();
                if self.game.scene().step == 0 {
                    self.dungeon_handle_room_tags();
                    if self.game.scene().step == 0 {
                        self.dungeon_process_torches_and_doors();
                        if self.game.room().blown_wall_step != 0 {
                            self.dungeon_clear_away_exploding_wall();
                        }
                        if self.game.hero().in_doorway == 0 {
                            self.dungeon_try_screen_edge_transition();
                        }
                    }
                }
            }
        }
        self.hooks.orient_lamp_light_cone(&mut self.game);
        let bg2x = self.game.camera().back_x;
        let bg2y = self.game.camera().back_y;
        let mut bg1x = self.game.camera().front_x;
        let mut bg1y = self.game.camera().front_y;
        let adjusted_bg2x = bg2x.wrapping_add(self.game.camera().shake_x);
        let adjusted_bg2y = bg2y.wrapping_add(self.game.camera().shake_y);
        let mut adjusted_bg1x = bg1x.wrapping_add(self.game.camera().shake_x);
        let mut adjusted_bg1y = bg1y.wrapping_add(self.game.camera().shake_y);
        self.game.camera_mut().back_x = adjusted_bg2x;
        self.game.camera_mut().shown_back_x = adjusted_bg2x;
        self.game.camera_mut().back_y = adjusted_bg2y;
        self.game.camera_mut().shown_back_y = adjusted_bg2y;
        if self.game.room().front_follows_floor != 0 {
            adjusted_bg1x = adjusted_bg2x.wrapping_add(self.game.room().floor_x);
            adjusted_bg1y = adjusted_bg2y.wrapping_add(self.game.room().floor_y);
            bg1x = adjusted_bg1x;
            bg1y = adjusted_bg1y;
        }
        self.game.camera_mut().front_x = adjusted_bg1x;
        self.game.camera_mut().shown_front_x = adjusted_bg1x;
        self.game.camera_mut().front_y = adjusted_bg1y;
        self.game.camera_mut().shown_front_y = adjusted_bg1y;
        self.sprite_dungeon_draw_all_push_blocks();
        self.hooks.sprite_main(&mut self.game);
        self.game.camera_mut().back_x = bg2x;
        self.game.camera_mut().back_y = bg2y;
        self.game.camera_mut().front_x = bg1x;
        self.game.camera_mut().front_y = bg1y;
        self.hooks.link_cel_main(&mut self.game);
        self.hooks.hud_refill_logic(&mut self.game);
        self.hooks.hud_floor_indicator(&mut self.game);
    }

    pub fn load_ow_music_if_needed(&mut self) {
        if self.game.room().has_boss_music != 0 {
            self.game.room_mut().has_boss_music = 0;
            self.hooks.load_overworld_songs(&mut self.game);
        }
    }

    pub fn dungeon_load_song_bank_if_needed(&mut self) {
        let music = self.game.sounds().next_song;
        if music == 0xff || music == 0xf2 {
            return;
        }
        if matches!(music, 3 | 7 | 14) {
            self.load_ow_music_if_needed();
        } else if self.game.room().has_boss_music == 0 {
            self.game.room_mut().has_boss_music = 1;
            self.hooks.load_dungeon_songs(&mut self.game);
        }
    }

    pub fn module07_00_player_control(&mut self) {
        if self.game.hero().casts_spell | self.game.hero().is_held | self.game.menu().is_blocked
            == 0
        {
            let mut handled = false;
            if self.game.buttons().pressed & 0x10 != 0 {
                self.game.area_mut().load_step = 0;
                self.game.scene_mut().step = 1;
                self.game.scene_mut().interrupted = self.game.scene().module;
                self.game.scene_mut().module = 14;
                return;
            } else if self.hooks.did_press_button_for_map(&self.game) {
                handled = self.try_open_dungeon_map();
            } else if self.game.buttons().held & 0x20 != 0 {
                handled = self.try_open_select_menu();
            }
            if handled {
                return;
            }
            self.hooks.hud_handle_item_switch_inputs(&mut self.game);
        }
        self.hooks.link_main(&mut self.game);
    }

    pub(super) fn try_open_dungeon_map(&mut self) -> bool {
        let room = u16::from(self.game.room().number as u8);
        if self.game.room().dungeon as u8 == 0xff || self.game.quest().is_final_arena(room) {
            return false;
        }
        self.game.area_mut().load_step = 0;
        self.game.scene_mut().step = 3;
        self.game.scene_mut().interrupted = self.game.scene().module;
        self.game.scene_mut().module = 14;
        true
    }

    pub(super) fn try_open_select_menu(&mut self) -> bool {
        if !self.game.quest().hero_is_armed(self.game.memory()) {
            return false;
        }
        self.game.area_mut().load_step = 0;
        self.hooks.display_select_menu(&mut self.game);
        true
    }

    pub fn module07_0d_flood_dam(&mut self) {
        self.hooks.flood_dam_prep_flood_raster(&mut self.game);
        match self.game.scene().substep {
            0 => self.flood_dam_prep_tiles_init(),
            1..=3 => self.watergate_main_state1(),
            4 => self.flood_dam_expand(),
            5 => self.flood_dam_fill(),
            _ => panic!("invalid flood-dam state"),
        }
    }

    pub fn module07_0f_landing_wipe(&mut self) {
        match self.game.scene().substep {
            0 => self.module07_0f_00_init_spotlight(),
            1 => self.module07_0f_01_operate_spotlight(),
            _ => panic!("invalid landing-wipe state"),
        }
        self.hooks
            .link_handle_moving_animation_full_long_entry(&mut self.game);
        self.hooks.link_cel_main(&mut self.game);
    }

    pub fn module07_03_overlay_change(&mut self) {
        let overlay = self
            .hooks
            .dungeon_room_overlay(usize::from(self.game.room().overlay))
            .to_vec();
        self.dungeon_draw_room_overlay(&overlay);
        let mut transfer = 0;
        for entry in overlay.as_chunks::<3>().0.iter() {
            if u16::from_le_bytes([entry[0], entry[1]]) == 0xffff {
                break;
            }
            let position = usize::from(entry[0] >> 2) | (usize::from(entry[1] >> 2) << 6);
            transfer = self.hooks.dungeon_prep_overlay_transfer_next(
                &mut self.game,
                transfer,
                (position as u16).wrapping_mul(2),
            );
            self.dungeon_draw_room_overlay_apply(position);
        }
        self.game.display_mut().pending_tile_edits = 1;
        self.game.scene_mut().step = 0;
    }

    pub fn module07_04_unlock_door(&mut self) {
        self.dungeon_opening_locked_door_combined(false);
    }

    pub fn module07_05_control_shutters(&mut self) {
        self.operate_shutter_doors();
    }

    pub fn module07_09_open_cracked_door(&mut self) {
        self.open_cracked_door();
    }

    pub fn module07_0a_change_brightness(&mut self) {
        self.hooks.orient_lamp_light_cone(&mut self.game);
        self.apply_grayscale_fixed_incremental();
        if self.game.display().tint_red & 0x1f == self.game.look().tint_change {
            self.game.scene_mut().step = 0;
            self.game.scene_mut().substep = 0;
        }
    }

    pub fn module07_0b_drain_pool(&mut self) {
        match self.game.scene().substep {
            0 => {
                let counter = self.game.room().floor_y.to_le_bytes()[0];
                if counter & 7 == 0 {
                    let index = usize::from((counter >> 2) & 3);
                    if self.game.window().pool_half_height == self.game.window().pool_full_height {
                        self.dungeon_set_attr_for_activated_water_off();
                        return;
                    }
                    let delta = TURN_OFF_WATER_TAB0[index] as u16;
                    self.game.window_mut().pool_half_height =
                        self.game.window().pool_half_height.wrapping_add(delta);
                    self.game.window_mut().pool_half_width =
                        self.game.window().pool_half_width.wrapping_add(delta);
                }
                at::put_low(counter.wrapping_add(1), &mut self.game.room_mut().floor_y);
                self.hooks.adjust_water_raster_window(&mut self.game);
            }
            1 => {
                let tile = self.object_data::<1>(0x1e0)[0];
                for position in 0..0x1000 {
                    self.set_bg1(position, tile);
                }
                self.game.room_mut().quadrant_to_draw = 0;
                self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
            }
            2..=5 => self.dungeon_flood_prep_tile_map(),
            _ => {}
        }
    }

    pub fn module07_0c_flood_room(&mut self) {
        let state = self.game.scene().substep;
        match state {
            0..=3 => self.dungeon_flood_prep_tile_map(),
            4..=8 => {
                let counter = self.game.room().floor_y.to_le_bytes()[0].wrapping_sub(1);
                at::put_low(counter, &mut self.game.room_mut().floor_y);
                if counter == 0 {
                    at::put_low(4, &mut self.game.room_mut().floor_y);
                    let next_state = state.wrapping_add(1);
                    self.game.scene_mut().substep = next_state;
                    let depth = usize::from(next_state - 4);
                    self.game.window_mut().pool_half_width = 8;
                    self.game.window_mut().stream_length = 0;
                    self.game.window_mut().pool_half_height = 0x30;
                    let source = self.hooks.dungeon_object_data((0x1654 + 0x10) / 2);
                    let tiles = core::array::from_fn::<_, 20, _>(|index| source[index]);
                    self.dungeon_adjust_water_vomit(&tiles[..depth * 4], depth);
                }
            }
            9 | 10 => {
                if state == 9 {
                    self.game.display_mut().scenery_window = 3;
                    self.game.display_mut().text_window = 0;
                    self.game.display_mut().sprite_window = 0;
                    self.game.display_mut().windowed_visible_layers = 22;
                    self.game.display_mut().windowed_blend_layers = 1;
                    self.game.display_mut().blend_layers = 1;
                    self.game.display_mut().blend_control = 2;
                    self.game.display_mut().blend_mode = 98;
                    at::put_low(0, &mut self.game.room_mut().floor_y);
                    self.game.scene_mut().substep = 10;
                }
                let counter = self.game.room().floor_y.to_le_bytes()[0];
                let index = usize::from(counter & 3);
                let target = 0x688u16
                    .wrapping_sub(self.game.camera().back_y)
                    .wrapping_sub(0x24);
                self.game.window_mut().pool_half_width = self
                    .game
                    .window()
                    .pool_half_width
                    .wrapping_add(TURN_ON_WATER_TAB0[index] as u16);
                let height = self
                    .game
                    .window()
                    .stream_length
                    .wrapping_add(TURN_ON_WATER_TAB1[index] as u16);
                self.game.window_mut().stream_length = height;
                if height >= target {
                    self.game.room_mut().back_layer = 7;
                    self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
                }
                at::put_low(counter.wrapping_add(1), &mut self.game.room_mut().floor_y);
                let lower = 0x688u16
                    .wrapping_sub(self.game.camera().back_y)
                    .wrapping_sub(self.game.window().pool_half_height);
                let upper = lower.wrapping_add(height);
                self.game.window_mut().top = lower;
                self.game.window_mut().bottom = upper;
                self.hooks
                    .adjust_water_raster_window_x(&mut self.game, upper);
            }
            11 => {
                let counter = self.game.room().floor_y.to_le_bytes()[0];
                if counter & 7 == 0 {
                    let index = usize::from((counter >> 2) & 3);
                    if self.game.window().pool_half_height == self.game.window().pool_full_height {
                        self.dungeon_set_attr_for_activated_water();
                        return;
                    }
                    let delta = TURN_ON_WATER_TAB2[index] as u16;
                    self.game.window_mut().pool_half_height =
                        self.game.window().pool_half_height.wrapping_add(delta);
                    self.game.window_mut().pool_half_width =
                        self.game.window().pool_half_width.wrapping_add(delta);
                    let difference = self
                        .game
                        .window()
                        .pool_full_height
                        .wrapping_sub(self.game.window().pool_half_height);
                    if difference == 0 || difference == 8 {
                        let offset = if difference == 0 { 0x16b4 } else { 0x168c };
                        let source = self.hooks.dungeon_object_data(offset / 2);
                        let tiles = core::array::from_fn::<_, 20, _>(|index| source[index]);
                        self.dungeon_adjust_water_vomit(&tiles, 5);
                    }
                }
                at::put_low(counter.wrapping_add(1), &mut self.game.room_mut().floor_y);
                self.hooks.adjust_water_raster_window(&mut self.game);
            }
            _ => {}
        }
    }

    pub fn dungeon_double_apply_and_increment_grayscale(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.apply_grayscale_fixed_incremental();
    }

    pub fn dungeon_advance_then_set_boss_music_unorthodox(&mut self) {
        self.dungeon_reset_torch_background_and_player_inner();
        self.game.room_mut().stairs_timer = 0x38;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        self.dungeon_set_boss_music_unorthodox();
    }

    pub fn dungeon_set_boss_music_unorthodox(&mut self) {
        let room = self.game.room().number;
        let Some(approach) = self.game.quest().approach_song(self.game.memory(), room) else {
            return;
        };
        if approach.keep_if_playing && self.hooks.is_playing_music_track_here(approach.song)
            || approach.cleared == Some(true) && self.game.sounds().playing != 0xf1
        {
            return;
        }
        self.game.sounds_mut().song = approach.song;
    }

    pub fn module07_0f_00_init_spotlight(&mut self) {
        self.hooks.spotlight_open(&mut self.game);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_0f_01_operate_spotlight(&mut self) {
        self.hooks.sprite_main(&mut self.game);
        self.hooks.iris_spotlight_configure_table(&mut self.game);
        if self.game.scene().step == 0 {
            self.game.display_mut().scenery_window = 0;
            self.game.display_mut().text_window = 0;
            self.game.display_mut().sprite_window = 0;
            self.game.display_mut().windowed_visible_layers = 0;
            self.game.display_mut().windowed_blend_layers = 0;
            self.game.scene_mut().substep = 0;
        }
    }

    pub fn module07_14_00_scroll_camera(&mut self) {
        for _ in 0..2 {
            self.approach_word(at::BACK_SCROLL_X, self.game.returns().checkpoint.view_x);
            self.approach_word(at::BACK_SCROLL_Y, self.game.returns().checkpoint.view_y);
        }
        if self.game.camera().back_x == self.game.returns().checkpoint.view_x
            && self.game.camera().back_y == self.game.returns().checkpoint.view_y
        {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        }
        if self.game.room().needs_lamp == 0 {
            self.hooks.mirror_bg1_bg2_offsets(&mut self.game);
        }
    }

    pub fn module07_14_recover_from_fall(&mut self) {
        match self.game.scene().substep {
            0 => self.module07_14_00_scroll_camera(),
            1 => self.hooks.recover_position_after_drowning(&mut self.game),
            _ => {}
        }
    }

    pub(super) fn approach_word(&mut self, address: Field, target: u16) {
        let value = self.game.get_u16(address);
        if value != target {
            self.game.set_u16(
                address,
                if value < target {
                    value.wrapping_add(1)
                } else {
                    value.wrapping_sub(1)
                },
            );
        }
    }

    pub fn module07_15_01_apply_mosaic_and_filter(&mut self) {
        self.hooks.conditional_mosaic_control(&mut self.game);
        self.game.display_mut().mosaic = self.game.display().mosaic_level | 3;
        self.hooks.apply_palette_filter_bounce(&mut self.game);
    }

    pub fn module07_15_warp_pad(&mut self) {
        let state = self.game.scene().substep;
        if state >= 3 {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
            self.dungeon_load_attribute_selectable();
        }
        match state {
            0 => self.reset_transition_props_and_advance_reset_interface(),
            1 => self.module07_15_01_apply_mosaic_and_filter(),
            2 => self.dungeon_initialize_room_from_special(),
            3 => self.dungeon_transition_load_sprite_gfx(),
            4 => self.module07_15_04_sync_room_props_and_build_overlay(),
            5 | 7 | 9 | 11 => self.dungeon_inter_room_trans_state4(),
            6 | 8 | 10 => self.dungeon_inter_room_trans_not_dark_room(),
            12 => self.dungeon_staircase14(),
            13 => self.module07_15_0e_fade_in_from_warp(),
            14 => self.module07_15_0f_finalize_and_cache_entry(),
            _ => panic!("invalid warp transition state"),
        }
    }

    pub fn module07_15_04_sync_room_props_and_build_overlay(&mut self) {
        self.apply_grayscale_fixed_incremental();
        if let Some(floor) = self.game.quest().staircase_floor(self.game.room().number) {
            self.game.room_mut().floor = floor;
        }
        self.hooks.mirror_bg1_bg2_offsets(&mut self.game);
        self.dungeon_adjust_for_room_layout();
        let mut sub = SPIRAL_TAB1[usize::from(self.game.room().back_layer)] as u8;
        let mut main = 0x16;
        if sub & 0x80 != 0 {
            main = 0x17;
            sub = 0;
        }
        self.game.display_mut().visible_layers = main;
        self.game.display_mut().blend_layers = sub;
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_15_0e_fade_in_from_warp(&mut self) {
        if self.game.look().countdown & 1 != 0 && self.game.display().mosaic_level != 0 {
            self.game.display_mut().mosaic_level =
                self.game.display().mosaic_level.wrapping_sub(0x10);
        }
        self.game.display_mut().layer_mode = 9;
        self.game.display_mut().mosaic = self.game.display().mosaic_level | 3;
        self.hooks.apply_palette_filter_bounce(&mut self.game);
    }

    pub fn module07_15_0f_finalize_and_cache_entry(&mut self) {
        if self.game.area().load_step == 5 {
            self.set_and_save_visited_quadrant_flags();
            self.game.scene_mut().step = 0;
            self.reset_then_cache_room_entry_properties();
        }
    }

    pub fn module07_17_pressure_plate(&mut self) {
        let state = self.game.scene().substep.wrapping_sub(1);
        self.game.scene_mut().substep = state;
        if state != 0 {
            return;
        }
        self.game.hero_mut().y = self.game.hero().y.wrapping_sub(2);
        let position = self.game.room().last_floor_tile;
        self.dungeon_update_tile_map_with_common_tile(
            (position & 0x3f) << 3,
            (position >> 3) & 0x1f8,
            0xe,
        );
        self.game.scene_mut().step = self.game.scene().interrupted;
    }

    pub fn module07_19_mirror_fade(&mut self) {
        self.hooks
            .overworld_reset_mosaic_always_increase(&mut self.game);
        let brightness = self.game.display().brightness.wrapping_sub(1);
        self.game.display_mut().brightness = brightness;
        if brightness == 0 {
            self.game.scene_mut().module = 5;
            self.game.scene_mut().step = 0;
            self.game.display_mut().pending_map_stripes = 0;
            self.game.sounds_mut().last_sent = self.game.sounds().playing;
            if self.game.look().is_swapped != 0 {
                self.hooks.palette_revert_translucency_swap(&mut self.game);
            }
        }
    }

    pub fn module07_16_update_pegs(&mut self) {
        let state = self.game.scene().substep.wrapping_add(1);
        self.game.scene_mut().substep = state;
        if state & 3 != 0 {
            return;
        }
        match state >> 2 {
            0 | 1 => self.hooks.update_pegs_step1(&mut self.game),
            2 => self.hooks.update_pegs_step2(&mut self.game),
            3 => self.hooks.recover_peg_gfx_from_mapping(&mut self.game),
            4 => {
                self.dungeon_flip_crystal_peg_attribute();
                self.game.scene_mut().substep = 0;
                self.game.scene_mut().step = 0;
            }
            _ => {}
        }
    }

    pub fn module11_dungeon_falling_entrance(&mut self) {
        match self.game.scene().substep {
            0 => {
                let entrance = usize::from(self.game.area().entrance.to_le_bytes()[0]);
                if self.game.quest().falling_entrance_fades_song(
                    self.game.memory(),
                    self.hooks.dungeon_entrance_music_track(entrance),
                ) {
                    self.game.sounds_mut().song = 0xf1;
                }
                self.reset_transition_props_and_advance_reset_interface();
            }
            1 => {
                if self.game.scene().frame & 1 == 0 {
                    self.hooks.apply_palette_filter_bounce(&mut self.game);
                }
            }
            2 => self.module11_02_load_entrance(),
            3 => self.dungeon_transition_load_sprite_gfx(),
            4 => {
                let brightness = self.game.display().brightness.wrapping_add(1) & 0xf;
                self.game.display_mut().brightness = brightness;
                if brightness == 15 {
                    self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
                }
                self.finish_dungeon_falling_entrance();
            }
            5 => self.finish_dungeon_falling_entrance(),
            _ => {}
        }
    }

    pub(super) fn finish_dungeon_falling_entrance(&mut self) {
        self.hooks.handle_dungeon_landing_from_pit(&mut self.game);
        if self.game.scene().step != 0 {
            return;
        }
        self.game.scene_mut().module = 7;
        self.game.room_mut().skips_tags = self.game.room().skips_tags.wrapping_add(1);
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.reset_then_cache_room_entry_properties();
        self.game.sounds_mut().song = self.game.sounds().next_song;
        self.game.sounds_mut().last_sent = self.game.sounds().playing;
    }

    pub fn module11_02_load_entrance(&mut self) {
        self.hooks.enable_force_blank(&mut self.game);
        self.game.display_mut().blend_control = 2;
        self.dungeon_load_entrance();
        let palace = self.game.room().dungeon as u8;
        take_keys(&mut self.game, palace);
        self.hooks.hud_rebuild(&mut self.game);
        self.game.hero_mut().fall_step = 4;
        self.game.hero_mut().pit_state = 3;
        self.game.hero_mut().hidden = 12;
        self.game.hero_mut().gait_change = 16;
        let relative_y = self.game.hero().y.wrapping_sub(self.game.camera().back_y) as u8;
        self.game.hero_mut().carries = 0;
        self.game.hero_mut().lift_state = 0;
        self.game.hero_mut().tool_timer = 0;
        self.game.room_mut().previous = self.game.room().number;
        self.game.ground_mut().probes[0] = self.game.hero().y;
        self.game.hero_mut().y = self.game.hero().y.wrapping_sub(u16::from(relative_y) + 16);
        let state = self.game.scene().substep;
        self.game.room_mut().lit_torches = 0;
        self.game.room_mut().needs_lamp = 0;
        self.dungeon_load_and_draw_room();
        self.dungeon_load_custom_tile_attr();
        let theme = usize::from(self.game.look().more_tiles);
        self.hooks
            .decompress_animated_dungeon_tiles(&mut self.game, DUNG_ANIMATED_TILES[theme]);
        self.dungeon_load_attribute_table();
        self.game.scene_mut().substep = state.wrapping_add(1);
        self.game.look_mut().more_characters = 10;
        self.hooks.initialize_tilesets(&mut self.game);
        self.game.look_mut().character_colors_6_indoors = 10;
        self.hooks.dungeon_load_palettes(&mut self.game);
        self.hooks.hud_restore_torch_background(&mut self.game);
        self.game.hero_mut().tool_buttons = 0;
        self.game.hero_mut().sword_step = 0;
        self.dungeon_reset_torch_background_and_player();
        if self.game.hero().looks_like_bunny != 0 {
            self.hooks.load_gear_palettes_bunny(&mut self.game);
        }
        self.game.display_mut().raster_effects = 0x80;
        self.hooks.hud_refill_logic(&mut self.game);
        self.module_pre_dungeon_set_ambient_sfx();
        self.game.scene_mut().step = 7;
        self.dungeon_load_song_bank_if_needed();
    }
}
