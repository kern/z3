//! Scripted overworld scenes of the original adventure: the five dungeon
//! entrances that open on their own, and landmarks that change for good.

use crate::fields as at;
use crate::game::Game;
use crate::overworld::*;
use crate::tile_map::{OVERWORLD_MAP16, TileByteOffset};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntranceAnimation {
    PalaceOfDarkness,
    SkullWoods,
    MiseryMire,
    TurtleRock,
    GanonsTower,
}

#[must_use]
pub fn animate_entrance(game: &mut Game<'_>) -> EntranceAnimation {
    let sequence = game.get_u8(at::TRIGGER_SPECIAL_ENTRANCE);
    game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, sequence);
    game.set_u8(at::FLAG_UNK1, sequence);
    game.set_u8(at::HOLD_SCREEN_UPDATES, sequence);
    match sequence {
        1 => EntranceAnimation::PalaceOfDarkness,
        2 => EntranceAnimation::SkullWoods,
        3 => EntranceAnimation::MiseryMire,
        4 => EntranceAnimation::TurtleRock,
        5 => EntranceAnimation::GanonsTower,
        _ => panic!("invalid overworld entrance sequence {sequence}"),
    }
}

pub fn animate_entrance_palace_of_darkness(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let state = game.get_u8(at::SUBSUBMODULE_INDEX);
    if state > 4 {
        return;
    }
    let counter = game.get_u8(at::SEQUENCE_COUNTER).wrapping_add(1);
    game.set_u8(at::SEQUENCE_COUNTER, counter);
    let target = if state == 0 { 0x40 } else { 0x20 };
    if counter != target {
        return;
    }
    if state == 4 {
        entrance_play_jingle(game);
        return;
    }
    entrance_advance_and_boom(game);
    let updates: &[(u16, u16)] = match state {
        0 => {
            game.set_u8(
                at::SAVE_OW_EVENT_INFO + 0x5e,
                game.get_u8(at::SAVE_OW_EVENT_INFO + 0x5e) | 0x20,
            );
            &[
                (0x1e6, 0xe31),
                (0x2ea, 0xe30),
                (0x26a, 0xe26),
                (0x2ea, 0xe27),
            ]
        }
        1 => &[(0x26a, 0xe28), (0x2ea, 0xe29)],
        2 => &[(0x26a, 0xe2a), (0x2ea, 0xe2b), (0x36a, 0xe2c)],
        3 => &[(0x26a, 0xe2d), (0x2ea, 0xe2e), (0x36a, 0xe2f)],
        _ => return,
    };
    for &(position, value) in updates {
        draw_map16_persist(game, assets, position, value);
    }
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
}

pub fn animate_entrance_skull_woods(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let state = game.get_u8(at::SUBSUBMODULE_INDEX);
    if state > 4 {
        return;
    }
    let counter = game.get_u8(at::SEQUENCE_COUNTER).wrapping_add(1);
    game.set_u8(at::SEQUENCE_COUNTER, counter);
    let target = if state == 0 { 4 } else { 12 };
    if counter != target {
        return;
    }
    game.set_u8(at::SEQUENCE_COUNTER, 0);
    game.set_u8(at::SUBSUBMODULE_INDEX, state.wrapping_add(1));
    let updates: &[(u16, u16)] = match state {
        0 => {
            let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
            game.set_u8(
                at::SAVE_OW_EVENT_INFO + screen,
                game.get_u8(at::SAVE_OW_EVENT_INFO + screen) | 0x20,
            );
            &[(0x409 * 2, 0xe06), (0x40a * 2, 0xe06)]
        }
        1 => &[
            (0x3c8 * 2, 0xe07),
            (0x3c9 * 2, 0xe08),
            (0x3ca * 2, 0xe09),
            (0x3cb * 2, 0xe0a),
        ],
        2 => &[
            (0x388 * 2, 0xe07),
            (0x389 * 2, 0xe08),
            (0x38a * 2, 0xe09),
            (0x38b * 2, 0xe0a),
        ],
        3 => &[
            (0x2c8 * 2, 0xe11),
            (0x2cb * 2, 0xe12),
            (0x308 * 2, 0xe0d),
            (0x309 * 2, 0xe0e),
            (0x30a * 2, 0xe0f),
            (0x30b * 2, 0xe10),
            (0x349 * 2, 0xe0b),
            (0x34a * 2, 0xe0c),
        ],
        4 => &[
            (0x2c8 * 2, 0xe13),
            (0x2cb * 2, 0xe14),
            (0x308 * 2, 0xe15),
            (0x309 * 2, 0xe16),
            (0x30a * 2, 0xe17),
            (0x30b * 2, 0xe18),
            (0x349 * 2, 0xe19),
            (0x34a * 2, 0xe1a),
        ],
        _ => return,
    };
    for &(position, value) in updates {
        draw_map16_persist(game, assets, position, value);
    }
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
    game.set_u8(at::SOUND_EFFECT_2, 0x16);
    if state == 4 {
        entrance_play_jingle(game);
    }
}

