//! Unpacks the map of a land and draws it.

use super::*;

/// Expands the custom bank-02 map stream used by the overworld data.
///
/// The return value is the number of bytes written, exactly like the C helper.
/// Back-references are copied one byte at a time so overlapping runs retain
/// their original LZ-style behavior.
pub fn decompress_bank02(destination: &mut [u8], source: &[u8]) -> usize {
    let mut src = 0usize;
    let mut dst = 0usize;
    loop {
        let mut command = source[src];
        src += 1;
        if command == 0xff {
            return dst;
        }
        let length;
        if command & 0xe0 != 0xe0 {
            length = usize::from(command & 0x1f) + 1;
            command &= 0xe0;
        } else {
            length = usize::from(source[src]) + (usize::from(command & 3) << 8) + 1;
            src += 1;
            command = command.wrapping_shl(3) & 0xe0;
        }

        match command {
            0x00 => {
                destination[dst..dst + length].copy_from_slice(&source[src..src + length]);
                src += length;
                dst += length;
            }
            command if command & 0x80 != 0 => {
                let mut offset = usize::from(source[src]) << 8 | usize::from(source[src + 1]);
                src += 2;
                for _ in 0..length {
                    destination[dst] = destination[offset];
                    dst += 1;
                    offset += 1;
                }
            }
            command if command & 0x40 == 0 => {
                let value = source[src];
                src += 1;
                destination[dst..dst + length].fill(value);
                dst += length;
            }
            command if command & 0x20 == 0 => {
                let low = source[src];
                let high = source[src + 1];
                src += 2;
                for index in 0..length {
                    destination[dst + index] = if index & 1 == 0 { low } else { high };
                }
                dst += length;
            }
            _ => {
                let mut value = source[src];
                src += 1;
                for output in &mut destination[dst..dst + length] {
                    *output = value;
                    value = value.wrapping_add(1);
                }
                dst += length;
            }
        }
    }
}

/// Decodes one map32 cell into its four map16 quadrants in memory.
///
/// `destination` is the number of the upper left one.
/// The four lookup tables are assets 34 through 37 from `assets.h`.
pub fn parse_map32_definition(
    game: &mut Game<'_>,
    map32_to_map16: [&[u8]; 4],
    destination: usize,
    input: u16,
) {
    let aligned = input & !7;
    if aligned != game.picture_store().unpacked_word(DECODED_GROUP) {
        game.picture_store_mut()
            .set_unpacked_word(DECODED_GROUP, aligned);
        game.picture_store_mut()
            .set_unpacked_word(DECODED_GROUP + 2, aligned >> 1);
        let asset_offset = usize::from((aligned >> 1) + (aligned >> 2));
        for (quarter, table) in map32_to_map16.into_iter().enumerate() {
            let packed = &table[asset_offset..asset_offset + 6];
            let blocks = [
                [packed[0], packed[4] >> 4],
                [packed[1], packed[4] & 0x0f],
                [packed[2], packed[5] >> 4],
                [packed[3], packed[5] & 0x0f],
            ];
            let decoded = &mut game.picture_store_mut().unpacked[DECODED + quarter * 16..][..8];
            decoded.copy_from_slice(blocks.as_flattened());
        }
    }
    let index = usize::from(input & 7);
    for (quarter, offset) in [(0, 0), (2, 64), (1, 1), (3, 65)] {
        let block = game
            .picture_store()
            .unpacked_word(DECODED + quarter * 16 + index);
        game.tiles_mut().words[destination + offset] = block;
    }
}

