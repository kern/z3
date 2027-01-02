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

/// What the land is busy with. While it is, nobody there moves.
pub mod outdoors {
    pub const CHANGES_WORLDS: u8 = 35;
    pub const CLIMBS_OUT_OF_WATER: u8 = 42;
    pub const LEARNS_SPELL: u8 = 43;
    /// Back from where the hero cannot stand.
    pub const CHANGES_WORLDS_BACK: u8 = 44;
    pub const LANDMARK_BURSTS: u8 = 45;
    pub const IN_WHIRLPOOL: u8 = 46;
}

/// What is open while nobody moves.
pub mod opens {
    pub const TEXT: u8 = 2;
    pub const HEARTS_FILL: u8 = 4;
    pub const PRAYS: u8 = 5;
    pub const MAGIC_FILLS: u8 = 8;
    pub const BOTH_FILL: u8 = 9;
    pub const BIRD_MAP: u8 = 10;
}

/// The edges of a room.
pub mod edge {
    pub const RIGHT: u8 = 0;
    pub const LEFT: u8 = 1;
    pub const DOWN: u8 = 2;
    pub const UP: u8 = 3;
}

/// The ruler of a room is gone, as a bit of its progress.
pub const RULER_GONE: u16 = 0x8000;

/// What a room is busy with. While it is, nobody in it moves.
pub mod busy {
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
pub mod tag {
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
    pub const OTHER_SWITCH: u8 = 0x25;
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

    /// What can be lifted outdoors, or smashed by running.
    pub const BUSH: u8 = 0x50;
    pub const DARK_BUSH: u8 = 0x51;
    pub const STONE: u8 = 0x52;
    pub const HEAVY_STONE: u8 = 0x53;
    pub const SIGN: u8 = 0x54;
    pub const LARGE_STONE: u8 = 0x55;
    pub const LARGE_HEAVY_STONE: u8 = 0x56;
    pub const ROCK_PILE: u8 = 0x57;
    /// These in the order of what they are once lifted. A pot has no tile of its own.
    pub const LIFTABLE: [u8; 9] = [
        SIGN,
        STONE,
        BUSH,
        u8::MAX,
        DARK_BUSH,
        HEAVY_STONE,
        LARGE_STONE,
        LARGE_HEAVY_STONE,
        ROCK_PILE,
    ];

