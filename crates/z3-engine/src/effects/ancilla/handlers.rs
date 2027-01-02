//! Local one-for-one translation of `c/src/ancilla.c` handlers and constructors.
//!
//! Genuine sprite, tile, graphics, and overworld calls cross the explicit
//! [`AncillaRuntime`] boundary; ancilla-owned state transitions remain local.

mod arrows;
mod bird;
mod blocks;
mod bombs;
mod boomerang;
mod dust;
mod hookshot;
mod medallions;
mod receipts;
mod rods;
mod sword;

use super::{ANCILLA_COUNT, Ancilla, AncillaHitBox, AncillaRuntime, PFLAGS, ProjectSpeed};
use crate::characters::sprite::PairU8;
use crate::characters::sprite_state::SPRITE_CAPACITY;
use crate::characters::{PowderEffect, props};
use crate::features::*;
use crate::fields::{self as at, Field};
use crate::hero::Hero;
use crate::hero::names::*;
use crate::quest::{Celebration, Spell};
use crate::sound::{SoundPort, SoundRequest};
use crate::state::numbers::Amount;
use crate::state::shared::{Earthquake, Firestorm, Lightning, Ring, WallBlast};
use crate::words::{
    BELOW_ZERO, HALF_ROOM, ON_GROUND, OTHER_WORLD, ROOM_DOTS, ROOM_TILES, RULER_GONE, TILE, act,
    busy, button, doing, effect, faces, gift, ground, near, noise, opens, scene, shown, tool,
    towards, way,
};
use crate::{drawing::cel, turn::frame_support};

mod names;
use names::*;

/// The two spells that come down where the hero stands.
fn falls_from_sky(item: u8) -> bool {
    const ETHER: u8 = 0x0f;
    const BOMBOS: u8 = 0x10;
    matches!(item, ETHER | BOMBOS)
}

const RECEIVE_ITEM_SIZE: [u8; 76] = [
    0, 0, 0, 0, 0, 2, 2, 0, 0, 0, 0, 0, 0, 2, 2, 2, 2, 2, 2, 0, 2, 0, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2, 0, 0, 0, 2, 2, 2, 2, 2, 2, 2, 2, 2,
    2, 2, 0, 0, 2, 0, 2, 2, 2, 0, 2, 2,
];
const RECEIVE_ITEM_FLAGS: [u8; 76] = [
    5, 0xff, 5, 5, 5, 5, 5, 1, 2, 1, 1, 1, 2, 2, 2, 4, 4, 4, 1, 1, 2, 1, 1, 1, 2, 1, 2, 1, 4, 4, 2,
    1, 6, 1, 2, 1, 2, 2, 1, 2, 2, 4, 1, 1, 4, 2, 1, 4, 2, 2, 4, 4, 4, 2, 1, 4, 1, 2, 2, 1, 2, 2, 1,
    1, 4, 4, 1, 2, 2, 4, 4, 4, 2, 5, 2, 1,
];
const RECEIVE_ITEM_GFX: [u8; 76] = [
    6, 0x18, 0x18, 0x18, 0x2d, 0x20, 0x2e, 9, 9, 0x0a, 8, 5, 0x10, 0x0b, 0x2c, 0x1b, 0x1a, 0x1c,
    0x14, 0x19, 0x0c, 7, 0x1d, 0x2f, 7, 0x15, 0x12, 0x0d, 0x0d, 0x0e, 0x11, 0x17, 0x28, 0x27, 4, 4,
    0x0f, 0x16, 3, 0x13, 1, 0x1e, 0x10, 0, 0, 0, 0, 0, 0, 0x30, 0x22, 0x21, 0x24, 0x24, 0x24, 0x23,
    0x23, 0x23, 0x29, 0x2a, 0x2c, 0x2b, 3, 3, 0x34, 0x35, 0x31, 0x33, 2, 0x32, 0x36, 0x37, 0x2c, 6,
    0x0c, 0x38,
];

const TILE_COLL0_ATTRS: [u8; 256] = [
    0, 1, 0, 3, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 2, 2, 2, 2, 0, 3, 3, 3,
    0, 0, 0, 0, 0, 0, 1, 1, 4, 4, 4, 4, 4, 4, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 3, 3, 3,
    0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 0,
    0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];
const TILE_COLL_ATTRS: [u8; 256] = [
    0, 1, 0, 0, 1, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 2, 2, 2, 2, 0, 3, 3, 3,
    0, 0, 0, 0, 0, 0, 1, 1, 4, 4, 4, 4, 4, 4, 4, 4, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 3, 3, 3,
    0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 4, 4, 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
    1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1,
];

const SPIN_CHAR: [u8; 32] = [
    0x92, 0xff, 0xff, 0xff, 0x8c, 0x8c, 0x8c, 0x8c, 0xd6, 0xd6, 0xd6, 0xd6, 0x93, 0x93, 0x93, 0x93,
    0xd6, 0xd6, 0xd6, 0xd6, 0xd7, 0xff, 0xff, 0xff, 0x80, 0xff, 0xff, 0xff, 0x22, 0xff, 0xff, 0xff,
];
const SPIN_FLAGS: [u8; 29] = [
    0x22, 0xff, 0xff, 0xff, 0x22, 0x62, 0xa2, 0xe2, 0x24, 0x64, 0xa4, 0xe4, 0x22, 0x62, 0xa2, 0xe2,
    0x22, 0x62, 0xa2, 0xe2, 0x22, 0xff, 0xff, 0xff, 0x22, 0xff, 0xff, 0xff, 0xfc,
];
const SPIN_Y: [i8; 29] = [
    -4, 0, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -8, -8, 0, 0, -4, 0, 0, 0, -4, 0, 0, 0,
    -4,
];
const SPIN_X: [i16; 29] = [
    -4, 0, 0, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -8, 0, -4, 0, 0, 0, -4, 0, 0, 0,
    0x11a5,
];