pub fn animate_entrance_misery_mire(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let state = game.get_u8(at::SUBSUBMODULE_INDEX);
    if state >= 2 {
        let x = if game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
            u16::MAX
        } else {
            1
        };
        game.set_u16(at::BG1_X_OFFSET, x);
        game.set_u16(at::BG1_Y_OFFSET, 0u16.wrapping_sub(x));
    }
    if state > 5 {
        return;
    }
    let counter = game.get_u8(at::SEQUENCE_COUNTER).wrapping_add(1);
    game.set_u8(at::SEQUENCE_COUNTER, counter);
    if state == 0 {
        if counter < 32 {
            return;
        }
        let bit = counter.wrapping_sub(32);
        if bit == 207 {
            game.set_u8(at::SUBSUBMODULE_INDEX, 1);
            game.set_u8(at::SEQUENCE_COUNTER, 0);
        }
        let enabled = MISERY_MIRE_ENTRANCE_BITS[usize::from(bit >> 3)] & (0x80 >> (bit & 7)) != 0;
        game.set_u8(at::BLEND_LAYERS, u8::from(enabled));
        return;
    }
    if matches!(state, 1 | 2) {
        if counter == 16 {
            game.set_u8(at::SUBSUBMODULE_INDEX, state.wrapping_add(1));
            game.set_u8(at::SOUND_EFFECT_AMBIENT, 7);
        }
        if counter != 72 {
            return;
        }
        entrance_advance_and_boom(game);
        let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
        game.set_u8(
            at::SAVE_OW_EVENT_INFO + screen,
            game.get_u8(at::SAVE_OW_EVENT_INFO + screen) | 0x20,
        );
        draw_misery_mire_rows(game, assets, 0xe48, 0);
        return;
    }
    if state == 3 && counter == 72 {
        entrance_advance_and_boom(game);
        draw_misery_mire_rows(game, assets, 0xe54, 1);
    } else if state == 4 && counter == 80 {
        entrance_advance_and_boom(game);
        draw_misery_mire_rows(game, assets, 0xe64, 2);
    } else if state == 5 && counter == 128 {
        entrance_play_jingle(game);
        game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
    }
}

