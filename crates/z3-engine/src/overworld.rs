//! Native translation of `c/src/overworld.c`.
//!
//! This module is being brought across in source order.  The first slice keeps
//! the table lookups and graphics-property setup byte-for-byte compatible with
//! the C implementation; later slices add the transition and map builders.

use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::numbers::Amount;
use crate::quest::{Drift, Embers, Haze, Moment, Overlay, OverlayLook, Veil};
use crate::screen::LineEffect;
use crate::tile_map::{
    DUNGEON_BG1, DungeonAttributes, OVERWORLD_MAP16, TileByteOffset, TileWordIndex,
};
use z3_core::artwork::*;

#[must_use]
pub fn offset_base(game: &Game<'_>, area: usize) -> (u16, u16) {
    let layout = game.quest().world_layout();
    (layout.origin_x[area], layout.origin_y[area])
}
const VARIOUS_PACKS: [u8; 16] = [
    0x3a, 0x3b, 0x3c, 0x3d, 0x3e, 0x5b, 0x01, 0x5a, 0x42, 0x43, 0x44, 0x45, 0x3f, 0x59, 0x0b, 0x5a,
];
const SWITCH_AREA_MASK: [u16; 4] = [0xf80, 0xf80, 0x3f, 0x3f];
const SWITCH_AREA_DELTA: [i16; 4] = [2, -2, 16, -16];

const BEST_ACTION_X: [i8; 4] = [7, 7, -3, 16];
const BEST_ACTION_Y: [i8; 4] = [6, 24, 12, 12];

