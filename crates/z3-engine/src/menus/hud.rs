//! HUD counters, inventory selection, and pause-menu state machine.
//!
//! Pause-menu and in-game HUD tilemaps are produced here; [`HudRuntime`] only
//! bridges letter pictures and the external save/select menu.

mod choosing;
mod counters;
mod menu;
mod menu_pictures;

use crate::fields as at;
use crate::game::Game;
use crate::quest::{MAX_MENU_PAGES, MENU_PAGE_CELLS, later_menu_cell, menu_cell};
use crate::state::numbers::{Amount, FULL_MAGIC};

pub const HUD_ITEM_COUNT: usize = 20;
pub const MAX_BOMBS_FOR_LEVEL: [u8; 8] = [10, 15, 20, 25, 30, 35, 40, 50];
pub const MAX_ARROWS_FOR_LEVEL: [u8; 8] = [30, 35, 40, 45, 50, 55, 60, 70];
/// Health from which on the warning stays silent.
const ENOUGH_HEALTH: [u8; 21] = [
    9, 9, 9, 9, 9, 9, 9, 9, 17, 17, 17, 17, 17, 17, 17, 25, 25, 25, 25, 25, 25,
];

/// Enough for every 64-bit amount.
const LARGE_DIGITS: usize = 19;
/// Where an amount too large for its place is written.
const LARGE_AMOUNTS: [(usize, usize); 4] = [(8, 2), (8, 3), (8, 4), (8, 5)];

/// `part` of `whole`, drawn on a scale up to `most`. Something never looks like nothing.
fn scaled(part: i64, whole: i64, most: i64) -> i64 {
    let (part, whole, most) = (i128::from(part), i128::from(whole.max(1)), i128::from(most));
    (part * most / whole).clamp(i128::from(part > 0), most) as i64
}

const FEATURE_SWITCH_LR: u32 = 2;
const FEATURE_DISABLE_LOW_HEALTH_BEEP: u32 = 64;
const FEATURE_SHOW_MAX_YELLOW: u32 = 256;
const FEATURE_SWITCH_LR_LIMIT: u32 = 32768;

const JOY_UP: u8 = 8;
const JOY_DOWN: u8 = 4;
const JOY_LEFT: u8 = 2;
const JOY_RIGHT: u8 = 1;
const JOY_START: u8 = 0x10;
const JOY_SELECT: u8 = 0x20;
const JOY_Y: u8 = 0x40;
const JOY_X: u8 = 0x40;
const JOY_L: u8 = 0x20;
const JOY_R: u8 = 0x10;

const fn hud_xy(x: usize, y: usize) -> usize {
    x + y * 32
}

const ITEM_POSITIONS: [usize; 20] = [
    hud_xy(4, 7),
    hud_xy(7, 7),
    hud_xy(10, 7),
    hud_xy(13, 7),
    hud_xy(16, 7),
    hud_xy(4, 10),
    hud_xy(7, 10),
    hud_xy(10, 10),
    hud_xy(13, 10),
    hud_xy(16, 10),
    hud_xy(4, 13),
    hud_xy(7, 13),
    hud_xy(10, 13),
    hud_xy(13, 13),
    hud_xy(16, 13),
    hud_xy(4, 16),
    hud_xy(7, 16),
    hud_xy(10, 16),
    hud_xy(13, 16),
    hud_xy(16, 16),
];

const EMPTY_ICON: [u16; 4] = [0x20f5; 4];
const BOTTLE_ICONS: [[u16; 4]; 9] = [
    EMPTY_ICON,
    [0x2044, 0x2045, 0x2046, 0x2047],
    [0x2837, 0x2838, 0x2cc3, 0x2cd3],
    [0x24d2, 0x64d2, 0x24e2, 0x24e3],
    [0x3cd2, 0x7cd2, 0x3ce2, 0x3ce3],
    [0x2cd2, 0x6cd2, 0x2ce2, 0x2ce3],
    [0x2855, 0x6855, 0x2c57, 0x2c5a],
    [0x2837, 0x2838, 0x2839, 0x283a],
    [0x2837, 0x2838, 0x2839, 0x283a],
];

const fn two(empty: [u16; 4], full: [u16; 4], value: u8) -> [u16; 4] {
    if value == 0 { empty } else { full }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HudRenderOp {
    /// Upload the replacement L/R letter glyphs to the canvas.
    SwitchLetterTiles(u8),
}

/// Required integration with the pause-menu tilemap/canvas and messaging code.
pub trait HudRuntime {
    fn render(&mut self, operation: HudRenderOp, game: &mut Game<'_>);
    fn display_select_menu(&mut self, game: &mut Game<'_>);
}

pub struct Hud<'a, 'r, R: HudRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<R: HudRuntime> Hud<'_, '_, R> {
    fn feature(&self, flag: u32) -> bool {
        self.game.settings().features & flag != 0
    }

    fn tile(&self, index: usize) -> u16 {
        self.game.status().tiles[index]
    }

    fn menu_set(&mut self, index: usize, value: u16) {
        self.game.edits_mut().set_tile(index, value);
    }

    fn menu_get(&self, index: usize) -> u16 {
        self.game.edits().tile(index)
    }
}

#[cfg(test)]
mod tests;
