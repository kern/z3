//! Names for the numbers that much of the hero's code shares.

/// How fast the hero goes, as steps of two: the odd ones are for those who go askew.
pub(crate) mod gait {
    pub const WALKS: u8 = 0;
    pub const ON_STAIRS: u8 = 2;
    pub const AT_PIT: u8 = 4;
    pub const LEAVES_PIT: u8 = 6;
    pub const ON_LONG_STAIRS: u8 = 10;
    /// With something overhead, with the sword held out, or in shallow water.
    pub const SLOWED: u8 = 12;
    pub const SLOWED_TWICE: u8 = 14;
    pub const RUNS: u8 = 16;
    pub const PUSHES: u8 = 18;
    pub const DRAGS: u8 = 20;
    pub const RUNS_IN_WATER: u8 = 22;
    pub const RUNS_ON_ICE: u8 = 24;
    pub const HALTS: u8 = 26;
}

/// What the hero pushes against, one bit each.
pub(crate) mod push {
    pub const WALL: u8 = 1;
    pub const LEANS: u8 = 2;
    pub const GRAVE: u8 = 4;
    /// What sounds hollow when a sword taps it.
    pub const HOLLOW: u8 = 8;
    pub const BLOCK: u8 = 0x80;
    pub const WALLS: u8 = WALL | HOLLOW;
    pub const ALL: u8 = BLOCK | GRAVE | WALLS;
    pub const ALL_BUT_BLOCK: u8 = WALLS | LEANS | GRAVE;
}

/// Tools in the hero's hand, one bit each.
pub(crate) mod holds {
    pub const ROD: u8 = 1;
    /// Any rod. Nobody holds the second kind.
    pub const RODS: u8 = ROD | 4;
    pub const HAMMER: u8 = 2;
    pub const BOW: u8 = 0x10;
    pub const POWDER: u8 = 0x40;
    pub const BOOMERANG: u8 = 0x80;
}

/// Tools that need a stance, one bit each.
pub(crate) mod stance {
    pub const SHOVEL: u8 = 1;
    pub const PRAYS: u8 = 2;
    pub const HOOKSHOT: u8 = 4;
    pub const CANE: u8 = 8;
    pub const NET: u8 = 0x10;
    pub const ANY: u8 = SHOVEL | PRAYS | HOOKSHOT | CANE | NET;
}

/// Points at the edge that the hero goes towards: one at each end, one in the middle.
/// Some records hold several kinds of tiles, each with four bits of its own.
pub(crate) mod points {
    pub const LAST: u16 = 4;
    pub const ENDS: u16 = 1 | LAST;
    pub const ALL: u16 = 7;
    /// The first two, where only two are looked at.
    pub const PAIR: u16 = 3;
    /// The four corners of a box around the hero.
    pub const CORNERS: u16 = 0xf;
    pub const KIND: u32 = 4;

    pub fn any(found: impl Into<u16>) -> bool {
        found.into() & ALL != 0
    }

    pub fn all(found: impl Into<u16>) -> bool {
        found.into() & ALL == ALL
    }

    pub fn at_end(found: impl Into<u16>) -> bool {
        found.into() & ENDS != 0
    }

    pub fn at_both_ends(found: impl Into<u16>) -> bool {
        found.into() & ENDS == ENDS
    }

    pub fn at_last(found: impl Into<u16>) -> bool {
        found.into() & LAST != 0
    }

    pub fn at_pair(found: impl Into<u16>) -> bool {
        found.into() & PAIR != 0
    }

    pub fn at_corner(found: impl Into<u16>) -> bool {
        found.into() & CORNERS != 0
    }

    pub fn at_all_corners(found: impl Into<u16>) -> bool {
        found.into() & CORNERS == CORNERS
    }

    /// Marks it as of the second kind.
    pub fn as_second(found: u16) -> u16 {
        found << KIND
    }

