//! What is hidden under bushes, rocks and bombed walls.

use super::*;

pub fn bomb_tiles_32x32(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    x: u16,
    y: u16,
    mut spawn_smashed_terrain: impl FnMut(&mut Game<'_>, u8, u16, u16),
) {
    let x = x.wrapping_sub(23) & !7;
    let mut y = y.wrapping_sub(20) & !7;
    for _ in 0..3 {
        let mut tile_x = x;
        for _ in 0..3 {
            bomb_tile(game, assets, tile_x, y, &mut spawn_smashed_terrain);
            tile_x = tile_x.wrapping_add(16);
        }
        y = y.wrapping_add(16);
    }
    game.area_mut().special_x = x;
    game.area_mut().special_y = y;
}

pub fn bomb_tile(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    x: u16,
    y: u16,
    mut spawn_smashed_terrain: impl FnMut(&mut Game<'_>, u8, u16, u16),
) {
    let vertical = y.wrapping_sub(game.area().base_y) & game.area().mask_y;
    let horizontal = (x >> 3).wrapping_sub(game.area().base_x) & game.area().mask_x;
    let position = vertical.wrapping_shl(3).wrapping_add(horizontal);
    if !game.quest().bomb_follower(game.companion().kind) {
        let map16 = OVERWORLD_MAP16
            .read_at_byte(game, TileByteOffset::new(usize::from(position)).aligned());
        let replacement = match map16 {
            0x36 => Some((2, 0xdc7)),
            0x72a => Some((4, 0xdc8)),
            0x37e => Some((3, 0xdc5)),
            _ => None,
        };
        if let Some((kind, default_tile)) = replacement {
            let secret = reveal_secret(game, assets, position);
            let value = if secret != 0 { secret } else { default_tile };
            OVERWORLD_MAP16.write_at_byte(
                game,
                TileByteOffset::new(usize::from(position)).aligned(),
                value,
            );
            memorize_map16_change(game, position, value);
            draw_map16(game, assets, position, value);
            spawn_smashed_terrain(game, kind, x & !7, y & !7);
            game.display_mut().pending_map_stripes = 1;
            return;
        }
    }
    if reveal_secret(game, assets, position) == 0xdb4 {
        OVERWORLD_MAP16.write_at_byte(
            game,
            TileByteOffset::new(usize::from(position)).aligned(),
            0xdb4,
        );
        memorize_map16_change(game, position, 0xdb4);
        draw_map16(game, assets, position, 0xdb4);
        OVERWORLD_MAP16.write_at_byte(
            game,
            TileByteOffset::new(usize::from(position & !1) + 2),
            0xdb5,
        );
        memorize_map16_change(game, position, 0xdb5);
        draw_map16(game, assets, position.wrapping_add(2), 0xdb5);
        game.display_mut().pending_map_stripes = 1;
        let screen = usize::from(game.area().number);
        game.history_mut().screens[screen] |= History::WALL_BOMBED;
    }
}

#[must_use]
pub fn lift_small_overworld_object(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    map16: u16,
    position: u16,
    mut replacement: u16,
    point: Point16U,
) -> u8 {
    let secret = reveal_secret(game, assets, position);
    if secret != 0 {
        replacement = secret;
    }
    OVERWORLD_MAP16.write_at_byte(
        game,
        TileByteOffset::new(usize::from(position)).aligned(),
        replacement,
    );
    memorize_map16_change(game, position, replacement);
    draw_map16(game, assets, position, replacement);
    game.display_mut().pending_map_stripes = 1;
    let quadrant = usize::from(point.x & 8 != 0) * 2 + usize::from(point.y & 8 != 0);
    block_kind(game, assets, map16, quadrant)
}

#[must_use]
pub fn smash_rock_pile_from_lift(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    map16: u16,
    position: u16,
    piece: usize,
    mut point: Point16U,
    mut update_map_32x32: impl FnMut(&mut Game<'_>),
) -> u8 {
    let tile_deltas = [0i16, -1, -64, -65];
    let y_deltas = [0i16, 0, -64, -64];
    let x_deltas = [0i16, -1, 0, -1];
    let base = (position >> 1).wrapping_add_signed(tile_deltas[piece]);
    let base = base.wrapping_mul(2);
    game.area_mut().changed_place = base;
    game.room_mut().door_counter = 40;
    game.work_mut().first = point.y;
    game.work_mut().second = point.x;
    let secret = reveal_secret(game, assets, base);
    point.y = game.work().first;
    point.x = game.work().second;
    if secret == 0xffff {
        let screen = usize::from(game.area().number);
        game.history_mut().change(screen);
        game.sounds_mut().effect_b = 27;
        game.room_mut().door_counter = 80;
    }
    point.x = point.x.wrapping_add_signed(x_deltas[piece] * 2);
    point.y = point.y.wrapping_add_signed(y_deltas[piece] * 2);
    update_map_32x32(game);
    let quadrant = usize::from(point.x & 8 != 0) * 2 + usize::from(point.y & 8 != 0);
    block_kind(game, assets, map16, quadrant)
}

#[must_use]
pub fn smash_rock_pile(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    down_one_tile: bool,
    mut update_map_32x32: impl FnMut(&mut Game<'_>),
) -> Option<u8> {
    let saved_y = game.hero().y;
    if down_one_tile {
        game.hero_mut().y = saved_y.wrapping_add(8);
    }
    let (position, point) = get_link_map16_coords(game);
    game.hero_mut().y = saved_y;
    let map16 =
        OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)).aligned());
    if (0x226..=0x229).contains(&map16) {
        Some(smash_rock_pile_from_lift(
            game,
            assets,
            map16,
            position,
            usize::from(map16 - 0x226),
            point,
            &mut update_map_32x32,
        ))
    } else if map16 == 0x36 {
        Some(lift_small_overworld_object(
            game, assets, map16, position, 0xdc7, point,
        ))
    } else {
        None
    }
}

#[must_use]
pub fn handle_liftable_tiles(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut update_map_32x32: impl FnMut(&mut Game<'_>),
) -> u8 {
    let (position, point) = get_link_map16_coords(game);
    let map16 =
        OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)).aligned());
    let rock_piece = match map16 {
        0x36d | 0x23b => Some(0),
        0x36e | 0x23c => Some(1),
        0x374 | 0x23d => Some(2),
        0x375 | 0x23e => Some(3),
        _ => None,
    };
    if let Some(piece) = rock_piece {
        return smash_rock_pile_from_lift(
            game,
            assets,
            map16,
            position,
            piece,
            point,
            &mut update_map_32x32,
        );
    }
    let replacement = match map16 {
        0x36 => Some(0xdc7),
        0x72a => Some(0xdc8),
        0x20f | 0x239 => Some(0xdca),
        0x101 => Some(0xdc6),
        _ => None,
    };
    if let Some(replacement) = replacement {
        return lift_small_overworld_object(game, assets, map16, position, replacement, point);
    }
    let quadrant = usize::from(point.x & 8 != 0) * 2 + usize::from(point.y & 8 != 0);
    block_kind(game, assets, map16, quadrant)
}

