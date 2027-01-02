//! Names for the numbers that the whole engine shares: what the game is doing, what
//! the ground is like, and the sounds.

/// What the game as a whole is doing.
pub mod scene {
    pub const TITLE: u8 = 0;
    pub const CHOOSES_FILE: u8 = 1;
    pub const COPIES_FILE: u8 = 2;
    pub const ERASES_FILE: u8 = 3;
    pub const NAMES_HERO: u8 = 4;
    pub const LOADS_FILE: u8 = 5;
    pub const ENTERS_ROOM: u8 = 6;
    pub const INDOORS: u8 = 7;
    pub const ENTERS_AREA: u8 = 8;
    pub const OUTDOORS: u8 = 9;
    pub const ENTERS_SPECIAL_AREA: u8 = 10;
    pub const SPECIAL_OUTDOORS: u8 = 11;
    /// A text, a map or a menu is open.
    pub const MENU: u8 = 14;
    pub const DARKENS: u8 = 15;
    pub const LIGHTENS: u8 = 16;
    pub const FALLS_INTO_ROOM: u8 = 17;
    pub const HERO_FAINTS: u8 = 18;
    pub const WON_PENDANT: u8 = 19;
    pub const STORY: u8 = 20;
    pub const CHANGES_WORLDS: u8 = 21;
    pub const WON_CRYSTAL: u8 = 22;
    pub const SAVES_AND_QUITS: u8 = 23;
    pub const LAST_RULER_FLEES: u8 = 24;
    pub const ENDS: u8 = 25;
    pub const CREDITS: u8 = 26;
    pub const CHOOSES_START: u8 = 27;
}

/// What the ground is like in one tile.
pub mod ground {
    pub const FLOOR: u8 = 0;
    pub const WALL: u8 = 1;
    /// As solid as a wall: what stands in the way.
    pub const THING: u8 = 2;
    /// Solid on this layer, like the side of steps into water.
    pub const SIDE: u8 = 3;
    pub const DEEP_WATER: u8 = 8;
    /// Water next to the side of steps.
    pub const WATER_SIDE: u8 = 0x0a;
    /// From here to the next one, how the tile is turned matters too.
    pub const SLOPES: u8 = 0x10;
    pub const SLOPES_END: u8 = 0x1c;
    /// Stairs within a room, north and south of their middle.
    pub const WATER_STAIRS: u8 = 0x1d;
    pub const STAIRS_DOWN: u8 = 0x1e;
    pub const STAIRS_UP: u8 = 0x1f;
    pub const WATER_STEPS: u8 = 0x3d;
    pub const STEPS_DOWN: u8 = 0x3e;
    pub const STEPS_UP: u8 = 0x3f;
    pub const PIT: u8 = 0x20;
    pub const STAIR_LANDING: u8 = 0x26;
    /// A plate that holds shutters open while someone stands there, and one that
    /// sinks for good.
    pub const PLATE: u8 = 0x23;
    pub const SWITCH: u8 = 0x24;
    /// A chest that is open, and much else that one can walk up to.
    pub const FURNITURE: u8 = 0x27;
    /// Where stairs to other rooms begin: the first that go up, and the first down.
    pub const LEADS_UP: u8 = 0x30;
    pub const LEADS_DOWN: u8 = 0x34;
    pub const STRAIGHT_STAIRS_NORTH: u8 = 0x38;
    pub const STRAIGHT_STAIRS_SOUTH: u8 = 0x39;
    /// A star that opens pits, as it is at first and once it was stepped on.
    pub const DARK_STAR: u8 = 0x3a;
    pub const STAR: u8 = 0x3b;
    /// The first chest of a room. The others follow.
    pub const CHEST: u8 = 0x58;
    pub const SPIRAL_STAIRS: u8 = 0x5e;
    pub const SPIRAL_STAIRS_IN_FRONT: u8 = 0x5f;
    pub const CRACKED_FLOOR: u8 = 0x62;
    /// A chest of a game that someone pays for.
    pub const GAME_CHEST: u8 = 0x63;
    /// Pegs that are down and up. Crystals change them.
    pub const LOW_PEG: u8 = 0x66;
    pub const HIGH_PEG: u8 = 0x67;
    /// Webs and the like, which a sword cuts.
    pub const CUTTABLE: u8 = 0x6c;
    /// The first thing that can be lifted or pushed, and the kinds of such groups.
    pub const MOVABLE: u8 = 0x70;
    pub const SHALLOW_WATER: u8 = 9;
    pub const GROUP: u8 = 0xf0;
    pub const DOORWAY: u8 = 0x80;
    pub const LEADS_OUT: u8 = 0x8e;
    /// A doorway that leads to a room somewhere else, whatever else it changes.
    pub const WARPS: u8 = 0x89;
    /// Bits of a doorway to another layer or another palace.
    pub const CHANGES_LAYER: u8 = 0x10;
    pub const CHANGES_PALACE: u8 = 0x20;
    pub const TORCH: u8 = 0xc0;
    /// The first door that is shut.
    pub const DOOR: u8 = 0xf0;
    /// Which one of its group a tile is.
    pub const WHICH: u8 = 0x0f;