const QUAKE_ITEMS: [(i8, i8, u8); 151] = [
    (0, -16, 0x00),
    (0, -16, 0x01),
    (0, -16, 0x02),
    (0, -16, 0x03),
    (0, -16, 0x43),
    (0, -16, 0x42),
    (0, -16, 0x41),
    (0, -16, 0x40),
    (0, -16, 0x40),
    (14, -8, 0x84),
    (29, -8, 0x44),
    (13, -7, 0x84),
    (31, -7, 0x44),
    (47, -4, 0x84),
    (49, -11, 0x06),
    (63, -5, 0x44),
    (47, -4, 0x84),
    (36, -17, 0x08),
    (49, -11, 0x06),
    (63, -5, 0x44),
    (78, 4, 0x08),
    (22, -31, 0x08),
    (36, -17, 0x08),
    (78, 4, 0x08),
    (93, 20, 0x08),
    (7, -46, 0x08),
    (23, -45, 0x48),
    (22, -31, 0x08),
    (93, 20, 0x08),
    (93, 36, 0x48),
    (-7, -61, 0x08),
    (37, -59, 0x48),
    (7, -46, 0x08),
    (23, -45, 0x48),
    (93, 36, 0x48),
    (93, 52, 0x08),
    (-22, -75, 0x08),
    (47, -74, 0x01),
    (-8, -61, 0x08),
    (36, -60, 0x48),
    (93, 52, 0x08),
    (108, 67, 0x08),
    (-37, -90, 0x08),
    (-22, -75, 0x08),
    (47, -74, 0x01),
    (59, -62, 0x81),
    (108, 67, 0x08),
    (121, 80, 0x08),
    (-44, -104, 0xc9),
    (-37, -90, 0x08),
    (73, -74, 0x48),
    (59, -62, 0x81),
    (121, 80, 0x08),
    (-44, -120, 0x09),
    (-44, -104, 0xc9),
    (87, -89, 0x48),
    (73, -74, 0x48),
    (-44, -120, 0x09),
    (102, -104, 0x48),
    (87, -89, 0x48),
    (102, -104, 0x48),
    (87, -89, 0x48),
    (112, -116, 0x48),
    (102, -104, 0x48),
    (112, -116, 0x48),
    (-13, -16, 0x00),
    (-13, -16, 0x01),
    (-13, -16, 0x02),
    (-13, -16, 0x03),
    (-11, -16, 0x43),
    (-11, -16, 0x42),
    (-11, -16, 0x41),
    (-11, -16, 0x40),
    (-24, -10, 0x04),
    (-38, -18, 0x08),
    (-24, -10, 0x04),
    (-40, -7, 0xc4),
    (-45, -33, 0xc9),
    (-38, -18, 0x08),
    (-57, -7, 0x04),
    (-40, -7, 0xc4),
    (-48, -45, 0x07),
    (-45, -33, 0xc9),
    (-57, -7, 0x04),
    (-71, 2, 0x48),
    (-48, -45, 0x06),
    (-71, 2, 0x48),
    (-70, 18, 0x08),
    (-48, -45, 0x05),
    (-70, 18, 0x08),
    (-56, 33, 0x08),
    (-48, -45, 0x07),
    (-54, 34, 0x08),
    (-54, 49, 0x88),
    (-48, -45, 0x06),
    (-54, 49, 0x88),
    (-69, 64, 0x88),
    (-48, -45, 0x07),
    (-69, 64, 0x88),
    (-85, 73, 0xc4),
    (-48, -45, 0x05),
    (-101, 73, 0x04),
    (-85, 73, 0xc4),
    (-60, -53, 0x08),
    (-48, -45, 0x06),
    (-101, 73, 0x04),
    (-116, 77, 0xc4),
    (-75, -67, 0x08),
    (-60, -53, 0x08),
    (-128, 76, 0x04),
    (-116, 77, 0xc4),
    (-90, -82, 0x08),
    (-75, -67, 0x08),
    (-128, 76, 0x04),
    (-105, -97, 0x08),
    (-90, -82, 0x08),
    (-120, -111, 0x08),
    (-105, -97, 0x08),
    (-120, -111, 0x08),
    (0, -5, 0x0a),
    (0, -5, 0x0b),
    (2, -3, 0x0c),
    (1, -3, 0x0d),
    (0, -3, 0x8d),
    (1, -3, 0x8c),
    (1, -3, 0x8b),
    (1, -3, 0x8a),
    (-6, 12, 0x89),
    (-6, 12, 0x89),
    (-10, 28, 0xc9),
    (-10, 28, 0x49),
    (-8, 44, 0x89),
    (-8, 44, 0x89),
    (-10, 56, 0x02),
    (-10, 56, 0x02),
    (-23, 70, 0x48),
    (5, 70, 0x08),
    (-23, 70, 0x48),
    (5, 70, 0x08),
    (-38, 85, 0x48),
    (19, 85, 0x08),
    (-38, 85, 0x48),
    (19, 85, 0x08),
    (-52, 99, 0x48),
    (33, 101, 0x08),
    (-52, 99, 0x48),
    (33, 101, 0x08),
    (-66, 113, 0x48),
    (47, 115, 0x08),
    (-66, 113, 0x48),
    (47, 115, 0x08),
];
const QUAKE_ITEM_POS: [u8; 64] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 17, 21, 25, 30, 36, 42, 48, 53, 57, 60, 62, 64, 65, 66,
    67, 68, 69, 70, 71, 72, 74, 77, 81, 85, 88, 91, 94, 97, 100, 103, 107, 111, 114, 116, 118, 119,
    120, 121, 122, 123, 124, 125, 126, 128, 130, 132, 134, 137, 141, 145, 149, 151,
];
const QUAKE_ITEMS2: [(i8, i8, u8); 104] = [
    (-96, 112, 0x20),
    (-96, 112, 0x21),
    (-96, 112, 0x66),
    (-96, 112, 0x22),
    (-96, 112, 0x23),
    (-96, 112, 0x63),
    (-96, 112, 0x62),
    (-96, 112, 0x26),
    (-96, 112, 0x27),
    (-86, 124, 0x28),
    (-86, 124, 0x28),
    (-72, -117, 0x28),
    (-72, -117, 0x28),
    (-59, -102, 0xa1),
    (-59, -102, 0xa1),
    (-44, -116, 0x68),
    (-44, -116, 0x68),
    (-29, 126, 0x68),
    (-29, 126, 0x68),
    (-19, 125, 0xc5),
    (-112, 96, 0x2a),
    (-112, 96, 0x2b),
    (-112, 96, 0x2c),
    (-112, 96, 0x2d),
    (-119, 82, 0x29),
    (-112, 96, 0x2a),
    (-123, 66, 0xe9),
    (-119, 82, 0x29),
    (-121, 50, 0x29),
    (-123, 66, 0xe9),
    (126, 34, 0x28),
    (-115, 34, 0x68),
    (-121, 50, 0x29),
    (-106, 18, 0xa9),
    (111, 19, 0x28),
    (126, 34, 0x28),
    (-115, 34, 0x68),
    (-100, 2, 0x68),
    (102, 4, 0xe9),
    (-106, 18, 0xa9),
    (111, 19, 0x28),
    (-91, -14, 0xa9),
    (95, -11, 0x28),
    (-100, 2, 0x68),
    (102, 4, 0xe9),
    (96, 112, 0x60),
    (96, 112, 0x61),
    (96, 112, 0x26),
    (96, 112, 0x62),
    (96, 112, 0x63),
    (96, 112, 0x23),
    (96, 112, 0x22),
    (96, 112, 0x66),
    (85, 111, 0xe8),
    (96, 112, 0x67),
    (70, 104, 0x24),
    (85, 111, 0xe8),
    (70, 104, 0x24),
    (54, 108, 0xe4),
    (40, 100, 0x28),
    (38, 107, 0x24),
    (54, 108, 0xe4),
    (25, 85, 0x28),
    (40, 100, 0x28),
    (38, 107, 0x24),
    (22, 110, 0xe4),
    (11, 70, 0x28),
    (25, 85, 0x28),
    (7, 108, 0x24),
    (22, 110, 0xe4),
    (11, 70, 0x28),
    (7, 108, 0x24),
    (112, 112, 0x2a),
    (112, 112, 0x2b),
    (112, 112, 0x2c),
    (112, 112, 0x2d),
    (112, 112, 0x2a),
    (108, 125, 0x29),
    (108, 125, 0x29),
    (114, -116, 0x28),
    (114, -116, 0x28),
    (124, -100, 0x29),
    (124, -100, 0x29),
    (123, -84, 0xe9),
    (123, -84, 0xe9),
    (117, -74, 0xe4),
    (-124, -69, 0x28),
    (117, -74, 0xe4),
    (-124, -69, 0x28),
    (103, -67, 0x68),
    (-110, -54, 0x28),
    (103, -67, 0x68),
    (-110, -54, 0x28),
    (95, -52, 0x69),
    (-102, -39, 0x29),
    (95, -52, 0x69),
    (-102, -39, 0x29),
    (96, -36, 0xe9),
    (-102, -24, 0xe9),
    (96, -36, 0xe9),
    (-102, -24, 0xe9),
    (-123, -14, 0x29),
    (-115, -14, 0x2e),
    (49, -12, 0x28),
];
const QUAKE_ITEM_POS2: [u8; 56] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 12, 14, 16, 18, 19, 20, 21, 22, 23, 24, 26, 28, 30, 33, 37, 41,
    45, 46, 47, 48, 49, 50, 51, 52, 53, 55, 57, 59, 62, 66, 70, 72, 73, 74, 75, 76, 78, 80, 82, 84,
    87, 91, 95, 99, 101, 104,
];