    /// Low bushes outdoors, walls indoors.
    pub const BRUSH: u8 = 4;
    /// Water right below a ledge.
    pub const LEDGE_WATER: u8 = 0x0b;
    pub const MOVING_FLOOR: u8 = 0x0c;
    pub const SPIKE_FLOOR: u8 = 0x0d;
    pub const ICE: u8 = 0x0e;
    pub const WET_ICE: u8 = 0x0f;
    pub const LAST_SLOPE: u8 = 0x13;
    /// Slopes that run on through several tiles.
    pub const SLANTS: u8 = 0x18;
    /// Steps that lead down into water.
    pub const ENTERS_WATER: u8 = 0x1c;
    /// Stairs outdoors, or that only make one slower.
    pub const STEPS: u8 = 0x22;
    /// Ledges, by the way that one hops from them.
    pub const LEDGE_UP: u8 = 0x28;
    pub const LEDGE_DOWN: u8 = 0x29;
    pub const LEDGE_LEFT: u8 = 0x2a;
    pub const LEDGE_RIGHT: u8 = 0x2b;
    pub const LEDGE_UP_LEFT: u8 = 0x2c;
    pub const LEDGE_DOWN_RIGHT: u8 = 0x2d;
    pub const LEDGE_UP_RIGHT: u8 = 0x2e;
    pub const LEDGE_DOWN_LEFT: u8 = 0x2f;
    pub const GRASS: u8 = 0x40;
    pub const GRAVE: u8 = 0x42;
    pub const CLIFF: u8 = 0x43;
    pub const CACTUS: u8 = 0x44;
    pub const TABLET: u8 = 0x46;
    /// What is left where something was lifted, or dug.
    pub const RUBBLE: u8 = 0x48;
    pub const DUG: u8 = 0x4a;
    pub const WARP: u8 = 0x4b;
    /// Corners of ledges: two that lead up, and two that lead down.
    pub const CORNER_UP: u8 = 0x4c;
    pub const CORNER_DOWN: u8 = 0x4e;
    pub const LAST_CORNER: u8 = 0x4f;
    pub const LAST_CHEST: u8 = 0x5d;
    pub const RUPEES: u8 = 0x60;
    /// Belts up, down, left and right.
    pub const BELTS: u8 = 0x68;
    pub const LAST_BELT: u8 = 0x6b;
    pub const LAST_CUTTABLE: u8 = 0x6f;
    pub const LAST_MOVABLE: u8 = 0x7f;
    pub const SHUT_DOORWAYS: u8 = 0x82;
    pub const LAST_SHUT_DOORWAY: u8 = 0x83;
    pub const LAST_LEADS_OUT: u8 = 0x8f;
    /// What a doorway changes, as bits.
    pub mod to {
        pub const LAYER: u8 = 1;
        pub const PALACE: u8 = 2;
    }
    /// Doorways to the other layer, and those to another palace and its other layer.
    pub const LAYER_DOORWAYS: u8 = 0x90;
    pub const LAST_LAYER_DOORWAY: u8 = 0x97;
    pub const FAR_DOORWAYS: u8 = 0x98;
    pub const LAST_FAR_DOORWAY: u8 = 0x9f;
    pub const OTHER_FAR_DOORWAYS: u8 = 0xa8;
    pub const LAST_OTHER_FAR_DOORWAY: u8 = 0xaf;
    /// Doorways to another palace.
    pub const PALACE_DOORWAYS: u8 = 0xa0;
    pub const SHUT_PALACE_DOORWAYS: [u8; 2] = [0xa2, 0xa3];
    pub const LAST_PALACE_DOORWAY: u8 = 0xa5;
    /// Pits that lead somewhere of their own.
    pub const HOLES: u8 = 0xb0;
    pub const LAST_HOLE: u8 = 0xbd;
    /// Rails over a pit, and the two kinds of their ends, where a platform may wait.
    pub const RAILS: u8 = 0xb0;
    pub const RAIL_ENDS: [u8; 2] = [0xb6, 0xbc];
    pub const LAST_TORCH: u8 = 0xcf;
}

/// Noises on the second effect port.
pub mod noise {
    pub const BUMPS: u8 = 3;
    pub const MONEY: u8 = 0x0a;
    pub const HEART_FILLS: u8 = 0x0d;
    pub const GIFT: u8 = 0x0f;
    pub const WINGS_BEAT: u8 = 0x1e;
    pub const FALLS_DEEP: u8 = 0x1f;
    pub const SWIRLS: u8 = 0x23;
    pub const SPARKS_TURN: u8 = 0x2a;
    pub const SHOCK: u8 = 0x2b;
    pub const BREAKS: u8 = 0x32;
    pub const SHIELD_BACK: u8 = 0x2e;
    pub const CANE_HUMS: u8 = 0x30;
    pub const CHEST_OPENS: u8 = 0x0e;
    pub const THROWS: u8 = 0x13;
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
    /// The bits that say which noise it is. The others say where it is heard.
    pub const WHICH: u8 = 0x3f;
    pub const TAPS: u8 = 5;
    pub const TAPS_HOLLOW: u8 = 6;
    pub const SHOOTS_ARROW: u8 = 7;
    pub const ARROW_HITS: u8 = 8;
    pub const BOOMERANG_WHIRLS: u8 = 9;
    pub const CHAIN_RUNS: u8 = 0x0a;
    pub const POWDER: u8 = 0x0d;
    pub const SHOOTS_FIRE: u8 = 0x0e;
    pub const SHOOTS_ICE: u8 = 0x0f;
    pub const EARTH_SHAKES: u8 = 0x0c;
    pub const PUTS_DOWN: u8 = 0x0b;
    pub const HAMMER: u8 = 0x10;
    pub const DIGS: u8 = 0x12;
    pub const FLUTE: u8 = 0x13;
    pub const CHANGES_SHAPE: u8 = 0x15;
    pub const ITEM_SPLASHES: u8 = 0x28;
    pub const WINGS: u8 = 0x31;
    pub const IN_GRASS: u8 = 0x1a;
    pub const IN_SWAMP: u8 = 0x1b;
    pub const IN_WATER: u8 = 0x1c;
    pub const LANDS: u8 = 0x21;
    pub const PUSHES: u8 = 0x22;
    pub const RUNS: u8 = 0x23;
    pub const SPLASHES: u8 = 0x24;
    pub const SWIMS: u8 = 0x25;
    pub const HURT: u8 = 0x26;
    pub const BURNS: u8 = 0x2a;
    pub const SPELL: u8 = 0x2c;
    pub const NET: u8 = 0x32;
    pub const CHARGED: u8 = 0x37;
    pub const PEG_SINKS: u8 = 0x11;
    /// Steps of one who leaves by stairs, and who comes out of them.
    pub const GOES_UP: u8 = 0x16;
    pub const CAME_UP: u8 = 0x17;
    pub const GOES_DOWN: u8 = 0x18;
    pub const CAME_DOWN: u8 = 0x19;
    pub const LIFTS: u8 = 0x1d;
    pub const SWORD_CUTS: u8 = 0x1e;
    /// One who falls, or hops.
    pub const FALLS: u8 = 0x20;
    pub const LOCK_OPENS: u8 = 0x29;
    pub const WATER_FALLS: u8 = 0x2e;
    pub const WATER_RISES: u8 = 0x2f;
    pub const MIRROR: u8 = 0x33;
    pub const IS_CHANGED: u8 = 0x14;
    pub const REFUSED: u8 = 0x3c;
}

/// Noises that go on.
pub mod ambient {
    pub const SILENCE: u8 = 5;
    /// Rain as it is heard indoors.
    pub const RAIN_OUTSIDE: u8 = 3;
    pub const RUMBLES: u8 = 7;
    pub const PRAYER: u8 = 17;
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

/// The tools, in the order of the menu.
pub mod tool {
    pub const BOMBS: u8 = 1;
    pub const BOOMERANG: u8 = 2;
    pub const BOW: u8 = 3;
    pub const HAMMER: u8 = 4;
    pub const FIRE_ROD: u8 = 5;
    pub const ICE_ROD: u8 = 6;
    pub const NET: u8 = 7;
    pub const FLUTE: u8 = 8;
    pub const LAMP: u8 = 9;
    pub const POWDER: u8 = 10;
    pub const BOTTLE: u8 = 11;
    pub const BOOK: u8 = 12;
    pub const SPARK_CANE: u8 = 13;
    pub const HOOKSHOT: u8 = 14;
    pub const BOMBOS: u8 = 15;
    pub const ETHER: u8 = 16;
    pub const QUAKE: u8 = 17;
    pub const BLOCK_CANE: u8 = 18;
    pub const CAPE: u8 = 19;
    pub const MIRROR: u8 = 20;
    pub const SHOVEL: u8 = 21;
}

/// What a bottle holds.
pub mod bottle {
    pub const NONE: u8 = 0;
    pub const MUSHROOM: u8 = 1;
    pub const EMPTY: u8 = 2;
    pub const HEARTS: u8 = 3;
    pub const MAGIC: u8 = 4;
    pub const BOTH: u8 = 5;
    pub const FAIRY: u8 = 6;
    pub const BEE: u8 = 7;
    pub const GOOD_BEE: u8 = 8;
}

/// Effects, by kind: shots, sparks, tools in use and what the hero receives.
pub mod effect {
    pub const BLOCK_SHOT: u8 = 1;
    pub const FIRE_SHOT: u8 = 2;
    pub const NOTHING: u8 = 3;
    pub const BEAM_HIT: u8 = 4;
    pub const BOOMERANG: u8 = 5;
    pub const WALL_HIT: u8 = 6;
    pub const BOMB: u8 = 7;
    pub const DOOR_DEBRIS: u8 = 8;
    pub const ARROW: u8 = 9;
    pub const STUCK_ARROW: u8 = 0x0a;
    pub const ICE_SHOT: u8 = 0x0b;
    pub const SWORD_BEAM: u8 = 0x0c;
    pub const CHARGED_SPARK: u8 = 0x0d;
    /// Numbers for bursts that nobody uses.
    pub const BURSTS: u8 = 0x0e;
    pub const LAST_BURST: u8 = 0x10;
    pub const ICE_HIT: u8 = 0x11;
    pub const OTHER_BURST: u8 = 0x12;
    pub const ICE_SPARKLE: u8 = 0x13;
    /// Nobody made these two.
    pub const UNUSED: u8 = 0x14;
    pub const UNUSED_TOO: u8 = 0x25;
    pub const SPLASH: u8 = 0x15;
    pub const HIT_STARS: u8 = 0x16;
    pub const DUG_EARTH: u8 = 0x17;
    pub const ETHER: u8 = 0x18;
    pub const BOMBOS: u8 = 0x19;
    pub const POWDER: u8 = 0x1a;
    pub const WALL_SPARK: u8 = 0x1b;
    pub const QUAKE: u8 = 0x1c;
    pub const SHAKE: u8 = 0x1d;
    pub const DUST: u8 = 0x1e;
    pub const HOOKSHOT: u8 = 0x1f;
    pub const BLANKET: u8 = 0x20;
    pub const SNORE: u8 = 0x21;
    pub const RECEIPT: u8 = 0x22;
    pub const POOF: u8 = 0x23;
    pub const GRAVE: u8 = 0x24;
    pub const SWING_SPARKLE: u8 = 0x26;
    pub const BIRD: u8 = 0x27;
    pub const ITEM_IN_POND: u8 = 0x28;
    pub const PRIZE: u8 = 0x29;
    pub const SPIN_SPARKS: u8 = 0x2a;
    pub const SPIN_SPARKS_TOO: u8 = 0x2b;
    pub const BLOCK: u8 = 0x2c;
    pub const BLOCK_FIZZES: u8 = 0x2d;
    pub const BLOCK_BURSTS: u8 = 0x2e;
    pub const LAMP_FLAME: u8 = 0x2f;
    pub const CANE_WAKES: u8 = 0x30;
    pub const CANE_SPARKS: u8 = 0x31;
    pub const WALL_FIREBALL: u8 = 0x32;
    pub const WALL_BURSTS: u8 = 0x33;
    pub const FOREST_BURNS: u8 = 0x34;
    pub const LANDMARK_BURSTS: u8 = 0x37;
    pub const BIRD_ARRIVES: u8 = 0x38;
    pub const PLATFORM_POOF: u8 = 0x39;
    pub const BIG_BLAST: u8 = 0x3a;
    pub const SWORD_GLEAMS: u8 = 0x3b;
    pub const CHARGE_SPARKLE: u8 = 0x3c;
    pub const ITEM_SPLASH: u8 = 0x3d;
    pub const PRIZE_RISES: u8 = 0x3e;
    pub const BUSH_POOF: u8 = 0x3f;
    pub const FOLLOWER_CHANGES: u8 = 0x40;
    pub const FALL_SPLASH: u8 = 0x41;
    pub const THROWN_MONEY: u8 = 0x42;
    pub const GATE_OPENS: u8 = 0x43;
    pub const LAST: u8 = GATE_OPENS;
    /// Kinds, with one for none.
    pub const KINDS: usize = LAST as usize + 1;
    /// Slots of effects that do something. The ones after them only decorate.
    pub const SLOTS: usize = 6;
    /// How many there can be of those that the hero makes.
    pub const COUNT: usize = 5;
    /// As the last slot that one may use, when it may use any.
    pub const ANY: u8 = COUNT as u8 - 1;
}

/// Areas of the other world have this bit.
pub const OTHER_WORLD: u16 = 0x40;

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