const DOOR_ANIMATION_TILES: [u16; 56] = [
    0xda8, 0xda9, 0xdaa, 0xdab, 0xdac, 0xdad, 0xdae, 0xdaf, 0xdb0, 0xdb1, 0xdb2, 0xdb3, 0xdb6,
    0xdb7, 0xdb8, 0xdb9, 0xdba, 0xdbb, 0xdbc, 0xdbd, 0xdcd, 0xdce, 0xdcf, 0xdd0, 0xdd3, 0xdd4,
    0xdd5, 0xdd6, 0xdd7, 0xdd8, 0xdd9, 0xdda, 0xdd1, 0xdd2, 0xdd3, 0xdd4, 0xdd1, 0xdd2, 0xdd7,
    0xdd8, 0x918, 0x919, 0x91a, 0x91b, 0xddb, 0xddc, 0xddd, 0xdde, 0xdd1, 0xdd2, 0xddb, 0xddc,
    0xe21, 0xe22, 0xe23, 0xe24,
];
const OVERWORLD_DRAW_STRIP: [u16; 3] = [0x3d0, 0x410, 0xf410];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point16U {
    pub x: u16,
    pub y: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapStripeAxis {
    X,
    Y,
}

/// Asset views used by the translated overworld helpers.
pub trait OverworldAssets {
    fn entrance_areas(&self) -> &[u16];
    fn entrance_positions(&self) -> &[u16];
    fn sign_text(&self) -> &[u16];
    fn background_palettes(&self) -> &[u8];
    fn sprite_graphics(&self) -> &[u8];
    fn sprite_palettes(&self) -> &[u8];
    fn sprite_offsets(&self) -> &[u16];
    fn sprites(&self) -> &[u8];
    fn map16_to_map8(&self) -> &[u16];
    fn map8_tile_attributes(&self) -> &[u8];
    fn enemy_damage_data(&self) -> &[u8];
    fn overworld_music_sets(&self) -> &[u8];
    fn overworld_music_sets2(&self) -> &[u8];
    fn fall_hole_areas(&self) -> &[u16];
    fn fall_hole_positions(&self) -> &[u16];
    fn fall_hole_entrances(&self) -> &[u8];
    fn whirlpool_areas(&self) -> &[u16];
    fn map32_to_map16(&self) -> [&[u8]; 4] {
        [&[], &[], &[], &[]]
    }
    fn overworld_hibytes(&self, _screen: usize) -> &[u8] {
        &[]
    }
    fn overworld_lobytes(&self, _screen: usize) -> &[u8] {
        &[]
    }
    fn overworld_map_is_small(&self) -> &[u8] {
        &[]
    }
    fn overworld_secrets(&self) -> &[u8] {
        &[]
    }
    fn overworld_secret_offsets(&self) -> &[u16] {
        &[]
    }
    fn exit_screen_indices(&self) -> &[u8] {
        &[]
    }
    fn exit_rooms(&self) -> &[u16] {
        &[]
    }
    fn exit_map16_source_offsets(&self) -> &[u16] {
        &[]
    }
    fn exit_scroll_x(&self) -> &[u16] {
        &[]
    }
    fn exit_scroll_y(&self) -> &[u16] {
        &[]
    }
    fn exit_link_x(&self) -> &[u16] {
        &[]
    }
    fn exit_link_y(&self) -> &[u16] {
        &[]
    }
    fn exit_camera_x(&self) -> &[u16] {
        &[]
    }
    fn exit_camera_y(&self) -> &[u16] {
        &[]
    }
    fn exit_normal_doors(&self) -> &[u16] {
        &[]
    }
    fn exit_fancy_doors(&self) -> &[u16] {
        &[]
    }
    fn exit_unk1(&self) -> &[i8] {
        &[]
    }
    fn exit_unk3(&self) -> &[i8] {
        &[]
    }
    fn bird_scroll_x(&self) -> &[u16] {
        &[]
    }
    fn bird_scroll_y(&self) -> &[u16] {
        &[]
    }
    fn bird_link_x(&self) -> &[u16] {
        &[]
    }
    fn bird_link_y(&self) -> &[u16] {
        &[]
    }
    fn bird_camera_x(&self) -> &[u16] {
        &[]
    }
    fn bird_camera_y(&self) -> &[u16] {
        &[]
    }
    fn bird_map16_source_offsets(&self) -> &[u16] {
        &[]
    }
    fn bird_screen_indices(&self) -> &[u16] {
        &[]
    }
    fn bird_unk1(&self) -> &[i8] {
        &[]
    }
    fn bird_unk3(&self) -> &[i8] {
        &[]
    }
    fn overworld_aux_tile_themes(&self) -> &[u8] {
        &[]
    }
    fn entrance_ids(&self) -> &[u8] {
        &[]
    }
    fn special_exit_top(&self) -> &[u16] {
        &[]
    }
    fn special_exit_bottom(&self) -> &[u16] {
        &[]
    }
    fn special_exit_left(&self) -> &[u16] {
        &[]
    }
    fn special_exit_right(&self) -> &[u16] {
        &[]
    }
    fn special_exit_up_target(&self) -> &[i16] {
        &[]
    }
    fn special_exit_down_target(&self) -> &[i16] {
        &[]
    }
    fn special_exit_left_target(&self) -> &[i16] {
        &[]
    }
    fn special_exit_right_target(&self) -> &[i16] {
        &[]
    }
    fn special_exit_left_edge(&self) -> &[u16] {
        &[]
    }
    fn special_exit_direction(&self) -> &[u8] {
        &[]
    }
    fn special_exit_sprite_gfx(&self) -> &[u8] {
        &[]
    }
    fn special_exit_aux_gfx(&self) -> &[u8] {
        &[]
    }
    fn special_exit_bg_palette(&self) -> &[u8] {
        &[]
    }
    fn special_exit_sprite_palette(&self) -> &[u8] {
        &[]
    }
}

/// Cross-translation-unit calls made while entering the overworld. The memory
/// mutations owned by `overworld.c` stay in the translated routine below;
/// graphics, HUD, sprite, follower, and palette entry points remain explicit.
pub trait PreOverworldHooks {
    fn load_from_dungeon(&mut self, game: &mut Game<'_>);
    fn load_from_special_overworld(&mut self, game: &mut Game<'_>);
    fn hud_refill_logic(&mut self, game: &mut Game<'_>);
    fn decompress_animated_tiles(&mut self, game: &mut Game<'_>, tiles: u8);
    fn initialize_tilesets(&mut self, game: &mut Game<'_>);
    fn load_screen_palette_set(&mut self, game: &mut Game<'_>);
    fn load_palettes(&mut self, game: &mut Game<'_>, background: u8, sprites: u8);
    fn set_overworld_background_color(&mut self, game: &mut Game<'_>);
    fn load_palettes_inner(&mut self, game: &mut Game<'_>);
    fn copy_special_palettes_to_cache(&mut self, game: &mut Game<'_>);
    fn initialize_follower(&mut self, game: &mut Game<'_>);
    fn decode_animated_sprite_tile(&mut self, game: &mut Game<'_>, tile: u8);
    fn reload_overworld_sprites(&mut self, game: &mut Game<'_>);
    fn initialize_mirror_portal(&mut self, game: &mut Game<'_>);
    fn reset_torch_background_and_player(&mut self, game: &mut Game<'_>);
    fn load_bunny_palettes(&mut self, game: &mut Game<'_>);
    fn load_overworld_music_if_needed(&mut self, game: &mut Game<'_>);
}

pub trait PlayerControlHooks {
    fn did_press_map(&mut self, game: &mut Game<'_>) -> bool;
    fn display_select_menu(&mut self, game: &mut Game<'_>);
    fn handle_item_switch_inputs(&mut self, game: &mut Game<'_>);
    fn animate_entrance(&mut self, game: &mut Game<'_>);
    fn link_main(&mut self, game: &mut Game<'_>);
    fn super_bomb_indicator(&mut self, game: &mut Game<'_>);
    fn load_chr_half_slot(&mut self, game: &mut Game<'_>);
    fn operate_camera_scroll(&mut self, game: &mut Game<'_>);
    fn use_entrance(&mut self, game: &mut Game<'_>);
    fn animate_dark_world_palette(&mut self, game: &mut Game<'_>);
    fn handle_transitions(&mut self, game: &mut Game<'_>);
    fn scroll_and_check_special_exit(&mut self, game: &mut Game<'_>);
}

pub trait TransitionHooks {
    fn check_edge_screen_transition(&mut self, game: &mut Game<'_>) -> bool;
    fn reset_torch_background_and_player(&mut self, game: &mut Game<'_>);
    fn is_playing_music_track(&mut self, track: u8) -> bool;
    fn load_palettes(&mut self, game: &mut Game<'_>, background: u8, sprites: u8);
    fn copy_palettes_to_cache(&mut self, game: &mut Game<'_>);
}

#[must_use]
pub fn lookup_in_ow_entrance_tab(r0: u16, r2: u16) -> bool {
    OVERWORLD_ENTRANCE_TAB0
        .iter()
        .zip(OVERWORLD_ENTRANCE_TAB1.iter())
        .rev()
        .any(|(&a, &b)| r0 == a && r2 == b)
}

/// Returns the last matching entrance, matching the C loop from index 128 to 0.
#[must_use]
pub fn lookup_in_ow_entrance_tab2(
    game: &Game<'_>,
    assets: &impl OverworldAssets,
    position: u16,
) -> Option<usize> {
    let area = game.get_u16(at::OVERWORLD_AREA_INDEX);
    let positions = assets.entrance_positions();
    let areas = assets.entrance_areas();
    let last = 128usize.min(positions.len().saturating_sub(1));
    if positions.is_empty() || areas.len() <= last {
        return None;
    }
    (0..=last)
        .rev()
        .find(|&index| positions[index] == position && areas[index] == area)
}

#[must_use]
pub fn can_enter_with_tagalong(game: &Game<'_>, entrance: i32) -> bool {
    let follower = game.get_u8(at::FOLLOWER_INDICATOR);
    game.quest().follower_may_enter(follower, entrance)
}

/// Converts the original one-hot direction mask (8, 4, 2, 1) to 3, 2, 1, 0.
#[must_use]
pub fn dir_to_enum(mut direction: u8) -> u8 {
    let mut result = 3;
    while direction & 1 == 0 {
        result -= 1;
        direction >>= 1;
    }
    result
}

pub fn reset_mosaic_down(game: &mut Game<'_>) {
    let mut level = game.get_u8(at::MOSAIC_LEVEL);
    if game.get_u16(at::PALETTE_FILTER_COUNTDOWN) & 1 != 0 {
        level = level.wrapping_sub(0x10);
        game.set_u8(at::MOSAIC_LEVEL, level);
    }
    game.set_u8(at::LAYER_MODE, 9);
    game.set_u8(at::MOSAIC, level | 7);
}

pub fn overworld_func1d() -> ! {
    panic!("Overworld_Func1D is an unreachable assertion stub in the C port")
}

pub fn overworld_func1e() -> ! {
    panic!("Overworld_Func1E is an unreachable assertion stub in the C port")
}

pub fn conditional_mosaic_control(game: &mut Game<'_>) {
    let mut level = game.get_u8(at::MOSAIC_LEVEL);
    if game.get_u16(at::PALETTE_FILTER_COUNTDOWN) & 1 != 0 {
        level = level.wrapping_add(0x10);
        game.set_u8(at::MOSAIC_LEVEL, level);
    }
    game.set_u8(at::LAYER_MODE, 9);
    game.set_u8(at::MOSAIC, level | 7);
}

pub fn reset_mosaic_always_increase(game: &mut Game<'_>) {
    let level = game.get_u8(at::MOSAIC_LEVEL).wrapping_add(0x10);
    game.set_u8(at::MOSAIC_LEVEL, level);
    game.set_u8(at::LAYER_MODE, 9);
    game.set_u8(at::MOSAIC, level | 7);
}

pub fn mosaic_transition_load_sprite_graphics(
    game: &mut Game<'_>,
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
) {
    load_new_sprite_gfx_set(game);
    game.set_u8(at::BRIGHTNESS, 0x0f);
    game.set_u8(at::RASTER_EFFECTS, 0x80);
    game.set_u8(
        at::PALETTE_FILTER_COUNTDOWN,
        game.get_u8(at::MOSAIC_TARGET_LEVEL).wrapping_sub(1),
    );
    game.set_u8(at::MOSAIC_TARGET_LEVEL, 0);
    game.set_u8(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
    game.set_u8(
        at::SUBSUBMODULE_INDEX,
        game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
    );
}

#[allow(clippy::too_many_arguments)]
pub fn start_mosaic_transition(
    game: &mut Game<'_>,
    mut conditional_mosaic_control: impl FnMut(&mut Game<'_>),
    mut is_playing_music_track: impl FnMut(u8) -> bool,
    mut reset_transition_props_and_interface: impl FnMut(&mut Game<'_>),
    mut apply_palette_filter_bounce: impl FnMut(&mut Game<'_>),
    mut decode_animated_sprite_tile: impl FnMut(&mut Game<'_>, u8),
    mut load_from_special_overworld: impl FnMut(&mut Game<'_>),
) {
    conditional_mosaic_control(game);
    match game.get_u8(at::SUBSUBMODULE_INDEX) {
        0 => {
            let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
            if !game.quest().mosaic_exit_keeps_song(screen) {
                let music = game.get_u8(at::OVERWORLD_MUSIC + usize::from(screen)) & 0x0f;
                if !is_playing_music_track(music) {
                    game.set_u8(at::MUSIC_CONTROL, 0xf1);
                }
            }
            reset_transition_props_and_interface(game);
        }
        1 => apply_palette_filter_bounce(game),
        _ => {
            game.set_u8(at::BRIGHTNESS, 0x80);
            game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
            if let Some(picture) = game.quest().screen_picture(screen) {
                decode_animated_sprite_tile(game, picture);
            }
            if game.get_u8(at::OVERWORLD_AREA_INDEX) != 0
                && game.get_u8(at::MAIN_MODULE_INDEX) != 11
            {
                game.set_u8(at::VISIBLE_LAYERS, 0x16);
                game.set_u8(at::BLEND_LAYERS, 1);
                game.set_u8(at::BLEND_CONTROL, 0x82);
                game.set_u8(at::BLEND_MODE, 0x20);
                game.set_u8(
                    at::SUBMODULE_INDEX,
                    game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
                );
                return;
            }
            if game.get_u8(at::SUBMODULE_INDEX) == 36 {
                load_from_special_overworld(game);
                let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
                if let Some(picture) = game.quest().screen_picture(screen) {
                    decode_animated_sprite_tile(game, picture);
                }
            }
            game.set_u8(
                at::SUBMODULE_INDEX,
                game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
            );
        }
    }
}

pub fn handle_rain_overlay(game: &mut Game<'_>) {
    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
    if !game.quest().rain_falls_on(game.memory(), screen) {
        return;
    }
    match game.get_u8(at::FRAME_COUNTER) {
        3 | 88 => game.set_u8(at::BLEND_MODE, 0x32),
        5 | 44 | 90 => game.set_u8(at::BLEND_MODE, 0x72),
        36 => {
            game.set_u8(at::SOUND_EFFECT_1, 54);
            game.set_u8(at::BLEND_MODE, 0x32);
        }
        _ => {}
    }
    if game.get_u8(at::FRAME_COUNTER) & 3 != 0 {
        return;
    }
    let index = game.get_u8(at::MOVE_OVERLAY_CTR).wrapping_add(1) & 3;
    game.set_u8(at::MOVE_OVERLAY_CTR, index);
    const X: [u16; 4] = [1, 0, 1, 0];
    const Y: [u16; 4] = [0, 17, 0, 17];
    game.set_u16(
        at::FRONT_SCROLL_X,
        game.get_u16(at::FRONT_SCROLL_X)
            .wrapping_add(X[usize::from(index)] << 8),
    );
    game.set_u16(
        at::FRONT_SCROLL_Y,
        game.get_u16(at::FRONT_SCROLL_Y)
            .wrapping_add(Y[usize::from(index)] << 8),
    );
}

#[allow(clippy::too_many_arguments)]
pub fn module09_overworld(
    game: &mut Game<'_>,
    mut dispatch_submodule: impl FnMut(&mut Game<'_>),
    mut sprite_main: impl FnMut(&mut Game<'_>),
    mut link_cel_main: impl FnMut(&mut Game<'_>),
    mut hud_refill_logic: impl FnMut(&mut Game<'_>),
) {
    dispatch_submodule(game);
    let bg2x = game.get_u16(at::BACK_SCROLL_X);
    let bg2y = game.get_u16(at::BACK_SCROLL_Y);
    let bg1x = game.get_u16(at::FRONT_SCROLL_X);
    let bg1y = game.get_u16(at::FRONT_SCROLL_Y);
    let x_offset = game.get_u16(at::BG1_X_OFFSET);
    let y_offset = game.get_u16(at::BG1_Y_OFFSET);
    game.set_u16(at::BACK_SCROLL_X, bg2x.wrapping_add(x_offset));
    game.set_u16(at::BACK_SCROLL_X_SHOWN, bg2x.wrapping_add(x_offset));
    game.set_u16(at::BACK_SCROLL_Y, bg2y.wrapping_add(y_offset));
    game.set_u16(at::BACK_SCROLL_Y_SHOWN, bg2y.wrapping_add(y_offset));
    game.set_u16(at::FRONT_SCROLL_X, bg1x.wrapping_add(x_offset));
    game.set_u16(at::FRONT_SCROLL_X_SHOWN, bg1x.wrapping_add(x_offset));
    game.set_u16(at::FRONT_SCROLL_Y, bg1y.wrapping_add(y_offset));
    game.set_u16(at::FRONT_SCROLL_Y_SHOWN, bg1y.wrapping_add(y_offset));
    sprite_main(game);
    game.set_u16(at::BACK_SCROLL_X, bg2x);
    game.set_u16(at::BACK_SCROLL_Y, bg2y);
    game.set_u16(at::FRONT_SCROLL_X, bg1x);
    game.set_u16(at::FRONT_SCROLL_Y, bg1y);
    link_cel_main(game);
    hud_refill_logic(game);
    handle_rain_overlay(game);
}

pub fn module09_player_control(game: &mut Game<'_>, hooks: &mut impl PlayerControlHooks) {
    let controls_blocked = game.get_u8(at::FLAG_CUSTOM_SPELL_ANIM_ACTIVE)
        | game.get_u8(at::FLAG_IS_LINK_IMMOBILIZED)
        | game.get_u8(at::FLAG_BLOCK_LINK_MENU)
        | game.get_u8(at::TRIGGER_SPECIAL_ENTRANCE);
    if controls_blocked == 0 {
        if game.get_u8(at::BUTTONS_PRESSED) & 0x10 != 0 {
            game.set_u8(at::OVERWORLD_MAP_STATE, 0);
            game.set_u8(at::SUBMODULE_INDEX, 1);
            game.set_u8(
                at::SAVED_MODULE_FOR_MENU,
                game.get_u8(at::MAIN_MODULE_INDEX),
            );
            game.set_u8(at::MAIN_MODULE_INDEX, 14);
            return;
        }
        // A land has no map of the original's kind.
        if game.memory().current_land().is_none() && hooks.did_press_map(game) {
            game.set_u8(at::OVERWORLD_MAP_STATE, 0);
            game.set_u8(at::SUBMODULE_INDEX, 7);
            game.set_u8(
                at::SAVED_MODULE_FOR_MENU,
                game.get_u8(at::MAIN_MODULE_INDEX),
            );
            game.set_u8(at::MAIN_MODULE_INDEX, 14);
            return;
        }
        if game.get_u8(at::BUTTONS_HELD) & 0x20 != 0 {
            hooks.display_select_menu(game);
            return;
        }
        hooks.handle_item_switch_inputs(game);
    }
    if game.get_u8(at::TRIGGER_SPECIAL_ENTRANCE) != 0 {
        hooks.animate_entrance(game);
    }
    hooks.link_main(game);
    if game.get_u8(at::SUPER_BOMB_INDICATOR_UNK2) != 0xff {
        hooks.super_bomb_indicator(game);
    }
    let area = (game.get_u16(at::LINK_Y_COORD) & 0x1e00) >> 5
        | (game.get_u16(at::LINK_X_COORD) & 0x1e00) >> 8;
    game.set_u16(at::CURRENT_AREA_OF_PLAYER, area);
    hooks.load_chr_half_slot(game);
    hooks.operate_camera_scroll(game);
    if game.memory().current_land().is_some() {
        return;
    }
    if game.get_u8(at::MAIN_MODULE_INDEX) != 11 {
        hooks.use_entrance(game);
        hooks.animate_dark_world_palette(game);
        hooks.handle_transitions(game);
    } else {
        hooks.scroll_and_check_special_exit(game);
    }
}

pub fn handle_transitions(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    hooks: &mut impl TransitionHooks,
) {
    if game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) != 0 {
        handle_map_scroll(game, assets);
    }
    let area = usize::from(game.get_u8(at::CURRENT_AREA_OF_PLAYER) >> 1);
    let bound = game.get_u16(at::OVERWORLD_RIGHT_BOTTOM_BOUND_FOR_SCROLL);
    let mut transition = None;
    if game.get_u8(at::LINK_Y_VEL) != 0 {
        let direction = game.get_u8(at::LINK_DIRECTION) & 12;
        let offset = game
            .get_u16(at::LINK_Y_COORD)
            .wrapping_sub(game.quest().world_layout().origin_y[area]);
        if offset < 4 {
            transition = Some((direction, 6u8, 8u8));
        } else if offset >= bound {
            transition = Some((direction, 4, 4));
        }
    }
    if game.get_u8(at::LINK_X_VEL) != 0 {
        let direction = game.get_u8(at::LINK_DIRECTION) & 3;
        let offset = game
            .get_u16(at::LINK_X_COORD)
            .wrapping_sub(game.quest().world_layout().origin_x[area]);
        if offset < 6 {
            transition = Some((direction, 2, 2));
        } else if offset >= bound.wrapping_add(4) {
            transition = Some((direction, 0, 1));
        }
    }
    let Some((direction, y, expected_direction)) = transition else {
        check_special_switch_area(game, assets);
        return;
    };
    if expected_direction != direction || hooks.check_edge_screen_transition(game) {
        check_special_switch_area(game, assets);
        return;
    }
    let transition_index = usize::from(y >> 1);
    hooks.reset_torch_background_and_player(game);
    let source = game.get_u16(at::MAP16_LOAD_SRC_OFF) & SWITCH_AREA_MASK[transition_index];
    let pushed = usize::from(
        (game
            .get_u16(at::CURRENT_AREA_OF_PLAYER)
            .wrapping_add_signed(SWITCH_AREA_DELTA[transition_index])
            >> 1)
            & 0x3f,
    );
    game.set_u16(
        at::MAP16_LOAD_SRC_OFF,
        source
            .wrapping_add(game.quest().world_layout().edge_offsets[transition_index * 64 + pushed]),
    );
    let old_screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
    if game.quest().leaving_silences_ambience(old_screen) {
        game.set_u8(at::SOUND_EFFECT_AMBIENT, 0x80);
    }
    let new_area = game.quest().world_layout().heads[pushed] | game.world_state().world;
    game.set_u8(at::OVERWORLD_SCREEN_INDEX, new_area);
    game.set_u8(at::OVERWORLD_AREA_INDEX, new_area);
    if game.world_state().world == 0 || game.hero_keeps_shape() {
        let music = game.get_u8(at::OVERWORLD_MUSIC + usize::from(new_area));
        if music & 0xf0 == 0 {
            game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
        }
        if !hooks.is_playing_music_track(music & 0x0f) {
            game.set_u8(at::MUSIC_CONTROL, 0xf1);
        }
    }
    load_gfx_and_screen_size(game, assets);
    game.set_u8(at::SUBMODULE_INDEX, 1);
    game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS, direction);
    game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, direction);
    let direction_enum = dir_to_enum(direction);
    game.set_u8(at::TRANSITION_DIRECTION, direction_enum);
    game.set_u16(at::OVERWORLD_SCREEN_TRANSITION, u16::from(direction_enum));
    game.set_u8(at::OW_ENTRANCE_VALUE, 0);
    game.set_u8(at::BIG_ROCK_STARTING_ADDRESS, 0);
    game.set_u16(at::TRANSITION_COUNTER, 0);
    if old_screen & 0x3f == 0 || new_area & 0xbf == 0 {
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        game.set_u8(at::SUBMODULE_INDEX, 13);
        game.set_u8(at::MOSAIC, 0);
        game.set_u8(at::MOSAIC_LEVEL, 0);
    } else {
        let background = assets.background_palettes()[usize::from(new_area)];
        let sprites = game.get_u8(at::OVERWORLD_SPRITE_PALETTES + usize::from(new_area));
        hooks.load_palettes(game, background, sprites);
        hooks.copy_palettes_to_cache(game);
    }
}

pub fn overworld_func1c(
    game: &mut Game<'_>,
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
    mut incremental_canvas_upload: impl FnMut(&mut Game<'_>),
    mut apply_palette_filter_bounce: impl FnMut(&mut Game<'_>),
) {
    reset_mosaic_down(game);
    match game.get_u8(at::SUBSUBMODULE_INDEX) {
        0 => mosaic_transition_load_sprite_graphics(game, &mut load_new_sprite_gfx_set),
        1 => {
            incremental_canvas_upload(game);
            apply_palette_filter_bounce(game);
        }
        _ => {
            let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
            if let Some(song) = game.quest().song_when_mist_clears(screen) {
                game.set_u8(at::MUSIC_CONTROL, song);
            }
            game.set_u8(at::SUBMODULE_INDEX, 8);
            game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        }
    }
}

pub fn overworld_func22(game: &mut Game<'_>) {
    let brightness = game.get_u8(at::BRIGHTNESS).wrapping_add(1);
    game.set_u8(at::BRIGHTNESS, brightness);
    if brightness == 15 {
        game.set_u8(at::SUBMODULE_INDEX, 0);
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    }
}

pub fn overworld_func18(
    game: &mut Game<'_>,
    mut enter_special_area: impl FnMut(&mut Game<'_>),
    mut load_overlays: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(at::LINK_MAYBE_SWIM_FASTER, 0);
    let main_module = game.get_u8(at::MAIN_MODULE_INDEX);
    let submodule = game.get_u8(at::SUBMODULE_INDEX);
    enter_special_area(game);
    load_overlays(game);
    game.set_u8(at::SUBMODULE_INDEX, submodule.wrapping_add(1));
    game.set_u8(at::MAIN_MODULE_INDEX, main_module);
}

pub fn overworld_func19(game: &mut Game<'_>, mut load_and_advance: impl FnMut(&mut Game<'_>)) {
    let main_module = game.get_u8(at::MAIN_MODULE_INDEX);
    let submodule = game.get_u8(at::SUBMODULE_INDEX);
    load_and_advance(game);
    game.set_u8(at::SUBMODULE_INDEX, submodule.wrapping_add(1));
    game.set_u8(at::MAIN_MODULE_INDEX, main_module);
}

pub fn fade_back_in_from_mosaic(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
    mut incremental_canvas_upload: impl FnMut(&mut Game<'_>),
    mut apply_palette_filter_bounce: impl FnMut(&mut Game<'_>),
    mut is_playing_music_track: impl FnMut(u8) -> bool,
) {
    reset_mosaic_down(game);
    match game.get_u8(at::SUBSUBMODULE_INDEX) {
        0 => {
            let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
            let background = assets.background_palettes()[screen];
            let sprites = game.get_u8(at::OVERWORLD_SPRITE_PALETTES + screen);
            load_palettes(game, background, sprites);
            mosaic_transition_load_sprite_graphics(game, &mut load_new_sprite_gfx_set);
        }
        1 => {
            incremental_canvas_upload(game);
            apply_palette_filter_bounce(game);
        }
        _ => {
            game.set_u8(at::LAST_MUSIC_CONTROL, game.get_u8(at::MUSIC_UNK1));
            let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
            if !game.quest().mosaic_arrival_keeps_song(screen) {
                let music = game.get_u8(at::OVERWORLD_MUSIC + usize::from(screen));
                let ambient = music >> 4;
                game.set_u8(
                    at::SOUND_EFFECT_AMBIENT,
                    if ambient != 0 { ambient } else { 5 },
                );
                if !is_playing_music_track(music & 0x0f) {
                    game.set_u8(at::MUSIC_CONTROL, music & 0x0f);
                }
            }
            game.set_u8(at::SUBMODULE_INDEX, 8);
            game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            if game.get_u8(at::MAIN_MODULE_INDEX) == 11 {
                game.set_u8(at::MAIN_MODULE_INDEX, 9);
                game.set_u8(at::SUBMODULE_INDEX, 31);
                game.set_u8(at::OW_COUNTDOWN_TRANSITION, 12);
            }
        }
    }
}

pub fn set_song_list(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let songs = game.quest().overworld_songs(game.memory());
    let (special_song, offset) = (songs.special_area, songs.set * 64);
    game.bytes_at_mut(at::OVERWORLD_MUSIC, 64)
        .copy_from_slice(&assets.overworld_music_sets()[offset..offset + 64]);
    game.bytes_at_mut(at::OVERWORLD_MUSIC + 64, 96)
        .copy_from_slice(&assets.overworld_music_sets2()[..96]);
    game.set_u8(at::OVERWORLD_MUSIC + 128, special_song);
}

pub fn load_cached_entrance_properties(game: &mut Game<'_>) {
    game.set_u16(
        at::OVERWORLD_AREA_INDEX,
        game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT),
    );
    game.set_u16(
        at::VISIBLE_LAYERS,
        game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 2),
    );
    let vertical = game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 4);
    for address in [
        at::BACK_SCROLL_Y,
        at::BACK_SCROLL_Y_SHOWN,
        at::FRONT_SCROLL_Y,
        at::FRONT_SCROLL_Y_SHOWN,
    ] {
        game.set_u16(address, vertical);
    }
    let horizontal = game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 6);
    for address in [
        at::BACK_SCROLL_X,
        at::BACK_SCROLL_X_SHOWN,
        at::FRONT_SCROLL_X,
        at::FRONT_SCROLL_X_SHOWN,
    ] {
        game.set_u16(address, horizontal);
    }
    game.set_u16(
        at::LINK_Y_COORD,
        game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 8),
    );
    game.set_u16(
        at::LINK_X_COORD,
        game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 10),
    );
    if game
        .quest()
        .exit_is_above_doorstep(game.get_u16(at::DUNGEON_ROOM_INDEX))
    {
        game.set_u16(
            at::LINK_Y_COORD,
            game.get_u16(at::LINK_Y_COORD).wrapping_sub(0x10),
        );
    }
    game.set_u16(at::LINK_DIRECTION_FACING, 2);
    if game.get_u16(at::OW_ENTRANCE_VALUE) == 0xffff {
        game.set_u16(
            at::LINK_Y_COORD,
            game.get_u16(at::LINK_Y_COORD).wrapping_add(0x20),
        );
        game.set_u16(at::LINK_DIRECTION_FACING, 0);
    }
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX,
        game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 12),
    );
    let source = game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 14);
    game.set_u16(at::MAP16_LOAD_SRC_OFF, source);
    game.set_u16(
        at::MAP16_LOAD_VAR2,
        (source.wrapping_sub(0x400) & 0xf80) >> 7,
    );
    game.set_u16(
        at::MAP16_LOAD_DST_OFF,
        (source.wrapping_sub(0x10) & 0x3e) >> 1,
    );
    let camera_y = game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 16);
    let camera_x = game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 18);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW, camera_y);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, camera_y.wrapping_sub(2));
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, camera_x);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4, camera_x.wrapping_sub(2));
    for offset in (0..8).step_by(2) {
        game.set_u16(
            at::ROOM_BOUNDS_Y + offset,
            game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 20 + offset),
        );
        game.set_u16(
            at::UP_DOWN_SCROLL_TARGET + offset,
            game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 28 + offset),
        );
        game.set_u16(
            at::OVERWORLD_UNK1 + offset,
            game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 42 + offset),
        );
    }
    game.set_u8(
        at::AUX_TILE_THEME,
        game.get_u8(at::OVERWORLD_AREA_INDEX_EXIT + 36),
    );
    game.set_u8(
        at::MAIN_TILE_THEME_INDEX,
        game.get_u8(at::OVERWORLD_AREA_INDEX_EXIT + 37),
    );
    game.set_u8(
        at::AUX_TILE_THEME_INDEX,
        game.get_u8(at::OVERWORLD_AREA_INDEX_EXIT + 38),
    );
    game.set_u8(
        at::SPRITE_GRAPHICS_INDEX,
        game.get_u8(at::OVERWORLD_AREA_INDEX_EXIT + 39),
    );
}

pub fn load_overworld_from_dungeon(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(at::PLAYER_IS_INDOORS, 0);
    game.set_u8(at::HDR_DUNGEON_DARK_WITH_LANTERN, 0);
    game.set_u16(at::OVERWORLD_FIXED_COLOR_PLUSMINUS, 0);
    game.set_u16(at::CUR_PALACE_INDEX_X2, 0xff);
    game.set_u16(at::NUM_MEMORIZED_TILES, 0);
    let room = game.get_u16(at::DUNGEON_ROOM_INDEX);
    if game.quest().remembers_its_entrance(room) {
        load_cached_entrance_properties(game);
    } else {
        let index = (0..79)
            .rev()
            .find(|&index| assets.exit_rooms()[index] == room)
            .expect("dungeon room missing from overworld exit table");
        let vertical = assets.exit_scroll_y()[index];
        for address in [
            at::FRONT_SCROLL_Y,
            at::BACK_SCROLL_Y,
            at::FRONT_SCROLL_Y_SHOWN,
            at::BACK_SCROLL_Y_SHOWN,
        ] {
            game.set_u16(address, vertical);
        }
        let horizontal = assets.exit_scroll_x()[index];
        for address in [
            at::FRONT_SCROLL_X,
            at::BACK_SCROLL_X,
            at::FRONT_SCROLL_X_SHOWN,
            at::BACK_SCROLL_X_SHOWN,
        ] {
            game.set_u16(address, horizontal);
        }
        game.set_u16(at::LINK_Y_COORD, assets.exit_link_y()[index]);
        game.set_u16(at::LINK_X_COORD, assets.exit_link_x()[index]);
        let source = assets.exit_map16_source_offsets()[index];
        game.set_u16(at::MAP16_LOAD_SRC_OFF, source);
        game.set_u16(
            at::MAP16_LOAD_VAR2,
            (source.wrapping_sub(0x400) & 0xf80) >> 7,
        );
        game.set_u16(
            at::MAP16_LOAD_DST_OFF,
            (source.wrapping_sub(0x10) & 0x3e) >> 1,
        );
        let camera_y = assets.exit_camera_y()[index];
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW, camera_y);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, camera_y.wrapping_sub(2));
        let camera_x = assets.exit_camera_x()[index];
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, camera_x);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4, camera_x.wrapping_sub(2));
        game.set_u16(at::LINK_DIRECTION_FACING, 2);
        game.set_u16(at::OW_ENTRANCE_VALUE, assets.exit_normal_doors()[index]);
        game.set_u16(
            at::BIG_ROCK_STARTING_ADDRESS,
            assets.exit_fancy_doors()[index],
        );
        let screen = u16::from(assets.exit_screen_indices()[index]);
        game.set_u16(at::OVERWORLD_AREA_INDEX, screen);
        game.set_u16(at::OVERWORLD_SCREEN_INDEX, screen);
        let unk1 = assets.exit_unk1()[index] as i16 as u16;
        let unk3 = assets.exit_unk3()[index] as i16 as u16;
        game.set_u16(at::OVERWORLD_UNK1, unk1);
        game.set_u16(at::OVERWORLD_UNK1 + 2, 0u16.wrapping_sub(unk1));
        game.set_u16(at::OVERWORLD_UNK1 + 4, unk3);
        game.set_u16(at::OVERWORLD_UNK1 + 6, 0u16.wrapping_sub(unk3));
    }
    load_new_screen_properties(game, &mut load_gfx_and_screen_size);
}

pub fn enter_special_area(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_from_dungeon: impl FnMut(&mut Game<'_>),
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut apply_special_overworld_palette: impl FnMut(&mut Game<'_>),
) {
    game.set_u16(at::NUM_MEMORIZED_TILES, 0);
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT,
        game.get_u16(at::OVERWORLD_AREA_INDEX),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 2,
        game.get_u16(at::VISIBLE_LAYERS),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 4,
        game.get_u16(at::BACK_SCROLL_Y),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 6,
        game.get_u16(at::BACK_SCROLL_X),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 8,
        game.get_u16(at::LINK_Y_COORD),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 10,
        game.get_u16(at::LINK_X_COORD),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 12,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 14,
        game.get_u16(at::MAP16_LOAD_SRC_OFF),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 16,
        game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW),
    );
    game.set_u16(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 18,
        game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4),
    );
    for offset in (0..8).step_by(2) {
        game.set_u16(
            at::OVERWORLD_AREA_INDEX_SPEXIT + 20 + offset,
            game.get_u16(at::ROOM_BOUNDS_Y + offset),
        );
        game.set_u16(
            at::OVERWORLD_AREA_INDEX_SPEXIT + 28 + offset,
            game.get_u16(at::UP_DOWN_SCROLL_TARGET + offset),
        );
        game.set_u16(
            at::OVERWORLD_AREA_INDEX_SPEXIT + 42 + offset,
            game.get_u16(at::OVERWORLD_UNK1 + offset),
        );
    }
    game.set_u8(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 36,
        game.get_u8(at::AUX_TILE_THEME),
    );
    game.set_u8(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 37,
        game.get_u8(at::MAIN_TILE_THEME_INDEX),
    );
    game.set_u8(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 38,
        game.get_u8(at::AUX_TILE_THEME_INDEX),
    );
    game.set_u8(
        at::OVERWORLD_AREA_INDEX_SPEXIT + 39,
        game.get_u8(at::SPRITE_GRAPHICS_INDEX),
    );
    load_from_dungeon(game);
    let special_room = game
        .quest()
        .special_area_room(game.get_u16(at::DUNGEON_ROOM_INDEX));
    game.set_u16(at::DUNGEON_ROOM_INDEX, special_room);
    let room_backup = game.get_u8(at::DUNGEON_ROOM_INDEX);
    let index = room_backup.wrapping_sub(0x80);
    game.set_u8(at::DUNGEON_ROOM_INDEX, index);
    let i = usize::from(index);
    game.set_u8(
        at::LINK_DIRECTION_FACING,
        assets.special_exit_direction()[i],
    );
    game.set_u8(at::GRADUAL_PICTURE_STEP, 0);
    game.set_u8(
        at::SPRITE_GRAPHICS_INDEX,
        assets.special_exit_sprite_gfx()[i],
    );
    game.set_u8(at::AUX_TILE_THEME_INDEX, assets.special_exit_aux_gfx()[i]);
    load_palettes(
        game,
        assets.special_exit_bg_palette()[i],
        assets.special_exit_sprite_palette()[i],
    );
    let area = i & 0x3f;
    game.set_u16(at::OVERWORLD_OFFSET_BASE_Y, assets.special_exit_top()[area]);
    game.set_u16(
        at::OVERWORLD_OFFSET_BASE_X,
        assets.special_exit_left_edge()[area] >> 3,
    );
    game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, 0x3f0);
    game.set_u16(at::OVERWORLD_OFFSET_MASK_X, 0x7e);
    let area = i & 0x7f;
    game.set_u16(at::ROOM_BOUNDS_Y, assets.special_exit_top()[area]);
    game.set_u16(at::ROOM_BOUNDS_Y + 2, assets.special_exit_bottom()[area]);
    game.set_u16(at::ROOM_BOUNDS_Y + 4, assets.special_exit_left()[area]);
    game.set_u16(at::ROOM_BOUNDS_Y + 6, assets.special_exit_right()[area]);
    game.set_u16(
        at::UP_DOWN_SCROLL_TARGET,
        assets.special_exit_up_target()[area] as u16,
    );
    game.set_u16(
        at::UP_DOWN_SCROLL_TARGET_END,
        assets.special_exit_down_target()[area] as u16,
    );
    game.set_u16(
        at::LEFT_RIGHT_SCROLL_TARGET,
        assets.special_exit_left_target()[area] as u16,
    );
    game.set_u16(
        at::LEFT_RIGHT_SCROLL_TARGET_END,
        assets.special_exit_right_target()[area] as u16,
    );
    game.set_u8(at::DUNGEON_ROOM_INDEX, room_backup);
    apply_special_overworld_palette(game);
}

pub fn load_overworld_from_special_overworld(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut palette_special_overworld: impl FnMut(&mut Game<'_>),
    mut reset_swimming_state: impl FnMut(&mut Game<'_>),
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
) {
    game.set_u16(at::NUM_MEMORIZED_TILES, 0);
    game.set_u16(
        at::OVERWORLD_AREA_INDEX,
        game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT),
    );
    game.set_u16(
        at::VISIBLE_LAYERS,
        game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 2),
    );
    let vertical = game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 4);
    for address in [
        at::BACK_SCROLL_Y,
        at::BACK_SCROLL_Y_SHOWN,
        at::FRONT_SCROLL_Y,
        at::FRONT_SCROLL_Y_SHOWN,
    ] {
        game.set_u16(address, vertical);
    }
    let horizontal = game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 6);
    for address in [
        at::BACK_SCROLL_X,
        at::BACK_SCROLL_X_SHOWN,
        at::FRONT_SCROLL_X,
        at::FRONT_SCROLL_X_SHOWN,
    ] {
        game.set_u16(address, horizontal);
    }
    game.set_u16(
        at::LINK_Y_COORD,
        game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 8),
    );
    game.set_u16(
        at::LINK_X_COORD,
        game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 10),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX,
        game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 12),
    );
    let source = game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 14);
    game.set_u16(at::MAP16_LOAD_SRC_OFF, source);
    game.set_u16(
        at::MAP16_LOAD_VAR2,
        (source.wrapping_sub(0x400) & 0xf80) >> 7,
    );
    game.set_u16(
        at::MAP16_LOAD_DST_OFF,
        (source.wrapping_sub(0x10) & 0x3e) >> 1,
    );
    let camera_y = game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 16);
    let camera_x = game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 18);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW, camera_y);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, camera_y.wrapping_sub(2));
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, camera_x);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4, camera_x.wrapping_sub(2));
    for offset in (0..8).step_by(2) {
        game.set_u16(
            at::ROOM_BOUNDS_Y + offset,
            game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 20 + offset),
        );
        game.set_u16(
            at::UP_DOWN_SCROLL_TARGET + offset,
            game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 28 + offset),
        );
        game.set_u16(
            at::OVERWORLD_UNK1 + offset,
            game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 42 + offset),
        );
    }
    game.set_u8(
        at::AUX_TILE_THEME,
        game.get_u8(at::OVERWORLD_AREA_INDEX_SPEXIT + 36),
    );
    game.set_u8(
        at::MAIN_TILE_THEME_INDEX,
        game.get_u8(at::OVERWORLD_AREA_INDEX_SPEXIT + 37),
    );
    game.set_u8(
        at::AUX_TILE_THEME_INDEX,
        game.get_u8(at::OVERWORLD_AREA_INDEX_SPEXIT + 38),
    );
    game.set_u8(
        at::SPRITE_GRAPHICS_INDEX,
        game.get_u8(at::OVERWORLD_AREA_INDEX_SPEXIT + 39),
    );
    let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
    let background = assets.background_palettes()[screen];
    let sprites = game.get_u8(at::OVERWORLD_SPRITE_PALETTES + screen);
    load_palettes(game, background, sprites);
    palette_special_overworld(game);
    game.set_u8(at::LINK_QUADRANT_X, 0);
    game.set_u8(at::LINK_QUADRANT_Y, 2);
    game.set_u8(at::QUADRANT_FULLSIZE_X, 2);
    game.set_u8(at::QUADRANT_FULLSIZE_Y, 2);
    game.set_u8(at::PLAYER_CEL_X_OFFSET, 0x80);
    game.set_u8(at::PLAYER_CEL_Y_OFFSET, 0x80);
    game.set_u8(at::LINK_DIRECTION_MASK_A, 0x0f);
    game.set_u8(at::LINK_DIRECTION_MASK_B, 0x0f);
    game.set_u8(at::LINK_Z_COORD, 0xff);
    game.set_u8(at::LINK_ACTUAL_VEL_Z, 0xff);
    reset_swimming_state(game);
    load_gfx_and_screen_size(game);
    game.set_u8(at::OVERWORLD_RIGHT_BOTTOM_BOUND_FOR_SCROLL, 228);
    game.set_u16(
        at::OVERWORLD_AREA_IS_BIG,
        game.get_u16(at::OVERWORLD_AREA_IS_BIG) & 0xff,
    );
}

pub fn load_new_screen_properties(
    game: &mut Game<'_>,
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
) {
    game.set_u16(at::TILEMAP_LOCATION_CALC_MASK, !7u16);
    load_gfx_and_screen_size(game);
    game.set_u8(at::OVERWORLD_RIGHT_BOTTOM_BOUND_FOR_SCROLL, 0xe4);
    game.set_u16(
        at::OVERWORLD_AREA_IS_BIG,
        game.get_u16(at::OVERWORLD_AREA_IS_BIG) & 0xff,
    );
    let big = game.get_u16(at::OVERWORLD_AREA_IS_BIG) != 0;
    let area = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x3f);
    set_camera_boundaries(game, big, area);
    game.set_u8(at::LINK_QUADRANT_X, 0);
    game.set_u8(at::LINK_QUADRANT_Y, 2);
    game.set_u8(at::QUADRANT_FULLSIZE_X, 2);
    game.set_u8(at::QUADRANT_FULLSIZE_Y, 2);
    game.set_u8(at::PLAYER_CEL_X_OFFSET, 0x80);
    game.set_u8(at::PLAYER_CEL_Y_OFFSET, 0x80);
    game.set_u8(at::LINK_DIRECTION_MASK_A, 0x0f);
    game.set_u8(at::LINK_DIRECTION_MASK_B, 0x0f);
    game.set_u8(at::LINK_Z_COORD, 0xff);
    game.set_u8(at::LINK_ACTUAL_VEL_Z, 0xff);
}

pub fn load_gfx_and_screen_size(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
    game.set_u8(at::GRADUAL_PICTURE_STEP, 0);
    game.set_u8(
        at::SPRITE_GRAPHICS_INDEX,
        game.get_u8(at::OVERWORLD_SPRITE_GFX + screen),
    );
    game.set_u8(
        at::AUX_TILE_THEME_INDEX,
        assets
            .overworld_aux_tile_themes()
            .get(screen)
            .copied()
            .unwrap_or(0),
    );
    game.set_u8(
        at::OVERWORLD_AREA_IS_BIG_BACKUP,
        game.get_u8(at::OVERWORLD_AREA_IS_BIG),
    );
    let is_small = assets.overworld_map_is_small()[screen & 0x3f] != 0;
    game.set_u8(at::OVERWORLD_AREA_IS_BIG, if is_small { 0 } else { 0x20 });
    game.set_u8(
        at::OVERWORLD_RIGHT_BOTTOM_BOUND_FOR_SCROLL + 1,
        if is_small { 1 } else { 3 },
    );
    game.set_u8(
        at::MAIN_TILE_THEME_INDEX,
        if game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
            0x21
        } else {
            0x20
        },
    );
    let pack = 6 + if game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 != 0 {
        8
    } else {
        0
    };
    game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, VARIOUS_PACKS[pack]);
    let area = screen & 0xbf;
    game.set_u16(
        at::OVERWORLD_OFFSET_BASE_Y,
        game.quest()
            .world_layout()
            .origin_y
            .get(area)
            .copied()
            .unwrap_or(0),
    );
    game.set_u16(
        at::OVERWORLD_OFFSET_BASE_X,
        game.quest()
            .world_layout()
            .origin_x
            .get(area)
            .copied()
            .unwrap_or(0)
            >> 3,
    );
    let mask = if is_small { 0x1f0 } else { 0x3f0 };
    game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, mask);
    game.set_u16(at::OVERWORLD_OFFSET_MASK_X, mask >> 3);
}

pub fn load_overlays(
    game: &mut Game<'_>,
    mut initialize_sprite_slots: impl FnMut(&mut Game<'_>),
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
    mut load_overlays_inner: impl FnMut(&mut Game<'_>),
) {
    initialize_sprite_slots(game);
    reload_overworld_sprites(game);
    game.set_u8(at::LINK_STATE_BITS, 0);
    game.set_u8(at::LINK_PICKING_THROW_STATE, 0);
    game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
    load_overlays_inner(game);
}

pub fn pre_overworld_load_overlays(
    game: &mut Game<'_>,
    mut load_overlays_inner: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
    load_overlays_inner(game);
}

pub fn load_overlays_inner(
    game: &mut Game<'_>,
    mut load_overworld_overlay: impl FnMut(&mut Game<'_>),
) {
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX_PREV,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX_PREV + 2,
        game.get_u16(at::MAP16_LOAD_SRC_OFF),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX_PREV + 4,
        game.get_u16(at::MAP16_LOAD_VAR2),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX_PREV + 6,
        game.get_u16(at::MAP16_LOAD_DST_OFF),
    );
    game.set_u8(
        at::OVERWORLD_SCREEN_INDEX_PREV + 8,
        game.get_u8(at::OVERWORLD_SCREEN_TRANSITION),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX_PREV + 10,
        game.get_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX_PREV + 12,
        game.get_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2),
    );
    game.set_u16(at::OVERLAY_INDEX, 0);
    game.set_u16(at::FRONT_SCROLL_Y_FRACTION, 0);
    game.set_u16(at::FRONT_SCROLL_X_FRACTION, 0);

    let screen = game.get_u16(at::OVERWORLD_SCREEN_INDEX);
    let room = game.get_u16(at::DUNGEON_ROOM_INDEX);
    let overlay = match game.quest().overlay(game.memory(), screen, room) {
        Overlay::Shown(overlay) => overlay,
        Overlay::Hidden { ambience } => {
            if let Some(ambience) = ambience {
                game.set_u8(at::SOUND_EFFECT_AMBIENT, ambience);
            }
            game.set_u8(at::BLEND_LAYERS, 0);
            game.set_u8(
                at::SUBMODULE_INDEX,
                game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
            );
            return;
        }
    };

    game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x390);
    game.set_u16(at::OVERLAY_INDEX, overlay);
    game.set_u16(at::OVERWORLD_SCREEN_INDEX, overlay);
    game.set_u16(at::MAP16_LOAD_VAR2, 0x1f);
    game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
    game.set_u16(at::OVERWORLD_SCREEN_TRANSITION, 0);
    game.set_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS, 0);
    game.set_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 0);
    game.set_u8(at::BLEND_CONTROL, 0x82);
    game.set_u8(at::VISIBLE_LAYERS, 0x16);
    game.set_u8(at::BLEND_LAYERS, 1);
    game.set_u8(
        at::SOUND_EFFECT_AMBIENT,
        game.get_u8(at::OVERWORLD_MUSIC + usize::from(overlay)) >> 4,
    );
    let look = game.quest().overlay_look(overlay);
    let by_mirror = matches!(game.get_u8(at::SUBMODULE_INDEX), 35 | 44);
    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX_PREV);
    if look.veil == Veil::Translucent {
        game.set_u8(at::BLEND_MODE, 0x72);
    } else {
        if look.veil == Veil::Unseen && !game.quest().shows_every_overlay(screen, by_mirror) {
            game.set_u8(at::BLEND_LAYERS, 0);
        }
        game.set_u8(at::BLEND_MODE, 0x20);
    }
    load_overworld_overlay(game);
    if look.starts_lower {
        game.set_u16(at::FRONT_SCROLL_Y, game.get_u16(at::FRONT_SCROLL_Y) | 0x100);
    }
    game.set_u16(
        at::OVERWORLD_SCREEN_INDEX,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX_PREV),
    );
    game.set_u16(
        at::MAP16_LOAD_SRC_OFF,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX_PREV + 2),
    );
    game.set_u16(
        at::MAP16_LOAD_VAR2,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX_PREV + 4),
    );
    game.set_u16(
        at::MAP16_LOAD_DST_OFF,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX_PREV + 6),
    );
    game.set_u8(
        at::OVERWORLD_SCREEN_TRANSITION,
        game.get_u8(at::OVERWORLD_SCREEN_INDEX_PREV + 8),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_TRANS_DIR_BITS,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX_PREV + 10),
    );
    game.set_u16(
        at::OVERWORLD_SCREEN_TRANS_DIR_BITS2,
        game.get_u16(at::OVERWORLD_SCREEN_INDEX_PREV + 12),
    );
}

