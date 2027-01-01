//! Addresses for the frozen receipt code.

use crate::mapping::OriginalAccess;
pub const ABILITY_FLAGS: usize = 0xf379;
pub const ANC_ARR1: usize = 0x3a4;
pub const ANC_ARR3: usize = 0x39f;
pub const ANC_ARR4: usize = 0xbf0;
pub const ANC_AUX_TIMER: usize = 0x3b1;
pub const ANC_ITEM: usize = 0xc5e;
pub const ANC_STEP: usize = 0xc54;
pub const ANC_TIMER: usize = 0xc68;
pub const ANC_TYPE: usize = 0xc4a;
pub const BOTTLES: usize = 0xf35c;
pub const BUNNY_TIMER: usize = 0x2e2;
pub const CAPE_MODE: usize = 0x55;
pub const DISABLE_DAMAGE: usize = 0x37b;
pub const DUNG_BG_H: usize = 0x62c;
pub const DUNG_BG_V: usize = 0x62e;
pub const IMMOBILIZED: usize = 0x2e4;
pub const IS_BUNNY: usize = 0x56;
pub const LINK_STATE_BITS: usize = 0x308;
pub const LINK_X: usize = 0x22;
pub const LINK_Y: usize = 0x20;
pub const MAP_ICONS: usize = 0xf3c7;
pub const MAP_STATE: usize = 0x200;
pub const MUSHROOM: usize = 0xf344;
pub const MUSIC: usize = 0x12c;
pub const PALACE_X2: usize = 0x40c;
pub const PALETTE_COUNTDOWN: usize = 0xc007;
pub const PICK_THROW: usize = 0x309;
pub const RECEIPT_METHOD: usize = 0x2e9;
pub const RECEIVE_ITEM: usize = 0x2d8;
pub const SFX1: usize = 0x12e;
pub const SFX2: usize = 0x12f;
pub const SUB: usize = 0x11;

pub fn inc8(game: &mut z3_engine::game::Game<'_>, address: usize) {
    game.write_u8(address, game.read_u8(address).wrapping_add(1));
}