pub fn copy_map16_to_buffer(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    source: &[u16],
    r20: u16,
    mut r14: usize,
    mut header_address: usize,
) {
    let mut source_offset = usize::from((game.strip().source.wrapping_sub(0x410) & 0x1fff) / 2);
    let mut destination_offset = usize::from(game.strip().target);
    for _ in 0..32 {
        let value = source[source_offset];
        game.set_u16(
            at::DUNG_REPLACEMENT_TILE_STATE + destination_offset * 2,
            value,
        );
        destination_offset = (destination_offset + 1) & 0x1f;
        source_offset = (source_offset + 1) & 0xfff;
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
        game.picture_store_mut()
            .set_unpacked_word(header_address, tilemap_address | r20);
        header_address += 2;
        for _ in 0..16 {
            let map16 = usize::from(game.get_u16(row_buffer));
            row_buffer += 2;
            let map8 = &assets.map16_to_map8()[map16 * 4..][..4];
            DungeonAttributes::write_pair(game, TileWordIndex::new(r14), map8[0]);
            DungeonAttributes::write_pair(game, TileWordIndex::new(r14 + 64), map8[2]);
            DungeonAttributes::write_pair(game, TileWordIndex::new(r14 + 2), map8[1]);
            DungeonAttributes::write_pair(game, TileWordIndex::new(r14 + 66), map8[3]);
            r14 += 4;
        }
        tilemap_address = tilemap_address.wrapping_add(0x400);
        r14 += 0x40;
    }
}

pub fn map16_to_map8(game: &mut Game<'_>, assets: &impl OverworldAssets, source: &[u16], r20: u16) {
    game.strip_mut().source = game.strip().source.wrapping_add(0x1000);
    let mut r14 = 0usize;
    let mut header_address = 0;
    for _ in 0..32 {
        copy_map16_to_buffer(game, assets, source, r20, r14, header_address);
        r14 += 0x100;
        header_address += 4;
        game.strip_mut().source = game.strip().source.wrapping_sub(0x80);
        game.strip_mut().position = game.strip().position.wrapping_sub(1) & 0x1f;
    }
}

pub fn decompress_and_draw_one_quadrant(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: usize,
    screen: usize,
) {
    let mut decoded = [0u8; 4096];
    let length = decompress_bank02(&mut decoded, assets.overworld_hibytes(screen));
    game.picture_store_mut().unpacked[DECODED..][..length].copy_from_slice(&decoded[..length]);
    for (index, &value) in decoded[..256].iter().enumerate() {
        game.picture_store_mut().unpacked[index * 2 + 1] = value;
    }
    let length = decompress_bank02(&mut decoded, assets.overworld_lobytes(screen));
    game.picture_store_mut().unpacked[DECODED..][..length].copy_from_slice(&decoded[..length]);
    for (index, &value) in decoded[..256].iter().enumerate() {
        game.picture_store_mut().unpacked[index * 2] = value;
    }
    game.picture_store_mut()
        .set_unpacked_word(DECODED_GROUP, 0xffff);
    let tables = assets.map32_to_map16();
    for row in 0..16 {
        for column in 0..16 {
            let input = game
                .picture_store()
                .unpacked_word((row * 16 + column) * 2)
                .wrapping_mul(2);
            parse_map32_definition(game, tables, destination + row * 128 + column * 2, input);
        }
    }
}

pub fn decompress_and_draw_all_quadrants(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let screen = usize::from(game.area().number);
    for (destination, screen_offset) in [(0, 0), (0x20, 1), (0x800, 8), (0x820, 9)] {
        decompress_and_draw_one_quadrant(game, assets, destination, screen + screen_offset);
    }
}

pub fn load_suboverlay_map32(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let screen = usize::from(game.area().number);
    decompress_and_draw_one_quadrant(game, assets, Tiles::FRONT, screen);
}

pub fn load_overworld_overlay(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    load_suboverlay_map32(game, assets);
    let source = game.tiles().words[Tiles::FRONT..].to_vec();
    map16_to_map8(game, assets, &source, 0x1000);
    game.display_mut().hold_updates = 4;
    game.display_mut().pending_picture_job = 4;
    game.scene_mut().step = game.scene().step.wrapping_add(1);
}

