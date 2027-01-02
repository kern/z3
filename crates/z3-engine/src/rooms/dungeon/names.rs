//! Names for the numbers that much of a room's code shares.

use super::xy;
use crate::words::ROOM_DOTS;

/// A tile has a picture, and says whether it is mirrored.
pub(super) const PICTURE: u16 = 0x3ff;
pub(super) const MIRRORED: u16 = 0x4000;
/// A place with this bit is on the front layer.
pub(super) const ON_FRONT: u16 = 0x1000;
/// The first row has this number while objects go to the back layer.
pub(super) const BACK_ROWS: u16 = 0x4000;
/// A place in a layer, without what else its number says.
pub(super) const PLACE: u16 = 0x1fff;

/// Steps from a tile to one that is below it, or askew.
pub(super) const DOWN: usize = xy(0, 1);
pub(super) const DOWN_RIGHT: usize = DOWN + 1;
pub(super) const UP_RIGHT: isize = 1 - DOWN as isize;

/// Most objects are made of blocks with sides of so many tiles, and some of trios.
pub(super) const BLOCK: usize = 4;
pub(super) const TRIO: usize = 3;
/// Tiles in a floor pattern, which is half as tall as a block.
pub(super) const PATTERN: usize = BLOCK * 2;

/// What has happened in a room: its water was let in or out, something in it was
/// solved, and its ruler is gone.
pub(super) const WATER_MOVED: u16 = 0x800;
pub(super) const SOLVED: u16 = 0x1000;
pub(super) const RULER_GONE: u16 = 0x8000;
/// The history of a room has this bit once its water was let out.
pub(super) const DRAINED: u16 = 0x100;

/// What a room does: fills with water, or drains once someone finds out how.
pub(super) const FILLS: u8 = tag::WATER_ON;
pub(super) const DRAINS: u8 = tag::WAS_DRAINED;

/// Rows and columns within the half of a room that a place is in.
pub(super) const HALF_ROWS: u16 = 31 * DOWN as u16;
pub(super) const HALF_COLUMNS: u16 = 31;
/// Doors are seen from both of their sides: the other side has a number that is so
/// much higher, or lower.
pub(super) const OTHER_SIDE: usize = 8;
/// Doors of one wall before those in the middle of the room.
pub(super) const OUTER_DOORS: usize = 6;
/// Steps of one that opens, or shuts.
pub(super) const DOOR_MOVED: u16 = 4;

/// What a room is busy with. While it is, nobody in it moves.
pub(super) mod busy {
    /// The hero goes to another part of the room, or to the next room.
    pub const CHANGES_PARTS: u8 = 1;
    pub const CHANGES_ROOMS: u8 = 2;
    pub const CHANGES_FLOOR: u8 = 3;
    pub const OPENS_DOOR: u8 = 4;
    pub const MOVES_SHUTTERS: u8 = 5;
    pub const TAKES_WIDE_STAIRS: u8 = 6;
    pub const FALLS_INTO_ROOM: u8 = 7;
    pub const TAKES_STEPS_NORTH: u8 = 8;
    pub const BREAKS_WALL: u8 = 9;
    pub const CHANGES_LIGHT: u8 = 10;
    pub const DRAINS_POOL: u8 = 11;
    pub const FLOODS_ROOM: u8 = 12;
    pub const FLOODS_DAM: u8 = 13;
    pub const TAKES_SPIRAL_STAIRS: u8 = 14;
    pub const LIGHTENS: u8 = 15;
    pub const TAKES_STEPS_SOUTH: u8 = 16;
    /// The first kind of straight stairs has no use.
    pub const TAKES_STAIRS: u8 = 17;
    pub const TAKES_STAIRS_NORTH: u8 = 18;
    pub const TAKES_STAIRS_SOUTH: u8 = 19;
    pub const CLIMBS_OUT: u8 = 20;
    pub const WARPS: u8 = 21;
    pub const MOVES_PEGS: u8 = 22;
    pub const SINKS_PLATE: u8 = 23;
    pub const LEAVES_BY_MIRROR: u8 = 25;
    pub const BY_THE_QUEST: [u8; 2] = [24, 26];
}

