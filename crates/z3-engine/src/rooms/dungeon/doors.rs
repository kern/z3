//! Doors that open, close, lock and burst.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn clear_exploding_wall_from_tile_map_clear_one_pair(
        &mut self,
        destination: usize,
        src: &[u16],
    ) {
        assert!(src.len() >= 24);
        for column in 0..2 {
            for row in 0..12 {
                self.set_tile(destination + xy(column, row), src[column * 12 + row]);
            }
        }
    }

    #[must_use]
    pub fn get_door_graphics_index(&self, door: usize, raw_door: usize) -> u8 {
        let mut door_type = self.game.doors().kinds[door] as u8 & 0xfe;
        if self.game.room().open_doors_around & UPPER_BITMASKS[raw_door] != 0 {
            door_type = DOOR_TYPE_REMAP[usize::from(door_type >> 1)];
        }
        door_type
    }

    pub fn draw_door_to_tile_map_north(&mut self, door: usize, raw_door: usize) {
        let graphics = usize::from(self.get_door_graphics_index(door, raw_door) >> 1);
        self.object_draw_door_up_4x3(usize::from(DOOR_TYPE_SRC_DATA[graphics]), door);
    }

    pub fn draw_door_to_tile_map_south(&mut self, door: usize, raw_door: usize) {
        let graphics = usize::from(self.get_door_graphics_index(door, raw_door) >> 1);
        self.object_draw_door_down_4x3(usize::from(DOOR_TYPE_SRC_DATA2[graphics]), door);
    }

    pub fn draw_door_to_tile_map_west(&mut self, door: usize, raw_door: usize) {
        let graphics = usize::from(self.get_door_graphics_index(door, raw_door) >> 1);
        self.object_draw_door_left_3x4(usize::from(DOOR_TYPE_SRC_DATA3[graphics]), door);
    }

    pub fn draw_door_to_tile_map_east(&mut self, door: usize, raw_door: usize) {
        let graphics = usize::from(self.get_door_graphics_index(door, raw_door) >> 1);
        self.object_draw_door_right_3x4(usize::from(DOOR_TYPE_SRC_DATA4[graphics]), door);
    }

    pub fn get_door_draw_data_index_north(&mut self, door: usize, raw_door: usize) {
        let door_type = self.game.doors().kinds[door] as u8 & 0xfe;
        let mut frame = self.game.room().door_counter;
        if frame == 0 || frame == 4 {
            self.draw_door_to_tile_map_north(door, raw_door);
            return;
        }
        if door_type == 36 || door_type == 38 || door_type >= 0x42 {
            frame = frame.wrapping_add(4);
        }
        if door_type == 24 || door_type == 68 {
            frame = frame.wrapping_add(2);
        }
        self.object_draw_door_up_4x3(usize::from(DOOR_ANIM_UP_SRC[usize::from(frame >> 1)]), door);
    }

    pub fn get_door_draw_data_index_south(&mut self, door: usize, raw_door: usize) {
        let door_type = self.game.doors().kinds[door] as u8 & 0xfe;
        let mut frame = self.game.room().door_counter;
        if frame == 0 || frame == 4 {
            self.draw_door_to_tile_map_south(door, raw_door);
            return;
        }
        if door_type >= 0x42 {
            frame = frame.wrapping_add(4);
        }
        if door_type == 24 || door_type == 68 {
            frame = frame.wrapping_add(2);
        }
        self.object_draw_door_down_4x3(
            usize::from(DOOR_ANIM_DOWN_SRC[usize::from(frame >> 1)]),
            door,
        );
    }

    pub fn get_door_draw_data_index_west(&mut self, door: usize, raw_door: usize) {
        let door_type = self.game.doors().kinds[door] as u8 & 0xfe;
        let mut frame = self.game.room().door_counter;
        if frame == 0 || frame == 4 {
            self.draw_door_to_tile_map_west(door, raw_door);
            return;
        }
        if door_type >= 0x42 {
            frame = frame.wrapping_add(4);
        }
        if door_type == 24 || door_type == 68 {
            frame = frame.wrapping_add(2);
        }
        self.object_draw_door_left_3x4(
            usize::from(DOOR_ANIM_LEFT_SRC[usize::from(frame >> 1)]),
            door,
        );
    }

    pub fn get_door_draw_data_index_east(&mut self, door: usize, raw_door: usize) {
        let door_type = self.game.doors().kinds[door] as u8 & 0xfe;
        let mut frame = self.game.room().door_counter;
        if frame == 0 || frame == 4 {
            self.draw_door_to_tile_map_east(door, raw_door);
            return;
        }
        if door_type >= 0x42 {
            frame = frame.wrapping_add(4);
        }
        if door_type == 24 || door_type == 68 {
            frame = frame.wrapping_add(2);
        }
        self.object_draw_door_right_3x4(
            usize::from(DOOR_ANIM_RIGHT_SRC[usize::from(frame >> 1)]),
            door,
        );
    }

    pub fn get_door_draw_data_index_north_clean_door_index(&mut self, door: usize) {
        self.get_door_draw_data_index_north(door, door);
    }

    pub fn get_door_draw_data_index_south_clean_door_index(&mut self, door: usize) {
        self.get_door_draw_data_index_south(door, door);
    }

    pub fn get_door_draw_data_index_west_clean_door_index(&mut self, door: usize) {
        self.get_door_draw_data_index_west(door, door);
    }

    pub fn get_door_draw_data_index_east_clean_door_index(&mut self, door: usize) {
        self.get_door_draw_data_index_east(door, door);
    }

    pub fn door_door_step1_north(&mut self, door: usize, mut transfer: usize) -> usize {
        let mut position = self.game.doors().places[door];
        if position & 0x1fff >= DOOR_POSITION_TO_TILEMAP_OFFS_UP[6] {
            position = position.wrapping_sub(0x500);
            if self.game.doors().kinds[door] as u8 & 0xfe >= 0x42 {
                position = position.wrapping_sub(0x300);
            }
            self.get_door_draw_data_index_south(door ^ 8, door & 7);
            transfer =
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
            self.dungeon_load_single_door_attribute(door ^ 8);
        }
        self.get_door_draw_data_index_north(door, door & 7);
        transfer
    }

    pub fn door_door_step1_south(&mut self, door: usize, mut transfer: usize) -> usize {
        let mut position = self.game.doors().places[door];
        if position & 0x1fff < DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[9] {
            position = position.wrapping_add(0x500);
            if self.game.doors().kinds[door] as u8 & 0xfe >= 0x42 {
                position = position.wrapping_add(0x300);
            }
            self.get_door_draw_data_index_north(door ^ 8, door & 7);
            transfer =
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
            self.dungeon_load_single_door_attribute(door ^ 8);
        }
        self.get_door_draw_data_index_south(door, door & 7);
        transfer
    }

    pub fn door_door_step1_west(&mut self, door: usize, mut transfer: usize) -> usize {
        let mut position = self.game.doors().places[door];
        if position & 0x7ff >= DOOR_POSITION_TO_TILEMAP_OFFS_LEFT[6] {
            position = position.wrapping_sub(16);
            if self.game.doors().kinds[door] as u8 & 0xfe >= 0x42 {
                position = position.wrapping_sub(12);
            }
            self.get_door_draw_data_index_east(door ^ 8, door & 7);
            transfer =
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
            self.dungeon_load_single_door_attribute(door ^ 8);
        }
        self.get_door_draw_data_index_west(door, door & 7);
        transfer
    }

    pub fn door_door_step1_east(&mut self, door: usize, mut transfer: usize) -> usize {
        let mut position = self.game.doors().places[door];
        if position & 0x7ff < DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[6] {
            position = position.wrapping_add(16);
            if self.game.doors().kinds[door] as u8 & 0xfe >= 0x42 {
                position = position.wrapping_add(12);
            }
            self.get_door_draw_data_index_west(door ^ 8, door & 7);
            transfer =
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
            self.dungeon_load_single_door_attribute(door ^ 8);
        }
        self.get_door_draw_data_index_east(door, door & 7);
        transfer
    }

    pub fn draw_door_opening_step1(&mut self, door: usize, transfer: usize) -> usize {
        self.game.room_mut().door = (door * 2) as u16;
        self.game.room_mut().opening_door = (door * 2) as u16;
        match self.game.doors().directions[door] & 3 {
            0 => self.door_door_step1_north(door, transfer),
            1 => self.door_door_step1_south(door, transfer),
            2 => self.door_door_step1_west(door, transfer),
            3 => self.door_door_step1_east(door, transfer),
            _ => unreachable!(),
        }
    }

    pub fn draw_shutter_door_steps(&mut self, door: usize) {
        self.game.room_mut().door = (door * 2) as u16;
        self.game.room_mut().opening_door = (door * 2) as u16;
        match self.game.doors().directions[door] & 3 {
            0 => self.get_door_draw_data_index_north_clean_door_index(door),
            1 => self.get_door_draw_data_index_south_clean_door_index(door),
            2 => self.get_door_draw_data_index_west_clean_door_index(door),
            3 => self.get_door_draw_data_index_east_clean_door_index(door),
            _ => unreachable!(),
        }
    }

    pub fn draw_eye_watch_door(&mut self, door: usize) {
        self.game.room_mut().door = (door * 2) as u16;
        self.game.room_mut().opening_door = (door * 2) as u16;
        match self.game.doors().directions[door] & 3 {
            0 => self.draw_door_to_tile_map_north(door, door),
            1 => self.draw_door_to_tile_map_south(door, door),
            2 => self.draw_door_to_tile_map_west(door, door),
            3 => self.draw_door_to_tile_map_east(door, door),
            _ => unreachable!(),
        }
    }

    pub fn dungeon_load_toggle_door_attr_other_entry(&mut self, door: usize) {
        self.dungeon_load_single_door_attribute(door);
        self.dungeon_load_single_door_tile_attribute();
    }

    pub fn draw_completely_open_door(&mut self) {
        let mut offset = self.game.stairs().end(StairKind::UpNorth);
        let mut marker = 0x3030u16.wrapping_add((offset >> 1).wrapping_mul(0x101));
        while offset != self.game.stairs().end(StairKind::UpSpiral) {
            let position = usize::from(self.game.stairs().places[usize::from(offset / 2)]);
            self.write_attr2(position + xy(1, 0), 0x5e5e);
            self.write_attr2(position + xy(1, 1), marker);
            self.write_attr2(position + xy(1, 2), 0);
            self.write_attr2(position + xy(1, 3), 0);
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(0x101);
        }
        while offset != self.game.stairs().end(StairKind::UpSpiralInFront) {
            let position = usize::from(self.game.stairs().places[usize::from(offset / 2)]);
            self.write_attr2(position + xy(1, 0), 0x5f5f);
            self.write_attr2(position + xy(1, 1), marker);
            self.write_attr2(position + xy(1, 2), 0);
            self.write_attr2(position + xy(1, 3), 0);
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(0x101);
        }
        let straight_end = self.game.stairs().end(StairKind::UpStraightSouth);
        marker = marker.wrapping_add(
            straight_end
                .wrapping_sub(offset)
                .wrapping_div(2)
                .wrapping_mul(0x101),
        );
        offset = straight_end;
        marker = (marker & 0x0707) | 0x3434;
        marker = marker.wrapping_add(
            self.game
                .stairs()
                .end(StairKind::DownSouth)
                .wrapping_sub(offset)
                .wrapping_div(2)
                .wrapping_mul(0x101),
        );
        offset = self.game.stairs().end(StairKind::DownSouth);
        while offset != self.game.stairs().end(StairKind::DownSpiral) {
            let position = usize::from(self.game.stairs().places[usize::from(offset / 2)]);
            self.write_attr2(position + xy(1, 0), 0x5e5e);
            self.write_attr2(position + xy(1, 1), marker);
            self.write_attr2(position + xy(1, 2), 0);
            self.write_attr2(position + xy(1, 3), 0);
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(0x101);
        }
        while offset != self.game.stairs().end(StairKind::DownSpiralInFront) {
            let position = usize::from(self.game.stairs().places[usize::from(offset / 2)]);
            self.write_attr2(position + xy(1, 0), 0x5f5f);
            self.write_attr2(position + xy(1, 1), marker);
            self.write_attr2(position + xy(1, 2), 0);
            self.write_attr2(position + xy(1, 3), 0);
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(0x101);
        }
    }

    pub fn dungeon_opening_locked_door_combined(&mut self, skip_animation: bool) {
        let mut counter = 2u8;
        if skip_animation {
            self.game.room_mut().door_step = 16;
        } else {
            let step = self.game.room().door_step.wrapping_add(1);
            self.game.room_mut().door_step = step;
            if step != 4 && step != 12 {
                if step != 16 {
                    return;
                }
            } else if step == 4 {
                self.game.room_mut().door_counter = u16::from(counter);
                let door = usize::from(
                    self.collision_attribute(TileWordIndex::new(usize::from(
                        self.game.room().door_position,
                    ))) & 0xf,
                );
                let transfer = self.draw_door_opening_step1(door, 0);
                let position = self.game.doors().places[door];
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
                self.game.sounds_mut().effect_b = 21;
                self.game.display_mut().pending_tile_edits = 1;
                return;
            }
        }
        let door_attribute = self.collision_attribute(TileWordIndex::new(usize::from(
            self.game.room().door_position,
        )));
        if self.game.room().door_step == 12 || skip_animation {
            let mask = UPPER_BITMASKS[usize::from(door_attribute & 7)];
            self.game.room_mut().open_doors_around |= mask;
            self.game.room_mut().open_doors |= mask;
            counter = 4;
            self.game.room_mut().door_counter = u16::from(counter);
            let door = usize::from(door_attribute & 0xf);
            let transfer = self.draw_door_opening_step1(door, 0);
            let position = self.game.doors().places[door];
            self.hooks
                .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
            self.game.sounds_mut().effect_b = 21;
            self.game.display_mut().pending_tile_edits = 1;
        }
        if self.game.room().door_step == 16 {
            let door = usize::from(door_attribute & 0xf);
            self.dungeon_load_toggle_door_attr_other_entry(door);
            if door_attribute >= 0xf0 {
                let door_type = self.game.doors().kinds[door] as u8;
                if (32..=38).contains(&door_type) {
                    self.draw_completely_open_door();
                }
            }
            self.game.scene_mut().step = 0;
        }
    }

    pub fn open_cracked_door(&mut self) {
        self.dungeon_opening_locked_door_combined(true);
    }

    pub fn operate_shutter_doors(&mut self) {
        let mut transfer = 0usize;
        let mut frame = 2u8;
        let step = self.game.room().door_step.wrapping_add(1);
        self.game.room_mut().door_step = step;
        if step != 4 {
            frame = if self.game.room().trapdoors_down != 0 {
                0
            } else {
                4
            };
            if step != 8 {
                if step as u8 != 0x10 {
                    return;
                }
                self.game.scene_mut().step = 0;
                self.game.display_mut().pending_tile_edits = 0;
                return;
            }
        }
        self.game.room_mut().door_counter = u16::from(frame);
        let mut current = 0u16;
        while current != 0x18 {
            self.game.room_mut().door_position = current;
            let door = usize::from(current >> 1);
            let door_type = self.game.doors().kinds[door] as u8 & 0xfe;
            if door_type == 68 || door_type == 24 {
                let mask = UPPER_BITMASKS[door];
                let down = self.game.room().trapdoors_down != 0;
                let opened = self.game.room().open_doors_around & mask != 0;
                if down == opened {
                    if step == 8 {
                        self.game.sounds_mut().effect_b = if down { 22 } else { 21 };
                        self.game.room_mut().open_doors_around ^= mask;
                    }
                    self.draw_shutter_door_steps(door);
                    let position = self.game.doors().places[door];
                    transfer = self.hooks.dungeon_prep_overlay_transfer_next(
                        &mut self.game,
                        transfer,
                        position,
                    );
                    if step == 8 {
                        self.dungeon_load_toggle_door_attr_other_entry(door);
                    }
                }
            }
            current = current.wrapping_add(2);
        }
        self.game.room_mut().door_position = current.wrapping_sub(2);
        if transfer != 0 {
            self.game.display_mut().hold_updates = 1;
            self.game.display_mut().pending_tile_edits = 1;
            if step as u8 != 0x10 {
                return;
            }
        }
        self.game.scene_mut().step = 0;
        self.game.display_mut().pending_tile_edits = 0;
    }

    pub fn door_blast_wall_exploding_draw(&mut self, destination: usize) {
        let source = self.object_data::<49>(0x31ea);
        self.clear_exploding_wall_from_tile_map_clear_one_pair(destination, &source[..24]);
        let mut column = destination + 2;
        let mut remaining = self.game.room().blown_wall_step.wrapping_sub(1);
        while remaining != 0 {
            for row in 0..12 {
                self.set_bg2(column + xy(0, row), source[24]);
            }
            column += 1;
            remaining = remaining.wrapping_sub(1);
        }
        self.clear_exploding_wall_from_tile_map_clear_one_pair(column, &source[25..]);
    }

    pub fn dungeon_clear_away_exploding_wall(&mut self) {
        self.game.hero_mut().is_held = 6;
        self.game.cast_mut().are_paused = 6;
        if self.game.shared::<WallBlast>().frames[0] != 6 {
            return;
        }
        self.game.room_mut().load_mark = 0;
        at::put_low(0, &mut self.game.work_mut().slopes);
        self.game.room_mut().door_step = 0;
        let door_x2 = self.game.room().blown_wall_width;
        self.game.room_mut().door = door_x2;
        let door = usize::from(door_x2 >> 1);
        let address = self.game.doors().places[door].wrapping_sub(2);
        self.game.doors_mut().places[door] = address;
        let destination = usize::from(address >> 1);
        self.door_blast_wall_exploding_draw(destination);
        self.clear_and_stripe_exploding_wall(destination as u16);
        self.game.set_u16(at::HOLD_SCREEN_UPDATES, 0xffff);
        let width = self.game.room().blown_wall_step.wrapping_add(2);
        self.game.room_mut().blown_wall_step = width;
        if width == 21 {
            let mask = UPPER_BITMASKS[door];
            self.game.room_mut().open_doors_around |= mask;
            self.game.room_mut().open_doors |= mask;
            if self.game.doors().directions[door] & 2 != 0 {
                self.game.room_mut().blown_wall_x = 1;
                self.game.room_mut().is_wide = 2;
            } else {
                self.game.room_mut().blown_wall_y = 1;
                self.game.room_mut().is_tall = 2;
            }
            let (is_wide, is_tall) = (self.game.room().is_wide, self.game.room().is_tall);
            let checkpoint = &mut self.game.returns_mut().checkpoint;
            (checkpoint.is_wide, checkpoint.is_tall) = (is_wide, is_tall);
            self.door_load_blast_wall_attr(door);
            self.game.room_mut().blown_wall_step = 0;
            self.game.room_mut().blown_wall_width = 0;
            self.dungeon_flag_room_data_quadrants();
            self.game.hero_mut().is_held = 0;
            self.game.cast_mut().are_paused = 0;
        }
        self.game.display_mut().pending_tile_edits = 3;
    }

    pub fn change_door_to_switch(&mut self) {
        assert_eq!(self.game.room().never_set, 0);
    }

    pub(super) fn open_key_door(&mut self, door: usize, position: u16) {
        self.game.room_mut().door_step = 0;
        self.game.room_mut().door_position = position;
        self.game.scene_mut().step = 4;
        self.game.sounds_mut().effect_b =
            20 | [0, 0, 0x80, 0x40][usize::from(self.game.doors().directions[door] & 3)];
    }

    pub fn bomb_check_for_destructibles(&mut self, x: u16, y: u16, debris: u8) {
        if self.game.scene().module != 7 {
            self.hooks.overworld_bomb_tiles_32x32(&mut self.game, x, y);
            return;
        }
        // At the top of a room this looks just before the start of the map.
        let mut position = i32::from((y & 0x1f8) << 3 | (x & 0x1f8) >> 3) - 0x82;
        for _ in 0..3 {
            for probe in 0..3 {
                let attribute = DungeonAttributes::read_near(&self.game, position);
                if attribute == 0x62 {
                    if let Some(bombed) =
                        self.game.quest().bombed_floor_flag(self.game.room().number)
                    {
                        self.game.room_mut().progress |= bombed;
                    }
                    let mut point = (0, 0);
                    self.draw_lightened_hole(0, 0, &mut point);
                    self.game.sounds_mut().effect_b = 0x1b;
                    return;
                }
                if attribute & 0xf0 == 0xf0 {
                    let door = usize::from(attribute & 0xf);
                    let kind = self.game.doors().kinds[door] as u8 & 0xfe;
                    if !matches!(kind, 0x28 | 0x2a | 0x2e) {
                        return;
                    }
                    self.game.room_mut().door_position = position as u16;
                    let address = self.game.doors().places[door];
                    let debris = usize::from(debris);
                    self.game.doors_mut().debris_x[debris] =
                        ((address & 0x7e) << 2).wrapping_add(self.game.room().corner_x);
                    self.game.doors_mut().debris_y[debris] =
                        ((address & 0x1f80) >> 4).wrapping_add(self.game.room().corner_y);
                    self.game.doors_mut().debris_directions[debris] =
                        self.game.doors().directions[door] as u8 & 3;
                    self.game.sounds_mut().effect_b = 0x1b;
                    self.game.scene_mut().step = 9;
                    return;
                }
                if probe != 2 {
                    position += 2;
                }
            }
            position += 0x7c;
        }
    }

    pub fn clear_and_stripe_exploding_wall(&mut self, mut destination: u16) {
        let mut mode = 0x80u16;
        let mut second_segment = false;
        let mut columns = self.game.room().blown_wall_step.wrapping_add(3);
        let mut table_index = 0u16;
        if (columns.wrapping_sub(8) as i16) >= 0 {
            table_index = columns.wrapping_sub(6);
            second_segment = true;
            columns = 3;
        }
        let door = usize::from(self.game.room().door >> 1);
        if self.game.doors().directions[door] & 2 == 0 {
            mode = mode.wrapping_add(1);
        }

        let mut upload = 0;
        loop {
            for _ in 0..columns {
                let tiles: [u16; 12] = core::array::from_fn(|row| {
                    self.bg2_tile(TileWordIndex::new(usize::from(destination) + xy(0, row)))
                });
                let place = Self::dungeon_map_canvas_addr_no_swap(destination);
                let edits = self.game.edits_mut();
                edits.set_strip_word(upload, place);
                edits.set_strip_word(upload + 2, mode | 0xa00);
                for (row, &tile) in tiles[..5].iter().enumerate() {
                    edits.set_strip_word(upload + 4 + row * 2, tile);
                }
                edits.set_strip_word(upload + 14, place.wrapping_add(0x4a0));
                edits.set_strip_word(upload + 16, mode | 0xe00);
                for (row, &tile) in tiles[5..].iter().enumerate() {
                    edits.set_strip_word(upload + 18 + row * 2, tile);
                }
                destination = destination.wrapping_add(1);
                upload += 32;
            }
            if !second_segment {
                break;
            }
            second_segment = false;
            let index = usize::from(table_index >> 1) + if mode & 1 != 0 { 0 } else { 8 } - 1;
            destination = destination.wrapping_add(BLAST_WALL_TAB2[index] >> 1);
            columns = 3;
        }
        self.game.edits_mut().set_strip_word(upload, 0xffff);
    }
}
