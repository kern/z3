//! What the tiles of the land do, and tools that change them.

use super::*;

pub fn update_map_32x32_conditional(
    game: &mut Game<'_>,
    mut update_map_32x32: impl FnMut(&mut Game<'_>),
) {
    if game.room().door_counter & 7 != 0 {
        at::put_low(
            game.room().door_counter.to_le_bytes()[0].wrapping_add(1),
            &mut game.room_mut().door_counter,
        );
    } else {
        update_map_32x32(game);
    }
}

pub fn update_map_32x32_b(game: &mut Game<'_>, mut update_map_32x32: impl FnMut(&mut Game<'_>)) {
    update_map_32x32(game);
    at::put_low(0, &mut game.room_mut().door_counter);
}

pub fn update_map_32x32(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let first = usize::from(game.room().remembered_tiles_end >> 1);
    let tile_index = usize::from(game.room().door_counter >> 1);
    let base = game.area().changed_place;
    for (index, position_delta) in [0u16, 2, 0x80, 0x82].into_iter().enumerate() {
        let position = base.wrapping_add(position_delta);
        let value = DOOR_ANIMATION_TILES[tile_index + index];
        game.lists_mut()
            .remember_change(first + index, position, value);
        draw_map16_persist(game, assets, position, value);
    }
    let end = usize::from(game.edits().length());
    game.edits_mut().end_at(end);
    game.room_mut().remembered_tiles_end = game.room().remembered_tiles_end.wrapping_add(8);
    let step = if game.room().door_counter == 32 { 2 } else { 1 };
    game.room_mut().door_step = game.room().door_step.wrapping_add(step);
    game.display_mut().pending_map_stripes = 1;
    at::put_low(
        game.room().door_counter.to_le_bytes()[0].wrapping_add(1),
        &mut game.room_mut().door_counter,
    );
}

pub fn take_damage_from_pit(game: &mut Game<'_>) {
    game.hero_mut().hidden = 12;
    game.scene_mut().step = if game.scene().indoors != 0 { 20 } else { 42 };
    let on_land = game.memory().current_land().is_some();
    let damage = if on_land {
        game.quest().pit_damage()
    } else {
        8
    };
    game.lose_health(damage);
}

pub fn force_nonbunny_status(game: &mut Game<'_>) {
    game.hero_mut().action = 0;
    game.hero_mut().bunny_for = 0;
    game.hero_mut().wants_poof = 0;
    game.hero_mut().is_bunny = 0;
    game.hero_mut().looks_like_bunny = 0;
    if game.settings().features & 4 != 0 {
        game.hero_mut().is_running = 0;
    }
}

#[must_use]
pub fn read_tile_attribute(game: &Game<'_>, tile_attributes: &[u8], x: u16, y: u16) -> u8 {
    if let Some(kind) = game.memory().land_ground(x, y) {
        return kind;
    }
    let x_offset = x.wrapping_sub(game.area().base_x) & game.area().mask_x;
    let y_offset = y.wrapping_sub(game.area().base_y) & game.area().mask_y;
    let map_byte_offset = x_offset | y_offset.wrapping_shl(3);
    let map16 = OVERWORLD_MAP16.read_at_byte(
        game,
        TileByteOffset::new(usize::from(map_byte_offset)).aligned(),
    );
    tile_attributes[usize::from(map16)]
}

/// The tile of the present area at a place in the world. The picture store
/// only has the scenery around the camera; this knows the whole area.
/// `blocks` holds the four tiles of each block, as the content lists them.
#[must_use]
pub fn area_tile(state: &crate::game_state::GameState, blocks: &[u16], x: u16, y: u16) -> u16 {
    let word = |place| state.get_u16(place);
    let across = (x >> 3).wrapping_sub(word(at::OVERWORLD_OFFSET_BASE_X))
        & word(at::OVERWORLD_OFFSET_MASK_X);
    let down =
        y.wrapping_sub(word(at::OVERWORLD_OFFSET_BASE_Y)) & word(at::OVERWORLD_OFFSET_MASK_Y);
    let place = usize::from(across | down << 3) & !1;
    let block = usize::from(state.tiles().words[place / 2]);
    let part = usize::from(y >> 3 & 1) * 2 + usize::from(x >> 3 & 1);
    blocks.get(block * 4 + part).copied().unwrap_or(0)
}