pub fn spotlight_configure_table_and_control(
    game: &mut Game<'_>,
    mut configure_table: impl FnMut(&mut Game<'_>),
    mut open_spotlight_next: impl FnMut(&mut Game<'_>),
) {
    configure_table(game);
    game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
    game.set_u8(at::POLYHEDRAL_CHANGED, 0);
    if game.get_u8(at::SUBMODULE_INDEX) != 0 {
        return;
    }
    if game.get_u8(at::MAIN_MODULE_INDEX) == 6 {
        game.set_u16(
            at::LINK_Y_COORD,
            game.get_u16(at::OVERWORLD_AREA_INDEX_EXIT + 8),
        );
    }
    open_spotlight_next(game);
}

pub fn module10_open_iris(game: &mut Game<'_>, mut spotlight_open: impl FnMut(&mut Game<'_>)) {
    spotlight_open(game);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn module10_spotlight_open(
    game: &mut Game<'_>,
    mut sprite_main: impl FnMut(&mut Game<'_>),
    mut spotlight_open: impl FnMut(&mut Game<'_>),
    mut configure_table: impl FnMut(&mut Game<'_>),
    mut open_spotlight_next: impl FnMut(&mut Game<'_>),
    mut link_cel_main: impl FnMut(&mut Game<'_>),
) {
    sprite_main(game);
    if game.get_u8(at::SUBMODULE_INDEX) == 0 {
        module10_open_iris(game, &mut spotlight_open);
    } else {
        spotlight_configure_table_and_control(game, &mut configure_table, &mut open_spotlight_next);
    }
    link_cel_main(game);
}

pub fn open_spotlight_next(
    game: &mut Game<'_>,
    mut enable_force_blank: impl FnMut(&mut Game<'_>),
    mut reset_link_items: impl FnMut(&mut Game<'_>),
) {
    if game.get_u8(at::MAIN_MODULE_INDEX) != 9 {
        enable_force_blank(game);
        reset_link_items(game);
    }
    if game.get_u8(at::MAIN_MODULE_INDEX) == 9 {
        if !game
            .quest()
            .exits_without_walking(game.get_u16(at::DUNGEON_ROOM_INDEX))
        {
            game.set_u8(
                at::SUBMODULE_INDEX,
                if game.get_u8(at::LINK_DIRECTION_FACING) != 0 {
                    0x0a
                } else {
                    0x0b
                },
            );
        }
        game.set_u8(at::OW_COUNTDOWN_TRANSITION, 16);
        let rock = game.get_u16(at::BIG_ROCK_STARTING_ADDRESS);
        if (game.get_u8(at::OW_ENTRANCE_VALUE) | rock as u8) != 0 && rock >> 8 != 0 {
            game.set_u8(
                at::DOOR_OPEN_CLOSED_COUNTER,
                if rock & 0x8000 != 0 { 0x18 } else { 0 },
            );
            game.set_u16(at::BIG_ROCK_STARTING_ADDRESS, rock & 0x7fff);
            game.set_u8(at::DOOR_ANIMATION_STEP_INDICATOR, 0);
            game.set_u8(at::SUBMODULE_INDEX, 9);
            game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            game.set_u8(at::SOUND_EFFECT_2, 21);
        }
    }
    for address in [
        at::SCENERY_WINDOW,
        at::TEXT_WINDOW,
        at::SPRITE_WINDOW,
        at::WINDOWED_VISIBLE_LAYERS,
        at::WINDOWED_BLEND_LAYERS,
        at::LINK_FORCE_HOLD_SWORD_UP,
    ] {
        game.set_u8(address, 0);
    }
    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
    if let Some([red, green, blue]) = game.quest().arrival_tint(screen) {
        game.set_u8(at::TINT_RED, red);
        game.set_u8(at::TINT_GREEN, green);
        game.set_u8(at::TINT_BLUE, blue);
    }
}

pub fn dungeon_prep_exit_with_spotlight(
    game: &mut Game<'_>,
    mut entrance_music_track: impl FnMut(u16) -> u8,
    mut hud_floor_indicator: impl FnMut(&mut Game<'_>),
    mut iris_spotlight_close: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
    game.set_u8(at::POLYHEDRAL_CHANGED, 0);
    if game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
        terminate_waterfall_splashes(game);
        game.set_u16(
            at::OVERWORLD_AREA_INDEX_EXIT + 8,
            game.get_u16(at::LINK_Y_COORD),
        );
    }
    let entrance_song = entrance_music_track(game.get_u16(at::WHICH_ENTRANCE));
    if let Some(mut music) = game
        .quest()
        .doorway_song_change(game.memory(), entrance_song)
    {
        if music != 0xf2 {
            music = 0xf1;
        } else if game.get_u8(at::MUSIC_UNK1) == 12 {
            music = 7;
        }
        game.set_u8(at::MUSIC_CONTROL, music);
    }
    game.set_u8(at::HUD_FLOOR_CHANGED_TIMER, 0);
    hud_floor_indicator(game);
    game.set_u8(
        at::HUD_CHANGED,
        game.get_u8(at::HUD_CHANGED).wrapping_add(1),
    );
    iris_spotlight_close(game);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn module0f_spotlight_close(
    game: &mut Game<'_>,
    mut sprite_main: impl FnMut(&mut Game<'_>),
    mut prep_exit: impl FnMut(&mut Game<'_>),
    mut configure_and_control: impl FnMut(&mut Game<'_>),
    mut handle_velocity: impl FnMut(&mut Game<'_>),
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut link_cel_main: impl FnMut(&mut Game<'_>),
) {
    sprite_main(game);
    if game.get_u8(at::SUBMODULE_INDEX) == 0 {
        prep_exit(game);
    } else {
        configure_and_control(game);
    }
    let outdoors = game.get_u8(at::PLAYER_IS_INDOORS) == 0;
    if outdoors {
        if game
            .quest()
            .has_waterfall_entrance(game.get_u8(at::OVERWORLD_SCREEN_INDEX))
        {
            game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 1);
        }
        game.set_u8(at::LINK_SPEED_SETTING, 6);
        handle_velocity(game);
        game.set_u8(at::LINK_X_VEL, 0);
        game.set_u8(at::LINK_Y_VEL, 0);
    }
    let direction_index = if outdoors {
        usize::from(
            game.quest()
                .entrance_is_walked_down_into(game.get_u16(at::WHICH_ENTRANCE)),
        )
    } else {
        usize::from(game.get_u8(at::LINK_DIRECTION_FACING) >> 1)
    };
    let direction = [8u8, 4, 2, 1][direction_index];
    game.set_u8(at::LINK_DIRECTION, direction);
    game.set_u8(at::LINK_DIRECTION_LAST, direction);
    handle_moving_animation(game);
    link_cel_main(game);
}

pub fn module09_load_aux_gfx(
    game: &mut Game<'_>,
    mut load_transition_aux_gfx: impl FnMut(&mut Game<'_>),
    mut prepare_transition_aux_gfx: impl FnMut(&mut Game<'_>),
) {
    let quest = game.quest();
    quest.on_screen_change(game.bytes_mut());
    load_transition_aux_gfx(game);
    prepare_transition_aux_gfx(game);
    game.set_u8(at::HOLD_SCREEN_UPDATES, 9);
    game.set_u8(at::PENDING_PICTURE_JOB, 9);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn finish_transition_gfx(game: &mut Game<'_>) {
    game.set_u8(at::HOLD_SCREEN_UPDATES, 10);
    game.set_u8(at::PENDING_PICTURE_JOB, 10);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn module09_load_new_map_and_gfx(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    load_event_overlay: impl FnMut(&mut Game<'_>),
    trigger_map_load_stripe: impl FnMut(&mut Game<'_>, MapStripeAxis, u8),
    mut load_new_sprite_gfx_set: impl FnMut(&mut Game<'_>),
) {
    game.set_u16(at::AREA_PUZZLE_PROGRESS, 0);
    some_tile_map_change(game, assets, load_event_overlay);
    game.set_u8(
        at::HOLD_SCREEN_UPDATES,
        game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
    );
    create_initial_new_screen_map_to_scroll(game, assets, trigger_map_load_stripe);
    load_new_sprite_gfx_set(game);
}

pub fn run_scroll_transition(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut incremental_canvas_upload: impl FnMut(&mut Game<'_>),
    initialize_sprite_slots: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    incremental_canvas_upload(game);
    let result = scroll_transition(game, initialize_sprite_slots);
    if result & 0x0f == 0 {
        game.set_u8(
            at::OVERWORLD_SCREEN_TRANS_DIR_BITS2,
            game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS),
        );
        transition_scroll_and_load_map(game, assets);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 0);
    }
}

pub fn start_scroll_transition(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
    if game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS) >= 4 {
        game.set_u8(
            at::OVERWORLD_SCREEN_TRANS_DIR_BITS2,
            game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS),
        );
        transition_scroll_and_load_map(game, assets);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 0);
    }
}

pub fn module09_load_new_sprites(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
) {
    if game.get_u16(at::OVERWORLD_SCREEN_TRANSITION) == 1 {
        game.set_u16(
            at::BACK_SCROLL_Y,
            game.get_u16(at::BACK_SCROLL_Y).wrapping_add(2),
        );
        game.set_u16(
            at::LINK_Y_COORD,
            game.get_u16(at::LINK_Y_COORD).wrapping_add(2),
        );
    }
    reload_overworld_sprites(game);
    game.set_u16(at::NUM_MEMORIZED_TILES, 0);
    if !game.quest().is_raining(game.memory()) && game.get_u8(at::SUBMODULE_INDEX) != 18 {
        set_fixed_color_and_scroll(game);
    }
    start_scroll_transition(game, assets);
}

pub fn ease_off_scroll_transition(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut disable_follower: impl FnMut(&mut Game<'_>),
) {
    let small =
        assets.overworld_map_is_small()[usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX))] != 0;
    if small {
        game.set_u8(
            at::OVERWORLD_SCREEN_TRANS_DIR_BITS2,
            game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS),
        );
        transition_scroll_and_load_map(game, assets);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 0);
    }
    let counter = game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1);
    game.set_u8(at::SUBSUBMODULE_INDEX, counter);
    if counter < 8
        || matches!(game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS), 8 | 2) && counter < 9
    {
        return;
    }
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS, 0);
    if small {
        game.set_u16(
            at::MAP16_LOAD_SRC_OFF,
            game.get_u16(at::ORANGE_BLUE_BARRIER_STATE),
        );
        game.set_u16(
            at::MAP16_LOAD_DST_OFF,
            game.get_u16(at::MAP16_LOAD_DST_SAVED),
        );
        game.set_u16(at::MAP16_LOAD_VAR2, game.get_u16(at::MAP16_LOAD_VAR2_SAVED));
    }
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
    disable_follower(game);
}

pub fn walk_from_exit_facing_down(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(at::LINK_DIRECTION_LAST, 4);
    handle_moving_animation(game);
    game.set_u16(
        at::LINK_Y_COORD,
        game.get_u16(at::LINK_Y_COORD).wrapping_add(1),
    );
    let countdown = game.get_u8(at::OW_COUNTDOWN_TRANSITION).wrapping_sub(1);
    game.set_u8(at::OW_COUNTDOWN_TRANSITION, countdown);
    if countdown != 0 {
        return;
    }
    game.set_u8(at::SUBMODULE_INDEX, 0);
    game.set_u16(
        at::LINK_Y_COORD,
        game.get_u16(at::LINK_Y_COORD).wrapping_add(3),
    );
    game.set_u8(at::LINK_Y_VEL, 3);
    operate_camera_scroll(game);
    if game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) != 0 {
        handle_map_scroll(game, assets);
    }
}

pub fn walk_from_exit_facing_up(
    game: &mut Game<'_>,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    game.set_u16(
        at::LINK_Y_COORD,
        game.get_u16(at::LINK_Y_COORD).wrapping_sub(1),
    );
    let countdown = game.get_u8(at::OW_COUNTDOWN_TRANSITION).wrapping_sub(1);
    game.set_u8(at::OW_COUNTDOWN_TRANSITION, countdown);
    if countdown == 0 {
        game.set_u8(at::SUBMODULE_INDEX, 0);
    }
}

pub fn open_big_door_from_exit(
    game: &mut Game<'_>,
    mut update_map_32x32_conditional: impl FnMut(&mut Game<'_>),
) {
    if game.get_u8(at::DOOR_ANIMATION_STEP_INDICATOR) != 3 {
        update_map_32x32_conditional(game);
        return;
    }
    game.set_u8(at::OW_COUNTDOWN_TRANSITION, 36);
    game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 0);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn open_big_door(
    game: &mut Game<'_>,
    mut update_map_32x32_conditional: impl FnMut(&mut Game<'_>),
) {
    if game.get_u8(at::DOOR_ANIMATION_STEP_INDICATOR) != 3 {
        update_map_32x32_conditional(game);
        return;
    }
    game.set_u8(at::SUBMODULE_INDEX, 0);
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 0);
}

pub fn update_map_32x32_conditional(
    game: &mut Game<'_>,
    mut update_map_32x32: impl FnMut(&mut Game<'_>),
) {
    if game.get_u16(at::DOOR_OPEN_CLOSED_COUNTER) & 7 != 0 {
        game.set_u8(
            at::DOOR_OPEN_CLOSED_COUNTER,
            game.get_u8(at::DOOR_OPEN_CLOSED_COUNTER).wrapping_add(1),
        );
    } else {
        update_map_32x32(game);
    }
}

pub fn update_map_32x32_b(game: &mut Game<'_>, mut update_map_32x32: impl FnMut(&mut Game<'_>)) {
    update_map_32x32(game);
    game.set_u8(at::DOOR_OPEN_CLOSED_COUNTER, 0);
}

pub fn update_map_32x32(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let memorized_offset = usize::from(game.get_u16(at::NUM_MEMORIZED_TILES));
    let tile_index = usize::from(game.get_u16(at::DOOR_OPEN_CLOSED_COUNTER) >> 1);
    let base = game.get_u16(at::BIG_ROCK_STARTING_ADDRESS);
    for (index, position_delta) in [0u16, 2, 0x80, 0x82].into_iter().enumerate() {
        let position = base.wrapping_add(position_delta);
        let value = DOOR_ANIMATION_TILES[tile_index + index];
        game.set_u16(
            at::MEMORIZED_TILE_ADDR + memorized_offset + index * 2,
            position,
        );
        game.set_u16(
            at::MEMORIZED_TILE_VALUE + memorized_offset + index * 2,
            value,
        );
        draw_map16_persist(game, assets, position, value);
    }
    let upload_end = at::TILE_EDITS + usize::from(game.get_u16(at::TILE_EDITS_LENGTH));
    game.set_u16(upload_end, 0xffff);
    game.set_u16(
        at::NUM_MEMORIZED_TILES,
        game.get_u16(at::NUM_MEMORIZED_TILES).wrapping_add(8),
    );
    let step = if game.get_u16(at::DOOR_OPEN_CLOSED_COUNTER) == 32 {
        2
    } else {
        1
    };
    game.set_u16(
        at::DOOR_ANIMATION_STEP_INDICATOR,
        game.get_u16(at::DOOR_ANIMATION_STEP_INDICATOR)
            .wrapping_add(step),
    );
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
    game.set_u8(
        at::DOOR_OPEN_CLOSED_COUNTER,
        game.get_u8(at::DOOR_OPEN_CLOSED_COUNTER).wrapping_add(1),
    );
}

pub fn take_damage_from_pit(game: &mut Game<'_>) {
    game.set_u8(at::LINK_VISIBILITY_STATUS, 12);
    game.set_u8(
        at::SUBMODULE_INDEX,
        if game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
            20
        } else {
            42
        },
    );
    let on_land = game.memory().current_land().is_some();
    let damage = if on_land {
        game.quest().pit_damage()
    } else {
        8
    };
    game.lose_health(damage);
}

pub fn force_nonbunny_status(game: &mut Game<'_>) {
    game.set_u8(at::LINK_PLAYER_HANDLER_STATE, 0);
    game.set_u16(at::LINK_TIMER_TEMPBUNNY, 0);
    game.set_u8(at::LINK_NEED_FOR_POOF_FOR_TRANSFORM, 0);
    game.set_u8(at::LINK_IS_BUNNY, 0);
    game.set_u8(at::LINK_IS_BUNNY_MIRROR, 0);
    if game.get_u8(at::ENHANCED_FEATURES) & 4 != 0 {
        game.set_u8(at::LINK_IS_RUNNING, 0);
    }
}

/// How the layer now drawn over the screen looks.
fn overlay_look(game: &Game<'_>) -> OverlayLook {
    game.quest()
        .overlay_look(u16::from(game.get_u8(at::OVERLAY_INDEX)))
}

pub fn adjust_link_bunny_status(game: &mut Game<'_>) {
    if game.hero_keeps_shape() {
        force_nonbunny_status(game);
    }
}

pub fn module08_overworld_load(
    game: &mut Game<'_>,
    mut dispatch_pre_overworld: impl FnMut(&mut Game<'_>, u8),
) {
    let submodule = game.get_u8(at::SUBMODULE_INDEX);
    dispatch_pre_overworld(game, submodule);
}

pub fn pre_overworld_load_properties(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    hooks: &mut impl PreOverworldHooks,
) {
    game.set_u8(at::BLEND_CONTROL, 0x82);
    game.set_u8(at::DUNG_UNK6, 0);
    adjust_link_bunny_status(game);
    if game.get_u8(at::MAIN_MODULE_INDEX) == 8 {
        hooks.load_from_dungeon(game);
    } else {
        hooks.load_from_special_overworld(game);
    }
    set_song_list(game, assets);
    game.set_u8(at::LINK_NUM_KEYS, 0xff);
    hooks.hud_refill_logic(game);

    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
    let room = game.get_u8(at::DUNGEON_ROOM_INDEX);
    let arrival = game.quest().outdoor_arrival(game.memory(), screen, room);
    let (track, animated_tiles) = (arrival.song, arrival.animated_tiles);
    game.set_u8(at::QUEUED_MUSIC_CONTROL, track);
    hooks.decompress_animated_tiles(game, animated_tiles);
    hooks.initialize_tilesets(game);
    hooks.load_screen_palette_set(game);
    let palette_index = usize::from(screen);
    let sprite_palette = game.get_u8(at::OVERWORLD_SPRITE_PALETTES + palette_index);
    hooks.load_palettes(
        game,
        assets.background_palettes()[palette_index],
        sprite_palette,
    );
    hooks.set_overworld_background_color(game);
    if game.get_u8(at::MAIN_MODULE_INDEX) == 8 {
        hooks.load_palettes_inner(game);
    } else {
        hooks.copy_special_palettes_to_cache(game);
    }
    set_fixed_color_and_scroll(game);
    game.set_u8(at::OVERWORLD_FIXED_COLOR_PLUSMINUS, 0);
    hooks.initialize_follower(game);
    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
    if let Some(picture) = game.quest().screen_picture(screen) {
        hooks.decode_animated_sprite_tile(game, picture);
    }
    game.set_u8(at::SAVED_MODULE_FOR_MENU, 9);
    hooks.reload_overworld_sprites(game);
    if game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 == 0 {
        hooks.initialize_mirror_portal(game);
    }
    game.set_u8(
        at::SOUND_EFFECT_AMBIENT,
        if game.quest().is_raining(game.memory()) {
            1
        } else {
            5
        },
    );
    if game
        .quest()
        .follower_leaves_outdoors(game.get_u8(at::FOLLOWER_INDICATOR))
    {
        game.set_u8(at::FOLLOWER_INDICATOR, 0);
    }
    game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
    game.set_u8(at::BUTTON_MASK_B_Y, 0);
    game.set_u8(at::BUTTON_B_FRAMES, 0);
    game.set_u8(at::LINK_CANT_CHANGE_DIRECTION, 0);
    game.set_u8(at::LINK_SPEED_SETTING, 0);
    game.set_u8(at::DRAW_WATER_RIPPLES_OR_GRASS, 0);
    hooks.reset_torch_background_and_player(game);
    if !game.hero_keeps_shape() && game.world_state().world != 0 {
        game.set_u8(at::LINK_IS_BUNNY, 1);
        game.set_u8(at::LINK_IS_BUNNY_MIRROR, 1);
        game.set_u8(at::LINK_PLAYER_HANDLER_STATE, 23);
        hooks.load_bunny_palettes(game);
    }
    game.set_u8(at::LAYER_MODE, 9);
    game.set_u8(at::DUNG_WANT_LIGHTS_OUT, 0);
    game.set_u8(at::DUNG_HDR_COLLISION, 0);
    game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 0);
    game.set_u8(at::LINK_IS_ON_LOWER_LEVEL_MIRROR, 0);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
    game.set_u8(
        at::HUD_CHANGED,
        game.get_u8(at::HUD_CHANGED).wrapping_add(1),
    );
    game.set_u16(at::DUNG_SAVEGAME_STATE_BITS, 0);
    hooks.load_overworld_music_if_needed(game);
}

pub fn recover_position_after_drowning(
    game: &mut Game<'_>,
    mut cache_quadrant_visits: impl FnMut(&mut Game<'_>),
    mut reset_link_state: impl FnMut(&mut Game<'_>),
    mut initialize_follower: impl FnMut(&mut Game<'_>),
) {
    game.set_u16(at::LINK_X_COORD, game.get_u16(at::LINK_X_COORD_CACHED));
    game.set_u16(at::LINK_Y_COORD, game.get_u16(at::LINK_Y_COORD_CACHED));
    game.set_u16(
        at::ROOM_BOUNDS_Y,
        game.get_u16(at::ROOM_SCROLL_VARS_Y_FRONT_CACHED),
    );
    game.set_u16(
        at::ROOM_BOUNDS_Y + 4,
        game.get_u16(at::ROOM_SCROLL_VARS_Y_FRONT_CACHED + 2),
    );
    game.set_u16(
        at::ROOM_BOUNDS_X,
        game.get_u16(at::ROOM_SCROLL_VARS_Y_FRONT_CACHED + 4),
    );
    game.set_u16(
        at::ROOM_BOUNDS_X + 4,
        game.get_u16(at::ROOM_SCROLL_VARS_Y_FRONT_CACHED + 6),
    );
    for offset in (0..8).step_by(2) {
        game.set_u16(
            at::UP_DOWN_SCROLL_TARGET + offset,
            game.get_u16(at::UP_DOWN_SCROLL_TARGET_CACHED + offset),
        );
    }
    if game.get_u8(at::PLAYER_IS_INDOORS) != 0 {
        let y = game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW_CACHED);
        let x = game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW_CACHED + 2);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW, y);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, y.wrapping_add(2));
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, x);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4, x.wrapping_add(2));
    }
    game.set_u16(
        at::QUADRANT_FULLSIZE_X,
        game.get_u16(at::QUADRANT_FULLSIZE_X_CACHED),
    );
    game.set_u16(
        at::LINK_QUADRANT_X,
        game.get_u16(at::QUADRANT_FULLSIZE_X_CACHED + 2),
    );
    if game.get_u8(at::PLAYER_IS_INDOORS) == 0 {
        game.set_u16(
            at::CAMERA_Y_COORD_SCROLL_HI,
            game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW).wrapping_sub(2),
        );
        game.set_u16(
            at::CAMERA_Y_COORD_SCROLL_HI + 4,
            game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4)
                .wrapping_sub(2),
        );
    }
    game.set_u8(
        at::LINK_DIRECTION_FACING,
        game.get_u8(at::LINK_DIRECTION_FACING_CACHED),
    );
    game.set_u8(
        at::LINK_IS_ON_LOWER_LEVEL,
        game.get_u8(at::LINK_DIRECTION_FACING_CACHED + 1),
    );
    game.set_u8(
        at::LINK_IS_ON_LOWER_LEVEL_MIRROR,
        game.get_u8(at::LINK_DIRECTION_FACING_CACHED + 2),
    );
    game.set_u8(
        at::IS_STANDING_IN_DOORWAY,
        game.get_u8(at::LINK_DIRECTION_FACING_CACHED + 3),
    );
    game.set_u8(
        at::DUNG_CUR_FLOOR,
        game.get_u8(at::LINK_DIRECTION_FACING_CACHED + 4),
    );
    game.set_u8(at::LINK_VISIBILITY_STATUS, 0);
    game.set_u8(at::COUNTDOWN_FOR_BLINK, 0x90);
    cache_quadrant_visits(game);
    game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
    reset_link_state(game);
    game.set_u8(at::FOLLOWER_VAR5, 0);
    initialize_follower(game);
    game.set_u8(at::DUNG_FLAG_STATECHANGE_WATERPUZZLE, 0);
    game.set_u8(at::OVERWORLD_MAP_STATE, 0);
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    game.set_u16(at::OVERWORLD_SCREEN_TRANSITION, 0);
    game.set_u8(at::SUBMODULE_INDEX, 0);
    if game.amount(Amount::Health) == 0 {
        game.set_u8(at::MAPBAK_TM, game.get_u8(at::VISIBLE_LAYERS));
        game.set_u8(at::MAPBAK_TS, game.get_u8(at::BLEND_LAYERS));
        game.set_u8(
            at::SAVED_MODULE_FOR_MENU,
            game.get_u8(at::MAIN_MODULE_INDEX),
        );
        game.set_u8(at::MAIN_MODULE_INDEX, 18);
        game.set_u8(at::SUBMODULE_INDEX, 1);
        game.set_u8(at::COUNTDOWN_FOR_BLINK, 0);
    }
}

pub fn reset_ancilla_and_cutscene(
    game: &mut Game<'_>,
    mut terminate_select_interactives: impl FnMut(&mut Game<'_>, u8),
) {
    terminate_select_interactives(game, 0);
    game.set_u8(at::LINK_DISABLE_SPRITE_DAMAGE, 0);
    game.set_u8(at::BUTTON_B_FRAMES, 0);
    game.set_u8(at::BUTTON_MASK_B_Y, 0);
    game.set_u8(at::LINK_FORCE_HOLD_SWORD_UP, 0);
    game.set_u8(at::FLAG_IS_LINK_IMMOBILIZED, 0);
}

#[must_use]
pub fn get_sign_text(assets: &impl OverworldAssets, area: usize) -> u16 {
    assets.sign_text()[area]
}

#[must_use]
pub fn get_background_palette(assets: &impl OverworldAssets, index: usize) -> u8 {
    assets.background_palettes()[index]
}

#[must_use]
pub fn get_overworld_sprite_ptr<'a>(
    game: &Game<'_>,
    assets: &'a impl OverworldAssets,
    area: usize,
) -> &'a [u8] {
    let bank = game.quest().overworld_sprite_stage(game.memory());
    let offset = usize::from(assets.sprite_offsets()[area + bank * 144]);
    &assets.sprites()[offset..]
}

#[must_use]
pub fn get_overworld_bg_palette(assets: &impl OverworldAssets, index: usize) -> u8 {
    assets.background_palettes()[index]
}

pub fn load_sprite_graphics_properties(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    game.bytes_at_mut(at::OVERWORLD_SPRITE_GFX + 64, 64)
        .copy_from_slice(&assets.sprite_graphics()[0xc0..0x100]);
    game.bytes_at_mut(at::OVERWORLD_SPRITE_PALETTES + 64, 64)
        .copy_from_slice(&assets.sprite_palettes()[0xc0..0x100]);
    load_sprite_graphics_properties_light_world_only(game, assets);
}

pub fn load_sprite_graphics_properties_light_world_only(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    let bank = game.quest().overworld_graphics_stage(game.memory());
    let start = bank * 64;
    game.bytes_at_mut(at::OVERWORLD_SPRITE_GFX, 64)
        .copy_from_slice(&assets.sprite_graphics()[start..start + 64]);
    game.bytes_at_mut(at::OVERWORLD_SPRITE_PALETTES, 64)
        .copy_from_slice(&assets.sprite_palettes()[start..start + 64]);
}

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
/// `destination` is the byte address corresponding to the C `uint16 *dst`.
/// The four lookup tables are assets 34 through 37 from `assets.h`.
pub fn parse_map32_definition(
    game: &mut Game<'_>,
    map32_to_map16: [&[u8]; 4],
    destination: Field,
    input: u16,
) {
    let aligned = input & !7;
    if aligned != game.get_u16(at::MAP16_DECODE_LAST) {
        game.set_u16(at::MAP16_DECODE_LAST, aligned);
        game.set_u16(at::MAP16_DECODE_TMP, aligned >> 1);
        let asset_offset = usize::from((aligned >> 1) + (aligned >> 2));
        for (decode, table) in [
            at::MAP16_DECODE_0,
            at::MAP16_DECODE_1,
            at::MAP16_DECODE_2,
            at::MAP16_DECODE_3,
        ]
        .into_iter()
        .zip(map32_to_map16)
        {
            let packed = &table[asset_offset..asset_offset + 6];
            game.set_u8(decode, packed[0]);
            game.set_u8(decode + 2, packed[1]);
            game.set_u8(decode + 4, packed[2]);
            game.set_u8(decode + 6, packed[3]);
            game.set_u8(decode + 1, packed[4] >> 4);
            game.set_u8(decode + 3, packed[4] & 0x0f);
            game.set_u8(decode + 5, packed[5] >> 4);
            game.set_u8(decode + 7, packed[5] & 0x0f);
        }
    }
    let index = usize::from(input & 7);
    game.set_u16(destination, game.get_u16(at::MAP16_DECODE_0 + index));
    game.set_u16(destination + 128, game.get_u16(at::MAP16_DECODE_2 + index));
    game.set_u16(destination + 2, game.get_u16(at::MAP16_DECODE_1 + index));
    game.set_u16(destination + 130, game.get_u16(at::MAP16_DECODE_3 + index));
}

#[must_use]
pub fn read_tile_attribute(game: &Game<'_>, tile_attributes: &[u8], x: u16, y: u16) -> u8 {
    if let Some(kind) = game.memory().land_ground(x, y) {
        return kind;
    }
    let x_offset = x.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_X);
    let y_offset = y.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y);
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
    let block = usize::from(word(at::DUNG_BG2 + place));
    let part = usize::from(y >> 3 & 1) * 2 + usize::from(x >> 3 & 1);
    blocks.get(block * 4 + part).copied().unwrap_or(0)
}

pub fn set_fixed_color_and_scroll(game: &mut Game<'_>) {
    let screen = game.get_u16(at::OVERWORLD_SCREEN_INDEX);
    let look = game
        .quest()
        .screen_look(screen, game.get_u16(at::DUNGEON_ROOM_INDEX));
    game.set_u8(at::BLEND_LAYERS, u8::from(look.backdrop_on_sub_screen));
    for address in [
        at::MAIN_PALETTE_BUFFER,
        at::AUX_PALETTE_BUFFER,
        at::MAIN_PALETTE_BUFFER + 64,
        at::AUX_PALETTE_BUFFER + 64,
    ] {
        game.set_u16(address, look.backdrop);
    }
    game.set_u8(at::TINT_RED, 0x20);
    game.set_u8(at::TINT_GREEN, 0x40);
    game.set_u8(at::TINT_BLUE, 0x80);
    match look.haze {
        Haze::None | Haze::Rain => {
            if look.haze == Haze::Rain {
                game.set_u8(at::BLEND_LAYERS, 1);
            }
            game.set_u8(
                at::COLORS_CHANGED,
                game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
            );
            return;
        }
        Haze::Color([red, green, blue]) => {
            game.set_u8(at::TINT_RED, red);
            game.set_u8(at::TINT_GREEN, green);
            game.set_u8(at::TINT_BLUE, blue);
        }
        Haze::Layer => {}
    }
    if game.get_u8(at::SUBMODULE_INDEX) != 4 {
        game.set_u16(at::FRONT_SCROLL_Y, game.get_u16(at::BACK_SCROLL_Y));
        game.set_u16(at::FRONT_SCROLL_X, game.get_u16(at::BACK_SCROLL_X));
        if game.quest().has_distant_backdrop(screen as u8) {
            let delta = (game.get_u16(at::BACK_SCROLL_X).wrapping_sub(0x778) as i16) >> 1;
            game.set_u16(
                at::FRONT_SCROLL_X,
                game.get_u16(at::BACK_SCROLL_X).wrapping_sub(delta as u16),
            );
            let vertical = game.get_u16(at::FRONT_SCROLL_Y);
            if vertical >= 0x6c0 {
                let adjusted = vertical.wrapping_sub(0x600) & 0x3ff;
                game.set_u16(
                    at::FRONT_SCROLL_Y,
                    if adjusted < 0x180 {
                        adjusted >> 1 | 0x600
                    } else {
                        0x6c0
                    },
                );
            } else {
                game.set_u16(at::FRONT_SCROLL_Y, (vertical & 0xff) >> 1 | 0x600);
            }
        }
    } else if game.quest().has_distant_backdrop(screen as u8) {
        let horizontal = if game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS) != 8 {
            0x838
        } else {
            game.get_u16(at::BACK_SCROLL_X)
        };
        game.set_u16(at::FRONT_SCROLL_X, horizontal);
        game.set_u16(at::FRONT_SCROLL_Y, 0x6c0);
    }
    game.set_u8(at::BLEND_LAYERS, 1);
    game.set_u8(
        at::COLORS_CHANGED,
        game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
    );
}

