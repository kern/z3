//! Draws the edge of a land that comes into view.

use super::*;

pub fn create_initial_new_screen_map_to_scroll(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut trigger_map_load_stripe: impl FnMut(&mut Game<'_>, MapStripeAxis, u8),
) -> bool {
    let screen = usize::from(game.area().number.to_le_bytes()[0]);
    let small = assets.overworld_map_is_small()[screen] != 0;
    let direction = game.area().scrolls_towards.to_le_bytes()[0];
    match (small, direction) {
        (false, 8) => {
            game.strip_mut().source = game.strip().source.wrapping_add(0x380);
            game.strip_mut().position = 31;
            trigger_map_load_stripe(game, MapStripeAxis::Y, 7);
        }
        (false, 4) => {
            let position = game.strip().source & 0x7f;
            game.strip_mut().source = position.wrapping_add(0x780);
            game.strip_mut().position = 7;
            trigger_map_load_stripe(game, MapStripeAxis::Y, 8);
            game.strip_mut().position = game.strip().position.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0xb80);
        }
        (false, 2) => {
            game.strip_mut().source = game.strip().source.wrapping_add(14);
            game.strip_mut().target = 31;
            trigger_map_load_stripe(game, MapStripeAxis::X, 7);
        }
        (false, 1) => {
            game.strip_mut().source = game.strip().source.wrapping_sub(0x60).wrapping_add(0x1e);
            game.strip_mut().target = 7;
            trigger_map_load_stripe(game, MapStripeAxis::X, 8);
            game.strip_mut().target = game.strip().target.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0x2e);
        }
        (true, 8) => {
            game.room_mut().barriers = game.strip().source.wrapping_sub(0x700);
            game.strip_mut().other_target = game.strip().target;
            game.strip_mut().other_position = 10;
            game.strip_mut().source = 0x1390;
            game.strip_mut().target = 0;
            game.strip_mut().position = 31;
            trigger_map_load_stripe(game, MapStripeAxis::Y, 7);
        }
        (true, 4) => {
            game.room_mut().barriers = u16::from(game.strip().source.to_le_bytes()[0]);
            game.strip_mut().other_target = game.strip().target;
            game.strip_mut().other_position = 24;
            game.strip_mut().source = 0x790;
            game.strip_mut().target = 0;
            game.strip_mut().position = 7;
            trigger_map_load_stripe(game, MapStripeAxis::Y, 8);
            game.strip_mut().position = game.strip().position.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0xb80);
        }
        (true, 2) => {
            game.room_mut().barriers = game.strip().source.wrapping_sub(0x20);
            game.strip_mut().other_target = 8;
            game.strip_mut().other_position = game.strip().position;
            game.strip_mut().source = 0x44e;
            game.strip_mut().position = 0;
            game.strip_mut().target = 31;
            trigger_map_load_stripe(game, MapStripeAxis::X, 7);
        }
        (true, 1) => {
            game.room_mut().barriers = game.strip().source.wrapping_sub(0x60);
            game.strip_mut().other_target = 0x18;
            game.strip_mut().other_position = game.strip().position;
            game.strip_mut().source = 0x41e;
            game.strip_mut().position = 0;
            game.strip_mut().target = 7;
            trigger_map_load_stripe(game, MapStripeAxis::X, 8);
            game.strip_mut().target = game.strip().target.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0x2e);
        }
        _ => {
            game.scene_mut().step = 0;
            return false;
        }
    }
    true
}

