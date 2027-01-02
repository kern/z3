//! Doors that open, close, lock and burst.

use super::attributes::LEADS_WHERE;
use super::door_pictures::is_shutter;
use super::names::*;
use super::shapes::tiles;
use super::*;
use crate::words::{NOWHERE, ROOM_DOTS, TILE, ground, noise, scene};

/// A wall that burst has two halves, with so many rows in all.
const BURST_TALL: usize = 12;
/// Tiles in two columns of it.
const BURST_SIDE: usize = BURST_TALL * 2;
/// Turns in which a door is half open, open, and done.
const HALF_OPEN: u16 = 2;

impl<'a, 'h, H: DungeonHooks> Dungeon<'a, 'h, H> {
    pub(super) fn door_kind(&self, door: usize) -> u8 {
        self.game.doors().kinds[door] as u8 & door::KIND
    }

    /// What a door looks like. One that is open now looks like another kind.
    #[must_use]
    pub fn get_door_graphics_index(&self, door: usize, raw_door: usize) -> u8 {
        let kind = self.door_kind(door);
        if self.game.room().open_doors_around & UPPER_BITMASKS[raw_door] != 0 {
            DOOR_TYPE_REMAP[usize::from(kind >> 1)]
        } else {
            kind
        }
    }

    fn draw_still_door(&mut self, direction: u8, door: usize, raw_door: usize) {
        let kind = self.get_door_graphics_index(door, raw_door);
        let picture = DOOR_PICTURES[usize::from(direction)][usize::from(kind >> 1)];
        self.draw_door_picture(direction, picture, door);
    }

    /// Draws a door as it is now: shut, open or in between.
    fn draw_moving_door(&mut self, direction: u8, door: usize, raw_door: usize) {
        /// From the pictures of most doors to those of doors on the front layer.
        const LOW_DOORS: u16 = 4;
        let kind = self.door_kind(door);
        let mut frame = self.game.room().door_counter;
        if frame == 0 || frame == DOOR_MOVED {
            self.draw_still_door(direction, door, raw_door);
            return;
        }
        let is_low_north =
            direction == door::NORTH && matches!(kind, door::LOW_STAIRS | door::LAST_STAIRS);
        if kind >= door::LOW_LOCKED || is_low_north {
            frame = frame.wrapping_add(LOW_DOORS);
        }
        if is_shutter(kind) {
            frame = frame.wrapping_add(2);
        }
        let picture = DOORS_HALF_OPEN[usize::from(direction)][usize::from(frame >> 1)];
        self.draw_door_picture(direction, picture, door);
    }

    /// Where the other side of a door is, if it is in the middle of a room.
    fn other_side(&self, direction: u8, door: usize) -> Option<(u8, u16)> {
        /// From one side to the other, in bytes: rows or columns between them, and how
        /// many more there are on the front layer.
        const DOWN_TO: u16 = DOWN as u16 * 2 * 10;
        const LOW_DOWN_TO: u16 = DOWN as u16 * 2 * 6;
        const ACROSS_TO: u16 = 2 * 8;
        const LOW_ACROSS_TO: u16 = 2 * 6;
        /// The first door in the middle, seen from the south.
        const FIRST_SOUTH: usize = 9;
        /// Doors of all rows have the same place within so many.
        const COLUMNS: u16 = DOWN as u16 * 2 * 16;
        let place = self.game.doors().places[door];
        let is_low = self.door_kind(door) >= door::LOW_LOCKED;
        let down = DOWN_TO + if is_low { LOW_DOWN_TO } else { 0 };
        let across = ACROSS_TO + if is_low { LOW_ACROSS_TO } else { 0 };
        match direction {
            door::NORTH if place & PLACE >= DOOR_POSITION_TO_TILEMAP_OFFS_UP[OUTER_DOORS] => {
                Some((door::SOUTH, place.wrapping_sub(down)))
            }
            door::SOUTH if place & PLACE < DOOR_POSITION_TO_TILEMAP_OFFS_DOWN[FIRST_SOUTH] => {
                Some((door::NORTH, place.wrapping_add(down)))
            }
            door::WEST if place % COLUMNS >= DOOR_POSITION_TO_TILEMAP_OFFS_LEFT[OUTER_DOORS] => {
                Some((door::EAST, place.wrapping_sub(across)))
            }
            door::EAST if place % COLUMNS < DOOR_POSITION_TO_TILEMAP_OFFS_RIGHT[OUTER_DOORS] => {
                Some((door::WEST, place.wrapping_add(across)))
            }
            _ => None,
        }
    }

