//! The outdoor area that the hero is in.

use crate::fields::store::stored;

/// Which area it is, and how the view goes from one to the next.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Area {
    /// The area that the hero is in.
    pub number: u16,
    /// The first screen of the area, if it has four.
    pub region: u16,
    pub overlay: u16,
    pub is_big: u16,
    /// Where the map of tiles begins.
    pub base_x: u16,
    pub base_y: u16,
    pub mask_x: u16,
    pub mask_y: u16,
    pub transition: u16,
    pub leaves_towards: u16,
    pub scrolls_towards: u16,
    pub special_entrance: u8,
    /// How far the loading of an area, a room or a map is.
    pub load_step: u8,
    pub transition_timer: u8,
    pub puzzle_progress: u16,
    pub has_changed: u8,
    pub last_world: u8,
    /// The tile of the door that is open.
    pub open_door: u16,
    /// Where a large change is drawn, and the door to close in the highest bit.
    pub changed_place: u16,
    pub transition_direction: u16,
    /// Where the hero left for a special area.
    pub special_x: u16,
    pub special_y: u16,
    pub overlay_step: u8,
    pub touched_tile: u16,
    pub was_big: u8,
    /// The area below the hero, times 2.
    pub under_hero: u16,
    /// How far the hero can go before the next area.
    pub size: u16,
    pub entrance: u16,
}

stored! { Area, "area";
    OVERWORLD_SCREEN_INDEX: number, u16;
    OVERWORLD_AREA_INDEX: region, u16;
    OVERLAY_INDEX: overlay, u16;
    OVERWORLD_AREA_IS_BIG: is_big, u16;
    OVERWORLD_OFFSET_BASE_X: base_x, u16;
    OVERWORLD_OFFSET_BASE_Y: base_y, u16;
    OVERWORLD_OFFSET_MASK_X: mask_x, u16;
    OVERWORLD_OFFSET_MASK_Y: mask_y, u16;
    OVERWORLD_SCREEN_TRANSITION: transition, u16;
    OVERWORLD_SCREEN_TRANS_DIR_BITS: leaves_towards, u16;
    OVERWORLD_SCREEN_TRANS_DIR_BITS2: scrolls_towards, u16;
    TRIGGER_SPECIAL_ENTRANCE: special_entrance, u8;
    OVERWORLD_MAP_STATE: load_step, u8;
    OW_COUNTDOWN_TRANSITION: transition_timer, u8;
    AREA_PUZZLE_PROGRESS: puzzle_progress, u16;
    FLAG_OVERWORLD_AREA_DID_CHANGE: has_changed, u8;
    LAST_LIGHT_VS_DARK_WORLD: last_world, u8;
    OW_ENTRANCE_VALUE: open_door, u16;
    BIG_ROCK_STARTING_ADDRESS: changed_place, u16;
    TRANSITION_DIRECTION: transition_direction, u16;
    AREA_LINK_X: special_x, u16;
    AREA_LINK_Y: special_y, u16;
    MOVE_OVERLAY_CTR: overlay_step, u8;
    INTERACTING_TILE_POSITION: touched_tile, u16;
    OVERWORLD_AREA_IS_BIG_BACKUP: was_big, u8;
    CURRENT_AREA_OF_PLAYER: under_hero, u16;
    OVERWORLD_RIGHT_BOTTOM_BOUND_FOR_SCROLL: size, u16;
    WHICH_ENTRANCE: entrance, u16;
}