/// The group and slot of a character found by a collision check.
fn split_character(character: usize) -> (usize, usize) {
    (character / SPRITE_CAPACITY, character % SPRITE_CAPACITY)
}

impl<R: AncillaRuntime> Ancilla<'_, '_, R> {
    pub fn ancilla_add_add_ancilla_bank08(&mut self, kind: u8, limit: u8) -> Option<usize> {
        self.add_ancilla(kind, limit)
    }

    pub fn ancilla_allocate_cel_from_region_a_or_d_or_f(&mut self, k: usize, size: u8) -> usize {
        self.allocate_cel_from_region_a_d_f(k, size)
    }

    pub fn ancilla_allocate_cel_from_region_b_or_e(&mut self, size: u8) {
        let region = if self.game.drawing().sorts == 0 {
            b'B'
        } else {
            b'E'
        };
        self.runtime.allocate_cel_region(self.game, region, size);
    }

    #[must_use]
    pub fn ancilla_calculate_sfx_pan(&self, k: usize) -> u8 {
        frame_support::calculate_sfx_pan(self.game, self.get_x(k))
    }

    /// The layer that is drawn on, for the flags of a cel.
    fn layer_bits(&self) -> u8 {
        self.game.drawing().priority.to_le_bytes()[1]
    }

    /// Whether this is what the hero would lift, or carries.
    fn is_near_hero(&self, k: usize) -> bool {
        k + 1 == usize::from(self.game.hero().near_effect)
    }

    /// Whether the hero has something overhead.
    fn is_overhead(&self) -> bool {
        self.game.hero().carries & OVERHEAD != 0
    }

    pub fn set_xy(&mut self, k: usize, x: u16, y: u16) {
        self.set_x(k, x);
        self.set_y(k, y);
    }

    pub fn prep_cel_coord(&mut self, k: usize) -> (u16, u16) {
        self.game.drawing_mut().priority = shown::LAYERS[usize::from(self.floor(k))];
        (
            self.get_x(k).wrapping_sub(self.game.camera().back_x),
            self.get_y(k).wrapping_sub(self.game.camera().back_y),
        )
    }

    pub fn prep_adjusted_cel_coord(&mut self, k: usize) -> (u16, u16) {
        self.game.drawing_mut().priority = shown::LAYERS[usize::from(self.floor(k))];
        (
            self.get_x(k).wrapping_sub(self.game.camera().shown_back_x),
            self.get_y(k).wrapping_sub(self.game.camera().shown_back_y),
        )
    }

    fn alloc_init(&mut self, kind: u8, limit: u8) -> Option<usize> {
        // BYTE(R14) is the low byte at memory $0e.
        if self.game.settings().bugs_fixed >= 1 {
            at::put_low(limit.wrapping_add(1), &mut self.game.work_mut().walls);
        }
        let count = (0..effect::COUNT).filter(|&i| self.kind(i) == kind).count() as u8;
        if limit.wrapping_add(1) == count {
            return None;
        }
        let first = if matches!(kind, effect::BOMB | effect::DOOR_DEBRIS) {
            usize::from(limit)
        } else {
            usize::from(effect::ANY)
        };
        if let Some(k) = (0..=first).rev().find(|&k| self.kind(k) == 0) {
            return Some(k);
        }
        let mut k = i32::from(self.game.cast().next_effect);
        loop {
            k -= 1;
            if k < 0 {
                k = i32::from(limit);
            }
            if matches!(
                self.kind(k as usize),
                effect::CHARGE_SPARKLE | effect::ICE_SPARKLE | effect::STUCK_ARROW
            ) {
                self.game.cast_mut().next_effect = k as u8;
                return Some(k as usize);
            }
            if k == 0 {
                break;
            }
        }
        self.game.cast_mut().next_effect = 0;
        None
    }

    pub fn add_ancilla(&mut self, kind: u8, limit: u8) -> Option<usize> {
        let k = self.alloc_init(kind, limit)?;
        self.set_kind(k, kind);
        self.set_floor(k, self.game.hero().layer);
        self.set_floor2(k, self.game.hero().collision_layer);
        self.set_y_velocity(k, 0);
        self.set_x_velocity(k, 0);
        self.set_object_priority(k, 0);
        self.set_state_u(k, 0);
        self.set_sprite_count(k, PFLAGS[usize::from(kind)]);
        Some(k)
    }

    pub fn check_damage_to_sprite(&mut self, sprite: usize, kind: u8) {
        if self.game.sprite(sprite).hit_timer() as i8 >= 0 {
            self.check_damage_to_sprite_aggressive(sprite, kind);
        }
    }

    pub fn check_damage_to_sprite_aggressive(&mut self, sprite: usize, kind: u8) {
        /// What arrows do, and the best of them.
        const ARROW: u8 = 6;
        const BEST_ARROW: u8 = 9;
        const HELD_FOR: u8 = 32;
        const DAMAGE: [u8; effect::PLATFORM_POOF as usize] = [
            6, 1, 11, 0, 0, 0, 0, 8, 0, 6, 0, 12, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 14, 13, 0, 0,
            15, 0, 0, 7, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 11, 0, 1, 1, 1, 1, 1, 1, 1,
            1,
        ];
        let mut damage = DAMAGE[usize::from(kind)];
        if damage == ARROW && self.game.pack().bow >= BEST_BOW {
            if self.game.character_rules(sprite).held_by_best_arrows {
                self.game.set_sprite_aux4_delay(sprite, HELD_FOR);
            }
            damage = BEST_ARROW;
        }
        self.runtime
            .check_damage_to_sprite_preset(self.game, sprite, damage);
    }

    pub fn sfx1_pan(&mut self, k: usize, value: u8) {
        self.game.sounds_mut().latch = value;
        self.game.sounds_mut().ambient =
            value | frame_support::calculate_sfx_pan(self.game, self.get_x(k));
    }

    pub fn sfx2_pan(&mut self, k: usize, value: u8) {
        self.game.sounds_mut().latch = value;
        self.game.sounds_mut().effect_a =
            value | frame_support::calculate_sfx_pan(self.game, self.get_x(k));
    }