/// What a room waits for, and what it then does.
pub(super) mod tag {
    pub const NOTHING: u8 = 0;
    /// Shutters open, or a chest appears, once all in a part of the room are gone. Each
    /// of these groups has one for each part, one for where the hero is, and the last
    /// one for the whole room.
    pub const BEATEN_FOR_SHUTTERS: u8 = 1;
    pub const WHOLE_ROOM_FOR_SHUTTERS: u8 = 10;
    /// Shutters stay open while a block is where it was pushed to.
    pub const PUSHED_FOR_SHUTTERS: u8 = 11;
    pub const SWITCH_OPENS_BLOCKED_SHUTTERS: u8 = 20;
    pub const PRIZE_OPENS_SHUTTERS: u8 = 21;
    pub const HELD_PLATE_OPENS_SHUTTERS: u8 = 22;
    pub const PLATE_TURNS_SHUTTERS: u8 = 23;
    pub const WATER_OFF: u8 = 24;
    pub const WATER_ON: u8 = 25;
    pub const WATER_GATE: u8 = 26;
    pub const WAS_DRAINED: u8 = 27;
    pub const WALL_GOES_EAST: u8 = 28;
    pub const WALL_GOES_WEST: u8 = 29;
    pub const TORCHES_MOVE_WALL: u8 = 30;
    pub const TORCHES_MOVE_WALL_TOO: u8 = 31;
    /// Walls with this number or a higher one have no layer of their own.
    pub const PLATE_BURSTS_WALL: u8 = 32;
    pub const STAR_1: u8 = 33;
    pub const CHEST_FILLS_PITS: u8 = 34;
    pub const STAR_3: u8 = 35;
    pub const STAR_ONCE: u8 = 36;
    pub const RULER_LEAVES_PRIZE: u8 = 37;
    pub const BEATEN_FREES_BLOCK: u8 = 38;
    pub const PLATE_FOR_CHEST: u8 = 39;
    pub const LEVER_BURSTS_WALL: u8 = 40;
    pub const BEATEN_FOR_CHEST: u8 = 41;
    pub const WHOLE_ROOM_FOR_CHEST: u8 = 50;
    pub const TORCHES_OPEN_SHUTTERS: u8 = 51;
    pub const STAR_6: u8 = 52;
    pub const STAR_8: u8 = 53;
    pub const STAR_10: u8 = 54;
    pub const STAR_12: u8 = 55;
    pub const BY_THE_QUEST: u8 = 56;
    pub const STAR_14: u8 = 57;
    pub const STAR_16: u8 = 58;
    pub const CHEST_FILLS_OTHER_PITS: u8 = 59;
    pub const PUSHED_FOR_CHEST: u8 = 60;
    pub const BY_THE_QUEST_TOO: u8 = 61;
    pub const TORCHES_FOR_CHEST: u8 = 62;
    pub const RULER_COMES_BACK: u8 = 63;
}

/// What is kept of a room in its history: four doors, its progress further down, and
/// the quarters that were seen.
pub(super) const SAVED_DOORS: u16 = 0xf000;
pub(super) const SAVED_PROGRESS: u16 = 0x0ff0;
pub(super) const SAVED_QUARTERS: u16 = 0x000f;
pub(super) const PROGRESS_AT: u16 = 16;

/// The edges of a room.
pub(super) mod edge {
    pub const RIGHT: u8 = 0;
    pub const LEFT: u8 = 1;
    pub const DOWN: u8 = 2;
    pub const UP: u8 = 3;
}

/// The sides of a room, in the order of the camera's targets there.
pub(super) mod leaves {
    pub const DOWN: u8 = 0;
    pub const UP: u8 = 1;
    pub const RIGHT: u8 = 2;
    pub const LEFT: u8 = 3;
}

/// The corner of the room that a place is in, when other bits are left out.
pub(super) const ROOM_CORNER: u16 = !(ROOM_DOTS - 1);

/// The back layer of a room that the front one is blended with, and not only colored.
pub(super) const BLENDS_BOTH: u8 = 2;
/// The back layer shines through, or is water.
pub(super) const SHINES: u8 = 4;
pub(super) const IS_WATER: u8 = 7;

/// Torches after which a room is as bright as it gets.
pub(super) const ALL_LIT: u8 = 3;

/// What the countdown of a fade starts at when colors fade.
pub(super) const FADE_TURNS: u8 = 31;

/// The picture of a room has been drawn when its steps have come this far.
pub(super) const ROOM_IS_DRAWN: u8 = 5;

/// Animated tiles and colors that do not differ from room to room.
pub(super) const ROOM_CHARACTERS: u8 = 10;
pub(super) const ROOM_COLORS: u8 = 10;

