//! Tile collision detection ported from `c/src/tile_detect.c`.

use crate::fields::{self as at};
use crate::game::Game;
use crate::hero::ground::Ground;
use crate::hero::names::{FLOOR_BELOW, HALF, floors, points};
use crate::rooms::tile_map::Tiles;
use crate::rooms::tile_map::{DungeonAttributes, OVERWORLD_MAP16, TileByteOffset, TileWordIndex};
use crate::words::{ROOM_TILES, TILE, ground, towards};

/// ROM data and object coordinates owned by modules outside this port.
pub trait TileDetectHooks {
    fn map16_to_map8(&self, index: usize) -> u16;
    fn map8_to_tile_attr(&self, index: usize) -> u8;
    fn ancilla_x(&self, game: &Game<'_>, index: usize) -> u16;
    fn ancilla_y(&self, game: &Game<'_>, index: usize) -> u16;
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
    /// Small tiles in a large one, two in each row, and large ones in a row of the map.
    const SMALL: u16 = 4;
    const ROW: u16 = 8;
    const PICTURE: u16 = 0x1ff;
    const MIRRORED: u16 = 0x4000;
    let mut t = y.wrapping_sub(game.area().base_y) & game.area().mask_y;
    t = t.wrapping_mul(ROW);
    t |= x.wrapping_sub(game.area().base_x) & game.area().mask_x;
    t = OVERWORLD_MAP16
        .read_at_byte(game, TileByteOffset::new(usize::from(t)).aligned())
        .wrapping_mul(SMALL);
    t |= y / TILE % 2 * 2;
    t |= x & 1;
    let map8 = hooks.map16_to_map8(usize::from(t));
    let mut result = hooks.map8_to_tile_attr(usize::from(map8 & PICTURE));
    if (ground::SLOPES..ground::SLOPES_END).contains(&result) {
        result |= u8::from(map8 & MIRRORED != 0);
    }
    result
}

/// Looks at the ground so far from the hero, and marks what is there with a bit.
fn probe(game: &mut Game<'_>, hooks: &impl TileDetectHooks, across: i16, down: i16, bit: u16) {
    let mask = game.room().tile_mask;
    let x = game.hero().x.wrapping_add_signed(across) & mask;
    let y = game.hero().y.wrapping_add_signed(down) & mask;
    execute(game, hooks, x / TILE, y, bit);
}

/// How far the edges of the hero are from the place of the hero, each way.
const EDGES: [i16; towards::COUNT] = [8, 24, 0, 15];
/// The same for slanted walls, which are looked at a dot earlier.
const SLANT_EDGES: [i16; towards::COUNT] = [7, 24, -1, 16];
/// Points that are looked at along an edge.
const POINTS: usize = 3;
/// The points along an edge: above and below, and at the sides.
const ALONG: [i16; POINTS] = [0, 8, 15];
const ALONG_SIDE: [i16; POINTS] = [8, 16, 23];

/// The points along the edge towards which the hero goes.
fn along(direction: usize) -> [i16; POINTS] {
    if direction < usize::from(towards::LEFT) {
        ALONG
    } else {
        ALONG_SIDE
    }
}

pub fn movement_y(game: &mut Game<'_>, hooks: &impl TileDetectHooks, direction: usize) {
    reset_state(game);
    let down = EDGES[direction];
    let [first, middle, last] = along(direction);
    game.ground_mut().probes[0] = game.hero().y.wrapping_add_signed(down);
    let x = game.hero().x.wrapping_add_signed(last) & game.room().tile_mask;
    game.work_mut().looked_at[1] = x / TILE;
    probe(game, hooks, first, down, 1);
    probe(game, hooks, middle, down, 2);
    probe(game, hooks, last, down, points::LAST);
}

pub fn movement_x(game: &mut Game<'_>, hooks: &impl TileDetectHooks, direction: usize) {
    reset_state(game);
    let across = EDGES[direction];
    let [first, middle, last] = along(direction);
    game.ground_mut().probes = [middle, last].map(|down| game.hero().y.wrapping_add_signed(down));
    probe(game, hooks, across, first, 1);
    probe(game, hooks, across, middle, 2);
    probe(game, hooks, across, last, points::LAST);
}

pub fn movement_vertical_slopes(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    direction: usize,
) {
    reset_state(game);
    let [first, _, last] = along(direction);
    probe(game, hooks, first, SLANT_EDGES[direction], 1);
    probe(game, hooks, last, SLANT_EDGES[direction], 2);
}

pub fn movement_horizontal_slopes(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    direction: usize,
) {
    reset_state(game);
    let [first, _, last] = along(direction);
    probe(game, hooks, SLANT_EDGES[direction], first, 1);
    probe(game, hooks, SLANT_EDGES[direction], last, 2);
}

pub fn detect_nearby(game: &mut Game<'_>, hooks: &impl TileDetectHooks) {
    const ACROSS: [i16; 2] = [0, 15];
    const DOWN: [i16; 2] = [8, 23];
    detect_box(game, hooks, ACROSS, DOWN);
}
pub fn check_mirror_bonk(game: &mut Game<'_>, hooks: &impl TileDetectHooks) {
    const ACROSS: [i16; 2] = [2, 13];
    const DOWN: [i16; 2] = [10, 21];
    detect_box(game, hooks, ACROSS, DOWN);
}

/// The corners of a box, one bit each.
mod corner {
    pub const BOTTOM_RIGHT: u16 = 1;
    pub const BOTTOM_LEFT: u16 = 2;
    pub const TOP_RIGHT: u16 = 4;
    pub const TOP_LEFT: u16 = 8;
}

fn detect_box(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    [left, right]: [i16; 2],
    [top, bottom]: [i16; 2],
) {
    reset_state(game);
    game.work_mut().looked_at[1] = game.hero().y.wrapping_add_signed(top) & game.room().tile_mask;
    probe(game, hooks, left, top, corner::TOP_LEFT);
    probe(game, hooks, left, bottom, corner::BOTTOM_LEFT);
    probe(game, hooks, right, top, corner::TOP_RIGHT);
    probe(game, hooks, right, bottom, corner::BOTTOM_RIGHT);
}

pub fn hookshot_collision(game: &mut Game<'_>, hooks: &impl TileDetectHooks, index: usize) {
    let room = game.room().number.to_le_bytes()[0];
    let lower = game.hero().layer;
    if game.ancilla(index).arr1() != 0 {
        if game.room().inner_stairs.to_le_bytes()[0] == 0 {
            at::put_low(room.wrapping_add(FLOOR_BELOW), &mut game.room_mut().number);
        }
        game.hero_mut().layer = lower ^ 1;
    }
    let x = hooks.ancilla_x(game, index);
    let y = hooks.ancilla_y(game, index);
    let direction = usize::from(game.ancilla(index).direction());
    reset_state(game);
    if game.room().collision == floors::BACK_MOVES {
        game.hero_mut().layer = 1;
        let x2 = x
            .wrapping_add(game.camera().front_x)
            .wrapping_sub(game.camera().back_x);
        let y2 = y
            .wrapping_add(game.camera().front_y)
            .wrapping_sub(game.camera().back_y);
        hookshot_single_layer(game, hooks, x2, y2, direction);
        game.hero_mut().layer = 0;
    }
    hookshot_single_layer(game, hooks, x, y, direction);
    game.hero_mut().layer = lower;
    at::put_low(room, &mut game.room_mut().number);
}

pub fn hookshot_single_layer(
    game: &mut Game<'_>,
    hooks: &impl TileDetectHooks,
    x: u16,
    y: u16,
    direction: usize,
) {
    /// Two points for each way.
    const X: [[u16; 2]; towards::COUNT] = [[0, 15], [0, 15], [0, 0], [8, 8]];
    const Y: [[u16; 2]; towards::COUNT] = [[0, 0], [7, 7], [0, 15], [0, 15]];
    let mask = game.room().tile_mask;
    for (across, (down, bit)) in X[direction]
        .into_iter()
        .zip(Y[direction].into_iter().zip(1..))
    {
        let x = x.wrapping_add(across) & mask;
        let y = y.wrapping_add(down) & mask;
        execute(game, hooks, x / TILE, y, bit);
    }
}

pub fn nudge_in_door(game: &mut Game<'_>, hooks: &impl TileDetectHooks, speed: i8) {
    /// The hero goes up or down, not across.
    const MOVES_DOWN: u8 = 2;
    const YO: [i16; towards::COUNT] = [8, 23, 16, 16];
    const XO: [i16; towards::COUNT] = [8, 8, 0, 15];
    let vertical = game.hero().moves_towards & MOVES_DOWN != 0;
    let which = if vertical {
        if (game.hero().y as u8) < HALF {
            towards::DOWN
        } else {
            towards::UP
        }
    } else if (game.hero().x as u8) < HALF {
        towards::RIGHT
    } else {
        towards::LEFT
    };
    reset_state(game);
    probe(
        game,
        hooks,
        XO[usize::from(which)],
        YO[usize::from(which)],
        1,
    );
    let first = (game.work().walls | u16::from(game.ground().ledge_up)) & points::PAIR;
    let second =
        points::either(game.ground().ledge_across | game.ground().ledge_corner) & points::PAIR;
    if first == 0 && second == 0 {
        return;
    }
    let place = game.hero_mut().place_mut(vertical);
    *place = place.wrapping_sub(speed as i16 as u16);
}

pub fn sword_swing_deep_in_door(game: &mut Game<'_>, hooks: &impl TileDetectHooks, doorway: u8) {
    /// The two points to look at, in a doorway up or down and in one at a side.
    const PLACES: [[(i16, i16); 2]; 2] = [[(8, -1), (8, 24)], [(-1, 16), (16, 16)]];
    reset_state(game);
    let [(x0, y0), (x1, y1)] = PLACES[usize::from(doorway - 1)];
    probe(game, hooks, x0, y0, 1);
    probe(game, hooks, x1, y1, 2);
}

/// Forgets what the hero stands on and touches, before it is looked up again.
pub fn reset_state(game: &mut Game<'_>) {
    game.work_mut().slopes = 0;
    game.work_mut().walls = 0;
    let ground = game.ground_mut();
    *ground = Ground {
        diagonal_side: ground.diagonal_side,
        kind: ground.kind,
        number: ground.number,
        secret: ground.secret,
        nearby: ground.nearby,
        nearby_right: ground.nearby_right,
        pushed_against: ground.pushed_against,
        probes: ground.probes,
        ..Ground::default()
    };
}

pub fn execute(game: &mut Game<'_>, hooks: &impl TileDetectHooks, x: u16, y: u16, bits: u16) {
    let indoors = game.scene().indoors != 0;
    let (mut tile, offset) = if indoors {
        const LOW: u16 = 0xff;
        game.hero_mut().forced_direction &= LOW;
        let offset = (y / TILE)
            .wrapping_mul(ROOM_TILES)
            .wrapping_add(x % ROOM_TILES);
        let offset = usize::from(offset)
            + if game.hero().layer != 0 {
                Tiles::FRONT
            } else {
                0
            };
        let tile = DungeonAttributes::read(game, TileWordIndex::new(offset));
        game.hero_mut().tile_below = tile;
        (tile, offset)
    } else {
        (overworld_tile_attribute(game, hooks, x, y), 0)
    };
    if game.hero().walks_through_walls != 0 {
        tile = 0;
    }
    execute_inner(game, tile, offset, bits, indoors);
}

pub fn execute_inner(game: &mut Game<'_>, mut tile: u8, offset: usize, bits: u16, indoors: bool) {
    /// The palace's traps have stopped, as a bit of what was done in the room.
    const TRAPS_STOPPED: u16 = 0x8000;
    /// The side of each slope, by the last two bits of its tile.
    const SIDES: [u16; 4] = [4, 0, 6, 2];
    if game.hero().walks_through_walls != 0 {
        tile = 0;
    }
    // Most have one point for each kind, and a second set for the kind next to it.
    let small = bits as u8;
    let second = points::as_second(bits);
    let small_second = second as u8;
    let is_number = matches!(
        tile,
        ground::WATER_STAIRS..=ground::STAIRS_UP
            | ground::LEDGE_UP..=ground::LEDGE_DOWN_LEFT
            | ground::WATER_STEPS..=ground::STEPS_UP
            | ground::CHEST..=ground::LAST_CHEST
            | ground::GAME_CHEST
    ) || !indoors
        && matches!(
            tile,
            ground::LEDGE_WATER | ground::CORNER_UP..=ground::LAST_CORNER
        );
    if is_number {
        game.ground_mut().number = u16::from(tile);
    }
    match tile {
        ground::WALL..=ground::SIDE | ground::STAIR_LANDING | ground::CLIFF => {
            game.work_mut().walls |= bits;
        }
        ground::CUTTABLE..=ground::LAST_CUTTABLE | ground::BRUSH | ground::LEDGE_WATER
            if indoors =>
        {
            game.work_mut().walls |= bits;
        }
        ground::BRUSH => game.ground_mut().grass |= bits,
        ground::LEDGE_WATER => game.ground_mut().deep_water |= second,
        ground::DEEP_WATER => game.ground_mut().deep_water |= bits,
        ground::SHALLOW_WATER => game.ground_mut().shallow_water |= bits,
        ground::WATER_SIDE => game.ground_mut().plain |= bits,
        ground::MOVING_FLOOR => game.ground_mut().moving_floor |= bits,
        ground::SPIKE_FLOOR => {
            if game.menu().is_blocked == 0 && game.room().progress & TRAPS_STOPPED == 0 {
                game.ground_mut().spike_floor |= small_second;
            }
        }
        ground::ICE => game.ground_mut().ice |= bits,
        ground::WET_ICE => game.ground_mut().ice |= second,
        ground::SLOPES..=ground::LAST_SLOPE => {
            game.work_mut().slopes |= bits;
            game.ground_mut().diagonal_side = SIDES[usize::from(tile) % SIDES.len()];
        }
        ground::SLANTS..ground::SLOPES_END => {
            game.ground_mut().diagonal |= bits;
            game.work_mut().slopes |= bits;
            game.ground_mut().diagonal_side = SIDES[usize::from(tile) % SIDES.len()];
        }
        ground::ENTERS_WATER => game.ground_mut().water_stairs |= bits,
        ground::WATER_STAIRS..=ground::STAIRS_UP => {
            game.ground_mut().inner_stairs |= bits;
            game.ground_mut().stairs |= small;
        }
        ground::PIT | ground::HOLES..=ground::LAST_HOLE => {
            if game.hero().on_platform == 0 {
                game.ground_mut().pit |= small;
            }
        }
        ground::STEPS | ground::LEADS_UP..ground::STRAIGHT_STAIRS_NORTH => {
            game.ground_mut().stairs |= small;
        }
        ground::FURNITURE | ground::TORCH..=ground::LAST_TORCH => {
            game.work_mut().walls |= bits;
            game.ground_mut().misc |= bits;
        }
        ground::LEDGE_UP => game.ground_mut().ledge_across |= small,
        ground::LEDGE_DOWN => game.ground_mut().ledge_across |= small_second,
        ground::LEDGE_LEFT | ground::LEDGE_RIGHT => game.ground_mut().ledge_up |= small,
        ground::LEDGE_UP_LEFT | ground::LEDGE_UP_RIGHT => {
            game.ground_mut().ledge_up |= small_second;
        }
        ground::LEDGE_DOWN_RIGHT | ground::LEDGE_DOWN_LEFT => {
            game.ground_mut().ledge_down_side |= small;
        }
        ground::WATER_STEPS..=ground::STEPS_UP => {
            game.ground_mut().inner_stairs |= second;
            game.ground_mut().stairs |= small;
        }
        ground::GRASS => game.ground_mut().grass |= bits,
        ground::CACTUS => {
            if game.menu().is_blocked == 0 && game.room().progress & TRAPS_STOPPED == 0 {
                game.ground_mut().spikes |= small;
            } else {
                game.work_mut().walls |= bits;
            }
        }
        ground::TABLET => {
            game.ground_mut().spike_floor |= small;
            game.work_mut().walls |= bits;
        }
        ground::RUBBLE | ground::DUG => {
            game.ground_mut().rubble |= bits;
            game.ground_mut().plain |= bits;
        }
        ground::WARP => game.ground_mut().grass |= second,
        ground::BUSH..=ground::LARGE_HEAVY_STONE => {
            let i = ground::LIFTABLE
                .iter()
                .filter(|&&kind| kind != u8::MAX)
                .position(|&kind| kind == tile)
                .expect("liftable tile");
            if matches!(tile, ground::BUSH | ground::DARK_BUSH) {
                game.ground_mut().breaks_when_run_into |= small_second;
            }
            game.ground_mut().readable |= bits;
            game.hero_mut().found_lift_kind = (i * 2) as u8;
            game.work_mut().walls |= bits;
            game.ground_mut().misc |= bits;
        }
        ground::ROCK_PILE => {
            game.work_mut().walls |= bits;
            game.ground_mut().breaks_when_run_into |= small_second;
        }
        ground::CHEST..=ground::LAST_CHEST => {
            /// From here on it is not a chest but a lock.
            const LOCKS: u16 = 0x8000;
            game.ground_mut().misc |= bits;
            game.work_mut().walls |= bits;
            if game.room().chest_places[usize::from(tile - ground::CHEST)] >= LOCKS {
                game.ground_mut().lock_or_grave |= small_second;
                if bits & 2 != 0 {
                    game.ground_mut().kind = u16::from(tile);
                }
            } else {
                game.ground_mut().chest |= bits;
            }
        }
        ground::RUPEES if indoors => {
            let below = TileWordIndex::new(offset + usize::from(ROOM_TILES));
            let third = points::as_second(second);
            game.ground_mut().misc |= if DungeonAttributes::read(game, below) == ground::RUPEES {
                third
            } else {
                points::as_second(third)
            };
        }
        ground::GAME_CHEST => {
            game.ground_mut().misc |= bits;
            game.ground_mut().chest |= bits;
            game.work_mut().walls |= bits;
        }
        ground::HIGH_PEG => {
            game.work_mut().walls |= bits;
            game.ground_mut().misc |= bits;
            game.ground_mut().spikes |= small_second;
        }
        ground::BELTS..=ground::LAST_BELT => {
            game.ground_mut().conveyor |=
                (ground::BELTS..tile).fold(bits, |bits, _| points::as_second(bits));
        }
        ground::MOVABLE..=ground::LAST_MOVABLE => {
            if bits & 2 != 0 {
                game.ground_mut().replaceable |= 1 << (tile & ground::WHICH);
            }
            game.work_mut().walls |= bits;
            game.ground_mut().misc |= bits;
        }
        ground::SHUT_DOORWAYS..=ground::LAST_SHUT_DOORWAY => {
            game.work_mut().walls |= second | points::as_second(second);
            game.ground_mut().door_side = door_side(tile);
        }
        ground::LEADS_OUT..=ground::LAST_LEADS_OUT => {
            game.work_mut().walls |= second;
            game.ground_mut().breaks_when_run_into |= small;
            game.ground_mut().door_side = 0;
        }
        ground::DOORWAY..ground::LEADS_OUT => {
            game.work_mut().walls |= second;
            game.ground_mut().door_side = door_side(tile);
        }
        ground::LAYER_DOORWAYS..=ground::LAST_LAYER_DOORWAY => {
            door(game, tile, bits, ground::to::LAYER, true);
        }
        ground::FAR_DOORWAYS..=ground::LAST_FAR_DOORWAY
        | ground::OTHER_FAR_DOORWAYS..=ground::LAST_OTHER_FAR_DOORWAY => {
            door(
                game,
                tile,
                bits,
                ground::to::LAYER | ground::to::PALACE,
                true,
            );
        }
        ground::PALACE_DOORWAYS..=ground::LAST_PALACE_DOORWAY => {
            let is_shut = ground::SHUT_PALACE_DOORWAYS.contains(&tile);
            door(game, tile, bits, ground::to::PALACE, is_shut);
        }
        ground::DOOR.. => {
            game.work_mut().walls |= bits;
            game.ground_mut().misc |= second;
        }
        ground::GRAVE => {
            if !indoors {
                game.ground_mut().lock_or_grave |= small;
                game.work_mut().walls |= bits;
            }
        }
        ground::CORNER_UP..ground::CORNER_DOWN => {
            if !indoors {
                game.ground_mut().ledge_corner |= small;
            }
        }
        ground::CORNER_DOWN..=ground::LAST_CORNER => {
            if !indoors {
                game.ground_mut().ledge_corner |= small_second;
            }
        }
        // All others are ground to walk on, which matters only outdoors.
        _ => {
            if !indoors {
                game.ground_mut().plain |= bits;
            }
        }
    }
}

/// Whether the doorway is at the left or right, as [`Ground::door_side`] has it.
fn door_side(tile: u8) -> u16 {
    u16::from(tile % 2 * 2)
}

fn door(game: &mut Game<'_>, tile: u8, bits: u16, flags: u8, shutter: bool) {
    let second = points::as_second(bits);
    game.room_mut().turns_around = flags;
    game.work_mut().walls |= second
        | if shutter {
            points::as_second(second)
        } else {
            0
        };
    game.ground_mut().door_side = door_side(tile);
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
        assert_eq!(game.work().slopes, 4);
        assert_eq!(game.ground().diagonal_side, 0);
        execute_inner(&mut game, 0x99, 0, 2, true);
        assert_eq!(game.room().turns_around, 3);
        assert_eq!(game.work().walls, 0x220);
        assert_eq!(game.ground().door_side, 2);
    }
    #[test]
    fn overworld_slope_attribute_inherits_map8_flip_bit() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.area_mut().mask_x = 0;
        game.area_mut().mask_y = 0;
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
        game.scene_mut().indoors = 1;
        game.tiles_mut().kinds[0] = 0x08;
        game.tiles_mut().kinds[0x1000] = 0x09;
        game.hero_mut().layer = 1;
        execute(&mut game, &hooks, 0, 0, 1);
        assert_eq!(game.hero().tile_below, 0x09);
        assert_eq!(game.ground().shallow_water, 1);

        game.scene_mut().indoors = 0;
        game.room_mut().tile_mask = 0xffff;
        game.hero_mut().x = 0x0080;
        game.hero_mut().y = 0x0080;
        nudge_in_door(&mut game, &hooks, -1);
        assert_eq!(game.hero().x, 0x0081);
    }
}
