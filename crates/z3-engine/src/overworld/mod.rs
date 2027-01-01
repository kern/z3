//! Native translation of `c/src/overworld.c`.
//!
//! This module is being brought across in source order.  The first slice keeps
//! the table lookups and graphics-property setup byte-for-byte compatible with
//! the C implementation; later slices add the transition and map builders.

mod building;
mod camera;
mod entering;
mod exits;
mod mirror;
mod mosaic;
mod palettes;
mod screens;
mod secrets;
mod spotlight;
mod stripes;
mod tiles;
mod travel;

pub use building::*;
pub use camera::*;
pub use entering::*;
pub use exits::*;
pub use mirror::*;
pub use mosaic::*;
pub use palettes::*;
pub use screens::*;
pub use secrets::*;
pub use spotlight::*;
pub use stripes::*;
pub use tiles::*;
pub use travel::*;

pub mod area;
pub mod land;
pub mod outdoors;
pub mod returns;
pub mod strip;
pub mod world_state;
pub mod worlds;

use crate::content::tilesets::*;
use crate::drawing::screen::LineEffect;
use crate::fields::{self as at, Field};
use crate::game::Game;
use crate::overworld::returns::UnderOverlay;
use crate::quest::{Drift, Embers, Haze, Moment, Overlay, OverlayLook, Veil};
use crate::rooms::tile_map::{
    DUNGEON_BG1, DungeonAttributes, OVERWORLD_MAP16, TileByteOffset, TileWordIndex, Tiles,
};
use crate::state::history::History;
use crate::state::numbers::Amount;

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
    let area = game.area().region;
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

pub fn handle_rain_overlay(game: &mut Game<'_>) {
    let screen = game.area().number.to_le_bytes()[0];
    if !game.quest().rain_falls_on(game.memory(), screen) {
        return;
    }
    match game.scene().frame {
        3 | 88 => game.display_mut().blend_mode = 0x32,
        5 | 44 | 90 => game.display_mut().blend_mode = 0x72,
        36 => {
            game.sounds_mut().effect_a = 54;
            game.display_mut().blend_mode = 0x32;
        }
        _ => {}
    }
    if game.scene().frame & 3 != 0 {
        return;
    }
    let index = game.area().overlay_step.wrapping_add(1) & 3;
    game.area_mut().overlay_step = index;
    const X: [u16; 4] = [1, 0, 1, 0];
    const Y: [u16; 4] = [0, 17, 0, 17];
    game.camera_mut().front_x = game
        .camera()
        .front_x
        .wrapping_add(X[usize::from(index)] << 8);
    game.camera_mut().front_y = game
        .camera()
        .front_y
        .wrapping_add(Y[usize::from(index)] << 8);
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
    let bg2x = game.camera().back_x;
    let bg2y = game.camera().back_y;
    let bg1x = game.camera().front_x;
    let bg1y = game.camera().front_y;
    let x_offset = game.camera().shake_x;
    let y_offset = game.camera().shake_y;
    game.camera_mut().back_x = bg2x.wrapping_add(x_offset);
    game.camera_mut().shown_back_x = bg2x.wrapping_add(x_offset);
    game.camera_mut().back_y = bg2y.wrapping_add(y_offset);
    game.camera_mut().shown_back_y = bg2y.wrapping_add(y_offset);
    game.camera_mut().front_x = bg1x.wrapping_add(x_offset);
    game.camera_mut().shown_front_x = bg1x.wrapping_add(x_offset);
    game.camera_mut().front_y = bg1y.wrapping_add(y_offset);
    game.camera_mut().shown_front_y = bg1y.wrapping_add(y_offset);
    sprite_main(game);
    game.camera_mut().back_x = bg2x;
    game.camera_mut().back_y = bg2y;
    game.camera_mut().front_x = bg1x;
    game.camera_mut().front_y = bg1y;
    link_cel_main(game);
    hud_refill_logic(game);
    handle_rain_overlay(game);
}

pub fn module09_player_control(game: &mut Game<'_>, hooks: &mut impl PlayerControlHooks) {
    let controls_blocked = game.hero().casts_spell
        | game.hero().is_held
        | game.menu().is_blocked
        | game.area().special_entrance;
    if controls_blocked == 0 {
        if game.buttons().pressed & 0x10 != 0 {
            game.area_mut().load_step = 0;
            game.scene_mut().step = 1;
            game.scene_mut().interrupted = game.scene().module;
            game.scene_mut().module = 14;
            return;
        }
        // A land has no map of the original's kind.
        if game.memory().current_land().is_none() && hooks.did_press_map(game) {
            game.area_mut().load_step = 0;
            game.scene_mut().step = 7;
            game.scene_mut().interrupted = game.scene().module;
            game.scene_mut().module = 14;
            return;
        }
        if game.buttons().held & 0x20 != 0 {
            hooks.display_select_menu(game);
            return;
        }
        hooks.handle_item_switch_inputs(game);
    }
    if game.area().special_entrance != 0 {
        hooks.animate_entrance(game);
    }
    hooks.link_main(game);
    if game.companion().bomb_seconds != 0xff {
        hooks.super_bomb_indicator(game);
    }
    let area = (game.hero().y & 0x1e00) >> 5 | (game.hero().x & 0x1e00) >> 8;
    game.area_mut().under_hero = area;
    hooks.load_chr_half_slot(game);
    hooks.operate_camera_scroll(game);
    if game.memory().current_land().is_some() {
        return;
    }
    if game.scene().module != 11 {
        hooks.use_entrance(game);
        hooks.animate_dark_world_palette(game);
        hooks.handle_transitions(game);
    } else {
        hooks.scroll_and_check_special_exit(game);
    }
}