pub fn animate_entrance_turtle_rock(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut approach_fixed_color: impl FnMut(&mut Game<'_>, u8),
    mut restore_additive_palette: impl FnMut(&mut Game<'_>, u8, u8),
    mut restore_subtractive_palette: impl FnMut(&mut Game<'_>, u8, u8),
) {
    let x = if game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
        u16::MAX
    } else {
        1
    };
    game.set_u16(at::BG1_X_OFFSET, x);
    game.set_u16(at::BG1_Y_OFFSET, 0u16.wrapping_sub(x));
    let state = game.get_u8(at::SUBSUBMODULE_INDEX);
    match state {
        0..=3 => {
            if state == 0 {
                let screen = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX));
                game.set_u8(
                    at::SAVE_OW_EVENT_INFO + screen,
                    game.get_u8(at::SAVE_OW_EVENT_INFO + screen) | 0x20,
                );
                approach_fixed_color(game, 0);
            }
            game.set_u16(at::TILE_EDITS, 0x10 + u16::from(state) * 4);
            game.set_u16(at::TILE_EDITS + 2, 0xfe47);
            game.set_u16(at::TILE_EDITS + 4, 0x1e3);
            game.set_u8(at::TILE_EDITS + 6, 0xff);
            game.set_u8(at::SUBSUBMODULE_INDEX, state + 1);
            game.set_u8(at::PENDING_MAP_STRIPES, 1);
        }
        4 => {
            for index in 0..8 {
                game.set_u16(at::MAIN_PALETTE_BUFFER + (0x58 + index) * 2, 0);
                game.set_u16(at::AUX_PALETTE_BUFFER + (0x68 + index) * 2, 0);
            }
            game.set_u16(at::FRONT_SCROLL_Y, game.get_u16(at::BACK_SCROLL_Y));
            game.set_u16(at::FRONT_SCROLL_X, game.get_u16(at::BACK_SCROLL_X));
            game.set_u8(at::SUBSUBMODULE_INDEX, 5);
            game.set_u8(
                at::COLORS_CHANGED,
                game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
            );
        }
        5 => {
            entrance_draw_many_turtle_rock(game, assets);
            game.set_u8(at::BLEND_LAYERS, 1);
            game.set_u8(at::BLEND_CONTROL, 2);
            game.set_u8(at::BLEND_MODE, 0x22);
            let end = usize::from(game.get_u16(at::TILE_EDITS_LENGTH));
            let mut offset = 0usize;
            loop {
                game.set_u16(
                    at::TILE_EDITS + offset,
                    game.get_u16(at::TILE_EDITS + offset) | 0x10,
                );
                for entry in [4, 6] {
                    if game.get_u16(at::TILE_EDITS + offset + entry) == 0x8aa {
                        game.set_u16(at::TILE_EDITS + offset + entry, 0x1e3);
                    }
                }
                offset += 8;
                if offset == end {
                    break;
                }
            }
            game.set_u8(at::SEQUENCE_COUNTER, 0);
            game.set_u8(at::SUBSUBMODULE_INDEX, 6);
        }
        6 => {
            if game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
                let counter = game.get_u8(at::SEQUENCE_COUNTER);
                if counter & 7 == 0 {
                    restore_additive_palette(game, 0xb0, 0xc0);
                    restore_subtractive_palette(game, 0xd0, 0xe0);
                    game.set_u8(
                        at::COLORS_CHANGED,
                        game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
                    );
                    game.set_u8(at::SOUND_EFFECT_2, 2);
                }
                let counter = counter.wrapping_sub(1);
                game.set_u8(at::SEQUENCE_COUNTER, counter);
                if counter == 0 {
                    game.set_u8(at::SEQUENCE_COUNTER, 0x30);
                    game.set_u8(at::SUBSUBMODULE_INDEX, 7);
                }
            }
        }
        7 => {
            let counter = game.get_u8(at::SEQUENCE_COUNTER);
            if game.get_u8(at::FRAME_COUNTER) & 1 == 0 && counter & 7 == 0 {
                game.set_u8(at::SOUND_EFFECT_2, 2);
            }
            let counter = counter.wrapping_sub(1);
            game.set_u8(at::SEQUENCE_COUNTER, counter);
            if counter == 0 {
                entrance_draw_many_turtle_rock(game, assets);
                game.set_u8(at::BLEND_LAYERS, 0);
                game.set_u8(at::BLEND_CONTROL, 0x82);
                game.set_u8(at::BLEND_MODE, 0x20);
                game.set_u8(at::SUBSUBMODULE_INDEX, 8);
                game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
            }
        }
        8 => entrance_play_jingle(game),
        _ => {}
    }
}

pub fn entrance_draw_many_turtle_rock(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let mut value = 0xe78;
    for row in [0x99e, 0xa1e, 0xa9e, 0xb1e] {
        for column in 0..4 {
            draw_map16_persist(game, assets, row + column * 2, value);
            value += 1;
        }
    }
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
    game.set_u8(at::HOLD_SCREEN_UPDATES, 1);
}

