//! Tile collision detection ported from `c/src/tile_detect.c`.

use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::tile_map::{DungeonAttributes, OVERWORLD_MAP16, TileByteOffset, TileWordIndex};

/// ROM data and object coordinates owned by modules outside this port.
pub trait TileDetectHooks {
    fn map16_to_map8(&self, index: usize) -> u16;
    fn map8_to_tile_attr(&self, index: usize) -> u8;
    fn ancilla_x(&self, game: &Game<'_>, index: usize) -> u16;
    fn ancilla_y(&self, game: &Game<'_>, index: usize) -> u16;
}

fn or8(game: &mut Game<'_>, address: Field, bits: u8) {
    game.set_u8(address, game.get_u8(address) | bits);
}

fn or16(game: &mut Game<'_>, address: Field, bits: u16) {
    game.set_u16(address, game.get_u16(address) | bits);
}

#[must_use]
pub fn overworld_tile_attribute(
    game: &Game<'_>,
    hooks: &impl TileDetectHooks,
    x: u16,
    y: u16,
) -> u8 {
    if let Some(kind) = game.memory().land_ground(x, y) {
        return kind;
    }
    let mut t = y.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y);
    t = t.wrapping_mul(8);
    t |= x.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_X);
    t = OVERWORLD_MAP16
        .read_at_byte(game, TileByteOffset::new(usize::from(t)).aligned())
        .wrapping_mul(4);
    t |= (y & 8) >> 2;
    t |= x & 1;
    let map8 = hooks.map16_to_map8(usize::from(t));
    let mut result = hooks.map8_to_tile_attr(usize::from(map8 & 0x1ff));
    if (0x10..0x1c).contains(&result) {
        result |= ((map8 >> 14) & 1) as u8;
    }
    result
}

pub fn movement_y(game: &mut Game<'_>, hooks: &impl TileDetectHooks, direction: usize) {
    const Y: [u16; 4] = [8, 24, 0, 15];
    const X0: [u16; 4] = [0, 0, 8, 8];
    const X1: [u16; 4] = [8, 8, 16, 16];
    const X2: [u16; 4] = [15, 15, 23, 23];
    assert!(direction < 4);
    reset_state(game);
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let x = game.get_u16(at::LINK_X_COORD);
    let y_pos = game.get_u16(at::LINK_Y_COORD).wrapping_add(Y[direction]);
    game.set_u16(at::TILEDETECT_WHICH_Y_POS, y_pos);
    let y = y_pos & mask;
    let x0 = (x.wrapping_add(X0[direction]) & mask) >> 3;
    let x1 = (x.wrapping_add(X1[direction]) & mask) >> 3;
    let x2 = (x.wrapping_add(X2[direction]) & mask) >> 3;
    game.set_u16(at::SCRATCH_C, x2);
    execute(game, hooks, x0, y, 1);
    execute(game, hooks, x1, y, 2);
    execute(game, hooks, x2, y, 4);
}

pub fn movement_x(game: &mut Game<'_>, hooks: &impl TileDetectHooks, direction: usize) {
    const X: [u16; 4] = [8, 24, 0, 15];
    const Y0: [u16; 4] = [0, 0, 8, 8];
    const Y1: [u16; 4] = [8, 8, 16, 16];
    const Y2: [u16; 4] = [15, 15, 23, 23];
    assert!(direction < 4);
    reset_state(game);
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let x = (game.get_u16(at::LINK_X_COORD).wrapping_add(X[direction]) & mask) >> 3;
    let y = game.get_u16(at::LINK_Y_COORD);
    let y0 = y.wrapping_add(Y0[direction]) & mask;
    let y1 = y.wrapping_add(Y1[direction]);
    let y2 = y.wrapping_add(Y2[direction]);
    game.set_u16(at::TILEDETECT_WHICH_Y_POS, y1);
    game.set_u16(at::TILEDETECT_WHICH_Y_POS + 2, y2);
    execute(game, hooks, x, y0, 1);
    execute(game, hooks, x, y1 & mask, 2);
    execute(game, hooks, x, y2 & mask, 4);
}