pub fn buffer_and_build_map16_stripes_x(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut destination: usize,
) -> usize {
    let table_index = usize::from((game.area().scrolls_towards.to_le_bytes()[0] >> 1) & 1);
    let mut position = game
        .strip()
        .source
        .wrapping_sub(OVERWORLD_DRAW_STRIP[table_index]);
    let mut buffer_index = usize::from(game.strip().position);
    for _ in 0..32 {
        let tile = if position >= 0x2000 {
            0
        } else {
            OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)).aligned())
        };
        game.set_u16(at::DUNG_REPLACEMENT_TILE_STATE + buffer_index * 2, tile);
        buffer_index = (buffer_index + 1) & 0x1f;
        position = position.wrapping_add(128);
    }
    let mut offset = game.strip().target;
    let mut tilemap_address = 0u16;
    if offset >= 0x10 {
        offset &= 0x0f;
        tilemap_address = 0x400;
    }
    tilemap_address = tilemap_address.wrapping_add(offset * 2);
    let mut row_buffer = at::DUNG_REPLACEMENT_TILE_STATE;
    for _ in 0..2 {
        game.edits_mut()
            .set_strip_word(destination, tilemap_address);
        game.edits_mut()
            .set_strip_word(destination + 33 * 2, tilemap_address.wrapping_add(1));
        destination += 2;
        for _ in 0..16 {
            let tile = usize::from(game.get_u16(row_buffer));
            row_buffer += 2;
            let map8 = &assets.map16_to_map8()[tile * 4..][..4];
            game.edits_mut().set_strip_word(destination, map8[0]);
            game.edits_mut()
                .set_strip_word(destination + 33 * 2, map8[1]);
            game.edits_mut().set_strip_word(destination + 2, map8[2]);
            game.edits_mut()
                .set_strip_word(destination + 34 * 2, map8[3]);
            destination += 4;
        }
        destination += 33 * 2;
        tilemap_address = tilemap_address.wrapping_add(0x800);
    }
    destination
}

pub fn buffer_and_build_map16_stripes_y(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut destination: usize,
) -> usize {
    let table_index = 1 + usize::from((game.area().scrolls_towards.to_le_bytes()[0] >> 2) & 1);
    let mut position = game
        .strip()
        .source
        .wrapping_sub(OVERWORLD_DRAW_STRIP[table_index]);
    let mut buffer_index = usize::from(game.strip().target);
    for _ in 0..32 {
        let tile = if position >= 0x2000 {
            0
        } else {
            OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)).aligned())
        };
        game.set_u16(at::DUNG_REPLACEMENT_TILE_STATE + buffer_index * 2, tile);
        position = position.wrapping_add(2);
        buffer_index = (buffer_index + 1) & 0x1f;
    }
    let mut offset = game.strip().position;
    let mut tilemap_address = 0u16;
    if offset >= 0x10 {
        offset &= 0x0f;
        tilemap_address = 0x800;
    }
    tilemap_address = tilemap_address.wrapping_add(offset * 64);
    let mut row_buffer = at::DUNG_REPLACEMENT_TILE_STATE;
    for _ in 0..2 {
        game.edits_mut()
            .set_strip_word(destination, tilemap_address);
        destination += 2;
        for _ in 0..16 {
            let tile = usize::from(game.get_u16(row_buffer));
            row_buffer += 2;
            let map8 = &assets.map16_to_map8()[tile * 4..][..4];
            game.edits_mut().set_strip_word(destination, map8[0]);
            game.edits_mut()
                .set_strip_word(destination + 32 * 2, map8[2]);
            game.edits_mut().set_strip_word(destination + 2, map8[1]);
            game.edits_mut()
                .set_strip_word(destination + 33 * 2, map8[3]);
            destination += 4;
        }
        destination += 32 * 2;
        tilemap_address = tilemap_address.wrapping_add(0x400);
    }
    destination
}

pub(super) fn build_full_stripe_during_transition(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut destination: usize,
    direction: u8,
) -> usize {
    match direction {
        8 => {
            game.edits_mut().set_strip_word(destination, 0x80);
            destination = buffer_and_build_map16_stripes_y(game, assets, destination + 2);
            game.strip_mut().source = game.strip().source.wrapping_sub(0x80);
            game.strip_mut().position = game.strip().position.wrapping_sub(1) & 0x1f;
        }
        4 => {
            game.edits_mut().set_strip_word(destination, 0x80);
            destination = buffer_and_build_map16_stripes_y(game, assets, destination + 2);
            game.strip_mut().source = game.strip().source.wrapping_add(0x80);
            game.strip_mut().position = game.strip().position.wrapping_add(1) & 0x1f;
        }
        2 => {
            game.edits_mut().set_strip_word(destination, 0x8040);
            destination = buffer_and_build_map16_stripes_x(game, assets, destination + 2);
            game.strip_mut().source = game.strip().source.wrapping_sub(2);
            game.strip_mut().target = game.strip().target.wrapping_sub(1) & 0x1f;
        }
        1 => {
            game.edits_mut().set_strip_word(destination, 0x8040);
            destination = buffer_and_build_map16_stripes_x(game, assets, destination + 2);
            game.strip_mut().source = game.strip().source.wrapping_add(2);
            game.strip_mut().target = game.strip().target.wrapping_add(1) & 0x1f;
        }
        _ => {}
    }
    destination
}

