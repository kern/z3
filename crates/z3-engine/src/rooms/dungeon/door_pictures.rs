//! Draws the doors of a room.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn room_draw_make_door_parts_high_priority_y(&mut self, destination: usize) {
        for row in 0..7 {
            for column in 0..4 {
                self.raise_tile(destination + xy(column, row));
            }
        }
    }

    pub fn room_draw_make_door_parts_high_priority_x(&mut self, destination: usize) {
        for column in 0..5 {
            for row in 0..4 {
                self.raise_tile(destination + xy(column, row));
            }
        }
    }

    pub fn room_draw_make_door_high_priority_north(&mut self, mut destination: u16) {
        let original = destination;
        destination &= 0xf07f >> 1;
        loop {
            for column in 0..4 {
                self.raise_tile(usize::from(destination) + column);
            }
            destination = destination.wrapping_add(64);
            if destination == original {
                break;
            }
        }
    }

    pub fn room_draw_make_door_high_priority_south(&mut self, mut destination: u16) {
        loop {
            for column in 0..4 {
                self.raise_tile(usize::from(destination) + column);
            }
            destination = destination.wrapping_add(64);
            if destination & 0x7c0 == 0 {
                break;
            }
        }
    }

    pub fn room_draw_make_door_high_priority_west(&mut self, mut destination: u16) {
        let original = destination;
        destination &= 0xffe0;
        loop {
            for row in 0..4 {
                self.raise_tile(usize::from(destination) + xy(0, row));
            }
            destination = destination.wrapping_add(1);
            if destination == original {
                break;
            }
        }
    }

    pub fn room_draw_make_door_high_priority_east(&mut self, mut destination: u16) {
        loop {
            for row in 0..4 {
                self.raise_tile(usize::from(destination) + xy(0, row));
            }
            destination = destination.wrapping_add(1);
            if destination & 0x1f == 0 {
                break;
            }
        }
    }

    pub fn door_up_entrance_door(&self, _destination: u16) {
        panic!("Door_Up_EntranceDoor is intentionally unimplemented in the original");
    }

    pub fn door_down_entrance_door(&self, _destination: u16) {
        panic!("Door_Down_EntranceDoor is intentionally unimplemented in the original");
    }

    pub fn door_left_entrance_door(&self, _destination: u16) {
        panic!("Door_Left_EntranceDoor is intentionally unimplemented in the original");
    }

    pub fn door_right_entrance_door(&self, _destination: u16) {
        panic!("Door_Right_EntranceDoor is intentionally unimplemented in the original");
    }

    pub fn door_draw_helper4(&mut self, door_type: u8, destination: u16) {
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(1, door_type, destination);
        if final_type & 0x100 != 0 {
            return;
        }
        let new_type = if final_type == 0x1e || final_type == 0x36 {
            Some(0)
        } else if final_type == 0x38 {
            Some(24)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA2[usize::from(final_type >> 1)],
        ));
        let destination = self.dsto_ptr(destination);
        for column in 0..4 {
            for row in 0..3 {
                self.set_tile(destination + xy(column, row + 1), source[column * 3 + row]);
            }
        }
    }

    pub fn room_draw_check_if_lower_layer_doors_y(&mut self, door_type: u8, destination: u16) {
        if door_type == 2 {
            self.room_draw_make_door_parts_high_priority_y(usize::from(destination) + xy(0, 4));
            self.door_draw_helper4(door_type, destination);
        } else if door_type == 8 {
            self.door_draw_helper4(door_type, destination);
            self.door_prioritize_cur_door();
        } else {
            self.door_draw_helper4(door_type, destination);
        }
    }

    pub fn room_draw_one_sided_shutters_east(&mut self, door_type: u8, destination: u16) {
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(3, door_type, destination);
        if final_type & 0x100 != 0 {
            return;
        }
        let new_type = if final_type == 0x36 {
            Some(0)
        } else if final_type == 0x38 {
            Some(24)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA4[usize::from(final_type >> 1)],
        ));
        let destination = self.dsto_ptr(destination) + 1;
        for column in 0..3 {
            for row in 0..4 {
                self.set_tile(destination + xy(column, row), source[column * 4 + row]);
            }
        }
    }

    pub fn room_draw_normal_ranged_doors_east(&mut self, door_type: u8, destination: u16) {
        if door_type == 2 {
            self.room_draw_make_door_parts_high_priority_x(usize::from(destination) + xy(4, 0));
        }
        self.room_draw_one_sided_shutters_east(door_type, destination);
        if door_type == 8 {
            self.door_prioritize_cur_door();
        }
    }

    pub fn room_draw_one_sided_lower_shutters_east(&mut self, door_type: u8, destination: u16) {
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(3, door_type, destination);
        let new_type = if final_type == 72 {
            Some(64)
        } else if final_type == 74 {
            Some(68)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA4[usize::from(final_type >> 1)],
        ));
        for column in 0..2 {
            for row in 0..4 {
                self.set_bg1(
                    usize::from(destination) + xy(column + 1, row),
                    source[column * 4 + row],
                );
            }
        }
        for row in 0..4 {
            self.set_bg2(usize::from(destination) + xy(3, row), source[8 + row]);
        }
        self.room_draw_make_door_high_priority_east(destination.wrapping_add(4));
        self.door_prioritize_cur_door();
    }

    pub fn room_draw_door_east(&mut self, door_type: u8, position: usize) {
        let destination = DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[position] / 2;
        match door_type {
            22 => self.room_draw_mark_layer_toggle_door(destination.wrapping_add(68)),
            6 => self.door_right_entrance_door(destination),
            20 => self.room_draw_mark_dungeon_toggle_door(destination.wrapping_add(68)),
            0..=63 => self.room_draw_normal_ranged_doors_east(door_type, destination),
            _ => self.room_draw_one_sided_lower_shutters_east(door_type, destination),
        }
    }

    pub fn room_draw_normal_ranged_doors_west(
        &mut self,
        door_type: u8,
        destination: u16,
        position: usize,
    ) {
        if position >= 6 {
            let saved_index = self.game.room().door;
            self.game.room_mut().door = saved_index | 0x10;
            self.room_draw_normal_ranged_doors_east(
                door_type,
                DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[position - 6] / 2,
            );
            self.game.room_mut().door = saved_index;
        }
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(2, door_type, destination);
        if final_type & 0x100 != 0 {
            return;
        }
        let new_type = if final_type == 0x36 {
            Some(24)
        } else if final_type == 0x38 {
            Some(0)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA3[usize::from(final_type >> 1)],
        ));
        let destination = self.dsto_ptr(destination);
        for column in 0..3 {
            for row in 0..4 {
                self.set_tile(destination + xy(column, row), source[column * 4 + row]);
            }
        }
    }

    pub fn room_draw_high_range_door_west(
        &mut self,
        door_type: u8,
        destination: u16,
        position: usize,
    ) {
        if position >= 6 {
            let saved_index = self.game.room().door;
            self.game.room_mut().door = saved_index | 0x10;
            self.room_draw_one_sided_lower_shutters_east(
                door_type,
                DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[position - 6] / 2,
            );
            self.game.room_mut().door = saved_index;
        }
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(2, door_type, destination);
        let new_type = if final_type == 72 {
            Some(68)
        } else if final_type == 74 {
            Some(64)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA3[usize::from(final_type >> 1)],
        ));
        for (row, &tile) in source[..4].iter().enumerate() {
            self.set_bg2(usize::from(destination) + xy(0, row), tile);
        }
        for column in 1..3 {
            for row in 0..4 {
                self.set_bg1(
                    usize::from(destination) + xy(column, row),
                    source[column * 4 + row],
                );
            }
        }
        self.room_draw_make_door_high_priority_west(destination);
        self.door_prioritize_cur_door();
    }

    pub fn room_draw_door_west(&mut self, door_type: u8, position: usize) {
        let destination = DOOR_POSITION_TO_TILEMAP_OFFS_LEFT[position] / 2;
        match door_type {
            22 => self.room_draw_mark_layer_toggle_door(destination.wrapping_add(62)),
            6 => self.door_left_entrance_door(destination),
            20 => self.room_draw_mark_dungeon_toggle_door(destination.wrapping_add(62)),
            2 => {
                self.room_draw_make_door_parts_high_priority_x(usize::from(destination & !0x1f));
                self.room_draw_normal_ranged_doors_west(door_type, destination, position);
            }
            8 => {
                self.room_draw_normal_ranged_doors_west(door_type, destination, position);
                self.door_prioritize_cur_door();
            }
            0..=63 => {
                self.room_draw_normal_ranged_doors_west(door_type, destination, position);
            }
            _ => self.room_draw_high_range_door_west(door_type, destination, position),
        }
    }

    pub fn room_draw_one_sided_shutters_north(&mut self, door_type: u8, destination: u16) {
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(0, door_type, destination);
        if final_type & 0x100 != 0 {
            return;
        }
        let new_type = if final_type == 0x36 {
            Some(24)
        } else if final_type == 0x38 {
            Some(0)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA[usize::from(final_type >> 1)],
        ));
        let destination = self.dsto_ptr(destination);
        for column in 0..4 {
            for row in 0..3 {
                self.set_tile(destination + xy(column, row), source[column * 3 + row]);
            }
        }
    }

    pub fn room_draw_normal_ranged_doors_north(
        &mut self,
        door_type: u8,
        destination: u16,
        position: usize,
    ) {
        if position >= 6 {
            let saved_index = self.game.room().door;
            self.game.room_mut().door = saved_index | 0x10;
            self.room_draw_check_if_lower_layer_doors_y(
                door_type,
                DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[position - 6] / 2,
            );
            self.game.room_mut().door = saved_index;
        }
        self.room_draw_one_sided_shutters_north(door_type, destination);
    }

    pub fn room_draw_one_sided_lower_shutters_south(&mut self, door_type: u8, destination: u16) {
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(1, door_type, destination);
        let new_type = if final_type == 72 {
            Some(68)
        } else if final_type == 74 {
            Some(64)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA2[usize::from(final_type >> 1)],
        ));
        for column in 0..4 {
            self.set_bg1(usize::from(destination) + xy(column, 1), source[column * 3]);
            self.set_bg1(
                usize::from(destination) + xy(column, 2),
                source[column * 3 + 1],
            );
            self.set_bg2(
                usize::from(destination) + xy(column, 3),
                source[column * 3 + 2],
            );
        }
        self.room_draw_make_door_high_priority_south(destination.wrapping_add(256));
        self.door_prioritize_cur_door();
    }

    pub fn room_draw_high_range_door_north(
        &mut self,
        door_type: u8,
        destination: u16,
        position: usize,
    ) {
        if position >= 6 && door_type != 70 {
            let saved_index = self.game.room().door;
            self.game.room_mut().door = saved_index | 0x10;
            self.room_draw_one_sided_lower_shutters_south(
                door_type,
                DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[position - 6] / 2,
            );
            self.game.room_mut().door = saved_index;
        }
        let mut final_type =
            self.room_draw_flag_doors_and_get_final_type(0, door_type, destination);
        let new_type = if final_type == 72 {
            Some(64)
        } else if final_type == 74 {
            Some(68)
        } else {
            None
        };
        if let Some(new_type) = new_type {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | new_type;
            final_type = new_type;
        }
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA[usize::from(final_type >> 1)],
        ));
        for column in 0..4 {
            self.set_bg2(usize::from(destination) + xy(column, 0), source[column * 3]);
            self.set_bg1(
                usize::from(destination) + xy(column, 1),
                source[column * 3 + 1],
            );
            self.set_bg1(
                usize::from(destination) + xy(column, 2),
                source[column * 3 + 2],
            );
        }
        if door_type != 70 {
            self.room_draw_make_door_high_priority_north(destination);
        }
        self.door_prioritize_cur_door();
    }

    pub fn room_draw_north_curtain_door(&mut self, destination: u16) {
        let final_type = self.room_draw_flag_doors_and_get_final_type(0, 50, destination);
        let source_offset = if final_type & 0x100 != 0 {
            0x78a
        } else {
            DOOR_TYPE_SRC_DATA[usize::from(final_type >> 1)]
        };
        let source = self.object_data::<16>(usize::from(source_offset));
        let destination = self.dsto_ptr(destination);
        self.room_draw_4x4(&source, destination);
    }

    pub fn door_up_stair_mask_locked(&mut self, door_type: u8, destination: u16) {
        let slot = usize::from(self.game.room().door >> 1);
        self.game.doors_mut().directions[slot] = 0;
        self.game.doors_mut().places[slot] = destination.wrapping_mul(2);
        self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | u16::from(door_type);
        if self.game.room().open_doors_around & UPPER_BITMASKS[slot & 7] != 0 {
            self.game.room_mut().door = self.game.room().door.wrapping_add(2);
            return;
        }
        if door_type < 36 {
            self.room_draw_one_sided_shutters_north(door_type, destination);
            return;
        }
        let final_type = self.room_draw_flag_doors_and_get_final_type(0, door_type, destination);
        let source = self.object_data::<12>(usize::from(
            DOOR_TYPE_SRC_DATA[usize::from(final_type >> 1)],
        ));
        for column in 0..4 {
            for row in 0..3 {
                self.set_bg1(
                    usize::from(destination) + xy(column, row),
                    source[column * 3 + row],
                );
            }
        }
        self.door_prioritize_cur_door();
    }

    pub fn room_draw_exploding_wall_segment(&mut self, source: &[u16], destination: u16) {
        assert!(source.len() >= 25);
        let first = self.dsto_ptr(destination);
        self.room_draw_exploding_wall_column(&source[..12], first);
        let middle = destination.wrapping_add(2);
        for column in 0..18 {
            for row in 0..6 {
                self.set_bg2(usize::from(middle) + xy(column, row), source[12]);
            }
        }
        let last = self.dsto_ptr(middle.wrapping_add(18));
        self.room_draw_exploding_wall_column(&source[13..25], last);
    }

    pub fn room_draw_door_exploding_wall(&mut self, position: usize) {
        let destination = DOOR_BLAST_WALL_UP_DSTS[position] / 2;
        let slot = usize::from(self.game.room().door >> 1);
        self.game.doors_mut().places[slot] = destination.wrapping_add(10).wrapping_mul(2);
        self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | 48;
        if self.game.room().open_doors_around & UPPER_BITMASKS[slot & 7] == 0 {
            self.game.doors_mut().directions[slot] = 0;
            self.game.room_mut().door = self.game.room().door.wrapping_add(2);
            return;
        }
        let tag_slot = usize::from(
            self.game.room().tags[0] != 0x20
                && self.game.room().tags[0] != 0x25
                && self.game.room().tags[0] != 0x28,
        );
        self.game.room_mut().tags[tag_slot] = 0;
        self.game.room_mut().is_tall = 2;
        self.game.room_mut().blown_wall_y = 1;
        let upper = self.object_data::<25>(usize::from(DOOR_TYPE_SRC_DATA2[42]));
        self.room_draw_exploding_wall_segment(&upper, destination);
        self.game.room_mut().door = self.game.room().door.wrapping_add(2);
        self.game.room_mut().is_tall_anyway |= 2;
        let lower = self.object_data::<25>(usize::from(DOOR_TYPE_SRC_DATA[42]));
        self.room_draw_exploding_wall_segment(&lower, destination.wrapping_add(384));
    }

    pub fn room_draw_door_north(&mut self, door_type: u8, position: usize) {
        let destination = DOOR_POSITION_TO_TILEMAP_OFFS_UP[position] / 2;
        match door_type {
            48 => self.room_draw_door_exploding_wall(position),
            22 => self.room_draw_mark_layer_toggle_door(destination.wrapping_sub(0x7f)),
            50 => self.room_draw_north_curtain_door(destination),
            6 => self.door_up_entrance_door(destination),
            20 => self.room_draw_mark_dungeon_toggle_door(destination.wrapping_sub(0x7f)),
            2 => {
                self.room_draw_make_door_parts_high_priority_y(usize::from(destination & 0x783f));
                self.room_draw_normal_ranged_doors_north(door_type, destination, position);
            }
            18 => {
                let count = self.game.doors().exits_end;
                self.game.doors_mut().exits[usize::from(count / 2)] = destination.wrapping_mul(2);
                self.game.doors_mut().exits_end = count.wrapping_add(2);
            }
            8 => {
                self.room_draw_normal_ranged_doors_north(door_type, destination, position);
                self.door_prioritize_cur_door();
            }
            32..=38 => self.door_up_stair_mask_locked(door_type, destination),
            64.. => self.room_draw_high_range_door_north(door_type, destination, position),
            _ => self.room_draw_normal_ranged_doors_north(door_type, destination, position),
        }
    }

    pub fn room_draw_door_south(&mut self, door_type: u8, position: usize) {
        let mut destination = DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[position] / 2;
        match door_type {
            22 => self.room_draw_mark_layer_toggle_door(destination.wrapping_add(257)),
            6 => self.door_down_entrance_door(destination),
            20 => self.room_draw_mark_dungeon_toggle_door(destination.wrapping_add(257)),
            18 => {
                let count = self.game.doors().exits_end;
                self.game.doors_mut().exits[usize::from(count / 2)] = destination.wrapping_mul(2);
                self.game.doors_mut().exits_end = count.wrapping_add(2);
            }
            64.. => self.room_draw_one_sided_lower_shutters_south(door_type, destination),
            10 => {
                self.room_draw_flag_doors_and_get_final_type(1, door_type, destination);
                let source = self.object_data::<80>(0x2656);
                self.room_draw_some_big_decors(
                    10,
                    &source,
                    usize::from(destination.wrapping_sub(259)),
                );
            }
            12 => {
                destination |= 0x1000;
                self.room_draw_flag_doors_and_get_final_type(1, door_type, destination);
                let source = self.object_data::<80>(0x2656);
                destination = destination.wrapping_sub(259);
                self.room_draw_some_big_decors(10, &source, usize::from(destination));
                destination = destination.wrapping_sub(0x1000).wrapping_add(448);
                for column in 0..10 {
                    let tile = self.bg1_tile(TileWordIndex::new(usize::from(destination) + column));
                    self.set_bg2(usize::from(destination) + column, tile | 0x2000);
                }
            }
            14 | 16 => {
                if door_type == 16 {
                    self.room_draw_make_door_parts_high_priority_y(usize::from(destination) + 256);
                }
                self.room_draw_flag_doors_and_get_final_type(1, door_type, destination);
                let source = self.object_data::<16>(0x26f6);
                let pointer = self.dsto_ptr(destination);
                self.room_draw_4x4(&source, pointer);
            }
            4 => {
                let mut original = destination;
                destination |= 0x1000;
                self.room_draw_make_door_parts_high_priority_y(usize::from(destination) + 256);
                self.room_draw_flag_doors_and_get_final_type(1, door_type, destination);
                let source = self.object_data::<16>(0x26f6);
                let pointer = self.dsto_ptr(destination);
                self.room_draw_4x4(&source, pointer);
                for _ in 0..4 {
                    let position = usize::from(original) + xy(0, 3);
                    self.set_bg2(
                        position,
                        self.bg1_tile(TileWordIndex::new(position)) | 0x2000,
                    );
                    original = original.wrapping_add(1);
                }
            }
            _ => self.room_draw_check_if_lower_layer_doors_y(door_type, destination),
        }
    }

    pub fn room_data_draw_object_door(&mut self, descriptor: u16) {
        let door_type = (descriptor >> 8) as u8;
        let position = usize::from((descriptor >> 4) & 0xf);
        match descriptor & 3 {
            0 => self.room_draw_door_north(door_type, position),
            1 => self.room_draw_door_south(door_type, position),
            2 => self.room_draw_door_west(door_type, position),
            3 => self.room_draw_door_east(door_type, position),
            _ => unreachable!(),
        }
    }

    pub fn object_draw_door_left_3x4(&mut self, source_byte_offset: usize, door: usize) {
        let source = self.object_data::<12>(source_byte_offset);
        let destination = usize::from(self.game.doors().places[door]) / 2;
        for column in 0..3 {
            for row in 0..4 {
                self.set_bg2(destination + xy(column, row), source[column * 4 + row]);
            }
        }
    }

    pub fn object_draw_door_right_3x4(&mut self, source_byte_offset: usize, door: usize) {
        let source = self.object_data::<12>(source_byte_offset);
        let destination = usize::from(self.game.doors().places[door]) / 2;
        for column in 0..3 {
            for row in 0..4 {
                self.set_bg2(destination + xy(column + 1, row), source[column * 4 + row]);
            }
        }
    }

    pub fn object_draw_door_up_4x3(&mut self, source_byte_offset: usize, door: usize) {
        let source = self.object_data::<12>(source_byte_offset);
        let destination = usize::from(self.game.doors().places[door]) / 2;
        for column in 0..4 {
            for row in 0..3 {
                self.set_bg2(destination + xy(column, row), source[column * 3 + row]);
            }
        }
    }

    pub fn object_draw_door_down_4x3(&mut self, source_byte_offset: usize, door: usize) {
        let source = self.object_data::<12>(source_byte_offset);
        let destination = usize::from(self.game.doors().places[door]) / 2;
        for column in 0..4 {
            for row in 0..3 {
                self.set_bg2(destination + xy(column, row + 1), source[column * 3 + row]);
            }
        }
    }

    pub fn room_draw_exploding_wall_column(&mut self, src: &[u16], destination: usize) {
        assert!(src.len() >= 12);
        for row in 0..6 {
            self.set_tile(destination + xy(0, row), src[row]);
            self.set_tile(destination + xy(1, row), src[row + 6]);
        }
    }

    pub fn door_prioritize_cur_door(&mut self) {
        let index = usize::from(self.game.room().door >> 1) - 1;
        self.game.doors_mut().places[index] = self.game.doors().places[index] | 0x2000;
    }

    pub fn room_draw_mark_dungeon_toggle_door(&mut self, destination: u16) {
        let count = self.game.room().palace_toggles_end;
        self.game.room_mut().palace_toggles[usize::from(count / 2)] = destination;
        self.game.room_mut().palace_toggles_end = count.wrapping_add(2);
    }

    pub fn room_draw_mark_layer_toggle_door(&mut self, destination: u16) {
        let count = self.game.room().floor_toggles_end;
        self.game.room_mut().floor_toggles[usize::from(count / 2)] = destination;
        self.game.room_mut().floor_toggles_end = count.wrapping_add(2);
    }

    pub fn room_draw_flag_doors_and_get_final_type(
        &mut self,
        direction: u8,
        door_type: u8,
        destination: u16,
    ) -> u16 {
        let slot = usize::from(self.game.room().door >> 1);
        self.game.doors_mut().directions[slot] = u16::from(direction);
        self.game.doors_mut().places[slot] = destination.wrapping_mul(2);
        self.game.doors_mut().kinds[slot] = ((slot as u16) << 8) | u16::from(door_type);

        let mut remapped = door_type;
        if slot & 7 < 4 && self.game.room().open_doors_around & UPPER_BITMASKS[slot & 7] != 0 {
            let trapdoor = door_type == 24 || door_type == 68;
            if !(trapdoor && self.game.room().trapdoors_down != 0) {
                remapped = DOOR_TYPE_REMAP[usize::from(door_type >> 1)];
                if !trapdoor && door_type >= 26 && door_type != 64 && door_type != 70 {
                    self.game.room_mut().open_doors |= UPPER_BITMASKS[slot];
                }
            }
        }
        self.game.room_mut().door = (slot as u16).wrapping_mul(2).wrapping_add(2);

        if remapped == 50 || remapped == 8 {
            return 0x100 | u16::from(remapped);
        }
        if door_type != 26 {
            return u16::from(remapped);
        }
        self.game.room_mut().invisible_door =
            (((slot as u16) << 8) | u16::from(direction)).wrapping_mul(2);
        self.game.room_mut().open_doors_around |= UPPER_BITMASKS[slot];
        0
    }
}
