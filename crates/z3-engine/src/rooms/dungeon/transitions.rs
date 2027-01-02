//! From one room to the next.

use super::names::*;
use super::*;
use crate::words::{
    DARKNESS, HALF_ROOM, ON_GROUND, ROOM_DOTS, TILE, blend, doing, drawing, ground, layer, scene,
    song,
};

/// The side of a door's place that the hero comes out on, when it has two doors.
const AFTER_TWO_DOORS: [u8; 2] = [2, 4];
/// The kind of a doorway without the layer and the palace that it changes.
const ONLY_DOORS: u8 = !(ground::CHANGES_LAYER | ground::CHANGES_PALACE);
/// Where a room keeps the rooms that its warping doorways lead to.
const WARP_LEFT: usize = 3;
const WARP_RIGHT: usize = 4;
/// Half a room to the left.
const ONE_BACK: u8 = 0xff;
/// Doors open with their last step when the hero comes in.
const ALMOST_OPEN: u8 = 7;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn reset_then_cache_room_entry_properties(&mut self) {
        self.game.area_mut().load_step = 0;
        self.game.scene_mut().substep = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.scene_mut().step = 0;
        self.game.room_mut().water_puzzle = 0;
        self.game.movables_mut().was_pushed = 0;
        self.hooks.cache_camera_properties(&mut self.game);
    }

    pub fn dungeon_transition_trigger_bgc34_update_and_advance(&mut self) {
        self.hooks.prep_trans_aux_gfx(&mut self.game);
        self.game.display_mut().pending_picture_job = drawing::FIRST_PICTURES;
        self.game.display_mut().hold_updates = drawing::FIRST_PICTURES;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_transition_trigger_bgc56_update_and_advance(&mut self) {
        self.game.display_mut().pending_picture_job = drawing::LAST_PICTURES;
        self.game.display_mut().hold_updates = drawing::LAST_PICTURES;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_transition_subtile_prep_transition(&mut self) {
        self.game.look_mut().direction = 0;
        self.game.look_mut().countdown = 0;
        self.game.look_mut().target = FADE_TURNS;
        self.game.look_mut().unused_theme = 0;
        self.game.room_mut().block_on_switch = 0;
        self.game.room_mut().water_puzzle = 0;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_transition_subtile_apply_filter(&mut self) {
        if self.game.room().is_dark == 0 {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        } else {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
            if self.game.look().countdown.to_le_bytes()[0] != 0 {
                self.hooks.apply_palette_filter_bounce(&mut self.game);
            }
        }
    }

    pub fn dungeon_transition_subtile_reset_shutters(&mut self) {
        at::put_low(0, &mut self.game.room_mut().trapdoors_down);
        at::put_low(ALMOST_OPEN, &mut self.game.room_mut().door_step);
        let submodule = self.game.scene().step;
        self.operate_shutter_doors();
        self.game.scene_mut().step = submodule;
        at::put_low(FADE_TURNS, &mut self.game.look_mut().countdown);
        self.game.look_mut().target = 0;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_01_subtile_transition(&mut self) {
        self.game.hero_mut().previous_y = self.game.hero().y;
        self.game.hero_mut().previous_x = self.game.hero().x;
        self.hooks
            .link_handle_moving_animation_full_long_entry(&mut self.game);
        let steps: &[fn(&mut Self)] = &[
            Self::dungeon_transition_subtile_prep_transition,
            Self::dungeon_transition_subtile_apply_filter,
            Self::dungeon_transition_subtile_reset_shutters,
            Self::dungeon_transition_scroll_room,
            Self::dungeon_transition_find_subtile_landing,
            Self::dungeon_intra_room_trans_state5,
            Self::dungeon_transition_subtile_apply_filter,
            Self::dungeon_transition_subtile_trigger_shutters,
        ];
        let step = steps.get(usize::from(self.game.scene().substep));
        step.expect("invalid subtile-transition state")(self);
    }

    pub fn dungeon_transition_subtile_trigger_shutters(&mut self) {
        self.reset_then_cache_room_entry_properties();
        if self.game.room().trapdoors_down.to_le_bytes()[0] == 0 {
            at::put_low(1, &mut self.game.room_mut().trapdoors_down);
            at::put_low(0, &mut self.game.room_mut().door_position);
            at::put_low(0, &mut self.game.room_mut().door_step);
            self.game.scene_mut().step = busy::MOVES_SHUTTERS;
        }
    }

    pub fn dungeon_inter_room_trans_state12(&mut self) {
        if self.game.scene().step == busy::CHANGES_ROOMS {
            if self.game.area().load_step != ROOM_IS_DRAWN {
                return;
            }
            self.subtile_transition_calculate_landing();
            if self.game.room().is_dark | self.game.room().was_dark != 0 {
                self.hooks.apply_palette_filter_bounce(&mut self.game);
            }
        }
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        self.dungeon_reset_torch_background_and_player();
    }

    pub fn dungeon_staircase14(&mut self) {
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        self.dungeon_reset_torch_background_and_player();
    }

    pub fn dungeon_reset_torch_background_and_player(&mut self) {
        self.show_layers();
        if self.game.room().back_layer == BLENDS_BOTH {
            self.game.display_mut().blend_layers = layer::FRONT | layer::BACK;
        }
        self.hooks.hud_restore_torch_background(&mut self.game);
        self.dungeon_reset_torch_background_and_player_inner();
    }

    pub fn dungeon_reset_torch_background_and_player_inner(&mut self) {
        self.hooks
            .ancilla_terminate_select_interactives(&mut self.game, 0);
        if self.game.hero().is_running != 0 && !self.hooks.turn_while_dashing_enabled() {
            self.game.hero_mut().recoil = 0;
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().speed_z = -1;
            self.game.sequence_mut().thrown_up = ON_GROUND;
            self.game.hero_mut().swing_delay = 0;
            self.game.hero_mut().gait = 0;
            self.game.set_swim_mode_low(SwimAxis::Vertical, 0);
            self.game.hero_mut().is_running = 0;
            self.game.hero_mut().action = 0;
        }
    }

    pub fn dungeon_transition_run_filtering(&mut self) {
        if self.game.room().is_dark | self.game.room().was_dark != 0 {
            let torch_index = if self.game.room().is_dark != 0 {
                self.game.room().lit_torches
            } else {
                ALL_LIT
            };
            self.game.look_mut().tint_change = LIT_TORCHES_COLOR_PLUS[usize::from(torch_index)];
            self.dungeon_approach_fixed_color_variable(self.game.look().tint_change);
            self.game.look_mut().target = 0;
        }
        self.hooks
            .dungeon_handle_translucency_and_palette(&mut self.game);
    }

    pub fn dungeon_inter_room_trans_state7(&mut self) {
        self.game.camera_mut().front_x = self.game.camera().back_x;
        self.game.camera_mut().front_y = self.game.camera().back_y;
        let room = self.game.room().number;
        if !self.game.quest().keeps_layers_on_arrival(room) {
            let blends = u8::from(SPIRAL_TAB1[usize::from(self.game.room().back_layer)] != 0);
            let display = self.game.display_mut();
            let (shown, blended) = (display.visible_layers, display.blend_layers);
            if (shown, blended) != (layer::WITHOUT_FRONT, blends)
                && (shown == layer::ALL || shown | blended != layer::ALL)
            {
                display.visible_layers = layer::WITHOUT_FRONT;
                display.blend_layers = blends;
            }
        }
        self.dungeon_transition_run_filtering();
    }

    pub fn dungeon_inter_room_trans_state15(&mut self) {
        self.reset_then_cache_room_entry_properties();
        if self.game.room().trapdoors_down.to_le_bytes()[0] == 0
            && !self
                .game
                .quest()
                .shutters_stay_open(self.game.room().number, self.game.room().progress)
        {
            at::put_low(1, &mut self.game.room_mut().trapdoors_down);
            at::put_low(0, &mut self.game.room_mut().door_position);
            at::put_low(0, &mut self.game.room_mut().door_step);
            self.game.scene_mut().step = busy::MOVES_SHUTTERS;
        }
        self.dungeon_play_music_if_defeated();
    }

    pub fn module07_02_faded_filter(&mut self) {
        if self.game.room().is_dark | self.game.room().was_dark != 0 {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
            if self.game.look().countdown.to_le_bytes()[0] != 0 {
                self.hooks.apply_palette_filter_bounce(&mut self.game);
            }
        } else {
            self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        }
    }

    pub fn dungeon_inter_room_trans_state10(&mut self) {
        if self.game.room().is_dark | self.game.room().was_dark != 0 {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
        }
        self.dungeon_inter_room_trans_not_dark_room();
    }

    pub fn dungeon_inter_room_trans_state3(&mut self) {
        if self.game.room().is_dark | self.game.room().was_dark != 0 {
            self.game.display_mut().blend_layers = 0;
        }
        self.dungeon_adjust_for_room_layout();
        self.hooks.load_new_sprite_gfx_set(&mut self.game);
        self.hooks.mirror_bg1_bg2_offsets(&mut self.game);
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_02_00_initialize_transition(&mut self) {
        let dark = self.game.room().needs_lamp;
        self.reset_transition_props_and_advance_submodule();
        self.game.room_mut().needs_lamp = dark;
    }

    pub fn module07_02_supertile_transition(&mut self) {
        /// From this step on the new room is drawn.
        const DRAWS: u8 = 7;
        self.game.hero_mut().previous_y = self.game.hero().y;
        self.game.hero_mut().previous_x = self.game.hero().x;
        let state = self.game.scene().substep;
        if state != 0 {
            if state >= DRAWS {
                self.hooks
                    .graphics_incremental_canvas_upload(&mut self.game);
            }
            self.dungeon_load_attribute_selectable();
        }
        self.hooks
            .link_handle_moving_animation_full_long_entry(&mut self.game);
        let steps: &[fn(&mut Self)] = &[
            Self::module07_02_00_initialize_transition,
            Self::module07_02_01_load_next_room,
            Self::module07_02_faded_filter,
            Self::dungeon_inter_room_trans_state3,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_state7,
            Self::dungeon_transition_scroll_room,
            Self::dungeon_inter_room_trans_state9,
            Self::dungeon_inter_room_trans_state10,
            Self::dungeon_inter_room_trans_state9,
            Self::dungeon_inter_room_trans_state12,
            Self::dungeon_inter_room_trans_state13,
            Self::module07_02_faded_filter,
            Self::dungeon_inter_room_trans_state15,
        ];
        let step = steps.get(usize::from(state));
        step.expect("invalid inter-room transition state")(self);
    }

    pub fn module07_02_01_load_next_room(&mut self) {
        self.dungeon_load_room();
        self.game.room_mut().floor_is_swapped = 0;
        self.hooks.dungeon_restore_star_tile_chr(&mut self.game);
        self.hooks.dungeon_transition_aux_gfx_sprite(&mut self.game);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        self.game.area_mut().load_step = 0;
        at::put_low(
            self.game.room().number.to_le_bytes()[0],
            &mut self.game.room_mut().shown,
        );
        self.hooks.dungeon_reset_sprites(&mut self.game);
        if self.game.room().needs_lamp == 0 {
            self.hooks.mirror_bg1_bg2_offsets(&mut self.game);
        }
        self.game.room_mut().needs_lamp = 0;
    }

    pub fn dungeon_initialize_room_from_special(&mut self) {
        self.dungeon_adjust_after_spiral_stairs();
        self.dungeon_load_room();
        self.game.room_mut().floor_is_swapped = 0;
        self.hooks.dungeon_restore_star_tile_chr(&mut self.game);
        self.hooks.dungeon_transition_aux_gfx(&mut self.game);
        self.dungeon_load_custom_tile_attr();
        at::put_low(
            self.game.room().number.to_le_bytes()[0],
            &mut self.game.room_mut().shown,
        );
        self.hooks.follower_initialize(&mut self.game);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    fn fade_colors(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
    }

    pub fn module07_07_falling_transition(&mut self) {
        /// From this step on the new room is drawn.
        const DRAWS: u8 = 6;
        let state = self.game.scene().substep;
        if state >= DRAWS {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
            self.dungeon_load_attribute_selectable();
            self.apply_grayscale_fixed_incremental();
        }
        let steps: &[fn(&mut Self)] = &[
            Self::module07_07_00_handle_music_and_reset_room,
            Self::fade_colors,
            Self::dungeon_initialize_room_from_special,
            Self::dungeon_transition_trigger_bgc34_update_and_advance,
            Self::dungeon_transition_trigger_bgc56_update_and_advance,
            Self::dungeon_transition_load_sprite_gfx,
            Self::module07_07_06_sync_bg1and2,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_staircase14,
            Self::module07_07_0f_falling_fade_in,
            Self::module07_07_10_land_link_from_falling,
            Self::module07_07_11_cache_room_and_set_music,
        ];
        let step = steps.get(usize::from(state));
        step.expect("invalid falling transition state")(self);
    }

    pub fn dungeon_transition_load_sprite_gfx(&mut self) {
        self.hooks.load_new_sprite_gfx_set(&mut self.game);
        self.hooks.dungeon_reset_sprites(&mut self.game);
        self.dungeon_transition_run_filtering();
    }

    pub fn module07_07_06_sync_bg1and2(&mut self) {
        self.hooks.mirror_bg1_bg2_offsets(&mut self.game);
        self.dungeon_adjust_for_room_layout();
        self.show_layers();
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_07_11_cache_room_and_set_music(&mut self) {
        if self.game.area().load_step == ROOM_IS_DRAWN {
            self.reset_then_cache_room_entry_properties();
            self.dungeon_play_music_if_defeated();
            self.hooks.graphics_load_chr_half_slot(&mut self.game);
        }
    }

    pub fn module07_07_0f_falling_fade_in(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        if self.game.look().direction.to_le_bytes()[0] != 0 {
            return;
        }
        let [low, half] = self.game.hero().y.to_le_bytes();
        let high = half + u8::from(low >= self.game.ground().probes[0] as u8);
        let landing = &mut self.game.ground_mut().probes[0];
        *landing = u16::from_le_bytes([*landing as u8, high]);
        self.dungeon_set_boss_music_unorthodox();
        let room = self.game.room().number.to_le_bytes()[0];
        match self.game.quest().floor_after_fall(room) {
            FloorChange::Keep => return,
            FloorChange::Set(floor) => {
                at::put_low(0, &mut self.game.scene_mut().floor_sign_timer);
                self.game.room_mut().floor = floor;
                return;
            }
            FloorChange::Down => {
                self.game.room_mut().floor = self.game.room().floor.wrapping_sub(1)
            }
        }
        self.dungeon_play_blip_and_cache_quadrant_visits();
    }

    pub fn module07_07_10_land_link_from_falling(&mut self) {
        /// The last step of a fall.
        const LANDED: u8 = 17;
        self.hooks.handle_dungeon_landing_from_pit(&mut self.game);
        if self.game.scene().step != 0 {
            return;
        }
        self.game.scene_mut().step = busy::FALLS_INTO_ROOM;
        self.game.scene_mut().substep = LANDED;
        self.game.look_mut().half_slot = 1;
        self.hooks.graphics_load_chr_half_slot(&mut self.game);
    }

    pub fn reset_transition_props_and_advance_reset_interface(&mut self) {
        self.game.area_mut().load_step = 0;
        self.reset_transition_props_and_advance_submodule();
    }

    pub fn reset_transition_props_and_advance_submodule(&mut self) {
        self.game.set_u16(at::MOSAIC_LEVEL, 0);
        self.game.look_mut().direction = 0;
        self.game.look_mut().countdown = 0;
        self.game.look_mut().target = FADE_TURNS;
        self.game.look_mut().unused_theme = 0;
        self.game.room_mut().lit_torches = 0;
        if self.game.room().needs_lamp != 0 {
            self.game.display_mut().blend_control = blend::LAYERS;
            self.game.display_mut().blend_mode = DARKNESS;
        }
        self.game.room_mut().needs_lamp = 0;
        self.dungeon_reset_torch_background_and_player_inner();
        self.hooks.overworld_copy_palettes_to_cache(&mut self.game);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_07_00_handle_music_and_reset_room(&mut self) {
        let room = self.game.room().number;
        if self
            .game
            .quest()
            .approach_song(self.game.memory(), room)
            .is_some()
        {
            self.game.sounds_mut().song = song::FADES;
        }
        self.reset_transition_props_and_advance_reset_interface();
    }

    pub fn dungeon_play_music_if_defeated(&mut self) {
        /// The song of a fight with a ruler.
        const RULER: u8 = 0x15;
        let room = self.game.room().number;
        let music = if let Some(song) = self.game.quest().door_song(room) {
            song
        } else {
            if !self.game.quest().is_boss_room(room)
                || self.hooks.sprite_check_if_screen_is_clear(&self.game)
            {
                return;
            }
            RULER
        };
        self.game.sounds_mut().song = music;
    }

    pub fn dungeon_start_inter_room_trans_left(&mut self) {
        assert_eq!(self.game.scene().step, 0);
        self.game.room_mut().quadrant_x ^= 1;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(
            &mut self.game.camera_mut().bounds_x,
            0,
            HALF_ROOM.wrapping_neg(),
        );
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_x(self.game.room().quadrant_x ^ 1);
        self.handle_edge_transition_adjust_camera_boundaries(leaves::LEFT);
        self.game.scene_mut().step = busy::CHANGES_PARTS;
        if self.game.room().quadrant_x != 0 {
            Camera::move_sides(
                &mut self.game.camera_mut().bounds_x,
                1,
                ROOM_DOTS.wrapping_neg(),
            );
            at::put_low(
                self.game.room().number.to_le_bytes()[0],
                &mut self.game.room_mut().previous,
            );
            if self.game.hero().tile_below & ONLY_DOORS == ground::WARPS {
                let room = self.game.room().destinations[WARP_LEFT];
                at::put_low(room, &mut self.game.room_mut().number);
                self.dungeon_adjust_for_teleport_doors(room.wrapping_add(1), ONE_BACK);
            } else {
                if self.game.room().number.to_le_bytes()[0]
                    != self.game.room().shown.to_le_bytes()[0]
                {
                    at::put_low(
                        self.game.room().shown.to_le_bytes()[0],
                        &mut self.game.room_mut().previous,
                    );
                    self.dungeon_adjust_after_spiral_stairs();
                }
                at::put_low(
                    self.game.room().number.to_le_bytes()[0].wrapping_sub(1),
                    &mut self.game.room_mut().number,
                );
            }
            self.game.scene_mut().step = busy::CHANGES_ROOMS;
            self.finish_room_edge_plane_change();
        }
        self.game.room_mut().turns_around = 0;
        self.update_fullsize_y();
    }

    pub fn dung_start_inter_room_trans_left_plus(&mut self) {
        self.game.hero_mut().x = self.game.hero().x.wrapping_sub(TILE);
        self.dungeon_start_inter_room_trans_left();
    }

    pub fn dungeon_start_inter_room_trans_up(&mut self) {
        assert_eq!(self.game.scene().step, 0);
        self.game.room_mut().quadrant_y ^= 2;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(
            &mut self.game.camera_mut().bounds_y,
            0,
            HALF_ROOM.wrapping_neg(),
        );
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_y(self.game.room().quadrant_y ^ 2);
        self.handle_edge_transition_adjust_camera_boundaries(leaves::UP);
        self.game.scene_mut().step = busy::CHANGES_PARTS;
        if self.game.room().quadrant_y != 0 {
            Camera::move_sides(
                &mut self.game.camera_mut().bounds_y,
                1,
                ROOM_DOTS.wrapping_neg(),
            );
            at::put_low(
                self.game.room().number.to_le_bytes()[0],
                &mut self.game.room_mut().previous,
            );
            if self.game.hero().tile_below == ground::LEADS_OUT {
                self.dung_handle_exit_to_overworld();
                return;
            }
            if let Some(module) = self.game.quest().north_exit_module(self.game.room().number) {
                self.save_dungeon_keys();
                self.game.scene_mut().module = module;
                self.game.scene_mut().step = 0;
                self.game.scene_mut().substep = 0;
                return;
            }
            if self.game.room().shown.to_le_bytes()[0] == self.game.room().number.to_le_bytes()[0] {
                at::put_low(
                    self.game.room().shown.to_le_bytes()[0],
                    &mut self.game.room_mut().previous,
                );
                self.dungeon_adjust_after_spiral_stairs();
            }
            at::put_low(
                self.game.room().number.to_le_bytes()[0].wrapping_sub(ROOMS_ACROSS),
                &mut self.game.room_mut().number,
            );
            self.game.scene_mut().step = busy::CHANGES_ROOMS;
            self.finish_room_edge_plane_change();
        }
        self.game.room_mut().turns_around = 0;
        self.update_fullsize_x();
    }

    pub fn dungeon_start_inter_room_trans_down(&mut self) {
        assert_eq!(self.game.scene().step, 0);
        self.game.room_mut().quadrant_y ^= 2;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_y, 0, HALF_ROOM);
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_y(self.game.room().quadrant_y);
        self.handle_edge_transition_adjust_camera_boundaries(leaves::DOWN);
        self.game.scene_mut().step = busy::CHANGES_PARTS;
        if self.game.room().quadrant_y == 0 {
            Camera::move_sides(&mut self.game.camera_mut().bounds_y, 1, ROOM_DOTS);
            at::put_low(
                self.game.room().number.to_le_bytes()[0],
                &mut self.game.room_mut().previous,
            );
            if self.game.hero().tile_below == ground::LEADS_OUT {
                self.dung_handle_exit_to_overworld();
                return;
            }
            if self.game.room().number.to_le_bytes()[0] != self.game.room().shown.to_le_bytes()[0] {
                at::put_low(
                    self.game.room().shown.to_le_bytes()[0],
                    &mut self.game.room_mut().previous,
                );
                self.dungeon_adjust_after_spiral_stairs();
            }
            at::put_low(
                self.game.room().number.to_le_bytes()[0].wrapping_add(ROOMS_ACROSS),
                &mut self.game.room_mut().number,
            );
            self.game.scene_mut().step = busy::CHANGES_ROOMS;
            self.finish_room_edge_plane_change();
        }
        self.game.room_mut().turns_around = 0;
        self.update_fullsize_x();
    }

    pub fn dungeon_start_inter_room_trans_right(&mut self) {
        assert_eq!(self.game.scene().step, 0);
        self.game.room_mut().quadrant_x ^= 1;
        self.dungeon_adjust_quadrant();
        Camera::move_sides(&mut self.game.camera_mut().bounds_x, 0, HALF_ROOM);
        self.dung_save_data_for_current_room();
        self.dungeon_transition_adjust_camera_x(self.game.room().quadrant_x);
        self.handle_edge_transition_adjust_camera_boundaries(leaves::RIGHT);
        self.game.scene_mut().step = busy::CHANGES_PARTS;
        if self.game.room().quadrant_x == 0 {
            Camera::move_sides(&mut self.game.camera_mut().bounds_x, 1, ROOM_DOTS);
            at::put_low(
                self.game.room().number.to_le_bytes()[0],
                &mut self.game.room_mut().previous,
            );
            if self.game.hero().tile_below & ONLY_DOORS == ground::WARPS {
                let room = self.game.room().destinations[WARP_RIGHT];
                at::put_low(room, &mut self.game.room_mut().number);
                self.dungeon_adjust_for_teleport_doors(room.wrapping_sub(1), 1);
            } else {
                if self.game.room().number.to_le_bytes()[0]
                    != self.game.room().shown.to_le_bytes()[0]
                {
                    at::put_low(
                        self.game.room().shown.to_le_bytes()[0],
                        &mut self.game.room_mut().previous,
                    );
                    self.dungeon_adjust_after_spiral_stairs();
                }
                at::put_low(
                    self.game.room().number.to_le_bytes()[0].wrapping_add(1),
                    &mut self.game.room_mut().number,
                );
            }
            self.game.scene_mut().step = busy::CHANGES_ROOMS;
            self.finish_room_edge_plane_change();
        }
        self.game.room_mut().turns_around = 0;
        self.update_fullsize_y();
    }

    pub fn dung_handle_exit_to_overworld(&mut self) {
        self.hooks.save_dungeon_keys(&mut self.game);
        self.save_quadrants_to_save_file();
        self.game.scene_mut().interrupted = scene::ENTERS_AREA;
        self.game.scene_mut().module = scene::DARKENS;
        self.game.scene_mut().step = 0;
        self.game.scene_mut().substep = 0;
        self.dungeon_reset_torch_background_and_player_inner();
    }

    pub fn dungeon_transition_find_subtile_landing(&mut self) {
        self.dungeon_reset_torch_background_and_player_inner();
        self.subtile_transition_calculate_landing();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        let room = usize::from(self.game.room().number);
        let seen = self.game.room().quadrants_visited;
        self.game.history_mut().add_to_room(room, seen);
    }

    pub fn dungeon_inter_room_trans_state13(&mut self) {
        if self.game.room().is_dark | self.game.room().was_dark != 0 {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
        }
        self.dungeon_intra_room_trans_state5();
    }

    pub fn dungeon_intra_room_trans_state5(&mut self) {
        self.hooks
            .link_handle_moving_animation_full_long_entry(&mut self.game);
        if !self.dungeon_transition_move_link_out_door() {
            return;
        }
        if AFTER_TWO_DOORS.contains(&self.game.hero().door_edge) {
            self.game.hero_mut().in_doorway = 0;
        }
        at::put_low(0, &mut self.game.hero_mut().forced_direction);
        self.game.hero_mut().door_edge = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_inter_room_trans_not_dark_room(&mut self) {
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn dungeon_inter_room_trans_state4(&mut self) {
        self.dungeon_prepare_next_room_quadrant_upload();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn link_check_bunny_status(&mut self) {
        if self.game.hero().action == doing::RECOILS {
            let state = if self.game.hero().looks_like_bunny == 0 {
                doing::STANDS
            } else if self.game.hero_keeps_shape() {
                doing::IS_BUNNY_FOR_NOW
            } else {
                doing::IS_BUNNY
            };
            self.game.hero_mut().action = state;
        }
    }
}