#[must_use]
pub fn get_link_map16_coords(game: &Game<'_>) -> (u16, Point16U) {
    let direction = usize::from(game.get_u8(at::LINK_DIRECTION_FACING) >> 1);
    let x = game
        .get_u16(at::LINK_X_COORD)
        .wrapping_add_signed(i16::from(BEST_ACTION_X[direction]))
        & !0x0f;
    let y = game
        .get_u16(at::LINK_Y_COORD)
        .wrapping_add_signed(i16::from(BEST_ACTION_Y[direction]))
        & !0x0f;
    let vertical = y.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y);
    let horizontal = (x >> 3).wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_X);
    (
        vertical.wrapping_shl(3).wrapping_add(horizontal),
        Point16U { x, y },
    )
}

#[must_use]
pub fn get_map16_of_link_mult8<'a>(game: &Game<'_>, assets: &'a impl OverworldAssets) -> &'a [u16] {
    let x = game.get_u16(at::LINK_X_COORD).wrapping_add(8) >> 3;
    let y = game.get_u16(at::LINK_Y_COORD).wrapping_add(12);
    let vertical = y.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y);
    let horizontal = x.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_X);
    let position = vertical.wrapping_mul(8).wrapping_add(horizontal);
    let map16 = usize::from(
        OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)).aligned()),
    );
    &assets.map16_to_map8()[map16 * 4..][..4]
}

pub fn check_special_switch_area(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let map8 = get_map16_of_link_mult8(game, assets)[0] & 0x1ff;
    let screen = game.get_u16(at::OVERWORLD_SCREEN_INDEX);
    if let Some(passage) = game.quest().hidden_passage(screen, map8) {
        let direction = passage.direction;
        game.set_u16(at::DUNGEON_ROOM_INDEX, passage.area);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS, direction);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, direction);
        game.set_u8(at::LINK_DIRECTION, direction);
        let direction_enum = u16::from(dir_to_enum(direction));
        game.set_u16(at::TRANSITION_DIRECTION, direction_enum);
        game.set_u16(at::OVERWORLD_SCREEN_TRANSITION, direction_enum);
        game.set_u8(at::SUBMODULE_INDEX, 23);
        game.set_u8(at::MAIN_MODULE_INDEX, 11);
    }
}

pub fn scroll_and_check_for_special_overworld_exit(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    if game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) != 0 {
        handle_map_scroll(game, assets);
    }
    let map8 = get_map16_of_link_mult8(game, assets)[0] & 0x1ff;
    let screen = game.get_u16(at::OVERWORLD_SCREEN_INDEX);
    if let Some(direction) = game.quest().hidden_area_exit(screen, map8) {
        game.set_u8(at::LINK_DIRECTION, direction);
        let transition = u16::from(dir_to_enum(direction));
        game.set_u8(at::TRANSITION_DIRECTION, transition as u8);
        game.set_u16(at::OVERWORLD_SCREEN_TRANSITION, transition);
        game.set_u8(at::SUBMODULE_INDEX, 36);
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        game.set_u8(at::DUNGEON_ROOM_INDEX, 0);
    }
}

/// The kind of ground in a quarter of a block.
fn block_kind(game: &Game<'_>, assets: &impl OverworldAssets, block: u16, quadrant: usize) -> u8 {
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
    game.set_u8(at::SOUND_EFFECT_1, effect);
}

pub fn use_entrance(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut show_text_message: impl FnMut(&mut Game<'_>),
) {
    let x_coord = game.get_u16(at::LINK_X_COORD) >> 3;
    let y_coord = game.get_u16(at::LINK_Y_COORD).wrapping_add(7);
    let mut position = (y_coord.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y))
    .wrapping_mul(8)
    .wrapping_add(
        x_coord.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
            & game.get_u16(at::OVERWORLD_OFFSET_MASK_X),
    );
    let map16 =
        usize::from(OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position))));
    let map8 = assets.map16_to_map8();
    let mut map8_offset = map16 * 4;
    if game.get_u8(at::LINK_DIRECTION_FACING) == 0 {
        let mut tile = map8[map8_offset + 1] & 0x41ff;
        if tile == 0xe9 {
            draw_open_entrance_tiles(game, assets, position);
            return;
        }
        let mut is_big_door = matches!(tile, 0x149 | 0x169);
        if !is_big_door {
            map8_offset = usize::from(
                OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position) + 2)),
            ) * 4;
            tile = map8[map8_offset] & 0x41ff;
            if tile == 0x40e9 {
                position = position.wrapping_sub(2);
                draw_open_entrance_tiles(game, assets, position);
                return;
            }
            is_big_door = matches!(tile, 0x4149 | 0x4169);
            if is_big_door {
                position = position.wrapping_sub(2);
            }
        }
        if is_big_door {
            // Cleared even if the door then turns out to be sealed no longer.
            game.set_u16(at::DOOR_OPEN_CLOSED_COUNTER, 0);
            if tile & 0x20 == 0 || game.quest().big_doors_are_sealed(game.memory()) {
                setup_big_overworld_door(game, position, tile);
                return;
            }
        }
    }
    if !lookup_in_ow_entrance_tab(map8[map8_offset + 2] & 0x1ff, map8[map8_offset + 3] & 0x1ff) {
        game.set_u16(at::BIG_KEY_DOOR_MESSAGE_TRIGGERED, 0);
        return;
    }
    let Some(index) = lookup_in_ow_entrance_tab2(game, assets, position) else {
        return;
    };
    let entrance = assets.entrance_ids()[index];
    let blocked = game.get_u8(at::FOLLOWER_DROPPED) == 0
        && (game.get_u8(at::LINK_POSE_FOR_ITEM) == 1
            || !can_enter_with_tagalong(game, i32::from(entrance) - 1));
    if blocked {
        if game.get_u16(at::BIG_KEY_DOOR_MESSAGE_TRIGGERED) == 0 {
            game.set_u16(at::BIG_KEY_DOOR_MESSAGE_TRIGGERED, 1);
            let message = game
                .quest()
                .system_message(crate::quest::SystemMessage::FollowerCannotEnter);
            game.set_u16(at::DIALOGUE_MESSAGE_INDEX, message);
            show_text_message(game);
        }
    } else {
        game.set_u8(at::WHICH_ENTRANCE, entrance);
        game.set_u8(at::LINK_AUXILIARY_STATE, 0);
        game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        game.set_u8(at::MAIN_MODULE_INDEX, 15);
        game.set_u8(at::SAVED_MODULE_FOR_MENU, 6);
        game.set_u8(at::SUBMODULE_INDEX, 0);
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    }
}

fn draw_open_entrance_tiles(game: &mut Game<'_>, assets: &impl OverworldAssets, position: u16) {
    draw_map16_persist(game, assets, position, 0xda4);
    draw_map16_persist(game, assets, position.wrapping_add(2), 0xda6);
    game.set_u8(at::SOUND_EFFECT_2, 21);
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
}

fn setup_big_overworld_door(game: &mut Game<'_>, position: u16, tile: u16) {
    game.set_u16(at::DOOR_OPEN_CLOSED_COUNTER, 0);
    if tile & 0x20 != 0 {
        game.set_u16(at::DOOR_OPEN_CLOSED_COUNTER, 24);
    }
    game.set_u16(at::BIG_ROCK_STARTING_ADDRESS, position.wrapping_sub(0x80));
    game.set_u8(at::SOUND_EFFECT_2, 21);
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    game.set_u8(at::DOOR_ANIMATION_STEP_INDICATOR, 0);
    game.set_u8(at::SUBMODULE_INDEX, 12);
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
    game.set_u16(at::INTERACTING_TILE_POSITION, 0);
    game.set_u16(at::INDEX_OF_INTERACTING_TILE, 0);
    let position = y.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y);
    let position = position.wrapping_mul(8).wrapping_add(
        x.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
            & game.get_u16(at::OVERWORLD_OFFSET_MASK_X),
    );
    let attribute = OVERWORLD_MAP16.read_at_byte(game, TileByteOffset::new(usize::from(position)));
    let item = game.get_u8(at::LINK_ITEM_IN_HAND);

    let replacement = if item & 2 != 0 {
        if attribute == 0x21b {
            game.set_u8(at::SOUND_EFFECT_1, 17);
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
        if game.get_u8(at::LINK_POSITION_MODE) != 1 {
            return attribute;
        }
        if game
            .quest()
            .has_buried_item(game.get_u16(at::OVERWORLD_SCREEN_INDEX), position)
        {
            game.set_u16(at::INTERACTING_TILE_POSITION, position);
        }
        Some(0xdc9)
    } else if item & 0x40 == 0 && attribute == 0x37e {
        if game.get_u8(at::LINK_POSITION_MODE) == 1 {
            return attribute;
        }
        game.set_u16(at::SCRATCH_B, x.wrapping_mul(8).wrapping_sub(8));
        game.set_u16(at::SCRATCH_C, y.wrapping_sub(8) & !7);
        game.set_u16(at::INDEX_OF_INTERACTING_TILE, 3);
        Some(0xdc5)
    } else if matches!(attribute, 0x36 | 0x72a) {
        let interaction = if attribute == 0x36 { 2 } else { 4 };
        if game.get_u8(at::LINK_POSITION_MODE) != 1 {
            game.set_u16(at::SCRATCH_B, (x & !1).wrapping_mul(8));
            game.set_u16(at::SCRATCH_C, y & !0xf);
            game.set_u16(at::INDEX_OF_INTERACTING_TILE, interaction);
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
        game.set_u8(at::PENDING_MAP_STRIPES, 1);
    }

    let quadrant = usize::from((y & 8) >> 2) + usize::from(x & 1);
    let result = block_kind(game, assets, attribute, quadrant);
    let interaction = game.get_u16(at::INDEX_OF_INTERACTING_TILE);
    if interaction != 0 {
        let sx = game.get_u16(at::SCRATCH_B);
        let sy = game.get_u16(at::SCRATCH_C);
        spawn_smashed_terrain(game, interaction, sx, sy);
        add_bush_poof(game, sx, sy);
    }
    u16::from(result)
}

pub fn memorize_map16_change(game: &mut Game<'_>, position: u16, value: u16) {
    if matches!(value, 0xdc5 | 0xdc9) || game.memory().current_land().is_some() {
        return;
    }
    let byte_offset = usize::from(game.get_u16(at::NUM_MEMORIZED_TILES));
    game.set_u16(at::MEMORIZED_TILE_VALUE + byte_offset, value);
    game.set_u16(at::MEMORIZED_TILE_ADDR + byte_offset, position);
    game.set_u16(
        at::NUM_MEMORIZED_TILES,
        (byte_offset as u16).wrapping_add(2),
    );
}

pub fn terminate_waterfall_splashes(game: &mut Game<'_>) {
    if game
        .quest()
        .has_waterfall_entrance(game.get_u8(at::OVERWORLD_SCREEN_INDEX))
    {
        for slot in (0..5).rev() {
            if game.get_u8(at::ANCILLA_TYPE + slot) == 0x41 {
                game.set_u8(at::ANCILLA_TYPE + slot, 0);
            }
        }
    }
}

pub fn get_pit_destination(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let x = game.get_u16(at::LINK_X_COORD) & !7;
    let y = game.get_u16(at::LINK_Y_COORD) & !7;
    let row = y.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y);
    let position = row.wrapping_shl(3).wrapping_add(
        (x >> 3).wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
            & game.get_u16(at::OVERWORLD_OFFSET_MASK_X),
    );
    let area = game.get_u16(at::OVERWORLD_AREA_INDEX);
    let destination = (0..19).rev().find_map(|index| {
        (assets.fall_hole_positions()[index] == position && assets.fall_hole_areas()[index] == area)
            .then_some(assets.fall_hole_entrances()[index])
    });
    if let Some(entrance) = destination {
        game.set_u8(at::WHICH_ENTRANCE, entrance);
    } else {
        game.world_state_mut().world = 0;
        let entrance = game.quest().entrance_below_unlisted_holes();
        game.set_u8(at::WHICH_ENTRANCE, entrance);
    }
    game.set_u8(at::ENTRANCE_MARK_HIGH, 0);
}

pub fn highland_palette_animation(game: &mut Game<'_>) {
    if game.get_u8(at::TRIGGER_SPECIAL_ENTRANCE) != 0 {
        return;
    }
    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
    let Some(embers) = game.quest().embers(game.memory(), screen) else {
        return;
    };
    let colors = game.quest().ember_colors();
    let frame = game.get_u8(at::FRAME_COUNTER);
    if matches!(frame, 5 | 44 | 90) {
        for index in 1..8 {
            for base in [0x30usize, 0x38, 0x48, 0x70, 0x78] {
                let value = game.get_u16(at::AUX_PALETTE_BUFFER + (base + index) * 2);
                game.set_u16(at::MAIN_PALETTE_BUFFER + (base + index) * 2, value);
            }
        }
    } else if matches!(frame, 3 | 36 | 88) {
        if frame == 36 {
            game.set_u8(at::SOUND_EFFECT_1, 54);
        }
        for index in 1..8 {
            for (group, base) in [0x30usize, 0x38, 0x48, 0x70, 0x78].into_iter().enumerate() {
                game.set_u16(
                    at::MAIN_PALETTE_BUFFER + (base + index) * 2,
                    colors.flash[group * 7 + index - 1],
                );
            }
        }
    }
    game.set_u8(
        at::COLORS_CHANGED,
        game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
    );
    let offset = match embers {
        Embers::Out => return,
        Embers::Pulsing => usize::from(frame & 0x0c) * 2,
        Embers::Steady => 32,
    };
    for index in 0..8 {
        game.set_u16(
            at::MAIN_PALETTE_BUFFER + (0x68 + index) * 2,
            colors.glow[offset + index],
        );
    }
}

/// The song of the world the hero is in.
pub fn world_song(game: &Game<'_>) -> u8 {
    game.quest().song_for(if game.world_state().world != 0 {
        Moment::InOtherWorld
    } else {
        Moment::InFirstWorld
    })
}