    /// Two tiles side by side.
    #[must_use]
    pub const fn pair(left: u8, right: u8) -> u16 {
        u16::from_le_bytes([left, right])
    }

    #[must_use]
    pub const fn both(kind: u8) -> u16 {
        pair(kind, kind)
    }

    /// From a pair of tiles to the next of their group.
    pub const NEXT: u16 = both(1);
}

/// Noises on the second effect port.
pub mod noise {
    pub const BUMPS: u8 = 3;
    pub const MONEY: u8 = 0x0a;
    pub const FALLS_DEEP: u8 = 0x1f;
    pub const SWIRLS: u8 = 0x23;
    pub const SPARKS_TURN: u8 = 0x2a;
    pub const SHOCK: u8 = 0x2b;
    pub const BREAKS: u8 = 0x32;
    pub const CHEST_OPENS: u8 = 0x0e;
    pub const KEY_TURNS: u8 = 0x14;
    pub const DOOR_OPENS: u8 = 0x15;
    pub const DOOR_SHUTS: u8 = 0x16;
    pub const CHEST_APPEARS: u8 = 0x1a;
    pub const SECRET: u8 = 0x1b;
    pub const ARRIVES: u8 = 0x24;
    pub const PLATE_SINKS: u8 = 0x25;
    /// Where it is heard, if not in the middle.
    pub const LEFT: u8 = 0x80;
    pub const RIGHT: u8 = 0x40;
}

/// Noises on the first effect port.
pub mod act {
    pub const TAPS: u8 = 5;
    pub const TAPS_HOLLOW: u8 = 6;
    pub const EARTH_SHAKES: u8 = 0x0c;
    pub const HAMMER: u8 = 0x10;
    pub const DIGS: u8 = 0x12;
    pub const FLUTE: u8 = 0x13;
    pub const CHANGES_SHAPE: u8 = 0x15;
    pub const IN_GRASS: u8 = 0x1a;
    pub const IN_SWAMP: u8 = 0x1b;
    pub const IN_WATER: u8 = 0x1c;
    pub const LANDS: u8 = 0x21;
    pub const PUSHES: u8 = 0x22;
    pub const RUNS: u8 = 0x23;
    pub const SPLASHES: u8 = 0x24;
    pub const SWIMS: u8 = 0x25;
    pub const HURT: u8 = 0x26;
    pub const SPELL: u8 = 0x2c;
    pub const NET: u8 = 0x32;
    pub const CHARGED: u8 = 0x37;
    pub const PEG_SINKS: u8 = 0x11;
    /// Steps of one who leaves by stairs, and who comes out of them.
    pub const GOES_UP: u8 = 0x16;
    pub const CAME_UP: u8 = 0x17;
    pub const GOES_DOWN: u8 = 0x18;
    pub const CAME_DOWN: u8 = 0x19;
    pub const SWORD_CUTS: u8 = 0x1e;
    /// One who falls, or hops.
    pub const FALLS: u8 = 0x20;
    pub const LOCK_OPENS: u8 = 0x29;
    pub const WATER_FALLS: u8 = 0x2e;
    pub const WATER_RISES: u8 = 0x2f;
    pub const MIRROR: u8 = 0x33;
    pub const REFUSED: u8 = 0x3c;
}