#[must_use]
pub fn reveal_secret(game: &mut Game<'_>, assets: &impl OverworldAssets, position: u16) -> u16 {
    at::put_low(0, &mut game.ground_mut().secret);
    if let Some(secret) = game.memory().land_secret(position) {
        at::put_low(secret, &mut game.ground_mut().secret);
        adjust_secret_for_powder(game);
        return 0;
    }
    let screen = usize::from(game.area().number);
    if screen >= 0x80 {
        adjust_secret_for_powder(game);
        return 0;
    }
    let secrets = assets.overworld_secrets();
    let mut offset = usize::from(assets.overworld_secret_offsets()[screen]);
    let data = loop {
        let encoded = u16::from_le_bytes([secrets[offset], secrets[offset + 1]]);
        if encoded == 0xffff {
            adjust_secret_for_powder(game);
            return 0;
        }
        if encoded & 0x7fff == position {
            break secrets[offset + 2];
        }
        offset += 3;
    };
    if data != 0 && data < 0x80 {
        at::put_low(
            game.ground().secret.to_le_bytes()[0] | data,
            &mut game.ground_mut().secret,
        );
    }
    if data < 0x80 {
        adjust_secret_for_powder(game);
        return 0;
    }
    at::put_low(0xff, &mut game.ground_mut().secret);
    if data != 0x84 && game.history().screens[screen] & History::WALL_BOMBED == 0 {
        if game.quest().secret_needs_bomb_follower(screen)
            && !game.quest().bomb_follower(game.companion().kind)
        {
            adjust_secret_for_powder(game);
            return 0;
        }
        game.sounds_mut().effect_b = 0x1b;
    } else if data == 0x82 && game.settings().features & 0x1000 != 0 {
        game.sounds_mut().effect_b = 0x1b;
    }
    adjust_secret_for_powder(game);
    [0xdcc, 0x212, 0xffff, 0xdb4][usize::from((data & 0x0f) >> 1)]
}

pub fn adjust_secret_for_powder(game: &mut Game<'_>) {
    if game.hero().item_in_hand & 0x40 != 0 {
        game.ground_mut().secret = 4;
    }
}

pub fn recover_mirror_bonk_changed_tiles(game: &mut Game<'_>) {
    let count = usize::from(game.room().remembered_tiles_end >> 1);
    for index in 0..count {
        let (position, value) = game.lists().change(index);
        let position = TileByteOffset::new(usize::from(position));
        OVERWORLD_MAP16.write_at_byte(game, position, value);
    }
}

pub fn mirror_bonk_recover_changed_tiles(game: &mut Game<'_>) {
    recover_mirror_bonk_changed_tiles(game);
}