/// How the layer now drawn over the screen looks.
fn overlay_look(game: &Game<'_>) -> OverlayLook {
    game.quest()
        .overlay_look(u16::from(game.area().overlay.to_le_bytes()[0]))
}

pub fn adjust_link_bunny_status(game: &mut Game<'_>) {
    if game.hero_keeps_shape() {
        force_nonbunny_status(game);
    }
}

#[must_use]
pub fn get_sign_text(assets: &impl OverworldAssets, area: usize) -> u16 {
    assets.sign_text()[area]
}

pub fn load_sprite_graphics_properties(game: &mut Game<'_>, assets: &impl OverworldAssets) {
    game.outdoors_mut().characters[64..].copy_from_slice(&assets.sprite_graphics()[0xc0..0x100]);
    game.outdoors_mut().character_colors[64..128]
        .copy_from_slice(&assets.sprite_palettes()[0xc0..0x100]);
    load_sprite_graphics_properties_light_world_only(game, assets);
}

pub fn load_sprite_graphics_properties_light_world_only(
    game: &mut Game<'_>,
    assets: &impl OverworldAssets,
) {
    let bank = game.quest().overworld_graphics_stage(game.memory());
    let start = bank * 64;
    game.outdoors_mut().characters[..64]
        .copy_from_slice(&assets.sprite_graphics()[start..start + 64]);
    game.outdoors_mut().character_colors[..64]
        .copy_from_slice(&assets.sprite_palettes()[start..start + 64]);
}

/// Where the map blocks that were decoded last are among what is unpacked, and
/// which group of eight they are of.
const DECODED: usize = 0x400;
const DECODED_GROUP: usize = 0x440;

/// Notes how far the camera moved across. The original writes a word, whose
/// second half lands in the star switches.
pub fn note_step_across(game: &mut Game<'_>, step: u16) {
    let [step, sign] = step.to_le_bytes();
    game.camera_mut().last_step[1] = step;
    at::put_low(sign, &mut game.room_mut().star_switches[0]);
}

/// How the picture sways while a mirror takes the hero to the other world. It
/// is kept in place of the star switches, which no outdoor area has.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Ripple {
    /// 0 to sway to the left, 2 to the right.
    side: u16,
    /// The greatest speed to each side.
    bounds: [i16; 2],
    pulls: [i16; 2],
    offset: u16,
    /// In 1/256 of a pixel.
    speed: i16,
    fraction: u16,
}

impl Ripple {
    fn kept(game: &Game<'_>) -> Self {
        let words = game.room().star_switches;
        Self {
            side: words[0],
            bounds: [words[1], words[2]].map(u16::cast_signed),
            pulls: [words[3], words[4]].map(u16::cast_signed),
            offset: words[5],
            speed: words[6].cast_signed(),
            fraction: words[7],
        }
    }

    fn keep(self, game: &mut Game<'_>) {
        let [left, right] = self.bounds.map(i16::cast_unsigned);
        let [pull_left, pull_right] = self.pulls.map(i16::cast_unsigned);
        game.room_mut().star_switches.copy_from_slice(&[
            self.side,
            left,
            right,
            pull_left,
            pull_right,
            self.offset,
            self.speed.cast_unsigned(),
            self.fraction,
        ]);
    }

    /// Moves on by one step and says how far the picture is to the side. The
    /// original does not wrap this, so a picture that comes back from the left
    /// is beyond 0xffff and not near 0.
    fn advance(&mut self) -> u32 {
        let side = usize::from(self.side >> 1);
        let bound = i32::from(self.bounds[side]);
        let mut speed = i32::from(self.speed) + i32::from(self.pulls[side]);
        if ((speed - bound) ^ bound) & 0x8000 == 0 {
            speed = bound;
            self.offset = 0;
            self.fraction = 0;
            self.side ^= 2;
        }
        self.speed = speed as i16;
        let [fraction, pixels] = ((speed + i32::from(self.fraction)) as i16).to_le_bytes();
        self.fraction = u16::from(fraction);
        let pixels = i16::from(pixels.cast_signed()).cast_unsigned();
        let offset = u32::from(self.offset) + u32::from(pixels);
        self.offset = offset as u16;
        offset
    }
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
mod tests;