pub fn transition_scroll_and_load_map(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let direction = game.area().scrolls_towards.to_le_bytes()[0];
    let destination = if matches!(direction, 1 | 2 | 4 | 8) {
        build_full_stripe_during_transition(game, assets, 0, direction)
    } else {
        game.scene_mut().step = 0;
        0
    };
    game.edits_mut().set_strip_word(destination, 0xffff);
    game.edits_mut().set_strip_word(destination + 2, 0xffff);
    if destination != 0 {
        game.display_mut().pending_picture_job = 3;
    }
}

pub fn trigger_and_finish_map_load_stripe(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    axis: MapStripeAxis,
    count: u8,
) {
    let (direction, header) = match axis {
        MapStripeAxis::X => (2, 0x8040),
        MapStripeAxis::Y => (8, 0x80),
    };
    at::put_low(direction, &mut game.area_mut().scrolls_towards);
    game.display_mut().pending_picture_job = 3;
    game.edits_mut().set_strip_word(0, header);
    let mut destination = 2;
    for _ in 0..count {
        match axis {
            MapStripeAxis::X => {
                destination = buffer_and_build_map16_stripes_x(game, assets, destination);
                game.strip_mut().source = game.strip().source.wrapping_sub(2);
                game.strip_mut().target = game.strip().target.wrapping_sub(1) & 0x1f;
            }
            MapStripeAxis::Y => {
                destination = buffer_and_build_map16_stripes_y(game, assets, destination);
                game.strip_mut().source = game.strip().source.wrapping_sub(0x80);
                game.strip_mut().position = game.strip().position.wrapping_sub(1) & 0x1f;
            }
        }
    }
    game.edits_mut().set_strip_word(destination, 0xffff);
}

pub(super) fn check_for_newly_loaded_map_area(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut destination: usize,
    direction: u8,
) -> usize {
    let source = game.strip().source;
    let blocked = match direction {
        8 => source.wrapping_sub(0x80) & 0x8000 != 0,
        4 => source >= 0x1800,
        2 => source & 0x7f == 0,
        1 => source & 0x7f >= 0x60,
        _ => true,
    };
    if blocked {
        return destination;
    }
    let screen = usize::from(game.area().number);
    if assets.overworld_map_is_small()[screen] == 0 {
        let header = if matches!(direction, 1 | 2) {
            0x8040
        } else {
            0x80
        };
        game.edits_mut().set_strip_word(destination, header);
        destination = if matches!(direction, 1 | 2) {
            buffer_and_build_map16_stripes_x(game, assets, destination + 2)
        } else {
            buffer_and_build_map16_stripes_y(game, assets, destination + 2)
        };
    }
    match direction {
        8 => {
            game.strip_mut().source = source.wrapping_sub(0x80);
            game.strip_mut().position = game.strip().position.wrapping_sub(1) & 0x1f;
        }
        4 => {
            game.strip_mut().source = source.wrapping_add(0x80);
            game.strip_mut().position = game.strip().position.wrapping_add(1) & 0x1f;
        }
        2 => {
            game.strip_mut().source = source.wrapping_sub(2);
            game.strip_mut().target = game.strip().target.wrapping_sub(1) & 0x1f;
        }
        1 => {
            game.strip_mut().source = source.wrapping_add(2);
            game.strip_mut().target = game.strip().target.wrapping_add(1) & 0x1f;
        }
        _ => {}
    }
    destination
}

pub fn build_full_stripe_during_transition_north(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    build_full_stripe_during_transition(game, assets, destination, 8)
}
pub fn build_full_stripe_during_transition_south(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    build_full_stripe_during_transition(game, assets, destination, 4)
}
pub fn build_full_stripe_during_transition_west(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    build_full_stripe_during_transition(game, assets, destination, 2)
}
pub fn build_full_stripe_during_transition_east(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    build_full_stripe_during_transition(game, assets, destination, 1)
}

pub fn check_for_newly_loaded_map_areas_north(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    check_for_newly_loaded_map_area(game, assets, destination, 8)
}
pub fn check_for_newly_loaded_map_areas_south(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    check_for_newly_loaded_map_area(game, assets, destination, 4)
}
pub fn check_for_newly_loaded_map_areas_west(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    check_for_newly_loaded_map_area(game, assets, destination, 2)
}
pub fn check_for_newly_loaded_map_areas_east(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
) -> usize {
    check_for_newly_loaded_map_area(game, assets, destination, 1)
}