    /// Gives the way that a door leads, and notes that it is the one that moves.
    fn begin_door(&mut self, door: usize) -> u8 {
        self.game.room_mut().door = (door * 2) as u16;
        self.game.room_mut().opening_door = (door * 2) as u16;
        (self.game.doors().directions[door] % door::WAYS) as u8
    }

    /// Draws a door that moves from both of its sides.
    fn draw_door_opening_step1(&mut self, door: usize, mut transfer: usize) -> usize {
        let direction = self.begin_door(door);
        let (other, raw_door) = (door ^ OTHER_SIDE, door % OTHER_SIDE);
        if let Some((other_direction, place)) = self.other_side(direction, door) {
            self.draw_moving_door(other_direction, other, raw_door);
            transfer =
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, place);
            self.dungeon_load_single_door_attribute(other);
        }
        self.draw_moving_door(direction, door, raw_door);
        transfer
    }

    fn draw_shutter_door_steps(&mut self, door: usize) {
        let direction = self.begin_door(door);
        self.draw_moving_door(direction, door, door);
    }

    pub fn draw_eye_watch_door(&mut self, door: usize) {
        let direction = self.begin_door(door);
        self.draw_still_door(direction, door, door);
    }

    pub fn dungeon_load_toggle_door_attr_other_entry(&mut self, door: usize) {
        self.dungeon_load_single_door_attribute(door);
        self.dungeon_load_single_door_tile_attribute();
    }

    /// Lets the hero use the stairs behind doors that are open now.
    fn draw_completely_open_door(&mut self) {
        let first = self.game.stairs().end(StairKind::UpNorth);
        let number = first / 2;
        let mut marker =
            ground::both(ground::LEADS_UP).wrapping_add(number.wrapping_mul(ground::NEXT));
        let mut offset = self.open_stairs(
            first,
            StairKind::UpSpiral,
            ground::SPIRAL_STAIRS,
            &mut marker,
        );
        offset = self.open_stairs(
            offset,
            StairKind::UpSpiralInFront,
            ground::SPIRAL_STAIRS_IN_FRONT,
            &mut marker,
        );
        // Those without doors between them count too.
        let down = self.game.stairs().end(StairKind::DownSouth);
        let up = self.game.stairs().end(StairKind::UpStraightSouth);
        let skipped = |from: u16, to: u16| (to.wrapping_sub(from) / 2).wrapping_mul(ground::NEXT);
        marker = marker.wrapping_add(skipped(offset, up));
        marker = (marker & ground::both(LEADS_WHERE)) | ground::both(ground::LEADS_DOWN);
        marker = marker.wrapping_add(skipped(up, down));
        offset = self.open_stairs(
            down,
            StairKind::DownSpiral,
            ground::SPIRAL_STAIRS,
            &mut marker,
        );
        self.open_stairs(
            offset,
            StairKind::DownSpiralInFront,
            ground::SPIRAL_STAIRS_IN_FRONT,
            &mut marker,
        );
    }

    fn open_stairs(
        &mut self,
        mut offset: u16,
        kind: StairKind,
        stairs: u8,
        marker: &mut u16,
    ) -> u16 {
        while offset != self.game.stairs().end(kind) {
            let position = usize::from(self.game.stairs().places[usize::from(offset / 2)]);
            self.write_rows(position, [ground::both(stairs), *marker, 0, 0]);
            offset = offset.wrapping_add(2);
            *marker = marker.wrapping_add(ground::NEXT);
        }
        offset
    }

    pub fn dungeon_opening_locked_door_combined(&mut self, skip_animation: bool) {
        const SHOWS_HALF: u16 = 4;
        const SHOWS_OPEN: u16 = 12;
        const DONE: u16 = 16;
        if skip_animation {
            self.game.room_mut().door_step = DONE;
        } else {
            let step = self.game.room().door_step.wrapping_add(1);
            self.game.room_mut().door_step = step;
            if step != SHOWS_HALF && step != SHOWS_OPEN {
                if step != DONE {
                    return;
                }
            } else if step == SHOWS_HALF {
                self.game.room_mut().door_counter = HALF_OPEN;
                let door = usize::from(
                    self.collision_attribute(TileWordIndex::new(usize::from(
                        self.game.room().door_position,
                    ))) & ground::WHICH,
                );
                let transfer = self.draw_door_opening_step1(door, 0);
                let position = self.game.doors().places[door];
                self.hooks
                    .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
                self.game.sounds_mut().effect_b = noise::DOOR_OPENS;
                self.game.display_mut().pending_tile_edits = 1;
                return;
            }
        }
        let door_attribute = self.collision_attribute(TileWordIndex::new(usize::from(
            self.game.room().door_position,
        )));
        if self.game.room().door_step == SHOWS_OPEN || skip_animation {
            let mask = UPPER_BITMASKS[usize::from(door_attribute) % OTHER_SIDE];
            self.game.room_mut().open_doors_around |= mask;
            self.game.room_mut().open_doors |= mask;
            self.game.room_mut().door_counter = DOOR_MOVED;
            let door = usize::from(door_attribute & ground::WHICH);
            let transfer = self.draw_door_opening_step1(door, 0);
            let position = self.game.doors().places[door];
            self.hooks
                .dungeon_prep_overlay_transfer_next(&mut self.game, transfer, position);
            self.game.sounds_mut().effect_b = noise::DOOR_OPENS;
            self.game.display_mut().pending_tile_edits = 1;
        }
        if self.game.room().door_step == DONE {
            let door = usize::from(door_attribute & ground::WHICH);
            self.dungeon_load_toggle_door_attr_other_entry(door);
            if door_attribute >= ground::DOOR {
                let door_type = self.game.doors().kinds[door] as u8;
                if (door::STAIRS..=door::LAST_STAIRS).contains(&door_type) {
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
        const MOVES: u16 = 4;
        const IS_THERE: u16 = 8;
        const DONE: u16 = 16;
        const DOORS: u16 = 12;
        let mut transfer = 0usize;
        let mut frame = HALF_OPEN;
        let step = self.game.room().door_step.wrapping_add(1);
        self.game.room_mut().door_step = step;
        if step != MOVES {
            frame = if self.game.room().trapdoors_down != 0 {
                0
            } else {
                DOOR_MOVED
            };
            if step != IS_THERE {
                if step != DONE {
                    return;
                }
                self.game.scene_mut().step = 0;
                self.game.display_mut().pending_tile_edits = 0;
                return;
            }
        }
        self.game.room_mut().door_counter = frame;
        let mut current = 0u16;
        while current != DOORS * 2 {
            self.game.room_mut().door_position = current;
            let door = usize::from(current >> 1);
            if is_shutter(self.door_kind(door)) {
                let mask = UPPER_BITMASKS[door];
                let down = self.game.room().trapdoors_down != 0;
                let opened = self.game.room().open_doors_around & mask != 0;
                if down == opened {
                    if step == IS_THERE {
                        self.game.sounds_mut().effect_b = if down {
                            noise::DOOR_SHUTS
                        } else {
                            noise::DOOR_OPENS
                        };
                        self.game.room_mut().open_doors_around ^= mask;
                    }
                    self.draw_shutter_door_steps(door);
                    let position = self.game.doors().places[door];
                    transfer = self.hooks.dungeon_prep_overlay_transfer_next(
                        &mut self.game,
                        transfer,
                        position,
                    );
                    if step == IS_THERE {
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
            if step != DONE {
                return;
            }
        }
        self.game.scene_mut().step = 0;
        self.game.display_mut().pending_tile_edits = 0;
    }

    /// Draws how wide the gap in a wall is by now.
    fn door_blast_wall_exploding_draw(&mut self, destination: usize) {
        let source = self.object_data::<{ BURST_SIDE * 2 + 1 }>(tiles::BURST_WALL);
        self.draw_burst_columns(destination, &source[..BURST_SIDE]);
        let gap = usize::from(self.game.room().blown_wall_step.wrapping_sub(1));
        let first = destination + 2;
        for column in first..first + gap {
            self.draw_burst_columns(column, &[source[BURST_SIDE]; BURST_TALL]);
        }
        self.draw_burst_columns(first + gap, &source[BURST_SIDE + 1..]);
    }

    fn draw_burst_columns(&mut self, destination: usize, source: &[u16]) {
        for (column, tiles) in source.as_chunks::<BURST_TALL>().0.iter().enumerate() {
            for (row, &tile) in tiles.iter().enumerate() {
                self.set_bg2(destination + xy(column, row), tile);
            }
        }
    }

    pub fn dungeon_clear_away_exploding_wall(&mut self) {
        /// The hero and all others wait, and the gap grows once in so many turns.
        const WAITS: u8 = 6;
        /// How wide the gap gets.
        const WIDEST: u16 = 21;
        const SHOWS_STRIPS: u8 = 3;
        self.game.hero_mut().is_held = WAITS;
        self.game.cast_mut().are_paused = WAITS;
        if self.game.shared::<WallBlast>().frames[0] != WAITS {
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
        self.game.set_u16(at::HOLD_SCREEN_UPDATES, NOWHERE);
        let width = self.game.room().blown_wall_step.wrapping_add(2);
        self.game.room_mut().blown_wall_step = width;
        if width == WIDEST {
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
        self.game.display_mut().pending_tile_edits = SHOWS_STRIPS;
    }

    pub fn change_door_to_switch(&mut self) {
        assert_eq!(self.game.room().never_set, 0);
    }

    pub(super) fn open_key_door(&mut self, door: usize, position: u16) {
        const HEARD_FROM: [u8; door::WAYS as usize] = [0, 0, noise::LEFT, noise::RIGHT];
        self.game.room_mut().door_step = 0;
        self.game.room_mut().door_position = position;
        self.game.scene_mut().step = busy::OPENS_DOOR;
        let way = usize::from(self.game.doors().directions[door] % door::WAYS);
        self.game.sounds_mut().effect_b = noise::KEY_TURNS | HEARD_FROM[way];
    }

    pub fn bomb_check_for_destructibles(&mut self, x: u16, y: u16, debris: u8) {
        /// It looks at places that are two tiles apart, in rows with as much between them.
        const PROBES: usize = 3;
        const APART: i32 = 2;
        const DOTS: u16 = ROOM_DOTS - TILE;
        if self.game.scene().module != scene::INDOORS {
            self.hooks.overworld_bomb_tiles_32x32(&mut self.game, x, y);
            return;
        }
        // At the top of a room this looks just before the start of the map.
        let mut position =
            i32::from((y & DOTS) * TILE + (x & DOTS) / TILE) - APART * xy(1, 1) as i32;
        for _ in 0..PROBES {
            for probe in 0..PROBES {
                let attribute = DungeonAttributes::read_near(&self.game, position);
                if attribute == ground::CRACKED_FLOOR {
                    if let Some(bombed) =
                        self.game.quest().bombed_floor_flag(self.game.room().number)
                    {
                        self.game.room_mut().progress |= bombed;
                    }
                    let mut point = (0, 0);
                    self.draw_lightened_hole(0, 0, &mut point);
                    self.game.sounds_mut().effect_b = noise::SECRET;
                    return;
                }
                if attribute & ground::GROUP == ground::DOOR {
                    let door = usize::from(attribute & ground::WHICH);
                    if !matches!(
                        self.door_kind(door),
                        door::CRACKED | door::CRACKED_TOO | door::BOMBED_OPEN
                    ) {
                        return;
                    }
                    self.game.room_mut().door_position = position as u16;
                    self.door_falls_apart(door, debris.into());
                    self.game.sounds_mut().effect_b = noise::SECRET;
                    self.game.scene_mut().step = busy::BREAKS_WALL;
                    return;
                }
                if probe != PROBES - 1 {
                    position += APART;
                }
            }
            position += APART * DOWN as i32 - APART * (PROBES as i32 - 1);
        }
    }

    /// Where a place of a list is in the land. Lists count bytes, two for each tile.
    pub(super) fn dots_of(&self, place: u16) -> (u16, u16) {
        let place = place / 2 % Tiles::FRONT as u16;
        let (column, row) = (place % DOWN as u16, place / DOWN as u16);
        (
            (column * TILE).wrapping_add(self.game.room().corner_x),
            (row * TILE).wrapping_add(self.game.room().corner_y),
        )
    }

    /// Lets pieces of a door fly from where it is.
    pub(super) fn door_falls_apart(&mut self, door: usize, debris: usize) {
        let (x, y) = self.dots_of(self.game.doors().places[door]);
        let doors = self.game.doors_mut();
        (doors.debris_x[debris], doors.debris_y[debris]) = (x, y);
        doors.debris_directions[debris] = (doors.directions[door] % door::WAYS) as u8;
    }

    /// Lists the columns of a burst wall that the screen is to show anew. Once the gap
    /// is wide only its two sides change.
    pub fn clear_and_stripe_exploding_wall(&mut self, mut destination: u16) {
        /// A strip of tiles has its place first, and then how many bytes follow, in the
        /// upper half, and how they are laid out: in a column.
        const HEAD: usize = 4;
        const IN_COLUMN: u16 = 0x80;
        /// Two strips for each column: the lower one is in another screen.
        const UPPER: usize = 5;
        const LOWER_SCREEN: u16 = 0x4a0;
        const STRIP: usize = HEAD * 2 + BURST_TALL * 2;
        /// Columns on a side of the gap, and where the other side is far enough away.
        const SIDE: u16 = 3;
        const TWO_SIDES: u16 = 8;
        /// Places in the list of steps to the other side: eight for walls in the south.
        const STEPS: usize = 8;
        let door = usize::from(self.game.room().door >> 1);
        let leads_down = self.game.doors().directions[door] & 2 == 0;
        let mode = IN_COLUMN | u16::from(leads_down);
        let all = self.game.room().blown_wall_step.wrapping_add(SIDE);
        let has_two_sides = (all.wrapping_sub(TWO_SIDES) as i16) >= 0;

        let mut upload = 0;
        let mut add_columns = |this: &mut Self, first: u16, count: u16| {
            for column in 0..count {
                let column = first.wrapping_add(column);
                let tiles: [u16; BURST_TALL] = core::array::from_fn(|row| {
                    this.bg2_tile(TileWordIndex::new(usize::from(column) + xy(0, row)))
                });
                let place = Self::dungeon_map_canvas_addr_no_swap(column);
                let lower = upload + HEAD + UPPER * 2;
                let edits = this.game.edits_mut();
                for (at, place, tiles) in [
                    (upload, place, &tiles[..UPPER]),
                    (lower, place.wrapping_add(LOWER_SCREEN), &tiles[UPPER..]),
                ] {
                    let bytes = tiles.len() as u8 * 2;
                    edits.set_strip_word(at, place);
                    edits.set_strip_word(at + 2, mode | u16::from_le_bytes([0, bytes]));
                    for (row, &tile) in tiles.iter().enumerate() {
                        edits.set_strip_word(at + HEAD + row * 2, tile);
                    }
                }
                upload += STRIP;
            }
        };
        if has_two_sides {
            add_columns(self, destination, SIDE);
            let size = usize::from(all.wrapping_sub(SIDE * 2) >> 1) - 1;
            let step = BLAST_WALL_TAB2[size + if leads_down { 0 } else { STEPS }] >> 1;
            destination = destination.wrapping_add(SIDE).wrapping_add(step);
            add_columns(self, destination, SIDE);
        } else {
            add_columns(self, destination, all);
        }
        self.game.edits_mut().set_strip_word(upload, NOWHERE);
    }
}