    pub fn sfx3_pan(&mut self, k: usize, value: u8) {
        self.game.sounds_mut().latch = value;
        self.game.sounds_mut().effect_b =
            value | frame_support::calculate_sfx_pan(self.game, self.get_x(k));
    }

    pub fn project_reflexive_speed_onto_sprite(
        &mut self,
        sprite: usize,
        x: u16,
        y: u16,
        velocity: u8,
    ) -> ProjectSpeed {
        let old_x = self.game.hero().x;
        let old_y = self.game.hero().y;
        self.game.hero_mut().x = x;
        self.game.hero_mut().y = y;
        let result = self
            .runtime
            .sprite_project_speed_towards_link(self.game, sprite, velocity);
        self.game.hero_mut().x = old_x;
        self.game.hero_mut().y = old_y;
        result
    }

    #[must_use]
    pub fn is_right_of_link(&self, k: usize) -> PairU8 {
        let difference = self.game.hero().x.wrapping_sub(self.get_x(k));
        PairU8 {
            a: u8::from((difference as i16) < 0),
            b: difference as u8,
        }
    }

    #[must_use]
    pub fn is_below_link(&self, k: usize) -> PairU8 {
        let difference = self.game.hero().y.wrapping_sub(self.get_y(k));
        PairU8 {
            a: u8::from((difference as i16) < 0),
            b: difference as u8,
        }
    }

    #[must_use]
    pub fn project_speed_towards_player(&self, k: usize, mut velocity: u8) -> ProjectSpeed {
        if velocity == 0 {
            return ProjectSpeed::default();
        }
        let below = self.is_below_link(k);
        let mut short = if (below.b as i8) < 0 {
            below.b.wrapping_neg()
        } else {
            below.b
        };
        let right = self.is_right_of_link(k);
        let mut long = if (right.b as i8) < 0 {
            right.b.wrapping_neg()
        } else {
            right.b
        };
        let mut swapped = false;
        if long < short {
            swapped = true;
            core::mem::swap(&mut short, &mut long);
        }
        let mut x_velocity = velocity;
        let mut y_velocity = 0_u8;
        let mut accumulator = 0_u8;
        loop {
            accumulator = accumulator.wrapping_add(short);
            if accumulator >= long {
                accumulator = accumulator.wrapping_sub(long);
                y_velocity = y_velocity.wrapping_add(1);
            }
            velocity = velocity.wrapping_sub(1);
            if velocity == 0 {
                break;
            }
        }
        if swapped {
            core::mem::swap(&mut x_velocity, &mut y_velocity);
        }
        ProjectSpeed {
            x: if right.a != 0 {
                x_velocity.wrapping_neg()
            } else {
                x_velocity
            },
            y: if below.a != 0 {
                y_velocity.wrapping_neg()
            } else {
                y_velocity
            },
            xdiff: right.b,
            ydiff: below.b,
        }
    }

    pub fn check_tile_collision_targeted(&mut self, k: usize, mut x: u16, y: u16) -> bool {
        /// Turns until a shot is off a ledge.
        const OFF_LEDGE: u8 = 6;
        if y.wrapping_sub(self.game.camera().back_y) >= SCREEN_DOWN
            || x.wrapping_sub(self.game.camera().back_x) >= HALF_ROOM
        {
            return false;
        }
        let tile_attr = if self.game.scene().indoors == 0 {
            x /= TILE;
            self.runtime.overworld_tile_attribute(self.game, x, y)
        } else {
            let (attribute, adjusted_x) =
                self.runtime
                    .dungeon_tile_attribute(self.game, self.floor(k), x, y);
            x = adjusted_x;
            attribute
        };
        self.set_tile_attribute(k, tile_attr);
        if tile_attr == ground::SIDE && self.floor2(k) != 0 {
            return false;
        }
        let mut collision = TILE_COLL0_ATTRS[usize::from(tile_attr)];
        if self.kind(k) == effect::FIRE_SHOT && tile_attr & ground::GROUP == ground::TORCH {
            collision = stops::NEVER;
        }
        if self.object_priority(k) == 0 {
            match collision {
                stops::NEVER => return false,
                stops::ALWAYS => {
                    self.game.cast_mut().are_alert = HEARD;
                    return true;
                }
                stops::AT_SLOPE => return self.runtime.sloped_tile_collision(self.game, x, y),
                stops::BELOW => {
                    if self.floor2(k) != 0 {
                        self.game.cast_mut().are_alert = HEARD;
                        return true;
                    }
                    return false;
                }
                _ => {}
            }
        }
        let cooldown = self.state_u(k).wrapping_sub(1);
        self.set_state_u(k, cooldown);
        if (cooldown as i8) < 0 {
            self.set_state_u(k, 0);
            if collision == stops::AT_LEDGE {
                self.set_state_u(k, OFF_LEDGE);
                self.set_object_priority(k, self.object_priority(k) ^ 1);
            }
        }
        false
    }

    pub fn check_tile_collision_one_floor(&mut self, k: usize) -> bool {
        /// The ways of shots, and more for what has places of its own to check.
        const PLACES: usize = 5 * towards::COUNT;
        const X: [i8; PLACES] = [
            8, 8, 0, 16, 4, 4, 0, 16, 4, 4, 4, 12, 12, 12, 4, 12, 0, 0, 0, 0,
        ];
        const Y: [i8; PLACES] = [
            0, 16, 5, 5, 0, 16, 4, 4, 4, 12, 5, 5, 4, 12, 12, 12, 0, 0, 0, 0,
        ];
        let direction = usize::from(self.direction(k));
        self.check_tile_collision_targeted(
            k,
            self.get_x(k).wrapping_add(i16::from(X[direction]) as u16),
            self.get_y(k).wrapping_add(i16::from(Y[direction]) as u16),
        )
    }

    pub fn check_tile_collision(&mut self, k: usize) -> u8 {
        if self.game.scene().indoors == 0 && self.object_priority(k) != 0 {
            self.set_tile_attribute(k, 0);
            return 0;
        }
        let dungeon_collision = self.game.room().collision;
        if dungeon_collision == 0 {
            return self.check_tile_collision_one_floor(k) as u8;
        }
        let (x_offset, y_offset) = if dungeon_collision < floors::FLOOR_MOVES {
            (
                self.game
                    .camera()
                    .front_x
                    .wrapping_sub(self.game.camera().back_x),
                self.game
                    .camera()
                    .front_y
                    .wrapping_sub(self.game.camera().back_y),
            )
        } else {
            (0, 0)
        };
        let old_x = self.get_x(k);
        let old_y = self.get_y(k);
        self.set_xy(
            k,
            old_x.wrapping_add(x_offset),
            old_y.wrapping_add(y_offset),
        );
        self.set_floor(k, 1);
        let upper = self.check_tile_collision_one_floor(k) as u8;
        self.set_floor(k, 0);
        self.set_xy(k, old_x, old_y);
        (upper << 1) | self.check_tile_collision_one_floor(k) as u8
    }

    pub fn check_tile_collision_staggered(&mut self, k: usize) -> u8 {
        if (self.game.scene().frame ^ k as u8) & 1 != 0 {
            self.check_tile_collision(k)
        } else {
            0
        }
    }

