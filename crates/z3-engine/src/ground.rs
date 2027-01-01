//! The tiles that the hero touches.

use crate::fields::store::stored;

/// One bit for each probe around the hero that found a kind of tile.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Ground {
    pub diagonal: u16,
    pub diagonal_side: u16,
    pub stairs: u8,
    pub inner_stairs: u16,
    pub pit: u8,
    /// 2 if the door is at the left or right, else 0.
    pub door_side: u16,
    /// One bit for each thing in the room that can change.
    pub replaceable: u16,
    pub moving_floor: u16,
    pub deep_water: u16,
    pub plain: u16,
    pub ice: u16,
    pub water_stairs: u16,
    pub grass: u16,
    pub shallow_water: u16,
    pub rubble: u16,
    pub readable: u16,
    pub ledge_across: u8,
    pub ledge_up: u8,
    pub ledge_down_side: u8,
    pub ledge_corner: u8,
    pub chest: u16,
    pub lock_or_grave: u8,
    pub spikes: u8,
    pub spike_floor: u8,
    pub breaks_when_run_into: u8,
    pub misc: u16,
    pub conveyor: u16,
    pub kind: u16,
    pub number: u16,
    /// What is hidden below the thing that is lifted or smashed.
    pub secret: u16,
    pub nearby: u8,
    pub nearby_right: u8,
    pub pushed_against: u8,
    /// Where the hero was last checked, or where stairs lead.
    pub probes: [u16; 2],
}

stored! { Ground, "ground";
    TILEDETECT_DIAGONAL_TILE: diagonal, u16;
    TILEDETECT_DIAG_STATE: diagonal_side, u16;
    TILEDETECT_STAIR_TILE: stairs, u8;
    TILEDETECT_INROOM_STAIRCASE: inner_stairs, u16;
    TILEDETECT_PIT_TILE: pit, u8;
    TILEDETECT_VAR1: door_side, u16;
    TILEDETECT_VAR2: replaceable, u16;
    TILEDETECT_MOVING_FLOOR_TILES: moving_floor, u16;
    TILEDETECT_DEEPWATER: deep_water, u16;
    TILEDETECT_NORMAL_TILES: plain, u16;
    TILEDETECT_ICY_FLOOR: ice, u16;
    TILEDETECT_WATER_STAIRCASE: water_stairs, u16;
    TILEDETECT_THICK_GRASS: grass, u16;
    TILEDETECT_SHALLOW_WATER: shallow_water, u16;
    TILEDETECT_DESTRUCTION_AFTERMATH: rubble, u16;
    TILEDETECT_READ_SOMETHING: readable, u16;
    TILEDETECT_VERTICAL_LEDGE: ledge_across, u8;
    DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ: ledge_up, u8;
    TILEDETECT_LEDGES_DOWN_LEFTRIGHT: ledge_down_side, u8;
    DETECTION_OF_UNKNOWN_TILE_TYPES: ledge_corner, u8;
    TILEDETECT_CHEST: chest, u16;
    TILEDETECT_KEY_LOCK_GRAVESTONES: lock_or_grave, u8;
    BITFIELD_SPIKE_CACTUS_TILES: spikes, u8;
    TILEDETECT_SPIKE_FLOOR_AND_TILE_TRIGGERS: spike_floor, u8;
    BITMASK_FOR_DASHABLE_TILES: breaks_when_run_into, u8;
    TILEDETECT_MISC_TILES: misc, u16;
    TILEDETECT_VAR4: conveyor, u16;
    TILEDETECT_TILE_TYPE: kind, u16;
    INDEX_OF_INTERACTING_TILE: number, u16;
    DUNG_SECRETS_UNK1: secret, u16;
    LEFT_CONVEYOR_BITS: nearby, u8;
    RIGHT_CONVEYOR_BITS: nearby_right, u8;
    JUMP_LEDGE_BITS: pushed_against, u8;
    TILEDETECT_WHICH_Y_POS: probes, [u16; 2];
}