pub fn movement_vertical_slopes(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    direction: usize,
) {
    const POS: [i8; 4] = [7, 24, -1, 16];
    const X0: [u16; 4] = [0, 0, 8, 8];
    const X1: [u16; 4] = [15, 15, 23, 23];
    assert!(direction < 4);
    reset_state(game);
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let y = game
        .get_u16(at::LINK_Y_COORD)
        .wrapping_add_signed(i16::from(POS[direction]))
        & mask;
    let x = game.get_u16(at::LINK_X_COORD);
    execute(
        game,
        hooks,
        (x.wrapping_add(X0[direction]) & mask) >> 3,
        y,
        1,
    );
    execute(
        game,
        hooks,
        (x.wrapping_add(X1[direction]) & mask) >> 3,
        y,
        2,
    );
}

pub fn movement_horizontal_slopes(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    direction: usize,
) {
    const POS: [i8; 4] = [7, 24, -1, 16];
    const Y0: [u16; 4] = [0, 0, 8, 8];
    const Y1: [u16; 4] = [15, 15, 23, 23];
    assert!(direction < 4);
    reset_state(game);
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let x = (game
        .get_u16(at::LINK_X_COORD)
        .wrapping_add_signed(i16::from(POS[direction]))
        & mask)
        >> 3;
    let y = game.get_u16(at::LINK_Y_COORD);
    execute(game, hooks, x, y.wrapping_add(Y0[direction]) & mask, 1);
    execute(game, hooks, x, y.wrapping_add(Y1[direction]) & mask, 2);
}

pub fn detect_nearby(game: &mut Game<'_>, hooks: &impl TileDetectHooks) {
    detect_box(game, hooks, 0, 15, 8, 23);
}
pub fn check_mirror_bonk(game: &mut Game<'_>, hooks: &impl TileDetectHooks) {
    detect_box(game, hooks, 2, 13, 10, 21);
}
fn detect_box(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    xo0: u16,
    xo1: u16,
    yo0: u16,
    yo1: u16,
) {
    reset_state(game);
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let x = game.get_u16(at::LINK_X_COORD);
    let y = game.get_u16(at::LINK_Y_COORD);
    let x0 = (x.wrapping_add(xo0) & mask) >> 3;
    let x1 = (x.wrapping_add(xo1) & mask) >> 3;
    let y0 = y.wrapping_add(yo0) & mask;
    let y1 = y.wrapping_add(yo1) & mask;
    game.set_u16(at::SCRATCH_C, y0);
    execute(game, hooks, x0, y0, 8);
    execute(game, hooks, x0, y1, 2);
    execute(game, hooks, x1, y0, 4);
    execute(game, hooks, x1, y1, 1);
}

pub fn hookshot_collision(game: &mut Game<'_>, hooks: &impl TileDetectHooks, index: usize) {
    let room = game.get_u8(at::DUNGEON_ROOM_INDEX);
    let lower = game.get_u8(at::LINK_IS_ON_LOWER_LEVEL);
    if game.get_u8(at::ANCILLA_ARR1 + index) != 0 {
        if game.get_u8(at::KIND_OF_IN_ROOM_STAIRCASE) == 0 {
            game.set_u8(at::DUNGEON_ROOM_INDEX, room.wrapping_add(0x10));
        }
        game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, lower ^ 1);
    }
    let x = hooks.ancilla_x(game, index);
    let y = hooks.ancilla_y(game, index);
    let direction = usize::from(game.get_u8(at::ANCILLA_DIR + index));
    reset_state(game);
    if game.get_u8(at::DUNG_HDR_COLLISION) == 2 {
        game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
        let x2 = x
            .wrapping_add(game.get_u16(at::FRONT_SCROLL_X))
            .wrapping_sub(game.get_u16(at::BACK_SCROLL_X));
        let y2 = y
            .wrapping_add(game.get_u16(at::FRONT_SCROLL_Y))
            .wrapping_sub(game.get_u16(at::BACK_SCROLL_Y));
        hookshot_single_layer(game, hooks, x2, y2, direction);
        game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 0);
    }
    hookshot_single_layer(game, hooks, x, y, direction);
    game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, lower);
    game.set_u8(at::DUNGEON_ROOM_INDEX, room);
}