    pub fn check_tile_collision_class2(&mut self, k: usize) -> bool {
        let dungeon_collision = self.game.room().collision;
        if dungeon_collision == 0 {
            return self.check_tile_collision_class2_inner(k);
        }
        let (x_offset, y_offset) = if dungeon_collision < floors::FLOOR_MOVES {
            (
                self.game
                    .camera()
                    .front_x
                    .wrapping_sub(self.game.camera().back_x),
                self.game
                    .camera()
                    .front_y
                    .wrapping_sub(self.game.camera().back_y),
            )
        } else {
            (0, 0)
        };
        let old_x = self.get_x(k);
        let old_y = self.get_y(k);
        self.set_xy(
            k,
            old_x.wrapping_add(x_offset),
            old_y.wrapping_add(y_offset),
        );
        self.set_floor(k, 1);
        let upper = self.check_tile_collision_class2_inner(k);
        self.set_floor(k, 0);
        self.set_xy(k, old_x, old_y);
        upper | self.check_tile_collision_class2_inner(k)
    }

    pub fn check_tile_collision_class2_inner(&mut self, k: usize) -> bool {
        const Y: [i8; towards::COUNT] = [-8, 8, 0, 0];
        const X: [i8; towards::COUNT] = [0, 0, -8, 8];
        let direction = usize::from(self.direction(k));
        let mut x = self.get_x(k).wrapping_add(i16::from(X[direction]) as u16);
        let y = self.get_y(k).wrapping_add(i16::from(Y[direction]) as u16);
        if y.wrapping_sub(self.game.camera().back_y) >= SCREEN_DOWN
            || x.wrapping_sub(self.game.camera().back_x) >= HALF_ROOM
        {
            return false;
        }
        let tile_attr = if self.game.scene().indoors == 0 {
            x /= TILE;
            self.runtime.overworld_tile_attribute(self.game, x, y)
        } else {
            let (attribute, adjusted_x) =
                self.runtime
                    .dungeon_tile_attribute(self.game, self.floor(k), x, y);
            x = adjusted_x;
            attribute
        };
        self.set_tile_attribute(k, tile_attr);
        if tile_attr == ground::SIDE && self.floor2(k) != 0 {
            return false;
        }
        match TILE_COLL_ATTRS[usize::from(tile_attr)] {
            stops::NEVER => false,
            stops::AT_SLOPE => self.runtime.sloped_tile_collision(self.game, x, y),
            stops::AT_LEDGE => {
                if self.floor2(k) != 0 {
                    true
                } else {
                    self.set_object_priority(k, 1);
                    false
                }
            }
            stops::BELOW => self.floor2(k) != 0,
            _ => true,
        }
    }

    fn check_initial_tile_a(&mut self, k: usize) -> i8 {
        /// Places from the hero on, for each way.
        const PROBES: usize = 3;
        const Y: [[i8; PROBES]; towards::COUNT] = [[8, 0, -8], [8, 16, 24], [8; 3], [8; 3]];
        const X: [[i8; PROBES]; towards::COUNT] = [[0; 3], [0; 3], [0, -8, -16], [0, 8, 16]];
        let direction = usize::from(self.direction(k));
        for (left, (x, y)) in (0..PROBES as i8)
            .rev()
            .zip(X[direction].into_iter().zip(Y[direction]))
        {
            let hero = self.game.hero();
            let (x, y) = (
                hero.x.wrapping_add_signed(x.into()),
                hero.y.wrapping_add_signed(y.into()),
            );
            self.set_xy(k, x, y);
            if self.check_tile_collision(k) != 0 {
                return left;
            }
        }
        -1
    }

    fn check_initial_tile_collision_class2(&mut self, k: usize) -> bool {
        /// Two places for each way, of which three are checked. So the last has one that
        /// means nothing.
        const PLACES: usize = 2 * towards::COUNT + 1;
        const PROBES: usize = 3;
        const Y: [i16; PLACES] = [15, 16, 28, 24, 12, 12, 12, 12, 8];
        const X: [i16; PLACES] = [8, 8, 8, 8, -1, 0, 17, 16, 0x4b8b];
        let mut j = usize::from(self.direction(k)) * 2;
        for _ in 0..PROBES {
            self.set_xy(
                k,
                self.game.hero().x.wrapping_add(X[j] as u16),
                self.game.hero().y.wrapping_add(Y[j] as u16),
            );
            if self.check_tile_collision_class2(k) {
                return true;
            }
            j += 1;
        }
        false
    }

    #[must_use]
    pub fn check_for_presence(&self, kind: u8) -> bool {
        (0..effect::SLOTS).any(|k| self.kind(k) == kind)
    }

    /// Exact port of `Ancilla_TerminateSelectInteractives`.
    pub fn terminate_select_interactives(&mut self, mut selected: u8) -> u8 {
        for i in (0..effect::SLOTS).rev() {
            if self.kind(i) == effect::PRIZE_RISES {
                selected = i as u8;
            } else if self.kind(i) == effect::BLOCK {
                self.game.room_mut().block_on_switch = 0;
                if self.game.hero().pushes & push::BLOCK != 0 {
                    self.game.hero_mut().pushes = 0;
                    self.game.hero_mut().gait = 0;
                }
            }
            if (self.game.hero().carries as i8) < 0 {
                if i + 1 != usize::from(self.game.hero().near_effect) {
                    self.clear(i);
                }
            } else {
                if i + 1 == usize::from(self.game.hero().near_effect) {
                    self.game.hero_mut().near_effect = 0;
                }
                self.clear(i);
            }
        }
        if self.game.hero().item_pose & stance::NET != 0 {
            self.game.hero_mut().knocked_back_for = 0;
            self.game.hero_mut().item_pose = 0;
        }
        self.game.companion_mut().said = 0;
        let hero = self.game.hero_mut();
        hero.flute_delay = 0;
        hero.arrow_mark = 0;
        hero.boomerang_is_out = 0;
        hero.plays_game = 0;
        hero.bird_came_indoors = 0;
        hero.untouchable = 0;
        hero.electrocuted = 0;
        if self.game.hero().action == doing::PULLED_BY_HOOKSHOT {
            self.game.hero_mut().action = doing::STANDS;
            self.game.hero_mut().tool_buttons &= !button::TOOL;
            self.game.hero_mut().keeps_facing &= !1;
            self.game.hero_mut().item_pose &= !stance::HOOKSHOT;
            self.game.hero_mut().is_on_hookshot = 0;
        }
        selected
    }

    pub fn terminate_if_offscreen_from(&mut self, k: usize) {
        self.terminate_if_offscreen(k);
    }

    fn terminate_if_offscreen(&mut self, k: usize) {
        /// How far beside the screen an effect may be, and where the screen ends.
        const BESIDE: u16 = 0x40;
        const RIGHT: u16 = 244;
        const BELOW: u16 = 240;
        let xt = self.game.side_reach(BESIDE);
        let (above, below) = (self.game.reach_above(), self.game.reach_below());
        let x = self
            .get_x(k)
            .wrapping_sub(self.game.camera().back_x)
            .wrapping_add(xt);
        let y = self
            .get_y(k)
            .wrapping_sub(self.game.camera().back_y)
            .wrapping_add(above);
        if x >= RIGHT + xt * 2 || y >= BELOW + above + below {
            self.clear(k);
        }
    }