/// Noises that go on.
pub mod ambient {
    pub const SILENCE: u8 = 5;
    /// Rain as it is heard indoors.
    pub const RAIN_OUTSIDE: u8 = 3;
    pub const RUMBLES: u8 = 7;
}

/// What the picture is made of, one bit each.
pub mod layer {
    pub const FRONT: u8 = 1;
    pub const BACK: u8 = 2;
    pub const TEXT: u8 = 4;
    pub const CAST: u8 = 0x10;
    pub const WITHOUT_FRONT: u8 = BACK | TEXT | CAST;
    pub const ALL: u8 = WITHOUT_FRONT | FRONT;
    /// All that can be land or text, without those who are there.
    pub const SCENERY: u8 = 0x0f;
}

/// How layers are blended: the bits are those that others shine through. The backdrop
/// is where nothing is.
pub mod blend {
    pub const BACK: u8 = 2;
    pub const CAST: u8 = 0x10;
    pub const BACKDROP: u8 = 0x20;
    pub const HALF: u8 = 0x40;
    /// Whether layers are added, and not only one color.
    pub const LAYERS: u8 = 2;
}

/// What is done to the layers in a dark room, where a lamp takes the darkness away.
pub const DARKNESS: u8 = 0xb3;

/// How the picture is put together: text is before all else.
pub const TEXT_FIRST: u8 = 9;

/// The picture as bright as it gets.
pub const BRIGHT: u8 = 15;

/// The picture in blocks, which get larger by steps. The low bits are its layers.
pub mod mosaic {
    use super::layer;
    pub const STEP: u8 = 0x10;
    pub const LAND: u8 = layer::FRONT | layer::BACK;
    pub const ALL: u8 = LAND | layer::TEXT;
}

/// Effects that change from line to line of the picture.
pub mod lines {
    pub const OPENING: u8 = 0x80;
}

/// Pictures that are drawn in the next pause.
pub mod drawing {
    pub const QUARTER: u8 = 1;
    /// The first and the last of the pictures that belong to a room.
    pub const FIRST_PICTURES: u8 = 9;
    pub const LAST_PICTURES: u8 = 10;
}

/// What colors are added to all else, each with how much in the low bits.
pub mod tint {
    pub const RED: u8 = 0x20;
    pub const GREEN: u8 = 0x40;
    pub const BLUE: u8 = 0x80;
    pub const HOW_MUCH: u8 = 0x1f;
}

/// The buttons, one bit each. There are two groups of them, and `ACT` and those after it
/// are in the second one.
pub mod button {
    pub const SWORD: u8 = 0x80;
    pub const TOOL: u8 = 0x40;
    pub const START: u8 = 0x10;
    pub const SELECT: u8 = 0x20;
    pub const ACT: u8 = 0x80;
    pub const MAP: u8 = 0x40;
    pub const LEFT_EDGE: u8 = 0x20;
    pub const RIGHT_EDGE: u8 = 0x10;
}

/// What the hero does.
pub mod doing {
    pub const STANDS: u8 = 0;
    pub const FALLS: u8 = 1;
    pub const RECOILS: u8 = 2;
    pub const SPINS: u8 = 3;
    pub const SWIMS: u8 = 4;
    /// Nobody does this.
    pub const SLIDES: u8 = 5;
    /// Hops into water or out of it, or up a ledge.
    pub const HOPS: u8 = 6;
    pub const SHOCKED: u8 = 7;
    pub const CASTS_ETHER: u8 = 8;
    pub const CASTS_BOMBOS: u8 = 9;
    pub const CASTS_QUAKE: u8 = 10;
    pub const HOPS_DOWN: u8 = 11;
    pub const HOPS_ACROSS: u8 = 12;
    pub const HOPS_UP_ASKEW: u8 = 13;
    pub const HOPS_DOWN_ASKEW: u8 = 14;
    /// Nobody gets to do these.
    pub const HOPS_AT_CORNER: u8 = 15;
    pub const HOPS_AT_CORNER_TOO: u8 = 16;
    pub const RUNS: u8 = 17;
    pub const STOPS_RUNNING: u8 = 18;
    pub const PULLED_BY_HOOKSHOT: u8 = 19;
    pub const CHANGES_WORLDS: u8 = 20;
    pub const HOLDS_UP_ITEM: u8 = 21;
    pub const SLEEPS: u8 = 22;
    pub const IS_BUNNY: u8 = 23;
    pub const LIFTS_ROCK: u8 = 24;
    pub const LEARNS_ETHER: u8 = 25;
    pub const LEARNS_BOMBOS: u8 = 26;
    pub const PRAYS: u8 = 27;
    pub const IS_BUNNY_FOR_NOW: u8 = 28;
    pub const PULLS: u8 = 29;
    pub const SPINS_FOR_JOY: u8 = 30;
}

