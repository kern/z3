//! What each tile of a room does to the hero.

use super::*;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn write_attr1(&mut self, index: usize, attribute: u16) {
        self.write_attr2(Tiles::FRONT + index, attribute);
    }

    pub fn write_attr2(&mut self, index: usize, attribute: u16) {
        self.set_collision_attribute_pair(TileWordIndex::new(index), attribute);
    }

    pub fn dungeon_flip_crystal_peg_attribute(&mut self) {
        const CRYSTAL_PEGS: [u8; 2] = [0x66, 0x67];
        for kind in self.game.tiles_mut().kinds.iter_mut() {
            if CRYSTAL_PEGS.contains(kind) {
                *kind ^= 1;
            }
        }
    }

    pub fn door_load_blast_wall_attr(&mut self, door: usize) {
        assert!(door < 16);
        let mut position = usize::from(self.game.doors().places[door] >> 1);
        if self.game.doors().directions[door] & 2 == 0 {
            for _ in 0..12 {
                self.write_attr2(position, 0x102);
                for column in (2..20).step_by(2) {
                    self.write_attr2(position + xy(column, 0), 0);
                }
                self.write_attr2(position + xy(20, 0), 0x201);
                position += xy(0, 1);
            }
        } else {
            for _ in 0..5 {
                self.write_attr2(position, 0x101);
                self.write_attr2(position + xy(0, 21), 0x101);
                self.write_attr2(position + xy(0, 1), 0x202);
                self.write_attr2(position + xy(0, 20), 0x202);
                for row in 2..20 {
                    self.write_attr2(position + xy(0, row), 0);
                }
                position += xy(2, 0);
            }
        }
    }

    pub fn dungeon_load_door_attribute(&mut self) {
        for door in 0..16 {
            if self.game.doors().places[door] != 0 {
                self.dungeon_load_single_door_attribute(door);
            }
        }
        self.dungeon_load_single_door_tile_attribute();
        self.change_door_to_switch();
        self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
    }

    pub fn dungeon_load_single_door_attribute(&mut self, door: usize) {
        assert!(door < 16);
        let door_type = (self.game.doors().kinds[door] as u8) & 0xfe;
        let alpha = matches!(door_type, 0 | 6 | 18 | 10 | 14);
        let mut beta = matches!(door_type, 2 | 4 | 8 | 12 | 16 | 64 | 70);
        if door_type == 48 {
            return;
        }
        if !alpha && !beta {
            if door_type >= 64 {
                if self.game.room().open_doors_around & UPPER_BITMASKS[door] == 0 {
                    let position = usize::from(self.game.doors().places[door] >> 1);
                    let attribute = (0xf0 + door as u16) * 0x101;
                    self.write_attr2(position + xy(1, 1), attribute);
                    self.write_attr2(position + xy(1, 2), attribute);
                    return;
                }
                beta = true;
            } else {
                let mask_index = if door_type == 24 || door_type == 68 {
                    door
                } else {
                    door & 7
                };
                if self.game.room().open_doors_around & UPPER_BITMASKS[mask_index] == 0 {
                    let position = usize::from(self.game.doors().places[door] >> 1);
                    let attribute = (0xf0 + door as u16) * 0x101;
                    self.write_attr2(position + xy(1, 1), attribute);
                    self.write_attr2(position + xy(1, 2), attribute);
                    return;
                }
            }
        }
        if alpha || !beta {
            if (32..=38).contains(&door_type) {
                return;
            }
            self.write_door_attribute_shape(door, door_type, false);
        } else {
            self.write_door_attribute_shape(door, door_type, true);
        }
    }

    pub(super) fn write_door_attribute_shape(&mut self, door: usize, door_type: u8, large: bool) {
        let mut attribute = TILE_ATTRS_BY_DOOR[usize::from(door_type >> 1)];
        let address = self.game.doors().places[door];
        let direction = self.game.doors().directions[door] & 3;
        if direction == 0 {
            let position = usize::from((address >> 1) & !0x7c0);
            if !large && self.is_exit_door_address(address) {
                attribute = 0x8e8e;
            }
            let rows = if large { 10 } else { 7 };
            for row in 0..rows {
                self.write_attr2(position + xy(1, row), attribute);
            }
            if !large {
                self.write_attr2(position + xy(1, 7), 0);
            }
        } else if direction == 1 {
            let compare_address = if large { address & 0x1fff } else { address };
            if (!large && matches!(door_type, 10 | 14) || large && matches!(door_type, 4 | 12 | 16))
                || self.is_exit_door_address(compare_address)
            {
                attribute = 0x8e8e;
            }
            let position = usize::from(address >> 1);
            let end = if large { 8 } else { 5 };
            for row in 1..=end {
                self.write_attr2(position + xy(1, row), attribute);
            }
        } else if direction == 2 {
            let position = usize::from((address >> 1) & !0x1f);
            let end = if large { 6 } else { 4 };
            for row in 1..=2 {
                for column in (0..=end).step_by(2) {
                    let value = if !large && column == 4 {
                        attribute.wrapping_add(0x101) & 0xff
                    } else {
                        attribute.wrapping_add(0x101)
                    };
                    self.write_attr2(position + xy(column, row), value);
                }
            }
        } else {
            let position = usize::from(address >> 1) + usize::from(large);
            let start = if large { 0 } else { 2 };
            let end = if large { 6 } else { 4 };
            for row in 1..=2 {
                for column in (start..=end).step_by(2) {
                    self.write_attr2(position + xy(column, row), attribute.wrapping_add(0x101));
                }
                if !large {
                    self.write_attr2(
                        position + xy(0, row),
                        attribute.wrapping_add(0x101) & 0xff00,
                    );
                }
            }
        }
    }

    pub(super) fn is_exit_door_address(&self, address: u16) -> bool {
        (0..4).any(|index| self.game.doors().exits[index] == address)
    }

    pub fn dungeon_load_single_door_tile_attribute(&mut self) {
        let floor_count = usize::from(self.game.room().floor_toggles_end >> 1);
        for index in 0..floor_count {
            let position = usize::from(self.game.room().floor_toggles[index]);
            if self.collision_attribute(TileWordIndex::new(position)) & 0xf0 == 0x80 {
                let attribute =
                    self.collision_attribute_pair(TileWordIndex::new(position)) | 0x1010;
                self.write_attr2(position, attribute);
                self.write_attr2(position + xy(0, 1), attribute);
            } else {
                let attribute = self
                    .collision_attribute_pair(TileWordIndex::new(Tiles::FRONT + position))
                    | 0x1010;
                self.write_attr1(position, attribute);
                self.write_attr1(position + xy(0, 1), attribute);
            }
        }
        let palace_count = usize::from(self.game.room().palace_toggles_end >> 1);
        for index in 0..palace_count {
            let position = usize::from(self.game.room().palace_toggles[index]);
            if self.collision_attribute(TileWordIndex::new(position)) & 0xf0 == 0x80 {
                let attribute =
                    self.collision_attribute_pair(TileWordIndex::new(position)) | 0x2020;
                self.write_attr2(position, attribute);
                self.write_attr2(position + xy(0, 1), attribute);
            } else {
                let attribute = self
                    .collision_attribute_pair(TileWordIndex::new(Tiles::FRONT + position))
                    | 0x2020;
                self.write_attr1(position, attribute);
                self.write_attr1(position + xy(0, 1), attribute);
            }
        }
    }

    pub fn dungeon_load_object_attribute(&mut self) {
        for index in 0..usize::from(self.game.room().star_switches_end >> 1) {
            let position = usize::from(self.game.room().star_switches[index]);
            self.write_attr2(position, 0x3b3b);
            self.write_attr2(position + xy(0, 1), 0x3b3b);
        }

        let boundaries = self.game.stairs().ends;
        let mut offset = 0u16;
        let mut marker = 0x3030u16;
        for (kind, &end) in boundaries.iter().enumerate() {
            if kind == 5 {
                marker = (marker & 0x0707) | 0x3434;
            }
            while offset != end {
                let position = usize::from(self.game.stairs().places[usize::from(offset / 2)]);
                match kind {
                    0 => {
                        self.write_attr2(position + xy(1, 2), 0);
                        self.write_attr2(position + xy(1, 0), 0x2626);
                        self.write_attr2(position + xy(1, 1), marker);
                    }
                    1 | 2 | 6 | 7 => {
                        let wall = if kind == 2 || kind == 7 {
                            0x5f5f
                        } else {
                            0x5e5e
                        };
                        self.write_attr2(position + xy(1, 0), wall);
                        self.write_attr2(position + xy(1, 1), marker);
                        self.write_attr2(position + xy(1, 2), wall);
                        self.write_attr2(position + xy(1, 3), wall);
                    }
                    3 | 8 => {
                        self.write_attr2(position + xy(1, 0), 0x3838);
                        self.write_attr2(position + xy(1, 1), marker);
                        self.write_attr2(position + xy(1, 2), 0);
                        self.write_attr2(position + xy(1, 3), 0);
                    }
                    4 | 9 => {
                        self.write_attr2(position + xy(1, 0), 0);
                        self.write_attr2(position + xy(1, 1), 0);
                        self.write_attr2(position + xy(1, 2), marker);
                        self.write_attr2(position + xy(1, 3), 0x3939);
                    }
                    5 => {
                        self.write_attr2(position + xy(1, 2), marker);
                        self.write_attr2(position + xy(1, 3), 0x2626);
                    }
                    _ => unreachable!(),
                }
                offset = offset.wrapping_add(2);
                marker = marker.wrapping_add(0x101);
            }
        }

        let mut offset = 0u16;
        let (kind, attribute, end) = if self.game.room().inner_stairs_up_north != 0 {
            (0, 0x1f1f, self.game.room().inner_stairs_up_north)
        } else if self.game.room().inner_stairs_down_south != 0 {
            (1, 0x1e1e, self.game.room().inner_stairs_down_south)
        } else {
            (2, 0x1d1d, self.game.stairs().dry_end)
        };
        if end != 0 {
            self.game.room_mut().inner_stairs = kind;
        }
        while offset != end {
            let position = usize::from(self.game.inner_place(usize::from(offset / 2)));
            self.write_upper_inroom_stair(position, attribute);
            offset = offset.wrapping_add(2);
        }
        while offset != self.game.stairs().dry_ladders_end {
            self.game.room_mut().inner_stairs = 2;
            let position = usize::from(self.game.inner_place(usize::from(offset / 2)));
            self.write_attr2(position, 0xa03);
            self.write_attr1(position, 0xa03);
            self.write_attr2(position + 2, 0x30a);
            self.write_attr1(position + 2, 0x30a);
            self.write_attr2(position + xy(0, 1), 0x803);
            self.write_attr2(position + xy(2, 1), 0x308);
            offset = offset.wrapping_add(2);
        }
        offset = 0;
        while offset != self.game.room().wet_stairs_up_north {
            self.game.room_mut().inner_stairs = 2;
            let position = usize::from(self.game.inner_place(usize::from(offset / 2)));
            self.write_attr2(position, 0x003);
            self.write_attr2(position + 2, 0x300);
            self.write_attr1(position, 0xa03);
            self.write_attr1(position + 2, 0x30a);
            self.write_attr2(position + xy(0, 1), 0x808);
            self.write_attr2(position + xy(2, 1), 0x808);
            offset = offset.wrapping_add(2);
        }
        while offset != self.game.room().active_ladders {
            self.game.room_mut().inner_stairs = 2;
            let position = usize::from(self.game.inner_place(usize::from(offset / 2)));
            self.write_attr2(position, 0x003);
            self.write_attr2(position + 2, 0x300);
            self.write_attr1(position, 0xa03);
            self.write_attr1(position + 2, 0x30a);
            offset = offset.wrapping_add(2);
        }

        let mut marker = 0x7070u16;
        offset = 0;
        while offset != self.game.room().objects_end {
            let index = usize::from(offset >> 1);
            if self.game.movables().states[index] & 0xf0 != 0x30 {
                let position = usize::from((self.game.movables().places[index] & 0x3fff) >> 1);
                self.write_attr2(position, marker);
                self.write_attr2(position + xy(0, 1), marker);
            }
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(0x101);
        }
        if offset != self.game.room().torches_end {
            marker = 0xc0c0;
            while offset != self.game.room().torches_end {
                let index = usize::from(offset >> 1);
                let position = usize::from((self.game.movables().places[index] & 0x3fff) >> 1);
                self.write_attr2(position, marker);
                self.write_attr2(position + xy(0, 1), marker);
                offset = offset.wrapping_add(2);
                marker = (marker & 0xefef).wrapping_add(0x101);
            }
            self.game.room_mut().torches_end = 0;
        }

        self.write_chest_attributes();
        self.write_lower_inroom_stair_attributes();
        self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
    }

    pub fn dungeon_load_attribute_selectable(&mut self) {
        match self.game.area().load_step {
            0 => {
                self.game.area_mut().load_step = 1;
                self.game.room_mut().object_width = 0;
                self.game.room_mut().object_height = 0;
                self.dungeon_load_basic_attribute_full(0x40);
            }
            1 => self.dungeon_load_basic_attribute_full(0x40),
            2 => self.dungeon_load_object_attribute(),
            3 => self.dungeon_load_door_attribute(),
            4 => {
                self.game.area_mut().load_step = 5;
                if self.game.room().barriers != 0 {
                    self.dungeon_flip_crystal_peg_attribute();
                }
            }
            5 => {}
            _ => {}
        }
    }

    pub fn dungeon_load_attribute_table(&mut self) {
        self.game.room_mut().object_width = 0;
        self.game.room_mut().object_height = 0;
        self.dungeon_load_basic_attribute_full(0x1000);
        self.dungeon_load_object_attribute();
        self.dungeon_load_door_attribute();
        if self.game.room().barriers != 0 {
            self.dungeon_flip_crystal_peg_attribute();
        }
        self.game.area_mut().load_step = 0;
    }

    pub(super) fn write_upper_inroom_stair(&mut self, position: usize, attribute: u16) {
        self.write_attr2(position, 0x02);
        self.write_attr1(position + xy(0, 3), 0x02);
        self.write_attr2(position + 2, 0x0200);
        self.write_attr1(position + xy(2, 3), 0x0200);
        self.write_attr2(position + xy(0, 1), 0x01);
        self.write_attr1(position + xy(0, 2), 0x01);
        self.write_attr2(position + xy(2, 1), 0x0100);
        self.write_attr1(position + xy(2, 2), 0x0100);
        for row in 1..=2 {
            self.write_attr2(position + xy(1, row), attribute);
            self.write_attr1(position + xy(1, row), attribute);
        }
    }

    pub(super) fn write_chest_attributes(&mut self) {
        let mut offset = 0u16;
        let mut marker = 0x5858u16;
        let chest_count = self.game.room().chests_end;
        if chest_count != 0 {
            let reveals =
                |tag: u8| tag == 0x27 || tag == 0x3c || tag == 0x3e || (0x29..0x33).contains(&tag);
            if reveals(self.game.room().tags[0]) || reveals(self.game.room().tags[0x1]) {
                return;
            }
            while offset != chest_count {
                let address = at::DUNG_CHEST_LOCATIONS + usize::from(offset);
                let chest = self.game.get_u16(address);
                if chest != 0 {
                    let position = usize::from((chest & 0x7fff) >> 1);
                    self.write_attr2(position, marker);
                    self.write_attr2(position + xy(0, 1), marker);
                    if chest & 0x8000 != 0 {
                        self.game.set_u16(address, chest & 0x7fff);
                        self.write_attr2(position + xy(2, 1), marker);
                        self.write_attr2(position + xy(0, 2), marker);
                        self.write_attr2(position + xy(2, 2), marker);
                    }
                }
                offset = offset.wrapping_add(2);
                marker = marker.wrapping_add(0x101);
            }
        }
        while offset != self.game.room().big_locks_end {
            let address = at::DUNG_CHEST_LOCATIONS + usize::from(offset);
            let chest = self.game.get_u16(address);
            self.game.set_u16(address, chest | 0x8000);
            let position = usize::from((chest & 0x7fff) >> 1);
            self.write_attr2(position, marker);
            self.write_attr2(position + xy(0, 1), marker);
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(0x101);
        }
    }

    pub(super) fn write_lower_inroom_stair_attributes(&mut self) {
        let (kind, attribute, end) = if self.game.stairs().steps_end != 0 {
            (0, 0x3f3f, self.game.stairs().steps_end)
        } else if self.game.stairs().steps_down_end != 0 {
            (1, 0x3e3e, self.game.stairs().steps_down_end)
        } else {
            (2, 0x3d3d, self.game.room().wet_stairs)
        };
        if end != 0 {
            self.game.room_mut().inner_stairs = kind;
        }
        let mut offset = 0u16;
        while offset != end {
            let position = usize::from(self.game.stairs().step_places[usize::from(offset / 2)]);
            self.write_attr1(position, 0x02);
            self.write_attr2(position + xy(0, 3), 0x02);
            self.write_attr1(position + xy(0, 1), 0x01);
            self.write_attr2(position + xy(0, 2), 0x01);
            self.write_attr1(position + 2, 0x0200);
            self.write_attr2(position + xy(2, 3), 0x0200);
            self.write_attr1(position + xy(2, 1), 0x0100);
            self.write_attr2(position + xy(2, 2), 0x0100);
            for row in 1..=2 {
                self.write_attr1(position + xy(1, row), attribute);
                self.write_attr2(position + xy(1, row), attribute);
            }
            offset = offset.wrapping_add(2);
        }
        if self.game.room().wet_stairs_up_south != 0 {
            self.game.room_mut().inner_stairs = 2;
            offset = 0;
            while offset != self.game.room().wet_stairs_up_south {
                let position = usize::from(self.game.stairs().step_places[usize::from(offset / 2)]);
                self.write_attr1(position + xy(0, 3), 0xa03);
                self.write_attr1(position + xy(2, 3), 0x30a);
                self.write_attr2(position + xy(0, 3), 0x003);
                self.write_attr2(position + xy(2, 3), 0x300);
                self.write_attr2(position + xy(0, 2), 0x808);
                self.write_attr2(position + xy(2, 2), 0x808);
                offset = offset.wrapping_add(2);
            }
        }
    }

    pub fn dungeon_load_basic_attribute_full(&mut self, loops: u16) {
        assert_ne!(loops, 0);
        for _ in 0..loops {
            let tile_index = usize::from(self.game.room().object_width / 2);
            let tile0 = self.bg2_tile(TileWordIndex::new(tile_index));
            let tile1 = self.bg2_tile(TileWordIndex::new(tile_index + 1));
            let mut attribute0 = self
                .hooks
                .dungeon_tile_attribute(&self.game, usize::from(tile0 & 0x3ff));
            let mut attribute1 = self
                .hooks
                .dungeon_tile_attribute(&self.game, usize::from(tile1 & 0x3ff));
            if (0x10..0x1c).contains(&attribute0) {
                attribute0 |= (tile0 >> 14) as u8;
            }
            if (0x10..0x1c).contains(&attribute1) {
                attribute1 |= (tile1 >> 14) as u8;
            }
            let destination = usize::from(self.game.room().object_height);
            self.set_collision_attribute(TileWordIndex::new(destination), attribute0);
            self.set_collision_attribute(TileWordIndex::new(destination + 1), attribute1);
            self.game.room_mut().object_height = self.game.room().object_height.wrapping_add(2);
            self.game.room_mut().object_width = self.game.room().object_width.wrapping_add(4);
        }
        if self.game.room().object_height == 0x2000 {
            self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
        }
    }

    pub fn dungeon_load_custom_tile_attr(&mut self) {
        let theme = usize::from(self.game.look().more_tiles);
        let source = self.hooks.dungeon_custom_tile_attributes(theme);
        assert!(source.len() >= 0x80);
        self.game.room_mut().tile_kinds.0[0x140..0x1c0].copy_from_slice(&source[..0x80]);
    }
}
