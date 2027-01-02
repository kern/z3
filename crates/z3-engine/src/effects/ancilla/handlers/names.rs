//! Names for the numbers that much of the effects' code shares.

use crate::drawing::cel;
use crate::words::{HALF_ROOM, noise, towards};

/// What a shot does at a tile.
pub(super) mod stops {
    pub const NEVER: u8 = 0;
    pub const ALWAYS: u8 = 1;
    pub const AT_SLOPE: u8 = 2;
    /// Only what flies below.
    pub const BELOW: u8 = 3;
    /// What flies over a ledge changes its height.
    pub const AT_LEDGE: u8 = 4;
}

/// Once around, in the steps that angles are counted in.
pub(super) const ROUND: u8 = 64;
/// What one cel takes of the room for them.
pub(super) const CEL: u8 = size_of::<cel::CelEnt>() as u8;
/// The cel in front of which nothing else is, where characters hide one another.
pub(super) const IN_FRONT_AT: usize = 52;
/// As the way to check tiles from: other points than those in front, each way.
pub(super) const SECOND_POINTS: u8 = 8;
pub(super) const THIRD_POINTS: u8 = 12;
/// Half of the hero, and as far down as their shadow.
pub(super) const HALF_HERO: u16 = 8;
/// What was lifted is carried so, after that.
pub(super) const IS_CARRIED: u8 = 3;
/// The cels of a picture of four parts.
pub(super) const QUARTERS: usize = 4;
/// Powder falls in so many pictures, which differ by the way of the hero.
pub(super) const POWDER_PICTURES: usize = 10;
pub(super) const POWDER_FRAMES: [u8; towards::COUNT * POWDER_PICTURES] = [
    13, 14, 15, 0, 1, 2, 3, 4, 5, 6, 10, 11, 12, 0, 1, 2, 3, 4, 5, 6, 16, 17, 18, 0, 1, 2, 3, 4, 5,
    6, 7, 8, 9, 0, 1, 2, 3, 4, 5, 6,
];
/// The character that holds it is the picture of powder.
pub(super) const POWDER_PICTURE: u8 = 80;
/// The speed of what flies up slowly and stops once it is so fast.
pub(super) const PARTS_BY: u8 = 4;
pub(super) const TOO_FAST: u8 = (-24_i8).cast_unsigned();
/// How much creatures heard: something hit a wall or one of them.
pub(super) const HEARD: u8 = 3;
/// The best bow, with arrows that hurt more.
pub(super) const BEST_BOW: u8 = 3;
/// A creature in this state or a later one is there.
pub(super) const IS_THERE: u8 = 9;
/// Nothing is drawn here, as a picture.
pub(super) const NO_PICTURE: u8 = 0xff;
/// The screen from top to bottom, without what the HUD hides.
pub(super) const SCREEN_DOWN: u16 = 224;
/// A cel that is four tiles large.
pub(super) const LARGE: u8 = 2;
/// Bits of the numbers that characters have for what hits them: they let shots through, and
/// they stop those from the front.
pub(super) const IS_HIT_FROM_ANY_LAYER: u8 = 2;
pub(super) const DEFLECTS: u8 = 0x10;
/// Characters are checked in turns: a fourth of them each time.
pub(super) const TAKE_TURNS: u8 = 4;
/// As a way to check tiles: the one below.
pub(super) const UNDER: u8 = 16;
/// A height this far below the ground is on it.
pub(super) const NEAR_GROUND: u8 = 252;

/// The shadows of effects.
pub(super) mod shadow {
    pub const LARGE: usize = 0;
    pub const SMALL: usize = 2;
    pub const IN_GRASS: usize = 3;
    /// The first of those in water.
    pub const IN_WATER: u8 = 4;
    pub const COUNT: usize = 7;
}

/// The side at which a noise is heard that is so far from the left of the screen.
pub(super) fn side_noise(screen_x: u16) -> u8 {
    const SIDES: [u8; 8] = [
        noise::LEFT,
        noise::LEFT,
        noise::LEFT,
        0,
        0,
        noise::RIGHT,
        noise::RIGHT,
        noise::RIGHT,
    ];
    SIDES[usize::from(screen_x / (HALF_ROOM / SIDES.len() as u16))]
}