pub fn handle_overlays_and_bomb_doors(
    game: &mut Game<'_>,
    mut load_event_overlay: impl FnMut(&mut Game<'_>),
) {
    let screen = game.area().number;
    if let Some((position, block)) = game.quest().map_patch(screen) {
        OVERWORLD_MAP16.write(game, TileWordIndex::new(position), block);
    }
    let screen_byte = usize::from(screen as u8);
    let event = game.history().screens[screen_byte];
    if screen_byte < 0x80 && event & History::SCREEN_CHANGED != 0 {
        load_event_overlay(game);
    }
    if event & History::WALL_BOMBED != 0 {
        let position =
            usize::from(game.quest().world_layout().bombed_entrances[usize::from(screen)]);
        OVERWORLD_MAP16.write_at_byte(game, TileByteOffset::new(position), 0xdb4);
        OVERWORLD_MAP16.write_at_byte(game, TileByteOffset::new(position + 2), 0xdb5);
    }
}

pub fn draw_quadrants_and_overlays(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    load_event_overlay: impl FnMut(&mut Game<'_>),
) {
    decompress_and_draw_all_quadrants(game, assets);
    for index in 0..64 {
        DUNGEON_BG1.write(game, TileWordIndex::new(index), 0xdc4);
    }
    let mut position = game.area().open_door;
    if !matches!(position, 0 | 0xffff) {
        let (first, second) = if position < 0x8000 {
            (0xda4, 0xda6)
        } else {
            position &= 0x1fff;
            (0xdb4, 0xdb5)
        };
        OVERWORLD_MAP16.write_at_byte(game, TileByteOffset::new(usize::from(position)), first);
        memorize_map16_change(game, position, first);
        OVERWORLD_MAP16.write_at_byte(
            game,
            TileByteOffset::new(usize::from(position.wrapping_add(2))),
            second,
        );
        memorize_map16_change(game, position.wrapping_add(2), second);
        game.area_mut().open_door = 0;
    }
    handle_overlays_and_bomb_doors(game, load_event_overlay);
}

pub fn some_tile_map_change(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    load_event_overlay: impl FnMut(&mut Game<'_>),
) {
    decompress_and_draw_all_quadrants(game, assets);
    for index in 0..64 {
        DUNGEON_BG1.write(game, TileWordIndex::new(index), 0xdc4);
    }
    handle_overlays_and_bomb_doors(game, load_event_overlay);
    game.scene_mut().step = game.scene().step.wrapping_add(1);
}

pub fn load_ambient_overlay(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    load_map_data: bool,
    mut draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    let saved_source = game.strip().source;
    let saved_destination = game.strip().target;
    let saved_var2 = game.strip().position;
    let screen = usize::from(game.area().number.to_le_bytes()[0]);
    if assets.overworld_map_is_small()[screen] != 0 {
        game.strip_mut().source = 0x390;
        game.strip_mut().position = 0x1f;
        game.strip_mut().target = 0;
    }
    if load_map_data {
        draw_quadrants_and_overlays(game);
    }
    let source = game.tiles().words[..Tiles::FRONT].to_vec();
    map16_to_map8(game, assets, &source, 0);
    game.strip_mut().position = saved_var2;
    game.strip_mut().target = saved_destination;
    game.strip_mut().source = saved_source;
    game.display_mut().pending_picture_job = 4;
    game.display_mut().hold_updates = 4;
    game.scene_mut().step = game.scene().step.wrapping_add(1);
    game.display_mut().brightness = 0;
}

pub fn load_ambient_overlay_false(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    load_ambient_overlay(game, assets, false, draw_quadrants_and_overlays);
}

pub fn load_and_build_screen(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    load_ambient_overlay(game, assets, true, draw_quadrants_and_overlays);
}

pub fn decompress_enemy_damage_subclasses(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let compressed = assets.enemy_damage_data();
    game.picture_store_mut().unpacked[..compressed.len()].copy_from_slice(compressed);
    // C reads 0x800 bytes from scratch even when the asset payload is shorter.
    // The remaining bytes retain their previous memory contents.
    for index in 0..0x800 {
        let packed = game.picture_store().unpacked[index];
        let cast = game.cast_mut();
        cast.set_damage_class(index * 2, packed >> 4);
        cast.set_damage_class(index * 2 + 1, packed & 0x0f);
    }
}

/// Apply the lasting change made to the current overworld screen, if any.
pub fn overworld_load_event_overlay(game: &mut Game<'_>) {
    let screen = game.area().number;
    let quest = game.quest();
    quest.draw_lasting_change(game.bytes_mut(), screen);
}