    pub fn weapon_tink(&mut self) {
        const CELS: usize = 4;
        const BYTES: u8 = (CELS * size_of::<cel::CelEnt>()) as u8;
        /// The last dots of the screen where it is seen.
        const RIGHT: u8 = 0xf8;
        /// By layer.
        const FLAGS: [u8; 4] = [0x22, 0x12, 0x22, 0x22];
        /// At first it is one small dot, then a cross, and then four parts that fly apart.
        const DOT: u8 = 0x80;
        const CROSS: u8 = 0x92;
        const PARTS: [u8; 3] = [0x93, 0x82, 0x81];
        const CROSS_AT: u8 = 9;
        const QUARTERS: [(i8, i8, u8); CELS] = [
            (-4, -4, 0),
            (4, -4, shown::bits::MIRRORED),
            (-4, 4, shown::bits::UPSIDE_DOWN),
            (4, 4, shown::bits::TURNS),
        ];
        if self.game.spark().step == 0 {
            return;
        }
        self.game.cast_mut().are_alert = 2;
        let delay = self.game.spark().delay.wrapping_sub(1);
        self.game.spark_mut().delay = delay;
        if (delay as i8) < 0 {
            self.game.spark_mut().step = self.game.spark().step.wrapping_sub(1);
            self.game.spark_mut().delay = 1;
        }
        let region = if self.game.drawing().sorts != 0 {
            if self.game.spark().layer != 0 {
                b'F'
            } else {
                b'D'
            }
        } else {
            b'A'
        };
        self.runtime.allocate_cel_region(self.game, region, BYTES);
        let x = self
            .game
            .spark()
            .x
            .wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
        let y = self
            .game
            .spark()
            .y
            .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]);
        if x >= RIGHT || y >= cel::GONE {
            self.game.spark_mut().step = 0;
            return;
        }
        let index = self.current_cel_index();
        let flags = FLAGS[usize::from(self.game.spark().layer)];
        let timer = self.game.spark().step;
        if usize::from(timer) >= PARTS.len() {
            cel::set_plain(
                self.game,
                index,
                x,
                y,
                if timer < CROSS_AT { CROSS } else { DOT },
                flags,
                0,
            );
            return;
        }
        let charnum = PARTS[usize::from(timer)];
        for (i, (dx, dy, flip)) in QUARTERS.into_iter().enumerate() {
            cel::set_plain(
                self.game,
                index + i,
                x.wrapping_add(dx as u8),
                y.wrapping_add(dy as u8),
                charnum,
                flags | flip,
                0,
            );
        }
    }

    pub fn main(&mut self) {
        self.weapon_tink();
        self.execute_all();
    }

    fn return_if_outside_bounds(&mut self, k: usize) -> Option<super::AncillaCelInfo> {
        /// Where the screen ends for an effect.
        const RIGHT: u8 = 0xf4;
        let x = self
            .x_low(k)
            .wrapping_sub(self.game.camera().back_x.to_le_bytes()[0]);
        let y = self
            .y_low(k)
            .wrapping_sub(self.game.camera().back_y.to_le_bytes()[0]);
        if x >= RIGHT || y >= cel::GONE {
            self.clear(k);
            None
        } else {
            Some(super::AncillaCelInfo {
                x,
                y,
                flags: shown::bits::LAYERS[usize::from(self.floor(k))],
            })
        }
    }

    pub fn setup_hitbox(&self, k: usize) -> AncillaHitBox {
        /// The boxes of most shots, of some that nobody has, and of beams, each way.
        const KINDS: usize = 3 * towards::COUNT;
        const BEAM: usize = 2 * towards::COUNT;
        const X: [i8; KINDS] = [4, 4, 4, 4, 3, 3, 2, 11, -16, -16, -1, -8];
        const Y: [i8; KINDS] = [4, 4, 4, 4, 2, 11, 3, 3, -1, -8, -16, -16];
        const W: [u8; KINDS] = [8, 8, 8, 8, 1, 1, 1, 1, 32, 32, 8, 8];
        const H: [u8; KINDS] = [8, 8, 8, 8, 1, 1, 1, 1, 8, 8, 32, 32];
        let mut direction = usize::from(self.direction(k));
        if self.kind(k) == effect::SWORD_BEAM {
            direction |= BEAM;
        }
        AncillaHitBox {
            x: self.get_x(k).wrapping_add(i16::from(X[direction]) as u16),
            y: self.get_y(k).wrapping_add(i16::from(Y[direction]) as u16),
            width: W[direction],
            height: H[direction],
        }
    }

    pub fn check_sprite_collision_single(&mut self, k: usize, sprite: usize) -> bool {
        /// Arrows glance off, as a bit.
        const DEFLECTS_ARROWS: u8 = 8;
        const OPPOSITE: [u8; towards::COUNT] =
            [towards::LEFT, towards::RIGHT, towards::UP, towards::DOWN];
        const WAYS: u8 = towards::COUNT as u8;
        /// How fast one who is hit is thrown back, each way.
        const RECOIL_X: [i8; towards::COUNT] = [0, 0, -64, 64];
        const RECOIL_Y: [i8; towards::COUNT] = [-64, 64, 0, 0];
        let hitbox = self.setup_hitbox(k);
        if !self
            .runtime
            .sprite_hitbox_overlaps(self.game, sprite, hitbox)
        {
            return false;
        }
        let mut return_value = true;
        if self.game.sprite(sprite).flags() & DEFLECTS_ARROWS != 0 && self.kind(k) == effect::ARROW
        {
            if self.game.sprite(sprite).kind() != props::STUCK_ARROW {
                self.runtime.sprite_create_deflected_arrow(self.game, k);
                return false;
            }
            if self.game.pack().bow < BEST_BOW {
                self.runtime.sprite_create_deflected_arrow(self.game, k);
            } else {
                return_value = false;
            }
        }
        if self.game.sprite(sprite).deflection_bits() & DEFLECTS != 0 {
            let direction = self.direction(k) % WAYS;
            self.set_direction(k, direction);
            if direction == OPPOSITE[usize::from(direction)] {
                self.game.set_sprite_unknown2(sprite, self.kind(k));
                self.game.cast_mut().are_alert = HEARD;
                return return_value;
            }
        }
        if matches!(self.kind(k), effect::BOOMERANG | effect::HOOKSHOT) {
            let hookshot_exception = self.kind(k) == effect::HOOKSHOT
                && self.game.character_rules(sprite).hookshot_pulls;
            if !hookshot_exception && self.game.sprite(sprite).hit_timer() != 0 {
                self.game.set_sprite_unknown2(sprite, self.kind(k));
                self.game.cast_mut().are_alert = HEARD;
                return return_value;
            }
            if hookshot_exception
                || self.game.sprite(sprite).deflection_bits() & IS_HIT_FROM_ANY_LAYER != 0
            {
                self.game.set_sprite_scratch_b(sprite, k as u8 + 1);
                self.game.set_sprite_unknown2(sprite, self.kind(k));
                self.game.cast_mut().are_alert = HEARD;
                return return_value;
            }
        }
        if self.game.sprite(sprite).ignore_projectile() == 0 {
            if self.game.is_armored(sprite) {
                self.game.set_sprite_unknown2(sprite, self.kind(k));
                self.game.cast_mut().are_alert = HEARD;
                return return_value;
            }
            let direction = usize::from(self.direction(k) % WAYS);
            self.game
                .set_sprite_recoil_x(sprite, RECOIL_X[direction].cast_unsigned());
            self.game
                .set_sprite_recoil_y(sprite, RECOIL_Y[direction].cast_unsigned());
            self.game.cast_mut().temporary = k as u8;
            self.check_damage_to_sprite(sprite, self.kind(k));
            self.game.set_sprite_unknown2(sprite, self.kind(k));
            self.game.cast_mut().are_alert = HEARD;
            return return_value;
        }
        false
    }

    /// Finds the character an effect hits. The result counts on through the
    /// groups; [`split_character`] takes it apart.
    pub fn check_sprite_collision(&mut self, k: usize) -> Option<usize> {
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            let hit = self.check_sprite_collision_in_group(k);
            self.game.leave_group(group);
            if let Some(sprite) = hit {
                return Some(number * SPRITE_CAPACITY + sprite);
            }
        }
        None
    }

    /// Each character is checked every fourth turn, if it is not frozen.
    fn is_turn_of(&self, sprite: usize) -> bool {
        ((sprite as u8) ^ self.game.scene().frame).is_multiple_of(TAKE_TURNS)
            && self.game.sprite(sprite).pause() == 0
    }

    fn check_sprite_collision_in_group(&mut self, k: usize) -> Option<usize> {
        for sprite in (0..SPRITE_CAPACITY).rev() {
            let scheduled =
                matches!(self.kind(k), effect::ARROW | effect::HOOKSHOT) || self.is_turn_of(sprite);
            if scheduled
                && self.game.sprite(sprite).state() >= IS_THERE
                && (self.game.sprite(sprite).deflection_bits() & IS_HIT_FROM_ANY_LAYER != 0
                    || self.object_priority(k) == 0)
                && self.floor(k) == self.game.sprite(sprite).floor()
                && self.check_sprite_collision_single(k, sprite)
            {
                return Some(sprite);
            }
        }
        None
    }

    /// The box of a flame or a blast around its middle.
    const BASIC_BOX: u8 = 15;
    const BASIC_HALF: u16 = 8;

    pub fn setup_basic_hitbox(&self, k: usize) -> AncillaHitBox {
        AncillaHitBox {
            x: self.get_x(k).wrapping_sub(Self::BASIC_HALF),
            y: self
                .get_y(k)
                .wrapping_sub(Self::BASIC_HALF)
                .wrapping_sub(u16::from(self.height(k))),
            width: Self::BASIC_BOX,
            height: Self::BASIC_BOX,
        }
    }

    pub fn check_basic_sprite_collision_single(&mut self, k: usize, sprite: usize) -> bool {
        const TURNS_FOR: u8 = 24;
        const RECOIL: u8 = 80;
        let hitbox = self.setup_basic_hitbox(k);
        if !self
            .runtime
            .sprite_hitbox_overlaps(self.game, sprite, hitbox)
        {
            return false;
        }
        if self.game.is_armored(sprite) {
            return true;
        }
        if self.game.character_rules(sprite).turns_when_shot
            && self.game.sprite(sprite).aux4_delay() == 0
        {
            self.game.set_sprite_aux4_delay(sprite, TURNS_FOR);
            self.game
                .set_sprite_scratch_d(sprite, self.game.sprite(sprite).scratch_d() ^ 1);
        }
        if self.game.sprite(sprite).ignore_projectile() != 0 {
            return false;
        }
        let x = self.get_x(k).wrapping_sub(Self::BASIC_HALF);
        let y = self
            .get_y(k)
            .wrapping_sub(Self::BASIC_HALF)
            .wrapping_sub(u16::from(self.height(k)));
        let speed = self
            .runtime
            .sprite_project_speed_towards_location(self.game, sprite, x, y, RECOIL);
        self.game.set_sprite_recoil_y(sprite, !speed.y);
        self.game.set_sprite_recoil_x(sprite, !speed.x);
        self.check_damage_to_sprite(sprite, self.kind(k));
        true
    }

    /// Finds the character an effect hits. The result counts on through the
    /// groups; [`split_character`] takes it apart.
    pub fn check_basic_sprite_collision(&mut self, k: usize) -> Option<usize> {
        for number in 0..self.game.group_count() {
            let group = self.game.enter_group(number);
            let hit = self.check_basic_sprite_collision_in_group(k);
            self.game.leave_group(group);
            if let Some(sprite) = hit {
                return Some(number * SPRITE_CAPACITY + sprite);
            }
        }
        None
    }

    fn check_basic_sprite_collision_in_group(&mut self, k: usize) -> Option<usize> {
        for sprite in (0..SPRITE_CAPACITY).rev() {
            if !self.is_turn_of(sprite) || self.game.sprite(sprite).hit_timer() != 0 {
                continue;
            }
            if self.game.sprite(sprite).state() < IS_THERE
                || (self.game.sprite(sprite).deflection_bits() & IS_HIT_FROM_ANY_LAYER == 0
                    && self.object_priority(k) != 0)
                || self.floor(k) != self.game.sprite(sprite).floor()
                || (self.kind(k) == effect::BLOCK
                    && self.game.character_rules(sprite).ignores_magic_block)
            {
                continue;
            }
            if self.check_basic_sprite_collision_single(k, sprite) {
                return Some(sprite);
            }
        }
        None
    }

    /// Compatibility entry point for `Ancilla_AllocateCelFromCustomRegion`.
    pub fn allocate_cel_from_custom_region(&mut self, index: usize) -> usize {
        self.wrap_custom_cel_cursor(cel::CelCursor::from_index(index))
            .index()
    }

    fn wrap_custom_cel_cursor(&mut self, cursor: cel::CelCursor) -> cel::CelCursor {
        cel::EffectCelLayout::from_sort_setting(self.game.drawing().sorts)
            .wrap_effect_cursor(self.game, cursor)
    }

    pub fn check_link_collision(
        &self,
        k: usize,
        class: usize,
    ) -> Option<super::CheckPlayerCollOut> {
        const Y_OFFSET: [i16; near::COUNT] = [0, 8, 8, 8, 0];
        const X_OFFSET: [i16; near::COUNT] = [0, 8, 8, 8, 0];
        const HEIGHT: [u16; near::COUNT] = [20, 20, 8, 28, 14];
        const WIDTH: [u16; near::COUNT] = [20, 3, 8, 24, 14];
        const LINK_Y_OFFSET: [u16; near::COUNT] = [12, 12, 12, 12, 12];
        const LINK_X_OFFSET: [u16; near::COUNT] = [8, 8, 8, 12, 8];
        let y = self
            .get_y(k)
            .wrapping_add(Y_OFFSET[class] as u16)
            .wrapping_add(i16::from(self.height(k) as i8) as u16);
        let x = self.get_x(k).wrapping_add(X_OFFSET[class] as u16);
        let r4 = self
            .game
            .hero()
            .y
            .wrapping_add(LINK_Y_OFFSET[class])
            .wrapping_sub(y);
        let r6 = self
            .game
            .hero()
            .x
            .wrapping_add(LINK_X_OFFSET[class])
            .wrapping_sub(x);
        let r8 = r4.cast_signed().unsigned_abs();
        let r10 = r6.cast_signed().unsigned_abs();
        (r8 < HEIGHT[class] && r10 < WIDTH[class]).then_some(super::CheckPlayerCollOut {
            r4,
            r6,
            r8,
            r10,
        })
    }

    pub fn check_link_collision_class(&self, k: usize, class: usize) -> bool {
        self.check_link_collision(k, class).is_some()
    }

    pub fn allocate_cel_from_region_a_d_f(&mut self, k: usize, size: u8) -> usize {
        let region = if self.game.drawing().sorts != 0 {
            if self.floor(k) != 0 { b'F' } else { b'D' }
        } else {
            b'A'
        };
        self.runtime.allocate_cel_region(self.game, region, size);
        self.current_cel_index()
    }
}