pub fn hookshot_single_layer(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    x: u16,
    y: u16,
    direction: usize,
) {
    const X: [u16; 8] = [0, 15, 0, 15, 0, 0, 8, 8];
    const Y: [u16; 8] = [0, 0, 7, 7, 0, 15, 0, 15];
    assert!(direction < 4);
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let i = direction * 2;
    execute(
        game,
        hooks,
        (x.wrapping_add(X[i]) & mask) >> 3,
        y.wrapping_add(Y[i]) & mask,
        1,
    );
    execute(
        game,
        hooks,
        (x.wrapping_add(X[i + 1]) & mask) >> 3,
        y.wrapping_add(Y[i + 1]) & mask,
        2,
    );
}

pub fn nudge_in_door(game: &mut Game<'_>, hooks: &impl TileDetectHooks, speed: i8) {
    const YO: [i8; 4] = [8, 23, 16, 16];
    const XO: [i8; 4] = [8, 8, 0, 15];
    let vertical = game.get_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS) & 2 != 0;
    let which = if vertical {
        if (game.get_u16(at::LINK_Y_COORD) as u8) < 0x80 {
            1
        } else {
            0
        }
    } else if (game.get_u16(at::LINK_X_COORD) as u8) < 0x80 {
        3
    } else {
        2
    };
    reset_state(game);
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let x = (game
        .get_u16(at::LINK_X_COORD)
        .wrapping_add_signed(i16::from(XO[which]))
        & mask)
        >> 3;
    let y = game
        .get_u16(at::LINK_Y_COORD)
        .wrapping_add_signed(i16::from(YO[which]))
        & mask;
    execute(game, hooks, x, y, 1);
    let first = (game.get_u16(at::WORK + 14)
        | u16::from(game.get_u8(at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ)))
        & 3;
    let second = (game.get_u8(at::TILEDETECT_VERTICAL_LEDGE)
        | game.get_u8(at::DETECTION_OF_UNKNOWN_TILE_TYPES))
        & 0x33;
    if first == 0 && second == 0 {
        return;
    }
    let address = if vertical {
        at::LINK_Y_COORD
    } else {
        at::LINK_X_COORD
    };
    game.set_u16(
        address,
        game.get_u16(address).wrapping_sub(speed as i16 as u16),
    );
}

pub fn sword_swing_deep_in_door(game: &mut Game<'_>, hooks: &impl TileDetectHooks, doorway: u8) {
    const X: [i8; 4] = [8, 8, -1, 16];
    const Y: [i8; 4] = [-1, 24, 16, 16];
    reset_state(game);
    let i = usize::from(doorway.wrapping_sub(1).wrapping_mul(2));
    assert!(i + 1 < X.len());
    let mask = game.get_u16(at::TILEMAP_LOCATION_CALC_MASK);
    let lx = game.get_u16(at::LINK_X_COORD);
    let ly = game.get_u16(at::LINK_Y_COORD);
    let x0 = (lx.wrapping_add_signed(i16::from(X[i])) & mask) >> 3;
    let x1 = (lx.wrapping_add_signed(i16::from(X[i + 1])) & mask) >> 3;
    let y0 = ly.wrapping_add_signed(i16::from(Y[i])) & mask;
    let y1 = ly.wrapping_add_signed(i16::from(Y[i + 1])) & mask;
    execute(game, hooks, x0, y0, 1);
    execute(game, hooks, x1, y1, 2);
}

pub fn reset_state(game: &mut Game<'_>) {
    for address in [
        (at::WORK + 12),
        (at::WORK + 14),
        at::TILEDETECT_DIAGONAL_TILE,
        at::TILEDETECT_VAR2,
        at::TILEDETECT_VAR1,
        at::TILEDETECT_INROOM_STAIRCASE,
        at::TILEDETECT_CHEST,
        at::TILEDETECT_MISC_TILES,
        at::TILEDETECT_MOVING_FLOOR_TILES,
        at::TILEDETECT_DEEPWATER,
        at::TILEDETECT_NORMAL_TILES,
        at::TILEDETECT_ICY_FLOOR,
        at::TILEDETECT_WATER_STAIRCASE,
        at::TILEDETECT_THICK_GRASS,
        at::TILEDETECT_SHALLOW_WATER,
        at::TILEDETECT_DESTRUCTION_AFTERMATH,
        at::TILEDETECT_READ_SOMETHING,
        at::TILEDETECT_VAR4,
    ] {
        game.set_u16(address, 0);
    }
    for address in [
        at::TILEDETECT_STAIR_TILE,
        at::TILEDETECT_PIT_TILE,
        at::TILEDETECT_KEY_LOCK_GRAVESTONES,
        at::BITFIELD_SPIKE_CACTUS_TILES,
        at::TILEDETECT_SPIKE_FLOOR_AND_TILE_TRIGGERS,
        at::BITMASK_FOR_DASHABLE_TILES,
        at::TILEDETECT_VERTICAL_LEDGE,
        at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ,
        at::TILEDETECT_LEDGES_DOWN_LEFTRIGHT,
        at::DETECTION_OF_UNKNOWN_TILE_TYPES,
    ] {
        game.set_u8(address, 0);
    }
}