/// Rooms lie in rows of so many.
pub(super) const ROOMS_ACROSS: u8 = 16;

/// A torch's place has this bit while it burns. It is the same for what is large.
pub(super) const IS_LIT: u16 = 0x8000;
/// The places of the targets of a moving wall: the column, and the bit of the screen
/// that it is in, which the column runs over into.
pub(super) const SCREEN_COLUMNS: u16 = 31;
pub(super) const NEXT_SCREEN: u16 = SCREEN_COLUMNS + 1;
pub(super) const SCREEN: u16 = 0x400;

/// The kinds of doors. Those with `LOW` are on the front layer.
pub(super) mod door {
    pub const PLAIN: u8 = 0;
    /// Seen before whoever goes through.
    pub const PLAIN_IN_FRONT: u8 = 2;
    pub const CAVE_EXIT_BELOW: u8 = 4;
    pub const ENTRANCE: u8 = 6;
    pub const UNDER_WATERFALL: u8 = 8;
    pub const LARGE_EXIT: u8 = 10;
    pub const LARGE_EXIT_BELOW: u8 = 12;
    pub const CAVE_EXIT: u8 = 14;
    pub const CAVE_EXIT_IN_FRONT: u8 = 16;
    /// Nothing to see: marks a door that leads outdoors.
    pub const LEADS_OUT: u8 = 18;
    pub const CHANGES_PALACE: u8 = 20;
    pub const CHANGES_LAYER: u8 = 22;
    pub const SHUTTER: u8 = 24;
    pub const INVISIBLE: u8 = 26;
    pub const LOCKED: u8 = 28;
    pub const BIG_LOCK: u8 = 30;
    /// Locked, with stairs behind it. The last two are on the front layer.
    pub const STAIRS: u8 = 32;
    pub const LOW_STAIRS: u8 = 36;
    pub const LAST_STAIRS: u8 = 38;
    /// Bombs open these, and running opens the first.
    pub const CRACKED: u8 = 40;
    pub const CRACKED_TOO: u8 = 42;
    pub const BOMBED_OPEN: u8 = 46;
    /// A whole wall that bursts.
    pub const WALL: u8 = 48;
    pub const CURTAIN: u8 = 50;
    /// Shut from one side only: from the south or east, or from the north or west.
    pub const ONE_WAY: u8 = 54;
    pub const ONE_WAY_BACK: u8 = 56;
    pub const LOW: u8 = 64;
    pub const LOW_LOCKED: u8 = 66;
    pub const LOW_SHUTTER: u8 = 68;
    pub const LOW_WARP: u8 = 70;
    pub const LOW_ONE_WAY: u8 = 72;
    pub const LOW_ONE_WAY_BACK: u8 = 74;
    /// Kinds are even.
    pub const KIND: u8 = 0xfe;

    /// The ways that doors lead.
    pub const NORTH: u8 = 0;
    pub const SOUTH: u8 = 1;
    pub const WEST: u8 = 2;
    pub const EAST: u8 = 3;
    pub const WAYS: u16 = 4;
}

/// What a room does until its chest is there.
pub(super) const SHOWS_CHEST: [u8; 3] = [
    tag::PLATE_FOR_CHEST,
    tag::PUSHED_FOR_CHEST,
    tag::TORCHES_FOR_CHEST,
];
pub(super) const SHOWS_CHEST_LATER: core::ops::RangeInclusive<u8> =
    tag::BEATEN_FOR_CHEST..=tag::WHOLE_ROOM_FOR_CHEST;

/// What the engine keeps for things that can be lifted, broken or bombed.
pub(super) mod movable {
    pub const STONE: u16 = 0x1010;
    pub const POT: u16 = 0x1111;
    pub const HEAVY_STONE: u16 = 0x1212;
    pub const LARGE_STONE: [u16; 4] = [0x2020, 0x2121, 0x2222, 0x2323];
    pub const BOMB_FLOOR: [u16; 4] = [0x3030, 0x3131, 0x3232, 0x3333];
    pub const PEG: u16 = 0x4040;
    /// The floor below a pot, and a peg that was struck.
    pub const BELOW_POT: [u16; 4] = [0x0d0e, 0x0d1e, 0x4d0e, 0x4d1e];
    pub const LOW_PEG: [u16; 4] = [0x19d8, 0x19d9, 0x59d8, 0x59d9];
}
