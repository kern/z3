//! Stairs of every kind.

use super::attributes::{ALL_KNOWN, LEADS_WHERE};
use super::names::*;
use super::*;
use crate::words::{BELOW_ZERO, ROOM_DOTS, TILE, act, faces, ground, layer, noise, song, way};

/// Each room has so many stairs up and down.
const STAIRS: u8 = 4;
/// Stairs numbered from four on lead down.
const LEADS_DOWN: u8 = 4;
/// The kind of steps within a room that both begin and end on the same layer.
const WATER_STEPS: u8 = 2;
/// Before the last turns on the stairs the hero walks like everywhere again.
const WALKS_AGAIN: u8 = 2;
const WALKS_SLOWLY: u8 = 1;
const WALKS: u8 = 2;
/// Turns on steps within a room, up and down.
const STEPS_UP_FOR: u8 = 0x38;
const STEPS_DOWN_FOR: u8 = 0x3c;
/// Turns before the end of the stairs in which the picture begins to fade.
const FADES_BEFORE: u8 = 9;
/// Hides the hero and who follows them.
const HIDDEN: u8 = 12;
/// The hero is on neither layer, and goes behind both.
const BEHIND_ALL: u8 = 3;
/// The walls around spiral stairs, and how far to the left of them they begin.
const WALL_WIDE: usize = 5;
const WALL_LEFT: usize = BLOCK;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    fn goes_down(&self) -> bool {
        self.game.room().stairs & LEADS_DOWN != 0
    }

    /// The floor above, or the one below.
    fn change_floor(&mut self) {
        let floor = self.game.room().floor;
        self.game.room_mut().floor =
            floor.wrapping_add_signed(if self.goes_down() { -1 } else { 1 });
    }

    pub(super) fn next_substep(&mut self) {
        self.game.scene_mut().substep = self.game.scene().substep.wrapping_add(1);
    }

    /// Shows the layers of the next room, whose front may be blended.
    pub(super) fn show_layers(&mut self) {
        let blends = SPIRAL_TAB1[usize::from(self.game.room().back_layer)];
        let display = self.game.display_mut();
        (display.visible_layers, display.blend_layers) = match u8::try_from(blends) {
            Ok(blends) => (layer::WITHOUT_FRONT, blends),
            Err(_) => (layer::ALL, 0),
        };
    }

    /// Whoever is behind all layers is blended with them, so that stairs hide them.
    fn go_behind_all(&mut self) {
        self.game.display_mut().visible_layers &= layer::SCENERY;
        self.game.display_mut().blend_layers |= layer::CAST;
        self.game.hero_mut().layer = BEHIND_ALL;
    }

    fn come_to_front(&mut self) {
        self.game.display_mut().visible_layers |= layer::CAST;
        self.game.display_mut().blend_layers &= layer::SCENERY;
    }

    pub fn dungeon_detect_staircase(&mut self) {
        /// How far above or below the hero the stairs are. The original looks the ways up
        /// by their bits, and so finds only the third and fifth number.
        const BUGGY_LOOKUP: [i16; 8] = [7, 24, 8, 8, 0, 0, -1, 17];
        /// The bit of a hero who carries something, who cannot go.
        const IS_CARRYING: u8 = 0x80;
        /// Turns on straight stairs, and the first ones of them.
        const STRAIGHT_FOR: u8 = 32;
        const STEP_IN: u8 = 7;
        /// Rows are kept in groups of four.
        const ROWS: usize = DOWN * BLOCK;
        let direction = self.game.hero().direction & way::DOWN_OR_UP;
        if direction == 0 {
            return;
        }
        let y = self
            .game
            .hero()
            .y
            .wrapping_add_signed(BUGGY_LOOKUP[usize::from(direction >> 1)]);
        let position = usize::from(
            (y % ROOM_DOTS / TILE * DOWN as u16)
                | (self.game.hero().x % ROOM_DOTS / TILE)
                | if self.game.hero().layer != 0 {
                    ON_FRONT
                } else {
                    0
                },
        );
        let attribute = self.collision_attribute(TileWordIndex::new(
            position + if direction == way::DOWN { DOWN * 2 } else { 0 },
        ));
        if !matches!(
            attribute,
            ground::STAIR_LANDING
                | ground::STRAIGHT_STAIRS_NORTH
                | ground::STRAIGHT_STAIRS_SOUTH
                | ground::SPIRAL_STAIRS
                | ground::SPIRAL_STAIRS_IN_FRONT
        ) {
            return;
        }
        let staircase = self.collision_attribute(TileWordIndex::new(position + xy(0, 1)));
        if staircase & !LEADS_WHERE != ground::LEADS_UP {
            return;
        }
        if self.game.hero().carries & IS_CARRYING != 0 {
            self.game.hero_mut().y = self.game.hero().previous_y;
            return;
        }
        self.game.room_mut().stairs = staircase;
        self.game.room_mut().stairs_row = (position / ROWS) as u8;
        self.game.room_mut().previous = self.game.room().number;
        self.dungeon_flag_room_data_quadrants();
        if attribute == ground::STRAIGHT_STAIRS_NORTH {
            self.game.room_mut().stairs_timer = STRAIGHT_FOR;
            self.dungeon_start_inter_room_trans_up();
        } else if attribute == ground::STRAIGHT_STAIRS_SOUTH {
            self.game.room_mut().stairs_timer = STRAIGHT_FOR;
            self.dungeon_start_inter_room_trans_down();
        }
        let index = usize::from(staircase % STAIRS);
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
            ground::STAIR_LANDING => {
                self.game.scene_mut().step = busy::TAKES_WIDE_STAIRS;
                let goes_up = self.game.room().stairs_plane < ground::LEADS_DOWN;
                self.game.sounds_mut().effect_a = if goes_up {
                    act::GOES_UP
                } else {
                    act::GOES_DOWN
                };
            }
            ground::STRAIGHT_STAIRS_NORTH | ground::STRAIGHT_STAIRS_SOUTH => {
                self.game.scene_mut().step = if attribute == ground::STRAIGHT_STAIRS_NORTH {
                    busy::TAKES_STAIRS_NORTH
                } else {
                    busy::TAKES_STAIRS_SOUTH
                };
                self.game.hero_mut().push_delay = STEP_IN;
            }
            _ => {
                self.used_for_straight_inter_room_staircase();
                self.game.scene_mut().step = busy::TAKES_SPIRAL_STAIRS;
            }
        }
    }

    pub fn spiral_stairs_make_nearby_walls_high_priority_entering(&mut self) {
        let index = usize::from(self.game.room().stairs % STAIRS);
        let position = usize::from(self.game.stairs().places[index]).wrapping_sub(WALL_LEFT);
        self.game.room_mut().stairs_position = (position as u16).wrapping_mul(2);
        self.spiral_stairs_set_nearby_wall_priority(position, true);
    }

    pub fn spiral_stairs_make_nearby_walls_low_priority(&mut self) {
        let position = usize::from(self.game.room().stairs_position >> 1);
        self.spiral_stairs_set_nearby_wall_priority(position, false);
    }

    pub(super) fn spiral_stairs_set_nearby_wall_priority(&mut self, position: usize, high: bool) {
        for column in 0..WALL_WIDE {
            for row in 0..BLOCK {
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
            (position as u16)
                .wrapping_mul(2)
                .wrapping_add(BLOCK as u16 * 2),
        );
        self.game.display_mut().pending_tile_edits = 1;
    }

    pub fn module07_06_fat_inter_room_stairs(&mut self) {
        /// From here on the next room is there, then seen, and then the hero may go.
        const IS_LOADED: u8 = 3;
        const IS_SEEN: u8 = 13;
        const ENDS_BEFORE: u8 = 16;
        let steps: &[fn(&mut Self)] = &[
            Self::reset_transition_props_and_advance_reset_interface,
            Self::fade_twice,
            Self::dungeon_initialize_room_from_special,
            Self::dungeon_transition_trigger_bgc34_update_and_advance,
            Self::dungeon_transition_trigger_bgc56_update_and_advance,
            Self::dungeon_transition_load_sprite_gfx,
            Self::dungeon_transition_adjust_for_fat_stair_scroll,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_spiral_staircase11,
            Self::dungeon_spiral_staircase12,
            Self::dungeon_spiral_staircase11,
            Self::dungeon_spiral_staircase12,
            Self::dungeon_double_apply_and_increment_grayscale,
            Self::dungeon_staircase14,
            Self::end_wide_stairs,
        ];
        let state = self.game.scene().substep;
        if state >= IS_LOADED {
            self.dungeon_load_attribute_selectable();
        }
        let mut skip_moving_animation = false;
        if state >= IS_SEEN {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
            let timer = self.game.room().stairs_timer;
            if timer != 0 {
                self.game.room_mut().stairs_timer = timer.wrapping_sub(1);
                if timer == ENDS_BEFORE {
                    self.game.hero_mut().gait_change = WALKS_AGAIN;
                }
                self.game.hero_mut().direction = if self.goes_down() { way::DOWN } else { way::UP };
                self.hooks.link_handle_velocity(&mut self.game);
                self.dungeon_handle_camera();
            } else {
                // The original does not animate the hero any more once the stairs end.
                skip_moving_animation = true;
            }
        }
        if !skip_moving_animation {
            self.hooks
                .link_handle_moving_animation_full_long_entry(&mut self.game);
        }
        if let Some(step) = steps.get(usize::from(state)) {
            step(self);
        }
    }

    fn fade_twice(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        if self.game.look().countdown.to_le_bytes()[0] != 0 {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
        }
    }

    fn end_wide_stairs(&mut self) {
        if self.game.look().direction.to_le_bytes()[0] | self.game.look().countdown.to_le_bytes()[0]
            == 0
            && self.game.area().load_step == ALL_KNOWN
        {
            self.reset_then_cache_room_entry_properties();
        }
    }

    pub fn dungeon_spiral_staircase11(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.water_flood_build_one_quadrant_for_canvas();
        self.next_substep();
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
        self.next_substep();
    }

    pub fn dungeon_spiral_staircase17(&mut self) {
        /// Turns until the hero has left the stairs.
        const LEAVES_DOWN_FOR: u8 = 10;
        const LEAVES_UP_FOR: u8 = 24;
        self.spiral_stairs_find_landing_spot();
        let timer = self.game.room().stairs_timer.wrapping_sub(1);
        self.game.room_mut().stairs_timer = timer;
        if timer == 0 {
            self.game.room_mut().stairs_timer = if self.goes_down() {
                LEAVES_DOWN_FOR
            } else {
                LEAVES_UP_FOR
            };
            self.next_substep();
        }
    }

    pub fn dungeon_spiral_staircase18(&mut self) {
        self.spiral_stairs_find_landing_spot();
        let timer = self.game.room().stairs_timer.wrapping_sub(1);
        self.game.room_mut().stairs_timer = timer;
        if timer == 0 {
            self.next_substep();
            self.game.area_mut().load_step = 0;
        }
    }

    pub fn module07_0e_13_set_room_and_layer_and_cache(&mut self) {
        let plane = usize::from(self.game.room().stairs_plane);
        self.game.hero_mut().collision_layer = TELEPORT_PIT_LEVEL1[plane] as u8;
        self.game.hero_mut().layer = TELEPORT_PIT_LEVEL2[plane] as u8;
        self.come_to_front();
        if !self.goes_down() {
            self.spiral_stairs_make_nearby_walls_low_priority();
        }
        at::put_low(
            self.game.room().number.to_le_bytes()[0],
            &mut self.game.room_mut().shown,
        );
        self.reset_then_cache_room_entry_properties();
    }

    pub fn dungeon_sync_backgrounds_from_spiral_stairs(&mut self) {
        /// From the place on these stairs to the same one in the next room.
        const AWAY: i16 = 48;
        const LASTS: u8 = 24;
        if self
            .game
            .quest()
            .follower_leaves_on_stairs(self.game.companion().kind, self.game.room().number)
        {
            self.game.companion_mut().kind = 0;
        }
        let old_layer = self.game.hero().layer;
        let away = if self.goes_down() { AWAY } else { -AWAY };
        self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(away);
        let plane = usize::from(self.game.room().stairs_plane);
        self.game.hero_mut().layer = TELEPORT_PIT_LEVEL2[plane] as u8;
        self.spiral_stairs_make_nearby_walls_high_priority_exiting();
        self.game.hero_mut().layer = old_layer;
        self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(-away);
        self.game.camera_mut().front_x = self.game.camera().back_x;
        self.game.camera_mut().front_y = self.game.camera().back_y;
        self.dungeon_adjust_for_room_layout();
        self.show_layers();
        if self.game.room().back_layer == BLENDS_BOTH {
            self.game.display_mut().blend_layers = layer::FRONT | layer::BACK;
        }
        self.change_floor();
        self.game.room_mut().stairs_timer = LASTS;
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.hooks.hud_restore_torch_background(&mut self.game);
        self.dungeon_inter_room_trans_not_dark_room();
    }

    pub fn dungeon_transition_adjust_for_fat_stair_scroll(&mut self) {
        const DOWN_FOR: u8 = 32;
        const UP_FOR: u8 = 48;
        self.game.camera_mut().front_x = self.game.camera().back_x;
        self.game.camera_mut().front_y = self.game.camera().back_y;
        self.dungeon_adjust_for_room_layout();
        self.show_layers();
        self.game.hero_mut().gait_change = WALKS_SLOWLY;
        self.change_floor();
        if self.goes_down() {
            self.game.room_mut().stairs_timer = DOWN_FOR;
            self.game.sounds_mut().effect_a = act::CAME_DOWN;
        } else {
            self.game.room_mut().stairs_timer = UP_FOR;
            self.game.sounds_mut().effect_a = act::CAME_UP;
        }
        self.game.sounds_mut().effect_b = noise::ARRIVES;
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.dungeon_inter_room_trans_not_dark_room();
    }

    pub fn module07_08_00_init_stairs(&mut self) {
        self.game.hero_mut().wades_in = 0;
        let (timer, sound) = if self.game.hero().direction & way::UP != 0 {
            self.game.hero_mut().collision_layer = 0;
            if self.game.room().inner_stairs as u8 != WATER_STEPS {
                self.game.hero_mut().layer = 0;
            }
            (STEPS_UP_FOR, act::CAME_UP)
        } else {
            (STEPS_DOWN_FOR, act::CAME_DOWN)
        };
        self.game.room_mut().stairs_timer = timer;
        self.game.sounds_mut().effect_a = sound;
        self.game.hero_mut().gait_change = WALKS_SLOWLY;
        self.next_substep();
    }

    pub fn module07_08_01_climb_stairs(&mut self) {
        if self.game.room().stairs_timer != 0 {
            return;
        }
        if self.game.hero().direction & way::DOWN != 0 {
            self.game.hero_mut().collision_layer = 1;
            if self.game.room().inner_stairs as u8 != WATER_STEPS {
                self.game.hero_mut().layer = 1;
            }
        }
        self.game.scene_mut().substep = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.scene_mut().step = 0;
        self.set_and_save_visited_quadrant_flags();
    }

    pub fn module07_10_00_init_stairs(&mut self) {
        let (timer, sound) = if self.game.hero().direction & way::DOWN != 0 {
            self.game.hero_mut().collision_layer ^= 1;
            if self.game.room().inner_stairs as u8 != WATER_STEPS {
                self.game.hero_mut().layer ^= 1;
            }
            (STEPS_UP_FOR, act::CAME_UP)
        } else {
            (STEPS_DOWN_FOR, act::CAME_DOWN)
        };
        self.game.room_mut().stairs_timer = timer;
        self.game.sounds_mut().effect_a = sound;
        self.game.hero_mut().gait_change = WALKS_SLOWLY;
        self.next_substep();
    }

    pub fn module07_10_01_climb_stairs(&mut self) {
        if self.game.room().stairs_timer != 0 {
            return;
        }
        if self.game.hero().direction & way::UP != 0 {
            self.game.hero_mut().collision_layer ^= 1;
            if self.game.room().inner_stairs as u8 != WATER_STEPS {
                self.game.hero_mut().layer ^= 1;
            }
        }
        self.game.scene_mut().substep = 0;
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.scene_mut().step = 0;
        self.set_and_save_visited_quadrant_flags();
    }

    /// Walks the hero along steps within a room.
    fn walk_on_steps(&mut self) {
        const ENDS_BEFORE: u8 = 20;
        let timer = self.game.room().stairs_timer;
        if timer != 0 {
            self.game.room_mut().stairs_timer = timer.wrapping_sub(1);
            if timer == ENDS_BEFORE {
                self.game.hero_mut().gait_change = WALKS_AGAIN;
            }
            self.hooks.link_handle_velocity(&mut self.game);
            self.hooks.apply_links_movement_to_camera(&mut self.game);
            self.dungeon_handle_camera();
            self.hooks
                .link_handle_moving_animation_full_long_entry(&mut self.game);
        }
    }

    pub fn module07_08_north_intra_room_stairs(&mut self) {
        self.walk_on_steps();
        match self.game.scene().substep {
            0 => self.module07_08_00_init_stairs(),
            1 => self.module07_08_01_climb_stairs(),
            _ => panic!("invalid north intra-room stair state"),
        }
    }

    pub fn module07_10_south_intra_room_stairs(&mut self) {
        self.walk_on_steps();
        match self.game.scene().substep {
            0 => self.module07_10_00_init_stairs(),
            1 => self.module07_10_01_climb_stairs(),
            _ => panic!("invalid south intra-room stair state"),
        }
    }

    pub fn module07_11_0b_prep_destination(&mut self) {
        /// Turns that the hero still walks.
        const DOWN_FOR: u8 = 50;
        const UP_FOR: u8 = 60;
        /// How far the next stairs are from where the hero left, on each layer that is not the
        /// back one, and else.
        const FRONT_AWAY: i16 = 32;
        const NORTH_DOWN: i16 = -24;
        const NORTH_UP: i16 = -8;
        const SOUTH: i16 = 12;
        self.show_layers();
        self.game.hero_mut().gait_change = WALKS_SLOWLY;
        let descending = self.goes_down();
        self.change_floor();
        self.game.room_mut().stairs_timer = if descending { DOWN_FOR } else { UP_FOR };
        self.game.sounds_mut().effect_a = if descending {
            act::CAME_DOWN
        } else {
            act::CAME_UP
        };
        let mut changed_layer = false;
        let goes_north = self.game.scene().step == busy::TAKES_STAIRS_NORTH;
        let direction_adjust = if goes_north { -FRONT_AWAY } else { FRONT_AWAY };
        if self.game.hero().layer != 0 {
            self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(direction_adjust);
            changed_layer = true;
        }
        let plane = usize::from(self.game.room().stairs_plane);
        self.game.hero_mut().collision_layer = TELEPORT_PIT_LEVEL1[plane] as u8;
        self.game.hero_mut().layer = TELEPORT_PIT_LEVEL2[plane] as u8;
        if self.game.hero().layer != 0 {
            self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(direction_adjust);
            changed_layer = true;
        }
        if !changed_layer {
            let adjustment = match (goes_north, descending) {
                (true, true) => NORTH_DOWN,
                (true, false) => NORTH_UP,
                (false, _) => SOUTH,
            };
            self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(adjustment);
        }
        self.dungeon_play_blip_and_cache_quadrant_visits();
        self.hooks.hud_restore_torch_background(&mut self.game);
        self.dungeon_inter_room_trans_not_dark_room();
    }

    pub fn module07_0e_01_handle_music_and_reset_props(&mut self) {
        const DOWN_FOR: u8 = 106;
        const UP_FOR: u8 = 88;
        let room = self.game.room().number;
        if let Some(approach) = self.game.quest().approach_song(self.game.memory(), room)
            && approach.cleared == Some(false)
            && !(approach.keep_if_playing && self.hooks.is_playing_music_track_here(approach.song))
        {
            self.game.sounds_mut().song = song::FADES;
        }
        self.game.room_mut().stairs_timer = if self.goes_down() { DOWN_FOR } else { UP_FOR };
        self.game.area_mut().load_step = 0;
        self.reset_transition_props_and_advance_submodule();
    }

    pub fn module07_0e_02_apply_filter_if(&mut self) {
        let staircase = self.game.room().stairs_timer;
        if staircase < FADES_BEFORE {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
            if self.game.look().countdown != 0 {
                self.hooks.apply_palette_filter_bounce(&mut self.game);
            }
        }
        if staircase != 0 {
            self.game.room_mut().stairs_timer = staircase.wrapping_sub(1);
        } else {
            self.game.companion_mut().waits = HIDDEN;
            self.game.hero_mut().hidden = HIDDEN;
        }
    }

    pub fn module07_0e_spiral_stairs(&mut self) {
        /// From here on the next room is there.
        const IS_LOADED: u8 = 7;
        let steps: &[fn(&mut Self)] = &[
            Self::module07_0e_00_init_priority_and_screens,
            Self::module07_0e_01_handle_music_and_reset_props,
            Self::module07_0e_02_apply_filter_if,
            Self::dungeon_initialize_room_from_special,
            Self::dungeon_transition_trigger_bgc34_update_and_advance,
            Self::dungeon_transition_trigger_bgc56_update_and_advance,
            Self::dungeon_transition_load_sprite_gfx,
            Self::dungeon_sync_backgrounds_from_spiral_stairs,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_spiral_staircase11,
            Self::dungeon_spiral_staircase12,
            Self::dungeon_spiral_staircase11,
            Self::dungeon_spiral_staircase12,
            Self::dungeon_double_apply_and_increment_grayscale,
            Self::dungeon_advance_then_set_boss_music_unorthodox,
            Self::dungeon_spiral_staircase17,
            Self::dungeon_spiral_staircase18,
            Self::module07_0e_13_set_room_and_layer_and_cache,
        ];
        let state = self.game.scene().substep;
        if state >= IS_LOADED {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
            self.dungeon_load_attribute_selectable();
        }
        self.handle_link_on_spiral_stairs();
        steps[usize::from(state)](self);
    }

    pub fn module07_0e_00_init_priority_and_screens(&mut self) {
        self.spiral_stairs_make_nearby_walls_high_priority_entering();
        if self.game.hero().layer != 0 {
            self.go_behind_all();
        }
        self.next_substep();
    }

    pub fn spiral_stairs_make_nearby_walls_high_priority_exiting(&mut self) {
        /// Columns, in bytes, and how the walls of stairs in this room are to those in the last.
        const COLUMNS: u16 = DOWN as u16 * 2;
        if self.goes_down() {
            return;
        }
        let target = self
            .game
            .room()
            .stairs_position
            .wrapping_add(WALL_LEFT as u16 * 2)
            % COLUMNS;
        // The search goes on behind the list if no staircase of the room fits.
        const BEHIND: usize = 0x8000;
        let Some(staircase) = (0..BEHIND)
            .map(|index| {
                self.game
                    .get_u16(at::DUNG_INTER_STARCASES.unbounded() + index * 2)
            })
            .find(|&position| position.wrapping_mul(2) % COLUMNS == target)
        else {
            return;
        };
        let position = usize::from(staircase.wrapping_sub(WALL_LEFT as u16));
        self.game.room_mut().stairs_position = (position as u16).wrapping_mul(2);
        for column in 0..WALL_WIDE {
            for row in 0..BLOCK {
                self.raise_tile(position + xy(column, row));
            }
        }
    }

    pub fn module07_11_0a_scroll_camera(&mut self) {
        /// The camera moves by so many dots, and stops at a place in the room.
        const DOTS: u16 = 4;
        self.game.hero_mut().hidden = HIDDEN;
        self.game.companion_mut().waits = HIDDEN;
        let mut direction = usize::from(self.game.area().transition.to_le_bytes()[0]);
        let value = self
            .game
            .camera()
            .back_y
            .wrapping_add(STAIRCASE_TAB3[direction] as u16)
            / DOTS
            * DOTS;
        self.game.camera_mut().front_y = value;
        self.game.camera_mut().back_y = value;
        if value % ROOM_DOTS == self.game.camera().targets[direction] {
            if self.game.scene().step >= busy::TAKES_STAIRS_NORTH {
                direction += 2;
            }
            self.game.hero_mut().y = self
                .game
                .hero()
                .y
                .wrapping_add(STAIRCASE_TAB5[direction] as u16);
            self.game.hero_mut().hidden = 0;
            self.game.companion_mut().waits = 0;
            self.next_substep();
        }
    }

    pub fn module07_11_11_keep_sliding(&mut self) {
        if self.game.room().stairs_timer == 0 {
            self.next_substep();
        } else {
            self.apply_grayscale_fixed_incremental();
        }
    }

    pub fn module07_11_00_prep_and_reset(&mut self) {
        if self.game.hero().is_running != 0 {
            self.game.hero_mut().is_running = 0;
            self.game.hero_mut().gait = WALKS;
        }
        self.game.sounds_mut().effect_a = if self.goes_down() {
            act::GOES_DOWN
        } else {
            act::GOES_UP
        };
        if self
            .game
            .quest()
            .staircase_song(self.game.room().number)
            .is_some()
        {
            self.game.sounds_mut().song = song::FADES;
        }
        self.reset_transition_props_and_advance_reset_interface();
    }

    pub fn module07_11_straight_interroom_stairs(&mut self) {
        /// From here on the next room is there, and then seen.
        const IS_LOADED: u8 = 3;
        const IS_SEEN: u8 = 13;
        const ENDS_BEFORE: u8 = 16;
        let steps: &[fn(&mut Self)] = &[
            Self::module07_11_00_prep_and_reset,
            Self::module07_11_01_fade_out,
            Self::module07_11_02_load_and_prep_room,
            Self::module07_11_03_filter_and_load_bg_chars,
            Self::module07_11_04_filter_do_bg_and_reset_sprites,
            Self::dungeon_spiral_staircase11,
            Self::dungeon_spiral_staircase12,
            Self::dungeon_spiral_staircase11,
            Self::dungeon_spiral_staircase12,
            Self::module07_11_09_load_sprite_graphics,
            Self::module07_11_0a_scroll_camera,
            Self::module07_11_0b_prep_destination,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_inter_room_trans_not_dark_room,
            Self::dungeon_inter_room_trans_state4,
            Self::dungeon_double_apply_and_increment_grayscale,
            Self::module07_11_19_set_song_and_filter,
            Self::module07_11_11_keep_sliding,
            Self::reset_then_cache_room_entry_properties,
        ];
        let state = self.game.scene().substep;
        if state >= IS_LOADED {
            self.dungeon_load_attribute_selectable();
        }
        if state >= IS_SEEN {
            self.hooks
                .graphics_incremental_canvas_upload(&mut self.game);
        }
        let timer = self.game.room().stairs_timer;
        if timer != 0 {
            self.game.room_mut().stairs_timer = timer.wrapping_sub(1);
            if timer == ENDS_BEFORE {
                self.game.hero_mut().gait_change = WALKS_AGAIN;
            }
            let goes_north = self.game.scene().step == busy::TAKES_STAIRS_NORTH;
            self.game.hero_mut().direction = if goes_north { way::UP } else { way::DOWN };
            self.hooks.link_handle_velocity(&mut self.game);
        }
        self.hooks
            .link_handle_moving_animation_full_long_entry(&mut self.game);
        steps[usize::from(state)](self);
    }

    pub fn module07_11_02_load_and_prep_room(&mut self) {
        self.hooks.apply_palette_filter_bounce(&mut self.game);
        self.dungeon_load_room();
        self.hooks.dungeon_restore_star_tile_chr(&mut self.game);
        self.hooks.dungeon_transition_aux_gfx(&mut self.game);
        self.dungeon_load_custom_tile_attr();
        self.dungeon_adjust_for_room_layout();
        self.hooks.follower_initialize(&mut self.game);
        self.next_substep();
    }

    pub fn module07_11_01_fade_out(&mut self) {
        /// How far the fading is when the next room can be loaded.
        const DARK_ENOUGH: u8 = 23;
        if self.game.room().stairs_timer < FADES_BEFORE {
            self.hooks.apply_palette_filter_bounce(&mut self.game);
            if self.game.look().countdown.to_le_bytes()[0] == DARK_ENOUGH {
                self.next_substep();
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
        if self.game.area().load_step == ALL_KNOWN
            && self.game.look().direction.to_le_bytes()[0] == 0
        {
            self.next_substep();
            if let Some(song) = self.game.quest().staircase_song(self.game.room().number) {
                self.game.sounds_mut().song = song;
            }
        }
        self.apply_grayscale_fixed_incremental();
    }

    pub fn used_for_straight_inter_room_staircase(&mut self) {
        /// The effect that helps to push or pull, which ends here.
        const SPARKLES: u8 = 13;
        const EFFECTS: usize = 10;
        /// Steps in the walk of the hero.
        const POSES: u8 = 5;
        /// Turns until the hero turns to the side, and then looks there.
        const TURNS_AFTER: u8 = 28;
        const LOOKS_AFTER: u8 = 32;
        /// Where the hero is hidden by the wall.
        const HIDDEN_DOWN: i16 = -15;
        const HIDDEN_UP: i16 = 16;
        for index in (0..EFFECTS).rev() {
            if self.game.ancilla(index).kind() == SPARKLES {
                self.game.set_ancilla_kind(index, 0);
            }
        }
        if self.game.hero().pose_step >= POSES {
            self.game.hero_mut().pose_step = 0;
        }
        self.game.hero_mut().fraction_x = 0;
        self.game.hero_mut().fraction_y = 0;
        self.game.hero_mut().tool_step = 0;
        self.game.hero_mut().push_delay = TURNS_AFTER;
        self.game.hero_mut().stairs_delay = LOOKS_AFTER;
        self.game.hero_mut().untouchable = 1;
        let descending = self.goes_down();
        let sound = if descending {
            act::GOES_DOWN
        } else {
            act::GOES_UP
        };
        self.hooks.ancilla_sfx2_near(&mut self.game, sound);
        self.game.ground_mut().probes[1] = self.game.hero().x.wrapping_add_signed(if descending {
            HIDDEN_DOWN
        } else {
            HIDDEN_UP
        });
        self.game.ground_mut().probes[0] = self.game.hero().y;
    }

    pub fn reposition_link_after_spiral_stairs(&mut self) {
        /// What the stairs of the other layer are further up or down.
        const LAYERS_APART: u16 = 24;
        const X: [i16; 4] = [-28, -28, 24, 24];
        const Y: [i16; 4] = [16, -10, -10, -32];

        self.game.hero_mut().hidden = 0;
        self.game.companion_mut().waits = 0;
        let plane = self.game.room().stairs_plane;
        let shape = self.game.room().arrives_in_front;
        let index = usize::from(plane == 0 && shape != 0) + if self.goes_down() { 2 } else { 0 };
        self.game.hero_mut().x = self.game.hero().x.wrapping_add_signed(X[index]);
        self.game.hero_mut().y = self.game.hero().y.wrapping_add_signed(Y[index]);

        if self.game.display().visible_layers & layer::CAST != 0 {
            if plane == 2 {
                self.go_behind_all();
                if shape != 2 {
                    self.game.hero_mut().y = self.game.hero().y.wrapping_add(LAYERS_APART);
                }
            }
        } else if plane != 2 {
            self.come_to_front();
            if shape != 2 {
                self.game.hero_mut().y = self.game.hero().y.wrapping_sub(LAYERS_APART);
            }
        }
        self.hooks.follower_initialize(&mut self.game);
    }

    pub fn handle_link_on_spiral_stairs(&mut self) {
        /// Where the hero comes out from behind the wall, and turns they take to look around.
        const SEEN_DOWN: i16 = -8;
        const SEEN_UP: i16 = 12;
        const LOOKS_AFTER: u8 = 6;
        self.game.hero_mut().previous_x = self.game.hero().x;
        self.game.hero_mut().previous_y = self.game.hero().y;
        if self.game.hero().tool_step != 0 {
            return;
        }
        self.game.hero_mut().damage = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().recoil = 0;

        let descending = self.goes_down();
        self.game.hero_mut().speed_y = -2;
        let timer = self.game.hero().push_delay.wrapping_sub(1);
        self.game.hero_mut().push_delay = timer;
        if timer & BELOW_ZERO != 0 {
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
            if countdown & BELOW_ZERO != 0 {
                self.game.hero_mut().stairs_delay = 0;
                self.game.hero_mut().facing = if descending {
                    faces::LEFT
                } else {
                    faces::RIGHT
                };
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
                .wrapping_add_signed(if descending { SEEN_DOWN } else { SEEN_UP });
        self.game.hero_mut().tool_step = 1;
        self.game.hero_mut().stairs_delay = LOOKS_AFTER;
        let sound = if descending {
            act::CAME_DOWN
        } else {
            act::CAME_UP
        };
        self.hooks.ancilla_sfx2_near(&mut self.game, sound);
    }

    pub fn spiral_stairs_find_landing_spot(&mut self) {
        /// Speeds on the way from the stairs, and then into the room.
        const ASIDE: i8 = 4;
        const DOWN_INTO: i8 = 16;
        self.game.hero_mut().damage = 0;
        self.game.hero_mut().knocked_back_for = 0;
        self.game.hero_mut().recoil = 0;
        self.game.hero_mut().untouchable = 0;
        self.game.hero_mut().previous_x = self.game.hero().x;
        self.game.hero_mut().previous_y = self.game.hero().y;
        let countdown = self.game.hero().stairs_delay.wrapping_sub(1);
        self.game.hero_mut().stairs_delay = countdown;
        if countdown & BELOW_ZERO != 0 {
            self.game.hero_mut().stairs_delay = 0;
            self.game.hero_mut().facing = faces::DOWN;
        }
        let descending = self.goes_down();
        self.game.hero_mut().speed_x = if descending { -ASIDE } else { ASIDE };
        self.game.hero_mut().speed_y = if descending { 2 } else { 0 };
        if self.game.hero().tool_step == 2 {
            self.game.hero_mut().speed_x = 0;
            self.game.hero_mut().speed_y = DOWN_INTO;
        }
        self.hooks.link_move_position(&mut self.game);
        self.hooks
            .link_handle_moving_animation_start_with_dash(&mut self.game);
        if self.game.hero().x as u8 == self.game.ground().probes[1] as u8 {
            self.game.hero_mut().tool_step = 2;
        }
    }
}
