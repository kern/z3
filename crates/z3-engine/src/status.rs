//! The line at the top, and the menu.

use crate::fields::store::{Row, stored};

/// What the line at the top shows, and how the menu is arranged.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Status {
    /// Six rows of 32 tiles.
    pub tiles: Row<u16, 192>,
    pub target: u16,
    /// The strip of tiles that clears the menu: its place first.
    pub empty_menu: [u8; 8],
    /// Until the next sound that warns of few hearts.
    pub beep_delay: u8,
    pub frame: u8,
    pub mark: u8,
    pub blink: u8,
    pub pressed: u8,
    /// The items in the order that the player chose, if they chose one.
    pub order: [u8; 24],
    /// What the other buttons use.
    pub item_x: u8,
    pub item_l: u8,
    pub item_r: u8,
}

impl Status {
    /// The part that is shown.
    pub(crate) fn line_bytes(&self) -> [u8; 330] {
        std::array::from_fn(|at| self.tiles[at / 2].to_le_bytes()[at % 2])
    }

    /// Fills the strip that clears the menu, except for its place.
    pub fn prepare_empty_menu(&mut self) {
        self.empty_menu[2..].copy_from_slice(&[0x41, 0x48, 0x7f, 0, 0xff, 0xff]);
    }
}

stored! { Status, "status";
    HUD_TILE_INDICES_BUFFER: tiles, [u16; 192];
    HUD_TILES_TARGET: target, u16;
    HUD_TILES_TARGET + 2: empty_menu, [u8; 8];
    LINK_LOWLIFE_COUNTDOWN_TIMER_BEEP: beep_delay, u8;
    HUD_FRAME: frame, u8;
    HUD_VAR1: mark, u8;
    MENU_BLINK: blink, u8;
    HUD_TMP1: pressed, u8;
    MENU_BLINK + 2: order, [u8; 24];
    HUD_CUR_ITEM_X: item_x, u8;
    HUD_CUR_ITEM_L: item_l, u8;
    HUD_CUR_ITEM_R: item_r, u8;
}