pub fn execute(game: &mut Game<'_>, hooks: &impl TileDetectHooks, x: u16, y: u16, bits: u16) {
    let indoors = game.get_u8(at::PLAYER_IS_INDOORS) != 0;
    let (mut tile, offset) = if indoors {
        game.set_u16(
            at::FORCE_MOVE_ANY_DIRECTION,
            game.get_u16(at::FORCE_MOVE_ANY_DIRECTION) & 0xff,
        );
        let offset = (y & !7).wrapping_mul(8).wrapping_add(x & 63).wrapping_add(
            if game.get_u8(at::LINK_IS_ON_LOWER_LEVEL) != 0 {
                0x1000
            } else {
                0
            },
        );
        let offset = usize::from(offset);
        let tile = DungeonAttributes::read(game, TileWordIndex::new(offset));
        game.set_u8(at::LINK_TILE_BELOW, tile);
        (tile, offset)
    } else {
        (overworld_tile_attribute(game, hooks, x, y), 0)
    };
    if game.get_u8(at::CHEATWALKTHROUGHWALLS) != 0 {
        tile = 0;
    }
    execute_inner(game, tile, offset, bits, indoors);
}

pub fn execute_inner(game: &mut Game<'_>, mut tile: u8, offset: usize, bits: u16, indoors: bool) {
    if game.get_u8(at::CHEATWALKTHROUGHWALLS) != 0 {
        tile = 0;
    }
    match tile {
        0x00
        | 0x05..=0x07
        | 0x14..=0x17
        | 0x21
        | 0x23..=0x25
        | 0x38..=0x3c
        | 0x41
        | 0x45
        | 0x47
        | 0x49
        | 0x5e..=0x5f
        | 0x61..=0x62
        | 0x64..=0x66
        | 0xa6..=0xa7
        | 0xbe..=0xbf
        | 0xd0..=0xef => {
            if !indoors {
                or16(game, at::TILEDETECT_NORMAL_TILES, bits);
            }
        }
        0x01..=0x03 | 0x26 | 0x43 => or16(game, at::WORK + 14, bits),
        0x6c..=0x6f => {
            if indoors {
                or16(game, at::WORK + 14, bits);
            } else {
                or16(game, at::TILEDETECT_NORMAL_TILES, bits);
            }
        }
        0x04 => {
            if indoors {
                or16(game, at::WORK + 14, bits);
            } else {
                or16(game, at::TILEDETECT_THICK_GRASS, bits);
            }
        }
        0x0b => {
            if indoors {
                or16(game, at::WORK + 14, bits);
            } else {
                game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
                or16(game, at::TILEDETECT_DEEPWATER, bits << 4);
            }
        }
        0x08 => or16(game, at::TILEDETECT_DEEPWATER, bits),
        0x09 => or16(game, at::TILEDETECT_SHALLOW_WATER, bits),
        0x0a => or16(game, at::TILEDETECT_NORMAL_TILES, bits),
        0x0c => or16(game, at::TILEDETECT_MOVING_FLOOR_TILES, bits),
        0x0d => {
            if game.get_u8(at::FLAG_BLOCK_LINK_MENU) == 0
                && game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) & 0x8000 == 0
            {
                or8(
                    game,
                    at::TILEDETECT_SPIKE_FLOOR_AND_TILE_TRIGGERS,
                    (bits << 4) as u8,
                );
            }
        }
        0x0e => or16(game, at::TILEDETECT_ICY_FLOOR, bits),
        0x0f => or16(game, at::TILEDETECT_ICY_FLOOR, bits << 4),
        0x10..=0x13 => {
            or16(game, at::WORK + 12, bits);
            game.set_u16(
                at::TILEDETECT_DIAG_STATE,
                [4, 0, 6, 2][usize::from(tile & 3)],
            );
        }
        0x18..=0x1b => {
            or16(game, at::TILEDETECT_DIAGONAL_TILE, bits);
            or16(game, at::WORK + 12, bits);
            game.set_u16(
                at::TILEDETECT_DIAG_STATE,
                [4, 0, 6, 2][usize::from(tile & 3)],
            );
        }
        0x1c => or16(game, at::TILEDETECT_WATER_STAIRCASE, bits),
        0x1d..=0x1f => {
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or16(game, at::TILEDETECT_INROOM_STAIRCASE, bits);
            or8(game, at::TILEDETECT_STAIR_TILE, bits as u8);
        }
        0x20 | 0xb0..=0xbd => {
            if game.get_u8(at::PLAYER_ON_SOMARIA_PLATFORM) == 0 {
                or8(game, at::TILEDETECT_PIT_TILE, bits as u8);
            }
        }
        0x22 | 0x30..=0x37 => or8(game, at::TILEDETECT_STAIR_TILE, bits as u8),
        0x27 => {
            or16(game, at::WORK + 14, bits);
            or16(game, at::TILEDETECT_MISC_TILES, bits);
        }
        0x28 => {
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or8(game, at::TILEDETECT_VERTICAL_LEDGE, bits as u8);
        }
        0x29 => {
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or8(game, at::TILEDETECT_VERTICAL_LEDGE, (bits << 4) as u8);
        }
        0x2a..=0x2b => {
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or8(game, at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ, bits as u8);
        }
        0x2c | 0x2e => {
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or8(
                game,
                at::DETECTION_OF_LEDGE_TILES_HORIZ_UPHORIZ,
                (bits << 4) as u8,
            );
        }
        0x2d | 0x2f => {
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or8(game, at::TILEDETECT_LEDGES_DOWN_LEFTRIGHT, bits as u8);
        }
        0x3d..=0x3f => {
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or16(game, at::TILEDETECT_INROOM_STAIRCASE, bits << 4);
            or8(game, at::TILEDETECT_STAIR_TILE, bits as u8);
        }
        0x40 => or16(game, at::TILEDETECT_THICK_GRASS, bits),
        0x44 => {
            if game.get_u8(at::FLAG_BLOCK_LINK_MENU) == 0
                && game.get_u16(at::DUNG_SAVEGAME_STATE_BITS) & 0x8000 == 0
            {
                or8(game, at::BITFIELD_SPIKE_CACTUS_TILES, bits as u8);
            } else {
                or16(game, at::WORK + 14, bits);
            }
        }
        0x46 => {
            or8(
                game,
                at::TILEDETECT_SPIKE_FLOOR_AND_TILE_TRIGGERS,
                bits as u8,
            );
            or16(game, at::WORK + 14, bits);
        }
        0x48 | 0x4a => {
            or16(game, at::TILEDETECT_DESTRUCTION_AFTERMATH, bits);
            or16(game, at::TILEDETECT_NORMAL_TILES, bits);
        }
        0x4b => or16(game, at::TILEDETECT_THICK_GRASS, bits << 4),
        0x50..=0x56 => {
            const ORDER: [u8; 7] = [0x54, 0x52, 0x50, 0x51, 0x53, 0x55, 0x56];
            let i = ORDER
                .iter()
                .rposition(|&v| v == tile)
                .expect("liftable tile");
            if matches!(tile, 0x50 | 0x51) {
                or8(game, at::BITMASK_FOR_DASHABLE_TILES, (bits << 4) as u8);
            }
            or16(game, at::TILEDETECT_READ_SOMETHING, bits);
            game.set_u8(at::INTERACTING_WITH_LIFTABLE_TILE_X2, (i * 2) as u8);
            or16(game, at::WORK + 14, bits);
            or16(game, at::TILEDETECT_MISC_TILES, bits);
        }
        0x57 => {
            or16(game, at::WORK + 14, bits);
            or8(game, at::BITMASK_FOR_DASHABLE_TILES, (bits << 4) as u8);
        }
        0x58..=0x5d => {
            or16(game, at::TILEDETECT_MISC_TILES, bits);
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            let loc = game.get_u16(at::DUNG_CHEST_LOCATIONS + usize::from(tile - 0x58) * 2);
            if loc >= 0x8000 {
                or16(game, at::WORK + 14, bits);
                or8(game, at::TILEDETECT_KEY_LOCK_GRAVESTONES, (bits << 4) as u8);
                if bits & 2 != 0 {
                    game.set_u16(at::TILEDETECT_TILE_TYPE, u16::from(tile));
                }
            } else {
                or16(game, at::TILEDETECT_CHEST, bits);
                or16(game, at::WORK + 14, bits);
            }
        }
        0x60 => {
            if indoors {
                or16(
                    game,
                    at::TILEDETECT_MISC_TILES,
                    if DungeonAttributes::read(game, TileWordIndex::new(offset + 64)) == 0x60 {
                        bits << 8
                    } else {
                        bits << 12
                    },
                );
            } else {
                or16(game, at::TILEDETECT_NORMAL_TILES, bits);
            }
        }
        0x63 => {
            or16(game, at::TILEDETECT_MISC_TILES, bits);
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
            or16(game, at::TILEDETECT_CHEST, bits);
            or16(game, at::WORK + 14, bits);
        }
        0x67 => {
            or16(game, at::WORK + 14, bits);
            or16(game, at::TILEDETECT_MISC_TILES, bits);
            or8(game, at::BITFIELD_SPIKE_CACTUS_TILES, (bits << 4) as u8);
        }
        0x68 => or16(game, at::TILEDETECT_VAR4, bits),
        0x69 => or16(game, at::TILEDETECT_VAR4, bits << 4),
        0x6a => or16(game, at::TILEDETECT_VAR4, bits << 8),
        0x6b => or16(game, at::TILEDETECT_VAR4, bits << 12),
        0x70..=0x7f => {
            if bits & 2 != 0 {
                or16(game, at::TILEDETECT_VAR2, 1 << (tile & 0xf));
            }
            or16(game, at::WORK + 14, bits);
            or16(game, at::TILEDETECT_MISC_TILES, bits);
        }
        0x80..=0x81 | 0x84..=0x8d => {
            or16(game, at::WORK + 14, bits << 4);
            game.set_u16(at::TILEDETECT_VAR1, u16::from(2 * (tile & 1)));
        }
        0x82..=0x83 => {
            or16(game, at::WORK + 14, (bits << 4) | (bits << 8));
            game.set_u16(at::TILEDETECT_VAR1, u16::from(2 * (tile & 1)));
        }
        0x8e..=0x8f => {
            or16(game, at::WORK + 14, bits << 4);
            or8(game, at::BITMASK_FOR_DASHABLE_TILES, bits as u8);
            game.set_u16(at::TILEDETECT_VAR1, 0);
        }
        0x90..=0x97 => door(game, tile, bits, 1, true),
        0x98..=0x9f | 0xa8..=0xaf => door(game, tile, bits, 3, true),
        0xa0..=0xa1 | 0xa4..=0xa5 => door(game, tile, bits, 2, false),
        0xa2..=0xa3 => door(game, tile, bits, 2, true),
        0xc0..=0xcf => {
            or16(game, at::WORK + 14, bits);
            or16(game, at::TILEDETECT_MISC_TILES, bits);
        }
        0xf0..=0xff => {
            or16(game, at::WORK + 14, bits);
            or16(game, at::TILEDETECT_MISC_TILES, bits << 4);
        }
        0x42 => {
            if !indoors {
                or8(game, at::TILEDETECT_KEY_LOCK_GRAVESTONES, bits as u8);
                or16(game, at::WORK + 14, bits);
            }
        }
        0x4c..=0x4d => {
            if !indoors {
                game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
                or8(game, at::DETECTION_OF_UNKNOWN_TILE_TYPES, bits as u8);
            }
        }
        0x4e..=0x4f => {
            if !indoors {
                game.set_u16(at::INDEX_OF_INTERACTING_TILE, u16::from(tile));
                or8(game, at::DETECTION_OF_UNKNOWN_TILE_TYPES, (bits << 4) as u8);
            }
        }
    }
}