#[must_use]
pub fn get_link_map16_coords(game: &Game<'_>) -> (u16, Point16U) {
    let direction = usize::from(game.hero().facing >> 1);
    let x = game
        .hero()
        .x
        .wrapping_add_signed(i16::from(BEST_ACTION_X[direction]))
        & !0x0f;
    let y = game
        .hero()
        .y
        .wrapping_add_signed(i16::from(BEST_ACTION_Y[direction]))
        & !0x0f;
    let vertical = y.wrapping_sub(game.area().base_y) & game.area().mask_y;
    let horizontal = (x >> 3).wrapping_sub(game.area().base_x) & game.area().mask_x;
    (
        vertical.wrapping_shl(3).wrapping_add(horizontal),
        Point16U { x, y },
    )
}

#[must_use]
pub fn get_map16_of_link_mult8<'a>(game: &Game<'_>, assets: &'a impl OverworldAssets) -> &'a [u16] {
    let x = game.hero().x.wrapping_add(8) >> 3;
    let y = game.hero().y.wrapping_add(12);
    let vertical = y.wrapping_sub(game.area().base_y) & game.area().mask_y;
    let horizontal = x.wrapping_sub(game.area().base_x) & game.area().mask_x;
    let position = vertical.wrapping_mul(8).wrapping_add(horizontal);
    let map16 = usize::from(
        OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)).aligned()),
    );
    &assets.map16_to_map8()[map16 * 4..][..4]
}

/// The kind of ground in a quarter of a block.
pub(super) fn block_kind(
    game: &Game<'_>,
    assets: &impl OverworldAssets,
    block: u16,
    quadrant: usize,
) -> u8 {
    if let Some(kind) = game.memory().land_block_kind(block) {
        return kind;
    }
    let map8 = assets.map16_to_map8()[usize::from(block) * 4 + quadrant] & 0x1ff;
    assets.map8_tile_attributes()[usize::from(map8)]
}

pub fn pick_hammer_sfx(game: &mut Game<'_>, assets: &impl OverworldAssets, map16: u16) {
    let effect = match block_kind(game, assets, map16, 0) {
        0x50..=0x51 => 26,
        0x52..=0x53 => 17,
        0x54..=0x57 => 5,
        _ => return,
    };
    game.sounds_mut().effect_a = effect;
}

/// Applies an overworld tool to the Map16 tile under `(x, y)`.
///
/// `spawn_smashed_terrain` and `add_bush_poof` are the two cross-module calls
/// made by the original routine after a bush or patch of thick grass is cut.
/// Keeping them explicit lets this state mutation remain independently
/// comparable with the compiled C implementation.
pub fn tool_and_tile_interaction(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    x: u16,
    y: u16,
    mut spawn_smashed_terrain: impl FnMut(&mut Game<'_>, u16, u16, u16),
    mut add_bush_poof: impl FnMut(&mut Game<'_>, u16, u16),
) -> u16 {
    game.area_mut().touched_tile = 0;
    game.ground_mut().number = 0;
    let position = y.wrapping_sub(game.area().base_y) & game.area().mask_y;
    let position = position
        .wrapping_mul(8)
        .wrapping_add(x.wrapping_sub(game.area().base_x) & game.area().mask_x);
    let attribute = OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)));
    let item = game.hero().item_in_hand;

    let replacement = if item & 2 != 0 {
        if attribute == 0x21b {
            game.sounds_mut().effect_a = 17;
            let quest = game.quest();
            if quest.peg_hammered(game.bytes_mut(), position) {
                update_map_32x32_b(game, |game| update_map_32x32(game, assets));
            }
            Some(0xdcb)
        } else {
            pick_hammer_sfx(game, assets, attribute);
            return attribute;
        }
    } else if item & 0x40 == 0
        && matches!(
            attribute,
            0x34 | 0x71 | 0x35 | 0x10d | 0x10f | 0xe1 | 0xe2 | 0xda | 0xf8 | 0x10e
        )
    {
        if game.hero().item_pose != 1 {
            return attribute;
        }
        if game.quest().has_buried_item(game.area().number, position) {
            game.area_mut().touched_tile = position;
        }
        Some(0xdc9)
    } else if item & 0x40 == 0 && attribute == 0x37e {
        if game.hero().item_pose == 1 {
            return attribute;
        }
        game.work_mut().looked_at[0] = x.wrapping_mul(8).wrapping_sub(8);
        game.work_mut().looked_at[1] = y.wrapping_sub(8) & !7;
        game.ground_mut().number = 3;
        Some(0xdc5)
    } else if matches!(attribute, 0x36 | 0x72a) {
        let interaction = if attribute == 0x36 { 2 } else { 4 };
        if game.hero().item_pose != 1 {
            game.work_mut().looked_at[0] = (x & !1).wrapping_mul(8);
            game.work_mut().looked_at[1] = y & !0xf;
            game.ground_mut().number = interaction;
            Some(if attribute == 0x72a { 0xdc8 } else { 0xdc7 })
        } else {
            None
        }
    } else {
        return attribute;
    };

    if let Some(mut value) = replacement {
        // The hammer-peg path in C jumps directly to memoize_getout,
        // bypassing check_secret and preserving dung_secrets_unk1.
        if item & 2 == 0 {
            let secret = reveal_secret(game, assets, position);
            if secret != 0 {
                value = secret;
            }
        }
        OVERWORLD_MAP16.write_at_byte(game, TileByteOffset::new(usize::from(position)), value);
        memorize_map16_change(game, position, value);
        draw_map16(game, assets, position, value);
        game.display_mut().pending_map_stripes = 1;
    }

    let quadrant = usize::from((y & 8) >> 2) + usize::from(x & 1);
    let result = block_kind(game, assets, attribute, quadrant);
    let interaction = game.ground().number;
    if interaction != 0 {
        let sx = game.work().looked_at[0];
        let sy = game.work().looked_at[1];
        spawn_smashed_terrain(game, interaction, sx, sy);
        add_bush_poof(game, sx, sy);
    }
    u16::from(result)
}

