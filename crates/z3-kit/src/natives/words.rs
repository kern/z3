//! Names for what creatures and rulers have in common: how often they look
//! around, what the engine knows of them, and the sounds they make.

/// Everyone looks around once in so many turns, each on another turn.
pub const OFTEN: u8 = 4;
pub const REGULARLY: u8 = 8;
pub const SOMETIMES: u8 = 16;
pub const SELDOM: u8 = 32;
pub const RARELY: u8 = 64;

/// Right, left, down and up, in this order.
pub const WAYS: u8 = 4;
/// What turns one of them around.
pub const BACK: u8 = 1;
/// The buttons for them, and the sides of a wall, as the engine has them.
pub const ACROSS: u8 = 3;
pub const DOWN_OR_UP: u8 = 12;
pub const ANY_WAY: u8 = 15;

/// The engine's states of someone: gone, drowning, bursting, falling, dying,
/// alive, and carried by the hero.
pub const GONE: u8 = 0;
pub const DROWNS: u8 = 3;
pub const BURSTS: u8 = 4;
pub const FALLS: u8 = 5;
pub const DIES: u8 = 6;
pub const LIVES: u8 = 9;
pub const IS_CARRIED: u8 = 10;
/// The part of the timer of a hit that counts turns. A strong blow leaves a number
/// there that some notice.
pub const HIT_TURNS: u8 = 0x7f;
/// What the timer of a hit gets while someone large dies, which lets it flicker.
pub const FLICKERS: u8 = 0xe0;
/// The engine splits a circle into so many steps, and a quarter of it.
pub const CIRCLE: u16 = 0x200;
pub const QUARTER: u16 = 0x80;
/// Half of the 256 dots that a place in a screen has.
pub const HALF: u8 = 0x80;

/// Flags of a picture: the other way around, upside down, both, and the colors
/// that it changes to when it glows.
pub const MIRRORED: u8 = 0x40;
pub const UPSIDE_DOWN: u8 = 0x80;
pub const TURNED: u8 = 0xc0;
pub const GLOWS: u8 = 6;
/// The colors of someone, in the same flags.
pub const COLORS: u8 = 0xe;

/// Among the second flags: does no harm by touching.
pub const HARMLESS: u8 = 0x80;
/// Among the third flags: nothing can touch them.
pub const UNTOUCHABLE: u8 = 0x40;
/// Among the third flags: has a shadow.
pub const HAS_SHADOW: u8 = 0x10;
/// Among the bits for what bounces off: the sword does, and a shield stops it.
pub const IS_HARD: u8 = 4;
pub const SHIELD_STOPS: u8 = 8;

/// Noises of things.
pub mod noise {
    pub const CHIRPS: u8 = 4;
    pub const TINKLES: u8 = 5;
    pub const WARDS_OFF: u8 = 6;
    pub const WHIRRS: u8 = 7;
    pub const KNOCKS: u8 = 0x0b;
    pub const BURSTS: u8 = 0x0c;
    pub const CRACKS: u8 = 0x1e;
    pub const SHATTERS: u8 = 0x1f;
    pub const LANDS: u8 = 0x20;
    pub const STAMPS: u8 = 0x21;
    pub const GRINDS: u8 = 0x22;
    pub const PLOPS: u8 = 0x28;
    pub const BURNS: u8 = 0x2a;
    pub const RUMBLES: u8 = 0x35;
}

/// Noises of those who live.
pub mod voice {
    pub const BEATS_WINGS: u8 = 2;
    pub const MELTS: u8 = 3;
    pub const ALARMS: u8 = 4;
    pub const SWISHES: u8 = 6;
    pub const FIRES: u8 = 7;
    pub const LEAPS: u8 = 0x13;
    pub const RATTLES: u8 = 0x14;
    pub const CALLS: u8 = 0x16;
    pub const SQUEAKS: u8 = 0x17;
    pub const SPITS: u8 = 0x19;
    pub const FLUTTERS: u8 = 0x1e;
    pub const ROARS: u8 = 0x22;
    pub const CLICKS: u8 = 0x25;
    pub const BLAZES: u8 = 0x26;
    pub const GATHERS: u8 = 0x27;
    pub const WARPS: u8 = 0x28;
    pub const CASTS: u8 = 0x29;
    pub const HISSES: u8 = 0x2a;
    pub const SLURPS: u8 = 0x30;
    pub const SLITHERS: u8 = 0x31;
    pub const BOUNCES: u8 = 0x32;
    pub const SPLITS: u8 = 0x36;
}