    /// What was found of the second kind, and of those after it.
    pub fn second(found: impl Into<u16>) -> u16 {
        found.into() >> KIND
    }

    pub fn third(found: impl Into<u16>) -> u16 {
        second(second(found))
    }

    pub fn fourth(found: impl Into<u16>) -> u16 {
        second(third(found))
    }

    /// What was found of the first two kinds.
    pub fn either(found: impl Into<u16>) -> u16 {
        let found = found.into();
        found | second(found)
    }
}

/// The ways of belts on the floor.
pub(crate) mod belt {
    pub const UP: u8 = 1;
    pub const DOWN: u8 = 2;
    pub const LEFT: u8 = 3;
    pub const RIGHT: u8 = 4;
}

/// Why the hero is in the air.
pub(crate) mod recoil {
    pub const THROWN_BACK: u8 = 1;
    pub const HOPS: u8 = 2;
    /// Off a ledge from one water to another.
    pub const HOPS_IN_WATER: u8 = 4;
}

/// What of a room moves, or stops the hero.
pub(crate) mod floors {
    pub const ONE: u8 = 0;
    pub const BOTH: u8 = 1;
    pub const BACK_MOVES: u8 = 2;
    pub const FLOOR_MOVES: u8 = 3;
    pub const WATER_MOVES: u8 = 4;
}

/// The places around the hero where the ground is looked at, by what for.
pub(crate) mod looks {
    pub const BELOW: u8 = 0;
    pub const TOOL: u8 = 1;
    pub const SHOVEL: u8 = 2;
    pub const HAMMER: u8 = 3;
    pub const PIT: u8 = 4;
    pub const LANDS: u8 = 5;
    pub const SWORD: u8 = 6;
    pub const RUNS: u8 = 7;
    pub const SPINS: u8 = 8;
}

/// How a slanted wall leads the hero, besides the way: what it does not stop.
pub(crate) mod slant {
    pub const LED_ACROSS: u8 = 0x10;
    pub const LED_DOWN: u8 = 0x20;
}

/// How something gets into the hero's hands.
pub(crate) mod receipt {
    pub const BY_HAND: u8 = 0;
    pub const FROM_CHEST: u8 = 1;
    pub const AFTER_TEXT: u8 = 3;
}

/// What is lifted, if it takes both arms and some time.
pub(crate) const LARGE_STONES: [u8; 2] = [5, 6];
/// What the hero looks like: the kinds of pictures that there are, each way.
pub(crate) mod pose {
    pub const COUNT: usize = 40;
    pub const WALKS: u8 = 0;
    pub const SWORD_OUT: u8 = 2;
    pub const TAPS: u8 = 3;
    pub const FALLS: u8 = 4;
    pub const THROWN_BACK: u8 = 5;
    pub const WADES: u8 = 10;
    pub const CARRIES: u8 = 13;
    pub const SPINS: u8 = 15;
    pub const THROWS: u8 = 16;
    pub const FLOATS: u8 = 17;
    pub const STROKES: u8 = 18;
    pub const SWIMS: u8 = 19;
    pub const SHOCKED: u8 = 20;
    pub const CASTS: u8 = 21;
    pub const PUSHES: u8 = 22;
    pub const RAISES_SWORD: u8 = 23;
    pub const GRABS: u8 = 24;
    pub const GOES_UPSTAIRS: u8 = 25;
    pub const GOES_DOWNSTAIRS: u8 = 26;
    pub const TRAVELS: u8 = 27;
    pub const HOLDS_UP: u8 = 29;
    pub const HOLDS_UP_IN_BOTH_HANDS: u8 = 30;
    pub const SLEEPS: u8 = 31;
    pub const BUNNY: u8 = 33;
    pub const HOLDS_SWORD_UP: u8 = 36;
    pub const SWINGS: u8 = 39;
}