pub fn memorize_map16_change(game: &mut Game<'_>, position: u16, value: u16) {
    if matches!(value, 0xdc5 | 0xdc9) || game.memory().current_land().is_some() {
        return;
    }
    let end = game.room().remembered_tiles_end;
    game.lists_mut()
        .remember_change(usize::from(end >> 1), position, value);
    game.room_mut().remembered_tiles_end = end.wrapping_add(2);
}

pub fn terminate_waterfall_splashes(game: &mut Game<'_>) {
    if game
        .quest()
        .has_waterfall_entrance(game.area().number.to_le_bytes()[0])
    {
        for slot in (0..5).rev() {
            if game.ancilla(slot).kind() == 0x41 {
                game.set_ancilla_kind(slot, 0);
            }
        }
    }
}

#[must_use]
pub fn find_map16_canvas_address(address: u16) -> u16 {
    (if address & 0x3f >= 0x20 { 0x400 } else { 0 })
        + (if address & 0x0fff >= 0x800 { 0x800 } else { 0 })
        + (address & 0x1f)
        + ((address & 0x780) >> 1)
}

pub fn draw_map16(game: &mut Game<'_>, assets: &impl OverworldAssets, position: u16, value: u16) {
    let canvas_address = find_map16_canvas_address(position);
    let start = usize::from(game.edits().length());
    if game.memory().current_land().is_some() {
        // The land is drawn from its own pictures.
        game.edits_mut().end_at(start);
        return;
    }
    let source = &assets.map16_to_map8()[usize::from(value) * 4..][..4];
    let edits = game.edits_mut();
    for (row, tiles) in source.as_chunks::<2>().0.iter().enumerate() {
        let place = canvas_address.wrapping_add(row as u16 * 0x20);
        edits.set_word(start + row * 8, place.swap_bytes());
        edits.set_word(start + row * 8 + 2, 0x300);
        edits.set_word(start + row * 8 + 4, tiles[0]);
        edits.set_word(start + row * 8 + 6, tiles[1]);
    }
    edits.end_at(start + 16);
    edits.set_length((start as u16).wrapping_add(16));
}

pub fn draw_map16_persist(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    position: u16,
    value: u16,
) {
    OVERWORLD_MAP16.write_at_byte(
        game,
        TileByteOffset::new(usize::from(position)).aligned(),
        value,
    );
    draw_map16(game, assets, position, value);
}

pub fn alter_tile_hardcore(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    position: u16,
    value: u16,
) {
    draw_map16_persist(game, assets, position, value);
}