pub fn module09_whirlpool(
    game: &mut Game<'_>,
    mut palette_filter_whirlpool_blue: impl FnMut(&mut Game<'_>),
    mut palette_filter_isolate_whirlpool_blue: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(
        at::HOLD_SCREEN_UPDATES,
        game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
    );
    match game.get_u8(at::SUBSUBMODULE_INDEX) {
        0 => {
            game.set_u8(at::SOUND_EFFECT_1, 0x34);
            game.set_u8(at::SOUND_EFFECT_AMBIENT, 5);
            game.set_u8(at::OVERWORLD_MAP_STATE, 0);
            game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
            game.set_u8(at::SUBSUBMODULE_INDEX, 1);
        }
        1 => palette_filter_whirlpool_blue(game),
        2 => palette_filter_isolate_whirlpool_blue(game),
        3 => {
            game.set_u8(at::TINT_BLUE, 0x9f);
            game.set_u8(at::MUSIC_CONTROL, world_song(game));
            game.set_u8(at::SUBMODULE_INDEX, 0);
            game.set_u8(at::SUBSUBMODULE_INDEX, 0);
            game.set_u8(at::OVERWORLD_MAP_STATE, 0);
            game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
        }
        4 | 6 => {
            game.set_u8(at::PENDING_PICTURE_JOB, 13);
            game.set_u8(
                at::HOLD_SCREEN_UPDATES,
                game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
            );
            game.set_u8(
                at::SUBSUBMODULE_INDEX,
                game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
            );
        }
        _ => {}
    }
}

pub fn scroll_to_land(
    game: &mut Game<'_>,
    mut operate_camera_scroll: impl FnMut(&mut Game<'_>),
    mut handle_map_scroll: impl FnMut(&mut Game<'_>),
) {
    let old_x = game.get_u16(at::LINK_X_COORD);
    let target_x = game.get_u16(at::LINK_X_COORD_CACHED);
    let mut x = old_x;
    if x != target_x {
        let delta = if x > target_x { u16::MAX } else { 1 };
        x = x.wrapping_add(delta);
        if x != target_x {
            x = x.wrapping_add(delta);
        }
        game.set_u16(at::LINK_X_COORD, x);
    }
    let old_y = game.get_u16(at::LINK_Y_COORD);
    let target_y = game.get_u16(at::LINK_Y_COORD_CACHED);
    let mut y = old_y;
    if y != target_y {
        let delta = if y > target_y { u16::MAX } else { 1 };
        y = y.wrapping_add(delta);
        if y != target_y {
            y = y.wrapping_add(delta);
        }
        game.set_u16(at::LINK_Y_COORD, y);
    }
    game.set_u8(at::LINK_Y_VEL, y.wrapping_sub(old_y) as u8);
    game.set_u8(at::LINK_X_VEL, x.wrapping_sub(old_x) as u8);
    if y == target_y && x == target_x {
        game.set_u8(
            at::SUBSUBMODULE_INDEX,
            game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
        );
        game.set_u8(at::LINK_INCAPACITATED_TIMER, 0);
        game.set_u8(at::SET_WHEN_DAMAGING_ENEMIES, 0);
    }
    operate_camera_scroll(game);
    if game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) != 0 {
        handle_map_scroll(game);
    }
}

pub fn module09_recover_from_drowning(
    game: &mut Game<'_>,
    mut scroll_toward_land: impl FnMut(&mut Game<'_>),
    mut recover_position: impl FnMut(&mut Game<'_>),
) {
    if game.get_u8(at::SUBSUBMODULE_INDEX) == 0 {
        scroll_toward_land(game);
    } else {
        recover_position(game);
    }
}

pub fn flute_menu_load_transport(
    game: &mut Game<'_>,
    mut load_bird_travel_position: impl FnMut(&mut Game<'_>, u8),
) {
    game.set_u16(at::NUM_MEMORIZED_TILES, 0);
    let position = game.get_u8(at::BIRDTRAVEL_VAR1);
    game.set_u16(
        at::BIRDTRAVEL_VAR1,
        game.get_u16(at::BIRDTRAVEL_VAR1).wrapping_shl(1),
    );
    load_bird_travel_position(game, position);
}

#[allow(clippy::too_many_arguments)]
pub fn load_bird_travel_position(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    index: usize,
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
    mut reset_sprites: impl FnMut(&mut Game<'_>),
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
    mut reset_torch_background_and_player: impl FnMut(&mut Game<'_>),
) {
    let vertical = assets.bird_scroll_y()[index];
    for address in [
        at::FRONT_SCROLL_Y,
        at::BACK_SCROLL_Y,
        at::FRONT_SCROLL_Y_SHOWN,
        at::BACK_SCROLL_Y_SHOWN,
    ] {
        game.set_u16(address, vertical);
    }
    let horizontal = assets.bird_scroll_x()[index];
    for address in [
        at::FRONT_SCROLL_X,
        at::BACK_SCROLL_X,
        at::FRONT_SCROLL_X_SHOWN,
        at::BACK_SCROLL_X_SHOWN,
    ] {
        game.set_u16(address, horizontal);
    }
    game.set_u16(at::LINK_Y_COORD, assets.bird_link_y()[index]);
    game.set_u16(at::LINK_X_COORD, assets.bird_link_x()[index]);
    let unk1 = assets.bird_unk1()[index] as i16 as u16;
    let unk3 = assets.bird_unk3()[index] as i16 as u16;
    game.set_u16(at::OVERWORLD_UNK1, unk1);
    game.set_u16(at::OVERWORLD_UNK1 + 2, 0u16.wrapping_sub(unk1));
    game.set_u16(at::OVERWORLD_UNK1 + 4, unk3);
    game.set_u16(at::OVERWORLD_UNK1 + 6, 0u16.wrapping_sub(unk3));
    let screen = assets.bird_screen_indices()[index];
    game.set_u16(at::OVERWORLD_AREA_INDEX, screen);
    game.set_u16(at::OVERWORLD_SCREEN_INDEX, screen);
    let source = assets.bird_map16_source_offsets()[index];
    game.set_u16(at::MAP16_LOAD_SRC_OFF, source);
    game.set_u16(
        at::MAP16_LOAD_VAR2,
        (source.wrapping_sub(0x400) & 0xf80) >> 7,
    );
    game.set_u16(
        at::MAP16_LOAD_DST_OFF,
        (source.wrapping_sub(0x10) & 0x3e) >> 1,
    );
    let camera_y = assets.bird_camera_y()[index];
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW, camera_y);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, camera_y.wrapping_sub(2));
    let camera_x = assets.bird_camera_x()[index];
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, camera_x);
    game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4, camera_x.wrapping_sub(2));
    game.set_u16(at::OW_ENTRANCE_VALUE, 0);
    game.set_u16(at::BIG_ROCK_STARTING_ADDRESS, 0);
    load_new_screen_properties(game, &mut load_gfx_and_screen_size);
    reset_sprites(game);
    reload_overworld_sprites(game);
    game.set_u8(at::IS_STANDING_IN_DOORWAY, 0);
    reset_torch_background_and_player(game);
}

pub fn find_partner_whirlpool_exit(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_bird_travel_position: impl FnMut(&mut Game<'_>, usize),
) -> bool {
    let screen = game.get_u16(at::OVERWORLD_SCREEN_INDEX);
    let Some(index) = assets
        .whirlpool_areas()
        .iter()
        .rposition(|&area| area == screen)
    else {
        return false;
    };
    game.set_u16(at::NUM_MEMORIZED_TILES, 0);
    load_bird_travel_position(game, index + 9);
    true
}

pub fn flute_menu_load_selected_screen_palettes(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_screens_palette_set: impl FnMut(&mut Game<'_>),
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut set_background_color: impl FnMut(&mut Game<'_>),
    mut load_palettes_inner: impl FnMut(&mut Game<'_>),
) {
    load_screens_palette_set(game);
    let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
    let background = assets.background_palettes()[screen];
    let sprites = game.get_u8(at::OVERWORLD_SPRITE_PALETTES + screen);
    load_palettes(game, background, sprites);
    set_background_color(game);
    load_palettes_inner(game);
}

pub fn copy_map16_to_buffer(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    source: &[u8],
    r20: u16,
    mut r14: usize,
    mut header_address: Field,
) {
    let mut source_offset =
        usize::from(game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x410) & 0x1fff);
    let mut destination_offset = usize::from(game.get_u16(at::MAP16_LOAD_DST_OFF));
    for _ in 0..32 {
        let value = u16::from_le_bytes([source[source_offset], source[source_offset + 1]]);
        game.set_u16(
            at::DUNG_REPLACEMENT_TILE_STATE + destination_offset * 2,
            value,
        );
        destination_offset = (destination_offset + 1) & 0x1f;
        source_offset = (source_offset + 2) & 0x1fff;
    }

    let mut offset = game.get_u16(at::MAP16_LOAD_VAR2);
    let mut tilemap_address = 0u16;
    if offset >= 0x10 {
        offset &= 0x0f;
        tilemap_address = 0x800;
    }
    tilemap_address = tilemap_address.wrapping_add(offset * 64);
    let mut row_buffer = at::DUNG_REPLACEMENT_TILE_STATE;
    for _ in 0..2 {
        game.set_u16(header_address, tilemap_address | r20);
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

pub fn map16_to_map8(game: &mut Game<'_>, assets: &impl OverworldAssets, source: &[u8], r20: u16) {
    game.set_u16(
        at::MAP16_LOAD_SRC_OFF,
        game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_add(0x1000),
    );
    let mut r14 = 0usize;
    let mut header_address = at::MAP16_STRIPE_HEADERS;
    for _ in 0..32 {
        copy_map16_to_buffer(game, assets, source, r20, r14, header_address);
        r14 += 0x100;
        header_address += 4;
        game.set_u16(
            at::MAP16_LOAD_SRC_OFF,
            game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x80),
        );
        game.set_u16(
            at::MAP16_LOAD_VAR2,
            game.get_u16(at::MAP16_LOAD_VAR2).wrapping_sub(1) & 0x1f,
        );
    }
}

pub fn decompress_and_draw_one_quadrant(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
    screen: usize,
) {
    let mut decoded = [0u8; 4096];
    let length = decompress_bank02(&mut decoded, assets.overworld_hibytes(screen));
    for (index, &value) in decoded[..length].iter().enumerate() {
        game.set_u8(at::MAP16_DECODE_0 + index, value);
    }
    for (index, &value) in decoded[..256].iter().enumerate() {
        game.set_u8(at::UNPACKED_PICTURES + 0x1 + index * 2, value);
    }
    let length = decompress_bank02(&mut decoded, assets.overworld_lobytes(screen));
    for (index, &value) in decoded[..length].iter().enumerate() {
        game.set_u8(at::MAP16_DECODE_0 + index, value);
    }
    for (index, &value) in decoded[..256].iter().enumerate() {
        game.set_u8(at::UNPACKED_PICTURES + index * 2, value);
    }
    game.set_u16(at::MAP16_DECODE_LAST, 0xffff);
    let tables = assets.map32_to_map16();
    for row in 0..16 {
        for column in 0..16 {
            let input = game
                .get_u16(at::UNPACKED_PICTURES + (row * 16 + column) * 2)
                .wrapping_mul(2);
            parse_map32_definition(game, tables, destination + row * 256 + column * 4, input);
        }
    }
}

pub fn decompress_and_draw_all_quadrants(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let screen = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX));
    for (destination, screen_offset) in [(0, 0), (0x40, 1), (0x1000, 8), (0x1040, 9)] {
        decompress_and_draw_one_quadrant(
            game,
            assets,
            at::DUNG_BG2 + destination,
            screen + screen_offset,
        );
    }
}

pub fn load_suboverlay_map32(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let screen = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX));
    decompress_and_draw_one_quadrant(game, assets, at::DUNG_BG1, screen);
}

pub fn load_overworld_overlay(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    load_suboverlay_map32(game, assets);
    let source = game.bytes_at(at::DUNG_BG1, 0x2001).to_vec();
    map16_to_map8(game, assets, &source, 0x1000);
    game.set_u8(at::HOLD_SCREEN_UPDATES, 4);
    game.set_u8(at::PENDING_PICTURE_JOB, 4);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn handle_overlays_and_bomb_doors(
    game: &mut Game<'_>,
    mut load_event_overlay: impl FnMut(&mut Game<'_>),
) {
    let screen = game.get_u16(at::OVERWORLD_SCREEN_INDEX);
    if let Some((position, block)) = game.quest().map_patch(screen) {
        OVERWORLD_MAP16.write(game, TileWordIndex::new(position), block);
    }
    let screen_byte = usize::from(screen as u8);
    let event = game.get_u8(at::SAVE_OW_EVENT_INFO + screen_byte);
    if screen_byte < 0x80 && event & 0x20 != 0 {
        load_event_overlay(game);
    }
    if event & 2 != 0 {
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
    let mut position = game.get_u16(at::OW_ENTRANCE_VALUE);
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
        game.set_u16(at::OW_ENTRANCE_VALUE, 0);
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
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
}

pub fn create_initial_new_screen_map_to_scroll(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut trigger_map_load_stripe: impl FnMut(&mut Game<'_>, MapStripeAxis, u8),
) -> bool {
    let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
    let small = assets.overworld_map_is_small()[screen] != 0;
    let direction = game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2);
    match (small, direction) {
        (false, 8) => {
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_add(0x380),
            );
            game.set_u16(at::MAP16_LOAD_VAR2, 31);
            trigger_map_load_stripe(game, MapStripeAxis::Y, 7);
        }
        (false, 4) => {
            let position = game.get_u16(at::MAP16_LOAD_SRC_OFF) & 0x7f;
            game.set_u16(at::MAP16_LOAD_SRC_OFF, position.wrapping_add(0x780));
            game.set_u16(at::MAP16_LOAD_VAR2, 7);
            trigger_map_load_stripe(game, MapStripeAxis::Y, 8);
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0xb80),
            );
        }
        (false, 2) => {
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_add(14),
            );
            game.set_u16(at::MAP16_LOAD_DST_OFF, 31);
            trigger_map_load_stripe(game, MapStripeAxis::X, 7);
        }
        (false, 1) => {
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF)
                    .wrapping_sub(0x60)
                    .wrapping_add(0x1e),
            );
            game.set_u16(at::MAP16_LOAD_DST_OFF, 7);
            trigger_map_load_stripe(game, MapStripeAxis::X, 8);
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x2e),
            );
        }
        (true, 8) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x700),
            );
            game.set_u16(
                at::MAP16_LOAD_DST_SAVED,
                game.get_u16(at::MAP16_LOAD_DST_OFF),
            );
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, 10);
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x1390);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
            game.set_u16(at::MAP16_LOAD_VAR2, 31);
            trigger_map_load_stripe(game, MapStripeAxis::Y, 7);
        }
        (true, 4) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                u16::from(game.get_u8(at::MAP16_LOAD_SRC_OFF)),
            );
            game.set_u16(
                at::MAP16_LOAD_DST_SAVED,
                game.get_u16(at::MAP16_LOAD_DST_OFF),
            );
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, 24);
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x790);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
            game.set_u16(at::MAP16_LOAD_VAR2, 7);
            trigger_map_load_stripe(game, MapStripeAxis::Y, 8);
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0xb80),
            );
        }
        (true, 2) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x20),
            );
            game.set_u16(at::MAP16_LOAD_DST_SAVED, 8);
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, game.get_u16(at::MAP16_LOAD_VAR2));
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x44e);
            game.set_u16(at::MAP16_LOAD_VAR2, 0);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 31);
            trigger_map_load_stripe(game, MapStripeAxis::X, 7);
        }
        (true, 1) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x60),
            );
            game.set_u16(at::MAP16_LOAD_DST_SAVED, 0x18);
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, game.get_u16(at::MAP16_LOAD_VAR2));
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x41e);
            game.set_u16(at::MAP16_LOAD_VAR2, 0);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 7);
            trigger_map_load_stripe(game, MapStripeAxis::X, 8);
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x2e),
            );
        }
        _ => {
            game.set_u8(at::SUBMODULE_INDEX, 0);
            return false;
        }
    }
    true
}

pub fn buffer_and_build_map16_stripes_x(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut destination: Field,
) -> Field {
    let table_index = usize::from((game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) >> 1) & 1);
    let mut position = game
        .get_u16(at::MAP16_LOAD_SRC_OFF)
        .wrapping_sub(OVERWORLD_DRAW_STRIP[table_index]);
    let mut buffer_index = usize::from(game.get_u16(at::MAP16_LOAD_VAR2));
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
    let mut offset = game.get_u16(at::MAP16_LOAD_DST_OFF);
    let mut tilemap_address = 0u16;
    if offset >= 0x10 {
        offset &= 0x0f;
        tilemap_address = 0x400;
    }
    tilemap_address = tilemap_address.wrapping_add(offset * 2);
    let mut row_buffer = at::DUNG_REPLACEMENT_TILE_STATE;
    for _ in 0..2 {
        game.set_u16(destination, tilemap_address);
        game.set_u16(destination + 33 * 2, tilemap_address.wrapping_add(1));
        destination += 2;
        for _ in 0..16 {
            let tile = usize::from(game.get_u16(row_buffer));
            row_buffer += 2;
            let map8 = &assets.map16_to_map8()[tile * 4..][..4];
            game.set_u16(destination, map8[0]);
            game.set_u16(destination + 33 * 2, map8[1]);
            game.set_u16(destination + 2, map8[2]);
            game.set_u16(destination + 34 * 2, map8[3]);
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
    mut destination: Field,
) -> Field {
    let table_index = 1 + usize::from((game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) >> 2) & 1);
    let mut position = game
        .get_u16(at::MAP16_LOAD_SRC_OFF)
        .wrapping_sub(OVERWORLD_DRAW_STRIP[table_index]);
    let mut buffer_index = usize::from(game.get_u16(at::MAP16_LOAD_DST_OFF));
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
    let mut offset = game.get_u16(at::MAP16_LOAD_VAR2);
    let mut tilemap_address = 0u16;
    if offset >= 0x10 {
        offset &= 0x0f;
        tilemap_address = 0x800;
    }
    tilemap_address = tilemap_address.wrapping_add(offset * 64);
    let mut row_buffer = at::DUNG_REPLACEMENT_TILE_STATE;
    for _ in 0..2 {
        game.set_u16(destination, tilemap_address);
        destination += 2;
        for _ in 0..16 {
            let tile = usize::from(game.get_u16(row_buffer));
            row_buffer += 2;
            let map8 = &assets.map16_to_map8()[tile * 4..][..4];
            game.set_u16(destination, map8[0]);
            game.set_u16(destination + 32 * 2, map8[2]);
            game.set_u16(destination + 2, map8[1]);
            game.set_u16(destination + 33 * 2, map8[3]);
            destination += 4;
        }
        destination += 32 * 2;
        tilemap_address = tilemap_address.wrapping_add(0x400);
    }
    destination
}

fn build_full_stripe_during_transition(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut destination: Field,
    direction: u8,
) -> Field {
    match direction {
        8 => {
            game.set_u16(destination, 0x80);
            destination = buffer_and_build_map16_stripes_y(game, assets, destination + 2);
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x80),
            );
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_sub(1) & 0x1f,
            );
        }
        4 => {
            game.set_u16(destination, 0x80);
            destination = buffer_and_build_map16_stripes_y(game, assets, destination + 2);
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_add(0x80),
            );
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_add(1) & 0x1f,
            );
        }
        2 => {
            game.set_u16(destination, 0x8040);
            destination = buffer_and_build_map16_stripes_x(game, assets, destination + 2);
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(2),
            );
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_sub(1) & 0x1f,
            );
        }
        1 => {
            game.set_u16(destination, 0x8040);
            destination = buffer_and_build_map16_stripes_x(game, assets, destination + 2);
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_add(2),
            );
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_add(1) & 0x1f,
            );
        }
        _ => {}
    }
    destination
}

pub fn transition_scroll_and_load_map(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let direction = game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2);
    let destination = if matches!(direction, 1 | 2 | 4 | 8) {
        build_full_stripe_during_transition(game, assets, at::TILE_EDITS_MAP, direction)
    } else {
        game.set_u8(at::SUBMODULE_INDEX, 0);
        at::TILE_EDITS_MAP
    };
    game.set_u16(destination, 0xffff);
    game.set_u16(destination + 2, 0xffff);
    if destination != at::TILE_EDITS_MAP {
        game.set_u8(at::PENDING_PICTURE_JOB, 3);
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
    game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, direction);
    game.set_u8(at::PENDING_PICTURE_JOB, 3);
    game.set_u16(at::TILE_EDITS_MAP, header);
    let mut destination = at::TILE_EDITS_MAP + 2;
    for _ in 0..count {
        match axis {
            MapStripeAxis::X => {
                destination = buffer_and_build_map16_stripes_x(game, assets, destination);
                game.set_u16(
                    at::MAP16_LOAD_SRC_OFF,
                    game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(2),
                );
                game.set_u16(
                    at::MAP16_LOAD_DST_OFF,
                    game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_sub(1) & 0x1f,
                );
            }
            MapStripeAxis::Y => {
                destination = buffer_and_build_map16_stripes_y(game, assets, destination);
                game.set_u16(
                    at::MAP16_LOAD_SRC_OFF,
                    game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x80),
                );
                game.set_u16(
                    at::MAP16_LOAD_VAR2,
                    game.get_u16(at::MAP16_LOAD_VAR2).wrapping_sub(1) & 0x1f,
                );
            }
        }
    }
    game.set_u16(destination, 0xffff);
}

fn check_for_newly_loaded_map_area(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut destination: Field,
    direction: u8,
) -> Field {
    let source = game.get_u16(at::MAP16_LOAD_SRC_OFF);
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
    let screen = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX));
    if assets.overworld_map_is_small()[screen] == 0 {
        let header = if matches!(direction, 1 | 2) {
            0x8040
        } else {
            0x80
        };
        game.set_u16(destination, header);
        destination = if matches!(direction, 1 | 2) {
            buffer_and_build_map16_stripes_x(game, assets, destination + 2)
        } else {
            buffer_and_build_map16_stripes_y(game, assets, destination + 2)
        };
    }
    match direction {
        8 => {
            game.set_u16(at::MAP16_LOAD_SRC_OFF, source.wrapping_sub(0x80));
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_sub(1) & 0x1f,
            );
        }
        4 => {
            game.set_u16(at::MAP16_LOAD_SRC_OFF, source.wrapping_add(0x80));
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_add(1) & 0x1f,
            );
        }
        2 => {
            game.set_u16(at::MAP16_LOAD_SRC_OFF, source.wrapping_sub(2));
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_sub(1) & 0x1f,
            );
        }
        1 => {
            game.set_u16(at::MAP16_LOAD_SRC_OFF, source.wrapping_add(2));
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_add(1) & 0x1f,
            );
        }
        _ => {}
    }
    destination
}

pub fn handle_map_scroll(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let transition = game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2);
    let direction = match transition {
        1 => 1,
        2 => 2,
        4..=6 => 4,
        8..=10 => 8,
        _ => {
            game.set_u8(at::SUBMODULE_INDEX, 0);
            game.set_u16(at::TILE_EDITS_MAP, 0xffff);
            game.set_u16(at::TILE_EDITS_MAP + 2, 0xffff);
            game.set_u16(
                at::OVERWORLD_SCREEN_TRANSITION,
                game.get_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2),
            );
            return;
        }
    };
    let destination = check_for_newly_loaded_map_area(game, assets, at::TILE_EDITS_MAP, direction);
    game.set_u8(
        at::OVERWORLD_SCREEN_TRANS_DIR_BITS2,
        if matches!(transition, 5 | 6 | 9 | 10) {
            transition & 3
        } else {
            0
        },
    );
    game.set_u16(destination, 0xffff);
    game.set_u16(destination + 2, 0xffff);
    if destination != at::TILE_EDITS_MAP {
        game.set_u8(at::PENDING_PICTURE_JOB, 3);
    }
    game.set_u16(
        at::OVERWORLD_SCREEN_TRANSITION,
        game.get_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2),
    );
}

pub fn camera_boundary_check(
    game: &mut Game<'_>,
    xa: usize,
    ya: usize,
    velocity: i16,
    r8: usize,
) -> i16 {
    let axis = ya >> 1;
    let camera_axis = r8 >> 1;
    let background_offset = if xa != 0 {
        at::BACK_SCROLL_Y
    } else {
        at::BACK_SCROLL_X
    };
    let boundary = at::ROOM_BOUNDS_Y + axis * 2;
    if game.get_u16(background_offset) == game.get_u16(boundary) {
        game.set_u16(at::OVERWORLD_UNK1 + axis * 2, 0);
        game.set_u16(at::OVERWORLD_UNK1 + (axis ^ 1) * 2, 0);
        return 0;
    }
    game.set_u16(
        background_offset,
        game.get_u16(background_offset)
            .wrapping_add_signed(velocity),
    );
    let high_address = at::CAMERA_Y_COORD_SCROLL_HI + camera_axis * 2;
    let low_address = at::CAMERA_Y_COORD_SCROLL_LOW + camera_axis * 2;
    let camera = game.get_u16(high_address).wrapping_add_signed(velocity);
    game.set_u16(high_address, camera);
    game.set_u16(low_address, camera.wrapping_add(2));
    let accumulator = at::OVERWORLD_UNK1 + axis * 2;
    let value = game.get_u16(accumulator).wrapping_add(1);
    game.set_u16(accumulator, value);
    if value.wrapping_sub(0x10) & 0x8000 == 0 {
        game.set_u16(accumulator, value.wrapping_sub(0x10));
        game.set_u16(
            at::OVERWORLD_SCREEN_TRANS_DIR_BITS2,
            game.get_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) | [8, 4, 2, 1][axis],
        );
    }
    let value = game.get_u16(accumulator);
    game.set_u16(at::OVERWORLD_UNK1 + (axis ^ 1) * 2, value.wrapping_neg());
    velocity
}

fn add_bg1_scroll(
    game: &mut Game<'_>,
    subpixel_address: Field,
    offset_address: Field,
    amount: u32,
) {
    let value =
        u32::from(game.get_u16(subpixel_address)) | (u32::from(game.get_u16(offset_address)) << 16);
    let value = value.wrapping_add(amount);
    game.set_u16(subpixel_address, value as u16);
    game.set_u16(offset_address, (value >> 16) as u16);
}

pub fn operate_camera_scroll(game: &mut Game<'_>) {
    if game.memory().current_land().is_some() {
        crate::land::follow_hero(game);
        return;
    }
    let z = if game.get_u8(at::ALLOW_SCROLL_Z) != 0 && game.get_u16(at::LINK_Z_COORD) != 0xffff {
        game.get_u16(at::LINK_Z_COORD)
    } else {
        0
    };
    let y = game
        .get_u16(at::LINK_Y_COORD)
        .wrapping_sub(z)
        .wrapping_add(12);
    let y_velocity = game.get_u8(at::LINK_Y_VEL);
    if y_velocity != 0 {
        let negative = y_velocity & 0x80 != 0;
        let velocity = if negative { -1 } else { 1 };
        let count = if negative {
            (!y_velocity).wrapping_add(1)
        } else {
            y_velocity
        };
        let mut delta = 0i16;
        for _ in 0..count {
            if negative {
                if y <= game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW) {
                    delta = delta.wrapping_add(camera_boundary_check(game, 6, 0, velocity, 0));
                }
            } else if y >= game.get_u16(at::CAMERA_Y_COORD_SCROLL_HI) {
                delta = delta.wrapping_add(camera_boundary_check(game, 6, 2, velocity, 0));
            }
        }
        game.set_u16(at::CAMERA_STEP, delta as u16);
        let drift = overlay_look(game).drift_y;
        if drift != Drift::Own && delta != 0 {
            let mut word_delta = delta as u16;
            let subpixel = if drift == Drift::Quarter {
                let value = (word_delta & 3) << 14;
                word_delta >>= 2;
                if word_delta >= 0x3000 {
                    word_delta |= 0xf000;
                }
                value
            } else {
                let value = (word_delta & 1) << 15;
                word_delta >>= 1;
                if word_delta >= 0x7000 {
                    word_delta |= 0xf000;
                }
                value
            };
            add_bg1_scroll(
                game,
                at::FRONT_SCROLL_Y_FRACTION,
                at::FRONT_SCROLL_Y,
                u32::from(subpixel) | (u32::from(word_delta) << 16),
            );
            let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX) & 0x7f;
            if game.quest().has_distant_backdrop(screen) {
                game.set_u16(
                    at::FRONT_SCROLL_Y,
                    game.get_u16(at::FRONT_SCROLL_Y).clamp(0x600, 0x6c0),
                );
            }
        }
    }

    let x = game.get_u16(at::LINK_X_COORD).wrapping_add(8);
    let x_velocity = game.get_u8(at::LINK_X_VEL);
    if x_velocity != 0 {
        let negative = x_velocity & 0x80 != 0;
        let velocity = if negative { -1 } else { 1 };
        let count = if negative {
            (!x_velocity).wrapping_add(1)
        } else {
            x_velocity
        };
        let mut delta = 0i16;
        for _ in 0..count {
            if negative {
                if x <= game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4) {
                    delta = delta.wrapping_add(camera_boundary_check(game, 0, 4, velocity, 4));
                }
            } else if x >= game.get_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4) {
                delta = delta.wrapping_add(camera_boundary_check(game, 0, 6, velocity, 4));
            }
        }
        game.set_u16(at::CAMERA_STEP + 1, delta as u16);
        let drift = overlay_look(game).drift_x;
        if drift != Drift::Own && delta != 0 {
            let mut word_delta = delta as u16;
            let subpixel = if drift == Drift::Quarter {
                let value = (word_delta & 3) << 14;
                word_delta >>= 2;
                if word_delta >= 0x3000 {
                    word_delta |= 0xf000;
                }
                value
            } else {
                let value = (word_delta & 1) << 15;
                word_delta >>= 1;
                if word_delta >= 0x7000 {
                    word_delta |= 0xf000;
                }
                value
            };
            add_bg1_scroll(
                game,
                at::FRONT_SCROLL_X_FRACTION,
                at::FRONT_SCROLL_X,
                u32::from(subpixel) | (u32::from(word_delta) << 16),
            );
        }
    }

    if !game
        .quest()
        .has_static_overlay(game.get_u8(at::OVERWORLD_SCREEN_INDEX))
    {
        match game.get_u8(at::OVERLAY_INDEX) {
            0x9c => {
                add_bg1_scroll(
                    game,
                    at::FRONT_SCROLL_Y_FRACTION,
                    at::FRONT_SCROLL_Y,
                    0xffff_e000,
                );
                let value = game
                    .get_u16(at::FRONT_SCROLL_Y)
                    .wrapping_add(game.get_u16(at::CAMERA_STEP));
                game.set_u16(at::FRONT_SCROLL_Y, value);
                game.set_u16(at::FRONT_SCROLL_X, game.get_u16(at::BACK_SCROLL_X));
            }
            0x97 | 0x9d => {
                add_bg1_scroll(
                    game,
                    at::FRONT_SCROLL_Y_FRACTION,
                    at::FRONT_SCROLL_Y,
                    0x2000,
                );
                add_bg1_scroll(
                    game,
                    at::FRONT_SCROLL_X_FRACTION,
                    at::FRONT_SCROLL_X,
                    0x2000,
                );
            }
            _ => {}
        }
    }
    if game
        .quest()
        .has_fixed_backdrop(game.get_u16(at::DUNGEON_ROOM_INDEX))
    {
        game.set_u16(at::FRONT_SCROLL_Y, game.get_u16(at::BACK_SCROLL_Y) | 0x100);
        game.set_u16(at::FRONT_SCROLL_X, game.get_u16(at::BACK_SCROLL_X));
    }
}

pub fn scroll_transition(
    game: &mut Game<'_>,
    mut initialize_sprite_slots: impl FnMut(&mut Game<'_>),
) -> u16 {
    let counter = game.get_u8(at::TRANSITION_COUNTER).wrapping_add(1);
    game.set_u8(at::TRANSITION_COUNTER, counter);
    let transition = usize::from(game.get_u16(at::OVERWORLD_SCREEN_TRANSITION));
    let delta = [-8i16, 8, -8, 8][transition];
    let threshold = [27u8, 27, 30, 30][transition];
    let camera_delta = [-0x70i16, 0x70, -0x70, 0x70][transition];
    let value;
    if transition < 2 {
        game.set_u8(at::CAMERA_STEP, delta as u8);
        value = game.get_u16(at::BACK_SCROLL_Y).wrapping_add_signed(delta);
        game.set_u16(at::BACK_SCROLL_Y, value);
        let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
        if !game.quest().has_distant_backdrop(screen) {
            game.set_u16(at::FRONT_SCROLL_Y, value);
        }
        if counter >= threshold {
            game.set_u16(
                at::LINK_Y_COORD,
                game.get_u16(at::LINK_Y_COORD).wrapping_add_signed(delta),
            );
        }
        if value != game.get_u16(at::UP_DOWN_SCROLL_TARGET + transition * 2) {
            return value;
        }
        if transition == 0 {
            game.set_u16(at::BACK_SCROLL_Y, value.wrapping_sub(2));
        }
        let coordinate = game.get_u16(at::LINK_Y_COORD) & !7;
        game.set_u16(at::LINK_Y_COORD, coordinate);
        let high = coordinate
            .wrapping_add_signed(camera_delta)
            .wrapping_add(11);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, high);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW, high.wrapping_add(2));
        game.set_u16(at::OVERWORLD_UNK1, 0);
        game.set_u16(at::OVERWORLD_UNK1 + 2, 0);
    } else {
        game.set_u8(at::CAMERA_STEP + 1, delta as u8);
        value = game.get_u16(at::BACK_SCROLL_X).wrapping_add_signed(delta);
        game.set_u16(at::BACK_SCROLL_X, value);
        let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
        if !game.quest().has_distant_backdrop(screen) {
            game.set_u16(at::FRONT_SCROLL_X, value);
        }
        if counter >= threshold {
            game.set_u16(
                at::LINK_X_COORD,
                game.get_u16(at::LINK_X_COORD).wrapping_add_signed(delta),
            );
        }
        if value != game.get_u16(at::UP_DOWN_SCROLL_TARGET + transition * 2) {
            return value;
        }
        let coordinate = game.get_u16(at::LINK_X_COORD) & !7;
        game.set_u16(at::LINK_X_COORD, coordinate);
        let high = coordinate
            .wrapping_add_signed(camera_delta)
            .wrapping_add(11);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4, high);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, high.wrapping_add(2));
        game.set_u16(at::OVERWORLD_UNK1 + 4, 0);
        game.set_u16(at::OVERWORLD_UNK1 + 6, 0);
    }
    let area_delta = [-8i16, 8, -1, 1][transition];
    let area = game
        .get_u16(at::CURRENT_AREA_OF_PLAYER)
        .wrapping_shr(1)
        .wrapping_add_signed(area_delta);
    let big = game.get_u16(at::OVERWORLD_AREA_IS_BIG) != 0;
    set_camera_boundaries(game, big, usize::from(area));
    game.set_u8(at::FLAG_OVERWORLD_AREA_DID_CHANGE, 1);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    game.set_u8(at::TRANSITION_COUNTER, 0);
    initialize_sprite_slots(game);
    value
}