/// Effects, by kind: shots, sparks, tools in use and what the hero receives.
pub mod effect {
    pub const FIRE_SHOT: u8 = 2;
    pub const BOOMERANG: u8 = 5;
    pub const BOMB: u8 = 7;
    pub const ARROW: u8 = 9;
    pub const ICE_SHOT: u8 = 0x0b;
    pub const SPLASH: u8 = 0x15;
    pub const HIT_STARS: u8 = 0x16;
    pub const DUG_EARTH: u8 = 0x17;
    pub const ETHER: u8 = 0x18;
    pub const BOMBOS: u8 = 0x19;
    pub const POWDER: u8 = 0x1a;
    pub const WALL_SPARK: u8 = 0x1b;
    pub const QUAKE: u8 = 0x1c;
    pub const DUST: u8 = 0x1e;
    pub const HOOKSHOT: u8 = 0x1f;
    pub const BLANKET: u8 = 0x20;
    pub const SNORE: u8 = 0x21;
    pub const RECEIPT: u8 = 0x22;
    pub const POOF: u8 = 0x23;
    pub const GRAVE: u8 = 0x24;
    pub const SWING_SPARKLE: u8 = 0x26;
    pub const BIRD: u8 = 0x27;
    pub const PRIZE: u8 = 0x29;
    pub const SPIN_SPARKS: u8 = 0x2a;
    pub const SPIN_SPARKS_TOO: u8 = 0x2b;
    pub const BLOCK: u8 = 0x2c;
    pub const LAMP_FLAME: u8 = 0x2f;
    pub const CANE_WAKES: u8 = 0x30;
    pub const CANE_SPARKS: u8 = 0x31;
    pub const LANDMARK_BURSTS: u8 = 0x37;
    pub const FOLLOWER_CHANGES: u8 = 0x40;
    /// How many there can be of those that the hero makes.
    pub const COUNT: usize = 5;
}

/// Areas of the other world have this bit.
pub const OTHER_WORLD: u8 = 0x40;

/// The height of one who stands.
pub const ON_GROUND: u8 = 0xff;

/// What an opening in the picture does to a layer: shows it only inside.
pub mod window {
    pub const INSIDE: u8 = 3;
}

/// The ways that someone goes, one bit each.
pub mod way {
    pub const RIGHT: u8 = 1;
    pub const LEFT: u8 = 2;
    pub const DOWN: u8 = 4;
    pub const UP: u8 = 8;
    pub const ALL: u8 = 0x0f;
    pub const DOWN_OR_UP: u8 = DOWN | UP;
    pub const ACROSS: u8 = LEFT | RIGHT;
}

/// The ways that someone looks.
pub mod faces {
    pub const UP: u8 = 0;
    pub const DOWN: u8 = 2;
    pub const LEFT: u8 = 4;
    pub const RIGHT: u8 = 6;
}

/// Songs, and what the music can be told.
pub mod song {
    /// Keeps the song that plays.
    pub const NONE: u8 = 0xff;
    pub const FADES: u8 = 0xf1;
    pub const HALF_LOUD: u8 = 0xf2;
    pub const LOUD: u8 = 0xf3;
}

/// Dots along a side of a tile.
pub const TILE: u16 = 8;
/// Tiles along a side of a room, and dots.
pub const ROOM_TILES: u16 = 64;
/// Dots along a side of a room.
pub const ROOM_DOTS: u16 = ROOM_TILES * TILE;
/// Half of a room is as large as the screen is wide.
pub const HALF_ROOM: u16 = 256;
/// The bit that the lowest half of a small number has if it went below zero.
pub const BELOW_ZERO: u8 = 0x80;
/// A place that is not there.
pub const NOWHERE: u16 = 0xffff;

/// How many characters a group has.
pub const GROUP_SIZE: usize = 16;
