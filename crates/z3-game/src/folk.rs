//! People, guards and what lives around them. From the first part of
//! `c/src/sprite_main.c`, function by function.
//!
//! What other files do for them goes through [`FolkRuntime`].

mod archery;
mod creatures;
mod effects;
mod guards;
mod items;
mod master_sword;
mod potions;
mod sanctuary;
mod switches;
mod tablets;
mod villagers;
mod zora;

use crate::creatures::BOTTLE_VENDOR_FISH_REWARD_TYPE;
use crate::fields as at;
use crate::scene_data::Rescue;
use crate::sprite_state::SpriteField;
use crate::story_state::StoryAccess;
use crate::{
    game::Game,
    sprite::{DrawMultipleData, PrepCelCoordsRet, SpriteSpawnInfo},
};
use z3_engine::characters::sprite::Sprite;
use z3_engine::hero::Hero;
use z3_engine::menus::maps::Maps;
use z3_engine::state::numbers::Amount;
use z3_kit::natives::minigames;
use z3_kit::natives::ponds::{Pond, WishSays};
use z3_kit::natives::trades::{Catches, Fortune, Offer};
use z3_kit::natives::trails;
use z3_kit::natives::{Mind, orbit};

const GIANT_MOLDORM_SEGMENT: [DrawMultipleData; 8] = [
    DrawMultipleData {
        x: -8,
        y: -8,
        char_flags: 0x0084,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -8,
        char_flags: 0x0086,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: 8,
        char_flags: 0x00a4,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: 8,
        char_flags: 0x00a6,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: -8,
        char_flags: 0x4086,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: -8,
        char_flags: 0x4084,
        ext: 2,
    },
    DrawMultipleData {
        x: -8,
        y: 8,
        char_flags: 0x40a6,
        ext: 2,
    },
    DrawMultipleData {
        x: 8,
        y: 8,
        char_flags: 0x40a4,
        ext: 2,
    },
];

pub use z3_kit::natives::RING_X as KEESE_X_VELOCITY;