pub fn finalize_entry_onto_screen(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut operate_camera_scroll: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    let direction = usize::from(game.get_u8(at::TRANSITION_DIRECTION));
    let mut coordinate = if direction & 1 != 0 { 2i32 } else { -2 };
    if direction & 2 != 0 {
        coordinate += i32::from(game.get_u16(at::LINK_X_COORD));
        game.set_u16(at::LINK_X_COORD, coordinate as u16);
    } else {
        coordinate += i32::from(game.get_u16(at::LINK_Y_COORD));
        game.set_u16(at::LINK_Y_COORD, coordinate as u16);
    }
    if coordinate & 0xfe == [0xe0i32, 8, 0xe0, 0x10][direction] {
        game.set_u8(at::SUBMODULE_INDEX, 0);
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
        let music = game.get_u8(at::OVERWORLD_MUSIC + screen);
        game.set_u8(at::SOUND_EFFECT_AMBIENT, music >> 4);
        if game.get_u8(at::MUSIC_UNK1) == 0xf1 {
            game.set_u8(at::MUSIC_CONTROL, music & 0x0f);
        }
    }
    operate_camera_scroll(game);
    if game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) != 0 {
        handle_map_scroll(game, assets);
    }
}

pub fn overworld_func1f(
    game: &mut Game<'_>,
    mut handle_moving_animation: impl FnMut(&mut Game<'_>),
    mut operate_camera_scroll: impl FnMut(&mut Game<'_>),
) {
    handle_moving_animation(game);
    let direction = game.get_u8(at::TRANSITION_DIRECTION);
    let velocity = if direction & 1 != 0 { 1i8 } else { -1 };
    if direction & 2 != 0 {
        game.set_u16(
            at::LINK_X_COORD,
            game.get_u16(at::LINK_X_COORD)
                .wrapping_add_signed(i16::from(velocity)),
        );
        game.set_u8(at::LINK_X_VEL, velocity as u8);
    } else {
        game.set_u16(
            at::LINK_Y_COORD,
            game.get_u16(at::LINK_Y_COORD)
                .wrapping_add_signed(i16::from(velocity)),
        );
        game.set_u8(at::LINK_Y_VEL, velocity as u8);
    }
    let countdown = game.get_u8(at::OW_COUNTDOWN_TRANSITION).wrapping_sub(1);
    game.set_u8(at::OW_COUNTDOWN_TRANSITION, countdown);
    if countdown == 0 {
        game.set_u8(at::MAIN_MODULE_INDEX, 9);
        game.set_u8(at::SUBMODULE_INDEX, 0);
        game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    }
    operate_camera_scroll(game);
}

pub fn load_ambient_overlay(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    load_map_data: bool,
    mut draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    let saved_source = game.get_u16(at::MAP16_LOAD_SRC_OFF);
    let saved_destination = game.get_u16(at::MAP16_LOAD_DST_OFF);
    let saved_var2 = game.get_u16(at::MAP16_LOAD_VAR2);
    let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
    if assets.overworld_map_is_small()[screen] != 0 {
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x390);
        game.set_u16(at::MAP16_LOAD_VAR2, 0x1f);
        game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
    }
    if load_map_data {
        draw_quadrants_and_overlays(game);
    }
    let source = game.bytes_at(at::DUNG_BG2, 0x2001).to_vec();
    map16_to_map8(game, assets, &source, 0);
    game.set_u16(at::MAP16_LOAD_VAR2, saved_var2);
    game.set_u16(at::MAP16_LOAD_DST_OFF, saved_destination);
    game.set_u16(at::MAP16_LOAD_SRC_OFF, saved_source);
    game.set_u8(at::PENDING_PICTURE_JOB, 4);
    game.set_u8(at::HOLD_SCREEN_UPDATES, 4);
    game.set_u8(
        at::SUBMODULE_INDEX,
        game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
    );
    game.set_u8(at::BRIGHTNESS, 0);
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

pub fn module08_load_and_advance(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    load_and_build_screen(game, assets, draw_quadrants_and_overlays);
    game.set_u8(at::MAIN_MODULE_INDEX, 16);
    game.set_u8(at::SUBMODULE_INDEX, 0);
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
}

pub fn initialize_mirror_raster(game: &mut Game<'_>, mut line_effect: impl FnMut(LineEffect)) {
    game.set_u8(at::RASTER_EFFECTS, 0);
    for offset in [0, 10, 12, 14, 16] {
        game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + offset, 0);
    }
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 20, 8);
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 22, 8);
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 18, 21);
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 2, (-0x200i16) as u16);
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 4, 0x200);
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 6, (-0x40i16) as u16);
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 8, 0x40);
    line_effect(LineEffect::Ripple);
    let horizontal_scroll = game.get_u16(at::BACK_SCROLL_X);
    for scanline in 0..240 {
        game.set_u16(at::RASTER_LINES + scanline * 2, horizontal_scroll);
    }
    game.set_u8(at::RASTER_EFFECTS, 0xc0);
}

fn shift_mirror_raster_table(game: &mut Game<'_>) {
    let mut y = 232usize;
    loop {
        let value = game.get_u16(at::RASTER_LINES + (y - 8) * 2);
        for offset in [0, 2, 4, 6] {
            game.set_u16(at::RASTER_LINES + (y + offset) * 2, value);
        }
        y -= 8;
        if y == 0 {
            break;
        }
    }
}

pub fn mirror_warp_build_waving_raster_table(
    game: &mut Game<'_>,
    mut run_animation_submodules: impl FnMut(&mut Game<'_>),
) {
    run_animation_submodules(game);
    if game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
        return;
    }
    shift_mirror_raster_table(game);
    let phase = usize::from(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE) >> 1);
    let bound = i32::from(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 2 + phase * 2));
    let mut t = i32::from(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 12))
        + i32::from(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 6 + phase * 2));
    if (((t - bound) ^ bound) & 0x8000) == 0 {
        t = bound;
        game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 10, 0);
        game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 14, 0);
        game.set_u16(
            at::STAR_SHAPED_SWITCHES_TILE,
            game.get_u16(at::STAR_SHAPED_SWITCHES_TILE) ^ 2,
        );
    }
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 12, t as u16);
    t += i32::from(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 14));
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 14, (t & 0xff) as u16);
    if t & 0x8000 != 0 {
        t |= 0xff;
    } else {
        t &= !0xff;
    }
    t = i32::from(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 10))
        + i32::from((t as u16).swap_bytes());
    game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 10, t as u16);
    if game.get_u16(at::PALETTE_FILTER_COUNTDOWN) >= 0x30 && t & !7 == 0 {
        game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 2, (-0x100i16) as u16);
        game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 4, 0x100);
        game.set_u8(
            at::SUBSUBMODULE_INDEX,
            game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
        );
        t = 0;
    }
    let value = (t + i32::from(game.get_u16(at::BACK_SCROLL_X))) as u16;
    for index in [0, 2, 4, 6] {
        game.set_u16(at::RASTER_LINES + index * 2, value);
    }
}

pub fn mirror_warp_build_dewaving_raster_table(
    game: &mut Game<'_>,
    mut run_animation_submodules: impl FnMut(&mut Game<'_>),
    mut set_fixed_color_and_scroll: impl FnMut(&mut Game<'_>),
) {
    run_animation_submodules(game);
    if game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
        return;
    }
    shift_mirror_raster_table(game);
    let value = [0xc0usize, 0xc8, 0xd0, 0xd8]
        .into_iter()
        .fold(0, |value, index| {
            value | game.get_u16(at::RASTER_LINES + index * 2)
        });
    if value != game.get_u16(at::BACK_SCROLL_X) {
        return;
    }
    game.set_u8(at::RASTER_EFFECTS, 0);
    game.set_u8(
        at::SUBSUBMODULE_INDEX,
        game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
    );
    set_fixed_color_and_scroll(game);
    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX) & 0x7f;
    if !game.quest().has_distant_backdrop(screen) {
        let horizontal = game.get_u16(at::BACK_SCROLL_X);
        game.set_u16(at::FRONT_SCROLL_X, horizontal);
        game.set_u16(at::FRONT_SCROLL_X_SHOWN, horizontal);
        game.set_u16(at::BACK_SCROLL_X_SHOWN, horizontal);
        let vertical = game.get_u16(at::BACK_SCROLL_Y);
        game.set_u16(at::FRONT_SCROLL_Y, vertical);
        game.set_u16(at::FRONT_SCROLL_Y_SHOWN, vertical);
        game.set_u16(at::BACK_SCROLL_Y_SHOWN, vertical);
    }
}

#[allow(clippy::too_many_arguments)]
pub fn module09_mirror_warp(
    game: &mut Game<'_>,
    mut initialize_raster: impl FnMut(&mut Game<'_>),
    mut initialize_white_filter: impl FnMut(&mut Game<'_>),
    mut load_gfx_and_screen_size: impl FnMut(&mut Game<'_>),
    mut build_waving_table: impl FnMut(&mut Game<'_>),
    mut build_dewaving_table: impl FnMut(&mut Game<'_>),
    mut finalize_destination: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(
        at::HOLD_SCREEN_UPDATES,
        game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
    );
    match game.get_u8(at::SUBSUBMODULE_INDEX) {
        0 => {
            if game.get_u8(at::OVERWORLD_SCREEN_INDEX) >= 0x80 {
                game.set_u8(at::SUBMODULE_INDEX, 0);
                game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                game.set_u8(at::OVERWORLD_MAP_STATE, 0);
                return;
            }
            let song = game.quest().song_for(Moment::ChangingWorlds);
            game.set_u8(at::MUSIC_CONTROL, song);
            game.set_u8(at::FLAG_OVERWORLD_AREA_DID_CHANGE, 8);
            game.set_u8(at::COUNTDOWN_FOR_BLINK, 0x90);
            initialize_raster(game);
            let world = game.world_state().world ^ 0x40;
            game.world_state_mut().world = world;
            game.set_u16(at::AREA_PUZZLE_PROGRESS, 0);
            let screen = (game.get_u8(at::OVERWORLD_SCREEN_INDEX) & 0x3f) | world;
            game.set_u8(at::OVERWORLD_SCREEN_INDEX, screen);
            game.set_u8(at::OVERWORLD_AREA_INDEX, screen);
            game.set_u8(at::OVERWORLD_MAP_STATE, 0);
            initialize_white_filter(game);
            load_gfx_and_screen_size(game);
            game.set_u8(
                at::SUBSUBMODULE_INDEX,
                game.get_u8(at::SUBSUBMODULE_INDEX).wrapping_add(1),
            );
        }
        1 => {
            game.set_u8(at::SUBSUBMODULE_INDEX, 2);
            game.set_u8(at::RASTER_EFFECTS, 0xc0);
            build_waving_table(game);
        }
        2 => build_waving_table(game),
        3 => build_dewaving_table(game),
        _ => finalize_destination(game),
    }
}

pub fn mirror_warp_finalize_and_load_destination(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut reset_raster_and_iris: impl FnMut(&mut Game<'_>),
    mut reload_previously_loaded_sheets: impl FnMut(&mut Game<'_>),
) {
    reset_raster_and_iris(game);
    game.set_u8(at::PALETTE_FILTER_COUNTDOWN, 0);
    game.set_u8(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
    reload_previously_loaded_sheets(game);
    set_song_list(game, assets);
    game.set_u8(at::RASTER_EFFECTS, 0x80);
    let music =
        game.get_u8(at::OVERWORLD_MUSIC + usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX)));
    game.set_u8(at::MUSIC_CONTROL, music & 0x0f);
    game.set_u8(at::SOUND_EFFECT_AMBIENT, music >> 4);
    let screen = game.get_u8(at::OVERWORLD_SCREEN_INDEX);
    if let Some(song) = game.quest().song_on_landing(game.memory(), screen) {
        game.set_u8(at::MUSIC_CONTROL, song);
    }
    game.set_u8(at::SAVED_MODULE_FOR_MENU, game.get_u8(at::SUBMODULE_INDEX));
    game.set_u8(at::SUBMODULE_INDEX, 0);
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    game.set_u8(at::OVERWORLD_MAP_STATE, 0);
    game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
}

pub fn draw_screen_at_current_mirror_position(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut draw_quadrants_and_overlays: impl FnMut(&mut Game<'_>),
) {
    let source = game.get_u16(at::MAP16_LOAD_SRC_OFF);
    let destination = game.get_u16(at::MAP16_LOAD_DST_OFF);
    let variable = game.get_u16(at::MAP16_LOAD_VAR2);
    let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
    if assets.overworld_map_is_small()[screen] != 0 {
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x390);
        game.set_u16(
            at::MAP16_LOAD_VAR2,
            (0x390u16.wrapping_sub(0x400) & 0xf80) >> 7,
        );
        game.set_u16(
            at::MAP16_LOAD_DST_OFF,
            (0x390u16.wrapping_sub(0x10) & 0x3e) >> 1,
        );
    }
    draw_quadrants_and_overlays(game);
    if game.get_u8(at::SUBMODULE_INDEX) == 44 {
        recover_mirror_bonk_changed_tiles(game);
    }
    game.set_u16(at::MAP16_LOAD_VAR2, variable);
    game.set_u16(at::MAP16_LOAD_DST_OFF, destination);
    game.set_u16(at::MAP16_LOAD_SRC_OFF, source);
}

#[allow(clippy::too_many_arguments)]
pub fn mirror_warp_load_sprites_and_colors(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    mut load_screen_palette_set: impl FnMut(&mut Game<'_>),
    mut load_palettes: impl FnMut(&mut Game<'_>, u8, u8),
    mut apply_special_overworld_palette: impl FnMut(&mut Game<'_>),
    mut reset_sprites: impl FnMut(&mut Game<'_>),
    mut reload_overworld_sprites: impl FnMut(&mut Game<'_>),
    mut reset_link_items: impl FnMut(&mut Game<'_>),
    mut reset_torch_background_and_player: impl FnMut(&mut Game<'_>),
    mut initialize_mirror_portal: impl FnMut(&mut Game<'_>),
) {
    game.set_u8(at::COUNTDOWN_FOR_BLINK, 0x90);
    let source_offset = game.get_u16(at::MAP16_LOAD_SRC_OFF);
    let destination_offset = game.get_u16(at::MAP16_LOAD_DST_OFF);
    let variable = game.get_u16(at::MAP16_LOAD_VAR2);
    let screen = usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX));
    if assets.overworld_map_is_small()[screen] != 0 {
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x390);
        game.set_u16(at::MAP16_LOAD_VAR2, 0x1f);
        game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
    }
    let source = game.bytes_at(at::DUNG_BG2, 0x2001).to_vec();
    map16_to_map8(game, assets, &source, 0);
    game.set_u16(at::MAP16_LOAD_VAR2, variable);
    game.set_u16(at::MAP16_LOAD_DST_OFF, destination_offset);
    game.set_u16(at::MAP16_LOAD_SRC_OFF, source_offset);
    load_screen_palette_set(game);
    let background = assets.background_palettes()[screen];
    let sprites = game.get_u8(at::OVERWORLD_SPRITE_PALETTES + screen);
    load_palettes(game, background, sprites);
    apply_special_overworld_palette(game);
    set_fixed_color_and_scroll(game);
    if game
        .quest()
        .has_distant_backdrop(game.get_u8(at::OVERWORLD_SCREEN_INDEX))
    {
        game.set_u8(at::BLEND_LAYERS, 1);
    }
    for index in 0..96 {
        game.set_u16(at::MAIN_PALETTE_BUFFER + (32 + index) * 2, 0x7fff);
    }
    game.set_u16(at::MAIN_PALETTE_BUFFER, 0x7fff);
    if game
        .quest()
        .warp_clears_backdrop(game.get_u16(at::OVERWORLD_SCREEN_INDEX))
    {
        game.set_u16(at::MAIN_PALETTE_BUFFER, 0);
        game.set_u16(at::MAIN_PALETTE_BUFFER + 32 * 2, 0);
    }
    reset_sprites(game);
    reload_overworld_sprites(game);
    reset_link_items(game);
    reset_torch_background_and_player(game);
    game.set_u8(at::LINK_PLAYER_HANDLER_STATE, 20);
    if game.get_u16(at::OVERWORLD_SCREEN_INDEX) & 0x40 == 0 {
        initialize_mirror_portal(game);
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
    let destination = at::TILE_EDITS + usize::from(game.get_u16(at::TILE_EDITS_LENGTH));
    if game.memory().current_land().is_some() {
        // The land is drawn from its own pictures.
        game.set_u16(destination, 0xffff);
        return;
    }
    let source = &assets.map16_to_map8()[usize::from(value) * 4..][..4];
    game.set_u16(destination, canvas_address.swap_bytes());
    game.set_u16(destination + 2, 0x300);
    game.set_u16(destination + 4, source[0]);
    game.set_u16(destination + 6, source[1]);
    game.set_u16(
        destination + 8,
        canvas_address.wrapping_add(0x20).swap_bytes(),
    );
    game.set_u16(destination + 10, 0x300);
    game.set_u16(destination + 12, source[2]);
    game.set_u16(destination + 14, source[3]);
    game.set_u16(destination + 16, 0xffff);
    let offset = game.get_u16(at::TILE_EDITS_LENGTH).wrapping_add(16);
    game.set_u16(at::TILE_EDITS_LENGTH, offset);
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
    game.set_u16(at::AREA_LINK_X, x);
    game.set_u16(at::AREA_LINK_Y, y);
}

pub fn bomb_tile(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    x: u16,
    y: u16,
    mut spawn_smashed_terrain: impl FnMut(&mut Game<'_>, u8, u16, u16),
) {
    let vertical = y.wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_Y);
    let horizontal = (x >> 3).wrapping_sub(game.get_u16(at::OVERWORLD_OFFSET_BASE_X))
        & game.get_u16(at::OVERWORLD_OFFSET_MASK_X);
    let position = vertical.wrapping_shl(3).wrapping_add(horizontal);
    if !game
        .quest()
        .bomb_follower(game.get_u8(at::FOLLOWER_INDICATOR))
    {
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
            game.set_u8(at::PENDING_MAP_STRIPES, 1);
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
        game.set_u8(at::PENDING_MAP_STRIPES, 1);
        let screen = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX));
        game.set_u8(
            at::SAVE_OW_EVENT_INFO + screen,
            game.get_u8(at::SAVE_OW_EVENT_INFO + screen) | 2,
        );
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
    game.set_u8(at::PENDING_MAP_STRIPES, 1);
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
    game.set_u16(at::BIG_ROCK_STARTING_ADDRESS, base);
    game.set_u16(at::DOOR_OPEN_CLOSED_COUNTER, 40);
    game.set_u16(at::WORK, point.y);
    game.set_u16(at::WORK + 2, point.x);
    let secret = reveal_secret(game, assets, base);
    point.y = game.get_u16(at::WORK);
    point.x = game.get_u16(at::WORK + 2);
    if secret == 0xffff {
        let screen = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX));
        game.set_u8(
            at::SAVE_OW_EVENT_INFO + screen,
            game.get_u8(at::SAVE_OW_EVENT_INFO + screen) | 0x20,
        );
        game.set_u8(at::SOUND_EFFECT_2, 27);
        game.set_u16(at::DOOR_OPEN_CLOSED_COUNTER, 80);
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
    let saved_y = game.get_u16(at::LINK_Y_COORD);
    if down_one_tile {
        game.set_u16(at::LINK_Y_COORD, saved_y.wrapping_add(8));
    }
    let (position, point) = get_link_map16_coords(game);
    game.set_u16(at::LINK_Y_COORD, saved_y);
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
    game.set_u8(at::DUNG_SECRETS_UNK1, 0);
    if let Some(secret) = game.memory().land_secret(position) {
        game.set_u8(at::DUNG_SECRETS_UNK1, secret);
        adjust_secret_for_powder(game);
        return 0;
    }
    let screen = usize::from(game.get_u16(at::OVERWORLD_SCREEN_INDEX));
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
        game.set_u8(
            at::DUNG_SECRETS_UNK1,
            game.get_u8(at::DUNG_SECRETS_UNK1) | data,
        );
    }
    if data < 0x80 {
        adjust_secret_for_powder(game);
        return 0;
    }
    game.set_u8(at::DUNG_SECRETS_UNK1, 0xff);
    if data != 0x84 && game.get_u8(at::SAVE_OW_EVENT_INFO + screen) & 2 == 0 {
        if game.quest().secret_needs_bomb_follower(screen)
            && !game
                .quest()
                .bomb_follower(game.get_u8(at::FOLLOWER_INDICATOR))
        {
            adjust_secret_for_powder(game);
            return 0;
        }
        game.set_u8(at::SOUND_EFFECT_2, 0x1b);
    } else if data == 0x82 && game.get_u8(at::ENHANCED_FEATURES + 1) & 0x10 != 0 {
        game.set_u8(at::SOUND_EFFECT_2, 0x1b);
    }
    adjust_secret_for_powder(game);
    [0xdcc, 0x212, 0xffff, 0xdb4][usize::from((data & 0x0f) >> 1)]
}

pub fn adjust_secret_for_powder(game: &mut Game<'_>) {
    if game.get_u8(at::LINK_ITEM_IN_HAND) & 0x40 != 0 {
        game.set_u16(at::DUNG_SECRETS_UNK1, 4);
    }
}

pub fn recover_mirror_bonk_changed_tiles(game: &mut Game<'_>) {
    let count = usize::from(game.get_u16(at::NUM_MEMORIZED_TILES) >> 1);
    for index in 0..count {
        let position = usize::from(game.get_u16(at::MEMORIZED_TILE_ADDR + index * 2));
        let value = game.get_u16(at::MEMORIZED_TILE_VALUE + index * 2);
        OVERWORLD_MAP16.write_at_byte(game, TileByteOffset::new(position), value);
    }
}

pub fn decompress_enemy_damage_subclasses(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    let compressed = assets.enemy_damage_data();
    game.bytes_at_mut(at::ENEMY_DAMAGE_SCRATCH, compressed.len())
        .copy_from_slice(compressed);
    // C reads 0x800 bytes from scratch even when the asset payload is shorter.
    // The remaining bytes retain their previous memory contents.
    for index in 0..0x800 {
        let packed = game.get_u8(at::ENEMY_DAMAGE_SCRATCH + index);
        game.set_u8(at::ENEMY_DAMAGE_DATA + index * 2, packed >> 4);
        game.set_u8(at::ENEMY_DAMAGE_DATA + index * 2 + 1, packed & 0x0f);
    }
}

pub fn set_camera_boundaries(game: &mut Game<'_>, big: bool, area: usize) {
    let size = usize::from(big);
    let y_start = game.quest().world_layout().origin_y[area];
    let x_start = game.quest().world_layout().origin_x[area];
    game.set_u16(at::ROOM_BOUNDS_Y, y_start);
    game.set_u16(
        at::ROOM_BOUNDS_Y + 2,
        y_start.wrapping_add([0x11e, 0x31e][size]),
    );
    game.set_u16(at::ROOM_BOUNDS_Y + 4, x_start);
    game.set_u16(
        at::ROOM_BOUNDS_Y + 6,
        x_start.wrapping_add([0x100, 0x300][size]),
    );
    let up_down = game.quest().world_layout().scroll_y[area];
    let left_right = game.quest().world_layout().scroll_x[area];
    game.set_u16(at::UP_DOWN_SCROLL_TARGET, up_down);
    game.set_u16(
        at::UP_DOWN_SCROLL_TARGET_END,
        up_down.wrapping_add([0x2e0, 0x4e0][size]),
    );
    game.set_u16(at::LEFT_RIGHT_SCROLL_TARGET, left_right);
    game.set_u16(
        at::LEFT_RIGHT_SCROLL_TARGET_END,
        left_right.wrapping_add([0x300, 0x500][size]),
    );
}

/// Apply the lasting change made to the current overworld screen, if any.
pub fn overworld_load_event_overlay(game: &mut Game<'_>) {
    let screen = game.get_u16(at::OVERWORLD_SCREEN_INDEX);
    let quest = game.quest();
    quest.draw_lasting_change(game.bytes_mut(), screen);
}

// Source-shaped entry points retained for one-to-one coverage of overworld.c.
// Several of these were originally folded into direction-parameterized helpers;
// keeping the wrappers makes the correspondence auditable without duplicating
// their behavior.

#[must_use]
pub fn get_map8to_tile_attr(assets: &impl OverworldAssets) -> &[u8] {
    assets.map8_tile_attributes()
}

#[must_use]
pub fn get_map16to_map8_table(assets: &impl OverworldAssets) -> &[u16] {
    assets.map16_to_map8()
}

pub fn build_full_stripe_during_transition_north(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    build_full_stripe_during_transition(game, assets, destination, 8)
}
pub fn build_full_stripe_during_transition_south(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    build_full_stripe_during_transition(game, assets, destination, 4)
}
pub fn build_full_stripe_during_transition_west(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    build_full_stripe_during_transition(game, assets, destination, 2)
}
pub fn build_full_stripe_during_transition_east(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    build_full_stripe_during_transition(game, assets, destination, 1)
}

pub fn check_for_newly_loaded_map_areas_north(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    check_for_newly_loaded_map_area(game, assets, destination, 8)
}
pub fn check_for_newly_loaded_map_areas_south(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    check_for_newly_loaded_map_area(game, assets, destination, 4)
}
pub fn check_for_newly_loaded_map_areas_west(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    check_for_newly_loaded_map_area(game, assets, destination, 2)
}
pub fn check_for_newly_loaded_map_areas_east(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    destination: Field,
) -> Field {
    check_for_newly_loaded_map_area(game, assets, destination, 1)
}

fn create_initial_screen_view(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    small: bool,
    direction: u8,
) {
    game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, direction);
    match (small, direction) {
        (false, 8) => {
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_add(0x380),
            );
            game.set_u16(at::MAP16_LOAD_VAR2, 31);
            trigger_and_finish_map_load_stripe_y(game, assets, 7);
        }
        (false, 4) => {
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                (game.get_u16(at::MAP16_LOAD_SRC_OFF) & 0x7f).wrapping_add(0x780),
            );
            game.set_u16(at::MAP16_LOAD_VAR2, 7);
            trigger_and_finish_map_load_stripe_y(game, assets, 8);
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0xb80),
            );
        }
        (false, 2) => {
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_add(14),
            );
            game.set_u16(at::MAP16_LOAD_DST_OFF, 31);
            trigger_and_finish_map_load_stripe_x(game, assets, 7);
        }
        (false, 1) => {
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF)
                    .wrapping_sub(0x60)
                    .wrapping_add(0x1e),
            );
            game.set_u16(at::MAP16_LOAD_DST_OFF, 7);
            trigger_and_finish_map_load_stripe_x(game, assets, 8);
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x2e),
            );
        }
        (true, 8) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x700),
            );
            game.set_u16(
                at::MAP16_LOAD_DST_SAVED,
                game.get_u16(at::MAP16_LOAD_DST_OFF),
            );
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, 10);
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x1390);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
            game.set_u16(at::MAP16_LOAD_VAR2, 31);
            trigger_and_finish_map_load_stripe_y(game, assets, 7);
        }
        (true, 4) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                u16::from(game.get_u8(at::MAP16_LOAD_SRC_OFF)),
            );
            game.set_u16(
                at::MAP16_LOAD_DST_SAVED,
                game.get_u16(at::MAP16_LOAD_DST_OFF),
            );
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, 24);
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x790);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
            game.set_u16(at::MAP16_LOAD_VAR2, 7);
            trigger_and_finish_map_load_stripe_y(game, assets, 8);
            game.set_u16(
                at::MAP16_LOAD_VAR2,
                game.get_u16(at::MAP16_LOAD_VAR2).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0xb80),
            );
        }
        (true, 2) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x20),
            );
            game.set_u16(at::MAP16_LOAD_DST_SAVED, 8);
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, game.get_u16(at::MAP16_LOAD_VAR2));
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x44e);
            game.set_u16(at::MAP16_LOAD_VAR2, 0);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 31);
            trigger_and_finish_map_load_stripe_x(game, assets, 7);
        }
        (true, 1) => {
            game.set_u16(
                at::ORANGE_BLUE_BARRIER_STATE,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x60),
            );
            game.set_u16(at::MAP16_LOAD_DST_SAVED, 0x18);
            game.set_u16(at::MAP16_LOAD_VAR2_SAVED, game.get_u16(at::MAP16_LOAD_VAR2));
            game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x41e);
            game.set_u16(at::MAP16_LOAD_VAR2, 0);
            game.set_u16(at::MAP16_LOAD_DST_OFF, 7);
            trigger_and_finish_map_load_stripe_x(game, assets, 8);
            game.set_u16(
                at::MAP16_LOAD_DST_OFF,
                game.get_u16(at::MAP16_LOAD_DST_OFF).wrapping_add(9) & 0x1f,
            );
            game.set_u16(
                at::MAP16_LOAD_SRC_OFF,
                game.get_u16(at::MAP16_LOAD_SRC_OFF).wrapping_sub(0x2e),
            );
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

