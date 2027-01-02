//! Reads a room and puts it together.

use super::names::*;
use super::*;
use crate::words::{
    HALF_ROOM, NOWHERE, ON_GROUND, ROOM_DOTS, ROOM_TILES, TILE, drawing, faces, way,
};

/// A quarter of a room is as large as the screen.
const QUARTER_TILES: usize = 32;
/// Quarters are drawn in an order for each way to come in.
const QUARTERS: u8 = 4;
/// Doors whose state is kept. The others of a room are always open.
const DOORS_KEPT: usize = 8;
const OTHER_DOORS: u16 = 0x0f00;
/// Where the doors of a room next door are put, after which of them are open.
const NEXT_DOORS: usize = 0x10;
/// Places are found as of this far into a room.
const INTO_ROOM: u16 = 0x20;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_load_room(&mut self) {
        /// Bytes of a block that can be pushed, in the list of all.
        const BLOCK_SIZE: usize = 4;
        /// Where the list of all torches ends.
        const TORCHES_END: usize = 0x120;
        /// Parts of a dot that a floor that moves starts with.
        const FLOOR_FRACTION: [u8; 2] = [0x30, 0xff];
        /// The numbers of layouts, each with one for the quarter to start in.
        const QUARTERS_IN_LAYOUT: u8 = 4;
        self.dungeon_load_header();
        self.game.room_mut().has_rails = 0;
        self.game.room_mut().told_of_big_key = 0;
        self.game.room_mut().front_follows_floor = self.game.room().second_collision;
        self.game.room_mut().first_tag_again = self.game.room().tags[0];
        self.game.room_mut().floor_fraction = FLOOR_FRACTION;
        self.game.room_mut().floor_speed_y = 0;
        self.game.room_mut().floor_speed_x = 0;
        self.game.window_mut().stream_length = 0; // water_raster_var5 is reset on every room load.

        // Room-construction scratch state. These are individual C globals, but
        // they form dense groups.
        let room = self.game.room_mut();
        room.floor_moves = 0;
        room.floor_x = 0;
        room.floor_y = 0;
        room.objects_end = 0;
        room.torches_end = 0;
        room.star_switches_end = 0;
        room.invisible_door = 0;
        room.inner_stairs_up_north = 0;
        room.inner_stairs_down_south = 0;
        room.wet_stairs_up_north = 0;
        room.active_ladders = 0;
        room.ladders = 0;
        room.blown_wall_step = 0;
        room.blown_wall_width = 0;
        room.door = 0;
        room.torches_start = 0;
        room.wall_mark = 0;
        room.door_switch_is_down = 0;
        room.never_set = 0;
        room.chests_end = 0;
        room.big_locks_end = 0;
        room.wet_stairs = 0;
        room.wet_stairs_up_south = 0;
        for address in [at::DUNG_BLASTWALL_FLAG_X, at::DUNG_CUR_QUADRANT_UPLOAD] {
            self.game.set_u16(address, 0);
        }
        self.game.room_mut().invisible_door = NOWHERE;
        let stairs = self.game.stairs_mut();
        stairs.ends.fill(0);
        stairs.dry_end = 0;
        stairs.dry_ladders_end = 0;
        stairs.steps_end = 0;
        stairs.steps_down_end = 0;
        let doors = self.game.doors_mut();
        doors.kinds.fill(0);
        doors.places.fill(0);
        doors.directions.fill(0);
        doors.exits_end = 0;
        doors.exits.fill(0);
        let movables = self.game.movables_mut();
        movables.torch_timers.fill(0);
        movables.states.fill(0);
        movables.sources.fill(0);
        movables.places.fill(0);
        let room = self.game.room_mut();
        room.floor_toggles_end = 0;
        room.palace_toggles_end = 0;

        let room = usize::from(self.game.room().number);
        let room_layout = self.hooks.dungeon_room_layout(room).to_vec();
        self.game.room_mut().read_at = 0;
        self.room_draw_draw_floors(&room_layout);
        let old_offset = self.game.room().read_at;
        let layout = room_layout[usize::from(old_offset)];
        self.game.room_mut().layout = u16::from(layout);
        let default_layout = self
            .hooks
            .default_room_layout(usize::from(layout / QUARTERS_IN_LAYOUT))
            .to_vec();
        self.game.room_mut().read_at = 0;
        self.room_draw_draw_all_objects(&default_layout);
        self.game.room_mut().read_at = old_offset.wrapping_add(1);
        self.room_draw_draw_all_objects(&room_layout);
        self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(2);
        self.game
            .sequence_mut()
            .overwrite(&DUNGEON_DRAW_OBJECT_OFFSETS_BG2);
        self.room_draw_draw_all_objects(&room_layout);
        self.game.room_mut().read_at = self.game.room().read_at.wrapping_add(2);
        self.game
            .sequence_mut()
            .overwrite(&DUNGEON_DRAW_OBJECT_OFFSETS_BG1);
        self.room_draw_draw_all_objects(&room_layout);

        for index in 0..Lists::BLOCKS {
            // C reads the mutable memory table, which changes when a block is
            // pushed into a pit; the asset table is only its initial value.
            let block = self.game.lists().block(index);
            if block.room == self.game.room().number {
                self.hooks.dungeon_draw_pushable_block(
                    &mut self.game,
                    block.place,
                    (index * BLOCK_SIZE) as u16,
                );
            }
        }
        self.game.room_mut().torches_end = self.game.room().objects_end;
        self.game.room_mut().torches_start = self.game.room().objects_end;
        let mut offset = 0usize;
        while offset != TORCHES_END {
            if self.hooks.dungeon_torch_data(offset / 2) == self.game.room().number {
                offset += 2;
                loop {
                    let torch = self.hooks.dungeon_torch_data(offset / 2);
                    offset += 2;
                    if torch == NOWHERE {
                        break;
                    }
                    self.hooks.dungeon_draw_lightable_torch(
                        &mut self.game,
                        torch,
                        (offset - 2) as u16,
                    );
                }
                break;
            }
            offset += 2;
            loop {
                let torch = self.hooks.dungeon_torch_data(offset / 2);
                offset += 2;
                if torch == NOWHERE {
                    break;
                }
            }
        }
        self.game.room_mut().read_at = TORCHES_END as u16;
    }

    pub(super) fn prepare_quadrant_upload(&mut self, background: usize, target_adjustment: u8) {
        const ORDERS: u8 = 16;
        let table_index = usize::from(
            (self.game.area().transition.to_le_bytes()[0] % ORDERS)
                .wrapping_add(self.game.room().quadrant_to_draw),
        );
        let source = background + usize::from(UPLOAD_BG_SRCS[table_index] / 2);
        for row in 0..QUARTER_TILES {
            for column in 0..QUARTER_TILES {
                let tile = self.tile(source + xy(column, row));
                let position = row * QUARTER_TILES + column;
                self.game.edits_mut().set_tile(position, tile);
            }
        }
        at::put_low(
            UPLOAD_BG_DSTS[table_index].wrapping_add(target_adjustment),
            &mut self.game.display_mut().picture_target,
        );
        self.game.display_mut().pending_picture_job = drawing::QUARTER;
        self.game.display_mut().hold_updates = 1;
    }

    pub fn dungeon_prepare_next_room_quadrant_upload(&mut self) {
        self.prepare_quadrant_upload(0, 0);
        self.game.room_mut().quadrant_to_draw =
            self.game.room().quadrant_to_draw.wrapping_add(QUARTERS);
    }

    pub fn tile_map_prep_not_water_on_tag(&mut self) {
        /// The pictures of the front layer are so far behind those of the back one.
        const FRONT: u8 = 0x10;
        self.prepare_quadrant_upload(Tiles::FRONT, FRONT);
    }

    pub fn water_flood_build_one_quadrant_for_canvas(&mut self) {
        assert_ne!(self.game.room().tags[0], tag::WATER_ON);
        self.tile_map_prep_not_water_on_tag();
    }

    pub fn get_room_door_info(&self, room: usize) -> &[u16] {
        self.hooks.dungeon_room_door_info(room)
    }

    pub fn get_room_header_ptr(&self, room: usize) -> &[u8] {
        self.hooks.dungeon_room_header(room)
    }

    pub fn get_default_room_layout(&self, layout: usize) -> &[u8] {
        self.hooks.default_room_layout(layout)
    }

    pub fn get_dungeon_room_layout(&self, layout: usize) -> &[u8] {
        self.hooks.dungeon_room_layout(layout)
    }

    pub fn dungeon_load_adjacent_room_doors(&mut self, room: usize) {
        /// The most doors that a room has.
        const MOST: usize = 16;
        let doors = self.hooks.dungeon_room_door_info(room);
        let end = doors
            .iter()
            .position(|&door| door == NOWHERE)
            .expect("dungeon room door list terminator");
        let mut copied = [0u16; MOST + 1];
        assert!(
            end < copied.len(),
            "adjacent room {room:#x} has {end} doors"
        );
        copied[..=end].copy_from_slice(&doors[..=end]);
        let mut flags = (self.game.history().room(room) & SAVED_DOORS) | OTHER_DOORS;
        for (index, &door) in copied[..=end].iter().enumerate() {
            self.game
                .edits_mut()
                .set_strip_word(NEXT_DOORS + index * 2, door);
            if door == NOWHERE {
                break;
            }
            let [_, kind] = door.to_le_bytes();
            if kind == door::LOW || kind < door::PLAIN_IN_FRONT {
                flags |= UPPER_BITMASKS[index];
            }
        }
        self.game.edits_mut().set_strip_word(0, flags);
    }

    pub fn dungeon_check_adjacent_rooms_for_open_doors(&mut self, start: usize, room: usize) {
        self.dungeon_load_adjacent_room_doors(room);
        for (adjacent_index, adjacent_mask) in
            UPPER_BITMASKS.iter().copied().enumerate().take(DOORS_KEPT)
        {
            let raw = self
                .game
                .edits()
                .strip_word(NEXT_DOORS + adjacent_index * 2);
            if raw == NOWHERE {
                break;
            }
            let value = u16::from(raw.to_le_bytes()[0]);
            let Some(found) =
                (start..start + OUTER_DOORS).find(|&index| value == ADJACENT_DOOR_LOOKUP[index])
            else {
                continue;
            };
            let reverse = ADJACENT_DOOR_LOOKUP2[found] as u8;
            for (door, door_mask) in UPPER_BITMASKS.iter().copied().enumerate().take(DOORS_KEPT) {
                let [place, kind] = self.game.doors().places[door].to_le_bytes();
                if place != reverse {
                    continue;
                }
                if kind == door::WALL {
                    break;
                }
                if matches!(kind, door::SHUTTER | door::LOW_SHUTTER) {
                    if room != usize::from(self.game.room().previous) {
                        break;
                    }
                    self.game.room_mut().trapdoors_down = 0;
                } else if self.game.edits().strip_word(0) & adjacent_mask == 0 {
                    break;
                }
                self.game.room_mut().open_doors_around |= door_mask;
                break;
            }
        }
    }

    pub fn dungeon_load_header(&mut self) {
        /// Bytes of what is known of a room before it is loaded.
        const HEADER: usize = 14;
        /// The first byte has how the hero collides with both layers, and the back layer.
        const COLLISIONS_AT: u8 = 4;
        const COLLISIONS: u8 = 8;
        const BACK_LAYERS_AT: u8 = 32;
        /// Where a hole and stairs lead: one of so many. The third stairs are the last ones
        /// whose plane is in the same byte.
        const PLANES: u8 = 4;
        const LAST: u32 = 3;
        /// Characters indoors follow those outdoors.
        const INDOORS: u8 = 0x40;
        /// Doors are looked up by the side that the next room is on.
        const TO_THE_LEFT: usize = 3 * OUTER_DOORS;
        const TO_THE_RIGHT: usize = 2 * OUTER_DOORS;
        const ABOVE: usize = OUTER_DOORS;
        const ROOMS: usize = 0x140;
        const ACROSS: usize = ROOMS_ACROSS as usize;
        /// Numbers that the original keeps beside each other for each room.
        const KEPT: u16 = 3;
        self.game.room_mut().water_puzzle = 0;
        self.game.room_mut().block_on_switch = 0;
        self.game.movables_mut().was_pushed = 0;
        let submodule = self.game.scene().step;
        let (mut x, mut y) = (self.game.camera().back_x, self.game.camera().back_y);
        if submodule != 0 {
            let by_stairs = busy::TAKES_WIDE_STAIRS..busy::TAKES_STAIRS_NORTH;
            let on_foot = submodule != busy::WARPS && !by_stairs.contains(&submodule);
            let goes = self.game.hero().direction & way::ALL;
            let across = goes < way::DOWN;
            let next = |index: u8| HEADER_ADJUSTMENT[usize::from(index)] as u16;
            x = x.wrapping_add(if on_foot && across {
                next(goes / way::LEFT)
            } else {
                INTO_ROOM
            });
            y = y.wrapping_add(if on_foot && !across {
                next(goes / way::UP)
            } else {
                INTO_ROOM
            });
        }
        let (horizontal, vertical) = (x & ROOM_CORNER, y & ROOM_CORNER);
        self.game.room_mut().corner_x = horizontal;
        self.game.room_mut().corner_y = vertical;

        let room = usize::from(self.game.room().number);
        let source = self.hooks.dungeon_room_header(room);
        let header: [u8; HEADER] = core::array::from_fn(|index| source[index]);
        let [
            layers,
            colors,
            tiles,
            characters,
            second_collision,
            first_tag,
            second_tag,
            planes,
            last_plane,
            destinations @ ..,
        ] = header;
        let plane = |which: u32| planes / PLANES.pow(which) % PLANES;
        let room_state = self.game.room_mut();
        room_state.previous_back_layer = room_state.back_layer;
        room_state.back_layer = layers / BACK_LAYERS_AT;
        room_state.collision = layers / COLLISIONS_AT % COLLISIONS;
        room_state.was_dark = room_state.is_dark;
        room_state.is_dark = layers & 1;
        room_state.second_collision = second_collision;
        room_state.tags = [first_tag, second_tag];
        room_state.hole_plane = plane(0);
        room_state.stairs_planes = [plane(1), plane(2), plane(LAST), last_plane % PLANES];
        room_state.destinations = destinations;
        let palette = DUNG_PAL_INFOS[usize::from(colors)];
        let look = self.game.look_mut();
        look.room_colors = palette.pal0;
        look.character_colors_0 = palette.pal1;
        look.character_colors_5 = palette.pal2;
        look.character_colors_6 = palette.pal3;
        look.more_tiles = tiles;
        look.characters = characters.wrapping_add(INDOORS);
        self.game.room_mut().trapdoors_down = 1;
        self.game.room_mut().overlay = 0;
        self.game.room_mut().number_times_3 = (room as u16).wrapping_mul(KEPT);

        let saved = self.game.history().room(room);
        self.game.room_mut().open_doors = saved & SAVED_DOORS;
        self.game.room_mut().open_doors_around = (saved & SAVED_DOORS) | OTHER_DOORS;
        self.game.room_mut().progress = (saved & SAVED_PROGRESS) * PROGRESS_AT;
        self.game.room_mut().quadrants_visited = saved & SAVED_QUARTERS;

        let source = self.hooks.dungeon_room_door_info(room);
        let end = source
            .iter()
            .position(|&door| door == NOWHERE)
            .expect("dungeon door terminator");
        let doors: Vec<u16> = source[..=end].to_vec();
        for (index, &door) in doors[..end].iter().enumerate() {
            self.game.doors_mut().places[index] = door;
        }
        self.game.doors_mut().places[end] = 0;

        if !room.is_multiple_of(ACROSS) {
            self.dungeon_check_adjacent_rooms_for_open_doors(TO_THE_LEFT, room - 1);
        }
        if !(room + 1).is_multiple_of(ACROSS) {
            self.dungeon_check_adjacent_rooms_for_open_doors(TO_THE_RIGHT, room + 1);
        }
        if room >= ACROSS {
            self.dungeon_check_adjacent_rooms_for_open_doors(ABOVE, room - ACROSS);
        }
        if room + ACROSS < ROOMS {
            self.dungeon_check_adjacent_rooms_for_open_doors(0, room + ACROSS);
        }
    }

    pub fn dungeon_get_tele_msg(&self, room: usize) -> u16 {
        self.hooks.dungeon_tele_message(room)
    }

    #[must_use]
    pub fn get_dung_pal_info(index: usize) -> &'static DungPalInfo {
        &DUNG_PAL_INFOS[index]
    }

    pub fn dungeon_is_pit_that_hurts_player(&self) -> bool {
        let room = self.game.room().number;
        self.hooks
            .dungeon_pits_hurt_player()
            .iter()
            .rev()
            .any(|&candidate| candidate == room)
    }

    pub fn dungeon_load_and_draw_room(&mut self) {
        /// All quarters, for the last way to come in.
        const ALL: u8 = 4 * QUARTERS;
        let raster = self.game.display().raster_effects;
        self.game.display_mut().raster_effects = 0;
        self.dungeon_load_room();
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.area_mut().load_step = 0;
        self.game.room_mut().quadrant_to_draw = 0;
        while self.game.room().quadrant_to_draw != ALL {
            self.tile_map_prep_not_water_on_tag();
            self.hooks.dungeon_refresh_upload_tilemap(&mut self.game);
            self.dungeon_prepare_next_room_quadrant_upload();
            self.hooks.dungeon_refresh_upload_tilemap(&mut self.game);
        }
        self.game.display_mut().raster_effects = raster;
        self.game.display_mut().pending_picture_job = 0;
        self.game.area_mut().load_step = 0;
        self.game.scene_mut().substep = 0;
    }

    pub fn dungeon_load_entrance(&mut self) {
        /// The lower half of a room is seen so much lower, as the screen is less tall.
        const LOWER: u16 = 16;
        const LOWEST: u16 = HALF_ROOM + LOWER;
        /// Where the camera stops. It stops at this place or at the next two.
        const STOPS_WITHIN: u16 = 2;
        /// Ways in where the hero does not come in from below.
        const COMES_DOWN: [usize; 2] = [0, 0x43];
        /// Rooms from this one on are in caves and houses, which have no floors.
        const HOUSES: u16 = 0x100;
        /// Halves of a byte with two values.
        const HALF: u8 = 16;
        self.game.scene_mut().indoors = 1;
        if self.game.scene().continues.to_le_bytes()[0] != 0 {
            at::put_low(0, &mut self.game.scene_mut().continues);
        } else {
            self.game.returns_mut().from_room = self.game.way_back();
            self.game.area_mut().number = 0;
            self.game.area_mut().overlay = 0;
        }
        self.game.camera_mut().shake_x = 0;
        self.game.camera_mut().shake_y = 0;
        self.game.scene_mut().continues = 0;
        let starting_point = self.game.companion().left_y.to_le_bytes()[0] == 0
            && self
                .game
                .quest()
                .follower_resumes_at_starting_point(self.game.companion().kind)
            || self.game.scene().quits != 0;
        let index = if starting_point {
            usize::from(self.game.world_state().starting_point)
        } else {
            usize::from(self.game.area().entrance.to_le_bytes()[0])
        };
        let entrance = self.hooks.dungeon_entrance(starting_point, index);
        if starting_point {
            self.game.area_mut().entrance = entrance.entrance;
        }
        self.game.room_mut().number = entrance.room;
        self.game.room_mut().shown = entrance.room;
        let value = entrance.scroll_y;
        let camera = self.game.camera_mut();
        camera.front_y = value;
        camera.back_y = value;
        camera.shown_back_y = value;
        camera.shown_front_y = value;
        let value = entrance.scroll_x;
        let camera = self.game.camera_mut();
        camera.front_x = value;
        camera.back_x = value;
        camera.shown_back_x = value;
        camera.shown_front_x = value;
        if self.game.quest().has_begun(self.game.memory()) {
            self.game.hero_mut().y = entrance.player_y;
            self.game.hero_mut().x = entrance.player_x;
        }
        self.game.camera_mut().follow_y_low = entrance.camera_y;
        self.game.camera_mut().follow_y_high = entrance.camera_y.wrapping_add(STOPS_WITHIN);
        self.game.camera_mut().follow_x_low = entrance.camera_x;
        self.game.camera_mut().follow_x_high = entrance.camera_x.wrapping_add(STOPS_WITHIN);
        self.game.room_mut().tile_mask = ROOM_DOTS - TILE;
        self.game.area_mut().open_door = entrance.door_settings;
        let camera = self.game.camera_mut();
        camera.targets = [0, LOWEST, 0, HALF_ROOM];
        let edge = |halves: &[u8], index: usize| u16::from(halves[index]) * HALF_ROOM;
        let (down, across) = entrance.relative_coords.split_at(camera.bounds_y.len());
        camera.bounds_y =
            core::array::from_fn(|index| edge(down, index) | if index < 2 { 0 } else { LOWER });
        camera.bounds_x = core::array::from_fn(|index| edge(across, index));
        self.game.hero_mut().facing = if starting_point || COMES_DOWN.contains(&index) {
            faces::DOWN
        } else {
            faces::UP
        };
        self.game.look_mut().main_tiles = entrance.blockset;
        self.game.room_mut().floor = entrance.floor;
        at::put_low(entrance.palace, &mut self.game.room_mut().dungeon);
        self.game.hero_mut().in_doorway = entrance.doorway_orientation;
        self.game.hero_mut().layer = entrance.starting_bg / HALF;
        self.game.hero_mut().collision_layer = entrance.starting_bg % HALF;
        self.game.room_mut().is_wide = entrance.quadrant1 / HALF;
        self.game.room_mut().is_tall = entrance.quadrant1 % HALF;
        self.game.room_mut().quadrant_x = entrance.quadrant2 / HALF;
        self.game.room_mut().quadrant_y = entrance.quadrant2 % HALF;
        if starting_point {
            let song = self
                .game
                .quest()
                .resume_song(self.game.memory(), index, entrance.music);
            self.game.sounds_mut().next_song = song;
            self.game.scene_mut().quits = 0;
        } else {
            self.game.area_mut().changed_place = 0;
            let music = self
                .game
                .quest()
                .entrance_song(self.game.memory(), entrance.music);
            self.game.sounds_mut().next_song = music;
            if self.game.room().number >= HOUSES {
                self.game.room_mut().floor = 0;
            }
        }
        self.game.hero_mut().put_sword_away();
        self.game.hero_mut().open_ways_a = way::ALL;
        self.game.hero_mut().open_ways_b = way::ALL;
        self.game.hero_mut().set_z_low(ON_GROUND);
        self.game.hero_mut().speed_z = -1;
        self.game.lists_mut().reset(
            self.hooks.dungeon_movable_init_data(),
            self.hooks.dungeon_torch_init_data(),
            self.hooks.dungeon_torch_junk_data(),
        );
        self.game.lists_mut().forget_changes();
        self.game.history_mut().pots.fill(0);
        self.game.room_mut().barriers = 0;
        self.game.room_mut().floor_is_swapped = 0;
    }
}

pub const fn xy(x: usize, y: usize) -> usize {
    y * ROOM_TILES as usize + x
}