pub fn animate_entrance_ganons_tower(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut entrance_flash: impl FnMut(&mut Game<'_>),
) {
    let state = game.get_u8(at::SUBSUBMODULE_INDEX);
    match state {
        0 | 1 => {
            let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
            game.set_u8(
                at::SAVE_OW_EVENT_INFO + screen,
                game.get_u8(at::SAVE_OW_EVENT_INFO + screen) | 0x20,
            );
            entrance_flash(game);
        }
        2 => {
            entrance_flash(game);
            if game.get_u8(at::BLEND_LAYERS) == 0 {
                game.set_u8(at::BLEND_LAYERS, 1);
                let counter = game.get_u8(at::SEQUENCE_COUNTER).wrapping_add(1);
                game.set_u8(at::SEQUENCE_COUNTER, counter);
                if counter == 3 {
                    game.set_u8(at::SEQUENCE_COUNTER, 0);
                    game.set_u8(at::SOUND_EFFECT_AMBIENT, 7);
                } else {
                    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                }
            }
        }
        3..=11 => {
            let threshold = [48u8, 48, 52, 32, 32, 32, 32, 32, 32][usize::from(state - 3)];
            let counter = game.get_u8(at::SEQUENCE_COUNTER).wrapping_add(1);
            game.set_u8(at::SEQUENCE_COUNTER, counter);
            if counter != threshold {
                return;
            }
            if state == 11 {
                game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
            }
            entrance_advance_and_boom(game);
            let updates: &[(u16, u16)] = match state {
                3 => &[
                    (0x45e, 0xe88),
                    (0x460, 0xe89),
                    (0x4de, 0xea2),
                    (0x4e0, 0xea3),
                    (0x55e, 0xe8a),
                    (0x560, 0xe8b),
                ],
                4 => &[
                    (0x45e, 0xe8c),
                    (0x460, 0xe8d),
                    (0x4de, 0xe8e),
                    (0x4e0, 0xe8f),
                    (0x55e, 0xe90),
                    (0x560, 0xe91),
                ],
                5 => &[
                    (0x45e, 0xe92),
                    (0x460, 0xe93),
                    (0x4de, 0xe94),
                    (0x4e0, 0xe94),
                    (0x55e, 0xe95),
                    (0x560, 0xe95),
                ],
                6 => &[
                    (0x45e, 0xe96),
                    (0x460, 0xe97),
                    (0x4de, 0xe98),
                    (0x4e0, 0xe99),
                ],
                7 => &[(0x4de, 0xe9a), (0x4e0, 0xe9b)],
                8 => &[
                    (0x4de, 0xe9c),
                    (0x4e0, 0xe9d),
                    (0x55e, 0xe9e),
                    (0x560, 0xe9f),
                ],
                9 => &[(0x55e, 0xe9a), (0x560, 0xe9b)],
                10 => &[
                    (0x55e, 0xe9c),
                    (0x560, 0xe9d),
                    (0x5de, 0xea0),
                    (0x5e0, 0xea1),
                ],
                11 => &[(0x5de, 0xe9a), (0x5e0, 0xe9b)],
                _ => unreachable!(),
            };
            for &(position, value) in updates {
                draw_map16_persist(game, assets, position, value);
            }
            game.set_u8(at::PENDING_MAP_STRIPES, 1);
        }
        12 => {
            let counter = game.get_u8(at::SEQUENCE_COUNTER).wrapping_add(1);
            game.set_u8(at::SEQUENCE_COUNTER, counter);
            if counter != 72 {
                return;
            }
            entrance_play_jingle(game);
            game.set_u8(at::SEQUENCE_COUNTER, 0);
            game.set_u8(at::MUSIC_CONTROL, 13);
            game.set_u8(at::SOUND_EFFECT_AMBIENT, 9);
        }
        _ => {}
    }
}

pub fn ganon_tower_entrance_flash(
    game: &mut Game<'_>,
    mut palette_filter_blinding_white: impl FnMut(&mut Game<'_>),
) {
    if game.get_u8(at::SUBSUBMODULE_INDEX) == 0 {
        game.set_u8(at::SOUND_EFFECT_1, 0x2e);
        palette_anim_get_master_sword2(game);
    } else {
        palette_filter_blinding_white(game);
        if game.get_u16(at::DARKENING_OR_LIGHTENING_SCREEN) == 0xff {
            game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0xff);
            game.set_u8(
                at::SUBSUBMODULE_INDEX,
                game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
            );
        } else {
            palette_anim_get_master_sword3(game);
        }
    }
}

pub fn ganon_tower_entrance_func1(game: &mut Game<'_>, filter: impl FnMut(&mut Game<'_>)) {
    ganon_tower_entrance_flash(game, filter);
}

