//! Puzzles: what a room waits for, and what then happens.

use super::names::*;
use super::shapes::tiles;
use super::*;
use crate::words::{
    HALF_ROOM, NOWHERE, ROOM_DOTS, TILE, act, ambient, blend, ground, layer, noise, window,
};

/// Shows the next column of a wall that moves.
const MOVES_WALL: u8 = 5;
/// Torches that have to burn.
const ALL_TORCHES: usize = 4;
/// Parts of a room: right or left, and below or above, if it matters.
const PARTS: [(Option<bool>, Option<bool>); 9] = [
    (Some(false), Some(false)),
    (Some(true), Some(false)),
    (Some(false), Some(true)),
    (Some(true), Some(true)),
    (Some(false), None),
    (Some(true), None),
    (None, Some(false)),
    (None, Some(true)),
    (None, None),
];
const LAST_PART: u8 = PARTS.len() as u8 - 1;
const SHUTTERS_LAST: u8 = tag::BEATEN_FOR_SHUTTERS + LAST_PART;
const PUSHED_LAST: u8 = tag::PUSHED_FOR_SHUTTERS + LAST_PART;
const CHEST_LAST: u8 = tag::BEATEN_FOR_CHEST + LAST_PART;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    /// Lets the shutters of the room move.
    fn start_shutters(&mut self) {
        self.game.room_mut().door_position = 0;
        self.game.room_mut().door_step = 0;
        self.game.scene_mut().step = busy::MOVES_SHUTTERS;
    }

    /// Lets the floor change: pits open or close.
    fn start_overlay(&mut self, overlay: u8) {
        self.game.room_mut().overlay = overlay;
        self.game.room_mut().read_at = 0;
        self.game.scene_mut().substep = 0;
        self.game.sounds_mut().effect_b = noise::SECRET;
        self.game.scene_mut().step = busy::CHANGES_FLOOR;
    }

    pub(super) fn lit_torches(&self) -> usize {
        let places = self.game.movables().places;
        places.iter().filter(|&place| place & IS_LIT != 0).count()
    }

    pub fn room_tag_part_trigger(&mut self, slot: usize, part: u8) {
        let (right, below) = PARTS[usize::from(part)];
        let is_right = self.game.hero().x & HALF_ROOM != 0;
        let is_below = self.game.hero().y & HALF_ROOM != 0;
        if right.is_none_or(|right| right == is_right)
            && below.is_none_or(|below| below == is_below)
        {
            self.room_tag_quadrant_trigger(slot);
        }
    }

    pub fn room_tag_quadrant_trigger(&mut self, slot: usize) {
        let tag = self.game.room().tags[slot];
        if tag >= tag::PUSHED_FOR_SHUTTERS {
            if tag >= tag::BEATEN_FOR_CHEST {
                if self.hooks.sprite_check_if_screen_is_clear(&self.game) {
                    self.room_tag_operate_chest_reveal(slot);
                }
            } else {
                let down = self.game.movables().was_pushed ^ 1;
                if down != self.game.room().trapdoors_down.to_le_bytes()[0] {
                    at::put_low(down, &mut self.game.room_mut().trapdoors_down);
                    self.game.sounds_mut().effect_b = noise::PLATE_SINKS;
                    self.start_shutters();
                }
            }
        } else if self.hooks.sprite_check_if_screen_is_clear(&self.game) {
            self.dung_tag_routine_trapdoors_up();
        }
    }

    pub fn dung_tag_routine_trapdoors_up(&mut self) {
        if self.game.room().trapdoors_down != 0 {
            self.game.room_mut().trapdoors_down = 0;
            self.game.sounds_mut().effect_b = noise::SECRET;
            self.start_shutters();
        }
    }

    pub fn room_tag_room_trigger(&mut self, slot: usize) {
        if self.hooks.sprite_check_if_room_is_clear(&self.game) {
            if self.game.room().tags[slot] == tag::WHOLE_ROOM_FOR_SHUTTERS {
                self.dung_tag_routine_trapdoors_up();
            } else {
                self.room_tag_operate_chest_reveal(slot);
            }
        }
    }

    pub fn room_tag_rekillable_boss(&mut self, _slot: usize) {
        if self.hooks.sprite_check_if_room_is_clear(&self.game) {
            self.game.menu_mut().is_blocked = 0;
            self.game.room_mut().tags[0x1] = 0;
        }
    }

    pub fn room_tag_room_trigger_block_door(&mut self, _slot: usize) {
        if self.game.room().water_puzzle != 0 && self.game.room().trapdoors_down != 0 {
            self.game.room_mut().trapdoors_down = 0;
            self.start_shutters();
        }
    }

    pub fn room_tag_prize_trigger_door_door(&mut self, slot: usize) {
        let palace = usize::from(self.game.room().dungeon.to_le_bytes()[0] >> 1);
        if self
            .game
            .quest()
            .has_dungeon_prize(self.game.memory(), palace)
        {
            self.game.room_mut().trapdoors_down = 0;
            self.start_shutters();
            self.game.room_mut().tags[slot] = 0;
        }
    }

    pub fn room_tag_kill_room_block(&mut self, slot: usize) {
        if self.game.hero().y & HALF_ROOM != 0
            && self.game.hero().x & HALF_ROOM != 0
            && self.hooks.sprite_check_if_screen_is_clear(&self.game)
        {
            self.game.sounds_mut().effect_b = noise::SECRET;
            self.game.room_mut().tags[slot] = 0;
        }
    }

    pub fn room_tag_get_heart_for_prize(&mut self, slot: usize) {
        /// Turns until the prize falls.
        const FALLS_AFTER: u8 = 128;
        if self.game.room().progress & RULER_GONE == 0 {
            return;
        }
        let palace = usize::from(self.game.room().dungeon.to_le_bytes()[0] >> 1);
        if !self
            .game
            .quest()
            .has_dungeon_prize(self.game.memory(), palace)
        {
            let prize = self.game.quest().dungeon_prize(palace);
            self.game.room_mut().maiden_timer = FALLS_AFTER;
            if self
                .hooks
                .ancilla_spawn_falling_prize(&mut self.game, prize)
                < 0
            {
                return;
            }
        }
        self.game.room_mut().tags[slot] = 0;
    }

    pub fn room_tag_push_block_for_chest(&mut self, slot: usize) {
        if self.game.display().pending_map_stripes == 0 && self.game.movables().was_pushed != 0 {
            self.room_tag_operate_chest_reveal(slot);
        }
    }

    pub fn room_tag_trigger_chest(&mut self, slot: usize) {
        if self.game.hero().blinks_for == 0 && self.room_tag_maybe_check_shutters().is_some() {
            self.room_tag_operate_chest_reveal(slot);
        }
    }

    pub fn room_tag_switch_trigger_toggle_door(&mut self, _slot: usize) {
        if self.game.room().door_switch_is_down.to_le_bytes()[0] == 0 {
            if let Some(attribute) = self.room_tag_maybe_check_shutters() {
                self.start_shutters();
                self.game.sounds_mut().effect_b = noise::PLATE_SINKS;
                self.push_pressure_plate(attribute);
                self.game.room_mut().trapdoors_down ^= 1;
                at::put_low(1, &mut self.game.room_mut().door_switch_is_down);
            }
        } else if self.room_tag_maybe_check_shutters().is_none() {
            at::put_low(0, &mut self.game.room_mut().door_switch_is_down);
        }
    }

    pub fn room_tag_switch_trigger_hold_door(&mut self, _slot: usize) {
        /// What a block is doing that was pushed and is there now.
        const IS_PUSHED: u16 = 5;
        let count = usize::from(self.game.room().torches_start >> 1);
        let mut state = None;
        for index in 0..count {
            if self.game.movables().states[index] == IS_PUSHED {
                let related = self.game.room().trapdoors_after_push;
                if related != NOWHERE {
                    state = Some(related);
                }
                break;
            }
        }
        let state = state.unwrap_or_else(|| {
            u16::from(
                self.game.room().block_on_switch == 0
                    && self.game.room().water_puzzle == 0
                    && self.room_tag_check_for_pressed_switch().is_none(),
            )
        });
        if state != self.game.room().trapdoors_down {
            self.game.room_mut().trapdoors_down = state;
            if state == 0 {
                self.game.sounds_mut().effect_b = noise::PLATE_SINKS;
            }
            self.start_shutters();
        }
    }

    pub fn push_pressure_plate(&mut self, attribute: u8) {
        /// How long the plate takes to sink.
        const SINKS_FOR: u8 = 32;
        /// The plate that is down, among the tiles that replace others.
        const SUNKEN_PLATE: u8 = 0x10;
        /// Both kinds of it: the lowest bit is another one's.
        const KIND: u8 = 0xfe;
        self.game.scene_mut().step = busy::MOVES_SHUTTERS;
        let position = self.game.room().last_floor_tile;
        if attribute == ground::PLATE || position == 0 {
            return;
        }
        self.game.scene_mut().interrupted = busy::MOVES_SHUTTERS;
        self.game.scene_mut().step = busy::SINKS_PLATE;
        self.game.scene_mut().substep = SINKS_FOR;
        self.game.hero_mut().y = self.game.hero().y.wrapping_add(2);
        let mut position = position;
        let [_, right] = self
            .collision_attribute_pair(TileWordIndex::new(usize::from(position)))
            .to_le_bytes();
        if right & KIND != ground::SWITCH {
            position = position.wrapping_add(1);
            self.game.room_mut().last_floor_tile = position;
        }
        self.dungeon_update_tile_map_with_common_tile(
            position % DOWN as u16 * TILE,
            position / DOWN as u16 % DOWN as u16 * TILE,
            SUNKEN_PLATE,
        );
    }

    pub fn room_tag_operate_chest_reveal(&mut self, slot: usize) {
        self.game.room_mut().tags[slot] = 0;
        self.game.edits_mut().set_length(0);
        self.game.set_u16(at::OVERWORLD_MAP_STATE, 0);
        let mut attribute = ground::both(ground::CHEST);
        let count = usize::from(self.game.room().chests_end >> 1);
        for index in 0..count {
            let position = usize::from((self.game.room().chest_places[index] / 2) & PLACE);
            self.write_attr2(position, attribute);
            self.write_attr2(position + DOWN, attribute);
            attribute = attribute.wrapping_add(ground::NEXT);

            let tiles = self.object_data::<BLOCK>(tiles::CHEST);
            for (delta, tile) in TWO_BY_TWO.into_iter().zip(tiles) {
                self.set_bg2(position + delta, tile);
            }
            let changes: [_; BLOCK] = core::array::from_fn(|corner| {
                let offset = (TWO_BY_TWO[corner] * 2) as u16;
                let place = self.room_tag_build_chest_stripes(offset, (index * 2) as u16);
                (place.swap_bytes(), tiles[corner])
            });
            self.game.edits_mut().add_tiles(changes);
            self.game.set_u16(
                at::OVERWORLD_MAP_STATE,
                self.game.get_u16(at::OVERWORLD_MAP_STATE).wrapping_add(2),
            );
        }
        self.game.set_u16(at::OVERWORLD_MAP_STATE, 0);
        self.game.sounds_mut().effect_b = noise::CHEST_APPEARS;
        self.game.display_mut().pending_map_stripes = 1;
    }

    pub fn room_tag_torch_puzzle_door(&mut self, _slot: usize) {
        let down = u16::from(self.lit_torches() < ALL_TORCHES);
        if down != self.game.room().trapdoors_down {
            self.game.room_mut().trapdoors_down = down;
            self.game.sounds_mut().effect_b = noise::SECRET;
            self.start_shutters();
        }
    }

    pub fn room_tag_switch_exploding_wall(&mut self, slot: usize) {
        if self.room_tag_maybe_check_shutters().is_some() {
            self.dung_tag_routine_blast_wall_stuff(slot);
        }
    }

    pub fn room_tag_pull_switch_exploding_wall(&mut self, slot: usize) {
        if self.game.room().water_puzzle != 0 {
            self.dung_tag_routine_blast_wall_stuff(slot);
        }
    }

    pub fn dung_tag_routine_blast_wall_stuff(&mut self, slot: usize) {
        self.game.room_mut().tags[slot] = 0;
        // The search goes on behind the list if the room has no such door.
        const BEHIND: usize = 0x8000;
        let Some(door) = (0..BEHIND).find(|&index| {
            self.game
                .get_u16(at::DOOR_TYPE_AND_SLOT.unbounded() + index * 2)
                & !1
                == u16::from(door::WALL)
        }) else {
            return;
        };
        self.game.room_mut().blown_wall_width = (door * 2) as u16;
        let mut index = (((self.game.hero().y / HALF_ROOM) & 1) + 1) * 2;
        if self
            .game
            .get_u16(at::DUNG_DOOR_DIRECTION.unbounded() + door * 2)
            & 2
            != 0
        {
            index = (self.game.hero().x / HALF_ROOM) & 1;
        }
        self.game.put(
            |blast: &mut WallBlast| &mut blast.direction,
            u16::from(BLAST_WALL_TAB0[usize::from(index)]),
        );
        let position = self
            .game
            .get_u16(at::DUNG_DOOR_TILEMAP_ADDRESS.unbounded() + door * 2)
            .wrapping_add(BLAST_WALL_TAB1[usize::from(index)]);
        let (x, y) = self.dots_of(position);
        self.game
            .put(|blast: &mut WallBlast| &mut blast.center_x, x);
        self.game
            .put(|blast: &mut WallBlast| &mut blast.center_y, y);
        self.game.sounds_mut().effect_b = noise::SECRET;
        at::put_low(1, &mut self.game.room_mut().blown_wall_step);
        self.hooks.ancilla_add_blast_wall(&mut self.game);
    }

    pub fn room_tag_torch_puzzle_chest(&mut self, slot: usize) {
        if self.lit_torches() >= ALL_TORCHES {
            self.room_tag_operate_chest_reveal(slot);
        }
    }

    pub fn room_tag_moving_wall_shake_it_up(&mut self, slot: usize) {
        let horizontal = if self.game.scene().frame & 1 != 0 {
            NOWHERE
        } else {
            1
        };
        self.game.camera_mut().shake_x = horizontal;
        self.game.camera_mut().shake_y = (0u16).wrapping_sub(horizontal);
        if self.game.room().tags[slot] == 0 {
            self.game.camera_mut().shake_x = 0;
            self.game.camera_mut().shake_y = 0;
        }
    }

    pub fn room_tag_moving_wall_torches_check(&mut self, slot: usize) {
        if self.game.room().water_puzzle == 0 && self.lit_torches() < ALL_TORCHES {
            return;
        }
        self.game.room_mut().floor_moves = self.game.room().floor_moves.wrapping_add(1);
        self.game.set_u16(at::DUNG_FLAG_STATECHANGE_WATERPUZZLE, 0);
        self.game.room_mut().progress |= SOLVED >> slot;
        self.game.sounds_mut().ambient = ambient::RUMBLES;
        self.game.hero_mut().is_held = 1;
        self.game.cast_mut().are_paused = 1;
    }

    pub fn room_tag_moving_wall_east(&mut self, slot: usize) {
        /// All that the place of a wall can be: a column of one of the screens.
        const COLUMN: u16 = ON_FRONT | SCREEN | SCREEN_COLUMNS;
        let velocity = if self.game.room().floor_moves == 0 {
            self.room_tag_moving_wall_torches_check(slot);
            0
        } else {
            self.game.cast_mut().are_paused = 1;
            self.room_tag_moving_wall_shake_it_up(slot);
            self.moving_wall_move_a_little()
        };
        self.game.room_mut().floor_speed_x = velocity;
        let offset = self.game.room().floor_x.wrapping_sub(velocity);
        self.game.room_mut().floor_x = offset;
        self.game.camera_mut().front_x = self.game.camera().back_x.wrapping_add(offset);
        if velocity != 0 {
            let first = MOVING_WALL_TAB1[usize::from(self.game.room().wall_size >> 1)] as u16;
            if offset < first
                && offset
                    < MOVING_WALL_TAB1[usize::from(self.room_tag_advance_gigantic_wall(slot) >> 1)]
                        as u16
            {
                self.finish_moving_wall(slot);
            }
            self.game.display_mut().pending_picture_job = MOVES_WALL;
            let displacement = offset.wrapping_neg() % ROOM_DOTS / TILE;
            self.game.display_mut().picture_target =
                self.game.room().wall_target.wrapping_sub(displacement) & COLUMN;
        }
    }

    pub fn room_tag_moving_wall_west(&mut self, slot: usize) {
        /// A column past the edge is in the next screen, unless the wall is there already.
        const PAST_EDGE: u16 = ON_FRONT | NEXT_SCREEN;
        let velocity = if self.game.room().floor_moves == 0 {
            self.room_tag_moving_wall_torches_check(slot);
            0
        } else {
            self.game.cast_mut().are_paused = 1;
            self.room_tag_moving_wall_shake_it_up(slot);
            self.moving_wall_move_a_little()
        };
        self.game.room_mut().floor_speed_x = velocity;
        let offset = self.game.room().floor_x.wrapping_add(velocity);
        self.game.room_mut().floor_x = offset;
        self.game.camera_mut().front_x = self.game.camera().back_x.wrapping_add(offset);
        if velocity != 0 {
            let first = MOVING_WALL_TAB0[usize::from(self.game.room().wall_size >> 1)];
            if offset >= first
                && offset
                    >= MOVING_WALL_TAB0[usize::from(self.room_tag_advance_gigantic_wall(slot) >> 1)]
            {
                self.finish_moving_wall(slot);
            }
            self.game.display_mut().pending_picture_job = MOVES_WALL;
            let mut target = self
                .game
                .room()
                .wall_target
                .wrapping_add(offset % ROOM_DOTS / TILE);
            if target & PAST_EDGE != 0 {
                target = (target & PAST_EDGE) ^ (SCREEN | NEXT_SCREEN);
            }
            self.game.display_mut().picture_target = target;
        }
    }

    pub(super) fn finish_moving_wall(&mut self, slot: usize) {
        self.game.sounds_mut().effect_b = noise::SECRET;
        self.game.sounds_mut().ambient = ambient::SILENCE;
        self.game.room_mut().tags[slot] = 0;
        self.game.hero_mut().is_held = 0;
        self.game.cast_mut().are_paused = 0;
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
    }

    pub fn moving_wall_move_a_little(&mut self) -> u16 {
        /// How far it moves in a turn, in parts of a dot.
        const SPEED: u16 = 0x22;
        let accumulated = u16::from(self.game.room().floor_fraction[0x1]) + SPEED;
        let [fraction, dots] = accumulated.to_le_bytes();
        self.game.room_mut().floor_fraction[0x1] = fraction;
        dots.into()
    }

    pub fn room_tag_advance_gigantic_wall(&mut self, slot: usize) -> u8 {
        /// From the lengths of other walls to those of gigantic ones.
        const GIGANTIC: u8 = 8;
        let mut index = self.game.room().wall_size;
        if self.game.room().tags[slot] < tag::PLATE_BURSTS_WALL {
            self.game.room_mut().collision = 0;
            self.game.display_mut().visible_layers = layer::WITHOUT_FRONT;
            index = index.wrapping_add(GIGANTIC);
        }
        index
    }

    pub fn room_tag_water_on(&mut self, _slot: usize) {
        if self.game.room().water_puzzle != 0 {
            self.game.sounds_mut().effect_b = noise::SECRET;
            self.game.sounds_mut().effect_a = act::WATER_RISES;
            self.game.scene_mut().step = busy::FLOODS_ROOM;
            self.game.scene_mut().substep = 0;
            at::put_low(1, &mut self.game.room_mut().floor_y);
            self.game.room_mut().tags[0x1] = 0;
            self.game.room_mut().progress |= WATER_MOVED;
            self.game.room_mut().water_puzzle = 0;
            self.game.room_mut().quadrant_to_draw = 0;
        }
    }

    /// Lets the water be seen only inside an opening, above the floor.
    fn open_water_window(&mut self) {
        let display = self.game.display_mut();
        display.scenery_window = window::INSIDE;
        display.text_window = 0;
        display.sprite_window = 0;
        display.windowed_visible_layers = layer::WITHOUT_FRONT;
        display.windowed_blend_layers = layer::FRONT;
    }

    pub fn room_tag_water_off(&mut self, _slot: usize) {
        /// The colors fade to this.
        const DARKEST: u8 = 31;
        /// The inlet is so far above and to the left of the middle.
        const INLET: u16 = 16;
        if self.game.room().water_puzzle == 0 {
            return;
        }
        self.open_water_window();
        at::put_low(1, &mut self.game.room_mut().floor_y);
        self.hooks.adjust_water_raster_window(&mut self.game);
        self.game.scene_mut().step = busy::DRAINS_POOL;
        self.game.look_mut().countdown = 0;
        self.game.look_mut().direction = 0;
        self.game.look_mut().target = DARKEST;
        self.game.display_mut().colors_changed = self.game.display().colors_changed.wrapping_add(1);
        self.game.room_mut().tags[0x1] = 0;
        self.game.room_mut().progress |= WATER_MOVED;
        self.game.room_mut().water_puzzle = 0;
        let (x, y) = (self.game.window().pool_x, self.game.window().pool_y);
        let destination = (y % ROOM_DOTS).wrapping_sub(INLET).wrapping_mul(TILE)
            | ((x % ROOM_DOTS).wrapping_sub(INLET) / TILE);
        let source = self.object_data::<{ BLOCK * BLOCK }>(tiles::WATER_INLET);
        self.draw_water_thing(usize::from(destination), &source);
        self.hooks.dungeon_prep_overlay_transfer_next(
            &mut self.game,
            0,
            destination.wrapping_mul(2),
        );
        self.game.sounds_mut().effect_b = noise::SECRET;
        self.game.sounds_mut().effect_a = act::WATER_FALLS;
        self.game.display_mut().pending_tile_edits = 1;
    }

    pub fn room_tag_water_gate(&mut self, _slot: usize) {
        /// From the corner of the gate to its middle.
        const MIDDLE: u16 = 40;
        const BLOCK_DOTS: u16 = 16;
        if self.game.room().progress & WATER_MOVED != 0 || self.game.room().water_puzzle == 0 {
            return;
        }
        self.game.scene_mut().step = busy::FLOODS_DAM;
        self.game.scene_mut().substep = 0;
        self.game.room_mut().tags[0x1] = 0;
        self.game.room_mut().progress |= WATER_MOVED;
        self.game.room_mut().water_puzzle = 0;
        at::put_low(0, &mut self.game.window_mut().pool_half_height);
        at::put_low(0, &mut self.game.window_mut().row);
        self.open_water_window();
        self.game.display_mut().blend_control = blend::LAYERS;
        self.game.display_mut().blend_mode = blend::HALF | blend::BACKDROP | blend::BACK;
        let quest = self.game.quest();
        quest.on_dam_opened(self.game.bytes_mut());
        self.room_tag_operate_water_flooring();

        let position = self.game.room().water_gate;
        let (x, y) = self.dots_of(position);
        let upper = y.wrapping_sub(self.game.room().corner_y);
        let wide = self.game.room().object_width.wrapping_mul(BLOCK_DOTS);
        self.game.window_mut().pool_x = x.wrapping_add(wide).wrapping_add(MIDDLE);
        self.game.window_mut().flood_rows = upper;
        self.game.window_mut().bottom = upper;
        self.game.window_mut().pool_y = y;
        self.game.window_mut().pool_half_width = 0;
        self.game.sounds_mut().effect_b = noise::SECRET;
        self.game.sounds_mut().effect_a = act::WATER_RISES;
    }

    pub fn room_tag_chest_fills_pits(&mut self, slot: usize, overlay: u8) {
        /// The first chest of the room is open.
        const CHEST_OPEN: u16 = CHEST_OPEN_MASKS[0];
        if self.game.room().progress & CHEST_OPEN != 0 {
            self.game.room_mut().tags[slot] = 0;
            self.start_overlay(overlay);
        }
    }

    #[must_use]
    pub fn room_tag_get_tilemap_coords(&self) -> usize {
        /// The middle of the hero's feet.
        const LEFT: u16 = 1;
        const BELOW: u16 = 14;
        usize::from(
            (self.game.hero().x.wrapping_sub(LEFT) % ROOM_DOTS / TILE)
                | (self.game.hero().y.wrapping_add(BELOW) % ROOM_DOTS / TILE * DOWN as u16)
                | if self.game.hero().layer != 0 {
                    ON_FRONT
                } else {
                    0
                },
        )
    }

    /// Which of some kinds of plates the hero stands on: four tiles of the same kind.
    fn stepped_on(&mut self, kinds: &[u8]) -> Option<u8> {
        self.game.room_mut().last_floor_tile = 0;
        if self.game.hero().is_held != 0 || self.game.hero().recoil != 0 {
            return None;
        }
        let origin = self.room_tag_get_tilemap_coords();
        for position in TWO_BY_TWO.map(|step| origin + step) {
            let pair = self.collision_attribute_pair(TileWordIndex::new(position));
            let found = kinds.iter().find(|&&kind| pair == ground::both(kind));
            if let Some(&kind) = found {
                if pair == self.collision_attribute_pair(TileWordIndex::new(position + DOWN)) {
                    self.game.room_mut().last_floor_tile = position as u16;
                    return Some(kind);
                }
                return None;
            }
        }
        None
    }

    /// The plate that the hero stands on.
    #[must_use]
    pub fn room_tag_maybe_check_shutters(&mut self) -> Option<u8> {
        self.stepped_on(&[ground::PLATE, ground::SWITCH])
    }

    /// The plate or star that the hero stands on: 1 for a star that was not used yet.
    #[must_use]
    pub fn room_tag_check_for_pressed_switch(&mut self) -> Option<u8> {
        self.stepped_on(&[ground::PLATE, ground::DARK_STAR, ground::STAR])
            .map(|kind| u8::from(kind == ground::STAR))
    }

    pub fn room_tag_star(&mut self, mut overlay: u8) {
        if self.game.room().overlay == 0 {
            self.game.room_mut().overlay = overlay;
        }
        if let Some(switch_offset) = self.room_tag_check_for_pressed_switch() {
            overlay = overlay.wrapping_add(switch_offset);
            if overlay != self.game.room().overlay {
                self.start_overlay(overlay);
                self.game.room_mut().floor_is_swapped ^= 1;
                self.hooks.dungeon_restore_star_tile_chr(&mut self.game);
            }
        }
    }

    pub fn room_tag_holes2(&mut self, slot: usize) {
        const PITS: u8 = 5;
        if self.room_tag_check_for_pressed_switch().is_some() {
            self.game.room_mut().tags[slot] = 0;
            self.start_overlay(PITS);
        }
    }

    pub fn room_tag_operate_water_flooring(&mut self) {
        /// Parts of the flood have three bytes, in the same way as a room's objects.
        const PART: usize = 3;
        const SIZES: u8 = 4;
        self.game.room_mut().read_at = 0;
        let source = self.object_data::<PATTERN>(tiles::WATER);
        for part in WATERGATE_LAYOUT.chunks(PART) {
            self.game.room_mut().object_width = 0;
            self.game.room_mut().object_height = 0;
            if part[..2] == NOWHERE.to_le_bytes() {
                break;
            }
            let width = usize::from(part[0] % SIZES + 1);
            let height = usize::from(part[1] % SIZES + 1);
            self.game.room_mut().object_width = width as u16;
            self.game.room_mut().object_height = height as u16;
            self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(PART as u16);
            let origin = xy((part[0] / SIZES).into(), (part[1] / SIZES).into());
            for row in 0..height * BLOCK {
                for column in 0..width * BLOCK {
                    let tile = source[row % 2 * BLOCK + column % BLOCK];
                    self.set_bg1(origin + xy(column, row), tile);
                }
            }
            self.game.room_mut().object_height = 0;
        }
    }

    pub(super) fn run_room_tag(&mut self, tag: u8, slot: usize) {
        /// The changes of the floor that stars make, and the one of a chest.
        const PITS: [u8; 8] = [1, 3, 6, 8, 10, 12, 14, 16];
        const STARS: [u8; PITS.len()] = [
            tag::STAR_1,
            tag::STAR_3,
            tag::STAR_6,
            tag::STAR_8,
            tag::STAR_10,
            tag::STAR_12,
            tag::STAR_14,
            tag::STAR_16,
        ];
        const OTHER_PITS: u8 = 0x12;
        match tag {
            tag::NOTHING | tag::WAS_DRAINED => {}
            tag::BEATEN_FOR_SHUTTERS..=SHUTTERS_LAST => {
                self.room_tag_part_trigger(slot, tag - tag::BEATEN_FOR_SHUTTERS);
            }
            tag::PUSHED_FOR_SHUTTERS..=PUSHED_LAST => {
                self.room_tag_part_trigger(slot, tag - tag::PUSHED_FOR_SHUTTERS);
            }
            tag::BEATEN_FOR_CHEST..=CHEST_LAST => {
                self.room_tag_part_trigger(slot, tag - tag::BEATEN_FOR_CHEST);
            }
            tag::WHOLE_ROOM_FOR_SHUTTERS | tag::WHOLE_ROOM_FOR_CHEST => {
                self.room_tag_room_trigger(slot);
            }
            tag::SWITCH_OPENS_BLOCKED_SHUTTERS => self.room_tag_room_trigger_block_door(slot),
            tag::PRIZE_OPENS_SHUTTERS => self.room_tag_prize_trigger_door_door(slot),
            tag::HELD_PLATE_OPENS_SHUTTERS => self.room_tag_switch_trigger_hold_door(slot),
            tag::PLATE_TURNS_SHUTTERS => self.room_tag_switch_trigger_toggle_door(slot),
            tag::WATER_OFF => self.room_tag_water_off(slot),
            tag::WATER_ON => self.room_tag_water_on(slot),
            tag::WATER_GATE => self.room_tag_water_gate(slot),
            tag::WALL_GOES_EAST => self.room_tag_moving_wall_east(slot),
            tag::WALL_GOES_WEST => self.room_tag_moving_wall_west(slot),
            tag::TORCHES_MOVE_WALL | tag::TORCHES_MOVE_WALL_TOO => {
                self.room_tag_moving_wall_torches_check(slot);
            }
            tag::PLATE_BURSTS_WALL => self.room_tag_switch_exploding_wall(slot),
            tag::CHEST_FILLS_PITS => self.room_tag_chest_fills_pits(slot, 0),
            tag::STAR_ONCE => self.room_tag_holes2(slot),
            tag::RULER_LEAVES_PRIZE => self.room_tag_get_heart_for_prize(slot),
            tag::BEATEN_FREES_BLOCK => self.room_tag_kill_room_block(slot),
            tag::PLATE_FOR_CHEST => self.room_tag_trigger_chest(slot),
            tag::LEVER_BURSTS_WALL => self.room_tag_pull_switch_exploding_wall(slot),
            tag::TORCHES_OPEN_SHUTTERS => self.room_tag_torch_puzzle_door(slot),
            tag::CHEST_FILLS_OTHER_PITS => self.room_tag_chest_fills_pits(slot, OTHER_PITS),
            tag::PUSHED_FOR_CHEST => self.room_tag_push_block_for_chest(slot),
            tag::BY_THE_QUEST | tag::BY_THE_QUEST_TOO => {
                self.hooks.run_scene_room_tag(&mut self.game, tag, slot);
            }
            tag::TORCHES_FOR_CHEST => self.room_tag_torch_puzzle_chest(slot),
            tag::RULER_COMES_BACK => self.room_tag_rekillable_boss(slot),
            _ => {
                let star = STARS.iter().position(|&star| star == tag);
                self.room_tag_star(PITS[star.expect("invalid dungeon room tag")]);
            }
        }
    }

    pub fn dungeon_handle_room_tags(&mut self) {
        if self.game.room().skips_tags == 0 {
            self.dungeon_detect_staircase();
            if self.hooks.misc_bug_fixes_enabled() && self.game.scene().step != 0 {
                return;
            }
            for slot in 0..2 {
                at::put_low(slot as u8, &mut self.game.work_mut().walls);
                self.run_room_tag(self.game.room().tags[slot], slot);
            }
        }
        self.game.room_mut().skips_tags = 0;
    }
}
