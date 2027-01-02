//! The steps of a turn indoors.

use super::names::*;
use super::shapes::tiles;
use super::*;
use crate::words::{
    BELOW_ZERO, BRIGHT, DARKNESS, NOWHERE, ROOM_DOTS, ROOM_TILES, TEXT_FIRST, TILE, ambient, blend,
    button, layer, lines, mosaic, scene, song, tint, window,
};

/// How often a pool gets higher or lower, and the turns of each step of it.
const POOL_EVERY: u8 = 8;
const POOL_STEP: u8 = 4;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn module_pre_dungeon_set_ambient_sfx(&mut self) {
        if self.game.quest().is_raining(self.game.memory()) {
            self.game.sounds_mut().ambient = ambient::SILENCE;
            if self.game.room().floor & BELOW_ZERO == 0
                && !self
                    .game
                    .quest()
                    .rain_is_loud_on_entry(self.game.room().number)
            {
                self.game.sounds_mut().ambient = ambient::RAIN_OUTSIDE;
            }
        }
    }

    pub fn module_pre_dungeon(&mut self) {
        /// Rooms in which pots are full again each time that the hero comes in.
        const FILLS_POTS: core::ops::Range<usize> = 0xa4..0xa7;
        /// What is added to a room in the night in which the hero wakes up.
        const NIGHT: u8 = 0x10;
        self.game.sounds_mut().ambient = ambient::SILENCE;
        self.game.sounds_mut().effect_a = 0;
        self.game.room_mut().number = 0;
        self.game.room_mut().previous = 0;
        self.game.room_mut().progress = 0;
        self.game.history_mut().pots[FILLS_POTS].fill(0);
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
        self.game.look_mut().more_characters = ROOM_CHARACTERS;
        self.hooks.initialize_tilesets(&mut self.game);
        self.game.look_mut().character_colors_6_indoors = ROOM_COLORS;
        self.hooks.dungeon_load_palettes(&mut self.game);
        if self.game.hero().is_bunny | self.game.hero().looks_like_bunny != 0 {
            self.hooks.load_gear_palettes_bunny(&mut self.game);
        }
        let across = u16::from(ROOMS_ACROSS);
        self.game.room_mut().corner_x = self.game.room().number % across * ROOM_DOTS;
        self.game.room_mut().corner_y = (self.game.room().number / across).wrapping_mul(ROOM_DOTS);
        if self
            .game
            .quest()
            .room_is_lit(self.game.memory(), self.game.room().number)
        {
            self.game.set_u16(at::DUNG_WANT_LIGHTS_OUT, 0);
        }
        self.set_and_save_visited_quadrant_flags();
        self.game.display_mut().blend_control = blend::LAYERS;
        self.game.display_mut().blend_mode = DARKNESS;
        let mut lit = self.game.room().lit_torches;
        if self.game.room().is_dark == 0 {
            lit = ALL_LIT;
            self.game.display_mut().blend_mode = match self.game.room().back_layer {
                IS_WATER => blend::BACKDROP | blend::CAST | blend::BACK,
                SHINES => blend::HALF | blend::BACKDROP | blend::BACK,
                _ => blend::BACKDROP,
            };
        }
        self.game.look_mut().tint_change = LIT_TORCHES_COLOR_PLUS[usize::from(lit)];
        self.dungeon_approach_fixed_color_variable(self.game.look().tint_change);
        at::put_low(FADE_TURNS, &mut self.game.look_mut().countdown);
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
        self.game.display_mut().layer_mode = TEXT_FIRST;
        self.hooks.follower_initialize(&mut self.game);
        self.hooks.sprite_reset_all(&mut self.game);
        self.hooks.dungeon_reset_sprites(&mut self.game);
        self.game.cast_mut().switch_was_pulled = 0;
        self.game.room_mut().skips_tags = self.game.room().skips_tags.wrapping_add(1);
        if self.game.quest().wakes_in_bed(self.game.memory()) {
            self.game.display_mut().tint_red = tint::RED | NIGHT;
            self.game.display_mut().tint_green = tint::GREEN | NIGHT;
            self.game.display_mut().tint_blue = tint::BLUE;
            self.game.set_u16(at::DUNG_WANT_LIGHTS_OUT, 0);
            self.game.room_mut().was_dark = 0;
            self.hooks.link_tuck_into_bed(&mut self.game);
        }
        self.game.scene_mut().interrupted = scene::INDOORS;
        self.game.scene_mut().module = scene::INDOORS;
        self.game.scene_mut().step = busy::LIGHTENS;
        self.dungeon_load_song_bank_if_needed();
        self.module_pre_dungeon_set_ambient_sfx();
    }

    pub fn module07_dungeon(&mut self) {
        self.dungeon_handle_layer_effect();
        match self.game.scene().step {
            0 => self.module07_00_player_control(),
            busy::CHANGES_PARTS => self.module07_01_subtile_transition(),
            busy::CHANGES_ROOMS => self.module07_02_supertile_transition(),
            busy::CHANGES_FLOOR => self.module07_03_overlay_change(),
            busy::OPENS_DOOR => self.module07_04_unlock_door(),
            busy::MOVES_SHUTTERS => self.module07_05_control_shutters(),
            busy::TAKES_WIDE_STAIRS => self.module07_06_fat_inter_room_stairs(),
            busy::FALLS_INTO_ROOM => self.module07_07_falling_transition(),
            busy::TAKES_STEPS_NORTH => self.module07_08_north_intra_room_stairs(),
            busy::BREAKS_WALL => self.module07_09_open_cracked_door(),
            busy::CHANGES_LIGHT => self.module07_0a_change_brightness(),
            busy::DRAINS_POOL => self.module07_0b_drain_pool(),
            busy::FLOODS_ROOM => self.module07_0c_flood_room(),
            busy::FLOODS_DAM => self.module07_0d_flood_dam(),
            busy::TAKES_SPIRAL_STAIRS => self.module07_0e_spiral_stairs(),
            busy::LIGHTENS => self.module07_0f_landing_wipe(),
            busy::TAKES_STEPS_SOUTH => self.module07_10_south_intra_room_stairs(),
            busy::TAKES_STAIRS..=busy::TAKES_STAIRS_SOUTH => {
                self.module07_11_straight_interroom_stairs()
            }
            busy::CLIMBS_OUT => self.module07_14_recover_from_fall(),
            busy::WARPS => self.module07_15_warp_pad(),
            busy::MOVES_PEGS => self.module07_16_update_pegs(),
            busy::SINKS_PLATE => self.module07_17_pressure_plate(),
            busy::LEAVES_BY_MIRROR => self.module07_19_mirror_fade(),
            step if busy::BY_THE_QUEST.contains(&step) => {
                self.hooks.run_scene_submodule(&mut self.game, step);
            }
            state => panic!("invalid dungeon submodule {state}"),
        }
        if !self.hooks.misc_bug_fixes_enabled() || self.game.scene().module == scene::INDOORS {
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
        /// Songs that are kept with those of the land.
        const OF_THE_LAND: [u8; 3] = [3, 7, 14];
        let music = self.game.sounds().next_song;
        if matches!(music, song::NONE | song::HALF_LOUD) {
            return;
        }
        if OF_THE_LAND.contains(&music) {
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
            if self.game.buttons().pressed & button::START != 0 {
                self.game.area_mut().load_step = 0;
                self.game.scene_mut().step = 1;
                self.game.scene_mut().interrupted = self.game.scene().module;
                self.game.scene_mut().module = scene::MENU;
                return;
            } else if self.hooks.did_press_button_for_map(&self.game) {
                handled = self.try_open_dungeon_map();
            } else if self.game.buttons().held & button::SELECT != 0 {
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
        /// The step of the menu that shows the map.
        const SHOWS_MAP: u8 = 3;
        let room = u16::from(self.game.room().number as u8);
        if self.game.room().dungeon as u8 == NO_DUNGEON || self.game.quest().is_final_arena(room) {
            return false;
        }
        self.game.area_mut().load_step = 0;
        self.game.scene_mut().step = SHOWS_MAP;
        self.game.scene_mut().interrupted = self.game.scene().module;
        self.game.scene_mut().module = scene::MENU;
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
        let steps: &[fn(&mut Self)] = &[
            Self::flood_dam_prep_tiles_init,
            Self::watergate_main_state1,
            Self::watergate_main_state1,
            Self::watergate_main_state1,
            Self::flood_dam_expand,
            Self::flood_dam_fill,
        ];
        let step = steps.get(usize::from(self.game.scene().substep));
        step.expect("invalid flood-dam state")(self);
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
        /// Each change has a place in two bytes, and what is there. Tiles are four units wide.
        const CHANGE: usize = 3;
        const UNITS: u8 = 4;
        let overlay = self
            .hooks
            .dungeon_room_overlay(usize::from(self.game.room().overlay))
            .to_vec();
        self.dungeon_draw_room_overlay(&overlay);
        let mut transfer = 0;
        for entry in overlay.as_chunks::<CHANGE>().0.iter() {
            if u16::from_le_bytes([entry[0], entry[1]]) == NOWHERE {
                break;
            }
            let position = usize::from(entry[0] / UNITS) + usize::from(entry[1] / UNITS) * DOWN;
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
        if self.game.display().tint_red & tint::HOW_MUCH == self.game.look().tint_change {
            self.game.scene_mut().step = 0;
            self.game.scene_mut().substep = 0;
        }
    }

    pub fn module07_0b_drain_pool(&mut self) {
        /// The last steps draw the quarters of the room again.
        const LAST: u8 = 5;
        match self.game.scene().substep {
            0 => {
                let counter = self.game.room().floor_y.to_le_bytes()[0];
                if counter.is_multiple_of(POOL_EVERY) {
                    let index = usize::from(counter / POOL_STEP) % TURN_OFF_WATER_TAB0.len();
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
                let tile = self.object_data::<1>(tiles::NOTHING)[0];
                for position in 0..Tiles::FRONT {
                    self.set_bg1(position, tile);
                }
                self.game.room_mut().quadrant_to_draw = 0;
                self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
            }
            2..=LAST => self.dungeon_flood_prep_tile_map(),
            _ => {}
        }
    }

    pub fn module07_0c_flood_room(&mut self) {
        /// The steps: the room is prepared, water streams out of the wall, falls to the
        /// floor and spreads there.
        const STREAMS: u8 = 4;
        const FALLS: u8 = 9;
        const FALLS_ON: u8 = 10;
        const SPREADS: u8 = 11;
        /// Turns in which the stream gets longer by a row, and how many rows it has.
        const STREAM_TURNS: u8 = 4;
        const STREAM_ROWS: usize = 5;
        const STREAM_HALF_WIDTH: u16 = 8;
        const STREAM_HALF_HEIGHT: u16 = 0x30;
        /// Where the middle of the pool is in the building, and the stream starts above it.
        const WATER_LINE: u16 = 0x688;
        const STREAM_START: u16 = 0x24;
        /// The pool is almost as large as it gets when this is missing.
        const ALMOST: u16 = 8;
        let state = self.game.scene().substep;
        match state {
            0..STREAMS => self.dungeon_flood_prep_tile_map(),
            STREAMS..FALLS => {
                let counter = self.game.room().floor_y.to_le_bytes()[0].wrapping_sub(1);
                at::put_low(counter, &mut self.game.room_mut().floor_y);
                if counter == 0 {
                    at::put_low(STREAM_TURNS, &mut self.game.room_mut().floor_y);
                    let next_state = state.wrapping_add(1);
                    self.game.scene_mut().substep = next_state;
                    let depth = usize::from(next_state - STREAMS);
                    self.game.window_mut().pool_half_width = STREAM_HALF_WIDTH;
                    self.game.window_mut().stream_length = 0;
                    self.game.window_mut().pool_half_height = STREAM_HALF_HEIGHT;
                    let source = self.hooks.dungeon_object_data(tiles::WATER_STREAM / 2);
                    let tiles = core::array::from_fn::<_, { STREAM_ROWS * BLOCK }, _>(|index| {
                        source[index]
                    });
                    self.dungeon_adjust_water_vomit(&tiles[..depth * BLOCK], depth);
                }
            }
            FALLS | FALLS_ON => {
                if state == FALLS {
                    self.game.display_mut().scenery_window = window::INSIDE;
                    self.game.display_mut().text_window = 0;
                    self.game.display_mut().sprite_window = 0;
                    self.game.display_mut().windowed_visible_layers = layer::WITHOUT_FRONT;
                    self.game.display_mut().windowed_blend_layers = 1;
                    self.game.display_mut().blend_layers = 1;
                    self.game.display_mut().blend_control = blend::LAYERS;
                    self.game.display_mut().blend_mode =
                        blend::HALF | blend::BACKDROP | blend::BACK;
                    at::put_low(0, &mut self.game.room_mut().floor_y);
                    self.game.scene_mut().substep = FALLS_ON;
                }
                let counter = self.game.room().floor_y.to_le_bytes()[0];
                let index = usize::from(counter) % TURN_ON_WATER_TAB0.len();
                let target = WATER_LINE
                    .wrapping_sub(self.game.camera().back_y)
                    .wrapping_sub(STREAM_START);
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
                    self.game.room_mut().back_layer = IS_WATER;
                    self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
                }
                at::put_low(counter.wrapping_add(1), &mut self.game.room_mut().floor_y);
                let lower = WATER_LINE
                    .wrapping_sub(self.game.camera().back_y)
                    .wrapping_sub(self.game.window().pool_half_height);
                let upper = lower.wrapping_add(height);
                self.game.window_mut().top = lower;
                self.game.window_mut().bottom = upper;
                self.hooks
                    .adjust_water_raster_window_x(&mut self.game, upper);
            }
            SPREADS => {
                let counter = self.game.room().floor_y.to_le_bytes()[0];
                if counter.is_multiple_of(POOL_EVERY) {
                    let index = usize::from(counter / POOL_STEP) % TURN_ON_WATER_TAB2.len();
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
                    if difference == 0 || difference == ALMOST {
                        let offset = if difference == 0 {
                            tiles::WATER_STREAM_LAST
                        } else {
                            tiles::WATER_STREAM_WIDE
                        };
                        let source = self.hooks.dungeon_object_data(offset / 2);
                        let tiles =
                            core::array::from_fn::<_, { STREAM_ROWS * BLOCK }, _>(|index| {
                                source[index]
                            });
                        self.dungeon_adjust_water_vomit(&tiles, STREAM_ROWS);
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
        const STAIRS_FOR: u8 = 0x38;
        self.dungeon_reset_torch_background_and_player_inner();
        self.game.room_mut().stairs_timer = STAIRS_FOR;
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
        self.dungeon_set_boss_music_unorthodox();
    }

    pub fn dungeon_set_boss_music_unorthodox(&mut self) {
        let room = self.game.room().number;
        let Some(approach) = self.game.quest().approach_song(self.game.memory(), room) else {
            return;
        };
        if approach.keep_if_playing && self.hooks.is_playing_music_track_here(approach.song)
            || approach.cleared == Some(true) && self.game.sounds().playing != song::FADES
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
        self.game.display_mut().mosaic = self.game.display().mosaic_level | mosaic::LAND;
        self.hooks.apply_palette_filter_bounce(&mut self.game);
    }

    pub fn module07_15_warp_pad(&mut self) {
        /// From this step on the new room is drawn.
        const DRAWS: u8 = 3;
        let state = self.game.scene().substep;
        if state >= DRAWS {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
            self.dungeon_load_attribute_selectable();
        }
        let steps: &[fn(&mut Self)] = &[
            Self::reset_transition_props_and_advance_reset_interface,
            Self::module07_15_01_apply_mosaic_and_filter,
            Self::dungeon_initialize_room_from_special,
            Self::dungeon_transition_load_sprite_gfx,
            Self::module07_15_04_sync_room_props_and_build_overlay,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_staircase14,
            Self::module07_15_0e_fade_in_from_warp,
            Self::module07_15_0f_finalize_and_cache_entry,
        ];
        let step = steps.get(usize::from(state));
        step.expect("invalid warp transition state")(self);
    }

    pub fn module07_15_04_sync_room_props_and_build_overlay(&mut self) {
        self.apply_grayscale_fixed_incremental();
        if let Some(floor) = self.game.quest().staircase_floor(self.game.room().number) {
            self.game.room_mut().floor = floor;
        }
        self.hooks.mirror_bg1_bg2_offsets(&mut self.game);
        self.dungeon_adjust_for_room_layout();
        self.show_layers();
        self.water_flood_build_one_quadrant_for_canvas();
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    pub fn module07_15_0e_fade_in_from_warp(&mut self) {
        if self.game.look().countdown & 1 != 0 && self.game.display().mosaic_level != 0 {
            self.game.display_mut().mosaic_level =
                self.game.display().mosaic_level.wrapping_sub(mosaic::STEP);
        }
        self.game.display_mut().layer_mode = TEXT_FIRST;
        self.game.display_mut().mosaic = self.game.display().mosaic_level | mosaic::LAND;
        self.hooks.apply_palette_filter_bounce(&mut self.game);
    }

    pub fn module07_15_0f_finalize_and_cache_entry(&mut self) {
        if self.game.area().load_step == ROOM_IS_DRAWN {
            self.set_and_save_visited_quadrant_flags();
            self.game.scene_mut().step = 0;
            self.reset_then_cache_room_entry_properties();
        }
    }

    pub fn module07_17_pressure_plate(&mut self) {
        /// What is seen of a plate that someone stands on.
        const SUNK_PLATE: u8 = 0xe;
        let state = self.game.scene().substep.wrapping_sub(1);
        self.game.scene_mut().substep = state;
        if state != 0 {
            return;
        }
        self.game.hero_mut().y = self.game.hero().y.wrapping_sub(2);
        let position = self.game.room().last_floor_tile;
        self.dungeon_update_tile_map_with_common_tile(
            position % ROOM_TILES * TILE,
            position / ROOM_TILES * TILE % ROOM_DOTS,
            SUNK_PLATE,
        );
        self.game.scene_mut().step = self.game.scene().interrupted;
    }

    pub fn module07_19_mirror_fade(&mut self) {
        self.hooks
            .overworld_reset_mosaic_always_increase(&mut self.game);
        let brightness = self.game.display().brightness.wrapping_sub(1);
        self.game.display_mut().brightness = brightness;
        if brightness == 0 {
            self.game.scene_mut().module = scene::LOADS_FILE;
            self.game.scene_mut().step = 0;
            self.game.display_mut().pending_map_stripes = 0;
            self.game.sounds_mut().last_sent = self.game.sounds().playing;
            if self.game.look().is_swapped != 0 {
                self.hooks.palette_revert_translucency_swap(&mut self.game);
            }
        }
    }

    pub fn module07_16_update_pegs(&mut self) {
        /// Turns between the pictures of pegs that go up and down.
        const EVERY: u8 = 4;
        /// The third picture is the last, and then the pegs have changed.
        const LAST: u8 = 3;
        const CHANGED: u8 = 4;
        let state = self.game.scene().substep.wrapping_add(1);
        self.game.scene_mut().substep = state;
        if !state.is_multiple_of(EVERY) {
            return;
        }
        match state / EVERY {
            0 | 1 => self.hooks.update_pegs_step1(&mut self.game),
            2 => self.hooks.update_pegs_step2(&mut self.game),
            LAST => self.hooks.recover_peg_gfx_from_mapping(&mut self.game),
            CHANGED => {
                self.dungeon_flip_crystal_peg_attribute();
                self.game.scene_mut().substep = 0;
                self.game.scene_mut().step = 0;
            }
            _ => {}
        }
    }

    pub fn module11_dungeon_falling_entrance(&mut self) {
        /// The steps after the new room was loaded.
        const LOADS_CAST: u8 = 3;
        const LIGHTENS: u8 = 4;
        const FALLS: u8 = 5;
        match self.game.scene().substep {
            0 => {
                let entrance = usize::from(self.game.area().entrance.to_le_bytes()[0]);
                if self.game.quest().falling_entrance_fades_song(
                    self.game.memory(),
                    self.hooks.dungeon_entrance_music_track(entrance),
                ) {
                    self.game.sounds_mut().song = song::FADES;
                }
                self.reset_transition_props_and_advance_reset_interface();
            }
            1 => {
                if self.game.scene().frame & 1 == 0 {
                    self.hooks.apply_palette_filter_bounce(&mut self.game);
                }
            }
            2 => self.module11_02_load_entrance(),
            LOADS_CAST => self.dungeon_transition_load_sprite_gfx(),
            LIGHTENS => {
                let brightness = self.game.display().brightness.wrapping_add(1) % (BRIGHT + 1);
                self.game.display_mut().brightness = brightness;
                if brightness == BRIGHT {
                    self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
                }
                self.finish_dungeon_falling_entrance();
            }
            FALLS => self.finish_dungeon_falling_entrance(),
            _ => {}
        }
    }

    pub(super) fn finish_dungeon_falling_entrance(&mut self) {
        self.hooks.handle_dungeon_landing_from_pit(&mut self.game);
        if self.game.scene().step != 0 {
            return;
        }
        self.game.scene_mut().module = scene::INDOORS;
        self.game.room_mut().skips_tags = self.game.room().skips_tags.wrapping_add(1);
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.reset_then_cache_room_entry_properties();
        self.game.sounds_mut().song = self.game.sounds().next_song;
        self.game.sounds_mut().last_sent = self.game.sounds().playing;
    }

    pub fn module11_02_load_entrance(&mut self) {
        /// How the hero falls: how they look, how deep they are, and how fast they walk then.
        const PICTURE: u8 = 4;
        const DEEP_IN_PIT: u8 = 3;
        const WALKS: u8 = 16;
        /// Hides the hero and who follows them.
        const HIDDEN: u8 = 12;
        /// How far above the picture the fall begins.
        const ABOVE: u16 = 16;
        self.hooks.enable_force_blank(&mut self.game);
        self.game.display_mut().blend_control = blend::LAYERS;
        self.dungeon_load_entrance();
        let palace = self.game.room().dungeon as u8;
        take_keys(&mut self.game, palace);
        self.hooks.hud_rebuild(&mut self.game);
        self.game.hero_mut().fall_step = PICTURE;
        self.game.hero_mut().pit_state = DEEP_IN_PIT;
        self.game.hero_mut().hidden = HIDDEN;
        self.game.hero_mut().gait_change = WALKS;
        let relative_y = self.game.hero().y.wrapping_sub(self.game.camera().back_y) as u8;
        self.game.hero_mut().carries = 0;
        self.game.hero_mut().lift_state = 0;
        self.game.hero_mut().tool_timer = 0;
        self.game.room_mut().previous = self.game.room().number;
        self.game.ground_mut().probes[0] = self.game.hero().y;
        self.game.hero_mut().y = self
            .game
            .hero()
            .y
            .wrapping_sub(u16::from(relative_y) + ABOVE);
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
        self.game.look_mut().more_characters = ROOM_CHARACTERS;
        self.hooks.initialize_tilesets(&mut self.game);
        self.game.look_mut().character_colors_6_indoors = ROOM_COLORS;
        self.hooks.dungeon_load_palettes(&mut self.game);
        self.hooks.hud_restore_torch_background(&mut self.game);
        self.game.hero_mut().tool_buttons = 0;
        self.game.hero_mut().sword_step = 0;
        self.dungeon_reset_torch_background_and_player();
        if self.game.hero().looks_like_bunny != 0 {
            self.hooks.load_gear_palettes_bunny(&mut self.game);
        }
        self.game.display_mut().raster_effects = lines::OPENING;
        self.hooks.hud_refill_logic(&mut self.game);
        self.module_pre_dungeon_set_ambient_sfx();
        self.game.scene_mut().step = busy::FALLS_INTO_ROOM;
        self.dungeon_load_song_bank_if_needed();
    }
}
