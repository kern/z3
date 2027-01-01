//! Reads a room and puts it together.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn dungeon_load_room(&mut self) {
        self.dungeon_load_header();
        self.game.room_mut().has_rails = 0;
        self.game.room_mut().told_of_big_key = 0;
        self.game.room_mut().front_follows_floor = self.game.room().second_collision;
        self.game.room_mut().first_tag_again = self.game.room().tags[0];
        self.game.room_mut().floor_fraction[0] = 0x30;
        self.game.room_mut().floor_fraction[0x1] = 0xff;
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
        self.game.room_mut().invisible_door = 0xffff;
        let stairs = self.game.stairs_mut();
        stairs.ends = [0; 10];
        stairs.dry_end = 0;
        stairs.dry_ladders_end = 0;
        stairs.steps_end = 0;
        stairs.steps_down_end = 0;
        let doors = self.game.doors_mut();
        doors.kinds = [0; 16];
        doors.places = [0; 16];
        doors.directions = [0; 16];
        doors.exits_end = 0;
        doors.exits = [0; 4];
        let movables = self.game.movables_mut();
        movables.torch_timers = [0; 16];
        movables.states = [0; 16];
        movables.sources = [0; 16];
        movables.places = [0; 16];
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
            .default_room_layout(usize::from(layout >> 2))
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
                    (index * 4) as u16,
                );
            }
        }
        self.game.room_mut().torches_end = self.game.room().objects_end;
        self.game.room_mut().torches_start = self.game.room().objects_end;
        let mut offset = 0usize;
        while offset != 0x120 {
            if self.hooks.dungeon_torch_data(offset / 2) == self.game.room().number {
                offset += 2;
                loop {
                    let torch = self.hooks.dungeon_torch_data(offset / 2);
                    offset += 2;
                    if torch == 0xffff {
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
                if torch == 0xffff {
                    break;
                }
            }
        }
        self.game.room_mut().read_at = 0x120;
    }

    pub(super) fn prepare_quadrant_upload(&mut self, background: usize, target_adjustment: u8) {
        let table_index = usize::from(
            (self.game.area().transition.to_le_bytes()[0] & 0x0f)
                .wrapping_add(self.game.room().quadrant_to_draw),
        );
        let mut source = background + usize::from(UPLOAD_BG_SRCS[table_index] / 2);
        let mut position = 0usize;
        loop {
            loop {
                let tile = self.tile(source);
                self.game.edits_mut().set_tile(position, tile);
                let tile = self.tile(source + 1);
                self.game.edits_mut().set_tile(position + 1, tile);
                let tile = self.tile(source + xy(0, 1));
                self.game.edits_mut().set_tile(position + 32, tile);
                let tile = self.tile(source + xy(1, 1));
                self.game.edits_mut().set_tile(position + 33, tile);
                let tile = self.tile(source + xy(0, 2));
                self.game.edits_mut().set_tile(position + 64, tile);
                let tile = self.tile(source + xy(1, 2));
                self.game.edits_mut().set_tile(position + 65, tile);
                let tile = self.tile(source + xy(0, 3));
                self.game.edits_mut().set_tile(position + 96, tile);
                let tile = self.tile(source + xy(1, 3));
                self.game.edits_mut().set_tile(position + 97, tile);
                source += 2;
                position += 2;
                if position & 0x1f == 0 {
                    break;
                }
            }
            source += 224;
            position += 128 - 32;
            if position == 0x400 {
                break;
            }
        }
        at::put_low(
            UPLOAD_BG_DSTS[table_index].wrapping_add(target_adjustment),
            &mut self.game.display_mut().picture_target,
        );
        self.game.display_mut().pending_picture_job = 1;
        self.game.display_mut().hold_updates = 1;
    }

    pub fn dungeon_prepare_next_room_quadrant_upload(&mut self) {
        self.prepare_quadrant_upload(0, 0);
        self.game.room_mut().quadrant_to_draw = self.game.room().quadrant_to_draw.wrapping_add(4);
    }

    pub fn tile_map_prep_not_water_on_tag(&mut self) {
        self.prepare_quadrant_upload(Tiles::FRONT, 0x10);
    }

    pub fn water_flood_build_one_quadrant_for_canvas(&mut self) {
        assert_ne!(self.game.room().tags[0], 25);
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
        let doors = self.hooks.dungeon_room_door_info(room);
        let end = doors
            .iter()
            .position(|&door| door == 0xffff)
            .expect("dungeon room door list terminator");
        let mut copied = [0u16; 17];
        assert!(
            end < copied.len(),
            "adjacent room {room:#x} has {end} doors"
        );
        copied[..=end].copy_from_slice(&doors[..=end]);
        let mut flags = (self.game.history().room(room) & 0xf000) | 0x0f00;
        for (index, &door) in copied[..=end].iter().enumerate() {
            self.game.edits_mut().set_strip_word(0x10 + index * 2, door);
            if door == 0xffff {
                break;
            }
            if door & 0xff00 == 0x4000 || door & 0xff00 < 0x200 {
                flags |= UPPER_BITMASKS[index];
            }
        }
        self.game.edits_mut().set_strip_word(0, flags);
    }

    pub fn dungeon_check_adjacent_rooms_for_open_doors(&mut self, start: usize, room: usize) {
        self.dungeon_load_adjacent_room_doors(room);
        for (adjacent_index, adjacent_mask) in UPPER_BITMASKS.iter().copied().enumerate().take(8) {
            let raw = self.game.edits().strip_word(0x10 + adjacent_index * 2);
            if raw == 0xffff {
                break;
            }
            let value = raw & 0xff;
            let Some(found) =
                (start..start + 6).find(|&index| value == ADJACENT_DOOR_LOOKUP[index])
            else {
                continue;
            };
            let reverse = ADJACENT_DOOR_LOOKUP2[found] as u8;
            for (door, door_mask) in UPPER_BITMASKS.iter().copied().enumerate().take(8) {
                let current = self.game.doors().places[door];
                if current as u8 != reverse {
                    continue;
                }
                let door_type = (current >> 8) as u8;
                if door_type == 0x30 {
                    break;
                }
                if door_type == 0x44 || door_type == 0x18 {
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
        self.game.room_mut().water_puzzle = 0;
        self.game.room_mut().block_on_switch = 0;
        self.game.movables_mut().was_pushed = 0;
        let submodule = self.game.scene().step;
        let (horizontal, vertical) = if submodule == 0 {
            (
                self.game.camera().back_x & !0x1ff,
                self.game.camera().back_y & !0x1ff,
            )
        } else if submodule == 21 || (6..18).contains(&submodule) {
            (
                self.game.camera().back_x.wrapping_add(0x20) & !0x1ff,
                self.game.camera().back_y.wrapping_add(0x20) & !0x1ff,
            )
        } else {
            let direction = self.game.hero().direction & 0xf;
            if direction >> 1 < 2 {
                (
                    self.game
                        .camera()
                        .back_x
                        .wrapping_add(HEADER_ADJUSTMENT[usize::from(direction >> 1)] as u16)
                        & !0x1ff,
                    self.game.camera().back_y.wrapping_add(0x20) & !0x1ff,
                )
            } else {
                (
                    self.game.camera().back_x.wrapping_add(0x20) & !0x1ff,
                    self.game
                        .camera()
                        .back_y
                        .wrapping_add(HEADER_ADJUSTMENT[usize::from(direction >> 3)] as u16)
                        & !0x1ff,
                )
            }
        };
        self.game.room_mut().corner_x = horizontal;
        self.game.room_mut().corner_y = vertical;

        let room = usize::from(self.game.room().number);
        let source = self.hooks.dungeon_room_header(room);
        assert!(source.len() >= 14);
        let header = core::array::from_fn::<_, 14, _>(|index| source[index]);
        self.game.room_mut().previous_back_layer = self.game.room().back_layer;
        self.game.room_mut().back_layer = header[0] >> 5;
        self.game.room_mut().collision = (header[0] >> 2) & 7;
        self.game.room_mut().was_dark = self.game.room().is_dark;
        self.game.room_mut().is_dark = header[0] & 1;
        let palette = DUNG_PAL_INFOS[usize::from(header[1])];
        self.game.look_mut().room_colors = palette.pal0;
        self.game.look_mut().character_colors_0 = palette.pal1;
        self.game.look_mut().character_colors_5 = palette.pal2;
        self.game.look_mut().character_colors_6 = palette.pal3;
        self.game.look_mut().more_tiles = header[2];
        self.game.look_mut().characters = header[3].wrapping_add(0x40);
        self.game.room_mut().second_collision = header[4];
        self.game.room_mut().tags[0] = header[5];
        self.game.room_mut().tags[0x1] = header[6];
        self.game.room_mut().hole_plane = header[7] & 3;
        self.game.room_mut().stairs_planes[0] = (header[7] >> 2) & 3;
        self.game.room_mut().stairs_planes[0x1] = (header[7] >> 4) & 3;
        self.game.room_mut().stairs_planes[0x2] = (header[7] >> 6) & 3;
        self.game.room_mut().stairs_planes[0x3] = header[8] & 3;
        self.game
            .room_mut()
            .destinations
            .copy_from_slice(&header[9..14]);
        self.game.room_mut().trapdoors_down = 1;
        self.game.room_mut().overlay = 0;
        self.game.room_mut().number_times_3 = (room as u16).wrapping_mul(3);

        let saved = self.game.history().room(room);
        self.game.room_mut().open_doors = saved & 0xf000;
        self.game.room_mut().open_doors_around = (saved & 0xf000) | 0x0f00;
        self.game.room_mut().progress = (saved & 0x0ff0) << 4;
        self.game.room_mut().quadrants_visited = saved & 0xf;

        let source = self.hooks.dungeon_room_door_info(room);
        let end = source
            .iter()
            .position(|&door| door == 0xffff)
            .expect("dungeon door terminator");
        let doors: Vec<u16> = source[..=end].to_vec();
        for (index, &door) in doors[..end].iter().enumerate() {
            self.game.doors_mut().places[index] = door;
        }
        self.game.doors_mut().places[end] = 0;

        if room & 0xf != 0 {
            self.dungeon_check_adjacent_rooms_for_open_doors(18, room - 1);
        }
        if (room + 1) & 0xf != 0 {
            self.dungeon_check_adjacent_rooms_for_open_doors(12, room + 1);
        }
        if room >= 16 {
            self.dungeon_check_adjacent_rooms_for_open_doors(6, room - 16);
        }
        if room + 16 < 0x140 {
            self.dungeon_check_adjacent_rooms_for_open_doors(0, room + 16);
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
        let raster = self.game.display().raster_effects;
        self.game.display_mut().raster_effects = 0;
        self.dungeon_load_room();
        at::put_low(0, &mut self.game.area_mut().transition);
        self.game.area_mut().load_step = 0;
        self.game.room_mut().quadrant_to_draw = 0;
        while self.game.room().quadrant_to_draw != 16 {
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
        self.game.camera_mut().follow_y_high = entrance.camera_y.wrapping_add(2);
        self.game.camera_mut().follow_x_low = entrance.camera_x;
        self.game.camera_mut().follow_x_high = entrance.camera_x.wrapping_add(2);
        self.game.room_mut().tile_mask = 0x1f8;
        self.game.area_mut().open_door = entrance.door_settings;
        self.game.camera_mut().targets[0] = 0;
        self.game.camera_mut().targets[1] = 0x110;
        self.game.camera_mut().targets[2] = 0;
        self.game.camera_mut().targets[3] = 0x100;
        self.game.camera_mut().bounds_y[0] = u16::from(entrance.relative_coords[0]) << 8;
        self.game.camera_mut().bounds_y[1] = u16::from(entrance.relative_coords[1]) << 8;
        self.game.camera_mut().bounds_y[2] = u16::from(entrance.relative_coords[2]) << 8 | 0x10;
        self.game.camera_mut().bounds_y[3] = u16::from(entrance.relative_coords[3]) << 8 | 0x10;
        self.game.camera_mut().bounds_x[0] = u16::from(entrance.relative_coords[4]) << 8;
        self.game.camera_mut().bounds_x[1] = u16::from(entrance.relative_coords[5]) << 8;
        self.game.camera_mut().bounds_x[2] = u16::from(entrance.relative_coords[6]) << 8;
        self.game.camera_mut().bounds_x[3] = u16::from(entrance.relative_coords[7]) << 8;
        self.game.hero_mut().facing = if starting_point || matches!(index, 0 | 0x43) {
            2
        } else {
            0
        };
        self.game.look_mut().main_tiles = entrance.blockset;
        self.game.room_mut().floor = entrance.floor;
        at::put_low(entrance.palace, &mut self.game.room_mut().dungeon);
        self.game.hero_mut().in_doorway = entrance.doorway_orientation;
        self.game.hero_mut().layer = entrance.starting_bg >> 4;
        self.game.hero_mut().collision_layer = entrance.starting_bg & 0xf;
        self.game.room_mut().is_wide = entrance.quadrant1 >> 4;
        self.game.room_mut().is_tall = entrance.quadrant1 & 0xf;
        self.game.room_mut().quadrant_x = entrance.quadrant2 >> 4;
        self.game.room_mut().quadrant_y = entrance.quadrant2 & 0xf;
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
            if self.game.room().number >= 0x100 {
                self.game.room_mut().floor = 0;
            }
        }
        self.game.hero_mut().put_sword_away();
        self.game.hero_mut().open_ways_a = 0xf;
        self.game.hero_mut().open_ways_b = 0xf;
        self.game.hero_mut().set_z_low(0xff);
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
    y * 64 + x
}