fn door(game: &mut Game<'_>, tile: u8, bits: u16, flags: u8, shutter: bool) {
    game.set_u8(at::ROOM_TRANSITIONING_FLAGS, flags);
    or16(
        game,
        at::WORK + 14,
        (bits << 4) | if shutter { bits << 8 } else { 0 },
    );
    game.set_u16(at::TILEDETECT_VAR1, u16::from(2 * (tile & 1)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;
    struct Hooks {
        map8: u16,
        attr: u8,
    }
    impl TileDetectHooks for Hooks {
        fn map16_to_map8(&self, _: usize) -> u16 {
            self.map8
        }
        fn map8_to_tile_attr(&self, _: usize) -> u8 {
            self.attr
        }
        fn ancilla_x(&self, _: &Game<'_>, _: usize) -> u16 {
            0
        }
        fn ancilla_y(&self, _: &Game<'_>, _: usize) -> u16 {
            0
        }
    }
    #[test]
    fn representative_tile_outputs_match_c() {
        let cases = [
            (0x01, false, (at::WORK + 14), 2),
            (0x08, true, at::TILEDETECT_DEEPWATER, 2),
            (0x0f, true, at::TILEDETECT_ICY_FLOOR, 0x20),
            (0x18, true, at::TILEDETECT_DIAGONAL_TILE, 2),
            (0x29, true, at::TILEDETECT_VERTICAL_LEDGE, 0x20),
            (0x4b, false, at::TILEDETECT_THICK_GRASS, 0x20),
            (0x69, true, at::TILEDETECT_VAR4, 0x20),
            (0x6a, true, at::TILEDETECT_VAR4, 0x200),
            (0x6b, true, at::TILEDETECT_VAR4, 0x2000),
            (0xf0, true, at::TILEDETECT_MISC_TILES, 0x20),
        ];
        for (tile, indoors, address, expected) in cases {
            let mut bytes = GameState::default();
            let mut game = Game::new(&mut bytes);
            execute_inner(&mut game, tile, 0, 2, indoors);
            assert_eq!(game.get_u16(address), expected, "tile {tile:#04x}");
        }
    }
    #[test]
    fn slope_and_door_quirks_are_preserved() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        execute_inner(&mut game, 0x11, 0, 4, true);
        assert_eq!(game.get_u16(at::WORK + 12), 4);
        assert_eq!(game.get_u16(at::TILEDETECT_DIAG_STATE), 0);
        execute_inner(&mut game, 0x99, 0, 2, true);
        assert_eq!(game.get_u8(at::ROOM_TRANSITIONING_FLAGS), 3);
        assert_eq!(game.get_u16(at::WORK + 14), 0x220);
        assert_eq!(game.get_u16(at::TILEDETECT_VAR1), 2);
    }
    #[test]
    fn overworld_slope_attribute_inherits_map8_flip_bit() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_X, 0);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, 0);
        assert_eq!(
            overworld_tile_attribute(
                &game,
                &Hooks {
                    map8: 0x4000,
                    attr: 0x10
                },
                0,
                0
            ),
            0x11
        );
    }

    #[test]
    fn indoor_layer_selection_and_signed_door_nudge_match_c() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let hooks = Hooks { map8: 0, attr: 1 };
        game.set_u8(at::PLAYER_IS_INDOORS, 1);
        game.set_u8(at::DUNG_BG2_ATTR_TABLE, 0x08);
        game.set_u8(at::DUNG_BG2_ATTR_TABLE + 0x1000, 0x09);
        game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 1);
        execute(&mut game, &hooks, 0, 0, 1);
        assert_eq!(game.get_u8(at::LINK_TILE_BELOW), 0x09);
        assert_eq!(game.get_u16(at::TILEDETECT_SHALLOW_WATER), 1);

        game.set_u8(at::PLAYER_IS_INDOORS, 0);
        game.set_u16(at::TILEMAP_LOCATION_CALC_MASK, 0xffff);
        game.set_u16(at::LINK_X_COORD, 0x0080);
        game.set_u16(at::LINK_Y_COORD, 0x0080);
        nudge_in_door(&mut game, &hooks, -1);
        assert_eq!(game.get_u16(at::LINK_X_COORD), 0x0081);
    }
}