pub(super) fn create_initial_screen_view(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    small: bool,
    direction: u8,
) {
    at::put_low(direction, &mut game.area_mut().scrolls_towards);
    match (small, direction) {
        (false, 8) => {
            game.strip_mut().source = game.strip().source.wrapping_add(0x380);
            game.strip_mut().position = 31;
            trigger_and_finish_map_load_stripe_y(game, assets, 7);
        }
        (false, 4) => {
            game.strip_mut().source = (game.strip().source & 0x7f).wrapping_add(0x780);
            game.strip_mut().position = 7;
            trigger_and_finish_map_load_stripe_y(game, assets, 8);
            game.strip_mut().position = game.strip().position.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0xb80);
        }
        (false, 2) => {
            game.strip_mut().source = game.strip().source.wrapping_add(14);
            game.strip_mut().target = 31;
            trigger_and_finish_map_load_stripe_x(game, assets, 7);
        }
        (false, 1) => {
            game.strip_mut().source = game.strip().source.wrapping_sub(0x60).wrapping_add(0x1e);
            game.strip_mut().target = 7;
            trigger_and_finish_map_load_stripe_x(game, assets, 8);
            game.strip_mut().target = game.strip().target.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0x2e);
        }
        (true, 8) => {
            game.room_mut().barriers = game.strip().source.wrapping_sub(0x700);
            game.strip_mut().other_target = game.strip().target;
            game.strip_mut().other_position = 10;
            game.strip_mut().source = 0x1390;
            game.strip_mut().target = 0;
            game.strip_mut().position = 31;
            trigger_and_finish_map_load_stripe_y(game, assets, 7);
        }
        (true, 4) => {
            game.room_mut().barriers = u16::from(game.strip().source.to_le_bytes()[0]);
            game.strip_mut().other_target = game.strip().target;
            game.strip_mut().other_position = 24;
            game.strip_mut().source = 0x790;
            game.strip_mut().target = 0;
            game.strip_mut().position = 7;
            trigger_and_finish_map_load_stripe_y(game, assets, 8);
            game.strip_mut().position = game.strip().position.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0xb80);
        }
        (true, 2) => {
            game.room_mut().barriers = game.strip().source.wrapping_sub(0x20);
            game.strip_mut().other_target = 8;
            game.strip_mut().other_position = game.strip().position;
            game.strip_mut().source = 0x44e;
            game.strip_mut().position = 0;
            game.strip_mut().target = 31;
            trigger_and_finish_map_load_stripe_x(game, assets, 7);
        }
        (true, 1) => {
            game.room_mut().barriers = game.strip().source.wrapping_sub(0x60);
            game.strip_mut().other_target = 0x18;
            game.strip_mut().other_position = game.strip().position;
            game.strip_mut().source = 0x41e;
            game.strip_mut().position = 0;
            game.strip_mut().target = 7;
            trigger_and_finish_map_load_stripe_x(game, assets, 8);
            game.strip_mut().target = game.strip().target.wrapping_add(9) & 0x1f;
            game.strip_mut().source = game.strip().source.wrapping_sub(0x2e);
        }
        _ => unreachable!("the C callers pass one of the four direction bits"),
    }
}

pub fn create_initial_ow_screen_view_big_north(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    create_initial_screen_view(game, assets, false, 8);
}
pub fn create_initial_ow_screen_view_big_south(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    create_initial_screen_view(game, assets, false, 4);
}
pub fn create_initial_ow_screen_view_big_west(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    create_initial_screen_view(game, assets, false, 2);
}
pub fn create_initial_ow_screen_view_big_east(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    create_initial_screen_view(game, assets, false, 1);
}
pub fn create_initial_ow_screen_view_small_north(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    create_initial_screen_view(game, assets, true, 8);
}
pub fn create_initial_ow_screen_view_small_south(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    create_initial_screen_view(game, assets, true, 4);
}
pub fn create_initial_ow_screen_view_small_west(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    create_initial_screen_view(game, assets, true, 2);
}
pub fn create_initial_ow_screen_view_small_east(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    create_initial_screen_view(game, assets, true, 1);
}

pub fn trigger_and_finish_map_load_stripe_x(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    count: u8,
) {
    trigger_and_finish_map_load_stripe(game, assets, MapStripeAxis::X, count);
}
pub fn trigger_and_finish_map_load_stripe_y(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    count: u8,
) {
    trigger_and_finish_map_load_stripe(game, assets, MapStripeAxis::Y, count);
}