pub(crate) fn add_bird_common<R: AncillaRuntime>(ctx: &mut Ancilla<'_, '_, R>, k: usize) {
    const SPEED: u8 = 56;
    const TURNS: u8 = 3;
    /// How far beside the screen and above the hero it begins.
    const BESIDE: u16 = 16;
    const MORE_BESIDE: u16 = 0x40;
    const ABOVE: u16 = 8;
    ctx.set_y_velocity(k, 0);
    ctx.set_item_to_link(k, 0);
    ctx.set_aux_timer(k, 1);
    ctx.set_x_velocity(k, SPEED);
    ctx.set_arr3(k, TURNS);
    ctx.set_state_k(k, 0);
    ctx.set_state_g(k, 0);
    let features = ctx.game.settings().features;
    let extend = if features & FEATURE_EXTEND_SCREEN_64 != 0 {
        MORE_BESIDE
    } else {
        0
    };
    let x = ctx.game.camera().back_x.wrapping_sub(BESIDE + extend);
    let y = ctx.game.hero().y.wrapping_sub(ABOVE);
    ctx.set_x(k, x);
    ctx.set_y(k, y);
}

pub(crate) fn boomerang_cheat<R: AncillaRuntime>(
    ctx: &Ancilla<'_, '_, R>,
    k: usize,
    speed: &mut ProjectSpeed,
) {
    /// Farther away than this, it comes back as fast as it can.
    const FAR: u16 = 0xf0;
    const FASTEST: i8 = 0x70;
    let hero = ctx.game.hero();
    let x = hero.x.wrapping_sub(ctx.get_x(k)).wrapping_add(FAR);
    let y = hero.y.wrapping_sub(ctx.get_y(k)).wrapping_add(FAR);
    let fastest = |distance: u16| {
        let is_back = distance.wrapping_sub(2 * FAR).cast_signed() < 0;
        if is_back { -FASTEST } else { FASTEST }.cast_unsigned()
    };
    if x >= 2 * FAR {
        speed.x = fastest(x);
    } else if y >= 2 * FAR {
        speed.y = fastest(y);
    }
}