    /// The way of one who has this speed down, or none.
    #[must_use]
    pub const fn by_speed_down(speed: i8) -> u8 {
        match speed {
            0 => 0,
            1.. => DOWN,
            _ => UP,
        }
    }

    #[must_use]
    pub const fn by_speed_across(speed: i8) -> u8 {
        match speed {
            0 => 0,
            1.. => RIGHT,
            _ => LEFT,
        }
    }
}

/// The same ways, counted.
pub mod towards {
    use super::way;
    pub const UP: u8 = 0;
    pub const DOWN: u8 = 1;
    pub const LEFT: u8 = 2;
    pub const RIGHT: u8 = 3;
    pub const COUNT: usize = 4;
    /// The bit of each.
    pub const WAYS: [u8; COUNT] = [way::UP, way::DOWN, way::LEFT, way::RIGHT];

    #[must_use]
    pub const fn by_speed_down(speed: i8) -> u8 {
        if speed < 0 { UP } else { DOWN }
    }

    #[must_use]
    pub const fn by_speed_across(speed: i8) -> u8 {
        if speed < 0 { LEFT } else { RIGHT }
    }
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

/// How near the hero must be to an effect, by what it is for.
pub mod near {
    pub const BLAST: usize = 0;
    pub const BIRD: usize = 1;
    pub const ITEM: usize = 2;
    pub const UNUSED: usize = 3;
    pub const BLOCK: usize = 4;
    pub const COUNT: usize = 5;
}

/// How a tile is shown, as the bits beside the number of its picture.
pub mod shown {
    pub const PICTURE: u16 = 0x1ff;
    pub const COLORS: u16 = 0x0e00;
    /// In front of what else.
    pub const LAYER: u16 = 0x3000;
    pub const MIRRORED: u16 = 0x4000;
    pub const UPSIDE_DOWN: u16 = 0x8000;
    pub const TURNS: u16 = MIRRORED | UPSIDE_DOWN;