pub fn palette_anim_get_master_sword2(game: &mut Game<'_>) {
    let palette = game.bytes_at(at::AUX_PALETTE_BUFFER, 512).to_vec();
    game.bytes_at_mut(at::MAPBAK_PALETTE, 512)
        .copy_from_slice(&palette);
    for index in 0..256 {
        game.set_u16(at::AUX_PALETTE_BUFFER + index * 2, 0x7fff);
    }
    game.set_u16(
        at::MAIN_PALETTE_BUFFER + 32 * 2,
        game.get_u16(at::MAIN_PALETTE_BUFFER),
    );
    game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
    game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
    game.set_u8(
        at::SUBSUBMODULE_INDEX,
        game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn palette_anim_get_master_sword3(game: &mut Game<'_>) {
    if game.get_u16(at::DARKENING_OR_LIGHTENING_SCREEN) == 0
        && game.get_u16(at::PALETTE_FILTER_COUNTDOWN) == 31
    {
        let palette = game.bytes_at(at::MAPBAK_PALETTE, 512).to_vec();
        game.bytes_at_mut(at::AUX_PALETTE_BUFFER, 512)
            .copy_from_slice(&palette);
        game.set_u8(at::BLEND_LAYERS, 0);
    }
}

pub fn palette_anim_get_master_sword(
    game: &mut Game<'_>,
    mut palette_filter_blinding_white: impl FnMut(&mut Game<'_>),
) {
    if game.get_u8(at::SUBSUBMODULE_INDEX) == 0 {
        palette_anim_get_master_sword2(game);
        return;
    }
    palette_filter_blinding_white(game);
    if game.get_u16(at::DARKENING_OR_LIGHTENING_SCREEN) == 0xff {
        for index in 0x58..0x60 {
            game.set_u16(at::MAIN_PALETTE_BUFFER + index * 2, 0);
            game.set_u16(at::AUX_PALETTE_BUFFER + index * 2, 0);
        }
        game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
        game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
        game.set_u8(at::SUBMODULE_INDEX, 0);
    } else {
        palette_anim_get_master_sword3(game);
    }
}

pub fn overworld_func2b(
    game: &mut Game<'_>,
    palette_filter_blinding_white: impl FnMut(&mut Game<'_>),
) {
    palette_anim_get_master_sword(game, palette_filter_blinding_white);
}

pub fn overworld_weathervane_explosion() {}

pub fn alter_weathervane(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut update_map_32x32: impl FnMut(&mut Game<'_>),
) {
    game.set_u16(at::DOOR_OPEN_CLOSED_COUNTER, 0x68);
    game.set_u16(at::BIG_ROCK_STARTING_ADDRESS, 0xc3e);
    update_map_32x32(game);
    draw_map16_persist(game, assets, 0xc42, 0xe21);
    draw_map16_persist(game, assets, 0xcc2, 0xe25);
    game.set_u8(
        at::SAVE_OW_EVENT_INFO + 0x18,
        game.get_u8(at::SAVE_OW_EVENT_INFO + 0x18) | 0x20,
    );
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
}

pub fn open_gargoyles_domain(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    for (position, value) in [
        (0xd3e, 0xe1b),
        (0xd40, 0xe1c),
        (0xdbe, 0xe1d),
        (0xdc0, 0xe1e),
        (0xe3e, 0xe1f),
        (0xe40, 0xe20),
    ] {
        draw_map16_persist(game, assets, position, value);
    }
    game.set_u8(
        at::SAVE_OW_EVENT_INFO + 0x58,
        game.get_u8(at::SAVE_OW_EVENT_INFO + 0x58) | 0x20,
    );
    game.set_u8(at::SOUND_EFFECT_2, 0x1b);
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
}

pub fn create_pyramid_hole(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    for (position, value) in [
        (0x3bc, 0xe3f),
        (0x3be, 0xe40),
        (0x3c0, 0xe41),
        (0x43c, 0xe42),
        (0x43e, 0xe43),
        (0x440, 0xe44),
        (0x4bc, 0xe45),
        (0x4be, 0xe46),
        (0x4c0, 0xe47),
    ] {
        draw_map16_persist(game, assets, position, value);
    }
    game.set_u16(at::SOUND_EFFECT_AMBIENT, 0x3515);
    game.set_u8(
        at::SAVE_OW_EVENT_INFO + 0x5b,
        game.get_u8(at::SAVE_OW_EVENT_INFO + 0x5b) | 0x20,
    );
    game.set_u8(at::SOUND_EFFECT_2, 3);
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
}

pub fn overworld_animate_entrance_po_d(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    animate_entrance_palace_of_darkness(game, assets);
}

pub fn overworld_animate_entrance_skull(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    animate_entrance_skull_woods(game, assets);
}

pub fn overworld_animate_entrance_mire(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    animate_entrance_misery_mire(game, assets);
}

pub fn overworld_entrance_draw_many_tr(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    entrance_draw_many_turtle_rock(game, assets);
}

pub fn entrance_play_jingle(game: &mut Game<'_>) {
    game.set_u8(at::SOUND_EFFECT_2, 27);
    game.set_u8(at::TRIGGER_SPECIAL_ENTRANCE, 0);
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
    game.set_u8(at::FLAG_UNK1, 0);
    game.set_u16(at::BG1_X_OFFSET, 0);
    game.set_u16(at::BG1_Y_OFFSET, 0);
}

pub fn entrance_advance_and_boom(game: &mut Game<'_>) {
    game.set_u8(
        at::SUBSUBMODULE_INDEX,
        game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
    );
    game.set_u8(at::SEQUENCE_COUNTER, 0);
    game.set_u8(at::SOUND_EFFECT_1, 12);
    game.set_u8(at::SOUND_EFFECT_2, 7);
}

const MISERY_MIRE_ENTRANCE_BITS: [u8; 26] = [
    0xff, 0xf7, 0xf7, 0xfb, 0xee, 0xee, 0xee, 0xee, 0xee, 0xee, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa,
    0xaa, 0x88, 0x88, 0x88, 0x88, 0x80, 0x80, 0x80, 0x80, 0x80,
];

fn draw_misery_mire_rows(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut value: u16,
    upper_rows: usize,
) {
    const ROWS: [[u16; 4]; 4] = [
        [0x522, 0x524, 0x526, 0x528],
        [0x5a2, 0x5a4, 0x5a6, 0x5a8],
        [0x622, 0x624, 0x626, 0x628],
        [0x6a2, 0x6a4, 0x6a6, 0x6a8],
    ];
    let first = 2usize.saturating_sub(upper_rows);
    for row in &ROWS[first..] {
        for &position in row {
            draw_map16_persist(game, assets, position, value);
            value = value.wrapping_add(1);
        }
    }
    for &position in &[0x722, 0x724, 0x726, 0x728] {
        draw_map16_persist(game, assets, position, value);
        value = value.wrapping_add(1);
    }
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
}

pub fn overworld_func2f(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    const POSITION: u16 = 0x720;
    const VALUE: u16 = 0x212;
    OVERWORLD_MAP16.write_at_byte(game, TileByteOffset::new(usize::from(POSITION)), VALUE);
    memorize_map16_change(game, POSITION, VALUE);
    draw_map16(game, assets, POSITION, VALUE);
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
    game.set_u8(at::SUBMODULE_INDEX, 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use z3_mapping::OriginalPlace;

    struct Assets {
        areas: [u16; 129],
        positions: [u16; 129],
        entrance_ids: [u8; 129],
        signs: [u16; 2],
        backgrounds: [u8; 2],
        graphics: [u8; 256],
        palettes: [u8; 256],
        sprite_offsets: Vec<u16>,
        sprites: Vec<u8>,
        map16: Vec<u16>,
        attributes: Vec<u8>,
        enemy_damage: Vec<u8>,
        music_sets: Vec<u8>,
        music_sets2: Vec<u8>,
        fall_areas: [u16; 19],
        fall_positions: [u16; 19],
        fall_entrances: [u8; 19],
        whirlpools: Vec<u16>,
        map32: [Vec<u8>; 4],
        hibytes: Vec<Vec<u8>>,
        lobytes: Vec<Vec<u8>>,
        map_is_small: [u8; 256],
        secrets: Vec<u8>,
        secret_offsets: [u16; 128],
        aux_themes: [u8; 256],
        special_top: [u16; 128],
        special_bottom: [u16; 128],
        special_left: [u16; 128],
        special_right: [u16; 128],
        special_targets: [[i16; 128]; 4],
        special_left_edge: [u16; 64],
        special_direction: [u8; 128],
        special_sprite_gfx: [u8; 128],
        special_aux_gfx: [u8; 128],
        special_bg_palette: [u8; 128],
        special_sprite_palette: [u8; 128],
    }

    fn assets() -> Assets {
        Assets {
            areas: [0; 129],
            positions: [0; 129],
            entrance_ids: [0; 129],
            signs: [0x1234, 0xabcd],
            backgrounds: [7, 9],
            graphics: core::array::from_fn(|i| i as u8),
            palettes: core::array::from_fn(|i| (255 - i) as u8),
            sprite_offsets: vec![0; 432],
            sprites: (0..=255).collect(),
            map16: vec![0; 16],
            attributes: vec![0; 512],
            enemy_damage: vec![0; 0x800],
            music_sets: (0..256).map(|i| i as u8).collect(),
            music_sets2: (0..96).map(|i| 255 - i as u8).collect(),
            fall_areas: [0; 19],
            fall_positions: [0; 19],
            fall_entrances: [0; 19],
            whirlpools: Vec::new(),
            map32: core::array::from_fn(|_| Vec::new()),
            hibytes: Vec::new(),
            lobytes: Vec::new(),
            map_is_small: [0; 256],
            secrets: vec![0xff, 0xff],
            secret_offsets: [0; 128],
            aux_themes: [0; 256],
            special_top: [0; 128],
            special_bottom: [0; 128],
            special_left: [0; 128],
            special_right: [0; 128],
            special_targets: [[0; 128]; 4],
            special_left_edge: [0; 64],
            special_direction: [0; 128],
            special_sprite_gfx: [0; 128],
            special_aux_gfx: [0; 128],
            special_bg_palette: [0; 128],
            special_sprite_palette: [0; 128],
        }
    }

    impl OverworldAssets for Assets {
        fn entrance_areas(&self) -> &[u16] {
            &self.areas
        }
        fn entrance_positions(&self) -> &[u16] {
            &self.positions
        }
        fn entrance_ids(&self) -> &[u8] {
            &self.entrance_ids
        }
        fn sign_text(&self) -> &[u16] {
            &self.signs
        }
        fn background_palettes(&self) -> &[u8] {
            &self.backgrounds
        }
        fn sprite_graphics(&self) -> &[u8] {
            &self.graphics
        }
        fn sprite_palettes(&self) -> &[u8] {
            &self.palettes
        }
        fn sprite_offsets(&self) -> &[u16] {
            &self.sprite_offsets
        }
        fn sprites(&self) -> &[u8] {
            &self.sprites
        }
        fn map16_to_map8(&self) -> &[u16] {
            &self.map16
        }
        fn map8_tile_attributes(&self) -> &[u8] {
            &self.attributes
        }
        fn enemy_damage_data(&self) -> &[u8] {
            &self.enemy_damage
        }
        fn overworld_music_sets(&self) -> &[u8] {
            &self.music_sets
        }
        fn overworld_music_sets2(&self) -> &[u8] {
            &self.music_sets2
        }
        fn fall_hole_areas(&self) -> &[u16] {
            &self.fall_areas
        }
        fn fall_hole_positions(&self) -> &[u16] {
            &self.fall_positions
        }
        fn fall_hole_entrances(&self) -> &[u8] {
            &self.fall_entrances
        }
        fn whirlpool_areas(&self) -> &[u16] {
            &self.whirlpools
        }
        fn map32_to_map16(&self) -> [&[u8]; 4] {
            [
                &self.map32[0],
                &self.map32[1],
                &self.map32[2],
                &self.map32[3],
            ]
        }
        fn overworld_hibytes(&self, screen: usize) -> &[u8] {
            &self.hibytes[screen]
        }
        fn overworld_lobytes(&self, screen: usize) -> &[u8] {
            &self.lobytes[screen]
        }
        fn overworld_map_is_small(&self) -> &[u8] {
            &self.map_is_small
        }
        fn overworld_secrets(&self) -> &[u8] {
            &self.secrets
        }
        fn overworld_secret_offsets(&self) -> &[u16] {
            &self.secret_offsets
        }
        fn overworld_aux_tile_themes(&self) -> &[u8] {
            &self.aux_themes
        }
        fn special_exit_top(&self) -> &[u16] {
            &self.special_top
        }
        fn special_exit_bottom(&self) -> &[u16] {
            &self.special_bottom
        }
        fn special_exit_left(&self) -> &[u16] {
            &self.special_left
        }
        fn special_exit_right(&self) -> &[u16] {
            &self.special_right
        }
        fn special_exit_up_target(&self) -> &[i16] {
            &self.special_targets[0]
        }
        fn special_exit_down_target(&self) -> &[i16] {
            &self.special_targets[1]
        }
        fn special_exit_left_target(&self) -> &[i16] {
            &self.special_targets[2]
        }
        fn special_exit_right_target(&self) -> &[i16] {
            &self.special_targets[3]
        }
        fn special_exit_left_edge(&self) -> &[u16] {
            &self.special_left_edge
        }
        fn special_exit_direction(&self) -> &[u8] {
            &self.special_direction
        }
        fn special_exit_sprite_gfx(&self) -> &[u8] {
            &self.special_sprite_gfx
        }
        fn special_exit_aux_gfx(&self) -> &[u8] {
            &self.special_aux_gfx
        }
        fn special_exit_bg_palette(&self) -> &[u8] {
            &self.special_bg_palette
        }
        fn special_exit_sprite_palette(&self) -> &[u8] {
            &self.special_sprite_palette
        }
    }

    #[test]
    fn turtle_rock_entrance_initial_packet_and_shake_match_c() {
        let data = assets();
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::OVERWORLD_SCREEN_INDEX, 7);
        game.set_u8(at::FRAME_COUNTER, 1);
        let mut fixed_color = None;
        animate_entrance_turtle_rock(
            &mut game,
            &data,
            |_, value| fixed_color = Some(value),
            |_, _, _| panic!("unexpected additive restore"),
            |_, _, _| panic!("unexpected subtractive restore"),
        );
        assert_eq!(fixed_color, Some(0));
        assert_eq!(game.get_u8(at::SAVE_OW_EVENT_INFO + 7), 0x20);
        assert_eq!(game.get_u16(at::BG1_X_OFFSET), 0xffff);
        assert_eq!(game.get_u16(at::BG1_Y_OFFSET), 1);
        assert_eq!(game.get_u16(at::TILE_EDITS), 0x10);
        assert_eq!(game.get_u16(at::TILE_EDITS + 0x2), 0xfe47);
        assert_eq!(game.get_u16(at::TILE_EDITS + 0x4), 0x1e3);
        assert_eq!(game.get_u8(at::TILE_EDITS + 0x6), 0xff);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
        assert_eq!(game.get_u8(at::PENDING_MAP_STRIPES), 1);
    }

    #[test]
    fn ganon_tower_terminal_jingle_resets_entrance_state() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let data = assets();
        game.set_u8(at::SUBSUBMODULE_INDEX, 12);
        game.set_u8(at::SEQUENCE_COUNTER, 71);
        game.set_u8(at::TRIGGER_SPECIAL_ENTRANCE, 5);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 5);
        game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 5);
        game.set_u8(at::FLAG_UNK1, 5);
        game.set_u16(at::BG1_X_OFFSET, 0x1234);
        animate_entrance_ganons_tower(&mut game, &data, |_| panic!());
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 0);
        assert_eq!(game.get_u8(at::SEQUENCE_COUNTER), 0);
        assert_eq!(game.get_u8(at::TRIGGER_SPECIAL_ENTRANCE), 0);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 0);
        assert_eq!(game.get_u16(at::BG1_X_OFFSET), 0);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_2), 27);
        assert_eq!(game.get_u8(at::MUSIC_CONTROL), 13);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_AMBIENT), 9);
    }

    #[test]
    fn master_sword_palette_animation_preserves_backup_and_terminal_clear() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        for index in 0..256 {
            game.set_u16(at::AUX_PALETTE_BUFFER + index * 2, index as u16 ^ 0x4210);
        }
        game.set_u16(at::MAIN_PALETTE_BUFFER, 0x1234);
        game.set_u16(at::MAIN_PALETTE_BUFFER + 64, 0xabcd);
        palette_anim_get_master_sword2(&mut game);
        assert_eq!(game.get_u16(at::MAPBAK_PALETTE + 17 * 2), 17 ^ 0x4210);
        assert_eq!(game.get_u16(at::AUX_PALETTE_BUFFER + 17 * 2), 0x7fff);
        assert_eq!(game.get_u16(at::MAIN_PALETTE_BUFFER + 64), 0x1234);
        assert_eq!(game.get_u16(at::DARKENING_OR_LIGHTENING_SCREEN), 2);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);

        game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
        game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 31);
        game.set_u8(at::BLEND_LAYERS, 0xa5);
        palette_anim_get_master_sword3(&mut game);
        assert_eq!(game.get_u16(at::AUX_PALETTE_BUFFER + 17 * 2), 17 ^ 0x4210);
        assert_eq!(game.get_u8(at::BLEND_LAYERS), 0);

        game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 1);
        game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0x1234);
        game.set_u8(at::SUBMODULE_INDEX, 9);
        palette_anim_get_master_sword(&mut game, |state| {
            state.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 0xff);
        });
        assert_eq!(game.get_u16(at::PALETTE_FILTER_COUNTDOWN), 0);
        assert_eq!(game.get_u16(at::DARKENING_OR_LIGHTENING_SCREEN), 0);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 0);
        for index in 0x58..0x60 {
            assert_eq!(game.get_u16(at::MAIN_PALETTE_BUFFER + index * 2), 0);
            assert_eq!(game.get_u16(at::AUX_PALETTE_BUFFER + index * 2), 0);
        }
    }

    #[test]
    fn entrance_dispatch_sets_all_three_immobilization_mirrors() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        for (sequence, expected) in [
            EntranceAnimation::PalaceOfDarkness,
            EntranceAnimation::SkullWoods,
            EntranceAnimation::MiseryMire,
            EntranceAnimation::TurtleRock,
            EntranceAnimation::GanonsTower,
        ]
        .into_iter()
        .enumerate()
        {
            game.set_u8(at::TRIGGER_SPECIAL_ENTRANCE, sequence as u8 + 1);
            assert_eq!(animate_entrance(&mut game), expected);
            assert_eq!(
                game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED),
                sequence as u8 + 1
            );
            assert_eq!(game.get_u8(at::FLAG_UNK1), sequence as u8 + 1);
            assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), sequence as u8 + 1);
        }
    }

    #[test]
    fn palace_of_darkness_entrance_first_stage_matches_tiles_and_event() {
        let mut data = assets();
        data.map16.resize(0x4000, 0);
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::SEQUENCE_COUNTER, 0x3f);
        animate_entrance_palace_of_darkness(&mut game, &data);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
        assert_eq!(game.get_u8(at::SEQUENCE_COUNTER), 0);
        assert_eq!(game.get_u8(at::SAVE_OW_EVENT_INFO + 0x5e), 0x20);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x1e6), 0xe31);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x2ea), 0xe27);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x26a), 0xe26);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_1), 12);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_2), 7);
        assert_eq!(game.get_u8(at::PENDING_MAP_STRIPES), 1);
    }

    #[test]
    fn pyramid_hole_tile_update_memorizes_draws_and_requests_upload() {
        let mut data = assets();
        data.map16.resize((0x212 + 1) * 4, 0);
        data.map16[0x212 * 4..0x212 * 4 + 4].copy_from_slice(&[0x1111, 0x2222, 0x3333, 0x4444]);
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::SUBMODULE_INDEX, 47);
        overworld_func2f(&mut game, &data);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x720), 0x212);
        assert_eq!(game.get_u16(at::Field::original(0xf800)), 0x720);
        assert_eq!(game.get_u16(at::Field::original(0xfa00)), 0x212);
        assert_eq!(game.get_u16(at::Field::original(0x4ac)), 2);
        assert_eq!(game.get_u16(at::TILE_EDITS_LENGTH), 16);
        assert_eq!(game.get_u8(at::PENDING_MAP_STRIPES), 1);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 0);
    }
}