pub fn mirror_bonk_recover_changed_tiles(game: &mut Game<'_>) {
    recover_mirror_bonk_changed_tiles(game);
}
pub fn sprite_load_graphics_properties(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    load_sprite_graphics_properties(game, assets);
}
pub fn sprite_load_graphics_properties_light_world_only(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    load_sprite_graphics_properties_light_world_only(game, assets);
}
pub fn overworld_finish_trans_gfx(game: &mut Game<'_>) {
    finish_transition_gfx(game);
}
pub fn overworld_set_fixed_col_and_scroll(game: &mut Game<'_>) {
    set_fixed_color_and_scroll(game);
}
pub fn overworld_load_bird_travel_pos(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    index: u8,
    load_gfx: impl FnMut(&mut Game<'_>),
    reset_sprites: impl FnMut(&mut Game<'_>),
    reload_sprites: impl FnMut(&mut Game<'_>),
    reset_torch: impl FnMut(&mut Game<'_>),
) {
    load_bird_travel_position(
        game,
        assets,
        usize::from(index),
        load_gfx,
        reset_sprites,
        reload_sprites,
        reset_torch,
    );
}

pub fn overworld_do_map_update32x32(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    update_map_32x32(game, assets);
}
pub fn overworld_do_map_update32x32_b(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    update_map_32x32_b(game, |game| update_map_32x32(game, assets));
}
pub fn overworld_do_map_update32x32_conditional(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    update_map_32x32_conditional(game, |game| update_map_32x32(game, assets));
}

pub fn overworld_lifting_small_obj(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    a: u16,
    position: u16,
    y: u16,
    point: Point16U,
) -> u8 {
    lift_small_overworld_object(game, assets, a, position, y, point)
}

pub fn module08_02_load_and_advance(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    module08_load_and_advance(game, assets, |game| {
        draw_quadrants_and_overlays(game, assets, overworld_load_event_overlay);
    });
}

pub fn module09_00_player_control(game: &mut Game<'_>, hooks: &mut impl PlayerControlHooks) {
    module09_player_control(game, hooks);
}
pub fn module09_09_open_big_door_from_exiting(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    open_big_door_from_exit(game, |game| {
        update_map_32x32_conditional(game, |game| update_map_32x32(game, assets));
    });
}
pub fn module09_0a_walk_from_exiting_facing_down(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
    animate: impl FnMut(&mut Game<'_>),
) {
    walk_from_exit_facing_down(game, assets, animate);
}
pub fn module09_0b_walk_from_exiting_facing_up(
    game: &mut Game<'_>,
    animate: impl FnMut(&mut Game<'_>),
) {
    walk_from_exit_facing_up(game, animate);
}
pub fn module09_2a_recover_from_drowning(
    game: &mut Game<'_>,
    scroll: impl FnMut(&mut Game<'_>),
    recover: impl FnMut(&mut Game<'_>),
) {
    module09_recover_from_drowning(game, scroll, recover);
}
pub fn module09_2e_whirlpool(
    game: &mut Game<'_>,
    blue: impl FnMut(&mut Game<'_>),
    isolate: impl FnMut(&mut Game<'_>),
) {
    module09_whirlpool(game, blue, isolate);
}
pub fn module10_00_open_iris(game: &mut Game<'_>, spotlight: impl FnMut(&mut Game<'_>)) {
    module10_open_iris(game, spotlight);
}
pub fn open_spotlight_next2(
    game: &mut Game<'_>,
    blank: impl FnMut(&mut Game<'_>),
    reset: impl FnMut(&mut Game<'_>),
) {
    open_spotlight_next(game, blank, reset);
}
pub fn overworld_mosaic_transition_load_sprite_graphics_and_set_mosaic(
    game: &mut Game<'_>,
    load: impl FnMut(&mut Game<'_>),
) {
    mosaic_transition_load_sprite_graphics(game, load);
}
pub fn overworld_overlay_handle_rain(game: &mut Game<'_>) {
    handle_rain_overlay(game);
}
pub fn overworld_load_overlays2(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    load_overlays_inner(game, |game| load_overworld_overlay(game, assets));
}
pub fn scroll_and_check_for_sow_exit(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    scroll_and_check_for_special_overworld_exit(game, assets);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_state::GameState;
    use crate::z3_mapping::OriginalPlace;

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

    #[derive(Default)]
    struct RecordingPlayerHooks(Vec<&'static str>);

    impl PlayerControlHooks for RecordingPlayerHooks {
        fn did_press_map(&mut self, _: &mut Game<'_>) -> bool {
            false
        }
        fn display_select_menu(&mut self, _: &mut Game<'_>) {
            self.0.push("menu");
        }
        fn handle_item_switch_inputs(&mut self, _: &mut Game<'_>) {
            self.0.push("item");
        }
        fn animate_entrance(&mut self, _: &mut Game<'_>) {
            self.0.push("animate");
        }
        fn link_main(&mut self, _: &mut Game<'_>) {
            self.0.push("link");
        }
        fn super_bomb_indicator(&mut self, _: &mut Game<'_>) {
            self.0.push("bomb");
        }
        fn load_chr_half_slot(&mut self, _: &mut Game<'_>) {
            self.0.push("chr");
        }
        fn operate_camera_scroll(&mut self, _: &mut Game<'_>) {
            self.0.push("camera");
        }
        fn use_entrance(&mut self, _: &mut Game<'_>) {
            self.0.push("entrance");
        }
        fn animate_dark_world_palette(&mut self, _: &mut Game<'_>) {
            self.0.push("palette");
        }
        fn handle_transitions(&mut self, _: &mut Game<'_>) {
            self.0.push("transitions");
        }
        fn scroll_and_check_special_exit(&mut self, _: &mut Game<'_>) {
            self.0.push("special");
        }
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

    #[test]
    fn fixed_entrance_pairs_match_as_pairs_only() {
        assert!(lookup_in_ow_entrance_tab(0xfe, 0x14a));
        assert!(lookup_in_ow_entrance_tab(0x177, 0x167));
        assert!(!lookup_in_ow_entrance_tab(0xfe, 0x167));
    }

    #[test]
    fn dynamic_entrance_search_prefers_highest_index() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::OVERWORLD_AREA_INDEX, 3);
        let mut data = assets();
        data.areas[4] = 3;
        data.positions[4] = 0xbeef;
        data.areas[128] = 3;
        data.positions[128] = 0xbeef;
        assert_eq!(lookup_in_ow_entrance_tab2(&game, &data, 0xbeef), Some(128));
    }

    #[test]
    fn special_area_caches_current_world_and_loads_signed_destination_tables() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut data = assets();
        let index = 3usize;
        data.special_direction[index] = 6;
        data.special_sprite_gfx[index] = 0x45;
        data.special_aux_gfx[index] = 0x67;
        data.special_bg_palette[index] = 0x12;
        data.special_sprite_palette[index] = 0x34;
        data.special_top[index] = 0x1111;
        data.special_bottom[index] = 0x2222;
        data.special_left[index] = 0x3333;
        data.special_right[index] = 0x4444;
        data.special_targets[0][index] = -1;
        data.special_targets[1][index] = -2;
        data.special_targets[2][index] = 0x1234;
        data.special_targets[3][index] = -0x1234;
        data.special_left_edge[index] = 0x2a8;

        for (word, value) in [
            (at::OVERWORLD_AREA_INDEX, 0x10),
            (at::VISIBLE_LAYERS, 0x1514),
            (at::BACK_SCROLL_Y, 0x2020),
            (at::BACK_SCROLL_X, 0x3030),
            (at::LINK_Y_COORD, 0x4040),
            (at::LINK_X_COORD, 0x5050),
            (at::OVERWORLD_SCREEN_INDEX, 0x60),
            (at::MAP16_LOAD_SRC_OFF, 0x7070),
            (at::CAMERA_Y_COORD_SCROLL_LOW, 0x8080),
            (at::CAMERA_Y_COORD_SCROLL_LOW + 4, 0x9090),
        ] {
            game.set_u16(word, value);
        }
        for offset in (0..8).step_by(2) {
            game.set_u16(at::ROOM_BOUNDS_Y + offset, 0xa000 + offset as u16);
            game.set_u16(at::UP_DOWN_SCROLL_TARGET + offset, 0xb000 + offset as u16);
            game.set_u16(at::OVERWORLD_UNK1 + offset, 0xc000 + offset as u16);
        }
        game.set_u8(at::AUX_TILE_THEME, 0xd0);
        game.set_u8(at::MAIN_TILE_THEME_INDEX, 0xd1);
        game.set_u8(at::AUX_TILE_THEME_INDEX, 0xd2);
        game.set_u8(at::SPRITE_GRAPHICS_INDEX, 0xd3);

        let mut loaded = false;
        let mut palette = None;
        let mut special_palette = false;
        enter_special_area(
            &mut game,
            &data,
            |game| {
                loaded = true;
                game.set_u16(at::DUNGEON_ROOM_INDEX, 0x83);
            },
            |_, bg, sprite| palette = Some((bg, sprite)),
            |_| special_palette = true,
        );

        assert!(loaded && special_palette);
        assert_eq!(palette, Some((0x12, 0x34)));
        assert_eq!(game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT), 0x10);
        assert_eq!(game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 8), 0x4040);
        assert_eq!(game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 10), 0x5050);
        assert_eq!(game.get_u16(at::OVERWORLD_AREA_INDEX_SPEXIT + 42), 0xc000);
        assert_eq!(game.get_u8(at::DUNGEON_ROOM_INDEX), 0x83);
        assert_eq!(game.get_u8(at::LINK_DIRECTION_FACING), 6);
        assert_eq!(game.get_u8(at::SPRITE_GRAPHICS_INDEX), 0x45);
        assert_eq!(game.get_u8(at::AUX_TILE_THEME_INDEX), 0x67);
        assert_eq!(game.get_u16(at::OVERWORLD_OFFSET_BASE_Y), 0x1111);
        assert_eq!(game.get_u16(at::OVERWORLD_OFFSET_BASE_X), 0x55);
        assert_eq!(game.get_u16(at::UP_DOWN_SCROLL_TARGET), 0xffff);
        assert_eq!(game.get_u16(at::UP_DOWN_SCROLL_TARGET_END), 0xfffe);
        assert_eq!(game.get_u16(at::LEFT_RIGHT_SCROLL_TARGET), 0x1234);
        assert_eq!(game.get_u16(at::LEFT_RIGHT_SCROLL_TARGET_END), 0xedcc);
    }

    #[test]
    fn use_entrance_selects_highest_matching_dynamic_entrance() {
        let mut data = assets();
        data.map16.resize(4, 0);
        data.map16[2] = 0xfe;
        data.map16[3] = 0x14a;
        data.areas[128] = 0;
        data.positions[128] = 0;
        data.entrance_ids[128] = 9;
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::LINK_DIRECTION_FACING, 2);
        use_entrance(&mut game, &data, |_| panic!("unexpected message"));
        assert_eq!(game.get_u8(at::WHICH_ENTRANCE), 9);
        assert_eq!(game.get_u8(at::MAIN_MODULE_INDEX), 15);
        assert_eq!(game.get_u8(at::SAVED_MODULE_FOR_MENU), 6);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 0);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 0);
    }

    #[test]
    fn player_control_preserves_callback_order_and_current_area_encoding() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::MAIN_MODULE_INDEX, 9);
        game.set_u16(at::LINK_X_COORD, 0x1400);
        game.set_u16(at::LINK_Y_COORD, 0x0a00);
        let mut hooks = RecordingPlayerHooks::default();
        module09_player_control(&mut game, &mut hooks);
        assert_eq!(game.get_u16(at::CURRENT_AREA_OF_PLAYER), 0x54);
        assert_eq!(
            hooks.0,
            [
                "item",
                "link",
                "bomb",
                "chr",
                "camera",
                "entrance",
                "palette",
                "transitions"
            ]
        );
    }

    #[test]
    fn bank02_decompresses_every_command_shape_and_overlapping_copy() {
        let source = [
            0x02, 1, 2, 3, // literal, length 3
            0x21, 9, // fill, length 2
            0x43, 4, 5, // alternating, length 4
            0x62, 6, // incrementing, length 3
            0x84, 0, 0, // copy first five output bytes
            0x83, 0, 12, // overlapping copy from the preceding sequence
            0xff,
        ];
        let mut destination = [0u8; 32];
        let length = decompress_bank02(&mut destination, &source);
        assert_eq!(length, 21);
        assert_eq!(
            &destination[..length],
            &[
                1, 2, 3, 9, 9, 4, 5, 4, 5, 6, 7, 8, 1, 2, 3, 9, 9, 1, 2, 3, 9
            ]
        );

        // Extended command: command 0 becomes a 257-byte literal run.
        let mut extended = vec![0xe1, 0];
        extended.extend(0..=255);
        extended.push(0);
        extended.push(0xff);
        let mut output = [0u8; 257];
        assert_eq!(decompress_bank02(&mut output, &extended), 257);
        assert_eq!(&output[..4], &[0, 1, 2, 3]);
        assert_eq!(output[256], 0);
    }

    #[test]
    fn map32_definition_expands_packed_high_nibbles_and_caches_group() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::MAP16_DECODE_LAST, 0xffff);
        let tables = [
            [0x10, 0x11, 0x12, 0x13, 0x45, 0x67],
            [0x20, 0x21, 0x22, 0x23, 0x89, 0xab],
            [0x30, 0x31, 0x32, 0x33, 0xcd, 0xef],
            [0x40, 0x41, 0x42, 0x43, 0x12, 0x34],
        ];
        parse_map32_definition(
            &mut game,
            [&tables[0], &tables[1], &tables[2], &tables[3]],
            at::Field::original(0x2000),
            4,
        );
        assert_eq!(game.get_u16(at::DUNG_BG2), 0x0612);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x2), 0x0a22);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x80), 0x0e32);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x82), 0x0342);
        assert_eq!(game.get_u16(at::MAP16_DECODE_TMP), 0);

        // Same eight-entry group uses the cached bytes instead of rereading assets.
        let replacement = [[0xff; 6]; 4];
        parse_map32_definition(
            &mut game,
            [
                &replacement[0],
                &replacement[1],
                &replacement[2],
                &replacement[3],
            ],
            at::Field::original(0x2100),
            6,
        );
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x100), 0x0713);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x102), 0x0b23);
    }

    #[test]
    fn tile_attribute_uses_wrapping_masked_overworld_coordinates() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::OVERWORLD_OFFSET_BASE_X, 0xfff8);
        game.set_u16(at::OVERWORLD_OFFSET_BASE_Y, 0x0100);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_X, 0x003f);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, 0x003f);
        // (4 - 0xfff8) wraps to 12; (0x103 - 0x100) is 3. Combined byte
        // offset is 12 | (3 << 3) = 28.
        game.set_u16(at::DUNG_BG2 + 28, 5);
        assert_eq!(
            read_tile_attribute(&game, &[0, 1, 2, 3, 4, 0xa7], 4, 0x103),
            0xa7
        );
    }

    #[test]
    fn link_map16_coordinates_keep_the_c_ports_unusual_x_scaling() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::LINK_X_COORD, 0x128);
        game.set_u16(at::LINK_Y_COORD, 0x234);
        game.set_u8(at::LINK_DIRECTION_FACING, 4); // left: (-3, 12)
        game.set_u16(at::OVERWORLD_OFFSET_BASE_X, 0x20);
        game.set_u16(at::OVERWORLD_OFFSET_BASE_Y, 0x200);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_X, 0x3f);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, 0x7f);
        let (position, point) = get_link_map16_coords(&game);
        assert_eq!(point, Point16U { x: 0x120, y: 0x240 });
        assert_eq!(position, 0x204);
    }

    #[test]
    fn map16_under_link_uses_eight_pixel_x_and_twelve_pixel_y_probe() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::LINK_X_COORD, 0x128);
        game.set_u16(at::LINK_Y_COORD, 0x214);
        game.set_u16(at::OVERWORLD_OFFSET_BASE_X, 0x20);
        game.set_u16(at::OVERWORLD_OFFSET_BASE_Y, 0x200);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_X, 0x3f);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, 0x3f);
        // x probe = 0x26, y delta = 0x20, so position = 0x106.
        game.set_u16(at::DUNG_BG2 + 0x106, 2);
        let mut data = assets();
        data.map16[8..12].copy_from_slice(&[0x10, 0x11, 0x12, 0x13]);
        assert_eq!(
            get_map16_of_link_mult8(&game, &data),
            &[0x10, 0x11, 0x12, 0x13]
        );
    }

    #[test]
    fn hammer_sound_uses_first_map8_quadrant_and_attribute_ranges() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut data = assets();
        data.map16[8] = 0x205; // map16 2, first quadrant; mask to attribute 5
        data.attributes[5] = 0x53;
        pick_hammer_sfx(&mut game, &data, 2);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_1), 17);

        data.attributes[5] = 0x4f;
        game.set_u8(at::SOUND_EFFECT_1, 0xaa);
        pick_hammer_sfx(&mut game, &data, 2);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_1), 0xaa);
    }

    #[test]
    fn tool_interaction_cuts_bush_updates_map_and_emits_both_effects() {
        use core::cell::Cell;

        let mut data = assets();
        data.map16.resize(0x4000, 0);
        data.map16[0x36 * 4] = 5;
        data.attributes[5] = 0x51;
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_X, 0xffff);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, 0xffff);
        game.set_u16(at::DUNG_BG2, 0x36);

        let terrain = Cell::new(None);
        let poof = Cell::new(None);
        let result = tool_and_tile_interaction(
            &mut game,
            &data,
            0,
            0,
            |_, kind, x, y| terrain.set(Some((kind, x, y))),
            |_, x, y| poof.set(Some((x, y))),
        );

        assert_eq!(result, 0x51);
        assert_eq!(game.get_u16(at::DUNG_BG2), 0xdc7);
        assert_eq!(game.get_u16(at::MEMORIZED_TILE_VALUE), 0xdc7);
        assert_eq!(game.get_u16(at::NUM_MEMORIZED_TILES), 2);
        assert_eq!(game.get_u8(at::PENDING_MAP_STRIPES), 1);
        assert_eq!(terrain.get(), Some((2, 0, 0)));
        assert_eq!(poof.get(), Some((0, 0)));
    }

    #[test]
    fn memorized_and_canvas_map16_updates_match_byte_offsets_and_endianness() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut data = assets();
        data.map16.resize(0x40, 0);
        data.map16[0x0c..0x10].copy_from_slice(&[0x1111, 0x2222, 0x3333, 0x4444]);

        memorize_map16_change(&mut game, 0x0822, 3);
        assert_eq!(game.get_u16(at::NUM_MEMORIZED_TILES), 2);
        assert_eq!(game.get_u16(at::MEMORIZED_TILE_ADDR), 0x0822);
        assert_eq!(game.get_u16(at::MEMORIZED_TILE_VALUE), 3);
        memorize_map16_change(&mut game, 0x1234, 0xdc5);
        assert_eq!(game.get_u16(at::NUM_MEMORIZED_TILES), 2);

        draw_map16_persist(&mut game, &data, 0x0822, 3);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x0822), 3);
        assert_eq!(game.get_u16(at::TILE_EDITS_LENGTH), 16);
        assert_eq!(
            game.bytes_at(at::TILE_EDITS, 18),
            &[
                0x0c, 0x02, 0x00, 0x03, 0x11, 0x11, 0x22, 0x22, 0x0c, 0x22, 0x00, 0x03, 0x33, 0x33,
                0x44, 0x44, 0xff, 0xff,
            ]
        );
    }

    #[test]
    fn mirror_raster_initialization_matches_struct_layout_and_scanline_fill() {
        let mut bytes = GameState::filled(0xa5);
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::BACK_SCROLL_X, 0x778);
        let mut setup = None;
        initialize_mirror_raster(&mut game, |args| setup = Some(args));
        assert_eq!(game.get_u8(at::RASTER_EFFECTS), 0xc0);
        assert_eq!(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE), 0);
        assert_eq!(game.get_i16(at::STAR_SHAPED_SWITCHES_TILE + 2), -0x200);
        assert_eq!(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 4), 0x200);
        assert_eq!(game.get_i16(at::STAR_SHAPED_SWITCHES_TILE + 6), -0x40);
        assert_eq!(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 8), 0x40);
        assert_eq!(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 18), 21);
        assert_eq!(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 20), 8);
        assert_eq!(game.get_u16(at::STAR_SHAPED_SWITCHES_TILE + 22), 8);
        assert_eq!(game.get_u16(at::RASTER_LINES), 0x778);
        assert_eq!(game.get_u16(at::RASTER_LINES + 239 * 2), 0x778);
        assert_eq!(setup, Some(LineEffect::Ripple));
    }

    #[test]
    fn mirror_wave_builders_preserve_c_shift_and_terminal_scroll_copies() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        for index in 0..240 {
            game.set_u16(at::RASTER_LINES + index * 2, index as u16);
        }
        game.set_u16(at::BACK_SCROLL_X, 0x778);
        game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 2, (-0x200i16) as u16);
        game.set_u16(at::STAR_SHAPED_SWITCHES_TILE + 6, (-0x40i16) as u16);
        let mut animation_calls = 0;
        mirror_warp_build_waving_raster_table(&mut game, |_| animation_calls += 1);
        assert_eq!(animation_calls, 1);
        assert_eq!(game.get_u16(at::RASTER_LINES + 232 * 2), 224);
        assert_eq!(game.get_u16(at::RASTER_LINES), 0x777);
        assert_eq!(game.get_u16(at::RASTER_LINES + 2 * 2), 0x777);

        for index in 0..240 {
            game.set_u16(at::RASTER_LINES + index * 2, 0x778);
        }
        game.set_u16(at::BACK_SCROLL_Y, 0x456);
        game.set_u8(at::RASTER_EFFECTS, 0xc0);
        let mut fixed_calls = 0;
        mirror_warp_build_dewaving_raster_table(
            &mut game,
            |_| animation_calls += 1,
            |_| fixed_calls += 1,
        );
        assert_eq!(animation_calls, 2);
        assert_eq!(fixed_calls, 1);
        assert_eq!(game.get_u8(at::RASTER_EFFECTS), 0);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_X), 0x778);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_X_SHOWN), 0x778);
        assert_eq!(game.get_u16(at::BACK_SCROLL_X_SHOWN), 0x778);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_Y), 0x456);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_Y_SHOWN), 0x456);
        assert_eq!(game.get_u16(at::BACK_SCROLL_Y_SHOWN), 0x456);
    }

    #[test]
    fn mirror_warp_state_one_falls_through_to_wave_builder() {
        use core::cell::Cell;

        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::SUBSUBMODULE_INDEX, 1);
        let waves = Cell::new(0);
        module09_mirror_warp(
            &mut game,
            |_| panic!("unexpected initialize"),
            |_| panic!("unexpected white filter"),
            |_| panic!("unexpected graphics load"),
            |_| waves.set(waves.get() + 1),
            |_| panic!("unexpected dewave"),
            |_| panic!("unexpected finalize"),
        );
        assert_eq!(waves.get(), 1);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 2);
        assert_eq!(game.get_u8(at::RASTER_EFFECTS), 0xc0);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 1);
    }

    #[test]
    fn whirlpool_state_machine_preserves_callback_and_terminal_order() {
        #[derive(Debug)]
        struct Songs;
        impl crate::quest::Quest for Songs {
            fn name(&self) -> &'static str {
                "songs"
            }
            fn song_for(&self, moment: Moment) -> u8 {
                if moment == Moment::InOtherWorld { 9 } else { 2 }
            }
        }
        let mut bytes = GameState::filled_for(crate::quest::ActiveQuest::new(&Songs), 0);
        let mut game = Game::new(&mut bytes);
        module09_whirlpool(&mut game, |_| panic!(), |_| panic!());
        assert_eq!(game.get_u8(at::SOUND_EFFECT_1), 0x34);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_AMBIENT), 5);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 1);

        let mut blue = 0;
        module09_whirlpool(&mut game, |_| blue += 1, |_| panic!());
        assert_eq!(blue, 1);
        game.set_u8(at::SUBSUBMODULE_INDEX, 2);
        let mut isolate = 0;
        module09_whirlpool(&mut game, |_| panic!(), |_| isolate += 1);
        assert_eq!(isolate, 1);

        game.set_u8(at::SUBSUBMODULE_INDEX, 3);
        game.world_state_mut().world = 0x40;
        module09_whirlpool(&mut game, |_| panic!(), |_| panic!());
        assert_eq!(game.get_u8(at::TINT_BLUE), 0x9f);
        assert_eq!(game.get_u8(at::MUSIC_CONTROL), 9);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 0);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 0);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 0);
    }

    #[test]
    fn drowning_recovery_walks_two_pixels_and_dispatches_scroll_in_c_order() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::LINK_X_COORD, 12);
        game.set_u16(at::LINK_X_COORD_CACHED, 9);
        game.set_u16(at::LINK_Y_COORD, 5);
        game.set_u16(at::LINK_Y_COORD_CACHED, 6);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 8);
        let order = std::cell::RefCell::new(Vec::new());
        scroll_to_land(
            &mut game,
            |_| order.borrow_mut().push(1),
            |_| order.borrow_mut().push(2),
        );
        assert_eq!(*order.borrow(), [1, 2]);
        assert_eq!(game.get_u16(at::LINK_X_COORD), 10);
        assert_eq!(game.get_u16(at::LINK_Y_COORD), 6);
        assert_eq!(game.get_u8(at::LINK_X_VEL), (-2i8) as u8);
        assert_eq!(game.get_u8(at::LINK_Y_VEL), 1);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 0);

        scroll_to_land(&mut game, |_| {}, |_| {});
        assert_eq!(game.get_u16(at::LINK_X_COORD), 9);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
        assert_eq!(game.get_u8(at::LINK_INCAPACITATED_TIMER), 0);
        assert_eq!(game.get_u8(at::SET_WHEN_DAMAGING_ENEMIES), 0);
    }

    #[test]
    fn flute_transport_captures_byte_before_shifting_shared_word() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::NUM_MEMORIZED_TILES, 12);
        game.set_u16(at::BIRDTRAVEL_VAR1, 0x8123);
        let mut observed = None;
        flute_menu_load_transport(&mut game, |state, position| {
            observed = Some((position, state.get_u16(at::BIRDTRAVEL_VAR1)));
        });
        assert_eq!(game.get_u16(at::NUM_MEMORIZED_TILES), 0);
        assert_eq!(observed, Some((0x23, 0x0246)));
    }

    #[test]
    fn partner_whirlpool_uses_last_matching_area_and_transport_offset() {
        let mut data = assets();
        data.whirlpools = vec![4, 7, 4];
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::OVERWORLD_SCREEN_INDEX, 4);
        game.set_u16(at::NUM_MEMORIZED_TILES, 8);
        let mut destination = None;
        assert!(find_partner_whirlpool_exit(&mut game, &data, |_, index| {
            destination = Some(index)
        }));
        assert_eq!(destination, Some(11));
        assert_eq!(game.get_u16(at::NUM_MEMORIZED_TILES), 0);

        game.set_u16(at::OVERWORLD_SCREEN_INDEX, 5);
        assert!(!find_partner_whirlpool_exit(&mut game, &data, |_, _| {
            panic!()
        }));
    }

    #[test]
    fn map16_stripe_builder_preserves_wrapping_row_buffer_and_canvas_headers() {
        let mut data = assets();
        data.map16 = (0..32u16)
            .flat_map(|tile| [tile * 4, tile * 4 + 1, tile * 4 + 2, tile * 4 + 3])
            .collect();
        let mut source = vec![0u8; 0x2000];
        for tile in 0..32u16 {
            source[usize::from(tile) * 2..usize::from(tile) * 2 + 2]
                .copy_from_slice(&tile.to_le_bytes());
        }
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x410);
        game.set_u16(at::MAP16_LOAD_DST_OFF, 31);
        game.set_u16(at::MAP16_LOAD_VAR2, 0x12);
        copy_map16_to_buffer(
            &mut game,
            &data,
            &source,
            0x1000,
            0,
            at::MAP16_STRIPE_HEADERS,
        );
        assert_eq!(game.get_u16(at::DUNG_REPLACEMENT_TILE_STATE), 1);
        assert_eq!(game.get_u16(at::DUNG_REPLACEMENT_TILE_STATE + 31 * 2), 0);
        assert_eq!(game.get_u16(at::MAP16_STRIPE_HEADERS), 0x1880);
        assert_eq!(game.get_u16(at::MAP16_STRIPE_HEADERS + 2), 0x1c80);
        assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE), 4);
        assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 2), 5);
        assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 64), 6);
        assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 66), 7);
    }

    #[test]
    fn quadrant_decompression_interleaves_planes_then_expands_map32_cells() {
        let mut data = assets();
        data.map32 = [
            vec![1, 2, 3, 4, 0x50, 0x60],
            vec![7, 8, 9, 10, 0xb0, 0xc0],
            vec![13, 14, 15, 16, 0x10, 0x20],
            vec![19, 20, 21, 22, 0x30, 0x40],
        ];
        let zeros = vec![0xe4, 0xff, 0, 0xff];
        data.hibytes = vec![zeros.clone()];
        data.lobytes = vec![zeros];
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        decompress_and_draw_one_quadrant(&mut game, &data, at::Field::original(0x2000), 0);
        assert_eq!(game.get_u16(at::DUNG_BG2), 0x501);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x2), 0xb07);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x80), 0x10d);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x82), 0x313);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x100), 0x501);
        assert_eq!(game.get_u16(at::MAP16_DECODE_LAST), 0);
    }

    #[test]
    fn overlay_load_builds_map8_buffer_and_arms_refresh() {
        let mut data = assets();
        data.map32 = core::array::from_fn(|_| vec![0; 6]);
        let zeros = vec![0xe4, 0xff, 0, 0xff];
        data.hibytes = vec![zeros.clone()];
        data.lobytes = vec![zeros];
        data.map16 = vec![0x1111, 0x2222, 0x3333, 0x4444];
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::SUBMODULE_INDEX, 6);
        load_overworld_overlay(&mut game, &data);
        assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE), 0x1111);
        assert_eq!(game.get_u16(at::DUNG_BG2_ATTR_TABLE + 2), 0x2222);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 4);
        assert_eq!(game.get_u8(at::PENDING_PICTURE_JOB), 4);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 7);
    }

    #[test]
    fn ambient_overlay_temporarily_uses_small_map_offsets_then_restores_them() {
        let mut data = assets();
        data.map16 = vec![0x1111, 0x2222, 0x3333, 0x4444];
        data.map_is_small[2] = 1;
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::OVERWORLD_SCREEN_INDEX, 2);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x777);
        game.set_u16(at::MAP16_LOAD_DST_OFF, 9);
        game.set_u16(at::MAP16_LOAD_VAR2, 3);
        game.set_u8(at::SUBMODULE_INDEX, 5);
        game.set_u8(at::BRIGHTNESS, 15);
        let mut observed = None;
        load_ambient_overlay(&mut game, &data, true, |state| {
            observed = Some((
                state.get_u16(at::MAP16_LOAD_SRC_OFF),
                state.get_u16(at::MAP16_LOAD_DST_OFF),
                state.get_u16(at::MAP16_LOAD_VAR2),
            ));
        });
        assert_eq!(observed, Some((0x390, 0, 0x1f)));
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0x777);
        assert_eq!(game.get_u16(at::MAP16_LOAD_DST_OFF), 9);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2), 3);
        assert_eq!(game.get_u8(at::PENDING_PICTURE_JOB), 4);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 4);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 6);
        assert_eq!(game.get_u8(at::BRIGHTNESS), 0);
    }

    #[test]
    fn initial_scroll_map_dispatches_all_big_and_small_directions() {
        for small in [false, true] {
            for (direction, axis, count) in [
                (1, MapStripeAxis::X, 8),
                (2, MapStripeAxis::X, 7),
                (4, MapStripeAxis::Y, 8),
                (8, MapStripeAxis::Y, 7),
            ] {
                let mut data = assets();
                data.map_is_small[0] = u8::from(small);
                let mut bytes = GameState::default();
                let mut game = Game::new(&mut bytes);
                game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x1234);
                game.set_u16(at::MAP16_LOAD_DST_OFF, 5);
                game.set_u16(at::MAP16_LOAD_VAR2, 6);
                game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, direction);
                let mut call = None;
                assert!(create_initial_new_screen_map_to_scroll(
                    &mut game,
                    &data,
                    |_, got_axis, got_count| call = Some((got_axis, got_count))
                ));
                assert_eq!(call, Some((axis, count)));
            }
        }

        let mut data = assets();
        data.map_is_small[0] = 1;
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x1234);
        game.set_u16(at::MAP16_LOAD_DST_OFF, 5);
        game.set_u16(at::MAP16_LOAD_VAR2, 6);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 8);
        assert!(create_initial_new_screen_map_to_scroll(
            &mut game,
            &data,
            |_, _, _| {}
        ));
        assert_eq!(game.get_u16(at::ORANGE_BLUE_BARRIER_STATE), 0xb34);
        assert_eq!(game.get_u16(at::MAP16_LOAD_DST_SAVED), 5);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2_SAVED), 10);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0x1390);
        assert_eq!(game.get_u16(at::MAP16_LOAD_DST_OFF), 0);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2), 31);
    }

    #[test]
    fn horizontal_and_vertical_stripe_buffers_match_interleaved_canvas_layout() {
        let mut data = assets();
        data.map16 = (0..32u16)
            .flat_map(|tile| [tile * 4, tile * 4 + 1, tile * 4 + 2, tile * 4 + 3])
            .collect();
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        for index in 0..32 {
            game.set_u16(at::DUNG_BG2 + index * 128, index as u16);
        }
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 1);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x3d0);
        assert_eq!(
            buffer_and_build_map16_stripes_x(&mut game, &data, at::TILE_EDITS_MAP),
            at::TILE_EDITS_MAP + 264
        );
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP), 0);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 66), 1);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 2), 0);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 68), 1);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 4), 2);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 70), 3);

        for index in 0..32 {
            game.set_u16(at::DUNG_BG2 + index * 2, index as u16);
        }
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 4);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0xf410);
        assert_eq!(
            buffer_and_build_map16_stripes_y(&mut game, &data, at::TILE_EDITS_MAP),
            at::TILE_EDITS_MAP + 260
        );
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP), 0);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 2), 0);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 4), 1);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 64 + 2), 2);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 66 + 2), 3);
    }

    #[test]
    fn transition_and_initial_stripe_wrappers_update_offsets_after_build() {
        let mut data = assets();
        data.map16 = (0..32u16)
            .flat_map(|tile| [tile * 4, tile * 4 + 1, tile * 4 + 2, tile * 4 + 3])
            .collect();
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        for index in 0..32 {
            game.set_u16(at::DUNG_BG2 + index * 128, index as u16);
        }
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 1);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x3d0);
        transition_scroll_and_load_map(&mut game, &data);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP), 0x8040);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0x3d2);
        assert_eq!(game.get_u16(at::MAP16_LOAD_DST_OFF), 1);
        assert_eq!(game.get_u8(at::PENDING_PICTURE_JOB), 3);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 2 + 264), 0xffff);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP + 2 + 266), 0xffff);

        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x410);
        game.set_u16(at::MAP16_LOAD_DST_OFF, 0);
        game.set_u16(at::MAP16_LOAD_VAR2, 0);
        trigger_and_finish_map_load_stripe(&mut game, &data, MapStripeAxis::Y, 2);
        assert_eq!(game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2), 8);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0x310);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2), 30);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP), 0x80);
    }

    #[test]
    fn incremental_map_scroll_honors_boundaries_and_diagonal_direction_bits() {
        let mut data = assets();
        data.map_is_small[0] = 1;
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x80);
        game.set_u16(at::MAP16_LOAD_VAR2, 0);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 8);
        handle_map_scroll(&mut game, &data);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2), 31);
        assert_eq!(game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2), 0);
        assert_eq!(game.get_u16(at::TILE_EDITS_MAP), 0xffff);

        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x1700);
        game.set_u16(at::MAP16_LOAD_VAR2, 7);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 5);
        handle_map_scroll(&mut game, &data);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0x1780);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2), 8);
        assert_eq!(game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2), 1);
        assert_eq!(game.get_u16(at::OVERWORLD_SCREEN_TRANSITION), 1);

        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0);
        game.set_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2, 8);
        handle_map_scroll(&mut game, &data);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0);
    }

    #[test]
    fn camera_boundary_step_updates_axis_accumulator_and_transition_bit() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::BACK_SCROLL_X, 100);
        game.set_u16(at::ROOM_BOUNDS_Y, 200);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, 50);
        game.set_u16(at::OVERWORLD_UNK1, 15);
        assert_eq!(camera_boundary_check(&mut game, 0, 0, 1, 0), 1);
        assert_eq!(game.get_u16(at::BACK_SCROLL_X), 101);
        assert_eq!(game.get_u16(at::CAMERA_Y_COORD_SCROLL_HI), 51);
        assert_eq!(game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW), 53);
        assert_eq!(game.get_u16(at::OVERWORLD_UNK1), 0);
        assert_eq!(game.get_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2), 8);

        game.set_u16(at::BACK_SCROLL_X, 200);
        game.set_u16(at::OVERWORLD_UNK1, 0x1234);
        game.set_u16(at::OVERWORLD_UNK1 + 2, 0x5678);
        assert_eq!(camera_boundary_check(&mut game, 0, 0, -1, 0), 0);
        assert_eq!(game.get_u16(at::OVERWORLD_UNK1), 0);
        assert_eq!(game.get_u16(at::OVERWORLD_UNK1 + 2), 0);
    }

    #[test]
    fn camera_scroll_accumulates_pixels_and_half_speed_bg1_motion() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::LINK_Y_COORD, 100);
        game.set_u8(at::LINK_Y_VEL, 2);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_HI, 50);
        game.set_u16(at::BACK_SCROLL_Y, 100);
        game.set_u16(at::ROOM_BOUNDS_Y + 2, 200);
        game.set_u16(at::FRONT_SCROLL_Y, 10);

        operate_camera_scroll(&mut game);

        assert_eq!(game.get_u16(at::BACK_SCROLL_Y), 102);
        assert_eq!(game.get_u16(at::CAMERA_Y_COORD_SCROLL_HI), 52);
        assert_eq!(game.get_u16(at::CAMERA_Y_COORD_SCROLL_LOW), 54);
        assert_eq!(game.get_u16(at::CAMERA_STEP), 2);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_Y), 11);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_Y_FRACTION), 0);
    }

    #[test]
    fn camera_scroll_preserves_negative_half_pixel_carry() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::LINK_X_COORD, 8);
        game.set_u8(at::LINK_X_VEL, 0xff);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, 50);
        game.set_u16(at::BACK_SCROLL_X, 100);
        game.set_u16(at::ROOM_BOUNDS_Y + 4, 200);
        game.set_u16(at::FRONT_SCROLL_X, 10);

        operate_camera_scroll(&mut game);

        assert_eq!(game.get_u16(at::BACK_SCROLL_X), 99);
        assert_eq!(game.get_u16(at::CAMERA_STEP + 1), 0xffff);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_X), 9);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_X_FRACTION), 0x8000);
    }

    #[test]
    fn finalize_entry_moves_link_then_restores_modules_music_and_camera() {
        use std::cell::RefCell;

        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let data = assets();
        game.set_u8(at::TRANSITION_DIRECTION, 3);
        game.set_u16(at::LINK_X_COORD, 0x0e);
        game.set_u8(at::SUBMODULE_INDEX, 9);
        game.set_u8(at::SUBSUBMODULE_INDEX, 4);
        game.set_u8(at::OVERWORLD_SCREEN_INDEX, 2);
        game.set_u8(at::OVERWORLD_MUSIC + 2, 0x9a);
        game.set_u8(at::MUSIC_UNK1, 0xf1);

        let calls = RefCell::new(Vec::new());
        finalize_entry_onto_screen(
            &mut game,
            &data,
            |_| calls.borrow_mut().push(1),
            |_| calls.borrow_mut().push(2),
        );

        assert_eq!(game.get_u16(at::LINK_X_COORD), 0x10);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 0);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 0);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_AMBIENT), 9);
        assert_eq!(game.get_u8(at::MUSIC_CONTROL), 0x0a);
        assert_eq!(*calls.borrow(), [1, 2]);
    }

    #[test]
    fn func1f_moves_one_pixel_and_completes_the_countdown() {
        use std::cell::RefCell;

        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::TRANSITION_DIRECTION, 2);
        game.set_u16(at::LINK_X_COORD, 0x100);
        game.set_u8(at::OW_COUNTDOWN_TRANSITION, 1);
        game.set_u8(at::MAIN_MODULE_INDEX, 3);
        game.set_u8(at::SUBMODULE_INDEX, 4);
        game.set_u8(at::SUBSUBMODULE_INDEX, 5);
        let calls = RefCell::new(Vec::new());

        overworld_func1f(
            &mut game,
            |_| calls.borrow_mut().push(1),
            |_| calls.borrow_mut().push(2),
        );

        assert_eq!(game.get_u16(at::LINK_X_COORD), 0xff);
        assert_eq!(game.get_u8(at::LINK_X_VEL), 0xff);
        assert_eq!(game.get_u8(at::MAIN_MODULE_INDEX), 9);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 0);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 0);
        assert_eq!(*calls.borrow(), [1, 2]);
    }

    #[test]
    fn powder_secret_adjustment_only_changes_state_for_the_powder_bit() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::DUNG_SECRETS_UNK1, 0x1234);
        adjust_secret_for_powder(&mut game);
        assert_eq!(game.get_u16(at::DUNG_SECRETS_UNK1), 0x1234);
        game.set_u8(at::LINK_ITEM_IN_HAND, 0x40);
        adjust_secret_for_powder(&mut game);
        assert_eq!(game.get_u16(at::DUNG_SECRETS_UNK1), 4);
    }

    #[test]
    fn secret_reveal_preserves_chime_event_and_powder_rules() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut data = assets();
        data.secrets = vec![0x34, 0x12, 0x82, 0xff, 0xff];
        game.set_u16(at::OVERWORLD_SCREEN_INDEX, 2);
        assert_eq!(reveal_secret(&mut game, &data, 0x1234), 0x212);
        assert_eq!(game.get_u8(at::DUNG_SECRETS_UNK1), 0xff);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_2), 0x1b);

        game.set_u8(at::SOUND_EFFECT_2, 0);
        game.set_u8(at::SAVE_OW_EVENT_INFO + 2, 2);
        game.set_u8(at::ENHANCED_FEATURES + 1, 0x10);
        game.set_u8(at::LINK_ITEM_IN_HAND, 0x40);
        assert_eq!(reveal_secret(&mut game, &data, 0x1234), 0x212);
        assert_eq!(game.get_u8(at::DUNG_SECRETS_UNK1), 4);
        assert_eq!(game.get_u8(at::SOUND_EFFECT_2), 0x1b);

        data.secrets[2] = 5;
        game.set_u8(at::LINK_ITEM_IN_HAND, 0);
        assert_eq!(reveal_secret(&mut game, &data, 0x1234), 0);
        assert_eq!(game.get_u8(at::DUNG_SECRETS_UNK1), 5);
    }

    #[test]
    fn bomb_tile_replaces_bush_and_spawns_smashed_terrain() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut data = assets();
        data.map16.resize(0xdc9 * 4, 0);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_X, 0x3f);
        game.set_u16(at::OVERWORLD_OFFSET_MASK_Y, 0x3f0);
        game.set_u16(at::DUNG_BG2 + 2, 0x36);
        let mut spawned = None;
        bomb_tile(&mut game, &data, 16, 0, |_, kind, x, y| {
            spawned = Some((kind, x, y));
        });
        assert_eq!(game.get_u16(at::DUNG_BG2 + 2), 0xdc7);
        assert_eq!(game.get_u16(at::NUM_MEMORIZED_TILES), 2);
        assert_eq!(game.get_u16(at::MEMORIZED_TILE_ADDR), 2);
        assert_eq!(game.get_u16(at::MEMORIZED_TILE_VALUE), 0xdc7);
        assert_eq!(spawned, Some((2, 16, 0)));
        assert_eq!(game.get_u8(at::PENDING_MAP_STRIPES), 1);
    }

    #[test]
    fn mirror_bonk_restore_replays_every_memorized_map16_change() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::NUM_MEMORIZED_TILES, 4);
        game.set_u16(at::MEMORIZED_TILE_ADDR, 0x20);
        game.set_u16(at::MEMORIZED_TILE_ADDR + 2, 0x42);
        game.set_u16(at::MEMORIZED_TILE_VALUE, 0x1234);
        game.set_u16(at::MEMORIZED_TILE_VALUE + 2, 0xabcd);
        recover_mirror_bonk_changed_tiles(&mut game);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x20), 0x1234);
        assert_eq!(game.get_u16(at::DUNG_BG2 + 0x42), 0xabcd);
    }

    #[test]
    fn enemy_damage_subclasses_expand_high_nibble_then_low_nibble() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        let mut data = assets();
        data.enemy_damage[0] = 0xa5;
        data.enemy_damage[1] = 0x3c;
        data.enemy_damage[0x7ff] = 0xe1;
        decompress_enemy_damage_subclasses(&mut game, &data);
        assert_eq!(game.bytes_at(at::ENEMY_DAMAGE_SCRATCH, 2), &[0xa5, 0x3c]);
        assert_eq!(game.bytes_at(at::ENEMY_DAMAGE_DATA, 4), &[0xa, 5, 3, 0xc]);
        assert_eq!(game.bytes_at(at::ENEMY_DAMAGE_DATA + 0xffe, 2), &[0xe, 1]);
    }

    #[test]
    fn camera_boundaries_use_area_origin_and_small_or_big_extents() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        set_camera_boundaries(&mut game, false, 18);
        assert_eq!(
            game.bytes_at(at::ROOM_BOUNDS_Y, 8),
            &[0, 4, 0x1e, 5, 0, 4, 0, 5]
        );
        assert_eq!(game.get_u16(at::UP_DOWN_SCROLL_TARGET), 0x320);
        assert_eq!(game.get_u16(at::UP_DOWN_SCROLL_TARGET_END), 0x600);
        assert_eq!(game.get_u16(at::LEFT_RIGHT_SCROLL_TARGET), 0x300);
        assert_eq!(game.get_u16(at::LEFT_RIGHT_SCROLL_TARGET_END), 0x600);

        set_camera_boundaries(&mut game, true, 58);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_Y), 0xe00);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_Y + 2), 0x111e);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_Y + 4), 0x400);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_Y + 6), 0x700);
    }

    #[test]
    fn pit_damage_and_bunny_reset_keep_c_underflow_and_feature_rules() {
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::LINK_HEALTH_CURRENT, 4);
        take_damage_from_pit(&mut game);
        assert_eq!(game.get_u8(at::LINK_VISIBILITY_STATUS), 12);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 42);
        assert_eq!(game.get_u8(at::LINK_HEALTH_CURRENT), 0);
        game.set_u8(at::PLAYER_IS_INDOORS, 1);
        game.set_u8(at::LINK_HEALTH_CURRENT, 0x20);
        take_damage_from_pit(&mut game);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 20);
        assert_eq!(game.get_u8(at::LINK_HEALTH_CURRENT), 0x18);

        game.set_u8(at::LINK_ITEM_MOON_PEARL, 1);
        game.set_u8(at::LINK_IS_BUNNY, 1);
        game.set_u8(at::LINK_IS_BUNNY_MIRROR, 1);
        game.set_u8(at::LINK_IS_RUNNING, 1);
        game.set_u8(at::ENHANCED_FEATURES, 4);
        adjust_link_bunny_status(&mut game);
        assert_eq!(game.get_u8(at::LINK_IS_BUNNY), 0);
        assert_eq!(game.get_u8(at::LINK_IS_BUNNY_MIRROR), 0);
        assert_eq!(game.get_u8(at::LINK_IS_RUNNING), 0);
    }

    #[test]
    fn drowning_recovery_restores_cached_state_and_enters_death_module() {
        use std::cell::RefCell;

        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::LINK_Y_COORD_CACHED, 0x1234);
        game.set_u16(at::LINK_X_COORD_CACHED, 0x5678);
        for offset in (0..8).step_by(2) {
            game.set_u16(
                at::ROOM_SCROLL_VARS_Y_FRONT_CACHED + offset,
                0x100 + offset as u16,
            );
            game.set_u16(
                at::UP_DOWN_SCROLL_TARGET_CACHED + offset,
                0x200 + offset as u16,
            );
        }
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW, 0x300);
        game.set_u16(at::CAMERA_Y_COORD_SCROLL_LOW + 4, 0x400);
        game.set_u16(at::QUADRANT_FULLSIZE_X_CACHED, 0x4321);
        game.set_u16(at::QUADRANT_FULLSIZE_X_CACHED + 2, 0x8765);
        for (offset, value) in [8u8, 7, 6, 5, 4].into_iter().enumerate() {
            game.set_u8(at::LINK_DIRECTION_FACING_CACHED + offset, value);
        }
        game.set_u8(at::VISIBLE_LAYERS, 0x15);
        game.set_u8(at::BLEND_LAYERS, 0x16);
        game.set_u8(at::MAIN_MODULE_INDEX, 9);
        game.set_u8(at::LINK_HEALTH_CURRENT, 0);
        let calls = RefCell::new(Vec::new());

        recover_position_after_drowning(
            &mut game,
            |_| calls.borrow_mut().push(1),
            |_| calls.borrow_mut().push(2),
            |_| calls.borrow_mut().push(3),
        );

        assert_eq!(game.get_u16(at::LINK_Y_COORD), 0x1234);
        assert_eq!(game.get_u16(at::LINK_X_COORD), 0x5678);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_Y), 0x100);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_Y + 4), 0x102);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_X), 0x104);
        assert_eq!(game.get_u16(at::ROOM_BOUNDS_X + 4), 0x106);
        assert_eq!(game.get_u16(at::CAMERA_Y_COORD_SCROLL_HI), 0x2fe);
        assert_eq!(game.get_u16(at::CAMERA_Y_COORD_SCROLL_HI + 4), 0x3fe);
        assert_eq!(game.get_u16(at::QUADRANT_FULLSIZE_X), 0x4321);
        assert_eq!(game.get_u16(at::LINK_QUADRANT_X), 0x8765);
        assert_eq!(*calls.borrow(), [1, 2, 3]);
        assert_eq!(game.get_u8(at::MAPBAK_TM), 0x15);
        assert_eq!(game.get_u8(at::MAPBAK_TS), 0x16);
        assert_eq!(game.get_u8(at::SAVED_MODULE_FOR_MENU), 9);
        assert_eq!(game.get_u8(at::MAIN_MODULE_INDEX), 18);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 1);
        assert_eq!(game.get_u8(at::COUNTDOWN_FOR_BLINK), 0);
    }

    #[test]
    fn directional_stripe_wrappers_preserve_c_boundary_behavior() {
        let mut data = assets();
        data.map16.resize(0x4000, 0);
        data.map_is_small[0] = 1;
        let mut bytes = GameState::default();
        let mut game = Game::new(&mut bytes);
        game.set_u16(at::MAP16_LOAD_SRC_OFF, 0x80);
        game.set_u16(at::MAP16_LOAD_VAR2, 5);
        let destination =
            check_for_newly_loaded_map_areas_north(&mut game, &data, at::TILE_EDITS_MAP);
        assert_eq!(destination, at::TILE_EDITS_MAP);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2), 4);

        // Once already at the northern boundary the C helper returns without
        // touching either the destination or scroll state.
        let destination =
            check_for_newly_loaded_map_areas_north(&mut game, &data, at::TILE_EDITS_MAP + 6);
        assert_eq!(destination, at::TILE_EDITS_MAP + 6);
        assert_eq!(game.get_u16(at::MAP16_LOAD_SRC_OFF), 0);
        assert_eq!(game.get_u16(at::MAP16_LOAD_VAR2), 4);
    }
}