const SOLDIER_DRAW1_CHAR: [u8; 4] = [0x42, 0x42, 0x40, 0x44];
const SOLDIER_DRAW1_FLAGS: [u8; 4] = [0x40, 0, 0, 0];
const SOLDIER_DRAW1_Y: [i8; 26] = [
    7, 8, 7, 8, 8, 7, 8, 7, 8, 7, 8, 8, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8,
];
const SOLDIER_DRAW2_X: [i8; 104] = [
    -4, 4, 10, 10, -4, 4, 10, 10, -4, 4, 10, 10, -4, 4, 10, 10, -4, -4, 0, 0, -4, -4, 0, 0, -3, -3,
    0, 0, -3, -3, -4, 4, -3, -3, -4, 4, -3, -3, -4, 4, -3, -3, -4, 4, 12, 12, 0, 0, 12, 12, 0, 0,
    11, 11, 0, 0, -4, 4, 0, 0, -4, 4, 0, 0, -4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, -4, 4,
    0, 0, -4, 4, 0, 0, -4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
const SOLDIER_DRAW2_Y: [i8; 104] = [
    0, 0, 2, 10, 0, 0, 2, 10, 0, 0, 1, 9, 0, 0, 2, 10, -2, 6, 1, 1, -2, 6, 2, 2, -2, 6, 1, 1, -5,
    3, 0, 0, -4, 4, 0, 0, -4, 4, 0, 0, -5, 3, 0, 0, -2, 6, 1, 1, -2, 6, 2, 2, -2, 6, 1, 1, 0, 0, 8,
    8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8,
    8, 0, 0, 8, 8, 0, 0, 8, 8, 0, 0, 8, 8,
];
const SOLDIER_DRAW2_CHARACTER: [u8; 104] = [
    0x48, 0x49, 0x6d, 0x7d, 0x49, 0x48, 0x6d, 0x7d, 0x46, 0x46, 0x6d, 0x7d, 0x4b, 0x46, 0x6d, 0x7d,
    0x4d, 0x5d, 0x4e, 0x4e, 0x4d, 0x5d, 0x60, 0x60, 0x4d, 0x5d, 0x62, 0x62, 0x6d, 0x7d, 0x64, 0x64,
    0x6d, 0x7d, 0x66, 0x67, 0x6d, 0x7d, 0x67, 0x66, 0x6d, 0x7d, 0x64, 0x69, 0x4d, 0x5d, 0x4e, 0x4e,
    0x4d, 0x5d, 0x60, 0x60, 0x4d, 0x5d, 0x62, 0x62, 2, 3, 0x20, 0x20, 2, 0xc, 0x20, 0x20, 2, 0xc,
    0x20, 0x20, 8, 8, 0x20, 0x20, 0xe, 0xe, 0x20, 0x20, 0xe, 0xe, 0x20, 0x20, 5, 6, 0x20, 0x20,
    0x22, 6, 0x20, 0x20, 0x22, 6, 0x20, 0x20, 8, 8, 0x20, 0x20, 0xe, 0xe, 0x20, 0x20, 0xe, 0xe,
    0x20, 0x20,
];
const SOLDIER_DRAW2_FLAGS: [u8; 104] = [
    0, 0, 0, 0, 0x40, 0x40, 0, 0, 0, 0x40, 0, 0, 0, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0x40, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
    0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40,
    0x40, 0x40, 0x40, 0x40,
];
const SOLDIER_DRAW2_BIG: [u8; 104] = [
    2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2,
    0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 2, 2, 2, 2,
];
const SOLDIER_DRAW2_CEL_INDEX: [u8; 4] = [12, 12, 12, 4];
const SOLDIER_DRAW3_X: [i8; 28] = [
    -3, -3, -4, -4, -4, -4, -4, -4, -11, -3, -11, -3, -16, -8, 12, 12, 12, 12, 12, 12, 12, 12, 21,
    13, 21, 13, 24, 16,
];
const SOLDIER_DRAW3_Y: [i8; 28] = [
    11, 19, 11, 19, 10, 18, 14, 22, 8, 8, 8, 8, 6, 6, -10, -2, -9, -1, -9, -1, -16, -8, 8, 8, 8, 8,
    6, 6,
];
const SOLDIER_DRAW3_CHARACTER: [u8; 28] = [
    0x7b, 0x6b, 0x7b, 0x6b, 0x7b, 0x6b, 0x7b, 0x6b, 0x6c, 0x7c, 0x6c, 0x7c, 0x6c, 0x7c, 0x6b, 0x7b,
    0x6b, 0x7b, 0x6b, 0x7b, 0x6b, 0x7b, 0x6c, 0x7c, 0x6c, 0x7c, 0x6c, 0x7c,
];
const SOLDIER_DRAW3_FLAGS: [u8; 28] = [
    0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40,
    0x40, 0x40, 0x40, 0x40, 0x40,
];
const SOLDIER_DRAW3_CEL_INDEX: [u8; 4] = [4, 4, 4, 20];
pub use z3_kit::natives::RING_Y as KEESE_Y_VELOCITY;
pub const ZAZAK_Y_VELOCITY: [i8; 4] = [0, 0, 16, -16];
pub const FLUTE_BOY_ANIMAL_X_VELOCITY: [i8; 4] = [16, -16, 0, 0];
pub const DESERT_BARRIER_X_VELOCITY: [i8; 4] = [16, -16, 0, 0];
pub const DESERT_BARRIER_Y_VELOCITY: [i8; 4] = [0, 0, 16, -16];
pub const CRYSTAL_SWITCH_PALETTE: [u8; 2] = [2, 4];
pub const ZAZAK_DIRECTION: [u8; 8] = [2, 3, 2, 3, 0, 1, 0, 1];
pub const BAD_PULL_DOWN_SWITCH_X: [i8; 5] = [-4, 12, 0, -4, 4];
pub const BAD_PULL_DOWN_SWITCH_Y: [i8; 5] = [-3, -3, 0, 5, 5];
pub const BAD_PULL_DOWN_SWITCH_CHAR: [u8; 5] = [0xd2, 0xd2, 0xc4, 0xe4, 0xe4];
pub const BAD_PULL_DOWN_SWITCH_FLAGS: [u8; 5] = [0x40, 0, 0, 0x40, 0];
pub const BAD_PULL_DOWN_SWITCH_BIG: [u8; 5] = [0, 0, 2, 2, 2];
pub const BAD_PULL_SWITCH_TAB5: [u8; 6] = [0, 1, 2, 3, 4, 5];
pub const BAD_PULL_SWITCH_TAB4: [u8; 12] = [0, 0, 1, 1, 2, 2, 3, 3, 4, 5, 5, 5];
pub const THIEF_GRAPHICS: [u8; 12] = [11, 8, 2, 5, 9, 6, 0, 3, 10, 7, 1, 4];
pub const WISH_POND_X: [u8; 8] = [0, 4, 8, 12, 16, 20, 24, 0];
pub const WISH_POND_Y: [u8; 8] = [0, 8, 16, 24, 32, 40, 4, 36];
pub const WISH_POND_CEL_FLAGS: [u8; 76] = [
    5, 0xff, 5, 5, 5, 5, 5, 1, 2, 1, 1, 1, 2, 2, 2, 4, 4, 4, 1, 1, 2, 1, 1, 1, 2, 1, 2, 1, 4, 4, 2,
    1, 6, 1, 2, 1, 2, 2, 1, 2, 2, 4, 1, 1, 4, 2, 1, 4, 2, 2, 4, 4, 4, 2, 1, 4, 1, 2, 2, 1, 2, 2, 1,
    1, 4, 4, 1, 2, 2, 4, 4, 4, 2, 5, 2, 1,
];
pub const WISH_POND_ITEM_OFFSETS: [u8; 32] = [
    0, 4, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 17, 20, 21, 22, 22, 23, 24, 25, 28, 30, 31, 32, 33,
    33, 37, 40, 42, 42, 42, 42,
];
pub const WISH_POND_ITEM_DATA: [u8; 50] = [
    0x3a, 0x3a, 0x3b, 0x3b, 0x0c, 0x2a, 0x0a, 0x27, 0x29, 0x0d, 0x07, 0x08, 0x0f, 0x10, 0x11, 0x12,
    0x09, 0x13, 0x14, 0x4a, 0x21, 0x1d, 0x15, 0x18, 0x19, 0x31, 0x1a, 0x1a, 0x1b, 0x1c, 0x4b, 0x1e,
    0x1f, 0x49, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x22, 0x23, 0x29, 0x16, 0x2b, 0x2c, 0x2d, 0x3d,
    0x3c, 0x48,
];
pub const SOLDIER_DRAW_SHADOW: [u8; 4] = [0xc, 0xc, 0xa, 0xa];
pub const HOBO_DRAW_DATA: [DrawMultipleData; 12] = [
    DrawMultipleData {
        x: -5,
        y: 3,
        char_flags: 0x00a6,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: 3,
        char_flags: 0x00a7,
        ext: 2,
    },
    DrawMultipleData {
        x: -5,
        y: 3,
        char_flags: 0x00a6,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: 3,
        char_flags: 0x00a7,
        ext: 2,
    },
    DrawMultipleData {
        x: -5,
        y: 3,
        char_flags: 0x00ab,
        ext: 0,
    },
    DrawMultipleData {
        x: 3,
        y: 3,
        char_flags: 0x00a7,
        ext: 2,
    },
    DrawMultipleData {
        x: -5,
        y: 3,
        char_flags: 0x00a6,
        ext: 2,
    },
    DrawMultipleData {
        x: 3,
        y: 3,
        char_flags: 0x00a7,
        ext: 2,
    },
    DrawMultipleData {
        x: 5,
        y: -11,
        char_flags: 0x008a,
        ext: 2,
    },
    DrawMultipleData {
        x: -5,
        y: 3,
        char_flags: 0x00ab,
        ext: 0,
    },
    DrawMultipleData {
        x: 3,
        y: 3,
        char_flags: 0x0088,
        ext: 2,
    },
    DrawMultipleData {
        x: -5,
        y: 3,
        char_flags: 0x00a6,
        ext: 2,
    },
];
pub const WATER_TURBULENCE_DRAW_DATA: [DrawMultipleData; 6] = [
    DrawMultipleData {
        x: -10,
        y: 14,
        char_flags: 0x00c0,
        ext: 2,
    },
    DrawMultipleData {
        x: -5,
        y: 16,
        char_flags: 0x40c0,
        ext: 2,
    },
    DrawMultipleData {
        x: -2,
        y: 18,
        char_flags: 0x00c0,
        ext: 2,
    },
    DrawMultipleData {
        x: 2,
        y: 18,
        char_flags: 0x40c0,
        ext: 2,
    },
    DrawMultipleData {
        x: 5,
        y: 16,
        char_flags: 0x00c0,
        ext: 2,
    },
    DrawMultipleData {
        x: 10,
        y: 14,
        char_flags: 0x40c0,
        ext: 2,
    },
];

// Source tables declared before the two 243-entry dispatch tables but consumed
// by definitions in later source banks. They live here because their C
// definitions are part of this bank's line range.
pub const PRIEST_DRAW_DATA: [(i8, i8, u16, u8); 20] = [
    (0, -8, 0x0e20, 2),
    (0, 0, 0x0e26, 2),
    (0, -8, 0x0e20, 2),
    (0, 0, 0x4e26, 2),
    (0, -8, 0x0e0e, 2),
    (0, 0, 0x0e24, 2),
    (0, -8, 0x0e0e, 2),
    (0, 0, 0x0e24, 2),
    (0, -8, 0x0e22, 2),
    (0, 0, 0x0e28, 2),
    (0, -8, 0x0e22, 2),
    (0, 0, 0x0e2a, 2),
    (0, -8, 0x4e22, 2),
    (0, 0, 0x4e28, 2),
    (0, -8, 0x4e22, 2),
    (0, 0, 0x4e2a, 2),
    (-7, 1, 0x0e0a, 2),
    (3, 3, 0x0e0c, 2),
    (-7, 1, 0x0e0a, 2),
    (3, 3, 0x0e0c, 2),
];
pub const CRYSTAL_MAIDEN_TRANSFER: [u8; 16] = [
    0x20, 0xc0, 0x20, 0xc0, 0, 0xa0, 0, 0xa0, 0x40, 0x80, 0x40, 0x60, 0x40, 0x80, 0x40, 0x60,
];
pub const CRYSTAL_MAIDEN_SPRITE_DATA: [(i8, i8, u16, u8); 16] = [
    (1, -7, 0x0120, 2),
    (1, 3, 0x0122, 2),
    (1, -7, 0x0120, 2),
    (1, 3, 0x4122, 2),
    (1, -7, 0x0120, 2),
    (1, 3, 0x0122, 2),
    (1, -7, 0x0120, 2),
    (1, 3, 0x4122, 2),
    (1, -7, 0x0120, 2),
    (1, 3, 0x0122, 2),
    (1, -7, 0x0120, 2),
    (1, 3, 0x0122, 2),
    (1, -7, 0x4120, 2),
    (1, 3, 0x4122, 2),
    (1, -7, 0x4120, 2),
    (1, 3, 0x4122, 2),
];
pub const HEART_REFILL_ACCEL_X: [i8; 2] = [1, -1];
pub const HEART_REFILL_VELOCITY_TARGET: [i8; 2] = [10, -10];
pub const THROWABLE_SCENERY_CHARACTER: [u8; 12] = [
    0x42, 0x44, 0x46, 0, 0x46, 0x44, 0x42, 0x44, 0x44, 0, 0x46, 0x44,
];
pub const THROWABLE_SCENERY_FLAGS: [u8; 9] = [0xc, 0xc, 0xc, 0, 0, 0, 0xb0, 0x08, 0xb4];
pub const THROWABLE_SCENERY_LARGE_X: [i16; 4] = [-8, 8, -8, 8];
pub const THROWABLE_SCENERY_LARGE_Y: [i16; 4] = [-14, -14, 2, 2];
pub const THROWABLE_SCENERY_LARGE_FLAGS: [u8; 4] = [0, 0x40, 0x80, 0xc0];
pub const THROWABLE_SCENERY_LARGE_X2: [i16; 3] = [-6, 0, 6];
pub const THROWABLE_SCENERY_LARGE_CEL_FLAGS: [u8; 2] = [0xc, 0];
pub const SCATTER_DEBRIS_X: [i8; 4] = [-8, 8, -8, 8];
pub const SCATTER_DEBRIS_Y: [i8; 4] = [-8, -8, 8, 8];
pub const MOVABLE_MANTLE_X: [u8; 6] = [0, 0x10, 0x20, 0, 0x10, 0x20];
pub const MOVABLE_MANTLE_Y: [u8; 6] = [0, 0, 0, 0x10, 0x10, 0x10];
pub const MOVABLE_MANTLE_CHARACTER: [u8; 6] = [0xc, 0xe, 0xc, 0x2c, 0x2e, 0x2c];
pub const MOVABLE_MANTLE_FLAGS: [u8; 6] = [0x31, 0x31, 0x71, 0x31, 0x31, 0x71];
pub const SPRITE_SIMPLIFIED_TILE_ATTRIBUTE: [u8; 256] = [
    0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 1, 1, 1, 1, 0, 3, 3, 3,
    0, 0, 0, 0, 0, 0, 1, 1, 4, 4, 4, 4, 4, 4, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
pub const LARGE_SHADOW_DRAW_DATA: [(i8, i8, u16, u8); 15] = [
    (-6, 19, 0x086c, 2),
    (0, 19, 0x086c, 2),
    (6, 19, 0x086c, 2),
    (-5, 19, 0x086c, 2),
    (0, 19, 0x086c, 2),
    (5, 19, 0x086c, 2),
    (-4, 19, 0x086c, 2),
    (0, 19, 0x086c, 2),
    (4, 19, 0x086c, 2),
    (-3, 19, 0x086c, 2),
    (0, 19, 0x086c, 2),
    (3, 19, 0x086c, 2),
    (-2, 19, 0x086c, 2),
    (0, 19, 0x086c, 2),
    (2, 19, 0x086c, 2),
];
pub const HELMASAUR_SEQUENCE: [u8; 32] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 7, 6, 5, 4, 3, 2, 1,
];
pub const FLUTE_BOY_ANIMAL_CEL_FLAGS: [u8; 2] = [0x40, 0];
pub const FLUTE_BOY_ANIMAL_GRAPHICS: [u8; 3] = [0, 1, 2];
pub const GIBO_CEL_FLAGS: [u8; 4] = [0, 0x40, 0xc0, 0x80];
pub const GIBO_CEL_FLAGS_2: [u8; 2] = [11, 7];
pub const BLIND_HEAD_DRAW_CHARACTER: [u8; 16] = [
    0x86, 0x86, 0x84, 0x82, 0x80, 0x82, 0x84, 0x86, 0x86, 0x86, 0x88, 0x8a, 0x8c, 0x8a, 0x88, 0x86,
];
pub const BLIND_HEAD_DRAW_FLAGS: [u8; 16] = [
    0, 0, 0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0, 0, 0,
];
pub const GANON_G_FUNCTION_2: [u8; 16] = [8, 7, 6, 5, 4, 3, 2, 1, 8, 7, 6, 5, 4, 3, 2, 1];
pub const SPRITE_TUTORIAL_ENTITIES: [u8; 4] = [2, 1, 0, 3];
pub const SPAWN_BEE_INITIAL_DELAY: [u8; 4] = [64, 64, 255, 255];
pub const SPAWN_BEE_INITIAL_VELOCITY: [i8; 8] = [15, 5, -5, -15, 20, 10, -10, -20];
pub const GANON_DRAW_X: [i8; 204] = [
    18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 16,
    -8, 8, -8, 8, -18, -18, 16, -8, 8, -11, 11, 16, -8, 8, -8, 8, -18, -18, 16, -8, 8, -11, 11, 16,
    -8, 8, -8, 8, -18, -18, 16, -8, 8, -11, 11, 18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 18,
    -8, 8, -8, 8, -18, -18, 18, -8, 8, -8, 8, 18, -8, 8, -8, 8, -18, -18, 18, -8, 8, -11, 11, -8,
    8, -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -8, 8, -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -8, 8,
    -8, 8, -8, 8, -10, 10, -18, -18, 18, 18, -8, 8, -8, 8, -8, 8, -10, 10, -18, -18, 18, 18, -8, 8,
    -8, 8, -8, 8, -10, 10, -18, -18, 18, 18, -8, 8, -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -8, 8,
    -8, 8, -8, 8, -8, 8, -18, -18, 18, 18, -7, -8, 8, -8, 8, -9, 8, -14, -14, -8, 8, 8, -8, 8, -8,
    8, -18, -18, 18, 18, -8, 8, -11, 11,
];
pub const GANON_DRAW_Y: [i8; 204] = [
    -8, -16, -16, -13, -13, -9, -1, -16, 3, 3, 8, 8, -8, -16, -16, -13, -13, -9, -1, -16, 3, 3, 8,
    8, 5, -10, -10, -13, -13, -7, 1, -3, 3, 3, 8, 8, 5, -10, -10, -13, -13, -7, 1, -3, 3, 3, 8, 8,
    5, -10, -10, -13, -13, -7, 1, -3, 3, 3, 8, 8, -1, -16, -16, -13, -13, -9, -1, -9, 3, 3, 8, 8,
    -10, -16, -16, -13, -13, -18, -10, -18, 3, 3, 8, 8, 1, -10, -10, -13, -13, -7, 1, -7, 3, 3, 8,
    8, -12, -12, 4, 4, -18, -18, 10, 10, -16, -8, -4, 4, -12, -12, 4, 4, -18, -18, 10, 10, -16, -8,
    -4, 4, -12, -12, 4, 4, -12, -12, 10, 10, -4, 4, -4, 4, -12, -12, 4, 4, -12, -12, 10, 10, -4, 4,
    -4, 4, -12, -12, 4, 4, -12, -12, 10, 10, -4, 4, -4, 4, -12, -12, 4, 4, -18, -18, 10, 10, -4, 4,
    -4, 4, -12, -12, 4, 4, -18, -18, 10, 10, -16, -8, -16, -8, -7, -12, -12, 4, 4, 7, 13, -11, -4,
    -16, -16, -16, -10, -10, -13, -13, -7, -7, -7, -7, 3, 3, 8, 8,
];
pub const GANON_DRAW_CHARACTER: [u8; 204] = [
    0x16, 0, 0, 2, 2, 8, 0x18, 6, 0x22, 0x22, 0x20, 0x20, 0x46, 0, 0, 2, 2, 8, 0x18, 0x36, 0x22,
    0x22, 0x20, 0x20, 0x1a, 0, 0, 4, 4, 0x38, 0x48, 0xa, 0x24, 0x24, 0x20, 0x20, 0x1a, 0x40, 0x42,
    4, 4, 0x38, 0x48, 0xa, 0x24, 0x24, 0x20, 0x20, 0x1a, 0x42, 0x40, 4, 4, 0x38, 0x48, 0xa, 0x24,
    0x24, 0x20, 0x20, 0x18, 0, 0, 2, 2, 8, 0x18, 8, 0x22, 0x22, 0x20, 0x20, 0x16, 0x6a, 0x6a, 0xe,
    0xe, 6, 0x16, 6, 0x22, 0x22, 0x20, 0x20, 0x48, 0, 0, 4, 4, 0x38, 0x48, 0x38, 0x24, 0x24, 0x20,
    0x20, 0x4e, 0x4e, 0x6e, 0x6e, 0x6c, 0x6c, 0xa2, 0xa2, 0xc, 0x1c, 0x3c, 0x4c, 0x4e, 0x4e, 0x6e,
    0x6e, 0x6c, 0x6c, 0xa2, 0xa2, 0x3a, 0x4a, 0x3c, 0x4c, 0x84, 0x84, 0xa4, 0xa4, 0xa0, 0xa0, 0xa2,
    0xa2, 0x3c, 0x4c, 0x3c, 0x4c, 0x84, 0x84, 0xa4, 0xa4, 0x80, 0x82, 0xa2, 0xa2, 0x3c, 0x4c, 0x3c,
    0x4c, 0x84, 0x84, 0xa4, 0xa4, 0x82, 0x80, 0xa2, 0xa2, 0x3c, 0x4c, 0x3c, 0x4c, 0x4e, 0x4e, 0x6e,
    0x6e, 0x6c, 0x6c, 0xa2, 0xa2, 0x3c, 0x4c, 0x3c, 0x4c, 0x4e, 0x4e, 0x6e, 0x6e, 0x6c, 0x6c, 0xa2,
    0xa2, 0xc, 0x1c, 0xc, 0x1c, 0xe0, 0xc6, 0xc8, 0xe6, 0xe8, 0x20, 0x20, 8, 0x18, 0xc0, 0xc2,
    0xc2, 0, 0, 0xce, 0xce, 0xec, 0xec, 0xec, 0xec, 0xee, 0xee, 0xc4, 0xc4,
];
pub const GANON_DRAW_FLAGS: [u8; 204] = [
    0x4c, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0x4c, 0x4c, 0xc, 0x4c, 0xa, 0x4a,
    0xc, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0x4c, 0x4c, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0xc, 0x4c, 0xa, 0x4a,
    0xc, 0x4c, 0x4c, 0xc, 0xc, 0xa, 0x4a, 0xc, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0x4c, 0x4c, 0x4c, 0x4c,
    0xa, 0x4a, 0xc, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0x4c, 0x4c, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0xc, 0x4c,
    0xa, 0x4a, 0xc, 0x4c, 0x4c, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0x4c, 0x4c,
    0xc, 0x4c, 0xa, 0x4a, 0xc, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0x4c, 0xa, 0x4a, 0xa, 0x4a, 0xc, 0x4c,
    0xc, 0x4c, 0xc, 0xc, 0x4c, 0x4c, 0xa, 0x4a, 0xa, 0x4a, 0xc, 0x4c, 0xc, 0x4c, 0xc, 0xc, 0x4c,
    0x4c, 0xa, 0x4a, 0xa, 0x4a, 0xc, 0x4c, 0xc, 0x4c, 0xc, 0xc, 0x4c, 0x4c, 0xa, 0x4a, 0xa, 0x4a,
    0xc, 0xc, 0xc, 0x4c, 0xc, 0xc, 0x4c, 0x4c, 0xa, 0x4a, 0xa, 0x4a, 0x4c, 0x4c, 0xc, 0x4c, 0xc,
    0xc, 0x4c, 0x4c, 0xa, 0x4a, 0xa, 0x4a, 0xc, 0x4c, 0xc, 0x4c, 0xc, 0xc, 0x4c, 0x4c, 0xa, 0x4a,
    0xa, 0x4a, 0xc, 0x4c, 0xc, 0x4c, 0xc, 0xc, 0x4c, 0x4c, 0xc, 0xa, 0xa, 0xa, 0xa, 0xc, 0x4c, 0xc,
    0xc, 0xc, 0xc, 0xc, 0xc, 0x4c, 0xa, 0x4a, 0xc, 0xc, 0x4c, 0x4c, 0xa, 0x4a, 0xc, 0x4c,
];
pub const GANON_DRAW_CHARACTER_2: [u8; 12] = [
    0x40, 0x42, 0, 0, 0x42, 0x40, 0x82, 0x80, 0xa0, 0xa0, 0x80, 0x82,
];
pub const GANON_DRAW_FLAGS_2: [u8; 12] = [0, 0, 0, 0x40, 0x40, 0x40, 0x40, 0x40, 0, 0x40, 0, 0];

// These two unused C globals are retained for source-inventory parity.
pub static mut CTR: i32 = 0;
pub static mut FOO: bool = false;

const BOTTLE_OFFER: Offer = Offer {
    asks: 0xd1,
    price: 100,
    yes: 0xd2,
    no: 0xd3,
};
const CATCHES: Catches = Catches {
    says: [0xd5, 0xd6],
    for_bee: 0xdb,
    for_fish: BOTTLE_VENDOR_FISH_REWARD_TYPE,
};
const FLIPPER_OFFER: Offer = Offer {
    asks: 0x142,
    price: 500,
    yes: 0x144,
    no: 0x145,
};
const ARCHERY: minigames::Game = minigames::Game {
    asks: 0x85,
    price: 20,
    begins: 0x86,
    no: 0x87,
    goes_on: 0x88,
    over: 0x88,
};

pub trait FolkRuntime: z3_engine::characters::sprite::SpriteHooks {
    fn sprite_active_cross_bank(&mut self, _game: &mut Game<'_>, _slot: usize, _kind: u8) {}

    fn draw_moldorm_segment(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
        _pieces: &[DrawMultipleData; 4],
    ) {
    }

    fn fortune_teller_perform_pseudo_science(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn link_reset_properties_a(&mut self, _game: &mut Game<'_>) {}

    fn add_tossed_pond_item(&mut self, _game: &mut Game<'_>, _item: u8) {}

    fn hud_refresh_icon(&mut self, _game: &mut Game<'_>) {}

    fn sprite_spawn_dynamically(
        &mut self,
        _game: &mut Game<'_>,
        _parent: usize,
        _kind: u8,
    ) -> Option<(usize, SpriteSpawnInfo)> {
        None
    }

    fn palette_assert_translucency_swap(&mut self, _game: &mut Game<'_>) {}

    fn palette_filter_wish_ponds(&mut self, _game: &mut Game<'_>) {}

    fn palette_filter_sp5f(&mut self, _game: &mut Game<'_>) {}

    fn palette_revert_translucency_swap(&mut self, _game: &mut Game<'_>) {}

    fn palette_filter_restore_sp5f(&mut self, _game: &mut Game<'_>) {}

    fn sprite_spawn_dynamically_ex(
        &mut self,
        _game: &mut Game<'_>,
        _parent: usize,
        _kind: u8,
        _limit: usize,
    ) -> Option<(usize, SpriteSpawnInfo)> {
        None
    }

    fn queue_sfx2_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sound: u8) {}

    fn queue_sfx1_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sound: u8) {}

    fn movable_mantle_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_repel_dash(&mut self, _game: &mut Game<'_>) {}

    fn prep_cel_coord_or_double_ret(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
    ) -> Option<PrepCelCoordsRet> {
        None
    }

    fn draw_shadow_custom(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
        _info: &PrepCelCoordsRet,
        _size: u8,
    ) {
    }

    fn sprite_cannonball(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn bee_handle_interactions(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_find_empty_bottle(&mut self, _game: &mut Game<'_>) -> i32 {
        -1
    }

    fn wizzbeam_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn prep_cel_coord(&mut self, _game: &mut Game<'_>, _slot: usize) -> PrepCelCoordsRet {
        PrepCelCoordsRet::default()
    }

    fn load_follower_graphics(&mut self, _game: &mut Game<'_>) {}

    fn follower_initialize(&mut self, _game: &mut Game<'_>) {}

    fn sprite_sidenexx(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn trinexx_fire_add_fire_garnish(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_cc_cd_common(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_cd_spawn_garnish(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn draw_multiple_player_deferred(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
        _pieces: &[DrawMultipleData; 4],
    ) {
    }

    fn landmine_hitboxes_overlap(&mut self, _game: &mut Game<'_>, _slot: usize) -> bool {
        false
    }

    fn draw_multiple(&mut self, _game: &mut Game<'_>, _slot: usize, _pieces: &[DrawMultipleData]) {}

    fn draw_multiple_with_info(
        &mut self,
        game: &mut Game<'_>,
        slot: usize,
        pieces: &[DrawMultipleData],
        _info: &mut PrepCelCoordsRet,
    ) {
        self.draw_multiple(game, slot, pieces);
    }

    fn helmasaur_fireball_tri_split(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn helmasaur_fireball_quad_split(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn queue_sfx3_with_pan(&mut self, _game: &mut Game<'_>, _slot: usize, _sound: u8) {}

    fn archery_game_guy_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_initialize_secondary_item_minigame(&mut self, _game: &mut Game<'_>, _kind: u8) {}

    fn sprite_direction_to_face_link(&mut self, _game: &mut Game<'_>, _slot: usize) -> (u8, u8) {
        (0, 0)
    }

    /// Mirrors the single C `Sprite_DirectionToFaceLink` call: the returned
    /// direction and both byte-sized deltas are produced together.
    fn sprite_direction_and_deltas(&mut self, _game: &mut Game<'_>, _slot: usize) -> (u8, u8, u8) {
        (0, 0, 0)
    }

    fn sprite_spawn_fireball(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_spawn_probe_always(&mut self, _game: &mut Game<'_>, _slot: usize, _angle: u8) {}

    fn sprite_draw_shadow(&mut self, _game: &mut Game<'_>, _slot: usize, _info: &PrepCelCoordsRet) {
    }

    fn sprite_book_of_mudora(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_lumberjack_tree(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn fireball_spawn_trail_garnish(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn zora_fireball_shield_overlap(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
        _x: u16,
        _y: u16,
        _width: u8,
        _height: u8,
    ) -> bool {
        false
    }

    fn sprite_zora_regurgitate_flippers(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_convert_velocity_to_angle(&mut self, _x_velocity: u8, _y_velocity: u8) -> u8 {
        0
    }

    fn toppo_flustered(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_bomb_hitbox_overlaps(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
        _x: u16,
        _y: u16,
        _size: u8,
    ) -> bool {
        false
    }

    fn probe_check_tile_solidity(&mut self, _game: &mut Game<'_>, _slot: usize) -> bool {
        false
    }

    fn sprite_is_below_link(&mut self, _game: &mut Game<'_>, _slot: usize) -> bool {
        false
    }

    fn sprite_is_right_of_link(&mut self, _game: &mut Game<'_>, _slot: usize) -> bool {
        false
    }

    fn priest_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn uncle_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn draw_multiple_player_deferred_slice(
        &mut self,
        _game: &mut Game<'_>,
        _slot: usize,
        _pieces: &[DrawMultipleData],
    ) -> PrepCelCoordsRet {
        PrepCelCoordsRet::default()
    }

    fn lady_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_chicken_lady(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn snitch_spawn_guard(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn overworld_draw_wooden_door(&mut self, _game: &mut Game<'_>, _position: u16, _open: bool) {}

    fn running_boy_spawn_dust_garnish(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn bottle_merchant_detect_fish(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn bottle_merchant_buy_bee(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn bottle_merchant_buy_fish(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn crystal_maiden_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn save_palace_deaths(&mut self, _game: &mut Game<'_>) {}

    fn dungeon_flag_room_data_quadrants(&mut self, _game: &mut Game<'_>) {}

    fn sprite_become_follower(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_load_graphics_properties_light_world_only(&mut self, _game: &mut Game<'_>) {}

    fn decode_animated_sprite_tile_variable(&mut self, _game: &mut Game<'_>, _index: u8) {}

    fn sprite_draw_water_ripple_with_cel_adjust(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn sprite_spawn_water_splash(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn dust_cloud_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn medallion_tablet_draw(&mut self, _game: &mut Game<'_>, _slot: usize) {}

    fn bombos_tablet_start_cutscene(&mut self, _game: &mut Game<'_>) {}

    fn ether_tablet_start_cutscene(&mut self, _game: &mut Game<'_>) {}
}

pub struct Folk<'a, 'r, R: FolkRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<'a, 'r, R: FolkRuntime> Folk<'a, 'r, R> {
    /// Asks the engine about the characters.
    fn body(&mut self) -> Sprite<'_, '_, R> {
        Sprite::new(self.game.bytes_mut(), self.runtime)
    }

    /// What everyone can do.
    fn mind(&mut self) -> Mind<'_, 'r, R> {
        Mind::new(self.game, self.runtime)
    }

    /// The original's own part of what the kit's routines do.
    const fn of(mind: &'a mut Mind<'_, 'r, R>) -> Self {
        Self {
            game: mind.game,
            runtime: mind.host,
        }
    }
}

impl<R: FolkRuntime> Folk<'_, '_, R> {
    /// Exact 243-entry active-table routing. Entries whose C definitions begin
    /// after this file cross the explicit runtime boundary with their table
    /// index intact.
    pub fn dispatch_active(&mut self, slot: usize, kind: u8)
    where
        R: crate::creatures::CreaturesRuntime
            + crate::rulers::RulersRuntime
            + crate::dwellers::DwellersRuntime,
    {
        assert!(kind <= 0xf2, "sprite active type outside 0..=0xf2");
        if kind == 3 || self.dispatch_active_local(slot, kind) {
            return;
        }
        let handled = crate::creatures::Creatures {
            game: self.game,
            runtime: self.runtime,
        }
        .dispatch_active_local(slot, kind);
        let handled = handled
            || (crate::rulers::Rulers {
                game: self.game,
                runtime: self.runtime,
            })
            .dispatch_active(slot, kind);
        if !handled
            && !(crate::dwellers::Dwellers {
                game: self.game,
                runtime: self.runtime,
            })
            .dispatch_active(slot, kind)
        {
            self.runtime.sprite_active_cross_bank(self.game, slot, kind);
        }
    }

    /// Exact 243-entry prep-table routing, with the definitions of other files passed
    /// through the same stable sprite-type index.
    pub fn dispatch_prep(&mut self, slot: usize, kind: u8)
    where
        R: crate::creatures::CreaturesRuntime
            + crate::rulers::RulersRuntime
            + crate::dwellers::DwellersRuntime,
    {
        assert!(kind <= 0xf2, "sprite prep type outside 0..=0xf2");
        if kind == 3 || self.dispatch_prep_local(slot, kind) {
            return;
        }
        if !(crate::rulers::Rulers {
            game: self.game,
            runtime: self.runtime,
        })
        .dispatch_prep(slot, kind)
            && !(crate::dwellers::Dwellers {
                game: self.game,
                runtime: self.runtime,
            })
            .dispatch_prep(slot, kind)
        {
            crate::creatures::Creatures {
                game: self.game,
                runtime: self.runtime,
            }
            .sprite_module_initialize_after_properties(slot);
        }
    }

    /// Dispatches the active-table entries whose target definitions are owned
    /// by this source bank. Returns `false` for entries owned by later banks.
    pub fn dispatch_active_local(&mut self, slot: usize, kind: u8) -> bool {
        match kind {
            0x04..=0x07 => self.pull_switch_bounce(slot),
            0x32 => self.sprite_quarrel_bros(slot),
            0x34 => self.sprite_young_snitch_lady(slot),
            0x35 => self.sprite_inn_keeper(slot),
            0x36 => self.sprite_witch(slot),
            0x3b => self.sprite_dash_item(slot),
            0x3d => self.sprite_old_snitch_lady(slot),
            0x41..=0x43 => self.sprite_41_blue_guard(slot),
            0x44 => self.sprite_44_bluesain_bolt(slot),
            0x45 => self.sprite_45_hog_spear_man(slot),
            0x46 => self.sprite_46_blue_archer(slot),
            0x47 => self.sprite_47_green_bush_guard(slot),
            0x48 => self.sprite_48_red_javelin_guard(slot),
            0x49 => self.sprite_49_red_bush_guard(slot),
            0x4a => self.sprite_4a_bomb_guard(slot),
            0x4b => self.sprite_4b_green_knife_guard(slot),
            0x4c => self.sprite_4c_geldman(slot),
            0x4d => self.sprite_4d_toppo(slot),
            0x4e | 0x4f => self.sprite_4e_popo(slot),
            0x50 => self.sprite_50_cannonball(slot),
            0x51 => self.sprite_51_armos_statue(slot),
            0x52 => self.sprite_52_king_zora(slot),
            0x53 => self.sprite_53_armos_knight(slot),
            0x54 => self.sprite_54_lanmolas(slot),
            0x55 => self.sprite_55_zora(slot),
            0x56 => self.sprite_56_walking_zora(slot),
            0x57 => self.sprite_57_desert_statue(slot),
            0x58 => self.sprite_58_crab(slot),
            0x59 => self.sprite_59_lost_woods_bird(slot),
            0x5a => self.sprite_5a_lost_woods_squirrel(slot),
            0x5b | 0x5c => self.sprite_5b_spark_clockwise(slot),
            0x5d..=0x60 => self.sprite_5d_roller_vertical_down_first(slot),
            0x61 => self.sprite_61_beamos(slot),
            0x62 => self.sprite_62_master_sword(slot),
            0x63 => self.sprite_63_debirando_pit(slot),
            0x64 => self.sprite_64_debirando(slot),
            0x65 => self.sprite_65_archery_game(slot),
            0x66..=0x69 => self.sprite_66_wall_cannon_vertical_left(slot),
            0x6a => self.sprite_6a_ball_n_chain(slot),
            0x6b => self.sprite_6b_cannon_trooper(slot),
            0x6c => self.sprite_6c_mirror_portal(slot),
            0x6d => self.sprite_6d_rat(slot),
            0x6e => self.sprite_6e_rope(slot),
            0x6f => self.sprite_6f_keese(slot),
            0x70 => self.sprite_70_king_helmasaur_fireball(slot),
            0x74 => self.sprite_running_man(slot),
            0x75 => self.sprite_bottle_vendor(slot),
            0x76 => self.sprite_76_zelda(slot),
            0xcc => self.sprite_cc(slot),
            0xcd => self.sprite_cd(slot),
            0xe7 => self.sprite_e7_mushroom(slot),
            0xe8 => self.sprite_e8_fake_sword(slot),
            0xe9 => self.sprite_e9_potion_shop(slot),
            0xea => self.sprite_heart_container(slot),
            0xeb => self.sprite_heart_piece(slot),
            0xee => self.sprite_ee_movable_mantle(slot),
            _ => return false,
        }
        true
    }

    /// Dispatches prep-table entries whose exact target definitions are owned
    /// by this bank. Later source banks own the remaining prep entries.
    pub fn dispatch_prep_local(&mut self, slot: usize, kind: u8) -> bool {
        match kind {
            0x74 => self.sprite_prep_running_man(slot),
            0xe7 => self.sprite_prep_mushroom(slot),
            0xe8 => Self::sprite_prep_fake_sword(slot),
            0xe9 => self.sprite_prep_potion_shop(slot),
            0xea => self.sprite_prep_heart_container(slot),
            0xf2 => self.sprite_prep_medallion_table(slot),
            _ => return false,
        }
        true
    }

    #[must_use]
    fn cel_current_index(&self) -> usize {
        crate::cel::current_index(self.game)
    }

    #[must_use]
    fn sprite_x(&self, slot: usize) -> u16 {
        self.game.sprite(slot).x()
    }

    #[must_use]
    fn sprite_y(&self, slot: usize) -> u16 {
        self.game.sprite(slot).y()
    }

    fn set_sprite_x(&mut self, slot: usize, x: u16) {
        self.game.set_sprite_x_low(slot, x as u8);
        self.game.set_sprite_x_high(slot, (x >> 8) as u8);
    }

    fn set_sprite_y(&mut self, slot: usize, y: u16) {
        self.game.set_sprite_y_low(slot, y as u8);
        self.game.set_sprite_y_high(slot, (y >> 8) as u8);
    }

    fn set_spawned_coordinates(&mut self, slot: usize, info: &SpriteSpawnInfo) {
        self.set_sprite_x(slot, info.r0_x);
        self.set_sprite_y(slot, info.r2_y);
        self.game.set_sprite_z(slot, info.r4_z);
    }

    pub fn sprite_prep_incr_xy_low8(&mut self, slot: usize) {
        self.game
            .set_sprite_x_low(slot, self.game.sprite(slot).x_low().wrapping_add(8));
        self.game
            .set_sprite_y_low(slot, self.game.sprite(slot).y_low().wrapping_add(8));
    }
}

#[cfg(test)]
mod tests;
