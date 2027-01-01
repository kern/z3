//! Attract-mode story sequence, ported from `c/src/attract.c`.
//!
//! The fields below deliberately overlap, as in the original.
//! Arithmetic uses wrapping operations wherever the C code relied on 8/16-bit
//! machine overflow.

use crate::fields::{self as at, Field};
use crate::screen::MAP_MODE_ZOOMS1;
use crate::screen::{Layer, LayerMap, LineEffect, Screen};
use crate::{cel, game::Game, messaging::MessagingAssets};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttractCelInfo {
    pub x: i8,
    pub y: i8,
    pub chr: u8,
    pub flags: u8,
    pub ext: u8,
}

const fn oi(x: i8, y: i8, chr: u8, flags: u8, ext: u8) -> AttractCelInfo {
    AttractCelInfo {
        x,
        y,
        chr,
        flags,
        ext,
    }
}

/// Calls that genuinely belong to other engine modules in the C implementation.
pub trait AttractRuntime {
    fn intro_handle_all_triforce_animations(&mut self, _game: &mut Game<'_>) {}
    fn intro_periodic_sword_and_intro_flash(&mut self, _game: &mut Game<'_>) {}
    fn force_blank(&mut self, _game: &mut Game<'_>) {}
    fn erase_tile_maps(&mut self, _game: &mut Game<'_>) {}
    fn load_bg3_gfx(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_hud(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_ow_bg_main(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_link_armor_and_gloves(&mut self, _game: &mut Game<'_>) {}
    fn world_map_load_light_world_map(&mut self, _screen: &mut dyn Screen, _game: &mut Game<'_>) {}
    fn load_common_sprites(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_load_entrance(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_load_and_draw_room(&mut self, _game: &mut Game<'_>) {}
    fn dungeon_reset_torch_background_and_player(&mut self, _game: &mut Game<'_>) {}
    fn initialize_tilesets(&mut self, _game: &mut Game<'_>) {}
    fn palette_bg_and_fixed_color_black(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_sp0l(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_sprite_main(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_sp5l(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_sp6l(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_sprite_environment_dungeon(&mut self, _game: &mut Game<'_>) {}
    fn palette_load_dungeon_set(&mut self, _game: &mut Game<'_>) {}
    fn setup_conclusion_raster(&mut self, _screen: &mut dyn Screen, _game: &mut Game<'_>) {}
    fn intro_initialize_memory_darken(&mut self, _game: &mut Game<'_>) {}
    fn overworld_load_all_palettes(&mut self, _game: &mut Game<'_>) {}
    fn render_text(
        &mut self,
        _game: &mut Game<'_>,
        _save_file: &mut [u8],
        _assets: &MessagingAssets<'_>,
    ) {
    }
    fn handle_screen_flash(&mut self, _game: &mut Game<'_>) {}
    fn fade_music_and_reset_save_file_mirror(&mut self, _game: &mut Game<'_>) {}
    fn sprite_prep_reset_properties(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_set_x(&mut self, game: &mut Game<'_>, k: usize, x: u16) {
        game.set_sprite_x_low(k, x as u8);
        game.set_sprite_x_high(k, (x >> 8) as u8);
    }
    fn sprite_set_y(&mut self, game: &mut Game<'_>, k: usize, y: u16) {
        game.set_sprite_y_low(k, y as u8);
        game.set_sprite_y_high(k, (y >> 8) as u8);
    }
    fn sprite_get_16_bit_coords(&mut self, game: &mut Game<'_>, k: usize) {
        game.set_u16(
            at::CUR_SPRITE_X,
            u16::from(game.sprite(k).x_low()) | u16::from(game.sprite(k).x_high()) << 8,
        );
        game.set_u16(
            at::CUR_SPRITE_Y,
            u16::from(game.sprite(k).y_low()) | u16::from(game.sprite(k).y_high()) << 8,
        );
    }
    fn guard_handle_all_animation(&mut self, _game: &mut Game<'_>, _k: usize) {}
}

pub struct Attract<'a, 'r, 'p, 'm, R: AttractRuntime> {
    pub game: &'a mut Game<'r>,
    pub save_file: &'a mut [u8],
    pub screen: &'p mut dyn Screen,
    pub messaging_assets: &'m MessagingAssets<'m>,
    pub runtime: &'a mut R,
}

impl<R: AttractRuntime> Attract<'_, '_, '_, '_, R> {
    fn inc8(&mut self, a: Field) -> u8 {
        let v = self.game.get_u8(a).wrapping_add(1);
        self.game.set_u8(a, v);
        v
    }
    fn dec8(&mut self, a: Field) -> u8 {
        let v = self.game.get_u8(a).wrapping_sub(1);
        self.game.set_u8(a, v);
        v
    }
    fn set_palette(&mut self, base: Field, i: usize, v: u16) {
        self.game.set_u16(base + i * 2, v);
    }
    pub fn draw_sprite_set2(&mut self, p: &[AttractCelInfo]) {
        let mut index = 64 + usize::from(self.game.get_u8(at::ATTRACT_CEL_IDX));
        self.game.set_u8(
            at::ATTRACT_CEL_IDX,
            self.game
                .get_u8(at::ATTRACT_CEL_IDX)
                .wrapping_add(p.len() as u8),
        );
        let xb = self.game.get_u8(at::ATTRACT_X_BASE);
        let yb = self.game.get_u8(at::ATTRACT_Y_BASE);
        for e in p.iter().rev() {
            cel::set_plain(
                self.game,
                index,
                xb.wrapping_add(e.x as u8),
                yb.wrapping_add(e.y as u8),
                e.chr,
                e.flags,
                e.ext,
            );
            index += 1;
        }
    }

    pub fn module14_attract(&mut self) {
        let mut st = self.game.get_u8(at::ATTRACT_STATE);
        if self.game.get_u8(at::BRIGHTNESS) != 0
            && self.game.get_u8(at::BRIGHTNESS) != 128
            && st != 0
            && st != 2
            && st != 6
            && self.game.get_u8(at::BUTTONS_PRESSED) & 0x90 != 0
        {
            st = 9;
            self.game.set_u8(at::ATTRACT_STATE, 9);
        }
        match st {
            0 => self.fade(),
            1 => self.init_graphics(),
            2 | 6 => self.fade_out_sequence(),
            3 | 7 => self.load_new_scene(),
            4 => self.fade_in_sequence(),
            5 | 8 => self.enact_story(),
            9 => self.skip_to_file_select(),
            _ => {}
        }
    }
    pub fn fade(&mut self) {
        self.runtime.intro_handle_all_triforce_animations(self.game);
        self.game.set_u8(at::INTRO_DID_RUN_STEP, 0);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
        self.runtime.intro_periodic_sword_and_intro_flash(self.game);
        if self.game.get_u8(at::BRIGHTNESS) != 0 {
            self.dec8(at::BRIGHTNESS);
            return;
        }
        self.runtime.force_blank(self.game);
        self.game.set_u8(at::SPLIT_LINE_FLAG, 255);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
        self.game.set_u8(at::POLYHEDRAL_CHANGED, 0);
        self.inc8(at::ATTRACT_STATE);
    }
    pub fn init_graphics(&mut self) {
        self.game
            .bytes_mut()
            .fill_field(at::ATTRACT_VAR12.unbounded(), 0x51, 0);
        self.runtime.erase_tile_maps(self.game);
        self.runtime.load_bg3_gfx(self.game);
        self.game.set_u8(at::OVERWORLD_PALETTE_MODE, 4);
        self.game.set_u8(at::HUD_PALETTE, 1);
        self.game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
        self.runtime.palette_load_hud(self.game);
        self.game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0x200);
        self.runtime.palette_load_ow_bg_main(self.game);
        self.runtime.palette_load_hud(self.game);
        self.runtime.palette_load_link_armor_and_gloves(self.game);
        self.set_palette(at::MAIN_PALETTE_BUFFER, 0x1d, 0x3800);
        self.inc8(at::COLORS_CHANGED);
        self.game.set_u8(at::TEXT_SCROLL_Y, 20);
        self.build_backgrounds();
        self.game.set_u8(at::MESSAGING_MODULE, 0);
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x112);
        self.game.set_u16(at::BACK_SCROLL_Y, 0);
        self.game.set_u16(at::ATTRACT_LEGEND_CTR, 0x1010);
        self.game.set_u8(
            at::ATTRACT_STATE,
            self.game.get_u8(at::ATTRACT_STATE).wrapping_add(3),
        );
        self.screen.set_line_effect(LineEffect::StoryFrame);
        self.game.set_u8(at::RASTER_EFFECTS, 0xc0);
        self.game.set_u8(at::SCENERY_WINDOW, 0);
        self.game.set_u8(at::TEXT_WINDOW, 0);
        self.game.set_u8(at::SPRITE_WINDOW, 0xb0);
        self.game.set_u8(at::WINDOWED_VISIBLE_LAYERS, 3);
        self.game.set_u8(at::WINDOWED_BLEND_LAYERS, 0);
        self.game.set_u8(at::TINT_RED, 0x25);
        self.game.set_u8(at::TINT_GREEN, 0x45);
        self.game.set_u8(at::TINT_BLUE, 0x85);
        self.game.set_u8(at::BLEND_CONTROL, 0x10);
        self.game.set_u8(at::BLEND_MODE, 0xa3);
        self.game.set_u8(at::MUSIC_CONTROL, 6);
        self.inc8(at::ATTRACT_LEGEND_FLAG);
    }
    pub fn fade_in_step(&mut self) {
        if self.game.get_u8(at::BRIGHTNESS) != 15 {
            if (self.dec8(at::LINK_SPEED_SETTING) as i8) < 0 {
                self.inc8(at::BRIGHTNESS);
                self.game.set_u8(at::LINK_SPEED_SETTING, 1);
            }
        } else {
            self.inc8(at::ATTRACT_VAR18);
        }
    }
    pub fn fade_in_sequence(&mut self) {
        if self.game.get_u8(at::BRIGHTNESS) != 15 {
            if (self.dec8(at::LINK_SPEED_SETTING) as i8) < 0 {
                self.inc8(at::BRIGHTNESS);
                self.game.set_u8(at::LINK_SPEED_SETTING, 1);
            }
        } else {
            self.inc8(at::ATTRACT_STATE);
        }
    }
    pub fn fade_out_sequence(&mut self) {
        if self.game.get_u8(at::BRIGHTNESS) != 0 {
            if (self.dec8(at::LINK_SPEED_SETTING) as i8) < 0 {
                self.dec8(at::BRIGHTNESS);
                self.game.set_u8(at::LINK_SPEED_SETTING, 1);
            }
        } else {
            self.runtime.force_blank(self.game);
            self.runtime.erase_tile_maps(self.game);
            self.inc8(at::ATTRACT_STATE);
        }
    }
    pub fn load_new_scene(&mut self) {
        match self.game.get_u8(at::ATTRACT_SEQUENCE) {
            0 => self.scene_polka_dots(),
            1 => self.scene_world_map(),
            2 => self.scene_throne_room(),
            3 => self.prep_zelda_prison(),
            4 => self.prep_maiden_warp(),
            5 => self.scene_end_of_story(),
            _ => {}
        }
    }
    pub fn scene_polka_dots(&mut self) {
        self.game.set_u8(at::ATTRACT_NEXT_LEGEND_GFX, 0);
        self.inc8(at::ATTRACT_STATE);
        self.game.set_u8(at::BRIGHTNESS, 0);
    }
    pub fn scene_world_map(&mut self) {
        self.screen
            .set_layer_map(Layer::Front, LayerMap::large(0x1000));
        self.screen.set_layer_map(Layer::Back, LayerMap::large(0));
        self.game.set_u8(at::BLEND_CONTROL, 0x80);
        self.game.set_u8(at::BLEND_MODE, 0x21);
        self.game.set_u8(at::LAYER_MODE, 7);
        self.runtime
            .world_map_load_light_world_map(self.screen, self.game);
        self.game.set_u16(at::MAP_TILT_CENTER_Y, 0xed);
        self.game.set_u16(at::MAP_TILT_CENTER_X, 0x100);
        self.game.set_u16(at::FRONT_SCROLL_X_SHOWN, 0x80);
        self.game.set_u16(at::FRONT_SCROLL_Y_SHOWN, 0xc0);
        self.game.set_u8(at::MAP_ZOOM_TIMER, 255);
        self.control_map_zoom();
        self.game.set_u8(at::ATTRACT_VAR10, 1);
        self.inc8(at::ATTRACT_STATE);
        self.game.set_u8(at::BRIGHTNESS, 0);
    }
    pub fn dungeon_load_and_draw_entrance_room(&mut self, a: u8) {
        self.game.set_u8(at::WHICH_ENTRANCE, a);
        self.runtime.dungeon_load_entrance(self.game);
        self.game.set_u8(at::DUNG_NUM_LIT_TORCHES, 0);
        self.game.set_u8(at::HDR_DUNGEON_DARK_WITH_LANTERN, 0);
        self.runtime.dungeon_load_and_draw_room(self.game);
        self.runtime
            .dungeon_reset_torch_background_and_player(self.game);
    }
    pub fn dungeon_save_and_load_all_palettes(&mut self, a: u8, k: u8) {
        self.game.set_u8(at::SPRITE_GRAPHICS_INDEX, k);
        self.game.set_u8(at::MAIN_TILE_THEME_INDEX, a);
        self.game.set_u8(at::AUX_TILE_THEME_INDEX, a);
        self.runtime.initialize_tilesets(self.game);
        self.game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0x200);
        self.inc8(at::COLORS_CHANGED);
        self.runtime.palette_bg_and_fixed_color_black(self.game);
        self.palette_load_dungeon_bundle();
    }
    fn palette_load_dungeon_bundle(&mut self) {
        self.runtime.palette_load_sp0l(self.game);
        self.runtime.palette_load_sprite_main(self.game);
        self.runtime.palette_load_sp5l(self.game);
        self.runtime.palette_load_sp6l(self.game);
        self.runtime
            .palette_load_sprite_environment_dungeon(self.game);
        self.runtime.palette_load_hud(self.game);
        self.runtime.palette_load_dungeon_set(self.game);
    }
    pub fn scene_throne_room(&mut self) {
        self.game.set_u8(at::RASTER_EFFECTS, 0);
        self.game.set_u8(at::BLEND_CONTROL, 2);
        self.game.set_u8(at::BLEND_MODE, 0x20);
        self.game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, 10);
        self.runtime.load_common_sprites(self.game);
        let b0 = self.game.get_u16(at::ATTRACT_VAR12);
        let b1 = self.game.get_u16(at::ATTRACT_STATE);
        self.dungeon_load_and_draw_entrance_room(0x74);
        self.game.set_u16(at::ATTRACT_STATE, b1);
        self.game.set_u16(at::ATTRACT_VAR12, b0);
        self.game.set_u8(at::PALETTE_MAIN_INDOORS, 0);
        self.game.set_u8(at::PALETTE_SP0L, 0);
        self.game.set_u8(at::PALETTE_SP5L, 14);
        self.game.set_u8(at::PALETTE_SP6L, 3);
        self.dungeon_save_and_load_all_palettes(0, 0x7e);
        self.set_palette(at::MAIN_PALETTE_BUFFER, 0x1d, 0x3800);
        self.game.set_u8(at::MESSAGING_MODULE, 0);
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x113);
        self.game.set_u8(at::ATTRACT_VAR10, 2);
        self.game.set_u8(at::ATTRACT_VAR13, 0xe0);
        self.game.set_u16(at::CEL_PRIORITY_VALUE, 0x210);
        self.prep_finish();
    }
    pub fn prep_finish(&mut self) {
        self.inc8(at::ATTRACT_STATE);
        self.game.set_u8(at::BRIGHTNESS, 0);
        self.game.set_u8(at::TEXT_SCROLL_Y, 0);
        for a in [
            at::BACK_SCROLL_X_SHOWN,
            at::BACK_SCROLL_Y_SHOWN,
            at::BACK_SCROLL_X,
            at::BACK_SCROLL_Y,
        ] {
            self.game.set_u16(a, self.game.get_u16(a) & 0x1ff);
        }
    }
    pub fn prep_zelda_prison(&mut self) {
        self.game.set_u8(at::BLEND_CONTROL, 0);
        self.game.set_u8(at::BLEND_MODE, 0);
        let b0 = self.game.get_u16(at::ATTRACT_VAR12);
        let b1 = self.game.get_u16(at::ATTRACT_STATE);
        self.dungeon_load_and_draw_entrance_room(0x73);
        self.game.set_u16(at::ATTRACT_STATE, b1);
        self.game.set_u16(at::ATTRACT_VAR12, b0);
        self.game.set_u8(at::PALETTE_MAIN_INDOORS, 2);
        self.game.set_u8(at::PALETTE_SP0L, 0);
        self.game.set_u8(at::PALETTE_SP5L, 14);
        self.game.set_u8(at::PALETTE_SP6L, 3);
        self.dungeon_save_and_load_all_palettes(1, 0x7f);
        self.set_palette(at::MAIN_PALETTE_BUFFER, 0x1d, 0x3800);
        self.game.set_u8(at::MESSAGING_MODULE, 0);
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x114);
        for (a, v) in [
            (at::ATTRACT_VAR9, 148),
            (at::ATTRACT_VAR1, 0),
            (at::ATTRACT_VAR3, 0),
            (at::ATTRACT_X_BASE_HI, 0),
            (at::ATTRACT_VAR17, 0),
            (at::ATTRACT_VAR18, 0),
            (at::ATTRACT_VAR10, 255),
        ] {
            self.game.set_u8(a, v);
        }
        self.game.set_u16(at::ATTRACT_CANVAS_DST, 0x68);
        self.game.set_u16(at::CEL_PRIORITY_VALUE, 0x240);
        self.prep_finish();
    }
    pub fn prep_maiden_warp(&mut self) {
        let b0 = self.game.get_u16(at::ATTRACT_VAR12);
        let b1 = self.game.get_u16(at::ATTRACT_STATE);
        self.dungeon_load_and_draw_entrance_room(0x75);
        self.game.set_u16(at::ATTRACT_STATE, b1);
        self.game.set_u16(at::ATTRACT_VAR12, b0);
        self.game.set_u8(at::PALETTE_MAIN_INDOORS, 0);
        self.game.set_u8(at::PALETTE_SP0L, 0);
        self.game.set_u8(at::PALETTE_SP5L, 14);
        self.game.set_u8(at::PALETTE_SP6L, 3);
        self.game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
        self.palette_load_dungeon_bundle();
        self.dungeon_save_and_load_all_palettes(2, 0x7f);
        self.set_palette(at::AUX_PALETTE_BUFFER, 0x1d, 0x3800);
        self.set_palette(at::MAIN_PALETTE_BUFFER, 0x1d, 0x3800);
        self.game.set_u8(at::MESSAGING_MODULE, 0);
        self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x115);
        self.game.set_u8(at::ATTRACT_VAR10, 255);
        self.game.set_u8(at::ATTRACT_CANVAS_DST, 112);
        for (a, v) in [
            (at::ATTRACT_VAR19, 112),
            (at::ATTRACT_VAR20, 112),
            (at::ATTRACT_VAR1, 8),
            (at::ATTRACT_VAR17, 0),
            (at::ATTRACT_VAR21, 0),
            (at::ATTRACT_VAR15, 0),
            (at::ATTRACT_VAR18, 0),
            (at::ATTRACT_VAR5, 0),
            (at::ATTRACT_VAR11, 0),
        ] {
            self.game.set_u8(a, v);
        }
        self.game.set_u16(at::CEL_PRIORITY_VALUE, 0xc0);
        self.prep_finish();
    }
    pub fn scene_end_of_story(&mut self) {
        self.runtime.setup_conclusion_raster(self.screen, self.game);
        self.death_func31();
    }
    pub fn death_func31(&mut self) {
        self.inc8(at::HOLD_SCREEN_UPDATES);
        self.runtime.intro_initialize_memory_darken(self.game);
        self.runtime.overworld_load_all_palettes(self.game);
        self.game.set_u8(at::TEXT_SCROLL_Y, 0);
        for a in [
            at::MAP_TILT_CENTER_Y,
            at::MAP_TILT_CENTER_X,
            at::FRONT_SCROLL_X_SHOWN,
            at::FRONT_SCROLL_Y_SHOWN,
            at::BACK_SCROLL_X_SHOWN,
            at::BACK_SCROLL_Y_SHOWN,
        ] {
            self.game.set_u16(a, 0);
        }
        self.game.set_u8(at::MUSIC_CONTROL, 0xf1);
        self.game.set_u8(at::ATTRACT_SEQUENCE, 0);
        self.game.set_u8(at::MAIN_MODULE_INDEX, 0);
        self.game.set_u8(at::SUBMODULE_INDEX, 10);
        self.game.set_u8(at::SUBSUBMODULE_INDEX, 10);
    }
    pub fn enact_story(&mut self) {
        match self.game.get_u8(at::ATTRACT_SEQUENCE) {
            0 => self.dramatize_polka_dots(),
            1 => self.dramatize_world_map(),
            2 => self.throne_room(),
            3 => self.dramatize_prison(),
            4 => self.dramatize_agahnim_altar(),
            _ => {}
        }
    }
    pub fn zelda_prison_case0(&mut self) {
        const A: [AttractCelInfo; 6] = [
            oi(5, 25, 0x6c, 0x38, 2),
            oi(11, 25, 0x6c, 0x38, 2),
            oi(0, 0, 0x84, 0x3b, 2),
            oi(16, 0, 0x84, 0x7b, 2),
            oi(0, 16, 0xa4, 0x3b, 2),
            oi(16, 16, 0xa4, 0x7b, 2),
        ];
        if self.game.get_u8(at::ATTRACT_VAR4) == 0 {
            self.inc8(at::ATTRACT_VAR5);
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
            let v = self.game.get_u16(at::ATTRACT_CANVAS_DST).wrapping_sub(1);
            self.game.set_u16(at::ATTRACT_CANVAS_DST, v);
        }
        self.game.set_u8(at::ATTRACT_X_BASE, 0x58);
        self.game
            .set_u8(at::ATTRACT_Y_BASE, self.game.get_u8(at::ATTRACT_VAR9));
        self.draw_sprite_set2(&A);
        self.game.set_u16(at::ATTRACT_VAR7, 0xf8d9);
    }
    pub fn zelda_prison_case1(&mut self) {
        const A: [AttractCelInfo; 30] = [
            oi(5, 25, 0x6c, 0x38, 2),
            oi(11, 25, 0x6c, 0x38, 2),
            oi(0, 0, 0x84, 0x3b, 2),
            oi(16, 0, 0x84, 0x7b, 2),
            oi(0, 16, 0xa4, 0x3b, 2),
            oi(16, 16, 0xa4, 0x7b, 2),
            oi(5, 25, 0x6c, 0x38, 2),
            oi(11, 25, 0x6c, 0x38, 2),
            oi(0, 0, 0xc4, 0x3b, 2),
            oi(16, 0, 0xc2, 0x3b, 2),
            oi(0, 16, 0xe4, 0x3b, 2),
            oi(16, 16, 0xe6, 0x3b, 2),
            oi(5, 25, 0x6c, 0x38, 2),
            oi(11, 25, 0x6c, 0x38, 2),
            oi(0, 0, 0x88, 0x3b, 2),
            oi(16, 0, 0x8a, 0x3b, 2),
            oi(0, 16, 0xa8, 0x3b, 2),
            oi(16, 16, 0xaa, 0x3b, 2),
            oi(5, 25, 0x6c, 0x38, 2),
            oi(11, 25, 0x6c, 0x38, 2),
            oi(0, 0, 0x82, 0x3b, 2),
            oi(16, 0, 0x82, 0x7b, 2),
            oi(0, 16, 0xa2, 0x3b, 2),
            oi(16, 16, 0xa2, 0x7b, 2),
            oi(5, 25, 0x6c, 0x38, 2),
            oi(11, 25, 0x6c, 0x38, 2),
            oi(0, 0, 0x80, 0x3b, 2),
            oi(16, 0, 0x80, 0x7b, 2),
            oi(0, 16, 0xa0, 0x3b, 2),
            oi(16, 16, 0xa0, 0x7b, 2),
        ];
        let k;
        if self.game.get_u8(at::ATTRACT_VAR10) < 0x80 {
            self.show_timed_text_message();
            if self.game.get_u16(at::CEL_PRIORITY_VALUE) != 0 {
                k = 4;
            } else if self.game.get_u8(at::ATTRACT_VAR9) != 0x6e {
                self.dec8(at::ATTRACT_VAR9);
                k = 0;
            } else {
                k = self.prison_case1_countdown();
                if k == usize::MAX {
                    return;
                }
            }
        } else if self.game.get_u8(at::ATTRACT_VAR9) != 0x6e {
            self.dec8(at::ATTRACT_VAR9);
            k = 0;
        } else {
            k = self.prison_case1_countdown();
            if k == usize::MAX {
                return;
            }
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
            self.game.set_u16(
                at::ATTRACT_CANVAS_DST,
                self.game.get_u16(at::ATTRACT_CANVAS_DST).wrapping_sub(1),
            );
        }
        self.game.set_u8(at::ATTRACT_X_BASE, 0x58);
        self.game
            .set_u8(at::ATTRACT_Y_BASE, self.game.get_u8(at::ATTRACT_VAR9));
        self.draw_sprite_set2(&A[k * 6..k * 6 + 6]);
    }
    fn prison_case1_countdown(&mut self) -> usize {
        let v = self.game.get_u8(at::ATTRACT_VAR10);
        if v < 31 && v & 1 == 0 {
            self.dec8(at::BRIGHTNESS);
        }
        let n = self.dec8(at::ATTRACT_VAR10);
        if n == 0 {
            self.inc8(at::ATTRACT_SEQUENCE);
            self.game.set_u8(
                at::ATTRACT_STATE,
                self.game.get_u8(at::ATTRACT_STATE).wrapping_sub(2),
            );
            return usize::MAX;
        }
        if n >= 0xc0 {
            0
        } else if n >= 0xb8 {
            1
        } else if n >= 0xb0 {
            2
        } else if n >= 0xa0 {
            3
        } else {
            4
        }
    }
    pub fn zelda_prison_draw_a(&mut self) {
        let i = 64 + usize::from(self.game.get_u8(at::ATTRACT_CEL_IDX));
        let ext = if self.game.get_u8(at::ATTRACT_X_BASE_HI) != 0 {
            3
        } else {
            2
        };
        let j = (self.game.get_u8(at::ATTRACT_VAR1) >> 3) & 1;
        let x = self.game.get_u8(at::ATTRACT_X_BASE);
        let y = self.game.get_u8(at::ATTRACT_Y_BASE);
        cel::set_plain(self.game, i, x, y.wrapping_add(j), 6, 0x3d, ext);
        cel::set_plain(
            self.game,
            i + 1,
            x,
            y.wrapping_add(10),
            if j != 0 { 10 } else { 8 },
            0x3d,
            ext,
        );
        self.game.set_u8(
            at::ATTRACT_CEL_IDX,
            self.game.get_u8(at::ATTRACT_CEL_IDX).wrapping_add(2),
        );
    }
    pub fn maiden_warp_case0(&mut self) {
        if self.game.get_u8(at::ATTRACT_VAR11) != 0 {
            self.inc8(at::ATTRACT_VAR5);
        }
    }
    pub fn maiden_warp_case1(&mut self) {
        const A: [AttractCelInfo; 28] = WARP_CEL;
        const N: [usize; 8] = [2, 2, 2, 6, 6, 10, 10, 14];
        let k = usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1);
        let n = N[usize::from(self.game.get_u8(at::ATTRACT_VAR21) >> 1 & 7)];
        self.game.set_u8(at::ATTRACT_X_BASE, 110);
        self.game.set_u8(at::ATTRACT_Y_BASE, 72);
        self.draw_sprite_set2(&A[k * 14..k * 14 + n]);
        if self.game.get_u8(at::ATTRACT_VAR21) == 0 && self.game.get_u8(at::ATTRACT_VAR20) == 0x70 {
            self.game.set_u8(at::SOUND_EFFECT_2, 0x27);
        }
        if self.game.get_u8(at::ATTRACT_VAR21) == 15 {
            self.inc8(at::ATTRACT_VAR5);
        } else {
            if self.game.get_u8(at::ATTRACT_VAR21) == 6 {
                self.game.set_u8(at::INTRO_TIMES_PAL_FLASH, 0x90);
                self.game.set_u8(at::SOUND_EFFECT_2, 0x2b);
            }
            // Preserve the duplicated nested condition from the C source. The
            // inner `else` is unreachable whenever the outer condition runs.
            if self.game.get_u8(at::ATTRACT_VAR20) != 0 && self.game.get_u8(at::ATTRACT_VAR20) != 0
            {
                self.dec8(at::ATTRACT_VAR20);
            }
        }
    }
    pub fn maiden_warp_case2(&mut self) {
        const N: [usize; 8] = [4, 4, 8, 8, 12, 12, 14, 14];
        self.game.set_u8(at::ATTRACT_X_BASE, 110);
        self.game.set_u8(at::ATTRACT_Y_BASE, 72);
        let k = usize::from(self.game.get_u8(at::FRAME_COUNTER) >> 2 & 1);
        let n = N[usize::from(self.game.get_u8(at::ATTRACT_VAR21) >> 1 & 7)];
        self.draw_sprite_set2(&WARP_CEL[k * 14 + 14 - n..k * 14 + 14]);
        if self.game.get_u8(at::ATTRACT_VAR21) == 0 {
            if self.dec8(at::ATTRACT_VAR19) == 0 {
                self.inc8(at::ATTRACT_VAR5);
            }
        } else {
            self.dec8(at::ATTRACT_VAR21);
        }
    }
    pub fn maiden_warp_case3(&mut self) {
        const A: [AttractCelInfo; 3] = [
            oi(0, 0, 0xc6, 0x3d, 2),
            oi(0, 0, 0x24, 0x35, 2),
            oi(16, 0, 0x24, 0x75, 2),
        ];
        let v = self.game.get_u8(at::ATTRACT_VAR21);
        if v == 6 {
            self.inc8(at::ATTRACT_VAR15);
            self.game.set_u8(at::SOUND_EFFECT_1, 51);
        } else if v == 0x40 {
            self.game.set_u8(at::ATTRACT_VAR21, 224);
            self.inc8(at::ATTRACT_VAR5);
        } else if v < 0xf {
            let k = usize::from(v >> 3 & 1);
            self.game.set_u8(at::ATTRACT_X_BASE, [0x78, 0x70][k]);
            self.game.set_u8(at::ATTRACT_Y_BASE, 0x60);
            self.draw_sprite_set2(if k != 0 { &A[1..3] } else { &A[0..1] });
        }
        self.inc8(at::ATTRACT_VAR21);
    }
    pub fn maiden_warp_case4(&mut self) {
        self.show_timed_text_message();
        if self.game.get_u16(at::CEL_PRIORITY_VALUE) == 0 {
            let v = self.game.get_u8(at::ATTRACT_VAR21);
            if v < 31 && v & 1 == 0 {
                self.dec8(at::BRIGHTNESS);
            }
            if self.dec8(at::ATTRACT_VAR21) == 0 {
                self.inc8(at::ATTRACT_VAR22);
            }
        }
    }
    pub fn dramatize_polka_dots(&mut self) {
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            for a in [
                at::FRONT_SCROLL_Y_SHOWN,
                at::FRONT_SCROLL_X_SHOWN,
                at::BACK_SCROLL_Y_SHOWN,
            ] {
                let v = self.game.get_u8(a).wrapping_add(1);
                self.game.set_u8(a, v);
            }
            self.game.set_u8(
                at::BACK_SCROLL_X_SHOWN,
                self.game.get_u8(at::BACK_SCROLL_X_SHOWN).wrapping_sub(1),
            );
        }
        if self.game.get_u8(at::ATTRACT_LEGEND_FLAG) != 0 {
            self.build_next_image_tile_map();
            self.game.set_u8(at::ATTRACT_LEGEND_FLAG, 0);
            self.game.set_u8(
                at::ATTRACT_NEXT_LEGEND_GFX,
                self.game
                    .get_u8(at::ATTRACT_NEXT_LEGEND_GFX)
                    .wrapping_add(2),
            );
        }
        self.game.set_u8(at::BUTTONS_HELD_2, 0);
        self.game.set_u8(at::BUTTONS_PRESSED_2, 0);
        self.game.set_u8(at::BUTTONS_PRESSED, 0);
        self.runtime
            .render_text(self.game, self.save_file, self.messaging_assets);
        let ctr = self.game.get_u16(at::ATTRACT_LEGEND_CTR).wrapping_sub(1);
        self.game.set_u16(at::ATTRACT_LEGEND_CTR, ctr);
        if ctr == 0 {
            self.inc8(at::ATTRACT_SEQUENCE);
            self.game.set_u8(
                at::ATTRACT_STATE,
                self.game.get_u8(at::ATTRACT_STATE).wrapping_sub(3),
            );
        } else if ctr < 0x18 && ctr & 1 != 0 {
            self.dec8(at::BRIGHTNESS);
        }
    }
    pub fn dramatize_world_map(&mut self) {
        if self.game.get_u8(at::MAP_ZOOM_TIMER) != 0 {
            if self.game.get_u8(at::MAP_ZOOM_TIMER) < 15 {
                self.dec8(at::BRIGHTNESS);
            }
            if self.dec8(at::ATTRACT_VAR10) == 0 {
                self.game.set_u8(at::ATTRACT_VAR10, 1);
                self.dec8(at::MAP_ZOOM_TIMER);
                self.control_map_zoom();
            }
        } else {
            self.runtime.force_blank(self.game);
            self.game.set_u8(at::LAYER_MODE, 9);
            self.runtime.erase_tile_maps(self.game);
            self.inc8(at::ATTRACT_SEQUENCE);
            self.game.set_u8(
                at::ATTRACT_STATE,
                self.game.get_u8(at::ATTRACT_STATE).wrapping_sub(2),
            );
        }
    }
    pub fn throne_room(&mut self) {
        const A: [AttractCelInfo; 10] = [
            oi(16, 16, 0x2a, 0x7b, 2),
            oi(0, 16, 0x2a, 0x3b, 2),
            oi(16, 0, 0x0a, 0x7b, 2),
            oi(0, 0, 0x0a, 0x3b, 2),
            oi(0, 0, 0x0c, 0x31, 2),
            oi(16, 0, 0x0e, 0x31, 2),
            oi(32, 0, 0x0c, 0x71, 2),
            oi(0, 16, 0x2c, 0x31, 2),
            oi(16, 16, 0x2e, 0x31, 2),
            oi(32, 16, 0x2c, 0x71, 2),
        ];
        const OFF: [usize; 3] = [0, 4, 10];
        self.game.set_u8(at::ATTRACT_CEL_IDX, 0);
        if self.game.get_u8(at::ATTRACT_VAR15) == 0 {
            if self.game.get_u8(at::BRIGHTNESS) != 15 {
                self.inc8(at::BRIGHTNESS);
            } else {
                self.inc8(at::ATTRACT_VAR15);
            }
        }
        if self.game.get_u16(at::BACK_SCROLL_Y_SHOWN) == 0 {
            self.show_timed_text_message();
            if self.game.get_u16(at::CEL_PRIORITY_VALUE) == 0 {
                let v = self.game.get_u8(at::ATTRACT_VAR13);
                if v < 31 && v & 1 == 0 {
                    self.dec8(at::BRIGHTNESS);
                }
                if self.dec8(at::ATTRACT_VAR13) == 0 {
                    self.inc8(at::ATTRACT_SEQUENCE);
                    self.inc8(at::ATTRACT_STATE);
                    return;
                }
            }
        } else {
            self.game.set_u16(
                at::BACK_SCROLL_Y_SHOWN,
                self.game.get_u16(at::BACK_SCROLL_Y_SHOWN).wrapping_sub(1),
            );
            self.game.set_u16(
                at::FRONT_SCROLL_Y_SHOWN,
                self.game.get_u16(at::FRONT_SCROLL_Y_SHOWN).wrapping_sub(1),
            );
        }
        for i in (0..=1).rev() {
            let y = ([88_u16, 32][i]).wrapping_sub(self.game.get_u16(at::BACK_SCROLL_Y_SHOWN));
            if (y.wrapping_add(32) as i16) >= 0 {
                self.game.set_u8(at::ATTRACT_X_BASE, [80, 104][i]);
                self.game.set_u8(at::ATTRACT_Y_BASE, y as u8);
                self.draw_sprite_set2(&A[OFF[i]..OFF[i + 1]]);
            }
        }
        self.game.set_u16(at::ATTRACT_VAR7, 0xf8a7);
    }
    pub fn dramatize_prison(&mut self) {
        const TAB: [u8; 16] = [0, 1, 2, 3, 4, 5, 5, 5, 4, 4, 3, 3, 2, 2, 1, 1];
        self.game.set_u8(at::ATTRACT_CEL_IDX, 0);
        if self.game.get_u8(at::ATTRACT_VAR18) == 0 {
            self.fade_in_step();
        }
        self.game.set_u8(at::ATTRACT_X_BASE, 56);
        self.draw_zelda();
        if self.game.get_u8(at::ATTRACT_VAR10) >= 192 {
            self.game.set_u8(at::ATTRACT_Y_BASE, 112);
            if (self.dec8(at::ATTRACT_VAR17) as i8) < 0 {
                self.game.set_u8(at::ATTRACT_VAR17, 0xf);
            }
            let t = self
                .game
                .get_u16(at::ATTRACT_CANVAS_DST)
                .wrapping_add(u16::from(
                    TAB[usize::from(self.game.get_u8(at::ATTRACT_VAR17))],
                ));
            self.game.set_u8(at::ATTRACT_X_BASE_HI, (t >> 8) as u8);
            self.game.set_u8(at::ATTRACT_X_BASE, t as u8);
            self.zelda_prison_draw_a();
            for k in (0..=1).rev() {
                self.runtime.sprite_prep_reset_properties(self.game, k * 2);
                let x = ([32_i16, -12][k] as u16)
                    .wrapping_add(self.game.get_u16(at::ATTRACT_CANVAS_DST))
                    .wrapping_add(0x100);
                self.game.set_u8(at::ATTRACT_VAR4, x as u8);
                self.sprite_simulate_soldier(
                    k * 2,
                    x,
                    112 + 24,
                    1,
                    [9, 7][k],
                    self.game.get_u8(at::ATTRACT_VAR3),
                );
            }
            let a = self.inc8(at::ATTRACT_VAR1);
            if a & 7 == 0 {
                if self.game.get_u8(at::ATTRACT_VAR3) == 2 {
                    self.game.set_u8(at::ATTRACT_VAR3, 0xff);
                    if self.game.get_u8(at::ATTRACT_CANVAS_DST + 1) == 0 && a & 8 != 0 {
                        self.game.set_u8(at::SOUND_EFFECT_2, 4);
                    }
                }
                self.inc8(at::ATTRACT_VAR3);
            }
        }
        match self.game.get_u8(at::ATTRACT_VAR5) {
            0 => self.zelda_prison_case0(),
            1 => self.zelda_prison_case1(),
            _ => {}
        }
    }
    pub fn dramatize_agahnim_altar(&mut self) {
        if self.game.get_u8(at::ATTRACT_VAR22) != 0 {
            self.inc8(at::ATTRACT_SEQUENCE);
            self.game.set_u8(
                at::ATTRACT_STATE,
                self.game.get_u8(at::ATTRACT_STATE).wrapping_sub(2),
            );
            return;
        }
        self.game.set_u8(at::ATTRACT_CEL_IDX, 0);
        self.runtime.handle_screen_flash(self.game);
        if self.game.get_u8(at::ATTRACT_VAR18) == 0 {
            self.fade_in_step();
        }
        if self.game.get_u8(at::ATTRACT_VAR17) != 255 {
            self.inc8(at::ATTRACT_VAR17);
        }
        if self.game.get_u8(at::INTRO_TIMES_PAL_FLASH) & 4 != 0 {
            self.game.set_u8(at::SOUND_EFFECT_2, 0x2b);
        }
        match self.game.get_u8(at::ATTRACT_VAR5) {
            0 => self.maiden_warp_case0(),
            1 => self.maiden_warp_case1(),
            2 => self.maiden_warp_case2(),
            3 => self.maiden_warp_case3(),
            4 => self.maiden_warp_case4(),
            _ => {}
        }
        const X: [u16; 6] = [48, 192, 48, 192, 80, 160];
        const Y: [u16; 6] = [112, 112, 152, 152, 192, 192];
        const D: [u8; 6] = [0, 1, 0, 1, 3, 3];
        const F: [u8; 6] = [9, 9, 9, 9, 7, 9];
        for k in (0..6).rev() {
            self.runtime.sprite_prep_reset_properties(self.game, k);
            self.sprite_simulate_soldier(k, X[k], Y[k], D[k], F[k], 0);
        }
        if self.game.get_u8(at::ATTRACT_VAR17) >= 0xa0 {
            if self.game.get_u8(at::ATTRACT_CANVAS_DST) != 0x60 {
                if self.dec8(at::ATTRACT_VAR1) == 0 {
                    self.dec8(at::ATTRACT_CANVAS_DST);
                    self.game.set_u8(at::ATTRACT_VAR1, 8);
                }
            } else {
                self.inc8(at::ATTRACT_VAR11);
            }
        }
        if self.game.get_u8(at::ATTRACT_VAR15) == 0 {
            const Z0: [AttractCelInfo; 4] = [
                oi(0, 0, 3, 0x3d, 2),
                oi(8, 0, 4, 0x3d, 2),
                oi(0, 0, 0, 0x3d, 2),
                oi(8, 0, 1, 0x3d, 2),
            ];
            self.game.set_u8(at::ATTRACT_X_BASE, 116);
            self.game
                .set_u8(at::ATTRACT_Y_BASE, self.game.get_u8(at::ATTRACT_CANVAS_DST));
            let off = if self.game.get_u8(at::ATTRACT_CANVAS_DST) == 0x70 {
                0
            } else {
                2
            };
            self.draw_sprite_set2(&Z0[off..off + 2]);
            let mut k = 7usize;
            if self.game.get_u8(at::ATTRACT_CANVAS_DST) < 0x68 {
                k = usize::from(self.game.get_u8(at::ATTRACT_CANVAS_DST).wrapping_sub(0x68) & 7);
            }
            self.game
                .set_u8(at::ATTRACT_X_BASE, 0x74 + [4, 4, 3, 3, 2, 2, 1, 0][k]);
            self.game.set_u8(at::ATTRACT_Y_BASE, 0x76);
            self.draw_sprite_set2(&WARP_SPARK[k * 2..k * 2 + 2]);
        }
        let k = usize::from(self.game.get_u8(at::ATTRACT_VAR17) >> 5 & 7);
        self.game.set_u8(at::ATTRACT_X_BASE, 112);
        self.game.set_u8(at::ATTRACT_Y_BASE, 70);
        self.draw_sprite_set2(&MAIDEN[k * 6..k * 6 + 6]);
    }
    pub fn skip_to_file_select(&mut self) {
        if self.dec8(at::BRIGHTNESS) != 0 {
            return;
        }
        self.runtime.force_blank(self.game);
        self.screen
            .set_layer_map(Layer::Front, LayerMap::large(0x1000));
        self.screen.set_layer_map(Layer::Back, LayerMap::large(0));
        self.runtime.setup_conclusion_raster(self.screen, self.game);
        for a in [
            at::MAP_TILT_CENTER_Y,
            at::MAP_TILT_CENTER_X,
            at::FRONT_SCROLL_X_SHOWN,
            at::FRONT_SCROLL_Y_SHOWN,
            at::TEXT_SCROLL_Y,
        ] {
            self.game.set_u16(a, 0);
        }
        self.runtime
            .fade_music_and_reset_save_file_mirror(self.game);
    }
    pub fn show_timed_text_message(&mut self) {
        self.game
            .set_u16(at::ATTRACT_VAR12, self.game.get_u16(at::BACK_SCROLL_Y));
        self.game.set_u8(at::BUTTONS_HELD_2, 0);
        self.game.set_u8(at::BUTTONS_PRESSED_2, 0);
        self.game.set_u8(at::BUTTONS_PRESSED, 0);
        self.runtime
            .render_text(self.game, self.save_file, self.messaging_assets);
        if self.game.get_u16(at::CEL_PRIORITY_VALUE) != 0 {
            self.game.set_u16(
                at::CEL_PRIORITY_VALUE,
                self.game.get_u16(at::CEL_PRIORITY_VALUE) - 1,
            );
        }
    }
    pub fn control_map_zoom(&mut self) {
        let z = u32::from(self.game.get_u8(at::MAP_ZOOM_TIMER));
        for (i, &v) in MAP_MODE_ZOOMS1.iter().enumerate() {
            self.game
                .set_u16(at::RASTER_LINES + i * 2, ((u32::from(v) * z) >> 8) as u16);
        }
    }
    pub fn build_backgrounds(&mut self) {
        const T0: [u16; 16] = [
            0x1a0, 0x9a6, 0x89a5, 0x1a0, 0x9a5, 0x1a0, 0x1a0, 0x89a6, 0x49a5, 0x1a0, 0x1a0, 0x49a5,
            0x1a0, 0x89a5, 0xc9a5, 0x1a0,
        ];
        const T1: [u16; 4] = [0x9a1, 0x9a2, 0x9a3, 0x9a4];
        self.game.set_u8(at::LAYER_MODE, 9);
        self.game.set_u8(at::VISIBLE_LAYERS, 0x17);
        self.game.set_u8(at::BLEND_LAYERS, 0);
        self.screen
            .set_layer_map(Layer::Front, LayerMap::small(0x1000));
        self.screen.set_layer_map(Layer::Back, LayerMap::small(0));
        for k in 0..128 {
            self.game
                .set_u16(at::TILE_EDITS + 0x4 + k * 2, T0[(k / 32) * 4 + k % 4]);
        }
        self.trigger_bg_transfer(0x1000);
        for k in 0..128 {
            self.game.set_u16(
                at::TILE_EDITS + 0x4 + k * 2,
                T1[((k & 0x20) >> 4) + (k & 1)],
            );
        }
        self.trigger_bg_transfer(0);
        self.game.set_u16(at::ATTRACT_CANVAS_DST, 0);
    }
    pub fn trigger_bg_transfer(&mut self, dst: usize) {
        for block in 0..8 {
            for i in 0..128 {
                self.screen.pictures_mut()[dst + block * 128 + i] =
                    self.game.get_u16(at::TILE_EDITS + 0x4 + i * 2);
            }
        }
    }
    pub fn draw_preloaded_sprite(
        &mut self,
        xp: &[u8],
        yp: &[u8],
        cp: &[u8],
        fp: &[u8],
        ep: &[u8],
        n: usize,
    ) {
        let count = n + 1;
        let mut oi = 64 + usize::from(self.game.get_u8(at::ATTRACT_CEL_IDX));
        self.game.set_u8(
            at::ATTRACT_CEL_IDX,
            self.game
                .get_u8(at::ATTRACT_CEL_IDX)
                .wrapping_add(count as u8),
        );
        for j in (0..=n).rev() {
            cel::set_plain(
                self.game,
                oi,
                self.game.get_u8(at::ATTRACT_X_BASE).wrapping_add(xp[j]),
                self.game.get_u8(at::ATTRACT_Y_BASE).wrapping_add(yp[j]),
                cp[j],
                fp[j],
                ep[j],
            );
            oi += 1;
        }
    }
    pub fn draw_zelda(&mut self) {
        let i = 64 + usize::from(self.game.get_u8(at::ATTRACT_CEL_IDX));
        let y = self.game.get_u8(at::ATTRACT_X_BASE);
        cel::set_plain(self.game, i, 0x60, y, 0x28, 0x29, 2);
        cel::set_plain(self.game, i + 1, 0x60, y.wrapping_add(10), 0x2a, 0x29, 2);
        self.game.set_u8(
            at::ATTRACT_CEL_IDX,
            self.game.get_u8(at::ATTRACT_CEL_IDX).wrapping_add(2),
        );
    }
    pub fn sprite_simulate_soldier(
        &mut self,
        k: usize,
        x: u16,
        y: u16,
        dir: u8,
        flags: u8,
        gfx: u8,
    ) {
        self.runtime.sprite_set_x(self.game, k, x);
        self.runtime.sprite_set_y(self.game, k, y);
        self.game.set_sprite_z(k, 0);
        self.runtime.sprite_get_16_bit_coords(self.game, k);
        self.game.set_sprite_scratch_d(k, dir);
        self.game.set_sprite_head_direction(k, dir);
        self.game
            .set_sprite_graphics(k, [11, 4, 0, 7][usize::from(dir)] + gfx);
        self.game.set_sprite_flags3(k, 16);
        self.game.set_sprite_object_priority(k, 0);
        self.game.set_sprite_cel_flags(k, flags | 0x30);
        self.game
            .set_sprite_kind(k, if flags == 9 { 0x41 } else { 0x43 });
        self.game.set_sprite_flags2(k, 7);
        let i = k * 8;
        self.game.set_u16(at::CEL_CUR_PTR, (0x800 + i * 4) as u16);
        self.game.set_u16(at::CEL_EXT_CUR_PTR, (0xa20 + i) as u16);
        self.runtime.guard_handle_all_animation(self.game, k);
    }
    pub fn build_next_image_tile_map(&mut self) {
        let legends: [&[u8]; 4] = [&LEGEND_0, &LEGEND_1, &LEGEND_2, &LEGEND_3];
        let src = legends[usize::from(self.game.get_u8(at::ATTRACT_NEXT_LEGEND_GFX) >> 1)];
        self.game
            .bytes_at_mut(at::TILE_EDITS, src.len())
            .copy_from_slice(src);
        self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
    }
}

const WARP_CEL: [AttractCelInfo; 28] = [
    oi(0, 0, 0xce, 0x35, 0),
    oi(28, 0, 0xce, 0x35, 0),
    oi(-2, 3, 0x26, 0x75, 0),
    oi(30, 3, 0x26, 0x35, 0),
    oi(-2, 11, 0x36, 0x75, 0),
    oi(30, 11, 0x36, 0x35, 0),
    oi(0, 16, 0x26, 0x75, 0),
    oi(28, 16, 0x26, 0x35, 0),
    oi(0, 24, 0x36, 0x75, 0),
    oi(28, 24, 0x36, 0x35, 0),
    oi(2, 16, 0x20, 0x35, 2),
    oi(18, 16, 0x20, 0x75, 2),
    oi(2, 32, 0x20, 0xb5, 2),
    oi(18, 32, 0x20, 0xf5, 2),
    oi(0, 0, 0xce, 0x37, 0),
    oi(28, 0, 0xce, 0x37, 0),
    oi(-2, 3, 0x26, 0x77, 0),
    oi(30, 3, 0x26, 0x37, 0),
    oi(-2, 11, 0x36, 0x77, 0),
    oi(30, 11, 0x36, 0x37, 0),
    oi(0, 16, 0x26, 0x77, 0),
    oi(28, 16, 0x26, 0x37, 0),
    oi(0, 24, 0x36, 0x77, 0),
    oi(28, 24, 0x36, 0x37, 0),
    oi(2, 16, 0x22, 0x37, 2),
    oi(18, 16, 0x22, 0x77, 2),
    oi(2, 32, 0x22, 0xb7, 2),
    oi(18, 32, 0x22, 0xf7, 2),
];
const WARP_SPARK: [AttractCelInfo; 16] = [
    oi(0, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(2, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(2, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(4, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(4, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(6, 0, 0x6c, 0x38, 2),
    oi(0, 0, 0x6c, 0x38, 2),
    oi(8, 0, 0x6c, 0x38, 2),
];
const MAIDEN: [AttractCelInfo; 48] = [
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x82, 0x3b, 2),
    oi(16, 0, 0x82, 0x7b, 2),
    oi(0, 16, 0xa2, 0x3b, 2),
    oi(16, 16, 0xa2, 0x7b, 2),
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x80, 0x3b, 2),
    oi(16, 0, 0x82, 0x7b, 2),
    oi(0, 16, 0xa0, 0x3b, 2),
    oi(16, 16, 0xa2, 0x7b, 2),
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x82, 0x3b, 2),
    oi(16, 0, 0x82, 0x7b, 2),
    oi(0, 16, 0xa2, 0x3b, 2),
    oi(16, 16, 0xa2, 0x7b, 2),
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x82, 0x3b, 2),
    oi(16, 0, 0x80, 0x7b, 2),
    oi(0, 16, 0xa2, 0x3b, 2),
    oi(16, 16, 0xa0, 0x7b, 2),
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x82, 0x3b, 2),
    oi(16, 0, 0x82, 0x7b, 2),
    oi(0, 16, 0xa2, 0x3b, 2),
    oi(16, 16, 0xa2, 0x7b, 2),
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x80, 0x3b, 2),
    oi(16, 0, 0x82, 0x7b, 2),
    oi(0, 16, 0xa0, 0x3b, 2),
    oi(16, 16, 0xa2, 0x7b, 2),
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x82, 0x3b, 2),
    oi(16, 0, 0x82, 0x7b, 2),
    oi(0, 16, 0xa2, 0x3b, 2),
    oi(16, 16, 0xa2, 0x7b, 2),
    oi(5, 25, 0x6c, 0x38, 2),
    oi(11, 25, 0x6c, 0x38, 2),
    oi(0, 0, 0x80, 0x3b, 2),
    oi(16, 0, 0x80, 0x7b, 2),
    oi(0, 16, 0xa0, 0x3b, 2),
    oi(16, 16, 0xa0, 0x7b, 2),
];

const LEGEND_0: [u8; 158] = [
    0x61, 0x65, 0x40, 0x28, 0, 0x35, 0x61, 0x85, 0x40, 0x28, 0x10, 0x35, 0x61, 0xa5, 0, 0x29, 1,
    0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 3, 0x31, 3, 0x71,
    2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 2, 0x35, 1, 0x35, 0x61,
    0xc5, 0, 0x29, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11,
    0x35, 0x12, 0x35, 0x11, 0x35, 0x13, 0x35, 0x13, 0x75, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11,
    0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x12, 0x35, 0x11, 0x35, 0x61, 0xe5, 0,
    0x29, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21,
    0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21,
    0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x21, 0x35, 0x20, 0x35, 0x62, 5, 0x40, 0x28, 0, 0xb5,
    0xff, 0x61,
];
const LEGEND_1: [u8; 238] = [
    0x61, 0x65, 0x40, 0x28, 0, 0x35, 0x61, 0x85, 0, 0x13, 0x10, 0x35, 0x4e, 0x75, 0x6e, 0x35, 0x10,
    0x35, 0x4e, 0x35, 0x10, 0x35, 0x4c, 0x35, 0x10, 0x35, 0x4e, 0x75, 0x49, 0x35, 0x61, 0x8f, 0x40,
    8, 0x10, 0x35, 0x61, 0x94, 0, 0xb, 0x4e, 0x75, 0x6e, 0x35, 0x10, 0x35, 0x4e, 0x35, 0x10, 0x35,
    0x4c, 0x35, 0x61, 0xa5, 0, 0x29, 0x5f, 0x75, 0x5e, 0x75, 0x7e, 0x35, 0x7f, 0x35, 0x5e, 0x35,
    0x5f, 0x35, 0x4d, 0x35, 0x5f, 0x75, 0x5e, 0x75, 0x4a, 0x35, 0x4b, 0x35, 0x10, 0x35, 0x49, 0x75,
    0x10, 0x35, 0x5f, 0x75, 0x5e, 0x75, 0x7e, 0x35, 0x7f, 0x35, 0x5e, 0x35, 0x5f, 0x35, 0x4d, 0x35,
    0x61, 0xc5, 0, 0x29, 0x50, 0x35, 0x51, 0x35, 0x52, 0x35, 0x53, 0x35, 0x54, 0x35, 0x55, 0x35,
    0x56, 0x35, 0x57, 0x35, 0x58, 0x35, 0x59, 0x35, 0x5a, 0x35, 0x5b, 0x35, 0x5c, 0x35, 0x5d, 0x35,
    0x50, 0x35, 0x51, 0x35, 0x52, 0x35, 0x53, 0x35, 0x54, 0x35, 0x55, 0x35, 0x56, 0x35, 0x61, 0xe5,
    0, 0x29, 0x60, 0x35, 0x61, 0x35, 0x62, 0x35, 0x63, 0x35, 0x64, 0x35, 0x65, 0x35, 0x66, 0x35,
    0x67, 0x35, 0x68, 0x35, 0x69, 0x35, 0x6a, 0x35, 0x6b, 0x35, 0x6c, 0x35, 0x6d, 0x35, 0x60, 0x35,
    0x61, 0x35, 0x62, 0x35, 0x63, 0x35, 0x64, 0x35, 0x65, 0x35, 0x66, 0x35, 0x62, 5, 0, 0x29, 0x70,
    0x35, 0x71, 0x35, 0x72, 0x35, 0x73, 0x35, 0x74, 0x35, 0x75, 0x35, 0x76, 0x35, 0x77, 0x35, 0x78,
    0x35, 0x79, 0x35, 0x7a, 0x35, 0x7b, 0x35, 0x7c, 0x35, 0x7d, 0x35, 0x70, 0x35, 0x71, 0x35, 0x72,
    0x35, 0x73, 0x35, 0x74, 0x35, 0x75, 0x35, 0x76, 0x35, 0xff, 0x61,
];
const LEGEND_2: [u8; 200] = [
    0x61, 0x65, 0x40, 0x28, 0, 0x35, 0x61, 0x85, 0x40, 0x28, 0x10, 0x35, 0x61, 0xa5, 0, 0x1d, 0x22,
    0x35, 0x23, 0x35, 0x10, 0x35, 0x22, 0x35, 0x23, 0x35, 0x10, 0x35, 0x22, 0x35, 0x23, 0x35, 0x10,
    0x35, 0x22, 0x35, 0x23, 0x35, 0x10, 0x35, 0x10, 0x75, 0x23, 0x75, 0x22, 0x75, 0x61, 0xb4, 0x40,
    6, 0x10, 0x35, 0x61, 0xb8, 0, 3, 0x23, 0x75, 0x22, 0x75, 0x61, 0xc5, 0, 0x29, 4, 0x35, 5, 0x35,
    6, 0x35, 4, 0x35, 5, 0x35, 6, 0x35, 4, 0x35, 5, 0x35, 6, 0x35, 4, 0x35, 5, 0x35, 6, 0x35, 6,
    0x75, 5, 0x75, 4, 0x75, 0x10, 0x75, 0x23, 0x75, 0x22, 0x75, 6, 0x75, 5, 0x75, 4, 0x75, 0x61,
    0xe5, 0, 0x29, 0x14, 0x35, 0x15, 0x35, 0x16, 0x35, 0x14, 0x35, 0x15, 0x35, 0x16, 0x35, 0x14,
    0x35, 0x15, 0x35, 0x16, 0x35, 0x14, 0x35, 0x15, 0x35, 0x16, 0x35, 0x16, 0x75, 0x15, 0x75, 0x14,
    0x75, 6, 0x75, 5, 0x75, 4, 0x75, 0x16, 0x75, 0x15, 0x75, 0x14, 0x75, 0x62, 5, 0, 0x29, 0x24,
    0x35, 0x25, 0x35, 0x26, 0x35, 0x24, 0x35, 0x25, 0x35, 0x26, 0x35, 0x24, 0x35, 0x25, 0x35, 0x26,
    0x35, 0x24, 0x35, 0x25, 0x35, 0x26, 0x35, 0x26, 0x75, 0x25, 0x75, 0x24, 0x75, 0x26, 0x75, 0x25,
    0x75, 0x24, 0x75, 0x26, 0x75, 0x25, 0x75, 0x24, 0x75, 0xff, 0x61,
];
const LEGEND_3: [u8; 266] = [
    0x61, 0x65, 0, 0x29, 0, 0x35, 0, 0x35, 0x1b, 0x35, 0x30, 0x35, 0x31, 0x35, 0x32, 0x35, 0, 0x35,
    0, 0x35, 0, 0x35, 0x33, 0x35, 0x41, 0x35, 0x41, 0x75, 0x33, 0x75, 0, 0x75, 0, 0x75, 0, 0x75,
    0x32, 0x75, 0x31, 0x75, 0x30, 0x75, 0x1b, 0x75, 0, 0x75, 0x61, 0x85, 0x40, 0x1e, 0x10, 0x35,
    0x61, 0x86, 0, 9, 0x34, 0x35, 0xb, 0x35, 0x40, 0x35, 0x41, 0x35, 0x42, 0x35, 0x61, 0x95, 0, 9,
    0x42, 0x75, 0x41, 0x75, 0x40, 0x75, 0xb, 0x75, 0x34, 0x75, 0x61, 0xa5, 0, 0x29, 0x43, 0x35,
    0x44, 0x35, 7, 0x35, 8, 0x35, 9, 0x35, 0xa, 0x35, 0x10, 0x35, 0xc, 0x35, 0xd, 0x35, 0xe, 0x35,
    0xf, 0x35, 0xf, 0x75, 0xe, 0x75, 0xd, 0x75, 0xc, 0x75, 0x10, 0x75, 0xa, 0x75, 9, 0x75, 8, 0x75,
    7, 0x75, 0x44, 0x75, 0x61, 0xc5, 0, 0x29, 0x35, 0x35, 0x36, 0x35, 0x17, 0x35, 0x18, 0x35, 0x19,
    0x35, 0x1a, 0x35, 0x10, 0x35, 0x1c, 0x35, 0x1d, 0x35, 0x1e, 0x35, 0x1f, 0x35, 0x1f, 0x75, 0x1e,
    0x75, 0x1d, 0x75, 0x1c, 0x75, 0x10, 0x75, 0x1a, 0x75, 0x19, 0x75, 0x18, 0x75, 0x17, 0x75, 0x36,
    0x75, 0x61, 0xe5, 0, 0x29, 0x45, 0x35, 0x46, 0x35, 0x27, 0x35, 0x28, 0x35, 0x29, 0x35, 0x2a,
    0x35, 0x2b, 0x35, 0x2c, 0x35, 0x2d, 0x35, 0x2e, 0x35, 0x2f, 0x35, 0x2f, 0x75, 0x2e, 0x75, 0x2d,
    0x75, 0x2c, 0x75, 0x2b, 0x75, 0x2a, 0x75, 0x29, 0x75, 0x28, 0x75, 0x27, 0x75, 0x46, 0x75, 0x62,
    5, 0, 0x29, 0x47, 0x35, 0x48, 0x35, 0x37, 0x35, 0x38, 0x35, 0x39, 0x35, 0x3a, 0x35, 0x3b, 0x35,
    0x3c, 0x35, 0x3d, 0x35, 0x3e, 0x35, 0x3f, 0x35, 0x3f, 0x75, 0x3e, 0x75, 0x3d, 0x75, 0x3c, 0x75,
    0x3b, 0x75, 0x3a, 0x75, 0x39, 0x75, 0x38, 0x75, 0x37, 0x75, 0x48, 0x75, 0xff, 0,
];

#[cfg(test)]
mod tests {
    use super::*;
    use z3_console::console_screen::ConsoleScreen;
    use z3_mapping::{OriginalImage, OriginalPlace};
    use z3_snes::{dma::Dma, ppu::Ppu};

    struct Rt;
    impl AttractRuntime for Rt {}
    fn with_attract(f: impl FnOnce(&mut Attract<'_, '_, '_, '_, Rt>)) {
        let mut bytes = crate::new_memory();
        let mut display = Ppu::new();
        let mut transfer = Dma::new();
        let mut rt = Rt;
        let mut save_file = [0; 0x2000];
        let messages: [&[u8]; 0] = [];
        let dictionary: [&[u8]; 0] = [];
        let messaging_assets = MessagingAssets {
            dialogue_flags: 0,
            dictionary: &dictionary,
            messages: &messages,
            font_tiles: &[],
            font_widths: &[],
            light_overworld_tilemap: &[],
            dungeon_map_floor_layout: &[],
            dungeon_map_info: &[],
        };
        let mut game = Game::new(&mut bytes);
        let mut a = Attract {
            game: &mut game,
            save_file: &mut save_file,
            screen: &mut ConsoleScreen {
                dma: &mut transfer,
                ppu: &mut display,
            },
            messaging_assets: &messaging_assets,
            runtime: &mut rt,
        };
        f(&mut a);
    }
    #[test]
    fn zoom_uses_exact_fixed_point_product() {
        with_attract(|a| {
            a.game.set_u8(at::MAP_ZOOM_TIMER, 255);
            a.control_map_zoom();
            assert_eq!(a.game.get_u16(at::RASTER_LINES), 373);
            assert_eq!(a.game.get_u16(at::RASTER_LINES + 478), 256);
        });
    }
    #[test]
    fn draw_set_is_reverse_order_like_c_loop() {
        with_attract(|a| {
            a.game.set_u8(at::ATTRACT_X_BASE, 10);
            a.game.set_u8(at::ATTRACT_Y_BASE, 20);
            a.draw_sprite_set2(&[oi(1, 2, 3, 4, 0), oi(5, 6, 7, 8, 2)]);
            assert_eq!(
                a.game.bytes_at(at::CEL_BUF + 0x100, 8),
                &[15, 26, 7, 8, 11, 22, 3, 4]
            );
            assert_eq!(a.game.get_u8(at::ATTRACT_CEL_IDX), 2);
        });
    }
    #[test]
    fn legend_copies_exact_size_and_sets_upload_flag() {
        with_attract(|a| {
            a.game.set_u8(at::ATTRACT_NEXT_LEGEND_GFX, 6);
            a.build_next_image_tile_map();
            assert_eq!(a.game.bytes_at(at::TILE_EDITS, LEGEND_3.len()), &LEGEND_3);
            assert_eq!(a.game.get_u8(at::PENDING_MAP_STRIPES), 1);
        });
    }
    #[test]
    fn fade_cadence_preserves_wrapping_signed_test() {
        with_attract(|a| {
            a.game.set_u8(at::LINK_SPEED_SETTING, 0);
            a.fade_in_step();
            assert_eq!(a.game.get_u8(at::BRIGHTNESS), 1);
            assert_eq!(a.game.get_u8(at::LINK_SPEED_SETTING), 1);
            a.game.set_u8(at::BRIGHTNESS, 15);
            a.fade_in_step();
            assert_eq!(a.game.get_u8(at::ATTRACT_VAR18), 1);
        });
    }

    #[test]
    fn maiden_case1_preserves_duplicated_conditional_quirk() {
        with_attract(|a| {
            a.game.set_u8(at::ATTRACT_VAR20, 0);
            a.game.set_u8(at::ATTRACT_VAR21, 2);
            a.maiden_warp_case1();
            assert_eq!(a.game.get_u8(at::ATTRACT_VAR21), 2);
            a.game.set_u8(at::ATTRACT_VAR20, 1);
            a.maiden_warp_case1();
            assert_eq!(a.game.get_u8(at::ATTRACT_VAR20), 0);
            assert_eq!(a.game.get_u8(at::ATTRACT_VAR21), 2);
        });
    }

    /// The pre-migration implementation, written with the raw sprite-pool
    /// addresses the module used to declare.
    fn raw_simulate_soldier(
        game: &mut Game<'_>,
        k: usize,
        x: u16,
        y: u16,
        dir: u8,
        flags: u8,
        gfx: u8,
    ) {
        let raw = |place: at::Field| at::Field::original(place.address());
        game.set_u8(raw(at::SPRITE_X_LO) + k, x as u8);
        game.set_u8(raw(at::SPRITE_X_HI) + k, (x >> 8) as u8);
        game.set_u8(raw(at::SPRITE_Y_LO) + k, y as u8);
        game.set_u8(raw(at::SPRITE_Y_HI) + k, (y >> 8) as u8);
        game.set_u8(raw(at::SPRITE_Z) + k, 0);
        game.set_u16(
            at::CUR_SPRITE_X,
            u16::from(game.get_u8(raw(at::SPRITE_X_LO) + k))
                | u16::from(game.get_u8(raw(at::SPRITE_X_HI) + k)) << 8,
        );
        game.set_u16(
            at::CUR_SPRITE_Y,
            u16::from(game.get_u8(raw(at::SPRITE_Y_LO) + k))
                | u16::from(game.get_u8(raw(at::SPRITE_Y_HI) + k)) << 8,
        );
        game.set_u8(raw(at::SPRITE_D) + k, dir);
        game.set_u8(raw(at::SPRITE_HEAD_DIR) + k, dir);
        game.set_u8(
            raw(at::SPRITE_GRAPHICS) + k,
            [11, 4, 0, 7][usize::from(dir)] + gfx,
        );
        game.set_u8(raw(at::SPRITE_FLAGS3) + k, 16);
        game.set_u8(raw(at::SPRITE_OBJ_PRIO) + k, 0);
        game.set_u8(raw(at::SPRITE_CEL_FLAGS) + k, flags | 0x30);
        game.set_u8(
            raw(at::SPRITE_TYPE) + k,
            if flags == 9 { 0x41 } else { 0x43 },
        );
        game.set_u8(raw(at::SPRITE_FLAGS2) + k, 7);
        let i = k * 8;
        game.set_u16(at::CEL_CUR_PTR, (0x800 + i * 4) as u16);
        game.set_u16(at::CEL_EXT_CUR_PTR, (0xa20 + i) as u16);
    }
    #[test]
    fn simulated_soldier_sprite_views_match_pre_migration_raw_writes() {
        let mut seed = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for k in [0usize, 1, 5, 15, 17, 40] {
            for dir in 0..4u8 {
                for flags in [0u8, 1, 8, 9, 10, 0x30, 0x81, 255] {
                    for (x, y, gfx) in [(0u16, 0u16, 0u8), (0x1234, 0xfedc, 3), (0xffff, 1, 244)] {
                        let mut image = crate::new_memory();
                        for address in 0..0x2000 {
                            image.legacy_write(address, next() as u8);
                        }
                        let mut expected = image.clone();
                        raw_simulate_soldier(
                            &mut Game::new(&mut expected),
                            k,
                            x,
                            y,
                            dir,
                            flags,
                            gfx,
                        );
                        let mut actual = image;
                        let mut game = Game::new(&mut actual);
                        let mut rt = Rt;
                        let mut save_file = [0; 0x2000];
                        let (mut transfer, mut display) = (Dma::new(), Ppu::new());
                        let assets = MessagingAssets {
                            dialogue_flags: 0,
                            dictionary: &[],
                            messages: &[],
                            font_tiles: &[],
                            font_widths: &[],
                            light_overworld_tilemap: &[],
                            dungeon_map_floor_layout: &[],
                            dungeon_map_info: &[],
                        };
                        Attract {
                            game: &mut game,
                            save_file: &mut save_file,
                            screen: &mut ConsoleScreen {
                                dma: &mut transfer,
                                ppu: &mut display,
                            },
                            messaging_assets: &assets,
                            runtime: &mut rt,
                        }
                        .sprite_simulate_soldier(k, x, y, dir, flags, gfx);
                        assert!(
                            actual == expected,
                            "k {k} dir {dir} flags {flags} x {x:#x} y {y:#x} gfx {gfx}"
                        );
                    }
                }
            }
        }
    }
}