    /// The bits for a set of colours.
    #[must_use]
    pub const fn colors(set: u16) -> u16 {
        set << COLORS.trailing_zeros()
    }

    /// The bits for a layer.
    #[must_use]
    pub const fn layer(layer: u16) -> u16 {
        layer << LAYER.trailing_zeros()
    }

    /// The layer of who stands on each floor: the back, the front, and above all.
    pub const LAYERS: [u16; 4] = [layer(2), layer(1), layer(3), layer(2)];

    /// The same bits where they have a byte of their own.
    pub mod bits {
        pub const COLORS: u8 = 0x0e;
        pub const LAYER: u8 = 0x30;
        pub const MIRRORED: u8 = 0x40;
        pub const UPSIDE_DOWN: u8 = 0x80;
        pub const TURNS: u8 = MIRRORED | UPSIDE_DOWN;
        pub const LAYERS: [u8; 4] = [0x20, 0x10, 0x30, 0x20];

        #[must_use]
        pub const fn colors(set: u8) -> u8 {
            set << COLORS.trailing_zeros()
        }

        #[must_use]
        pub const fn layer(layer: u8) -> u8 {
            layer << LAYER.trailing_zeros()
        }
    }

    /// A tile in other colours.
    #[must_use]
    pub const fn in_colors(tile: u16, colors: u16) -> u16 {
        tile & !COLORS | colors
    }

    /// A tile on another layer.
    #[must_use]
    pub const fn on_layer(tile: u16, layer: u16) -> u16 {
        tile & !LAYER | layer
    }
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

/// What one can be given, as far as the engine does something of its own about it.
pub mod gift {
    pub const ARMOR: u8 = 0x22;
    pub const BEST_ARMOR: u8 = 0x23;
    pub const HEART_PIECE: u8 = 0x17;
    /// A heart made of pieces, one from a guard, and one from a friend.
    pub const HEART_OF_PIECES: u8 = 0x26;
    pub const HEART_OF_GUARD: u8 = 0x3e;
    pub const HEART_OF_FRIEND: u8 = 0x3f;
    pub const SMALL_HEART: u8 = 0x42;
    pub const SMALL_MAGIC: u8 = 0x45;
    /// Money, and how much each is worth.
    pub const MONEY: [(u8, u16); 7] = [
        (0x34, 1),
        (0x35, 5),
        (0x36, 20),
        (0x40, 100),
        (0x41, 50),
        (0x46, 300),
        (0x47, 20),
    ];
}
