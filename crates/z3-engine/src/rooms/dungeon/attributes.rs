//! What each tile of a room does to the hero.

use super::door_pictures::is_shutter;
use super::names::*;
use super::*;
use crate::words::ground::{self, both, pair};

/// Which stairs lead where: two tiles of a group hold it in these bits.
pub(super) const LEADS_WHERE: u8 = 7;
/// Steps in which a room learns what its tiles are like.
pub(super) const ALL_KNOWN: u8 = 5;
/// What the sides of steps and ladders into water are like, on both layers.
const SIDE_LEFT: u16 = pair(ground::SIDE, ground::FLOOR);
const SIDE_RIGHT: u16 = pair(ground::FLOOR, ground::SIDE);
const WATER_LEFT: u16 = pair(ground::SIDE, ground::WATER_SIDE);
const WATER_RIGHT: u16 = pair(ground::WATER_SIDE, ground::SIDE);

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub fn write_attr1(&mut self, index: usize, attribute: u16) {
        self.write_attr2(Tiles::FRONT + index, attribute);
    }

    pub fn write_attr2(&mut self, index: usize, attribute: u16) {
        self.set_collision_attribute_pair(TileWordIndex::new(index), attribute);
    }

    /// Says what the middle two tiles of four rows are like.
    pub(super) fn write_rows(&mut self, position: usize, rows: [u16; BLOCK]) {
        for (row, kinds) in rows.into_iter().enumerate() {
            self.write_attr2(position + xy(1, row), kinds);
        }
    }

    /// The same for two rows from a place on.
    fn write_twice(&mut self, position: usize, kinds: u16) {
        self.write_attr2(position, kinds);
        self.write_attr2(position + DOWN, kinds);
    }

    pub fn dungeon_flip_crystal_peg_attribute(&mut self) {
        const CRYSTAL_PEGS: [u8; 2] = [ground::LOW_PEG, ground::HIGH_PEG];
        for kind in self.game.tiles_mut().kinds.iter_mut() {
            if CRYSTAL_PEGS.contains(kind) {
                *kind ^= 1;
            }
        }
    }

    pub fn door_load_blast_wall_attr(&mut self, door: usize) {
        /// The gap is as long as this from side to side, and this far through the wall.
        const ACROSS: usize = 20;
        const THROUGH_DOWN: usize = 12;
        const THROUGH_ACROSS: usize = 5;
        const LEFT: u16 = pair(ground::THING, ground::WALL);
        const RIGHT: u16 = pair(ground::WALL, ground::THING);
        let mut position = usize::from(self.game.doors().places[door] >> 1);
        if self.game.doors().directions[door] & 2 == 0 {
            for _ in 0..THROUGH_DOWN {
                self.write_attr2(position, LEFT);
                for column in (2..ACROSS).step_by(2) {
                    self.write_attr2(position + xy(column, 0), 0);
                }
                self.write_attr2(position + xy(ACROSS, 0), RIGHT);
                position += DOWN;
            }
        } else {
            for _ in 0..THROUGH_ACROSS {
                self.write_attr2(position, both(ground::WALL));
                self.write_attr2(position + xy(0, ACROSS + 1), both(ground::WALL));
                self.write_attr2(position + DOWN, both(ground::THING));
                self.write_attr2(position + xy(0, ACROSS), both(ground::THING));
                for row in 2..ACROSS {
                    self.write_attr2(position + xy(0, row), 0);
                }
                position += 2;
            }
        }
    }

    pub fn dungeon_load_door_attribute(&mut self) {
        for door in 0..self.game.doors().places.len() {
            if self.game.doors().places[door] != 0 {
                self.dungeon_load_single_door_attribute(door);
            }
        }
        self.dungeon_load_single_door_tile_attribute();
        self.change_door_to_switch();
        self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
    }

    pub fn dungeon_load_single_door_attribute(&mut self, door: usize) {
        let kind = self.game.doors().kinds[door] as u8 & door::KIND;
        let is_always_open = matches!(
            kind,
            door::PLAIN | door::ENTRANCE | door::LEADS_OUT | door::LARGE_EXIT | door::CAVE_EXIT
        );
        let is_always_long = matches!(
            kind,
            door::PLAIN_IN_FRONT
                | door::CAVE_EXIT_BELOW
                | door::UNDER_WATERFALL
                | door::LARGE_EXIT_BELOW
                | door::CAVE_EXIT_IN_FRONT
                | door::LOW
                | door::LOW_WARP
        );
        if kind == door::WALL {
            return;
        }
        let can_be_shut = !is_always_open && !is_always_long;
        if can_be_shut {
            // Shutters know of both sides. Others have the same lock on both.
            let has_own_mask = kind >= door::LOW || is_shutter(kind);
            let mask = if has_own_mask {
                door
            } else {
                door % OTHER_SIDE
            };
            if self.game.room().open_doors_around & UPPER_BITMASKS[mask] == 0 {
                let position = usize::from(self.game.doors().places[door] >> 1);
                self.write_twice(position + xy(1, 1), both(ground::DOOR + door as u8));
                return;
            }
        }
        let is_long = is_always_long || can_be_shut && kind >= door::LOW;
        if !is_long && (door::STAIRS..=door::LAST_STAIRS).contains(&kind) {
            return;
        }
        self.write_door_attribute_shape(door, kind, is_long);
    }

    /// Lets the hero go through a door, up to the edge of its half of the room. A long
    /// one begins further away from there.
    fn write_door_attribute_shape(&mut self, door: usize, kind: u8, is_long: bool) {
        /// Tiles through each door, short and long.
        const NORTH: [usize; 2] = [7, 10];
        const SOUTH: [usize; 2] = [5, 8];
        /// Columns of the last two tiles.
        const ACROSS: [usize; 2] = [4, 6];
        let length = usize::from(is_long);
        let mut kinds = TILE_ATTRS_BY_DOOR[usize::from(kind >> 1)];
        let address = self.game.doors().places[door];
        let place = address / 2;
        match (self.game.doors().directions[door] % door::WAYS) as u8 {
            door::NORTH => {
                let position = usize::from(place & !HALF_ROWS);
                if !is_long && self.is_exit_door_address(address) {
                    kinds = both(ground::LEADS_OUT);
                }
                for row in 0..NORTH[length] {
                    self.write_attr2(position + xy(1, row), kinds);
                }
                if !is_long {
                    self.write_attr2(position + xy(1, NORTH[length]), 0);
                }
            }
            door::SOUTH => {
                let (exits, address): (&[u8], u16) = if is_long {
                    const EXITS: [u8; 3] = [
                        door::CAVE_EXIT_BELOW,
                        door::LARGE_EXIT_BELOW,
                        door::CAVE_EXIT_IN_FRONT,
                    ];
                    (&EXITS, address & PLACE)
                } else {
                    (&[door::LARGE_EXIT, door::CAVE_EXIT], address)
                };
                if exits.contains(&kind) || self.is_exit_door_address(address) {
                    kinds = both(ground::LEADS_OUT);
                }
                for row in 1..=SOUTH[length] {
                    self.write_attr2(usize::from(place) + xy(1, row), kinds);
                }
            }
            way => {
                // The one tile that is next to a short door is still the room's floor.
                let kinds = kinds.wrapping_add(ground::NEXT);
                let [left, right] = kinds.to_le_bytes();
                let is_west = way == door::WEST;
                let position = usize::from(if is_west {
                    place & !HALF_COLUMNS
                } else {
                    place + u16::from(is_long)
                });
                for row in 1..=2 {
                    for column in (0..=ACROSS[length]).step_by(2) {
                        let kinds = match (is_long, is_west) {
                            (false, true) if column == ACROSS[length] => pair(left, 0),
                            (false, false) if column == 0 => pair(0, right),
                            _ => kinds,
                        };
                        self.write_attr2(position + xy(column, row), kinds);
                    }
                }
            }
        }
    }

    pub(super) fn is_exit_door_address(&self, address: u16) -> bool {
        self.game.doors().exits.contains(&address)
    }

    pub fn dungeon_load_single_door_tile_attribute(&mut self) {
        let room = self.game.room();
        let ends = (room.floor_toggles_end / 2, room.palace_toggles_end / 2);
        for index in 0..usize::from(ends.0) {
            let position = self.game.room().floor_toggles[index];
            self.write_door_changes(position.into(), ground::CHANGES_LAYER);
        }
        for index in 0..usize::from(ends.1) {
            let position = self.game.room().palace_toggles[index];
            self.write_door_changes(position.into(), ground::CHANGES_PALACE);
        }
    }

    /// Says what whoever goes through a doorway changes.
    fn write_door_changes(&mut self, position: usize, change: u8) {
        let kind = self.collision_attribute(TileWordIndex::new(position));
        let layer = if kind & ground::GROUP == ground::DOORWAY {
            0
        } else {
            Tiles::FRONT
        };
        let position = layer + position;
        let kinds = self.collision_attribute_pair(TileWordIndex::new(position)) | both(change);
        self.write_twice(position, kinds);
    }

    pub fn dungeon_load_object_attribute(&mut self) {
        for index in 0..usize::from(self.game.room().star_switches_end >> 1) {
            let position = usize::from(self.game.room().star_switches[index]);
            self.write_twice(position, both(ground::STAR));
        }

        self.write_stairs_to_rooms();

        let mut offset = 0u16;
        let (kind, attribute, end) = if self.game.room().inner_stairs_up_north != 0 {
            (0, ground::STAIRS_UP, self.game.room().inner_stairs_up_north)
        } else if self.game.room().inner_stairs_down_south != 0 {
            (
                1,
                ground::STAIRS_DOWN,
                self.game.room().inner_stairs_down_south,
            )
        } else {
            (2, ground::WATER_STAIRS, self.game.stairs().dry_end)
        };
        if end != 0 {
            self.game.room_mut().inner_stairs = kind;
        }
        while offset != end {
            let position = usize::from(self.game.inner_place(usize::from(offset / 2)));
            self.write_inner_stairs(position, Tiles::FRONT + position, attribute);
            offset = offset.wrapping_add(2);
        }
        while offset != self.game.stairs().dry_ladders_end {
            self.game.room_mut().inner_stairs = 2;
            let position = usize::from(self.game.inner_place(usize::from(offset / 2)));
            self.write_attr2(position, WATER_LEFT);
            self.write_attr1(position, WATER_LEFT);
            self.write_attr2(position + 2, WATER_RIGHT);
            self.write_attr1(position + 2, WATER_RIGHT);
            let kinds = pair(ground::SIDE, ground::DEEP_WATER);
            self.write_attr2(position + DOWN, kinds);
            self.write_attr2(position + DOWN + 2, kinds.swap_bytes());
            offset = offset.wrapping_add(2);
        }
        offset = 0;
        let stairs_end = self.game.room().wet_stairs_up_north;
        while offset != self.game.room().active_ladders || offset < stairs_end {
            self.game.room_mut().inner_stairs = 2;
            let position = usize::from(self.game.inner_place(usize::from(offset / 2)));
            self.write_steps_end(position);
            if offset < stairs_end {
                self.write_attr2(position + DOWN, both(ground::DEEP_WATER));
                self.write_attr2(position + DOWN + 2, both(ground::DEEP_WATER));
            }
            offset = offset.wrapping_add(2);
        }

        /// What can be bombed or is a torch has its own group.
        const IS_BOMB_FLOOR: u16 = 0x30;
        const TORCHES: u8 = ground::GROUP & !ground::CHANGES_LAYER | ground::WHICH;
        let mut marker = both(ground::MOVABLE);
        offset = 0;
        while offset != self.game.room().objects_end {
            let index = usize::from(offset >> 1);
            let group = u16::from(ground::GROUP);
            if self.game.movables().states[index] & group != IS_BOMB_FLOOR {
                let position = self.game.movables().places[index] / 2 % Tiles::COUNT as u16;
                self.write_twice(position.into(), marker);
            }
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(ground::NEXT);
        }
        if offset != self.game.room().torches_end {
            marker = both(ground::TORCH);
            while offset != self.game.room().torches_end {
                let index = usize::from(offset >> 1);
                let position = self.game.movables().places[index] / 2 % Tiles::COUNT as u16;
                self.write_twice(position.into(), marker);
                offset = offset.wrapping_add(2);
                marker = (marker & both(TORCHES)).wrapping_add(ground::NEXT);
            }
            self.game.room_mut().torches_end = 0;
        }

        self.write_chest_attributes();
        self.write_lower_inroom_stair_attributes();
        self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
    }

    /// The ends of steps into water on the back layer and the front one.
    pub(super) fn write_steps_end(&mut self, position: usize) {
        self.write_attr2(position, SIDE_LEFT);
        self.write_attr2(position + 2, SIDE_RIGHT);
        self.write_attr1(position, WATER_LEFT);
        self.write_attr1(position + 2, WATER_RIGHT);
    }

    /// Numbers all stairs that lead to other rooms, those up and those down.
    fn write_stairs_to_rooms(&mut self) {
        const KINDS: [StairKind; 10] = [
            StairKind::UpNorth,
            StairKind::UpSpiral,
            StairKind::UpSpiralInFront,
            StairKind::UpStraightNorth,
            StairKind::UpStraightSouth,
            StairKind::DownSouth,
            StairKind::DownSpiral,
            StairKind::DownSpiralInFront,
            StairKind::DownStraightNorth,
            StairKind::DownStraightSouth,
        ];
        /// Rows from the edge that the stairs begin at.
        const SECOND: usize = xy(1, 1);
        const THIRD: usize = xy(1, 2);
        const FOURTH: usize = xy(1, 3);
        let spiral = both(ground::SPIRAL_STAIRS);
        let in_front = both(ground::SPIRAL_STAIRS_IN_FRONT);
        let mut offset = 0u16;
        let mut marker = both(ground::LEADS_UP);
        for kind in KINDS {
            if kind == StairKind::DownSouth {
                marker = (marker & both(LEADS_WHERE)) | both(ground::LEADS_DOWN);
            }
            while offset != self.game.stairs().end(kind) {
                let position = usize::from(self.game.stairs().places[usize::from(offset / 2)]);
                match kind {
                    StairKind::UpNorth => {
                        self.write_attr2(position + THIRD, 0);
                        self.write_attr2(position + 1, both(ground::STAIR_LANDING));
                        self.write_attr2(position + SECOND, marker);
                    }
                    StairKind::UpSpiral | StairKind::DownSpiral => {
                        self.write_rows(position, [spiral, marker, spiral, spiral]);
                    }
                    StairKind::UpSpiralInFront | StairKind::DownSpiralInFront => {
                        self.write_rows(position, [in_front, marker, in_front, in_front]);
                    }
                    StairKind::UpStraightNorth | StairKind::DownStraightNorth => {
                        let edge = both(ground::STRAIGHT_STAIRS_NORTH);
                        self.write_rows(position, [edge, marker, 0, 0]);
                    }
                    StairKind::UpStraightSouth | StairKind::DownStraightSouth => {
                        let edge = both(ground::STRAIGHT_STAIRS_SOUTH);
                        self.write_rows(position, [0, 0, marker, edge]);
                    }
                    StairKind::DownSouth => {
                        self.write_attr2(position + THIRD, marker);
                        self.write_attr2(position + FOURTH, both(ground::STAIR_LANDING));
                    }
                }
                offset = offset.wrapping_add(2);
                marker = marker.wrapping_add(ground::NEXT);
            }
        }
    }

    pub fn dungeon_load_attribute_selectable(&mut self) {
        /// Reads so many pairs of tiles in a turn.
        const SOME: u16 = 64;
        const TILES: u8 = 1;
        const OBJECTS: u8 = 2;
        const DOORS: u8 = 3;
        const PEGS: u8 = 4;
        match self.game.area().load_step {
            0 => {
                self.game.area_mut().load_step = TILES;
                self.game.room_mut().object_width = 0;
                self.game.room_mut().object_height = 0;
                self.dungeon_load_basic_attribute_full(SOME);
            }
            TILES => self.dungeon_load_basic_attribute_full(SOME),
            OBJECTS => self.dungeon_load_object_attribute(),
            DOORS => self.dungeon_load_door_attribute(),
            PEGS => {
                self.game.area_mut().load_step = ALL_KNOWN;
                if self.game.room().barriers != 0 {
                    self.dungeon_flip_crystal_peg_attribute();
                }
            }
            _ => {}
        }
    }

    pub fn dungeon_load_attribute_table(&mut self) {
        self.game.room_mut().object_width = 0;
        self.game.room_mut().object_height = 0;
        self.dungeon_load_basic_attribute_full(Tiles::COUNT as u16 / 2);
        self.dungeon_load_object_attribute();
        self.dungeon_load_door_attribute();
        if self.game.room().barriers != 0 {
            self.dungeon_flip_crystal_peg_attribute();
        }
        self.game.area_mut().load_step = 0;
    }

    /// Stairs within a room join two layers. `first` is the one that their north end is
    /// on, and `second` the other.
    fn write_inner_stairs(&mut self, first: usize, second: usize, kind: u8) {
        const WALL_LEFT: u16 = pair(ground::WALL, 0);
        const THING_LEFT: u16 = pair(ground::THING, 0);
        for (place, kinds) in [
            (first, THING_LEFT),
            (second + xy(0, TRIO), THING_LEFT),
            (first + DOWN, WALL_LEFT),
            (second + DOWN * 2, WALL_LEFT),
        ] {
            self.write_attr2(place, kinds);
            self.write_attr2(place + 2, kinds.swap_bytes());
        }
        for row in 1..=2 {
            self.write_attr2(first + xy(1, row), both(kind));
            self.write_attr2(second + xy(1, row), both(kind));
        }
    }

    pub(super) fn write_chest_attributes(&mut self) {
        /// The bit of a place that says that a large chest, or a lock, is there.
        const IS_LARGE: u16 = 0x8000;
        let mut offset = 0u16;
        let mut marker = both(ground::CHEST);
        let chest_count = self.game.room().chests_end;
        if chest_count != 0 {
            let reveals = |tag: u8| SHOWS_CHEST.contains(&tag) || SHOWS_CHEST_LATER.contains(&tag);
            if reveals(self.game.room().tags[0]) || reveals(self.game.room().tags[0x1]) {
                return;
            }
            while offset != chest_count {
                let address = at::DUNG_CHEST_LOCATIONS + usize::from(offset);
                let chest = self.game.get_u16(address);
                if chest != 0 {
                    let position = usize::from(chest % IS_LARGE / 2);
                    self.write_twice(position, marker);
                    if chest & IS_LARGE != 0 {
                        self.game.set_u16(address, chest % IS_LARGE);
                        self.write_twice(position + DOWN + 2, marker);
                        self.write_attr2(position + DOWN * 2, marker);
                    }
                }
                offset = offset.wrapping_add(2);
                marker = marker.wrapping_add(ground::NEXT);
            }
        }
        while offset != self.game.room().big_locks_end {
            let address = at::DUNG_CHEST_LOCATIONS + usize::from(offset);
            let chest = self.game.get_u16(address);
            self.game.set_u16(address, chest | IS_LARGE);
            self.write_twice(usize::from(chest % IS_LARGE / 2), marker);
            offset = offset.wrapping_add(2);
            marker = marker.wrapping_add(ground::NEXT);
        }
    }

    pub(super) fn write_lower_inroom_stair_attributes(&mut self) {
        let (kind, attribute, end) = if self.game.stairs().steps_end != 0 {
            (0, ground::STEPS_UP, self.game.stairs().steps_end)
        } else if self.game.stairs().steps_down_end != 0 {
            (1, ground::STEPS_DOWN, self.game.stairs().steps_down_end)
        } else {
            (2, ground::WATER_STEPS, self.game.room().wet_stairs)
        };
        if end != 0 {
            self.game.room_mut().inner_stairs = kind;
        }
        let mut offset = 0u16;
        while offset != end {
            let position = usize::from(self.game.stairs().step_places[usize::from(offset / 2)]);
            self.write_inner_stairs(Tiles::FRONT + position, position, attribute);
            offset = offset.wrapping_add(2);
        }
        if self.game.room().wet_stairs_up_south != 0 {
            self.game.room_mut().inner_stairs = 2;
            offset = 0;
            while offset != self.game.room().wet_stairs_up_south {
                let position = usize::from(self.game.stairs().step_places[usize::from(offset / 2)]);
                self.write_steps_end(position + xy(0, TRIO));
                self.write_attr2(position + DOWN * 2, both(ground::DEEP_WATER));
                self.write_attr2(position + DOWN * 2 + 2, both(ground::DEEP_WATER));
                offset = offset.wrapping_add(2);
            }
        }
    }

    pub fn dungeon_load_basic_attribute_full(&mut self, loops: u16) {
        /// Both bits of a tile that say how it is turned are its highest.
        const TURNED_AT: u32 = 14;
        for _ in 0..loops {
            let tile_index = usize::from(self.game.room().object_width / 2);
            let destination = usize::from(self.game.room().object_height);
            for side in 0..2 {
                let tile = self.bg2_tile(TileWordIndex::new(tile_index + side));
                let mut kind = self
                    .hooks
                    .dungeon_tile_attribute(&self.game, usize::from(tile & PICTURE));
                if (ground::SLOPES..ground::SLOPES_END).contains(&kind) {
                    kind |= (tile >> TURNED_AT) as u8;
                }
                self.set_collision_attribute(TileWordIndex::new(destination + side), kind);
            }
            let room = self.game.room_mut();
            room.object_height = room.object_height.wrapping_add(2);
            room.object_width = room.object_width.wrapping_add(2 * 2);
        }
        if usize::from(self.game.room().object_height) == Tiles::COUNT {
            self.game.area_mut().load_step = self.game.area().load_step.wrapping_add(1);
        }
    }

    pub fn dungeon_load_custom_tile_attr(&mut self) {
        /// The kinds of tiles that belong to a room's own pictures.
        const OWN: core::ops::Range<usize> = 0x140..0x1c0;
        let theme = usize::from(self.game.look().more_tiles);
        let source = self.hooks.dungeon_custom_tile_attributes(theme);
        self.game.room_mut().tile_kinds.0[OWN].copy_from_slice(&source[..OWN.len()]);
    }
}
