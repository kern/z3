//! Draws the doors of a room.

use super::names::*;
use super::shapes::tiles;
use super::*;

/// A door is four tiles wide and three deep.
const WIDE: usize = BLOCK;
const DEEP: usize = TRIO;
const TILES: usize = WIDE * DEEP;

/// How a wall looks that burst: two columns on each side of the gap, and what fills it.
mod burst {
    pub const TALL: usize = 6;
    pub const SIDE: usize = TALL * 2;
    pub const GAP: usize = 18;
    pub const TILES: usize = SIDE * 2 + 1;
    /// Its pictures in the lists of doors.
    pub const PICTURE: usize = 42;
}

/// The tiles of a picture that lists its columns, with the place of each.
fn columns(source: &[u16], tall: usize) -> impl Iterator<Item = (usize, usize, u16)> + '_ {
    let place = move |(n, &tile): (usize, &u16)| (n / tall, n % tall, tile);
    source.iter().enumerate().map(place)
}

/// The kind of a door, with the number of the door.
fn numbered(slot: usize, kind: u8) -> u16 {
    u16::from_le_bytes([kind, slot as u8])
}

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    /// Shows tiles before whoever walks there.
    fn raise_tiles(&mut self, destination: usize, wide: usize, tall: usize) {
        for row in 0..tall {
            for column in 0..wide {
                self.raise_tile(destination + xy(column, row));
            }
        }
    }

    /// A doorway from north to south, with what is behind it.
    fn raise_doorway_down(&mut self, destination: usize) {
        const LONG: usize = 7;
        self.raise_tiles(destination, WIDE, LONG);
    }

    fn raise_doorway_across(&mut self, destination: usize) {
        const LONG: usize = 5;
        self.raise_tiles(destination, LONG, WIDE);
    }

    /// Shows all before the hero from a door to the edge of its half of the room.
    fn raise_to_edge(&mut self, direction: u8, mut destination: u16) {
        let goes_down = matches!(direction, door::NORTH | door::SOUTH);
        let (wide, tall, step, within) = if goes_down {
            (WIDE, 1, DOWN as u16, HALF_ROWS)
        } else {
            (1, WIDE, 1, HALF_COLUMNS)
        };
        // Doors in the north and west begin at the edge, and the others end there.
        let end = if matches!(direction, door::NORTH | door::WEST) {
            let end = destination;
            destination &= !within;
            Some(end)
        } else {
            None
        };
        loop {
            self.raise_tiles(usize::from(destination), wide, tall);
            destination = destination.wrapping_add(step);
            let is_done = match end {
                Some(end) => destination == end,
                None => destination & within == 0,
            };
            if is_done {
                break;
            }
        }
    }

    /// Lists a door and gives its picture. There is none if it stands open. Some kinds
    /// become others once they are seen from this side.
    fn prepare_door(
        &mut self,
        direction: u8,
        kind: u8,
        destination: u16,
        becomes: &[(u8, u8)],
    ) -> Option<[u16; TILES]> {
        let kind = self.list_door(direction, kind, destination)?;
        let other = becomes.iter().find(|&&(from, _)| from == kind);
        let kind = if let Some(&(_, other)) = other {
            let slot = usize::from(self.game.room().door >> 1) - 1;
            self.game.doors_mut().kinds[slot] = numbered(slot, other);
            other
        } else {
            kind
        };
        let picture = DOOR_PICTURES[usize::from(direction)][usize::from(kind >> 1)];
        Some(self.object_data::<TILES>(usize::from(picture)))
    }

    /// Draws something for the same door in the middle of a room from its other side.
    fn draw_other_side(&mut self, position: usize, draw: impl FnOnce(&mut Self, usize)) {
        if let Some(position) = position.checked_sub(OUTER_DOORS) {
            let door = self.game.room().door;
            self.game.room_mut().door = door | (OTHER_SIDE as u16 * 2);
            draw(self, position);
            self.game.room_mut().door = door;
        }
    }

    fn draw_plain_south_door(&mut self, kind: u8, destination: u16) {
        const BECOMES: [(u8, u8); 3] = [
            (door::BIG_LOCK, door::PLAIN),
            (door::ONE_WAY, door::PLAIN),
            (door::ONE_WAY_BACK, door::SHUTTER),
        ];
        let Some(source) = self.prepare_door(door::SOUTH, kind, destination, &BECOMES) else {
            return;
        };
        let destination = self.dsto_ptr(destination) + DOWN;
        for (column, row, tile) in columns(&source, DEEP) {
            self.set_tile(destination + xy(column, row), tile);
        }
    }

    fn draw_south_door(&mut self, kind: u8, destination: u16) {
        if kind == door::PLAIN_IN_FRONT {
            self.raise_doorway_down(usize::from(destination) + DOWN * BLOCK);
        }
        self.draw_plain_south_door(kind, destination);
        if kind == door::UNDER_WATERFALL {
            self.door_prioritize_cur_door();
        }
    }

    fn draw_east_door(&mut self, kind: u8, destination: u16) {
        const BECOMES: [(u8, u8); 2] = [
            (door::ONE_WAY, door::PLAIN),
            (door::ONE_WAY_BACK, door::SHUTTER),
        ];
        if kind == door::PLAIN_IN_FRONT {
            self.raise_doorway_across(usize::from(destination) + BLOCK);
        }
        if let Some(source) = self.prepare_door(door::EAST, kind, destination, &BECOMES) {
            let destination = self.dsto_ptr(destination) + 1;
            for (column, row, tile) in columns(&source, WIDE) {
                self.set_tile(destination + xy(column, row), tile);
            }
        }
        if kind == door::UNDER_WATERFALL {
            self.door_prioritize_cur_door();
        }
    }

    fn draw_low_east_door(&mut self, kind: u8, destination: u16) {
        let becomes = LOW_ONE_WAY_OPENS;
        let Some(source) = self.prepare_door(door::EAST, kind, destination, &becomes) else {
            return;
        };
        let base = usize::from(destination) + 1;
        for (column, row, tile) in columns(&source, WIDE) {
            if column == DEEP - 1 {
                self.set_bg2(base + xy(column, row), tile);
            } else {
                self.set_bg1(base + xy(column, row), tile);
            }
        }
        self.raise_to_edge(door::EAST, destination.wrapping_add(WIDE as u16));
        self.door_prioritize_cur_door();
    }

    fn draw_door_east(&mut self, kind: u8, position: usize) {
        /// Where one that goes through is on the other layer, or in another palace.
        const BEHIND: u16 = (DOWN_RIGHT + TRIO) as u16;
        let destination = DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[position] / 2;
        match kind {
            door::CHANGES_LAYER => self.mark_layer_door(destination.wrapping_add(BEHIND)),
            door::ENTRANCE => no_entrance_inside(),
            door::CHANGES_PALACE => self.mark_palace_door(destination.wrapping_add(BEHIND)),
            door::LOW.. => self.draw_low_east_door(kind, destination),
            _ => self.draw_east_door(kind, destination),
        }
    }

    fn draw_west_door(&mut self, kind: u8, destination: u16, position: usize) {
        self.draw_other_side(position, |this, position| {
            this.draw_east_door(kind, DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[position] / 2);
        });
        let becomes = ONE_WAY_SHUTS;
        let Some(source) = self.prepare_door(door::WEST, kind, destination, &becomes) else {
            return;
        };
        let destination = self.dsto_ptr(destination);
        for (column, row, tile) in columns(&source, WIDE) {
            self.set_tile(destination + xy(column, row), tile);
        }
    }

    fn draw_low_west_door(&mut self, kind: u8, destination: u16, position: usize) {
        self.draw_other_side(position, |this, position| {
            this.draw_low_east_door(kind, DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[position] / 2);
        });
        let becomes = LOW_ONE_WAY_SHUTS;
        let Some(source) = self.prepare_door(door::WEST, kind, destination, &becomes) else {
            return;
        };
        let base = usize::from(destination);
        for (column, row, tile) in columns(&source, WIDE) {
            if column == 0 {
                self.set_bg2(base + xy(column, row), tile);
            } else {
                self.set_bg1(base + xy(column, row), tile);
            }
        }
        self.raise_to_edge(door::WEST, destination);
        self.door_prioritize_cur_door();
    }

    fn draw_door_west(&mut self, kind: u8, position: usize) {
        const BEHIND: u16 = DOWN as u16 - 2;
        let destination = DOOR_POSITION_TO_TILEMAP_OFFS_LEFT[position] / 2;
        match kind {
            door::CHANGES_LAYER => self.mark_layer_door(destination.wrapping_add(BEHIND)),
            door::ENTRANCE => no_entrance_inside(),
            door::CHANGES_PALACE => self.mark_palace_door(destination.wrapping_add(BEHIND)),
            door::LOW.. => self.draw_low_west_door(kind, destination, position),
            _ => {
                if kind == door::PLAIN_IN_FRONT {
                    self.raise_doorway_across(usize::from(destination & !HALF_COLUMNS));
                }
                self.draw_west_door(kind, destination, position);
                if kind == door::UNDER_WATERFALL {
                    self.door_prioritize_cur_door();
                }
            }
        }
    }

    fn draw_plain_north_door(&mut self, kind: u8, destination: u16) {
        let becomes = ONE_WAY_SHUTS;
        let Some(source) = self.prepare_door(door::NORTH, kind, destination, &becomes) else {
            return;
        };
        let destination = self.dsto_ptr(destination);
        for (column, row, tile) in columns(&source, DEEP) {
            self.set_tile(destination + xy(column, row), tile);
        }
    }

    fn draw_north_door(&mut self, kind: u8, destination: u16, position: usize) {
        self.draw_other_side(position, |this, position| {
            this.draw_south_door(kind, DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[position] / 2);
        });
        self.draw_plain_north_door(kind, destination);
    }

    fn draw_low_south_door(&mut self, kind: u8, destination: u16) {
        let becomes = LOW_ONE_WAY_SHUTS;
        let Some(source) = self.prepare_door(door::SOUTH, kind, destination, &becomes) else {
            return;
        };
        let base = usize::from(destination) + DOWN;
        for (column, row, tile) in columns(&source, DEEP) {
            if row == DEEP - 1 {
                self.set_bg2(base + xy(column, row), tile);
            } else {
                self.set_bg1(base + xy(column, row), tile);
            }
        }
        self.raise_to_edge(door::SOUTH, destination.wrapping_add((DOWN * BLOCK) as u16));
        self.door_prioritize_cur_door();
    }

    fn draw_low_north_door(&mut self, kind: u8, destination: u16, position: usize) {
        if kind != door::LOW_WARP {
            self.draw_other_side(position, |this, position| {
                this.draw_low_south_door(kind, DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[position] / 2);
            });
        }
        let becomes = LOW_ONE_WAY_OPENS;
        let Some(source) = self.prepare_door(door::NORTH, kind, destination, &becomes) else {
            return;
        };
        let base = usize::from(destination);
        for (column, row, tile) in columns(&source, DEEP) {
            if row == 0 {
                self.set_bg2(base + xy(column, row), tile);
            } else {
                self.set_bg1(base + xy(column, row), tile);
            }
        }
        if kind != door::LOW_WARP {
            self.raise_to_edge(door::NORTH, destination);
        }
        self.door_prioritize_cur_door();
    }

    fn draw_curtain(&mut self, destination: u16) {
        let picture = match self.list_door(door::NORTH, door::CURTAIN, destination) {
            Some(kind) => DOOR_TYPE_SRC_DATA[usize::from(kind >> 1)].into(),
            None => tiles::OPEN_CURTAIN,
        };
        let source = self.tiles(picture);
        let destination = self.dsto_ptr(destination);
        self.room_draw_4x4(&source, destination);
    }

    fn draw_stairs_door(&mut self, kind: u8, destination: u16) {
        let slot = usize::from(self.game.room().door >> 1);
        let doors = self.game.doors_mut();
        doors.directions[slot] = door::NORTH.into();
        doors.places[slot] = destination.wrapping_mul(2);
        doors.kinds[slot] = numbered(slot, kind);
        if self.game.room().open_doors_around & UPPER_BITMASKS[slot % OTHER_SIDE] != 0 {
            self.game.room_mut().door = self.game.room().door.wrapping_add(2);
            return;
        }
        if kind < door::LOW_STAIRS {
            self.draw_plain_north_door(kind, destination);
            return;
        }
        let Some(source) = self.prepare_door(door::NORTH, kind, destination, &[]) else {
            return;
        };
        for (column, row, tile) in columns(&source, DEEP) {
            self.set_bg1(usize::from(destination) + xy(column, row), tile);
        }
        self.door_prioritize_cur_door();
    }

    fn draw_burst_side(&mut self, source: &[u16], destination: usize) {
        for (column, row, tile) in columns(source, burst::TALL) {
            self.set_tile(destination + xy(column, row), tile);
        }
    }

    fn draw_burst_wall_half(&mut self, pictures: &[u16], destination: u16) {
        let picture = usize::from(pictures[burst::PICTURE]);
        let source = self.object_data::<{ burst::TILES }>(picture);
        let first = self.dsto_ptr(destination);
        self.draw_burst_side(&source[..burst::SIDE], first);
        let middle = destination.wrapping_add(2);
        for column in 0..burst::GAP {
            for row in 0..burst::TALL {
                self.set_bg2(usize::from(middle) + xy(column, row), source[burst::SIDE]);
            }
        }
        let last = self.dsto_ptr(middle.wrapping_add(burst::GAP as u16));
        self.draw_burst_side(&source[burst::SIDE + 1..], last);
    }

    fn draw_burst_wall(&mut self, position: usize) {
        /// From the corner of the gap to its door.
        const TO_DOOR: u16 = 10;
        /// What a room does that leads to such a wall.
        const BURSTS: [u8; 3] = [
            tag::PLATE_BURSTS_WALL,
            tag::RULER_LEAVES_PRIZE,
            tag::LEVER_BURSTS_WALL,
        ];
        let destination = DOOR_BLAST_WALL_UP_DSTS[position] / 2;
        let slot = usize::from(self.game.room().door >> 1);
        let doors = self.game.doors_mut();
        doors.places[slot] = destination.wrapping_add(TO_DOOR).wrapping_mul(2);
        doors.kinds[slot] = numbered(slot, door::WALL);
        if self.game.room().open_doors_around & UPPER_BITMASKS[slot % OTHER_SIDE] == 0 {
            self.game.doors_mut().directions[slot] = door::NORTH.into();
            self.game.room_mut().door = self.game.room().door.wrapping_add(2);
            return;
        }
        let tag_slot = usize::from(!BURSTS.contains(&self.game.room().tags[0]));
        self.game.room_mut().tags[tag_slot] = 0;
        self.game.room_mut().is_tall = 2;
        self.game.room_mut().blown_wall_y = 1;
        self.draw_burst_wall_half(&DOOR_TYPE_SRC_DATA2, destination);
        self.game.room_mut().door = self.game.room().door.wrapping_add(2);
        self.game.room_mut().is_tall_anyway |= 2;
        let below = destination.wrapping_add((DOWN * burst::TALL) as u16);
        self.draw_burst_wall_half(&DOOR_TYPE_SRC_DATA, below);
    }

    fn record_exit(&mut self, destination: u16) {
        let doors = self.game.doors_mut();
        doors.exits[usize::from(doors.exits_end / 2)] = destination.wrapping_mul(2);
        doors.exits_end = doors.exits_end.wrapping_add(2);
    }

    fn draw_door_north(&mut self, kind: u8, position: usize) {
        const BEHIND: u16 = DOWN as u16 * 2 - 1;
        let destination = DOOR_POSITION_TO_TILEMAP_OFFS_UP[position] / 2;
        match kind {
            door::WALL => self.draw_burst_wall(position),
            door::CHANGES_LAYER => self.mark_layer_door(destination.wrapping_sub(BEHIND)),
            door::CURTAIN => self.draw_curtain(destination),
            door::ENTRANCE => no_entrance_inside(),
            door::CHANGES_PALACE => self.mark_palace_door(destination.wrapping_sub(BEHIND)),
            door::LEADS_OUT => self.record_exit(destination),
            door::STAIRS..=door::LAST_STAIRS => self.draw_stairs_door(kind, destination),
            door::LOW.. => self.draw_low_north_door(kind, destination, position),
            _ => {
                if kind == door::PLAIN_IN_FRONT {
                    self.raise_doorway_down(usize::from(destination & !HALF_ROWS));
                }
                self.draw_north_door(kind, destination, position);
                if kind == door::UNDER_WATERFALL {
                    self.door_prioritize_cur_door();
                }
            }
        }
    }

    /// The tile on the front layer shows the one in the same place on the back layer
    /// in its own colors.
    fn copy_to_back(&mut self, position: usize) {
        const IN_FRONT: u16 = 0x2000;
        let tile = self.bg1_tile(TileWordIndex::new(position));
        self.set_bg2(position, tile | IN_FRONT);
    }

    fn draw_large_exit(&mut self, destination: u16) -> usize {
        /// The exit is wider than a door on both sides, and begins above it.
        const CORNER: u16 = (DOWN * BLOCK + TRIO) as u16;
        let source = self.tiles(tiles::LARGE_EXIT);
        let corner = usize::from(destination.wrapping_sub(CORNER));
        self.room_draw_some_big_decors(LARGE_EXIT_WIDE, &source, corner);
        corner
    }

    fn draw_door_south(&mut self, kind: u8, position: usize) {
        const BEHIND: u16 = (DOWN * BLOCK) as u16 + 1;
        const LAST_ROW: usize = 7;
        let destination = DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[position] / 2;
        match kind {
            door::CHANGES_LAYER => self.mark_layer_door(destination.wrapping_add(BEHIND)),
            door::ENTRANCE => no_entrance_inside(),
            door::CHANGES_PALACE => self.mark_palace_door(destination.wrapping_add(BEHIND)),
            door::LEADS_OUT => self.record_exit(destination),
            door::LOW.. => self.draw_low_south_door(kind, destination),
            door::LARGE_EXIT => {
                self.list_door(door::SOUTH, kind, destination);
                self.draw_large_exit(destination);
            }
            door::LARGE_EXIT_BELOW => {
                let destination = destination | ON_FRONT;
                self.list_door(door::SOUTH, kind, destination);
                let corner = self.draw_large_exit(destination);
                let last = corner - usize::from(ON_FRONT) + DOWN * LAST_ROW;
                for column in 0..LARGE_EXIT_WIDE {
                    self.copy_to_back(last + column);
                }
            }
            door::CAVE_EXIT | door::CAVE_EXIT_IN_FRONT | door::CAVE_EXIT_BELOW => {
                let on_layer = if kind == door::CAVE_EXIT_BELOW {
                    destination | ON_FRONT
                } else {
                    destination
                };
                if kind != door::CAVE_EXIT {
                    self.raise_doorway_down(usize::from(on_layer) + DOWN * BLOCK);
                }
                self.list_door(door::SOUTH, kind, on_layer);
                let source = self.tiles(tiles::CAVE_EXIT);
                let pointer = self.dsto_ptr(on_layer);
                self.room_draw_4x4(&source, pointer);
                if kind == door::CAVE_EXIT_BELOW {
                    for column in 0..BLOCK {
                        self.copy_to_back(usize::from(destination) + xy(column, TRIO));
                    }
                }
            }
            _ => self.draw_south_door(kind, destination),
        }
    }

    /// Draws a door of a room's description: its kind, its place in the wall, and the
    /// wall.
    pub fn room_data_draw_object_door(&mut self, descriptor: u16) {
        const PLACES: u8 = 16;
        let [place, kind] = descriptor.to_le_bytes();
        let position = usize::from(place / PLACES);
        match place % door::WAYS as u8 {
            door::NORTH => self.draw_door_north(kind, position),
            door::SOUTH => self.draw_door_south(kind, position),
            door::WEST => self.draw_door_west(kind, position),
            _ => self.draw_door_east(kind, position),
        }
    }

    /// Draws one of the pictures of a door that is listed.
    pub(super) fn draw_door_picture(&mut self, direction: u8, picture: u16, door: usize) {
        let source = self.object_data::<TILES>(usize::from(picture));
        let place = usize::from(self.game.doors().places[door]) / 2;
        let (first, tall) = match direction {
            door::NORTH => (0, DEEP),
            door::SOUTH => (DOWN, DEEP),
            door::WEST => (0, WIDE),
            _ => (1, WIDE),
        };
        for (column, row, tile) in columns(&source, tall) {
            self.set_bg2(place + first + xy(column, row), tile);
        }
    }

    fn door_prioritize_cur_door(&mut self) {
        let index = usize::from(self.game.room().door >> 1) - 1;
        self.game.doors_mut().places[index] |= ON_FRONT * 2;
    }

    fn mark_palace_door(&mut self, destination: u16) {
        let room = self.game.room_mut();
        room.palace_toggles[usize::from(room.palace_toggles_end / 2)] = destination;
        room.palace_toggles_end = room.palace_toggles_end.wrapping_add(2);
    }

    fn mark_layer_door(&mut self, destination: u16) {
        let room = self.game.room_mut();
        room.floor_toggles[usize::from(room.floor_toggles_end / 2)] = destination;
        room.floor_toggles_end = room.floor_toggles_end.wrapping_add(2);
    }

    /// Adds a door to those of the room. Gives the kind that it looks like, and nothing
    /// if it is an open way.
    pub(super) fn list_door(&mut self, direction: u8, kind: u8, destination: u16) -> Option<u8> {
        /// The first doors of a room are remembered once they are open.
        const REMEMBERED: usize = 4;
        let slot = usize::from(self.game.room().door >> 1);
        let doors = self.game.doors_mut();
        doors.directions[slot] = u16::from(direction);
        doors.places[slot] = destination.wrapping_mul(2);
        doors.kinds[slot] = numbered(slot, kind);

        let mut looks_like = kind;
        let side = slot % OTHER_SIDE;
        if side < REMEMBERED && self.game.room().open_doors_around & UPPER_BITMASKS[side] != 0 {
            let is_shutter = is_shutter(kind);
            if !(is_shutter && self.game.room().trapdoors_down != 0) {
                looks_like = DOOR_TYPE_REMAP[usize::from(kind >> 1)];
                if !is_shutter
                    && kind >= door::INVISIBLE
                    && kind != door::LOW
                    && kind != door::LOW_WARP
                {
                    self.game.room_mut().open_doors |= UPPER_BITMASKS[slot];
                }
            }
        }
        self.game.room_mut().door = (slot as u16).wrapping_mul(2).wrapping_add(2);

        if looks_like == door::CURTAIN || looks_like == door::UNDER_WATERFALL {
            return None;
        }
        if kind != door::INVISIBLE {
            return Some(looks_like);
        }
        self.game.room_mut().invisible_door = numbered(slot, direction).wrapping_mul(2);
        self.game.room_mut().open_doors_around |= UPPER_BITMASKS[slot];
        Some(door::PLAIN)
    }
}

const LARGE_EXIT_WIDE: usize = 10;

/// What doors become that are shut from one side only.
const ONE_WAY_SHUTS: [(u8, u8); 2] = [
    (door::ONE_WAY, door::SHUTTER),
    (door::ONE_WAY_BACK, door::PLAIN),
];
const LOW_ONE_WAY_SHUTS: [(u8, u8); 2] = [
    (door::LOW_ONE_WAY, door::LOW_SHUTTER),
    (door::LOW_ONE_WAY_BACK, door::LOW),
];
const LOW_ONE_WAY_OPENS: [(u8, u8); 2] = [
    (door::LOW_ONE_WAY, door::LOW),
    (door::LOW_ONE_WAY_BACK, door::LOW_SHUTTER),
];

/// Shutters open and shut by themselves.
pub(super) fn is_shutter(kind: u8) -> bool {
    kind == door::SHUTTER || kind == door::LOW_SHUTTER
}

/// The original has no such doors within rooms.
fn no_entrance_inside() {
    panic!("an entrance cannot be the door of a room");
}