/// `SomarianBlock_CheckEmpty`: visible entries are empty only when every
/// member of the four-entry group has its X high bit set.
pub(crate) fn somarian_block_check_empty<R: AncillaRuntime>(
    ctx: &Ancilla<'_, '_, R>,
    first: usize,
) -> bool {
    const CELS: usize = 4;
    let any_visible = (0..CELS).any(|i| cel::read(ctx.game, first + i).y != cel::GONE);
    !any_visible || (0..CELS).all(|i| cel::size(ctx.game, first + i) & 1 != 0)
}

pub(super) fn dispatch<R: AncillaRuntime>(
    ctx: &mut Ancilla<'_, '_, R>,
    kind: u8,
    k: usize,
) -> bool {
    match kind {
        effect::BLOCK_SHOT => ctx.somaria_bullet(k),
        effect::FIRE_SHOT => ctx.fire_rod_shot(k),
        // Ancilla_Empty (type 3) is the only deliberately inert entry.
        effect::NOTHING => ctx.empty(k),
        effect::BEAM_HIT => ctx.beam_hit(k),
        effect::BOOMERANG => ctx.boomerang(k),
        effect::WALL_HIT => ctx.wall_hit(k),
        effect::BOMB => ctx.bomb(k),
        effect::DOOR_DEBRIS => ctx.door_debris(k),
        effect::ARROW => ctx.arrow(k),
        effect::STUCK_ARROW => ctx.arrow_in_wall(k),
        effect::ICE_SHOT => ctx.ice_rod_shot(k),
        effect::SWORD_BEAM => ctx.sword_beam(k),
        effect::CHARGED_SPARK => ctx.spin_attack_full_charge_spark(k),
        effect::BURSTS..=effect::LAST_BURST | effect::OTHER_BURST | effect::WALL_BURSTS => {
            ctx.blast_wall_explosion(k)
        }
        effect::ICE_HIT => ctx.ice_rod_wall_hit(k),
        effect::ICE_SPARKLE => ctx.ice_rod_sparkle(k),
        effect::SPLASH => ctx.jump_splash(k),
        effect::HIT_STARS => ctx.hit_stars(k),
        effect::DUG_EARTH => ctx.shovel_dirt(k),
        effect::ETHER => ctx.ether_spell(k),
        effect::BOMBOS => ctx.bombos_spell(k),
        effect::POWDER => ctx.powder_dust(k),
        effect::WALL_SPARK => ctx.sword_wall_hit(k),
        effect::QUAKE => ctx.quake_spell(k),
        effect::SHAKE => ctx.screen_shake(k),
        effect::DUST => ctx.dash_dust(k),
        effect::HOOKSHOT => ctx.hookshot(k),
        effect::RECEIPT => ctx.item_receipt(k),
        effect::POOF => ctx.link_poof(k),
        effect::SWING_SPARKLE => ctx.sword_swing_sparkle(k),
        effect::BIRD => ctx.duck(k),
        effect::PRIZE => ctx.milestone_item_receipt(k),
        effect::SPIN_SPARKS => ctx.spin_attack_sparkle_a(k),
        effect::SPIN_SPARKS_TOO => ctx.spin_attack_sparkle_b(k),
        effect::BLOCK => ctx.somaria_block(k),
        effect::BLOCK_FIZZES => ctx.somaria_block_fizz(k),
        effect::BLOCK_BURSTS => ctx.somaria_block_fission(k),
        effect::LAMP_FLAME => ctx.lamp_flame(k),
        effect::CANE_WAKES => ctx.byrna_windup_spark(k),
        effect::CANE_SPARKS => ctx.byrna_spark(k),
        effect::WALL_FIREBALL => ctx.blast_wall_fireball(k),
        effect::PLATFORM_POOF => ctx.somaria_platform_poof(k),
        effect::BIG_BLAST => ctx.big_bomb_explosion(k),
        effect::SWORD_GLEAMS => ctx.sword_up_sparkle(k),
        effect::CHARGE_SPARKLE => ctx.spin_attack_charge_sparkle(k),
        effect::ITEM_SPLASH => ctx.item_splash(k),
        effect::BUSH_POOF => ctx.bush_poof(k),
        effect::BLANKET
        | effect::SNORE
        | effect::GRAVE
        | effect::ITEM_IN_POND
        | effect::FOREST_BURNS..=effect::BIRD_ARRIVES
        | effect::PRIZE_RISES
        | effect::FOLLOWER_CHANGES..=effect::GATE_OPENS => {
            ctx.runtime.run_scene_ancilla(ctx.game, k, kind);
        }
        _ => return false,
    }
    true
}

#[cfg(test)]
mod tests;