/// What the action button does.
pub(crate) mod acts {
    pub const PRAYS: u8 = 0;
    pub const LIFTS: u8 = 1;
    pub const RUNS: u8 = 2;
    pub const GRABS: u8 = 3;
    pub const READS: u8 = 4;
    pub const OPENS: u8 = 5;
    pub const DRAGS: u8 = 6;
    pub const PULLS: u8 = 7;
}

/// The steps of pulling. The first is for who does not pull yet.
pub(crate) const PULL_STEPS: u8 = 7;
/// What magic is used for, in the order of its costs.
pub(crate) mod magic {
    pub const ROD: u8 = 0;
    pub const SPELL: u8 = 1;
    pub const POWDER: u8 = 2;
    /// One who has too little for this is not told so.
    pub const UNTOLD: u8 = 3;
    pub const BLOCK: u8 = 4;
    pub const LAMP: u8 = 6;
    pub const SPARKS: u8 = 8;
    /// There is a cost for those who need all of it, half, or a quarter.
    pub const SAVINGS: usize = 3;
}

/// Something is over the hero's head.
pub(crate) const OVERHEAD: u8 = 0x80;
/// The sword is held out once its swing has come this far.
pub(crate) const HELD_OUT: u8 = 9;
/// Who has fallen into a pit is gone.
pub(crate) const GONE: u8 = 3;
pub(crate) const HIDDEN: u8 = 12;
/// Turns to push before something gives way, and to walk at a ledge before the hop.
pub(crate) const PUSHES_FOR: u8 = 32;
pub(crate) const LEDGE_FOR: u8 = 19;
/// Turns that nothing hurts one who was hurt, or was between walls.
pub(crate) const SAFE_FOR: u8 = 58;
/// A run begins at the first of these and is at its fastest at the second.
pub(crate) const RUN_BEGINS: u8 = 64;
pub(crate) const RUN_IS_FAST: u8 = 32;
/// Pictures of one who runs or walks with something, and of one who just walks. The first
/// of the latter is for standing.
pub(crate) const RUN_PICTURES: u8 = 6;
pub(crate) const WALK_PICTURES: u8 = 9;
/// Turns between two pictures of one who falls.
pub(crate) const FALL_TURNS: u8 = 9;
/// Turns to push at a grave or at a block before it gives way.
pub(crate) const GRAVE_FOR: u8 = 52;
pub(crate) const BLOCK_FOR: u8 = 21;
/// What a fall costs, and what spikes do. It is a whole heart.
pub(crate) const HEART: u8 = 8;
/// The speed up of a hop from a ledge.
pub(crate) const HOP: u8 = 20;
/// The speed to the side of that hop.
pub(crate) const HOP_ACROSS: i8 = 16;
/// A step that swaps the shape of the hero, or hides it, takes this long.
pub(crate) const CHANGE_TURNS: u8 = 20;
/// The bounce after which one who was thrown back lies still.
pub(crate) const LAST_BOUNCE: u8 = 3;
/// A place above the ground that is so low that the hero landed: the last this many dots
/// below it.
pub(crate) const LANDED: u16 = 0xfff0;
/// The speed of the fastest fall.
pub(crate) const FALLS_AT_MOST: i8 = -96;
/// On both layers of a room, as the bits of what was checked.
pub(crate) const ON_BOTH: u8 = 3;
/// The room one floor down has a number that is so much higher.
pub(crate) const FLOOR_BELOW: u8 = 16;
/// Nothing was found, as a number.
pub(crate) const NONE: u8 = 0xff;
/// Half of the screen, for a place within it.
pub(crate) const HALF: u8 = 0x80;
/// Dots within a tile.
pub(crate) const IN_TILE: u16 = 7;
/// Turns of each step of a hard stroke.
pub(crate) const STROKE_TURNS: u8 = 7;
/// The speeds of one who swims or slides, in parts of a dot each turn.
pub(crate) const SWIM_CALM: u16 = 240;
pub(crate) const SWIM_FULL: u16 = 384;
