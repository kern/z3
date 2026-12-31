//! Opening, Triforce-room, ending, and credits state machines.
//!
//! This is a mechanical port of `c/src/ending.c`.  Fields overlap as in the
//! original, and every arithmetic operation that was byte/word sized in C is explicitly wrapping here.

use crate::fields::{self as at, Field};
use crate::screen::{Layer, LayerMap};
use crate::{cel, game::Game, sprite_state::SpriteField};
use z3_engine::numbers::Amount;

pub const POLYHEDRAL_PALETTE: [u16; 8] = [0, 0x14d, 0x1b0, 0x1f3, 0x256, 0x279, 0x2fd, 0x35f];
pub const ENDING_TAB1: [u16; 16] = [
    0x1000, 2, 0x1002, 0x1012, 0x1004, 0x1006, 0x1010, 0x1014, 0x100a, 0x1016, 0x5d, 0x64, 0x100e,
    0x1008, 0x1018, 0x180,
];
pub const ENDING_SPRITE_PACK: [u8; 17] = [
    0x28, 0x46, 0x27, 0x2e, 0x2b, 0x2b, 0x0e, 0x2c, 0x1a, 0x29, 0x47, 0x28, 0x27, 0x28, 0x2a, 0x28,
    0x2d,
];
pub const ENDING_SPRITE_PAL: [u8; 17] = [
    1, 0x40, 1, 4, 1, 1, 1, 0x11, 1, 1, 0x47, 0x40, 1, 1, 1, 1, 1,
];
pub const ENDING_TARGET_Y: [u16; 16] = [
    0x6f2, 0x210, 0x72c, 0xc00, 0x10c, 0xa9b, 0x10, 0x510, 0x89, 0xa8e, 0x222c, 0x2510, 0x826,
    0x5c, 0x20a, 0x30,
];
pub const ENDING_TARGET_X: [u16; 16] = [
    0x77f, 0x480, 0x193, 0xaa, 0x878, 0x847, 0x4fd, 0xc57, 0x40f, 0x478, 0xa00, 0x200, 0x201,
    0xaa1, 0x26f, 0,
];
pub const ENDING_Y_VEL: [i8; 16] = [-1, -1, 1, -1, 1, 1, 0, 1, 0, -1, -1, 0, 0, 0, 1, -1];
pub const ENDING_X_VEL: [i8; 16] = [0, 0, -1, 0, 0, -1, 1, 0, -1, 0, 0, 0, 1, -1, 1, 0];
pub const ENDING_SPRITES_IDX: [u8; 17] = [
    0, 12, 14, 21, 28, 31, 35, 38, 40, 41, 52, 58, 64, 71, 72, 79, 85,
];
pub const ENDING_SPRITES_X: [u16; 85] = [
    0x1e0, 0x200, 0x1ed, 0x203, 0x1da, 0x216, 0x1c8, 0x228, 0x1c0, 0x1e0, 0x208, 0x228, 0xf8, 0xf0,
    0x278, 0x298, 0x1e0, 0x200, 0x220, 0x288, 0x1e2, 0xe0, 0x150, 0xe8, 0x168, 0x128, 0x170, 0x170,
    0x335, 0x335, 0x300, 0xb8, 0xce, 0xac, 0xc4, 0x3b0, 0x390, 0x3d0, 0xf8, 0xc8, 0x80, 0xf8, 0xf8,
    0xf8, 0xf8, 0xf8, 0xe8, 0xf8, 0xd8, 0xf8, 0xc8, 0x108, 0x70, 0x70, 0x70, 0x68, 0x88, 0x70,
    0x40, 0x70, 0x4f, 0x61, 0x37, 0x79, 0xc8, 0x278, 0x258, 0x1d8, 0x1c8, 0x188, 0x270, 0x180,
    0x2e8, 0x270, 0x270, 0x2a0, 0x2a0, 0x2a4, 0x2fc, 0x76, 0x73, 0x76, 0, 0xd0, 0x80,
];
pub const ENDING_SPRITES_Y: [u16; 85] = [
    0x158, 0x158, 0x138, 0x138, 0x140, 0x140, 0x150, 0x150, 0x120, 0x120, 0x120, 0x120, 0x60, 0x37,
    0xc2, 0xc2, 0x16b, 0x16c, 0x16b, 0xb8, 0x16b, 0x80, 0x60, 0x146, 0x146, 0x1c6, 0x70, 0x70,
    0x128, 0x128, 0x16f, 0xf5, 0xfc, 0x10d, 0x10d, 0x40, 0x40, 0x40, 0x150, 0x158, 0xf4, 0x120,
    0x120, 0x120, 0x120, 0x120, 0x108, 0x100, 0xd8, 0xd8, 0xf0, 0xf0, 0x3c, 0x3c, 0x3c, 0x90, 0x80,
    0x3c, 0x16c, 0x16c, 0x174, 0x174, 0x175, 0x175, 0x250, 0x2b0, 0x2b0, 0x2a0, 0x2b0, 0x2b0,
    0x2b8, 0xd8, 0x24b, 0x1b0, 0x1c8, 0x1c8, 0x1b0, 0x230, 0x230, 0x8b, 0x83, 0x85, 0x2c, 0xf8,
    0x100,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IntroSpriteEnt {
    pub x: i8,
    pub y: i8,
    pub charnum: u8,
    pub flags: u8,
    pub ext: u8,
}

/// Cross-module effects requested by the ending sequence.
///
/// Each variant names one existing C entry point; dispatch is exhaustive in
/// production so a missing route cannot turn into a silent string mismatch.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EndingCall {
    ApplyPaletteFilterBounce,
    BirdTravelFinishDoit,
    CallForDuckIndoors,
    ConditionalMosaicControl,
    DungeonHandleLayerEffect,
    DungeonLoadAndDrawRoom,
    DungeonLoadEntrance,
    DungeonLoadPalettes,
    EnableForceBlank,
    EraseTileMapsNormal,
    EraseTileMapsTriforce,
    FluteMenuLoadSelectedScreen,
    GraphicsLoadChrHalfSlot,
    HudRebuildIndoor,
    InitializeTilesets,
    LinkCelMain,
    LinkHandleMovingAnimationFullLongEntry,
    LinkHandleVelocity,
    LinkResetPropertiesA,
    LoadCommonSprites,
    LoadCreditsSongs,
    LoadDefaultGraphics,
    LoadFollowerGraphics,
    LoadItemGfxIntoMemory4BppBuffer,
    LoadOwMusicIfNeeded,
    LoadOverworldFromDungeon,
    MainShowTextMessage,
    Module0802LoadAndAdvance,
    OverworldHandleMapScroll,
    OverworldLoadScreensPaletteSet,
    OverworldCopyPalettesToCache,
    OverworldEnterSpecialArea,
    OverworldLoadAllPalettes,
    OverworldLoadAndBuildScreen,
    OverworldLoadOverlayAndMap,
    OverworldLoadOverlays2,
    OverworldLoadPalettesInner,
    OverworldSetFixedColAndScroll,
    PaletteFilterBlindingWhiteTriforce,
    PaletteFilterSp5F,
    PaletteFilterWishPondsInner,
    PaletteAnimGetMasterSword2,
    PaletteFadeIntro2,
    PaletteFadeIntroOneStep,
    PaletteLoadHud,
    PaletteLoadOwbg2,
    PaletteRevertTranslucencySwap,
    PaletteSetOwBgColor,
    RenderText,
    ResetTransitionPropsAndAdvanceResetInterface,
    SaveDungeonKeys,
    SetBackdropcolorBlack,
    SpecialOverworldCopyPalettesToCache,
    SpriteMain,
    SpriteSpawnBatCrashCutscene,
    TextGenerateMessagePointers,
    TransferFontToCanvas,
    TriforceRoomLinkApproachTriforce,
}

/// Only calls whose implementations live in another C translation unit.
pub trait EndingRuntime {
    fn call(&mut self, _call: EndingCall, _game: &mut Game<'_>) {}
    fn set_layer_map(&mut self, _layer: Layer, _map: LayerMap) {}
    fn sprite_reset(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_set_x(&mut self, game: &mut Game<'_>, k: usize, x: u16) {
        game.set_sprite_x_low(k, x as u8);
        game.set_sprite_x_high(k, (x >> 8) as u8);
    }
    fn sprite_set_y(&mut self, game: &mut Game<'_>, k: usize, y: u16) {
        game.set_sprite_y_low(k, y as u8);
        game.set_sprite_y_high(k, (y >> 8) as u8);
    }
    fn sprite_move_xy(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_active_main(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_draw_shadow(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn cel_allocate_region_a(&mut self, _game: &mut Game<'_>, _bytes: u8) {}
    fn sprite_get_16_bit_coords(&mut self, _game: &mut Game<'_>, _k: usize) {}
    fn sprite_draw_multiple(
        &mut self,
        _game: &mut Game<'_>,
        _k: usize,
        _entries: &[DrawMultipleData],
    ) {
    }
    fn ending_map_data(&self) -> &[u16] {
        &[]
    }
    fn ending_credits_text(&self) -> &[u8] {
        &[]
    }
    fn ending_credits_offsets(&self) -> &[u16] {
        &[]
    }
    fn ending_scene_text(&self) -> &[u8] {
        &[]
    }
    fn ending_scene_offsets(&self) -> &[u16] {
        &[]
    }
    fn random_number(&mut self, _game: &mut Game<'_>) -> u8 {
        0
    }
    fn generated_end_sequence_15(&self, _frame: u8) -> u8 {
        0
    }
    fn decompress_animated_overworld_tiles(&mut self, _game: &mut Game<'_>, _set: u8) {}
    fn get_overworld_bg_palette(&mut self, _screen: u8) -> u8 {
        0
    }
    fn overworld_load_palettes(&mut self, _game: &mut Game<'_>, _bg: u8, _sprites: u8) {}
    fn decompress_animated_dungeon_tiles(&mut self, _game: &mut Game<'_>, _set: u8) {}
    fn dungeon_palette_info(&mut self, _index: u8) -> (u8, u8) {
        (0, 0)
    }
    fn health_after_death(&self, _game: &Game<'_>) -> i64 {
        0
    }
    fn save_game_file(&mut self, _game: &mut Game<'_>) {}
    fn credits_raster_setup(&mut self, _game: &mut Game<'_>) {}
    fn canvas_write_word(&mut self, _word_address: usize, _value: u16) {}
    fn dungeon_animated_tile_for_theme(&self, _theme: u8) -> u8 {
        0
    }
    fn overworld_load_area_palettes_ex(&mut self, _game: &mut Game<'_>, _index: u8) {}
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DrawMultipleData {
    pub x: i8,
    pub y: i8,
    pub tile: u16,
    pub ext: u8,
}

pub struct Ending<'a, 'r, R: EndingRuntime> {
    pub game: &'a mut Game<'r>,
    pub runtime: &'a mut R,
}

impl<R: EndingRuntime> Ending<'_, '_, R> {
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
    fn add8(&mut self, a: Field, v: u8) {
        self.game.set_u8(a, self.game.get_u8(a).wrapping_add(v));
    }
    fn inc8_sprite(&mut self, field: SpriteField, index: usize) -> u8 {
        let v = self.game.sprite(index).field(field).wrapping_add(1);
        self.game.sprite_mut(index).set_field(field, v);
        v
    }
    fn dec8_sprite(&mut self, field: SpriteField, index: usize) -> u8 {
        let v = self.game.sprite(index).field(field).wrapping_sub(1);
        self.game.sprite_mut(index).set_field(field, v);
        v
    }
    fn add8_sprite(&mut self, field: SpriteField, index: usize, v: u8) {
        let sum = self.game.sprite(index).field(field).wrapping_add(v);
        self.game.sprite_mut(index).set_field(field, sum);
    }
    fn copy_scroll(&mut self) {
        for (a, b) in [
            (at::BACK_SCROLL_X_SHOWN, at::BACK_SCROLL_X),
            (at::BACK_SCROLL_Y_SHOWN, at::BACK_SCROLL_Y),
            (at::FRONT_SCROLL_X_SHOWN, at::FRONT_SCROLL_X),
            (at::FRONT_SCROLL_Y_SHOWN, at::FRONT_SCROLL_Y),
        ] {
            self.game.set_u16(a, self.game.get_u16(b));
        }
    }
    fn joy_skip(&self) -> bool {
        (((self.game.get_u8(at::BUTTONS_PRESSED_2) & 0xc0) | self.game.get_u8(at::BUTTONS_PRESSED))
            & 0xd0)
            != 0
    }
    fn external(&mut self, call: EndingCall) {
        self.runtime.call(call, self.game);
    }

    pub fn credits_load_scene_overworld_prep_gfx(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsNormal);
        self.game.set_u8(at::BLEND_CONTROL, 0x82);
        let k = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        self.game.set_u16(at::DUNGEON_ROOM_INDEX, ENDING_TAB1[k]);
        self.external(if k == 6 || k == 15 {
            EndingCall::OverworldEnterSpecialArea
        } else {
            EndingCall::LoadOverworldFromDungeon
        });
        self.game.set_u8(at::MUSIC_CONTROL, 0);
        self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 0);
        let screen = self.game.get_u8(at::OVERWORLD_SCREEN_INDEX) & !0x40;
        self.runtime.decompress_animated_overworld_tiles(
            self.game,
            if screen == 3 || screen == 5 || screen == 7 {
                0x58
            } else {
                0x5a
            },
        );
        self.game
            .set_u8(at::SPRITE_GRAPHICS_INDEX, ENDING_SPRITE_PACK[k]);
        self.external(EndingCall::InitializeTilesets);
        self.external(EndingCall::OverworldLoadScreensPaletteSet);
        let bg = self
            .runtime
            .get_overworld_bg_palette(self.game.get_u8(at::OVERWORLD_SCREEN_INDEX));
        self.runtime
            .overworld_load_palettes(self.game, bg, ENDING_SPRITE_PAL[k]);
        self.game.set_u8(at::HUD_PALETTE, 1);
        self.external(EndingCall::PaletteLoadHud);
        if self.game.get_u8(at::SUBMODULE_INDEX) == 0 {
            self.external(EndingCall::TransferFontToCanvas)
        }
        self.external(EndingCall::OverworldLoadPalettesInner);
        self.external(EndingCall::OverworldSetFixedColAndScroll);
        if self.game.get_u8(at::OVERWORLD_SCREEN_INDEX) >= 128 {
            self.external(EndingCall::PaletteSetOwBgColor)
        }
        self.game.set_u8(at::LAYER_MODE, 9);
        self.inc8(at::SUBSUBMODULE_INDEX);
    }

    pub fn credits_load_scene_overworld_overlay(&mut self) {
        self.external(EndingCall::OverworldLoadOverlays2);
        self.game.set_u8(at::MUSIC_CONTROL, 0);
        self.game.set_u8(at::SOUND_EFFECT_AMBIENT, 0);
        self.dec8(at::SUBMODULE_INDEX);
        self.inc8(at::SUBSUBMODULE_INDEX);
    }

    pub fn credits_load_scene_overworld_load_map(&mut self) {
        self.external(EndingCall::OverworldLoadAndBuildScreen);
        self.credits_prep_and_load_sprites();
        self.game.set_u16(at::SEQUENCE_COUNTER, 0);
        self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    }

    pub fn credits_load_cool_background(&mut self) {
        self.game.set_u8(at::MAIN_TILE_THEME_INDEX, 33);
        self.game.set_u8(at::AUX_TILE_THEME_INDEX, 59);
        self.game.set_u8(at::SPRITE_GRAPHICS_INDEX, 45);
        self.external(EndingCall::InitializeTilesets);
        self.game.set_u8(at::OVERWORLD_SCREEN_INDEX, 0x5b);
        let bg = self.runtime.get_overworld_bg_palette(0x5b);
        self.runtime.overworld_load_palettes(self.game, bg, 0x13);
        self.game.set_u8(at::OVERWORLD_PALETTE_AUX2_BP5TO7_HI, 3);
        self.external(EndingCall::PaletteLoadOwbg2);
        self.external(EndingCall::OverworldCopyPalettesToCache);
        self.external(EndingCall::OverworldLoadOverlays2);
        self.game.set_u16(at::FRONT_SCROLL_Y, 0);
        self.game.set_u16(at::FRONT_SCROLL_X, 0);
        self.dec8(at::SUBMODULE_INDEX);
    }

    pub fn credits_load_scene_dungeon(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsNormal);
        let k = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        self.game.set_u16(at::WHICH_ENTRANCE, ENDING_TAB1[k]);
        self.external(EndingCall::DungeonLoadEntrance);
        self.game.set_u8(at::DUNG_NUM_LIT_TORCHES, 0);
        self.game.set_u8(at::HDR_DUNGEON_DARK_WITH_LANTERN, 0);
        self.external(EndingCall::DungeonLoadAndDrawRoom);
        let anim = self
            .runtime
            .dungeon_animated_tile_for_theme(self.game.get_u8(at::MAIN_TILE_THEME_INDEX));
        self.runtime
            .decompress_animated_dungeon_tiles(self.game, anim);
        self.game
            .set_u8(at::SPRITE_GRAPHICS_INDEX, ENDING_SPRITE_PACK[k]);
        let (p5, p6) = self
            .runtime
            .dungeon_palette_info(ENDING_SPRITE_PAL[k] & 0x3f);
        self.game.set_u8(at::PALETTE_SP5L, p5);
        self.game.set_u8(at::PALETTE_SP6L, p6);
        self.game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, 10);
        self.external(EndingCall::InitializeTilesets);
        self.game.set_u8(at::PALETTE_SP6R_INDOORS, 10);
        self.external(EndingCall::DungeonLoadPalettes);
        self.game.set_u8(at::LAYER_MODE, 9);
        self.game.set_u16(at::SEQUENCE_COUNTER, 0);
        self.game.set_u8(at::BRIGHTNESS, 0);
        self.inc8(at::SUBMODULE_INDEX);
        self.credits_prep_and_load_sprites();
    }

    pub fn credits_load_next_scene_overworld(&mut self) {
        match self.game.get_u8(at::SUBSUBMODULE_INDEX) {
            0 => self.credits_load_scene_overworld_prep_gfx(),
            1 => self.credits_load_scene_overworld_overlay(),
            2 => self.credits_load_scene_overworld_load_map(),
            _ => {}
        }
        self.credits_add_ending_sequence_text();
    }

    pub fn credits_load_next_scene_dungeon(&mut self) {
        self.credits_load_scene_dungeon();
        self.credits_add_ending_sequence_text();
    }

    pub fn module1a_credits(&mut self) {
        self.game.set_u16(at::CEL_REGION_BASE, 0x30);
        self.game.set_u16(at::CEL_REGION_BASE + 0x2, 0x1d0);
        self.game.set_u16(at::CEL_REGION_BASE + 0x4, 0);
        match self.game.get_u8(at::SUBMODULE_INDEX) {
            0 | 4 | 6 | 8 | 10 | 12 | 14 | 16 | 18 | 24 | 26 | 28 | 30 => {
                self.credits_load_next_scene_overworld()
            }
            2 | 20 | 22 => self.credits_load_next_scene_dungeon(),
            1 | 5 | 7 | 9 | 11 | 13 | 15 | 17 | 19 | 25 | 27 | 29 | 31 => {
                self.credits_scroll_scene_overworld()
            }
            3 | 21 | 23 => self.credits_scroll_scene_dungeon(),
            32 => self.end_sequence_32(),
            33 => self.credits_brighten_triangles(),
            34 => self.credits_fade_color_and_begin_animating(),
            35 => self.credits_stop_credits_scroll(),
            36 => self.credits_fade_and_disperse_triangles(),
            37 => self.credits_fade_in_the_end(),
            38 => self.credits_hang_forever(),
            _ => {}
        }
    }

    pub fn module18_ganon_emerges(&mut self) {
        let saved = [
            self.game.get_u16(at::BACK_SCROLL_X),
            self.game.get_u16(at::BACK_SCROLL_Y),
            self.game.get_u16(at::FRONT_SCROLL_X),
            self.game.get_u16(at::FRONT_SCROLL_Y),
        ];
        let xo = self.game.get_u16(at::BG1_X_OFFSET);
        let yo = self.game.get_u16(at::BG1_Y_OFFSET);
        self.game
            .set_u16(at::BACK_SCROLL_X, saved[0].wrapping_add(xo));
        self.game.set_u16(
            at::BACK_SCROLL_X_SHOWN,
            self.game.get_u16(at::BACK_SCROLL_X),
        );
        self.game
            .set_u16(at::BACK_SCROLL_Y, saved[1].wrapping_add(yo));
        self.game.set_u16(
            at::BACK_SCROLL_Y_SHOWN,
            self.game.get_u16(at::BACK_SCROLL_Y),
        );
        self.game
            .set_u16(at::FRONT_SCROLL_X, saved[2].wrapping_add(xo));
        self.game.set_u16(
            at::FRONT_SCROLL_X_SHOWN,
            self.game.get_u16(at::FRONT_SCROLL_X),
        );
        self.game
            .set_u16(at::FRONT_SCROLL_Y, saved[3].wrapping_add(yo));
        self.game.set_u16(
            at::FRONT_SCROLL_Y_SHOWN,
            self.game.get_u16(at::FRONT_SCROLL_Y),
        );
        self.external(EndingCall::SpriteMain);
        for (a, v) in [
            (at::BACK_SCROLL_X, saved[0]),
            (at::BACK_SCROLL_Y, saved[1]),
            (at::FRONT_SCROLL_X, saved[2]),
            (at::FRONT_SCROLL_Y, saved[3]),
        ] {
            self.game.set_u16(a, v)
        }
        match self.game.get_u8(at::OVERWORLD_MAP_STATE) {
            0 => {
                self.external(EndingCall::DungeonHandleLayerEffect);
                self.external(EndingCall::CallForDuckIndoors);
                self.external(EndingCall::SaveDungeonKeys);
                self.inc8(at::OVERWORLD_MAP_STATE);
                self.inc8(at::FLAG_IS_LINK_IMMOBILIZED);
            }
            1 => {
                self.external(EndingCall::DungeonHandleLayerEffect);
                if self.game.get_u8(at::SUBMODULE_INDEX) == 10 {
                    self.game.set_u16(at::OVERWORLD_SCREEN_INDEX, 91);
                    self.game.set_u8(at::PLAYER_IS_INDOORS, 0);
                    self.game.set_u8(at::MAIN_MODULE_INDEX, 24);
                    self.game.set_u8(at::SUBMODULE_INDEX, 0);
                    self.game.set_u8(at::OVERWORLD_MAP_STATE, 2)
                }
            }
            2 => {
                self.external(EndingCall::DungeonHandleLayerEffect);
                if self.dec8(at::BRIGHTNESS) == 0 {
                    self.external(EndingCall::EnableForceBlank);
                    self.inc8(at::OVERWORLD_MAP_STATE);
                    self.external(EndingCall::HudRebuildIndoor);
                    self.game.set_u8(at::LINK_X_VEL, 0);
                    self.game.set_u8(at::LINK_Y_VEL, 0)
                }
            }
            3 => {
                self.game.set_u8(at::BIRDTRAVEL_VAR1, 8);
                self.game.set_u8(at::BIRDTRAVEL_VAR1 + 0x1, 0);
                self.external(EndingCall::FluteMenuLoadSelectedScreen);
                self.external(EndingCall::LoadOwMusicIfNeeded);
                self.game.set_u8(at::MUSIC_CONTROL, 9);
            }
            4 => {
                self.external(EndingCall::OverworldLoadOverlayAndMap);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, 0)
            }
            5 => {
                if self.inc8(at::BRIGHTNESS) == 15 {
                    self.game.set_u16(at::DUNG_SAVEGAME_STATE_BITS, 0);
                    self.game.set_u8(at::FLAG_UNK1, 0);
                    self.external(EndingCall::SpriteSpawnBatCrashCutscene);
                    self.game.set_u8(at::LINK_DIRECTION_FACING, 2);
                    self.game.set_u8(at::SAVED_MODULE_FOR_MENU, 9);
                    self.game.set_u8(at::PLAYER_IS_INDOORS, 0);
                    self.inc8(at::OVERWORLD_MAP_STATE);
                    self.game.set_u8(at::SUBSUBMODULE_INDEX, 128);
                    self.game.set_u8(at::CUR_PALACE_INDEX_X2, 255)
                }
            }
            7 => {
                if self.dec8(at::SUBSUBMODULE_INDEX) == 0 {
                    self.inc8(at::OVERWORLD_MAP_STATE);
                }
            }
            8 => self.external(EndingCall::BirdTravelFinishDoit),
            _ => {}
        }
        self.external(EndingCall::LinkCelMain);
    }

    pub fn module19_triforce_room(&mut self) {
        match self.game.get_u8(at::SUBSUBMODULE_INDEX) {
            0 => {
                self.external(EndingCall::LinkResetPropertiesA);
                self.game.set_u8(at::LINK_LAST_DIRECTION_MOVED_TOWARDS, 0);
                self.game.set_u8(at::MUSIC_CONTROL, 0xf1);
                self.external(EndingCall::ResetTransitionPropsAndAdvanceResetInterface)
            }
            1 => {
                self.external(EndingCall::ConditionalMosaicControl);
                self.external(EndingCall::ApplyPaletteFilterBounce)
            }
            2 => {
                self.external(EndingCall::EnableForceBlank);
                self.external(EndingCall::LoadCreditsSongs);
                self.game.set_u16(at::DUNGEON_ROOM_INDEX, 0x189);
                self.external(EndingCall::EraseTileMapsNormal);
                self.external(EndingCall::PaletteRevertTranslucencySwap);
                self.external(EndingCall::OverworldEnterSpecialArea);
                self.external(EndingCall::OverworldLoadOverlays2);
                self.inc8(at::SUBSUBMODULE_INDEX);
                self.game.set_u8(at::MAIN_MODULE_INDEX, 25);
                self.game.set_u8(at::SUBMODULE_INDEX, 0)
            }
            3 => {
                self.game.set_u8(at::MAIN_TILE_THEME_INDEX, 36);
                self.game.set_u8(at::SPRITE_GRAPHICS_INDEX, 125);
                self.game.set_u8(at::AUX_TILE_THEME_INDEX, 81);
                self.external(EndingCall::InitializeTilesets);
                self.runtime.overworld_load_area_palettes_ex(self.game, 4);
                self.runtime.overworld_load_palettes(self.game, 14, 0);
                self.external(EndingCall::SpecialOverworldCopyPalettesToCache);
                self.inc8(at::SUBSUBMODULE_INDEX);
            }
            4 => {
                let s = self.game.get_u8(at::SUBSUBMODULE_INDEX);
                self.external(EndingCall::Module0802LoadAndAdvance);
                self.game.set_u8(at::SUBSUBMODULE_INDEX, s + 1);
                self.game.set_u8(at::BRIGHTNESS, 15);
                self.game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 31);
                self.game.set_u8(at::MOSAIC_TARGET_LEVEL, 0);
                self.game.set_u8(at::BLEND_CONTROL, 2);
                self.game.set_u8(at::BLEND_MODE, 50);
                self.game.set_u8(at::MOSAIC_LEVEL, 240);
                self.game.set_u8(at::FRONT_SCROLL_X + 1, 1);
                self.game.set_u8(at::LINK_Y_COORD, 236);
                self.game.set_u8(at::LINK_X_COORD, 120);
                self.game.set_u8(at::LINK_IS_ON_LOWER_LEVEL, 2);
                self.game.set_u8(at::MUSIC_CONTROL, 32);
                self.game.set_u8(at::MAIN_MODULE_INDEX, 25);
                self.game.set_u8(at::SUBMODULE_INDEX, 0)
            }
            5 => {
                self.game.set_u8(at::LINK_DIRECTION, 8);
                self.game.set_u8(at::LINK_DIRECTION_LAST, 8);
                self.game.set_u8(at::LINK_DIRECTION_FACING, 0);
                if self.game.get_u8(at::LINK_Y_COORD) < 192 {
                    self.game.set_u8(at::LINK_DIRECTION, 0);
                    self.game.set_u8(at::LINK_DIRECTION_LAST, 0);
                    self.game.set_u8(at::LINK_ANIMATION_STEPS, 0);
                    self.inc8(at::SUBSUBMODULE_INDEX);
                }
            }
            6 => {
                if self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN) & 1 == 0
                    && self.game.get_u8(at::MOSAIC_LEVEL) != 0
                {
                    self.add8(at::MOSAIC_LEVEL, 0xf0)
                }
                self.game.set_u8(at::LAYER_MODE, 9);
                self.game
                    .set_u8(at::MOSAIC, self.game.get_u8(at::MOSAIC_LEVEL) | 7);
                self.external(EndingCall::ApplyPaletteFilterBounce)
            }
            7 => {
                self.triforce_room_prep_gfx_slot_for_poly();
                self.game.set_u16(at::DIALOGUE_MESSAGE_INDEX, 0x173);
                self.external(EndingCall::MainShowTextMessage);
                self.external(EndingCall::RenderText);
                self.game.set_u8(at::SEQUENCE_COUNTER, 0x80);
                self.game.set_u8(at::MAIN_MODULE_INDEX, 25);
                self.inc8(at::SUBSUBMODULE_INDEX);
            }
            8 | 10 => {
                self.advance_polyhedral();
                if self.game.get_u8(at::SUBSUBMODULE_INDEX) == 11 {
                    self.game.set_u8(at::MUSIC_CONTROL, 33);
                    self.game.set_u8(at::MAIN_MODULE_INDEX, 25);
                    self.game.set_u8(at::LINK_DIRECTION, 0);
                    self.game.set_u8(at::LINK_DIRECTION_LAST, 0);
                    self.inc8(at::SUBMODULE_INDEX);
                }
            }
            9 => {
                self.advance_polyhedral();
                self.external(EndingCall::RenderText);
                if self.game.get_u8(at::SUBMODULE_INDEX) == 0 {
                    self.game.set_u8(at::OVERWORLD_MAP_STATE, 0);
                    self.game.set_u8(at::MAIN_MODULE_INDEX, 25);
                    self.inc8(at::SUBSUBMODULE_INDEX);
                }
            }
            11 => {
                self.advance_polyhedral();
                self.external(EndingCall::TriforceRoomLinkApproachTriforce);
                if self.game.get_u8(at::SUBSUBMODULE_INDEX) == 12 {
                    self.game.set_u8(at::LINK_DIRECTION, 0);
                    self.game.set_u8(at::LINK_DIRECTION_LAST, 0)
                }
            }
            12 => {
                self.advance_polyhedral();
                if self.dec8(at::SEQUENCE_COUNTER) == 0 {
                    self.external(EndingCall::PaletteAnimGetMasterSword2);
                    self.inc8(at::SUBMODULE_INDEX);
                }
            }
            13 => {
                self.advance_polyhedral();
                self.external(EndingCall::PaletteFilterBlindingWhiteTriforce);
                if self.game.get_u8(at::DARKENING_OR_LIGHTENING_SCREEN) == 255 {
                    self.inc8(at::SUBSUBMODULE_INDEX);
                }
            }
            14 => {
                if self.dec8(at::BRIGHTNESS) == 0 {
                    self.game.set_u8(at::MAIN_MODULE_INDEX, 26);
                    self.game.set_u8(at::SUBMODULE_INDEX, 0);
                    self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                    self.game.set_u8(at::SPLIT_LINE_FLAG, 255);
                    self.game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
                    self.game.set_u8(at::POLYHEDRAL_CHANGED, 0);
                    self.game.world_state_mut().world = 0
                }
            }
            _ => {}
        }
        self.copy_scroll();
        let s = self.game.get_u8(at::SUBSUBMODULE_INDEX);
        if !(7..11).contains(&s) {
            self.external(EndingCall::LinkHandleVelocity);
            self.external(EndingCall::LinkHandleMovingAnimationFullLongEntry)
        }
        self.external(EndingCall::LinkCelMain);
    }

    pub fn intro_initialize_background_settings(&mut self) {
        self.game.set_u8(at::LAYER_MODE, 9);
        self.game.set_u8(at::MOSAIC, 0);
        self.runtime
            .set_layer_map(Layer::Front, LayerMap::large(0x1000));
        self.runtime.set_layer_map(Layer::Back, LayerMap::large(0));
        self.runtime
            .set_layer_map(Layer::Text, LayerMap::large(0x6000));
        self.game.set_u8(at::BLEND_MODE, 32);
        self.game.set_u8(at::TINT_RED, 32);
        self.game.set_u8(at::TINT_RED + 1, 64);
        self.game.set_u8(at::TINT_RED + 2, 128);
    }
    pub fn polyhedral_initialize_thread(&mut self) {
        self.game.bytes_at_mut(at::INTRO_DID_RUN_STEP, 256).fill(0);
        self.game.set_u16(at::POLYHEDRAL_RESUME_POINT, 0x1f31);
        self.game
            .bytes_at_mut(at::POLYHEDRAL_CHANGED + 0x26, 13)
            .copy_from_slice(&[9, 0, 0x1f, 0, 0, 0, 0, 0, 0, 0x30, 0x1d, 0xf8, 9]);
    }
    pub fn load_triforce_sprite_palette(&mut self) {
        for (i, &v) in POLYHEDRAL_PALETTE.iter().enumerate() {
            self.game
                .set_u16(at::MAIN_PALETTE_BUFFER + 0x1a0 + i * 2, v)
        }
        self.inc8(at::COLORS_CHANGED);
    }
    pub fn intro_init_gfx_helper(&mut self) {
        self.polyhedral_initialize_thread();
        self.load_triforce_sprite_palette();
        self.game.set_u8(at::SPLIT_LINE, 0x90);
        self.game.set_u8(at::POLY_CONFIG1, 255);
        self.game.set_u8(at::POLY_BASE_X, 32);
        self.game.set_u8(at::POLY_BASE_Y, 32);
        self.game.set_u8(at::POLY_VAR1, 32);
        self.game.set_u8(at::POLY_A, 0xa0);
        self.game.set_u8(at::POLY_B, 0x60);
        self.game.set_u8(at::POLY_CONFIG_COLOR_MODE, 1);
        self.game.set_u8(at::POLY_WHICH_MODEL, 1);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 1);
        self.game.set_u8(at::INTRO_DID_RUN_STEP, 1);
        self.game.bytes_at_mut(at::INTRO_STEP_INDEX, 112).fill(0);
    }
    pub fn intro_setup_screen(&mut self) {
        self.game.set_u8(at::HOLD_SCREEN_UPDATES, 0x80);
        self.external(EndingCall::EnableForceBlank);
        self.game.set_u8(at::VISIBLE_LAYERS, 16);
        self.game.set_u8(at::BLEND_LAYERS, 0);
        self.intro_initialize_background_settings();
        self.game.set_u8(at::BLEND_CONTROL, 0x20);
        self.game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 20);
        self.external(EndingCall::GraphicsLoadChrHalfSlot);
        self.game.set_u8(at::LOAD_CHR_HALFSLOT_EVEN_ODD, 0);
        self.external(EndingCall::LoadOwMusicIfNeeded);
        for i in 0..17 {
            self.game
                .set_u16(at::MAIN_PALETTE_BUFFER + (144 + i) * 2, 0x7fff);
        }
        for i in 0..17 {
            self.runtime.canvas_write_word(0x27f0 + i, 0);
        }
        self.game.set_u16(at::SEQUENCE_COUNTER, 0x1ffe);
        self.game.set_u16(at::SEQUENCE_TIMER, 0x1bfe);
    }
    pub fn intro_load_text_pointers_and_palettes(&mut self) {
        self.external(EndingCall::TextGenerateMessagePointers);
        self.external(EndingCall::OverworldLoadAllPalettes);
    }
    pub fn module00_intro(&mut self, enhanced_features0: u32) {
        let skip = if enhanced_features0 & 128 != 0 { 4 } else { 8 };
        let sm = self.game.get_u8(at::SUBMODULE_INDEX);
        if sm >= skip && self.joy_skip() {
            self.fade_music_and_reset_save_file_mirror();
            return;
        }
        match sm {
            0 => self.intro_init(),
            1 => self.intro_init_continue(),
            2 | 10 => self.intro_initialize_triforce_poly_thread(),
            3 | 4 | 9 | 11 => self.intro_handle_all_triforce_animations(),
            5 => self.intro_zelda_fadein(),
            6 => self.intro_sword_coming_down(0),
            7 => self.intro_fade_in_bg(enhanced_features0),
            8 => self.intro_wait_player(enhanced_features0),
            _ => {}
        }
    }
    pub fn intro_init(&mut self) {
        self.intro_setup_screen();
        self.game.set_u8(at::BRIGHTNESS, 15);
        self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
        self.inc8(at::COLORS_CHANGED);
        self.inc8(at::SUBMODULE_INDEX);
        self.game.set_u8(at::SOUND_EFFECT_2, 10);
        self.intro_init_continue();
    }
    pub fn intro_init_continue(&mut self) {
        self.intro_display_logo();
        let t = self.game.get_u8(at::SUBSUBMODULE_INDEX);
        self.inc8(at::SUBSUBMODULE_INDEX);
        if t >= 11 {
            if self.dec8(at::BRIGHTNESS) == 0 {
                self.intro_initialize_memory_darken();
            }
            return;
        }
        match t {
            0..=7 => self.intro_clear_startup_blocks(),
            8 => self.intro_load_text_pointers_and_palettes(),
            9 => self.external(EndingCall::LoadItemGfxIntoMemory4BppBuffer),
            10 => self.external(EndingCall::LoadFollowerGraphics),
            _ => {}
        }
    }
    pub fn intro_clear_startup_blocks(&mut self) {
        let mut i = self.game.get_u16(at::SEQUENCE_COUNTER);
        let stop = self.game.get_u16(at::SEQUENCE_TIMER);
        loop {
            for j in 0..15 {
                self.game.clear_startup_block(j, i);
            }
            i = i.wrapping_sub(2);
            if i == stop {
                break;
            }
        }
        self.game.set_u16(at::SEQUENCE_COUNTER, i);
        self.game.set_u16(at::SEQUENCE_TIMER, i.wrapping_sub(0x400));
    }
    pub fn intro_initialize_memory_darken(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsNormal);
        self.game.set_u8(at::MAIN_TILE_THEME_INDEX, 35);
        self.game.set_u8(at::SPRITE_GRAPHICS_INDEX, 125);
        self.game.set_u8(at::AUX_TILE_THEME_INDEX, 81);
        self.game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, 8);
        self.external(EndingCall::LoadDefaultGraphics);
        self.external(EndingCall::InitializeTilesets);
        self.runtime
            .decompress_animated_dungeon_tiles(self.game, 0x5d);
        self.game.set_u16(at::BG_TILE_ANIMATION_COUNTDOWN, 2);
        self.game.set_u8(at::OVERWORLD_SCREEN_INDEX, 0);
        self.game.set_u8(at::PALETTE_MAIN_INDOORS, 0);
        self.game.set_u8(at::OVERWORLD_PALETTE_AUX3_BP7_LO, 0);
        self.game.set_u16(at::SEQUENCE_COUNTER, 0);
        self.game.set_u16(at::SEQUENCE_TIMER, 0);
        self.game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
        self.game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 31);
        self.game.set_u8(at::MOSAIC_TARGET_LEVEL, 0);
        self.inc8(at::SUBMODULE_INDEX);
    }
    pub fn intro_zelda_fadein(&mut self) {
        self.intro_handle_all_triforce_animations();
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            return;
        }
        self.external(EndingCall::PaletteFadeIntroOneStep);
        let p = self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN);
        if p == 0 {
            self.game.set_u8(at::SUBSUBMODULE_INDEX, 42);
            self.inc8(at::SUBMODULE_INDEX);
            self.intro_setup_sword_and_intro_flash();
        } else if p == 13 {
            self.game.set_u8(at::VISIBLE_LAYERS, 0x15);
            self.game.set_u8(at::BLEND_LAYERS, 0)
        }
    }
    pub fn intro_fade_in_bg(&mut self, features: u32) {
        self.intro_periodic_sword_and_intro_flash(features);
        self.intro_handle_all_triforce_animations();
        if self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN) != 0 {
            if self.game.get_u8(at::FRAME_COUNTER) & 1 != 0 {
                self.external(EndingCall::PaletteFadeIntro2)
            }
        } else if self.joy_skip() {
            self.fade_music_and_reset_save_file_mirror()
        } else if self.dec8(at::SUBSUBMODULE_INDEX) == 0 {
            self.inc8(at::SUBMODULE_INDEX);
        }
    }
    pub fn intro_sword_coming_down(&mut self, features: u32) {
        self.intro_handle_all_triforce_animations();
        self.game.set_u8(at::INTRO_DID_RUN_STEP, 0);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
        self.intro_periodic_sword_and_intro_flash(features);
        if self.dec8(at::SUBSUBMODULE_INDEX) == 0 {
            self.inc8(at::SUBMODULE_INDEX);
            self.game.set_u8(at::BLEND_CONTROL, 2);
            self.game.set_u8(at::BLEND_MODE, 0x22);
            self.game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 31);
            self.game.set_u8(at::BLEND_LAYERS, 2)
        }
    }
    pub fn intro_wait_player(&mut self, features: u32) {
        self.intro_handle_all_triforce_animations();
        self.game.set_u8(at::INTRO_DID_RUN_STEP, 0);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 0);
        self.intro_periodic_sword_and_intro_flash(features);
        if self.dec8(at::SUBSUBMODULE_INDEX) == 0 {
            self.inc8(at::SUBMODULE_INDEX);
            self.game.set_u8(at::MAIN_MODULE_INDEX, 20);
            self.game.set_u8(at::SUBMODULE_INDEX, 0);
            self.game.set_u8(at::LINK_X_COORD, 0)
        }
    }
    pub fn fade_music_and_reset_save_file_mirror(&mut self) {
        self.game.set_u8(at::SPLIT_LINE_FLAG, 255);
        self.game.set_u8(at::VISIBLE_LAYERS, 0x15);
        self.game.set_u8(at::BLEND_LAYERS, 0);
        self.game.set_u8(at::PLAYER_IS_INDOORS, 0);
        self.game.set_u8(at::MUSIC_CONTROL, 0xf1);
        self.external(EndingCall::SetBackdropcolorBlack);
        self.game.clear_hero_working_state();
        self.game.bytes_mut().clear_save_block();
        self.game.set_u8(at::MAIN_MODULE_INDEX, 1);
        self.game.set_u8(at::DEATH_VAR4, 1);
        self.game.set_u8(at::SUBMODULE_INDEX, 0);
    }
    pub fn intro_initialize_triforce_poly_thread(&mut self) {
        self.external(EndingCall::LoadCommonSprites);
        self.intro_init_gfx_helper();
        for k in 0..3 {
            self.game.set_u8(at::INTRO_INITED + k, 1);
            self.game.set_u8(at::INTRO_SUBTYPE + k, 0)
        }
        self.game.set_u8(at::INTRO_INITED + 4, 1);
        self.game.set_u8(at::INTRO_SUBTYPE + 4, 2);
        self.game.set_u8(at::BRIGHTNESS, 15);
        self.inc8(at::SUBMODULE_INDEX);
    }
    pub fn intro_handle_all_triforce_animations(&mut self) {
        self.inc8(at::INTRO_FRAME_CTR);
        self.intro_animate_triforce();
        self.scene_animate_every_sprite();
    }
    pub fn scene_animate_every_sprite(&mut self) {
        self.game.set_u16(at::INTRO_SPRITE_ALLOC, 0x800);
        for k in (0..8).rev() {
            self.intro_anim_one_obj(k)
        }
    }
    pub fn intro_animate_triforce(&mut self) {
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 1);
        if self.game.get_u8(at::INTRO_DID_RUN_STEP) == 0 {
            self.intro_run_step();
            self.game.set_u8(at::INTRO_DID_RUN_STEP, 1)
        }
    }
    pub fn intro_run_step(&mut self) {
        match self.game.get_u8(at::INTRO_STEP_INDEX) {
            0 => {
                if self.inc8(at::INTRO_STEP_TIMER) == 64 {
                    self.inc8(at::INTRO_STEP_INDEX);
                }
                self.add8(at::POLY_B, 5);
                self.add8(at::POLY_A, 3)
            }
            1 => {
                if self.game.get_u8(at::POLY_CONFIG1) < 2 {
                    self.game.set_u8(at::POLY_CONFIG1, 0);
                    self.inc8(at::INTRO_STEP_INDEX);
                    self.game.set_u8(at::INTRO_STEP_TIMER, 64);
                    return;
                }
                self.add8(at::POLY_CONFIG1, 254);
                self.add8(at::POLY_B, 5);
                self.add8(at::POLY_A, 3);
                let p = self.game.get_u8(at::POLY_CONFIG1);
                if p < 225 {
                    self.game.set_u8(at::SUBMODULE_INDEX, 4)
                }
                if p == 113 {
                    self.game.set_u8(at::MUSIC_CONTROL, 1)
                }
            }
            2 => {
                if self.dec8(at::INTRO_STEP_TIMER) == 0 {
                    self.inc8(at::INTRO_STEP_INDEX);
                } else {
                    self.add8(at::POLY_B, 5);
                    self.add8(at::POLY_A, 3)
                }
            }
            3 => {
                if self.game.get_u8(at::POLY_B) >= 250 && self.game.get_u8(at::POLY_A) >= 252 {
                    self.inc8(at::INTRO_STEP_INDEX);
                    self.game.set_u8(at::INTRO_STEP_TIMER, 32)
                } else {
                    self.add8(at::POLY_B, 5);
                    self.add8(at::POLY_A, 3)
                }
            }
            4 => {
                self.game.set_u8(at::POLY_B, 0);
                self.game.set_u8(at::POLY_A, 0);
                if self.dec8(at::INTRO_STEP_TIMER) == 0 {
                    self.inc8(at::INTRO_STEP_INDEX);
                    self.game.set_u8(at::INTRO_INITED + 5, 1);
                    self.game.set_u8(at::INTRO_SUBTYPE + 5, 3);
                    self.game.set_u8(at::VISIBLE_LAYERS, 0x10);
                    self.game.set_u8(at::BLEND_LAYERS, 5);
                    self.game.set_u8(at::BLEND_CONTROL, 2);
                    self.game.set_u8(at::BLEND_MODE, 0x31);
                    self.game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                    self.inc8(at::COLORS_CHANGED);
                    self.game.set_u8(at::PENDING_MAP_STRIPES, 3);
                    self.inc8(at::SUBMODULE_INDEX);
                }
            }
            _ => {}
        }
    }
    pub fn intro_anim_one_obj(&mut self, k: usize) {
        match (
            self.game.get_u8(at::INTRO_INITED + k),
            self.game.get_u8(at::INTRO_SUBTYPE + k),
        ) {
            (1, 0) => self.intro_sprite_type_a_0(k),
            (1, 2) => self.initialize_scene_sprite_copyright(k),
            (1, 3) => self.initialize_scene_sprite_sparkle(k),
            (1, 4..=6) => self.initialize_scene_sprite_triforce_room_triangle(k),
            (1, 7) => self.initialize_scene_sprite_credits_triangle(k),
            (2, 0) => self.intro_sprite_type_b_0(k),
            (2, 2) => self.animate_scene_sprite_copyright(k),
            (2, 3) => self.animate_scene_sprite_sparkle(k),
            (2, 4..=6) => self.intro_sprite_type_b_456(k),
            (2, 7) => self.animate_scene_sprite_credits_triangle(k),
            _ => {}
        }
    }
    pub fn intro_sprite_type_a_0(&mut self, k: usize) {
        const X: [i16; 3] = [-38, 95, 230];
        const Y: [i16; 3] = [200, -67, 200];
        const XV: [i8; 3] = [1, 0, -1];
        const YV: [i8; 3] = [-1, 1, -1];
        self.game.set_u8(at::INTRO_X_LO + k, X[k] as u8);
        self.game.set_u8(at::INTRO_X_HI + k, (X[k] >> 8) as u8);
        self.game.set_u8(at::INTRO_Y_LO + k, Y[k] as u8);
        self.game.set_u8(at::INTRO_Y_HI + k, (Y[k] >> 8) as u8);
        self.game.set_i8(at::INTRO_X_VEL + k, XV[k]);
        self.game.set_i8(at::INTRO_Y_VEL + k, YV[k]);
        self.inc8(at::INTRO_INITED + k);
    }
    pub fn intro_sprite_type_b_0(&mut self, k: usize) {
        const XL: [u8; 3] = [75, 95, 117];
        const YL: [u8; 3] = [88, 48, 88];
        self.animate_scene_sprite_draw_triangle(k);
        self.animate_scene_sprite_move_triangle(k);
        if self.game.get_u8(at::INTRO_STEP_INDEX) != 5 {
            if self.game.get_u8(at::INTRO_FRAME_CTR) & 31 == 0 {
                self.add8(at::INTRO_X_VEL + k, [1, 0, 255][k]);
                self.add8(at::INTRO_Y_VEL + k, [255, 1, 255][k])
            }
            if self.game.get_u8(at::INTRO_X_LO + k) == XL[k] {
                self.game.set_u8(at::INTRO_X_VEL + k, 0)
            }
            if self.game.get_u8(at::INTRO_Y_LO + k) == YL[k] {
                self.game.set_u8(at::INTRO_Y_VEL + k, 0)
            }
        } else {
            self.game.set_u8(at::INTRO_X_VEL + k, 0);
            self.game.set_u8(at::INTRO_Y_VEL + k, 0)
        }
    }
    pub fn animate_scene_sprite_draw_triangle(&mut self, k: usize) {
        self.draw_triangle(k, false)
    }
    pub fn animate_scene_sprite_add_objects_to_cel_buffer(
        &mut self,
        k: usize,
        entries: &[IntroSpriteEnt],
    ) {
        let x = u16::from(self.game.get_u8(at::INTRO_X_LO + k))
            | u16::from(self.game.get_u8(at::INTRO_X_HI + k)) << 8;
        let y = u16::from(self.game.get_u8(at::INTRO_Y_LO + k))
            | u16::from(self.game.get_u8(at::INTRO_Y_HI + k)) << 8;
        let allocation = self.game.get_u16(at::INTRO_SPRITE_ALLOC);
        let base = cel::index_of(allocation);
        for (i, e) in entries.iter().enumerate() {
            cel::set_helper0(
                self.game,
                base + i,
                x.wrapping_add_signed(e.x as i16),
                y.wrapping_add_signed(e.y as i16),
                e.charnum,
                e.flags,
                e.ext,
            );
        }
        self.game.set_u16(
            at::INTRO_SPRITE_ALLOC,
            allocation + entries.len() as u16 * 4,
        );
    }
    pub fn exit_0cca90(&mut self, _k: usize) {}
    pub fn intro_copy_sprite_type4_to_cel(&mut self, k: usize) {
        self.draw_triangle(k, true)
    }
    fn draw_triangle(&mut self, k: usize, pal4: bool) {
        let base = self.game.get_u16(at::INTRO_SPRITE_ALLOC);
        let x = u16::from(self.game.get_u8(at::INTRO_X_LO + k))
            | u16::from(self.game.get_u8(at::INTRO_X_HI + k)) << 8;
        let y = u16::from(self.game.get_u8(at::INTRO_Y_LO + k))
            | u16::from(self.game.get_u8(at::INTRO_Y_HI + k)) << 8;
        for n in 0..16 {
            let col = if k == 2 { 3 - n % 4 } else { n % 4 };
            let row = n / 4;
            let chr = [
                0x80, 0x82, 0x84, 0x86, 0xa0, 0xa2, 0xa4, 0xa6, 0x88, 0x8a, 0x8c, 0x8e, 0xa8, 0xaa,
                0xac, 0xae,
            ][n];
            let flags = if k == 2 {
                if pal4 { 0x6b } else { 0x5b }
            } else if pal4 {
                0x2b
            } else {
                0x1b
            };
            cel::set_helper0(
                self.game,
                cel::index_of(base) + n,
                x.wrapping_add((col * 16) as u16),
                y.wrapping_add((row * 16) as u16),
                chr,
                flags,
                2,
            )
        }
        self.game.set_u16(at::INTRO_SPRITE_ALLOC, base + 64)
    }
    pub fn initialize_scene_sprite_copyright(&mut self, k: usize) {
        self.game.set_u8(at::INTRO_X_LO + k, 76);
        self.game.set_u8(at::INTRO_X_HI + k, 0);
        self.game.set_u8(at::INTRO_Y_LO + k, 184);
        self.game.set_u8(at::INTRO_Y_HI + k, 0);
        self.inc8(at::INTRO_INITED + k);
    }
    pub fn animate_scene_sprite_copyright(&mut self, k: usize) {
        const C: [u8; 13] = [
            0x40, 0x41, 0x42, 0x68, 0x41, 0x42, 0x43, 0x44, 0x50, 0x51, 0x52, 0x53, 0x54,
        ];
        let x = self.game.get_u8(at::INTRO_X_LO + k);
        let y = self.game.get_u8(at::INTRO_Y_LO + k);
        let allocation = self.game.get_u16(at::INTRO_SPRITE_ALLOC);
        let base = cel::index_of(allocation);
        for (n, &c) in C.iter().enumerate() {
            cel::set_helper0(
                self.game,
                base + n,
                x.wrapping_add((n * 8) as u8) as u16,
                y as u16,
                c,
                0x0a,
                0,
            )
        }
        self.game
            .set_u16(at::INTRO_SPRITE_ALLOC, allocation + 13 * 4)
    }
    pub fn initialize_scene_sprite_sparkle(&mut self, k: usize) {
        const X: [u8; 4] = [0xc2, 0x98, 0x6f, 0x34];
        const Y: [u8; 4] = [0x7c, 0x54, 0x7c, 0x57];
        let j = (self.game.get_u8(at::INTRO_FRAME_CTR) >> 5 & 3) as usize;
        self.game.set_u8(at::INTRO_X_LO + k, X[j]);
        self.game.set_u8(at::INTRO_X_HI + k, 0);
        self.game.set_u8(at::INTRO_Y_LO + k, Y[j]);
        self.game.set_u8(at::INTRO_Y_HI + k, 0);
        self.inc8(at::INTRO_INITED + k);
    }
    pub fn animate_scene_sprite_sparkle(&mut self, k: usize) {
        const ST: [u8; 8] = [0, 1, 2, 3, 2, 1, 255, 255];
        let s = self.game.get_u8(at::INTRO_STATE + k);
        if s < 4 {
            let d = [
                (0, 0, 0x80, 0x34, 0),
                (0, 0, 0xb7, 0x34, 0),
                (-4i8, -3i8, 0x64, 0x38, 2),
                (-4, -3, 0x62, 0x34, 2),
            ][s as usize];
            let allocation = self.game.get_u16(at::INTRO_SPRITE_ALLOC);
            let i = cel::index_of(allocation);
            cel::set_helper0(
                self.game,
                i,
                self.game.get_u8(at::INTRO_X_LO + k).wrapping_add(d.0 as u8) as u16,
                self.game.get_u8(at::INTRO_Y_LO + k).wrapping_add(d.1 as u8) as u16,
                d.2,
                d.3,
                d.4,
            );
            self.game.set_u16(at::INTRO_SPRITE_ALLOC, allocation + 4)
        }
        let f = self.game.get_u8(at::INTRO_FRAME_CTR);
        self.game
            .set_u8(at::INTRO_STATE + k, ST[(f >> 2 & 7) as usize]);
        let j = (f >> 5 & 3) as usize;
        self.game
            .set_u8(at::INTRO_X_LO + k, [0xc2, 0x98, 0x6f, 0x34][j]);
        self.game
            .set_u8(at::INTRO_Y_LO + k, [0x7c, 0x54, 0x7c, 0x57][j]);
    }
    pub fn animate_scene_sprite_move_triangle(&mut self, k: usize) {
        for (s, l, h, v) in [
            (
                at::INTRO_X_SUB,
                at::INTRO_X_LO,
                at::INTRO_X_HI,
                at::INTRO_X_VEL,
            ),
            (
                at::INTRO_Y_SUB,
                at::INTRO_Y_LO,
                at::INTRO_Y_HI,
                at::INTRO_Y_VEL,
            ),
        ] {
            let vel = self.game.get_i8(v + k);
            if vel != 0 {
                let old = u32::from(self.game.get_u8(s + k))
                    | (u32::from(self.game.get_u8(l + k)) << 8)
                    | (u32::from(self.game.get_u8(h + k)) << 16);
                let t = old.wrapping_add(((vel as i32) << 4) as u32);
                self.game.set_u8(s + k, t as u8);
                self.game.set_u8(l + k, (t >> 8) as u8);
                self.game.set_u8(h + k, (t >> 16) as u8)
            }
        }
    }
    pub fn initialize_scene_sprite_triforce_room_triangle(&mut self, k: usize) {
        self.game.set_u8(at::INTRO_X_LO + k, [0x4e, 0x5f, 0x72][k]);
        self.game.set_u8(at::INTRO_X_HI + k, 0);
        self.game.set_u8(at::INTRO_Y_LO + k, 0x9c);
        self.game.set_u8(at::INTRO_Y_HI + k, 0);
        self.game.set_i8(at::INTRO_X_VEL + k, [-2, 0, 2][k]);
        self.game.set_i8(at::INTRO_Y_VEL + k, [4, -4, 4][k]);
        self.inc8(at::INTRO_INITED + k);
    }
    pub fn animate_triforce_room_triangle_handle_contracting(&mut self, k: usize) {
        for (v, p, t) in [
            (at::INTRO_X_VEL, at::INTRO_X_LO, [0x59, 0x5f, 0x67][k]),
            (at::INTRO_Y_VEL, at::INTRO_Y_LO, [0x74, 0x68, 0x74][k]),
        ] {
            let nv = self
                .game
                .get_u8(v + k)
                .wrapping_add(if self.game.get_u8(p + k) <= t { 1 } else { 255 });
            self.game.set_u8(
                v + k,
                if nv == 0x11 {
                    0x10
                } else if nv == 0xef {
                    0xf0
                } else {
                    nv
                },
            )
        }
    }
    pub fn intro_sprite_type_b_456(&mut self, k: usize) {
        self.intro_copy_sprite_type4_to_cel(k);
        if self.game.get_u8(at::INTRO_WANT_DOUBLE_RET) != 0 {
            return;
        }
        self.animate_scene_sprite_move_triangle(k);
        match self.game.get_u8(at::INTRO_STEP_INDEX) {
            0 => {
                if self.game.get_u8(at::INTRO_FRAME_CTR) & 7 == 0 {
                    self.add8(at::INTRO_X_VEL + k, [255, 0, 1][k])
                }
                if self.game.get_u8(at::INTRO_FRAME_CTR) & 3 == 0 {
                    self.add8(at::INTRO_Y_VEL + k, 255)
                }
            }
            1 => {
                self.game.set_u8(at::INTRO_X_VEL + k, 0);
                self.game.set_u8(at::INTRO_Y_VEL + k, 0)
            }
            2 => {
                if self.game.get_u8(at::INTRO_FRAME_CTR) & 3 == 0 {
                    self.animate_triforce_room_triangle_handle_contracting(k)
                }
                if self.game.get_u8(at::INTRO_X_LO + k) == [0x59, 0x5f, 0x67][k] {
                    self.game.set_u8(at::INTRO_X_VEL + k, 0)
                }
                if self.game.get_u8(at::INTRO_Y_LO + k) == [0x74, 0x68, 0x74][k] {
                    self.game.set_u8(at::INTRO_Y_VEL + k, 0)
                }
            }
            3 | 4 => {
                let t = self.game.get_u16(at::TRIFORCE_CTR);
                if t == 0 {
                    self.game.set_u8(at::INTRO_Y_LO + k, [0x72, 0x66, 0x72][k])
                } else {
                    self.game.set_u16(at::TRIFORCE_CTR, t - 1)
                }
            }
            _ => {}
        }
    }
    pub fn initialize_scene_sprite_credits_triangle(&mut self, k: usize) {
        self.game.set_u8(at::INTRO_X_LO + k, [0x29, 0x5f, 0x97][k]);
        self.game.set_u8(at::INTRO_X_HI + k, 0);
        self.game.set_u8(at::INTRO_Y_LO + k, [0x70, 0x20, 0x70][k]);
        self.game.set_u8(at::INTRO_Y_HI + k, 0);
        self.inc8(at::INTRO_INITED + k);
    }
    pub fn animate_scene_sprite_credits_triangle(&mut self, k: usize) {
        self.load_triforce_sprite_palette();
        self.intro_copy_sprite_type4_to_cel(k);
        self.animate_scene_sprite_move_triangle(k);
        if self.game.get_u8(at::SUBMODULE_INDEX) != 36 {
            self.game.set_u8(at::INTRO_STATE + k, 0)
        } else if self.game.get_u8(at::INTRO_STATE + k) != 80 {
            self.inc8(at::INTRO_STATE + k);
            self.add8(at::INTRO_X_VEL + k, [255, 0, 1][k]);
            self.add8(at::INTRO_Y_VEL + k, [1, 255, 1][k])
        }
    }
    pub fn triforce_room_prep_gfx_slot_for_poly(&mut self) {
        self.game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, 8);
        self.external(EndingCall::LoadCommonSprites);
        self.intro_init_gfx_helper();
        for k in 0..3 {
            self.game.set_u8(at::INTRO_INITED + k, 1);
            self.game.set_u8(at::INTRO_SUBTYPE + k, (4 + k) as u8)
        }
        self.game.set_u8(at::BRIGHTNESS, 15);
        self.inc8(at::SUBMODULE_INDEX);
    }
    pub fn credits_initialize_polyhedral(&mut self) {
        self.game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, 8);
        self.external(EndingCall::LoadCommonSprites);
        self.intro_init_gfx_helper();
        self.game.set_u8(at::POLY_CONFIG1, 0);
        for k in 0..3 {
            self.game.set_u8(at::INTRO_INITED + k, 1);
            self.game.set_u8(at::INTRO_SUBTYPE + k, 7)
        }
        self.game.set_u8(at::BRIGHTNESS, 15);
        self.inc8(at::SUBMODULE_INDEX);
    }
    pub fn advance_polyhedral(&mut self) {
        self.triforce_room_handle_poly();
        self.scene_animate_every_sprite()
    }
    pub fn triforce_room_handle_poly(&mut self) {
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 1);
        self.game.set_u8(at::INTRO_WANT_DOUBLE_RET, 1);
        if self.game.get_u8(at::INTRO_DID_RUN_STEP) != 0 {
            return;
        }
        match self.game.get_u8(at::INTRO_STEP_INDEX) {
            0 => {
                self.add8(at::POLY_CONFIG1, 254);
                if self.game.get_u8(at::POLY_CONFIG1) < 2 {
                    self.game.set_u8(at::POLY_CONFIG1, 0);
                    self.inc8(at::INTRO_STEP_INDEX);
                    self.inc8(at::SUBSUBMODULE_INDEX);
                }
                self.add8(at::POLY_B, 2);
                self.add8(at::POLY_A, 1)
            }
            1 => {
                if self.game.get_u8(at::SUBSUBMODULE_INDEX) >= 10 {
                    self.inc8(at::INTRO_STEP_INDEX);
                    self.game.set_u8(at::INTRO_Y_VEL + 1, 5)
                }
                self.add8(at::POLY_B, 2);
                self.add8(at::POLY_A, 1)
            }
            2 => {
                self.game.set_u16(at::TRIFORCE_CTR, 0x1c0);
                let mut finished = false;
                if self.game.get_u8(at::POLY_CONFIG1) < 128 {
                    self.inc8(at::POLY_CONFIG1);
                } else if self.game.get_u8(at::POLY_B).wrapping_sub(10) & 0x7f >= 92
                    && self.game.get_u8(at::POLY_A).wrapping_sub(11) >= 220
                {
                    self.game.set_u8(at::POLY_A, 0);
                    self.game.set_u8(at::POLY_B, 0);
                    self.inc8(at::SUBSUBMODULE_INDEX);
                    self.inc8(at::INTRO_STEP_INDEX);
                    self.game.set_u8(at::SOUND_EFFECT_1, 44);
                    self.game.set_u16(at::MAIN_PALETTE_BUFFER + 0x1ae, 0x7fff);
                    self.inc8(at::COLORS_CHANGED);
                    self.game.set_u8(at::INTRO_STEP_TIMER, 6);
                    finished = true;
                }
                if !finished {
                    self.add8(at::POLY_B, 5);
                    self.add8(at::POLY_A, 3);
                }
            }
            3 => {
                if self.dec8(at::INTRO_STEP_TIMER) == 0 {
                    self.game
                        .set_u16(at::MAIN_PALETTE_BUFFER + 0x1ae, POLYHEDRAL_PALETTE[7]);
                    self.inc8(at::COLORS_CHANGED);
                    self.inc8(at::INTRO_STEP_INDEX);
                }
            }
            _ => {}
        }
        self.game.set_u8(at::INTRO_DID_RUN_STEP, 1);
        self.game.set_u8(at::INTRO_WANT_DOUBLE_RET, 0);
        self.inc8(at::INTRO_FRAME_CTR);
    }
    pub fn credits_animate_the_triangles(&mut self) {
        self.inc8(at::INTRO_FRAME_CTR);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 1);
        if self.game.get_u8(at::INTRO_DID_RUN_STEP) == 0 {
            self.add8(at::POLY_B, 3);
            self.add8(at::POLY_A, 1);
            self.game.set_u8(at::INTRO_DID_RUN_STEP, 1)
        }
        self.scene_animate_every_sprite()
    }
    pub fn intro_display_logo(&mut self) {
        for (i, (&x, &c)) in [0x60, 0x70, 0x80, 0x88]
            .iter()
            .zip([0x69, 0x6b, 0x6d, 0x6e].iter())
            .enumerate()
        {
            cel::set_plain(self.game, i, x, 0x68, c, 0x32, 2)
        }
    }
    pub fn intro_setup_sword_and_intro_flash(&mut self) {
        self.game.set_u8(at::SEQUENCE_TIMER + 1, 7);
        self.game.set_u8(at::INTRO_SWORD_20, 0);
        self.game.set_u8(at::INTRO_SWORD_21, 0);
        self.game.set_u16(at::SEQUENCE_COUNTER, (-130i16) as u16);
        self.intro_periodic_sword_and_intro_flash(0)
    }
    pub fn intro_periodic_sword_and_intro_flash(&mut self, features: u32) {
        if self.game.get_u8(at::SEQUENCE_TIMER) != 0 {
            self.dec8(at::SEQUENCE_TIMER);
        }
        self.external(EndingCall::SetBackdropcolorBlack);
        let flashes = self.game.get_u8(at::INTRO_TIMES_PAL_FLASH);
        if flashes != 0 {
            if flashes & 3 != 0 {
                let i = self.game.get_u8(at::INTRO_SWORD_24) as usize;
                self.game.set_u8(
                    at::TINT_RED + i,
                    self.game.get_u8(at::TINT_RED + i)
                        | if features & 65536 != 0 { 5 } else { 0x1f },
                );
                self.game
                    .set_u8(at::INTRO_SWORD_24, if i == 2 { 0 } else { i as u8 + 1 })
            }
            self.dec8(at::INTRO_TIMES_PAL_FLASH);
        }
        let yp = self.game.get_u16(at::SEQUENCE_COUNTER);
        const CH: [u8; 10] = [0, 2, 0x20, 0x22, 4, 6, 8, 0xa, 0xc, 0xe];
        const X: [u8; 10] = [0x40, 0x40, 0x30, 0x50, 0x40, 0x40, 0x40, 0x40, 0x40, 0x40];
        const Y: [u16; 10] = [0x10, 0x20, 0x28, 0x28, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80];
        for j in (0..10).rev() {
            let y = yp.wrapping_add(Y[j]);
            cel::set_plain(
                self.game,
                0x52 + j,
                X[j],
                (if y & 0xff00 != 0 { 0xf8 } else { y as u8 }).wrapping_sub(8),
                CH[j],
                0x21,
                2,
            )
        }
        if yp != 30 {
            if yp == 0xffbe {
                self.game.set_u8(at::SOUND_EFFECT_1, 1)
            } else if yp == 14 {
                self.game.set_u16(at::INTRO_SWORD_24, 0);
                self.game.set_u8(at::INTRO_TIMES_PAL_FLASH, 0x20);
                self.game.set_u8(at::SOUND_EFFECT_1, 0x2c)
            }
            self.game.set_u16(at::SEQUENCE_COUNTER, yp.wrapping_add(16))
        }
        match self.game.get_u8(at::INTRO_SWORD_20) >> 1 {
            0 => {
                if self.game.get_u8(at::INTRO_TIMES_PAL_FLASH) == 0
                    && self.game.get_u16(at::SEQUENCE_COUNTER) == 30
                {
                    self.add8(at::INTRO_SWORD_20, 2);
                }
            }
            1 => {
                const WAIT: [u8; 7] = [4, 4, 6, 6, 6, 4, 4];
                const TILE: [u8; 7] = [0x28, 0x37, 0x27, 0x36, 0x27, 0x37, 0x28];
                if self.game.get_u8(at::SEQUENCE_TIMER) == 0 {
                    let k = self.game.get_u8(at::SEQUENCE_TIMER + 1).wrapping_sub(1);
                    self.game.set_u8(at::SEQUENCE_TIMER + 1, k);
                    if (k as i8) < 0 {
                        self.game.set_u8(at::SEQUENCE_TIMER + 1, 0);
                        self.game.set_u8(at::SEQUENCE_TIMER, 2);
                        self.add8(at::INTRO_SWORD_20, 2);
                        return;
                    }
                    self.game.set_u8(at::SEQUENCE_TIMER, WAIT[k as usize])
                }
                let k = self.game.get_u8(at::SEQUENCE_TIMER + 1) as usize;
                cel::set_plain(self.game, 0x50, 0x44, 0x43, TILE[k], 0x25, 0)
            }
            2 => {
                const TILE: [u8; 8] = [0x26, 0x20, 0x24, 0x34, 0x25, 0x20, 0x35, 0x20];
                let k = self.game.get_u8(at::SEQUENCE_TIMER + 1) as usize;
                if k >= 7 {
                    return;
                }
                let y = self
                    .game
                    .get_u8(at::INTRO_SWORD_21)
                    .min(0x4f)
                    .wrapping_add(self.game.get_u16(at::SEQUENCE_COUNTER) as u8)
                    .wrapping_add(0x31);
                cel::set_plain(self.game, 0x50, 0x42, y, TILE[k], 0x23, 0);
                cel::set_plain(
                    self.game,
                    0x51,
                    0x42,
                    y.wrapping_add(8),
                    TILE[k + 1],
                    0x23,
                    0,
                );
                if self.game.get_u8(at::SEQUENCE_TIMER) == 0 {
                    let p = self.game.get_u8(at::INTRO_SWORD_21).wrapping_add(4);
                    self.game.set_u8(at::INTRO_SWORD_21, p);
                    if matches!(p, 4 | 0x48 | 0x4c | 0x58) {
                        self.add8(at::SEQUENCE_TIMER + 1, 2);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn credits_prep_and_load_sprites(&mut self) {
        for k in (0..16).rev() {
            self.runtime.sprite_reset(self.game, k);
            self.game.set_sprite_state(k, 0);
            self.game.set_sprite_flags5(k, 0);
            self.game.set_sprite_deflection_bits(k, 0)
        }
        let scene = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        let idx = ENDING_SPRITES_IDX[scene] as usize;
        let num = ENDING_SPRITES_IDX[scene + 1] as usize - idx;
        let dungeon = matches!(scene, 1 | 10 | 11);
        if dungeon {
            let ri = self.game.get_u16(at::DUNGEON_ROOM_INDEX2);
            self.game
                .set_u8(at::ROOM_ORIGIN_Y_HIGH, (ri >> 3 & 254) as u8);
            self.game
                .set_u8(at::ROOM_ORIGIN_X_HIGH, ((ri & 15) << 1) as u8);
        }
        for k in (0..num).rev() {
            let (x, y) = if dungeon {
                let ri = self.game.get_u16(at::DUNGEON_ROOM_INDEX2);
                (
                    ((ri & 15) << 9).wrapping_add(ENDING_SPRITES_X[idx + k]),
                    ((ri >> 3 & 254) << 8).wrapping_add(ENDING_SPRITES_Y[idx + k]),
                )
            } else {
                let a = self.game.get_u16(at::OVERWORLD_AREA_INDEX);
                (
                    ((a << 1).swap_bytes() & 0xf00).wrapping_add(ENDING_SPRITES_X[idx + k]),
                    ((a >> 2).swap_bytes() & 0xe00).wrapping_add(ENDING_SPRITES_Y[idx + k]),
                )
            };
            self.runtime.sprite_set_x(self.game, k, x);
            self.runtime.sprite_set_y(self.game, k, y)
        }
        match scene {
            2 => self
                .game
                .sprite_mut(6)
                .set_signed_field(SpriteField::VelocityY, -16),
            3 => {
                self.game.set_sprite_scratch_a(5, 22);
                self.game
                    .sprite_mut(0)
                    .set_signed_field(SpriteField::VelocityY, -16);
                self.game
                    .sprite_mut(1)
                    .set_signed_field(SpriteField::VelocityY, 16);
                self.game.set_sprite_head_direction(1, 1);
                for j in 0..3 {
                    self.game.set_sprite_kind(2 + j, 0x57);
                    self.game.set_sprite_cel_flags(2 + j, 0x31)
                }
            }
            6 => {
                for k in 0..3 {
                    self.game.set_sprite_main_delay(k, 255)
                }
            }
            7 => self.game.set_sprite_main_delay(1, 255),
            9 => {
                for j in 0..5 {
                    self.game.set_sprite_main_delay(j, (j * 19) as u8);
                    self.game.set_sprite_state(j, 0)
                }
                self.game.set_sprite_kind(5, 0x2e);
                for j in 0..2 {
                    self.game.set_sprite_kind(7 + j, 0x9f);
                    self.game.set_sprite_kind(9 + j, 0xa0);
                    self.game.set_sprite_flags2(7 + j, 1);
                    self.game.set_sprite_flags2(9 + j, 2);
                    self.game.set_sprite_flags3(7 + j, 0x10);
                    self.game.set_sprite_flags3(9 + j, 0x10)
                }
            }
            10 => {
                self.game.set_sprite_main_delay(1, 0x10);
                self.game.set_sprite_main_delay(2, 0x20);
                self.game.set_sprite_cel_flags(3, 8);
                self.game.set_sprite_cel_flags(4, 8)
            }
            11 => {
                self.game.set_sprite_cel_flags(4, 0x79);
                self.game.set_sprite_cel_flags(5, 0x39);
                self.game.set_sprite_scratch_d(1, 1);
                self.game.set_sprite_scratch_a(1, 4)
            }
            12 => {
                for j in 0..2 {
                    self.game.set_sprite_cel_flags(3 + j, 0x39);
                    self.game.set_sprite_kind(3 + j, 0xb);
                    self.game.set_sprite_flags3(3 + j, 0x10);
                    self.game.set_sprite_flags2(3 + j, 1)
                }
                self.game.set_sprite_kind(5, 0x2a);
                self.game.set_sprite_kind(6, 0x79);
                self.game.set_sprite_ai_state(6, 1);
                self.game.set_sprite_z(6, 5)
            }
            14 => {
                self.game
                    .sprite_mut(5)
                    .set_signed_field(SpriteField::VelocityY, -16);
                self.game
                    .sprite_mut(6)
                    .set_signed_field(SpriteField::VelocityY, 16);
                self.game.set_sprite_head_direction(6, 1);
                self.game.set_sprite_scratch_a(0, 8);
                for j in 0..4 {
                    self.game.set_sprite_velocity_y(1 + j, 4)
                }
            }
            15 => {
                self.game.set_sprite_scratch_c(4, 2);
                self.game.set_sprite_velocity_y(5, 8);
                self.game.set_sprite_main_delay(1, 0x13);
                self.game.set_sprite_main_delay(4, 0x40)
            }
            _ => {}
        }
    }
    pub fn credits_scroll_scene_overworld(&mut self) {
        for k in (0..16).rev() {
            if self.game.sprite(k).main_delay() != 0 {
                self.dec8_sprite(SpriteField::MainDelay, k);
            }
        }
        let i = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        self.game.set_u8(at::LINK_X_VEL, 0);
        self.game.set_u8(at::LINK_Y_VEL, 0);
        let r = self.game.get_u16(at::SEQUENCE_COUNTER);
        if r >= 0x40 && r & 1 == 0 {
            if self.game.get_u16(at::BACK_SCROLL_Y) != ENDING_TARGET_Y[i] {
                self.game.set_i8(at::LINK_Y_VEL, ENDING_Y_VEL[i])
            }
            if self.game.get_u16(at::BACK_SCROLL_X) != ENDING_TARGET_X[i] {
                self.game.set_i8(at::LINK_X_VEL, ENDING_X_VEL[i])
            }
        }
        self.credits_operate_scrolling_and_tile_map();
        self.credits_handle_scene_fade()
    }
    pub fn credits_scroll_scene_dungeon(&mut self) {
        for k in (0..16).rev() {
            if self.game.sprite(k).main_delay() != 0 {
                self.dec8_sprite(SpriteField::MainDelay, k);
            }
        }
        let i = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        let r = self.game.get_u16(at::SEQUENCE_COUNTER);
        if r >= 0x40 && r & 1 == 0 {
            if self.game.get_u16(at::BACK_SCROLL_Y) != ENDING_TARGET_Y[i] {
                self.game.set_u16(
                    at::BACK_SCROLL_Y,
                    self.game
                        .get_u16(at::BACK_SCROLL_Y)
                        .wrapping_add_signed(ENDING_Y_VEL[i] as i16),
                )
            }
            if self.game.get_u16(at::BACK_SCROLL_X) != ENDING_TARGET_X[i] {
                self.game.set_u16(
                    at::BACK_SCROLL_X,
                    self.game
                        .get_u16(at::BACK_SCROLL_X)
                        .wrapping_add_signed(ENDING_X_VEL[i] as i16),
                )
            }
        }
        self.credits_handle_scene_fade()
    }
    pub fn credits_handle_scene_fade(&mut self) {
        const LIMIT: [u16; 16] = [
            0x300, 0x280, 0x250, 0x2e0, 0x280, 0x250, 0x2c0, 0x2c0, 0x250, 0x250, 0x280, 0x250,
            0x480, 0x400, 0x250, 0x500,
        ];
        self.credits_draw_scene_sprites();
        let k = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        let r = self.game.get_u16(at::SEQUENCE_COUNTER);
        if r >= LIMIT[k] {
            if r & 1 == 0 && self.dec8(at::BRIGHTNESS) == 0 {
                self.inc8(at::SUBMODULE_INDEX);
            } else {
                self.game.set_u16(at::SEQUENCE_COUNTER, r.wrapping_add(1))
            }
        } else {
            if r & 1 == 0 && self.game.get_u8(at::BRIGHTNESS) != 15 {
                self.inc8(at::BRIGHTNESS);
            }
            self.game.set_u16(at::SEQUENCE_COUNTER, r.wrapping_add(1))
        }
        self.copy_scroll()
    }
    fn credits_draw_scene_sprites(&mut self) {
        let scene = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        let frame = self.game.get_u8(at::FRAME_COUNTER);
        let r = self.game.get_u16(at::SEQUENCE_COUNTER);
        match scene {
            0 => {
                const F: [u8; 12] = [
                    0x3b, 0x31, 0x3d, 0x3f, 0x39, 0x3b, 0x37, 0x3d, 0x39, 0x37, 0x37, 0x39,
                ];
                const N: [u8; 12] = [6, 3, 2, 2, 2, 2, 2, 2, 6, 6, 6, 6];
                const J: [u8; 12] = [
                    0x1e, 0x20, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x16, 0x16, 0x16, 0x16,
                ];
                for k in (0..12).rev() {
                    self.game.set_sprite_cel_flags(
                        k,
                        F[k] | if (2..=7).contains(&k) {
                            frame << 2 & 0x40
                        } else {
                            0
                        },
                    );
                    self.credits_sprite_draw_single(k, N[k], J[k]);
                }
            }
            1 => {
                self.credits_sprite_draw_single(0, 3, 12);
                self.credits_sprite_draw_draw_shadow(0);
                self.game.set_sprite_kind(1, 0x73);
                self.game.set_sprite_cel_flags(1, 0x27);
                self.game.set_sprite_scratch_e(1, 2);
                self.credits_sprite_draw_preexisting_sprite_draw(1, 16)
            }
            2 => {
                self.game.set_u8(
                    at::FLAG_TRAVEL_BIRD,
                    [0x20, 0x40][(frame >> 2 & 1) as usize],
                );
                let k = 6;
                let j = (self.game.sprite(k).velocity_x() >> 7) as usize;
                self.game.set_sprite_cel_flags(
                    k,
                    (self
                        .game
                        .sprite(k)
                        .velocity_x()
                        .wrapping_add([16u8, 240][j])
                        >> 1
                        & 0x40)
                        | 0x32,
                );
                self.credits_sprite_draw_single(k, 2, 0x24);
                self.credits_sprite_draw_circling_birds(k);
                let k = 5;
                self.game.set_sprite_cel_flags(k, 0x31);
                if self.game.sprite(k).main_delay() == 0 {
                    let j = self.game.sprite(k).scratch_a();
                    self.game.set_sprite_scratch_a(k, j ^ 1);
                    self.game.set_sprite_main_delay(k, [0x30, 0x10][j as usize]);
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1) & 3)
                }
                self.credits_sprite_draw_single(k, 2, 0x26);
                for k in (0..5).rev() {
                    if frame & 15 == 0 {
                        self.game
                            .set_sprite_graphics(k, self.game.sprite(k).graphics() ^ 1)
                    }
                    self.game.set_sprite_cel_flags(k, 0x31);
                    self.credits_sprite_draw_single(k, 3, [0x28, 0x2a, 0x2c, 0x2e, 0x2c][k]);
                    self.end_sequence_draw_shadow2(k)
                }
            }
            3 => {
                const G: [u8; 4] = [1, 2, 3, 2];
                for k in 0..5 {
                    if k < 2 {
                        self.game.set_sprite_kind(k, 1);
                        self.game.set_sprite_cel_flags(k, 0xb);
                        self.credits_sprite_draw_set_shadow_prop(k, 2);
                        self.game.set_sprite_z(k, 48);
                        self.game.set_sprite_graphics(
                            k,
                            G[((frame.wrapping_add(if k != 0 { 0x5f } else { 0x7d })) >> 2 & 3)
                                as usize],
                        );
                        self.credits_sprite_draw_circling_birds(k);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 12)
                    } else {
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16)
                    }
                }
                self.credits_sprite_draw_single(5, 2, 0x38);
                self.ending_func2(5, 0x30);
                self.credits_sprite_draw_single(6, 3, 0x3a)
            }
            4 => {
                const V: [i8; 10] = [0, -12, -16, -12, 0, 12, 16, 12, 0, -12];
                const DV: [u8; 24] = [
                    0x3b, 0x14, 0x1e, 0x1d, 0x2c, 0x2b, 0x42, 0x20, 0x27, 0x28, 0x2e, 0x38, 0x3a,
                    0x4c, 0x32, 0x44, 0x2e, 0x2f, 0x1e, 0x28, 0x47, 0x35, 0x32, 0x30,
                ];
                self.game.set_sprite_cel_flags(2, 0x35);
                self.credits_sprite_draw_single(2, 1, 0x3c);
                for k in (0..2).rev() {
                    self.game.set_sprite_cel_flags(
                        k,
                        (self.game.sprite(k).velocity_x().wrapping_sub(1) >> 1 & 0x40) ^ 0x71,
                    );
                    self.game.set_sprite_graphics(k, frame >> 3 & 1);
                    if r >= [0x20, 0][k] && self.game.sprite(k).main_delay() == 0 {
                        let a = DV[self.game.sprite(k).scratch_a() as usize];
                        self.game.set_sprite_main_delay(k, a & 0xf8);
                        self.game
                            .sprite_mut(k)
                            .set_signed_field(SpriteField::VelocityY, V[(a & 7) as usize + 2]);
                        self.game
                            .sprite_mut(k)
                            .set_signed_field(SpriteField::VelocityX, V[(a & 7) as usize]);
                        self.inc8_sprite(SpriteField::ScratchA, k);
                    }
                    self.credits_sprite_draw_single(k, 2, [0x30, 0x32][k]);
                    self.end_sequence_draw_shadow2(k);
                    self.runtime.sprite_move_xy(self.game, k)
                }
            }
            5 => {
                if r == 0x200 {
                    self.game.set_u8(at::SOUND_EFFECT_1, 1)
                } else if r == 0x208 {
                    self.game.set_u8(at::SOUND_EFFECT_1, 0x2c)
                }
                if r.wrapping_sub(0x208) < 0x30 {
                    self.credits_sprite_draw_add_sparkle(2, 10, r.wrapping_sub(0x208) as u8)
                }
                let j = if r >= 0x200 {
                    self.game.set_sprite_graphics(3, 1);
                    1
                } else {
                    self.game.sprite(3).graphics()
                };
                self.game.set_sprite_cel_flags(3, 0x31);
                self.credits_sprite_draw_single(3, 4, 8);
                self.end_sequence_draw_shadow2(3);
                self.game.set_sprite_graphics(2, j);
                self.game.set_u8(at::LINK_TRANSFER_VAR3, 0);
                self.game.set_u8(at::LINK_TRANSFER_VAR4, [0, 4][j as usize]);
                self.game.set_sprite_cel_flags(2, 0x30);
                self.game
                    .set_u16(at::LINK_TRANSFER_GRAPHICS_INDEX, [0xa, 0x224][j as usize]);
                self.credits_sprite_draw_single(2, 5, [10, 14][j as usize]);
                self.end_sequence_draw_shadow2(2)
            }
            6 => {
                let idx = ENDING_SPRITES_IDX[scene] as usize;
                let n = ENDING_SPRITES_IDX[scene + 1] as usize - idx;
                for k in (0..n).rev() {
                    self.game.set_u8(at::CUR_OBJECT_INDEX, k as u8);
                    self.game.set_sprite_kind(k, [0x52, 0x55, 0x55][k]);
                    self.runtime
                        .cel_allocate_region_a(self.game, [0x20, 8, 8][k]);
                    self.game.set_sprite_ai_state(k, [3, 1, 1][k]);
                    let j = if r >= 0x26f { k + 3 } else { k };
                    if r == 0x26f {
                        self.game.set_u8(at::SOUND_EFFECT_2, 0x21)
                    }
                    self.game.set_sprite_graphics(k, [0, 5, 5, 1, 6, 6][j]);
                    self.game.set_sprite_cel_flags(k, 0x33);
                    self.runtime.sprite_get_16_bit_coords(self.game, k);
                    self.runtime.sprite_active_main(self.game, k)
                }
            }
            7 => {
                let k = 1;
                self.credits_sprite_draw_set_shadow_prop(k, 2);
                self.game.set_sprite_kind(k, 0xe9);
                self.runtime.cel_allocate_region_a(self.game, 12);
                self.game.set_sprite_cel_flags(k, 0x37);
                self.runtime.sprite_get_16_bit_coords(self.game, k);
                if frame & 15 == 0 {
                    self.game
                        .set_sprite_graphics(k, self.game.sprite(k).graphics() ^ 1)
                }
                self.runtime.sprite_active_main(self.game, k);
                if r >= 0x180 {
                    self.game.set_sprite_velocity_y(k, 4);
                    if self.game.sprite(k).y_low() != 0x7c {
                        self.runtime.sprite_move_xy(self.game, k)
                    }
                }
                let k = 0;
                self.game.set_sprite_kind(k, 0x36);
                self.runtime.cel_allocate_region_a(self.game, 0x18);
                self.game.set_sprite_cel_flags(k, 0x39);
                self.runtime.sprite_get_16_bit_coords(self.game, k);
                if self.game.sprite(k).main_delay() == 0 {
                    self.game.set_sprite_main_delay(k, 4);
                    self.game.set_sprite_graphics(
                        k,
                        self.game
                            .sprite(k)
                            .graphics()
                            .wrapping_add(if r >> 9 & 1 != 0 { 255 } else { 1 })
                            & 7,
                    )
                }
                self.runtime.sprite_active_main(self.game, k)
            }
            8 => {
                self.game.set_sprite_kind(0, 0x2c);
                self.runtime.cel_allocate_region_a(self.game, 0x2c);
                self.game.set_sprite_cel_flags(0, 0x3b);
                self.runtime.sprite_get_16_bit_coords(self.game, 0);
                self.game
                    .set_sprite_graphics(0, if r < 0x1c0 { (r >> 5 & 1) as u8 } else { 2 });
                self.runtime.sprite_active_main(self.game, 0)
            }
            9 => {
                for k in 0..5 {
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_main_delay(k, 96);
                        self.game.set_sprite_state(k, 96);
                        self.game.set_sprite_velocity_x(k, 0);
                        self.game.set_sprite_x_low(k, 238);
                        self.game.set_sprite_x_high(k, 4);
                        self.game.set_sprite_y_low(k, 24);
                        self.game.set_sprite_y_high(k, 11)
                    }
                    if self.game.sprite(k).state() != 0 {
                        self.game
                            .sprite_mut(k)
                            .set_signed_field(SpriteField::VelocityY, -8);
                        self.runtime.sprite_move_xy(self.game, k);
                        if frame & 1 == 0 {
                            self.add8_sprite(
                                SpriteField::VelocityX,
                                k,
                                if ((frame >> 5) ^ k as u8) & 1 != 0 {
                                    255
                                } else {
                                    1
                                },
                            )
                        }
                        self.credits_sprite_draw_single(k, 1, 0x10)
                    }
                }
                for k in 5..7 {
                    if self.game.sprite(k).main_delay() == 0 {
                        let a = self.game.sprite(k).scratch_a() as usize;
                        self.game.set_sprite_main_delay(
                            k,
                            if k == 5 {
                                [16, 14, 16, 18][a]
                            } else {
                                [20, 48, 20, 20][a]
                            },
                        );
                        self.game.set_sprite_scratch_a(k, (a as u8 + 1) & 3);
                        self.game
                            .set_sprite_graphics(k, self.game.sprite(k).graphics() ^ 1)
                    }
                    if k == 5 {
                        self.game.set_sprite_cel_flags(k, 0x31);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16)
                    } else {
                        self.credits_sprite_draw_single(k, 2, 0x12)
                    }
                }
                for k in 7..11 {
                    self.game.set_sprite_cel_flags(k, [55, 55, 59, 61][k - 7]);
                    self.game.set_sprite_scratch_d(k, [0, 1, 0, 1][k - 7]);
                    self.credits_sprite_draw_activate_and_run_sprite(k, [8, 8, 12, 12][k - 7])
                }
            }
            10 => {
                let k = 5;
                self.runtime.sprite_get_16_bit_coords(self.game, k);
                if self.game.sprite(k).pause() == 0 {
                    let rx = (self.runtime.random_number(self.game) & 7) as usize;
                    let ry = (self.runtime.random_number(self.game) & 7) as usize;
                    let xb = self
                        .game
                        .sprite(k)
                        .x_low()
                        .wrapping_add([0, 4, 8, 12, 16, 20, 24, 0][rx]);
                    let yb = self
                        .game
                        .sprite(k)
                        .y_low()
                        .wrapping_add([0, 8, 16, 24, 32, 40, 4, 36][ry]);
                    self.credits_sprite_draw_add_sparkle(3, xb, yb)
                }
                for k in 3..5 {
                    if self.game.sprite(k).aux1_delay() != 0 {
                        self.dec8_sprite(SpriteField::Aux1Delay, k);
                    }
                    self.game.set_sprite_kind(k, 0xe3);
                    self.credits_sprite_draw_set_shadow_prop(k, 1);
                    self.credits_sprite_draw_activate_and_run_sprite(k, 8)
                }
                self.game.set_sprite_kind(5, 0x72);
                self.game.set_sprite_cel_flags(5, 0x3b);
                self.game.set_sprite_state(5, 9);
                self.game.set_sprite_scratch_b(5, 9);
                self.credits_sprite_draw_preexisting_sprite_draw(5, 0x30)
            }
            11 => {
                if r >= 0x170 {
                    for k in 4..6 {
                        self.credits_sprite_draw_single(k, 1, 0x3e)
                    }
                    self.game.set_sprite_cel_flags(0, 0x39);
                    if r < 0x1c0 {
                        self.game.set_sprite_graphics(0, 2)
                    } else if self.game.sprite(0).main_delay() == 0 {
                        self.game.set_sprite_main_delay(0, 0x20);
                        self.game
                            .set_sprite_graphics(0, (self.game.sprite(0).graphics() ^ 1) & 1)
                    }
                    self.credits_sprite_draw_single(0, 4, 6)
                } else {
                    const G: [u8; 16] = [1, 1, 2, 2, 1, 1, 1, 1, 2, 2, 2, 2, 0, 0, 0, 0];
                    for k in 0..2 {
                        self.game.set_sprite_kind(k, 0x1a);
                        self.game.set_sprite_cel_flags(k, 0x39);
                        self.credits_sprite_draw_set_shadow_prop(k, 2);
                        self.credits_sprite_draw_activate_and_run_sprite(k, 12);
                        if self.game.sprite(k).scratch_b() == 15
                            && self.game.sprite(k).scratch_a() == 4
                        {
                            self.game.set_sprite_main_delay(k + 2, 15)
                        }
                        let j = self.game.sprite(k + 2).main_delay();
                        if j != 0 {
                            self.game.set_sprite_cel_flags(k + 2, 2);
                            self.game.set_sprite_graphics(k + 2, G[j as usize]);
                            self.credits_sprite_draw_single(k + 2, 2, 0x36)
                        }
                    }
                }
            }
            12 => {
                let k = 6;
                self.game.set_sprite_graphics(k, frame & 1);
                if frame & 1 == 0 {
                    self.add8_sprite(
                        SpriteField::VelocityX,
                        k,
                        if (self.game.sprite(k).x_low().wrapping_sub(0x80) as i8) < 0 {
                            1
                        } else {
                            255
                        },
                    );
                    self.add8_sprite(
                        SpriteField::VelocityY,
                        k,
                        if (self.game.sprite(k).y_low().wrapping_sub(0xb0) as i8) < 0 {
                            1
                        } else {
                            255
                        },
                    );
                    self.runtime.sprite_move_xy(self.game, k)
                }
                self.game
                    .set_sprite_cel_flags(k, (self.game.sprite(k).velocity_x() >> 1 & 0x40) ^ 0x7e);
                self.game.set_sprite_flags2(k, 1);
                self.game.set_sprite_flags3(k, 0x30);
                self.game.set_sprite_z(k, 16);
                self.credits_sprite_draw_preexisting_sprite_draw(k, 8);
                self.game.set_sprite_cel_flags(5, 0x37);
                self.credits_sprite_draw_set_shadow_prop(5, 2);
                for (k, a) in [(5, 12), (4, 8), (3, 8)] {
                    self.credits_sprite_draw_activate_and_run_sprite(k, a)
                }
                for k in (0..3).rev() {
                    self.credits_sprite_draw_single(k, [3, 3, 8][k], (k * 2) as u8);
                    if k == 0 {
                        self.ending_func2(k, 0x30)
                    } else if k == 2 {
                        self.game.set_sprite_graphics(k, frame >> 3 & 1)
                    } else {
                        const Z: [u8; 15] = [2, 4, 5, 6, 6, 7, 7, 7, 7, 6, 6, 5, 4, 2, 0];
                        let j = (frame & 0x1f) as usize;
                        if j < 15 {
                            self.game.set_sprite_z(k, Z[j])
                        }
                        self.game.set_sprite_graphics(k, if j < 15 { 1 } else { 0 });
                        self.credits_sprite_draw_draw_shadow(k)
                    }
                }
            }
            13 => {
                if r == 0x200 {
                    self.game
                        .sprite_mut(0)
                        .set_signed_field(SpriteField::VelocityX, -4)
                }
                self.game.set_sprite_graphics(0, frame >> 4 & 1);
                if self.game.sprite(0).x_low() == 56 {
                    self.game.set_sprite_velocity_x(0, 0);
                    self.add8_sprite(SpriteField::Graphics, 0, 2)
                }
                self.credits_sprite_draw_single(0, 3, 0x34);
                self.runtime.sprite_move_xy(self.game, 0)
            }
            14 => {
                for k in (1..7).rev() {
                    if k >= 5 {
                        self.game.set_sprite_kind(k, 0);
                        self.credits_sprite_draw_set_shadow_prop(k, 1);
                        self.game
                            .set_sprite_graphics(k, (frame.wrapping_add(0x4a) & 8) >> 3);
                        self.game.set_sprite_z(k, 32);
                        self.credits_sprite_draw_circling_birds(k);
                        self.game.set_sprite_cel_flags(
                            k,
                            (self.game.sprite(k).velocity_x() >> 1 & 0x40) ^ 0xf,
                        );
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 8)
                    } else {
                        self.game.set_sprite_kind(k, 0xd);
                        if k == 1 {
                            self.game.set_sprite_head_direction(k, 0xd)
                        }
                        self.credits_sprite_draw_set_shadow_prop(k, 3);
                        self.game.set_sprite_cel_flags(k, 0x2b);
                        let mut a = self.game.sprite(k).main_delay();
                        if a == 0 {
                            a = 0xc0;
                            self.game.set_sprite_main_delay(k, a)
                        }
                        a >>= 1;
                        if a == 0 {
                            self.game.set_sprite_velocity_y(k, 0);
                            self.game.set_sprite_velocity_x(k, 0)
                        } else if a < [2, 8, 32, 32, 8][k] && frame & 3 == 0 {
                            let mut v = self.game.sprite(k).velocity_y();
                            if v != 0 {
                                v = v.wrapping_sub(1);
                                self.game.set_sprite_velocity_y(k, v);
                                let mut x = v.wrapping_sub(4);
                                if k < 3 {
                                    x = 0u8.wrapping_sub(x)
                                }
                                self.game.set_sprite_velocity_x(k, x)
                            }
                        }
                        self.runtime.sprite_move_xy(self.game, k);
                        self.game
                            .set_sprite_graphics(k, [0, 1, 0, 2][(frame >> 3 & 3) as usize]);
                        self.credits_sprite_draw_preexisting_sprite_draw(k, 16)
                    }
                }
                self.credits_sprite_draw_single(0, 3, 0x18);
                self.ending_func2(0, 0x20)
            }
            15 => {
                let j = (self.runtime.generated_end_sequence_15(frame) & 3) as usize;
                self.credits_sprite_draw_add_sparkle(
                    2,
                    [0x76, 0x73, 0x71, 0x78][j],
                    [0x8b, 0x83, 0x8d, 0x85][j],
                );
                self.game.set_sprite_kind(2, 0x62);
                self.game.set_sprite_cel_flags(2, 0x39);
                self.credits_sprite_draw_preexisting_sprite_draw(2, 0x18);
                for (j, k) in [(1usize, 3usize), (0, 4)] {
                    if self.game.sprite(k).aux1_delay() != 0 {
                        self.dec8_sprite(SpriteField::Aux1Delay, k);
                    }
                    self.game.set_sprite_cel_flags(
                        k,
                        (self.game.sprite(k).velocity_x() >> 1 & 0x40)
                            ^ [0x61, 0x61, 0x3b, 0x39][j],
                    );
                    if self.game.sprite(k).main_delay() == 0 {
                        self.game.set_sprite_main_delay(k, 128);
                        self.game.set_sprite_scratch_a(k, 0)
                    }
                    if self.game.sprite(k).scratch_a() == 0 {
                        self.game.set_sprite_graphics(k, (frame >> 2 & 1) + 2);
                        self.credits_sprite_draw_move_squirrel(k)
                    } else if self.game.sprite(k).aux1_delay() == 0 {
                        if self.game.sprite(k).scratch_b() == 8 {
                            self.game.set_sprite_scratch_b(k, 0)
                        }
                        self.game.set_sprite_aux1_delay(
                            k,
                            [6, 6, 6, 6, 6, 6, 10, 8]
                                [(self.game.sprite(k).scratch_b() & 7) as usize],
                        );
                        self.game
                            .set_sprite_graphics(k, (self.game.sprite(k).graphics() & 1) ^ 1);
                        self.inc8_sprite(SpriteField::ScratchB, k);
                    }
                    self.credits_sprite_draw_single(k, 1, 20);
                    self.end_sequence_draw_shadow2(k)
                }
                self.credits_sprite_draw_walk_link_away_from_pedestal(5)
            }
            _ => {}
        }
    }
    pub fn credits_operate_scrolling_and_tile_map(&mut self) {
        self.credits_handle_camera_scroll_control();
        if self.game.get_u8(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2) != 0 {
            self.external(EndingCall::OverworldHandleMapScroll)
        }
    }
    pub fn credits_handle_camera_scroll_control(&mut self) {
        self.scroll_axis(
            at::LINK_Y_VEL,
            at::BACK_SCROLL_Y,
            at::OVERWORLD_UNK1,
            at::OVERWORLD_UNK1_NEG,
            at::FRONT_SCROLL_Y,
            at::FRONT_SCROLL_Y_FRACTION,
            8,
            4,
            true,
        );
        self.scroll_axis(
            at::LINK_X_VEL,
            at::BACK_SCROLL_X,
            at::OVERWORLD_UNK3,
            at::OVERWORLD_UNK3_NEG,
            at::FRONT_SCROLL_X,
            at::FRONT_SCROLL_X_FRACTION,
            2,
            1,
            false,
        );
        let oi = self.game.get_u8(at::OVERLAY_INDEX);
        if oi == 0x9c {
            let t = (u32::from(self.game.get_u16(at::FRONT_SCROLL_Y)) << 16
                | u32::from(self.game.get_u16(at::FRONT_SCROLL_Y_FRACTION)))
            .wrapping_sub(0x2000);
            self.game.set_u16(at::FRONT_SCROLL_Y_FRACTION, t as u16);
            self.game.set_u16(
                at::FRONT_SCROLL_Y,
                ((t >> 16) as u16).wrapping_add(self.game.get_u16(at::CAMERA_STEP)),
            );
            self.game
                .set_u16(at::FRONT_SCROLL_X, self.game.get_u16(at::BACK_SCROLL_X))
        } else if oi == 0x97 || oi == 0x9d {
            for (a, s) in [
                (at::FRONT_SCROLL_Y, at::FRONT_SCROLL_Y_FRACTION),
                (at::FRONT_SCROLL_X, at::FRONT_SCROLL_X_FRACTION),
            ] {
                let t = (u32::from(self.game.get_u16(a)) << 16 | u32::from(self.game.get_u16(s)))
                    .wrapping_add(0x2000);
                self.game.set_u16(s, t as u16);
                self.game.set_u16(a, (t >> 16) as u16)
            }
        }
        if self.game.get_u16(at::DUNGEON_ROOM_INDEX) == 0x181 {
            self.game.set_u16(
                at::FRONT_SCROLL_Y,
                self.game.get_u16(at::BACK_SCROLL_Y) | 0x100,
            );
            self.game
                .set_u16(at::FRONT_SCROLL_X, self.game.get_u16(at::BACK_SCROLL_X))
        }
    }
    // Kept scalar to mirror the two C branches and make each memory alias auditable.
    #[allow(clippy::too_many_arguments)]
    fn scroll_axis(
        &mut self,
        vel_a: Field,
        bg2: Field,
        pos: Field,
        neg: Field,
        bg1: Field,
        sub: Field,
        negbit: u16,
        posbit: u16,
        vertical: bool,
    ) {
        let vel = self.game.get_i8(vel_a);
        if vel == 0 {
            return;
        }
        self.game
            .set_u16(bg2, self.game.get_u16(bg2).wrapping_add_signed(vel as i16));
        let (w, other) = if vel < 0 { (pos, neg) } else { (neg, pos) };
        let n = self.game.get_u16(w).wrapping_add(vel.unsigned_abs() as u16);
        let n2 = if (n.wrapping_sub(0x10) as i16) >= 0 {
            self.game.set_u16(
                at::OVERWORLD_SCREEN_TRANS_DIR_BITS2,
                self.game.get_u16(at::OVERWORLD_SCREEN_TRANS_DIR_BITS2)
                    | (if vel < 0 { negbit } else { posbit }),
            );
            n - 0x10
        } else {
            n
        };
        self.game.set_u16(w, n2);
        self.game.set_u16(other, 0u16.wrapping_sub(n2));
        let rv = vel as i16 as u16;
        self.game.set_u16(
            if vertical {
                at::CAMERA_STEP
            } else {
                at::CAMERA_STEP + 0x1
            },
            rv,
        );
        let oi = self.game.get_u8(at::OVERLAY_INDEX);
        if oi == 0x97 || oi == 0x9d {
            return;
        }
        let quarter = if vertical {
            oi == 0xb5 || oi == 0xbe
        } else {
            oi == 0x95 || oi == 0x9e
        };
        let (sh, sp) = if quarter {
            (2, (rv & 3) << 14)
        } else {
            (1, (rv & 1) << 15)
        };
        let hi = ((rv >> sh) | if rv >> (sh + 12) != 0 { 0xf000 } else { 0 }) as u32;
        let t = (u32::from(self.game.get_u16(bg1)) << 16 | u32::from(self.game.get_u16(sub)))
            .wrapping_add((hi << 16) | u32::from(sp));
        self.game.set_u16(sub, t as u16);
        self.game.set_u16(bg1, (t >> 16) as u16)
    }
    pub fn ending_func2(&mut self, k: usize, ain: u8) {
        const D: [u8; 27] = [
            10, 10, 10, 10, 20, 8, 8, 0, 255, 12, 12, 12, 12, 12, 12, 30, 8, 4, 4, 4, 0, 0, 255,
            255, 144, 4, 0,
        ];
        const G: [i8; 28] = [
            0, 0, 1, 0, 1, 0, 2, 3, 0, 2, 0, 1, 0, 1, 0, 1, 2, 3, 4, 5, 6, 3, 0, -1, -1, -1, 2, 3,
        ];
        self.game.set_sprite_cel_flags(k, ain);
        self.end_sequence_draw_shadow2(k);
        let mut j = self.game.sprite(k).scratch_a();
        if self.game.sprite(k).main_delay() == 0 {
            j = j.wrapping_add(1);
            if j == 8 {
                j = 6
            } else if j == 22 {
                j = 21
            } else if j == 28 {
                j = 27
            }
            self.game.set_sprite_scratch_a(k, j);
            self.game.set_sprite_main_delay(k, D[j as usize - 1])
        }
        let a = G[j as usize] as u8;
        self.game.set_sprite_graphics(
            k,
            if a == 255 {
                self.game.get_u8(at::FRAME_COUNTER) >> 3 & 1
            } else {
                a
            },
        );
        if (j < 5 || (10..15).contains(&j)) && self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            self.inc8_sprite(SpriteField::YLow, k);
        }
    }
    pub fn credits_sprite_draw_set_shadow_prop(&mut self, k: usize, a: u8) {
        self.game.set_sprite_flags2(k, a);
        self.game.set_sprite_flags3(k, 16)
    }
    pub fn credits_sprite_draw_draw_shadow(&mut self, k: usize) {
        self.game.set_sprite_cel_flags(k, 0x30);
        self.credits_sprite_draw_set_shadow_prop(k, 0);
        self.runtime.cel_allocate_region_a(self.game, 4);
        self.runtime.sprite_draw_shadow(self.game, k)
    }
    pub fn end_sequence_draw_shadow2(&mut self, k: usize) {
        self.credits_sprite_draw_set_shadow_prop(k, 0);
        self.runtime.cel_allocate_region_a(self.game, 4);
        self.runtime.sprite_draw_shadow(self.game, k)
    }
    pub fn credits_sprite_draw_add_sparkle(&mut self, count: usize, xb: u8, yb: u8) {
        const D: [u8; 6] = [32, 4, 4, 4, 5, 6];
        self.game.set_sprite_scratch_c(0, count as u8);
        for k in 0..count {
            let mut j = self.game.sprite(k).graphics();
            if self.game.sprite(k).main_delay() == 0 {
                j = j.wrapping_add(1);
                if j >= 6 {
                    self.game.set_sprite_x_low(k, xb);
                    self.game.set_sprite_y_low(k, yb);
                    j = 0
                }
                self.game.set_sprite_graphics(k, j);
                self.game.set_sprite_main_delay(k, D[j as usize])
            }
            if j != 0 {
                self.credits_sprite_draw_single(k, 1, 0x1c)
            }
        }
    }
    pub fn credits_sprite_draw_single(&mut self, k: usize, a: u8, j: u8) {
        self.runtime
            .cel_allocate_region_a(self.game, a.wrapping_mul(4));
        self.runtime.sprite_get_16_bit_coords(self.game, k);
        self.runtime.sprite_draw_multiple(
            self.game,
            k,
            draw_multiple_data(j >> 1, a, self.game.sprite(k).graphics()),
        )
    }
    pub fn credits_sprite_draw_move_squirrel(&mut self, k: usize) {
        if self.game.sprite(k).main_delay() < 64 {
            self.game
                .set_sprite_scratch_c(k, self.game.sprite(k).scratch_c().wrapping_add(1) & 3);
            self.inc8_sprite(SpriteField::ScratchA, k);
        } else {
            let j = (self.game.sprite(k).scratch_c() & 3) as usize;
            self.game
                .sprite_mut(k)
                .set_signed_field(SpriteField::VelocityX, [32, 24, -32, -24][j]);
            self.game
                .sprite_mut(k)
                .set_signed_field(SpriteField::VelocityY, [8, -8, -8, 8][j]);
            self.runtime.sprite_move_xy(self.game, k)
        }
    }
    pub fn credits_sprite_draw_circling_birds(&mut self, k: usize) {
        let j = (self.game.sprite(k).scratch_d() & 1) as usize;
        self.add8_sprite(SpriteField::VelocityX, k, if j != 0 { 255 } else { 1 });
        if self.game.sprite(k).velocity_x() == [0x20, 0xe0][j] {
            self.inc8_sprite(SpriteField::ScratchD, k);
        }
        if self.game.get_u8(at::FRAME_COUNTER) & 1 == 0 {
            let j = (self.game.sprite(k).head_direction() & 1) as usize;
            self.add8_sprite(SpriteField::VelocityY, k, if j != 0 { 255 } else { 1 });
            if self.game.sprite(k).velocity_y() == [0x10, 0xf0][j] {
                self.inc8_sprite(SpriteField::HeadDirection, k);
            }
        }
        self.runtime.sprite_move_xy(self.game, k)
    }
    pub fn credits_sprite_draw_activate_and_run_sprite(&mut self, k: usize, bytes: u8) {
        self.game.set_u8(at::CUR_OBJECT_INDEX, k as u8);
        self.runtime.cel_allocate_region_a(self.game, bytes);
        self.runtime.sprite_get_16_bit_coords(self.game, k);
        let saved = self.game.get_u8(at::SUBMODULE_INDEX);
        self.game.set_u8(at::SUBMODULE_INDEX, 0);
        self.game.set_sprite_state(k, 9);
        self.runtime.sprite_active_main(self.game, k);
        self.game.set_u8(at::SUBMODULE_INDEX, saved);
    }
    pub fn credits_sprite_draw_preexisting_sprite_draw(&mut self, k: usize, bytes: u8) {
        self.runtime.cel_allocate_region_a(self.game, bytes);
        self.game.set_u8(at::CUR_OBJECT_INDEX, k as u8);
        self.runtime.sprite_get_16_bit_coords(self.game, k);
        self.runtime.sprite_active_main(self.game, k);
    }
    pub fn credits_sprite_draw_walk_link_away_from_pedestal(&mut self, k: usize) {
        const TRANSFER: [u16; 8] = [0x16c, 0x16e, 0x170, 0x172, 0x16c, 0x174, 0x176, 0x178];
        if self.game.sprite(k).main_delay() == 0 {
            self.game
                .set_sprite_graphics(k, self.game.sprite(k).graphics().wrapping_add(1) & 7);
            self.game.set_sprite_main_delay(k, 4);
        }
        self.game.set_u16(
            at::LINK_TRANSFER_GRAPHICS_INDEX,
            TRANSFER[self.game.sprite(k).graphics() as usize],
        );
        self.game.set_sprite_cel_flags(k, 32);
        self.credits_sprite_draw_single(k, 2, 26);
        self.end_sequence_draw_shadow2(k);
        self.runtime.sprite_move_xy(self.game, k);
    }
    pub fn end_sequence_32(&mut self) {
        self.external(EndingCall::EnableForceBlank);
        self.external(EndingCall::EraseTileMapsTriforce);
        self.external(EndingCall::TransferFontToCanvas);
        self.credits_load_cool_background();
        self.credits_initialize_polyhedral();
        self.game.set_u8(at::BRIGHTNESS, 128);
        self.game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0x200);
        self.game.set_u8(at::HUD_PALETTE, 1);
        self.external(EndingCall::PaletteLoadHud);
        self.inc8(at::COLORS_CHANGED);
        self.game.set_u16(at::DEATHS_PER_PALACE + 4 * 2, 0);
        let ds = self.game.get_u16(at::DEATH_SAVE_COUNTER);
        self.game.set_u16(
            at::DEATHS_PER_PALACE + 13 * 2,
            self.game
                .get_u16(at::DEATHS_PER_PALACE + 13 * 2)
                .wrapping_add(ds),
        );
        let mut sum = 0u16;
        for i in 0..14 {
            sum = sum.wrapping_add(self.game.get_u16(at::DEATHS_PER_PALACE + i * 2));
        }
        self.game.set_u16(at::DEATH_VAR2, sum);
        self.game.set_u16(at::DEATH_SAVE_COUNTER, 0);
        let health = self.runtime.health_after_death(self.game);
        self.game.set_amount(Amount::Health, health);
        self.game.world_state_mut().world = 0x40;
        self.runtime.save_game_file(self.game);
        for a in [
            at::AUX_PALETTE_BUFFER + 76,
            at::MAIN_PALETTE_BUFFER + 76,
            at::AUX_PALETTE_BUFFER,
            at::MAIN_PALETTE_BUFFER,
        ] {
            self.game.set_u16(a, 0);
        }
        self.game.set_u8(at::VISIBLE_LAYERS, 0x16);
        self.game.set_u8(at::BLEND_LAYERS, 0);
        self.game.set_u16(at::SEQUENCE_COUNTER, 0x6800);
        self.game.set_u16(at::SEQUENCE_TIMER, 0);
        self.game.set_u16(at::INTRO_SWORD_20, 0);
        self.game.set_u16(at::BACK_SCROLL_Y, (-0x48i16) as u16);
        self.game.set_u16(at::BACK_SCROLL_X, 0x90);
        self.game.set_u16(at::TEXT_SCROLL_Y, 0);
        self.game.set_u16(at::TEXT_SCROLL_X, 0);
        self.credits_add_next_attribution();
        self.game.set_u8(at::MUSIC_CONTROL, 0x22);
        self.game.set_u8(at::BLEND_CONTROL, 0);
        self.game.set_u8(at::BLEND_MODE, 162);
        self.runtime
            .set_layer_map(Layer::Back, LayerMap::large(0x1000));
        self.game.set_u8(at::TINT_RED, 0x3f);
        self.game.set_u8(at::TINT_RED + 1, 0x5f);
        self.game.set_u8(at::TINT_RED + 2, 0x9f);
        self.game.set_u8(at::SUBSUBMODULE_INDEX, 64);
        self.game.set_u8(at::BRIGHTNESS, 0);
        self.runtime.credits_raster_setup(self.game);
        self.game.set_u8(at::RASTER_EFFECTS, 0x80);
        self.copy_scroll();
    }
    pub fn credits_fade_color_and_begin_animating(&mut self) {
        self.credits_fade_out_fixed_col();
        self.game.set_u8(at::HOLD_SCREEN_UPDATES, 1);
        self.credits_animate_the_triangles();
        if self.game.get_u8(at::FRAME_COUNTER) & 3 == 0 {
            let x = self.game.get_u16(at::BACK_SCROLL_X).wrapping_add(1);
            self.game.set_u16(at::BACK_SCROLL_X, x);
            if x == 0xc00 {
                self.runtime
                    .set_layer_map(Layer::Back, LayerMap::large(0x1000));
            }
            let a1 = x >> 1;
            let a0 = a1.wrapping_add(x);
            self.game.set_u16(at::ROOM_BOUNDS_Y + 0x4, a1);
            self.game.set_u16(at::ROOM_BOUNDS_Y, a0);
            self.game.set_u16(at::ROOM_BOUNDS_Y + 0x2, a0 >> 1);
            self.game.set_u16(at::ROOM_BOUNDS_Y + 0x6, a1 >> 1);
            let y = self.game.get_u16(at::TEXT_SCROLL_Y);
            if y == 3288 {
                self.game.set_u16(at::SEQUENCE_COUNTER, 0x80);
                self.inc8(at::SUBMODULE_INDEX);
            } else {
                let y = y.wrapping_add(1);
                self.game.set_u16(at::TEXT_SCROLL_Y, y);
                if y & 7 == 0 {
                    self.game.set_u16(at::SEQUENCE_TIMER, y >> 3);
                    self.credits_add_next_attribution();
                }
            }
        }
        self.copy_scroll();
    }
    pub fn credits_add_next_attribution(&mut self) {
        const DUNGEON: [usize; 14] = [1, 0, 2, 3, 10, 6, 5, 8, 11, 9, 7, 12, 13, 15];
        const SCROLL: [u16; 14] = [
            0x290, 0x298, 0x2a0, 0x2a8, 0x2b0, 0x2ba, 0x2c2, 0x2ca, 0x2d2, 0x2da, 0x2e2, 0x2ea,
            0x2f2, 0x310,
        ];
        let map = self.runtime.ending_map_data().to_vec();
        let text = self.runtime.ending_credits_text().to_vec();
        let offs = self.runtime.ending_credits_offsets().to_vec();
        if map.len() <= 159 {
            return;
        }
        let mut d = at::TILE_EDITS + (self.game.get_u16(at::TILE_EDITS_LENGTH) as usize);
        let r16 = self.game.get_u16(at::SEQUENCE_COUNTER);
        let r18 = self.game.get_u16(at::SEQUENCE_TIMER) as usize;
        self.game.set_u16(d, r16.swap_bytes());
        self.game.set_u16(d + 2, 0x3e40);
        self.game.set_u16(d + 4, map[159]);
        d += 6;
        if r18 < 394 && r18 < offs.len() {
            let mut s = offs[r18] as usize;
            if s < text.len() && text[s] != 0xff {
                self.game
                    .set_u16(d, r16.wrapping_add(text[s] as u16).swap_bytes());
                s += 1;
                let n = text[s] as usize;
                self.game.set_u16(d + 2, (n as u16).swap_bytes());
                s += 1;
                d += 4;
                for _ in 0..((n + 1) >> 1) {
                    self.game.set_u16(d, map[text[s] as usize]);
                    d += 2;
                    s += 1;
                }
            }
            let which = self.game.get_u16(at::INTRO_SWORD_20) as usize;
            if which & 1 != 0 || which / 2 < SCROLL.len() && r18 as u16 * 2 == SCROLL[which / 2] {
                let t = [0x3ce6, 0x3cf6][which & 1];
                self.game.set_u16(at::INTRO_SWORD_22, t);
                self.game.set_u16(d, r16.wrapping_add(0x19).swap_bytes());
                self.game.set_u16(d + 2, 0x500);
                let mut deaths = self
                    .game
                    .get_u16(at::DEATHS_PER_PALACE + DUNGEON[which / 2] * 2)
                    .min(999);
                self.game.set_u16(d + 8, t + deaths % 10);
                deaths /= 10;
                self.game.set_u16(d + 6, t + deaths % 10);
                deaths /= 10;
                self.game.set_u16(d + 4, t + deaths);
                d += 10;
                self.game.set_u16(at::INTRO_SWORD_20, (which + 1) as u16);
            }
        }
        let mut next = r16.wrapping_add(0x20);
        if next & 0x3ff == 0 {
            next = (next & 0x6800) ^ 0x800
        }
        self.game.set_u16(at::SEQUENCE_COUNTER, next);
        self.game
            .set_u16(at::TILE_EDITS_LENGTH, d.offset_from(at::TILE_EDITS) as u16);
        self.game.set_u8(d, 0xff);
        self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
    }
    pub fn credits_add_ending_sequence_text(&mut self) {
        let map = self.runtime.ending_map_data().to_vec();
        let text = self.runtime.ending_scene_text().to_vec();
        let offs = self.runtime.ending_scene_offsets().to_vec();
        let scene = (self.game.get_u8(at::SUBMODULE_INDEX) >> 1) as usize;
        if map.len() <= 159 || scene + 1 >= offs.len() {
            return;
        }
        let mut d = at::TILE_EDITS;
        self.game.set_u16(d, 0x60);
        self.game.set_u16(d + 2, 0xfe47);
        self.game.set_u16(d + 4, map[159]);
        d += 6;
        let mut s = offs[scene] as usize;
        let end = offs[scene + 1] as usize;
        while s < end {
            self.game
                .set_u16(d, u16::from_le_bytes([text[s], text[s + 1]]));
            self.game
                .set_u16(d + 2, u16::from_le_bytes([text[s + 2], text[s + 3]]));
            let n = ((self.game.get_u16(d + 2) >> 9) & 0x7f) as usize + 1;
            d += 4;
            s += 4;
            for _ in 0..n {
                self.game.set_u16(d, map[text[s] as usize]);
                d += 2;
                s += 1;
            }
        }
        self.game
            .set_u16(at::TILE_EDITS_LENGTH, d.offset_from(at::TILE_EDITS) as u16);
        self.game.set_u8(d, 0xff);
        self.game.set_u8(at::PENDING_MAP_STRIPES, 1);
    }
    pub fn credits_fade_out_fixed_col(&mut self) {
        if self.dec8(at::SUBSUBMODULE_INDEX) == 0 {
            self.game.set_u8(at::SUBSUBMODULE_INDEX, 16);
            for (i, target) in [32, 64, 128].iter().enumerate() {
                if self.game.get_u8(at::TINT_RED + i) != *target {
                    self.dec8(at::TINT_RED + i);
                    break;
                }
            }
        }
    }
    pub fn credits_brighten_triangles(&mut self) {
        if self.game.get_u8(at::FRAME_COUNTER) & 15 == 0 && self.inc8(at::BRIGHTNESS) == 15 {
            self.inc8(at::SUBMODULE_INDEX);
        }
        self.credits_animate_the_triangles()
    }
    pub fn credits_stop_credits_scroll(&mut self) {
        if self.dec8(at::SEQUENCE_COUNTER) == 0 {
            self.game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 0);
            self.game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 0);
            self.game.set_u16(at::MOSAIC_TARGET_LEVEL, 0x1f);
            self.inc8(at::SUBMODULE_INDEX);
            self.game.set_u16(at::SEQUENCE_COUNTER, 0xc0);
            self.game.set_u16(at::SEQUENCE_TIMER, 0)
        }
        self.credits_animate_the_triangles()
    }
    pub fn credits_fade_and_disperse_triangles(&mut self) {
        self.dec8(at::SEQUENCE_COUNTER);
        if self.game.get_u8(at::SEQUENCE_TIMER) == 0 {
            self.external(EndingCall::ApplyPaletteFilterBounce);
            if self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN) != 0 {
                self.credits_animate_the_triangles();
                return;
            }
            self.inc8(at::SEQUENCE_TIMER);
        }
        if self.game.get_u8(at::SEQUENCE_COUNTER) != 0 {
            self.credits_animate_the_triangles();
            return;
        }
        self.inc8(at::SUBMODULE_INDEX);
        self.external(EndingCall::PaletteFilterWishPondsInner)
    }
    pub fn credits_fade_in_the_end(&mut self) {
        if self.game.get_u8(at::FRAME_COUNTER) & 7 == 0 {
            self.external(EndingCall::PaletteFilterSp5F);
            if self.game.get_u8(at::PALETTE_FILTER_COUNTDOWN) == 0 {
                self.inc8(at::SUBMODULE_INDEX);
            }
        }
        self.credits_hang_forever()
    }
    pub fn credits_hang_forever(&mut self) {
        for (i, &c) in [0, 2, 4, 6].iter().enumerate() {
            cel::set_plain(
                self.game,
                i,
                (-96i8).wrapping_add((i * 16) as i8) as u8,
                -72i8 as u8,
                c,
                0x3b,
                2,
            )
        }
    }
    pub fn crystal_cutscene_initialize_polyhedral(&mut self) {
        self.game.set_u8(at::POLY_CONFIG1, 156);
        self.game.set_u8(at::POLY_CONFIG_COLOR_MODE, 1);
        self.game.set_u8(at::POLYHEDRAL_ACTIVE, 1);
        self.game.set_u8(at::INTRO_DID_RUN_STEP, 1);
        self.game.set_u8(at::POLY_BASE_X, 32);
        self.game.set_u8(at::POLY_BASE_Y, 32);
        self.game.set_u8(at::POLY_VAR1, 32);
        self.game.set_u8(at::POLY_WHICH_MODEL, 0);
        self.game.set_u8(at::POLY_A, 16);
        self.game.set_u8(at::BLEND_LAYERS, 0);
        self.game.set_u8(at::VISIBLE_LAYERS, 0x16)
    }
}

const fn dmd(x: i8, y: i8, tile: u16, ext: u8) -> DrawMultipleData {
    DrawMultipleData { x, y, tile, ext }
}

const DMD_OFFSETS: [usize; 33] = [
    0, 12, 18, 34, 46, 54, 64, 67, 77, 78, 82, 86, 92, 113, 129, 135, 141, 144, 146, 148, 156, 162,
    168, 174, 180, 184, 188, 200, 206, 214, 217, 218, 219,
];
const DMD: [DrawMultipleData; 219] = [
    dmd(0, -8, 0x072a, 2),
    dmd(0, -8, 0x072a, 2),
    dmd(0, 0, 0x4fca, 2),
    dmd(0, -8, 0x072a, 2),
    dmd(0, -8, 0x072a, 2),
    dmd(0, 0, 0x0fca, 2),
    dmd(-2, 0, 0x0f77, 0),
    dmd(0, -8, 0x072a, 2),
    dmd(0, 0, 0x4fca, 2),
    dmd(-3, 0, 0x0f66, 0),
    dmd(0, -8, 0x072a, 2),
    dmd(0, 0, 0x4fca, 2),
    dmd(14, -7, 0x0d48, 2),
    dmd(0, -6, 0x0944, 2),
    dmd(0, 0, 0x094e, 2),
    dmd(13, -14, 0x0d48, 2),
    dmd(0, -8, 0x0944, 2),
    dmd(0, 0, 0x0946, 2),
    dmd(-2, -16, 0x3d78, 0),
    dmd(0, -24, 0x3d24, 2),
    dmd(0, -16, 0x3dc2, 2),
    dmd(61, -16, 0x3777, 0),
    dmd(64, -24, 0x37c4, 2),
    dmd(64, -16, 0x77ca, 2),
    dmd(0, -6, 0x326c, 2),
    dmd(64, -6, 0x326c, 2),
    dmd(-2, -16, 0x3d68, 0),
    dmd(0, -24, 0x3d24, 2),
    dmd(0, -16, 0x3dc2, 2),
    dmd(61, -16, 0x3766, 0),
    dmd(64, -24, 0x37c4, 2),
    dmd(64, -16, 0x77ca, 2),
    dmd(0, -6, 0x326c, 2),
    dmd(64, -6, 0x326c, 2),
    dmd(0, 0, 0x0022, 2),
    dmd(48, 0, 0x0064, 2),
    dmd(0, 10, 0x016c, 2),
    dmd(48, 10, 0x016c, 2),
    dmd(0, 0, 0x0064, 2),
    dmd(48, 0, 0x0022, 2),
    dmd(0, 10, 0x016c, 2),
    dmd(48, 10, 0x016c, 2),
    dmd(0, 0, 0x0064, 2),
    dmd(48, 0, 0x0064, 2),
    dmd(0, 10, 0x016c, 2),
    dmd(48, 10, 0x016c, 2),
    dmd(10, 8, 0x8a32, 0),
    dmd(10, 16, 0x8a22, 0),
    dmd(0, -10, 0x0800, 2),
    dmd(0, 0, 0x082c, 2),
    dmd(10, -14, 0x0a22, 0),
    dmd(10, -6, 0x0a32, 0),
    dmd(0, -10, 0x082a, 2),
    dmd(0, 0, 0x0828, 2),
    dmd(10, 16, 0x8a05, 0),
    dmd(10, 8, 0x8a15, 0),
    dmd(-4, 2, 0x0a07, 2),
    dmd(0, -7, 0x0e00, 2),
    dmd(0, 1, 0x0e02, 2),
    dmd(10, -20, 0x0a05, 0),
    dmd(10, -12, 0x0a15, 0),
    dmd(-7, 1, 0x4a07, 2),
    dmd(0, -7, 0x0e00, 2),
    dmd(0, 1, 0x0e02, 2),
    dmd(-6, -2, 0x0706, 2),
    dmd(0, -9, 0x090e, 2),
    dmd(0, -1, 0x0908, 2),
    dmd(0, -10, 0x082a, 2),
    dmd(0, 0, 0x0828, 2),
    dmd(10, 16, 0x8a05, 0),
    dmd(10, 8, 0x8a15, 0),
    dmd(-4, 2, 0x0a07, 2),
    dmd(0, -7, 0x0e00, 2),
    dmd(0, 1, 0x0e02, 2),
    dmd(10, -20, 0x0a05, 0),
    dmd(10, -12, 0x0a15, 0),
    dmd(-7, 1, 0x4a07, 2),
    dmd(0, -19, 0x39af, 0),
    dmd(-16, -24, 0x3704, 2),
    dmd(-16, -16, 0x3764, 2),
    dmd(-16, -24, 0x3762, 2),
    dmd(-16, -16, 0x3764, 2),
    dmd(0, 0, 0x0c0c, 2),
    dmd(0, 0, 0x0c0a, 2),
    dmd(0, 0, 0x0cc5, 2),
    dmd(0, 0, 0x0ce1, 2),
    dmd(1, 4, 0x002a, 0),
    dmd(1, 12, 0x003a, 0),
    dmd(4, 0, 0x0026, 2),
    dmd(0, 9, 0x0024, 2),
    dmd(8, 9, 0x4024, 2),
    dmd(4, 20, 0x016c, 2),
    dmd(0, -7, 0x0d00, 2),
    dmd(0, -7, 0x0d00, 2),
    dmd(0, 0, 0x0d06, 2),
    dmd(0, -7, 0x0d00, 2),
    dmd(0, -7, 0x0d00, 2),
    dmd(0, 0, 0x4d06, 2),
    dmd(0, -8, 0x0d00, 2),
    dmd(0, -8, 0x0d00, 2),
    dmd(0, 0, 0x0d20, 2),
    dmd(0, -8, 0x0d02, 2),
    dmd(0, -8, 0x0d02, 2),
    dmd(0, 0, 0x0d2c, 2),
    dmd(-3, 0, 0x0d2f, 0),
    dmd(0, -7, 0x0d02, 2),
    dmd(0, 0, 0x0d2c, 2),
    dmd(-5, 2, 0x0d2f, 0),
    dmd(0, -8, 0x0d02, 2),
    dmd(0, 0, 0x0d2c, 2),
    dmd(-5, 2, 0x0d3f, 0),
    dmd(0, -8, 0x0d02, 2),
    dmd(0, 0, 0x0d2c, 2),
    dmd(0, -7, 0x0e00, 2),
    dmd(0, 1, 0x4e02, 2),
    dmd(0, -8, 0x0e00, 2),
    dmd(0, 1, 0x0e02, 2),
    dmd(0, -9, 0x0e00, 2),
    dmd(0, 1, 0x0e02, 2),
    dmd(0, -7, 0x0e00, 2),
    dmd(0, 1, 0x0e02, 2),
    dmd(0, -7, 0x0e00, 2),
    dmd(0, 1, 0x4e02, 2),
    dmd(0, -8, 0x0e00, 2),
    dmd(0, 1, 0x4e02, 2),
    dmd(0, -9, 0x0e00, 2),
    dmd(0, 1, 0x4e02, 2),
    dmd(0, -7, 0x0e00, 2),
    dmd(0, 1, 0x4e02, 2),
    dmd(0, 0, 0, 0),
    dmd(0, 0, 0x34c7, 0),
    dmd(0, 0, 0x3480, 0),
    dmd(0, 0, 0x34b6, 0),
    dmd(0, 0, 0x34b7, 0),
    dmd(0, 0, 0x34a6, 0),
    dmd(-3, 17, 0x002b, 0),
    dmd(-3, 25, 0x003b, 0),
    dmd(0, 0, 0x000e, 2),
    dmd(16, 0, 0x400e, 2),
    dmd(0, 16, 0x002e, 2),
    dmd(16, 16, 0x402e, 2),
    dmd(8, 5, 0x0a04, 2),
    dmd(0, 16, 0x0806, 2),
    dmd(16, 16, 0x4806, 2),
    dmd(0, 0, 0x0000, 2),
    dmd(0, 11, 0x0002, 2),
    dmd(0, 0, 0x000e, 2),
    dmd(0, 64, 0x006c, 2),
    dmd(0, 0, 0x0882, 2),
    dmd(0, 7, 0x0a4e, 2),
    dmd(0, 0, 0x4880, 2),
    dmd(0, 7, 0x0a4e, 2),
    dmd(0, 0, 0x0882, 2),
    dmd(0, 7, 0x0a4e, 2),
    dmd(0, 0, 0x0880, 2),
    dmd(0, 7, 0x0a4e, 2),
    dmd(-4, 1, 0x0c68, 0),
    dmd(0, -8, 0x0c40, 2),
    dmd(0, 1, 0x0c42, 2),
    dmd(-4, 1, 0x0c78, 0),
    dmd(0, -8, 0x0c40, 2),
    dmd(0, 1, 0x0c42, 2),
    dmd(8, 5, 0x0679, 0),
    dmd(0, -10, 0x088e, 2),
    dmd(0, 0, 0x066e, 2),
    dmd(0, -10, 0x088e, 2),
    dmd(0, -10, 0x088e, 2),
    dmd(0, 0, 0x066e, 2),
    dmd(11, -3, 0x0869, 0),
    dmd(0, -12, 0x0804, 2),
    dmd(0, 0, 0x0860, 2),
    dmd(10, -3, 0x0867, 0),
    dmd(0, -12, 0x0804, 2),
    dmd(0, 0, 0x0860, 2),
    dmd(-2, 1, 0x0868, 0),
    dmd(0, -8, 0x08c0, 2),
    dmd(0, 0, 0x08c2, 2),
    dmd(-3, 1, 0x0878, 0),
    dmd(0, -8, 0x08c0, 2),
    dmd(0, 0, 0x08c2, 2),
    dmd(0, -10, 0x084c, 2),
    dmd(0, 0, 0x0a6c, 2),
    dmd(0, -9, 0x084c, 2),
    dmd(0, 0, 0x0aa8, 2),
    dmd(0, -7, 0x084a, 2),
    dmd(0, 0, 0x0c6a, 2),
    dmd(0, -7, 0x084a, 2),
    dmd(0, 0, 0x0ca6, 2),
    dmd(-18, -24, 0x39a4, 2),
    dmd(-16, -16, 0x39a8, 2),
    dmd(-18, -24, 0x39a4, 2),
    dmd(-18, -24, 0x39a4, 2),
    dmd(-16, -16, 0x39a6, 2),
    dmd(-18, -24, 0x39a4, 2),
    dmd(-6, -17, 0x392d, 0),
    dmd(-16, -24, 0x39a0, 2),
    dmd(-16, -16, 0x39aa, 2),
    dmd(-5, -17, 0x392c, 0),
    dmd(-16, -24, 0x39a0, 2),
    dmd(-16, -16, 0x39aa, 2),
    dmd(0, -4, 0x30aa, 2),
    dmd(0, -4, 0x30aa, 2),
    dmd(-4, -8, 0x3090, 0),
    dmd(12, -8, 0x7090, 0),
    dmd(-6, -10, 0x3091, 0),
    dmd(14, -10, 0x7091, 0),
    dmd(0, 0, 0x0722, 2),
    dmd(0, -8, 0x09c2, 2),
    dmd(0, 0, 0x4722, 2),
    dmd(0, -8, 0x09c2, 2),
    dmd(0, -9, 0x09c4, 2),
    dmd(0, 0, 0x0722, 2),
    dmd(0, -9, 0x0924, 2),
    dmd(0, 0, 0x0722, 2),
    dmd(-16, -12, 0x3f08, 2),
    dmd(0, -12, 0x3f20, 2),
    dmd(16, -12, 0x3f20, 2),
    dmd(0, 0, 0x0086, 2),
    dmd(0, 0, 0x8060, 2),
];

fn draw_multiple_data(set: u8, count: u8, frame: u8) -> &'static [DrawMultipleData] {
    let set = set as usize;
    let start = DMD_OFFSETS[set] + count as usize * frame as usize;
    &DMD[start..start + count as usize]
}

// Only where arithmetic is checked: without that, the frozen code cannot tell
// that a random picture position is before the picture list, and writes to a
// place that means nothing.
#[cfg(all(test, debug_assertions))]
mod frozen;
#[cfg(all(test, debug_assertions))]
mod frozen_tests;

#[cfg(test)]
mod tests {
    use super::*;

    struct Rt;
    impl EndingRuntime for Rt {}
    #[test]
    fn typed_overworld_scene_calls_preserve_order_and_immediate_ram_effects() {
        struct Spy(Vec<(EndingCall, u8)>);
        impl EndingRuntime for Spy {
            fn call(&mut self, call: EndingCall, game: &mut Game<'_>) {
                self.0.push((call, game.get_u8(at::BLEND_CONTROL)));
                if matches!(
                    call,
                    EndingCall::LoadOverworldFromDungeon | EndingCall::OverworldEnterSpecialArea
                ) {
                    // Later palette routing must observe the area loaded by
                    // this call in the same scene, before it advances.
                    game.set_u8(at::OVERWORLD_SCREEN_INDEX, 128);
                }
            }
        }
        for (submodule, load) in [
            (0, EndingCall::LoadOverworldFromDungeon),
            (12, EndingCall::OverworldEnterSpecialArea),
            (30, EndingCall::OverworldEnterSpecialArea),
        ] {
            let mut bytes = crate::new_memory();
            let mut game = Game::new(&mut bytes);
            game.set_u8(at::SUBMODULE_INDEX, submodule);
            let mut spy = Spy(Vec::new());
            Ending {
                game: &mut game,
                runtime: &mut spy,
            }
            .credits_load_scene_overworld_prep_gfx();
            let mut expected = vec![
                (EndingCall::EnableForceBlank, 0),
                (EndingCall::EraseTileMapsNormal, 0),
                (load, 0x82),
                (EndingCall::InitializeTilesets, 0x82),
                (EndingCall::OverworldLoadScreensPaletteSet, 0x82),
                (EndingCall::PaletteLoadHud, 0x82),
            ];
            if submodule == 0 {
                expected.push((EndingCall::TransferFontToCanvas, 0x82));
            }
            expected.extend([
                (EndingCall::OverworldLoadPalettesInner, 0x82),
                (EndingCall::OverworldSetFixedColAndScroll, 0x82),
                (EndingCall::PaletteSetOwBgColor, 0x82),
            ]);
            assert_eq!(spy.0, expected);
            assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
        }
    }

    #[test]
    fn credits_dungeon_scene_sets_which_entrance_word() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBMODULE_INDEX, 2);
        game.set_u16(at::LINK_TRANSFER_VAR2 + 0x2, 0x1234);
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_load_scene_dungeon();
        assert_eq!(game.get_u16(at::WHICH_ENTRANCE), ENDING_TAB1[1]);
        assert_eq!(game.get_u16(at::LINK_TRANSFER_VAR2 + 0x2), 0x1234);
    }
    #[test]
    fn credits_dungeon_sprites_leave_room_origin_scratch() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBMODULE_INDEX, 2);
        game.set_u16(at::DUNGEON_ROOM_INDEX2, 0x12);
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_prep_and_load_sprites();
        assert_eq!(game.get_u8(at::ROOM_ORIGIN_X_HIGH), 4);
        assert_eq!(game.get_u8(at::ROOM_ORIGIN_Y_HIGH), 2);
    }
    #[test]
    fn credits_preexisting_sprite_sets_current_object_index() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_sprite_draw_preexisting_sprite_draw(1, 16);
        assert_eq!(game.get_u8(at::CUR_OBJECT_INDEX), 1);
    }
    #[test]
    fn credits_birds_request_canvas_transfer_at_flag_travel_bird() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBMODULE_INDEX, 5);
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_draw_scene_sprites();
        assert_eq!(game.get_u8(at::FLAG_TRAVEL_BIRD), 0x20);
        assert_eq!(game.get_u8(at::ANCILLA_FLOOR2), 0);
    }
    #[test]
    fn credits_blacksmith_scene_sets_link_transfer_controls() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBMODULE_INDEX, 11);
        game.set_u8(at::LINK_TRANSFER_VAR3, 3);
        game.set_u8(at::LINK_TRANSFER_VAR4, 2);
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_draw_scene_sprites();
        assert_eq!(game.get_u8(at::LINK_TRANSFER_VAR3), 0);
        assert_eq!(game.get_u8(at::LINK_TRANSFER_VAR4), 0);
    }
    #[test]
    fn credits_overworld_overlay_clears_ambient_sound() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBMODULE_INDEX, 12);
        game.set_u8(at::SOUND_EFFECT_AMBIENT, 0x15);
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_load_scene_overworld_overlay();
        assert_eq!(game.get_u8(at::SOUND_EFFECT_AMBIENT), 0);
    }
    #[test]
    fn credits_scene_six_updates_current_object_for_each_sprite() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBMODULE_INDEX, 13);
        game.set_u8(at::CUR_OBJECT_INDEX, 4);
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_draw_scene_sprites();
        assert_eq!(game.get_u8(at::CUR_OBJECT_INDEX), 0);
    }
    #[test]
    fn credits_scene_seven_allocates_and_prepares_both_sprites() {
        struct Spy(Vec<(u8, usize)>);
        impl EndingRuntime for Spy {
            fn cel_allocate_region_a(&mut self, _: &mut Game<'_>, bytes: u8) {
                self.0.push((0, usize::from(bytes)));
            }
            fn sprite_get_16_bit_coords(&mut self, _: &mut Game<'_>, k: usize) {
                self.0.push((1, k));
            }
            fn sprite_active_main(&mut self, _: &mut Game<'_>, k: usize) {
                self.0.push((2, k));
            }
        }
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        game.set_u8(at::SUBMODULE_INDEX, 15);
        let mut spy = Spy(Vec::new());
        Ending {
            game: &mut game,
            runtime: &mut spy,
        }
        .credits_draw_scene_sprites();
        assert_eq!(spy.0, [(0, 12), (1, 1), (2, 1), (0, 24), (1, 0), (2, 0)]);
    }
    #[test]
    fn credits_scene_twelve_sets_sixth_sprite_shadow_flags() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBMODULE_INDEX, 25);
        Ending {
            game: &mut game,
            runtime: &mut rt,
        }
        .credits_draw_scene_sprites();
        assert_eq!(game.sprite(5).flags2(), 2);
        assert_eq!(game.sprite(6).flags3(), 0x30);
        assert_eq!(game.sprite(5).cel_flags(), 0x37);
    }
    #[test]
    fn triangle_motion_sign_extends_nibbles() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::INTRO_X_LO, 0);
        game.set_u8(at::INTRO_X_VEL, 0xff);
        {
            let mut e = Ending {
                game: &mut game,
                runtime: &mut rt,
            };
            e.animate_scene_sprite_move_triangle(0)
        }
        assert_eq!(game.get_u8(at::INTRO_X_LO), 0xff);
        assert_eq!(game.get_u8(at::INTRO_X_SUB), 0xf0);
        assert_eq!(game.get_u8(at::INTRO_X_HI), 0xff)
    }
    #[test]
    fn contraction_clamps_at_signed_nibble_limits() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::INTRO_X_LO, 0);
        game.set_u8(at::INTRO_X_VEL, 0x10);
        {
            let mut e = Ending {
                game: &mut game,
                runtime: &mut rt,
            };
            e.animate_triforce_room_triangle_handle_contracting(0)
        }
        assert_eq!(game.get_u8(at::INTRO_X_VEL), 0x10);
        game.set_u8(at::INTRO_X_LO, 0xff);
        game.set_u8(at::INTRO_X_VEL, 0xf0);
        {
            let mut e = Ending {
                game: &mut game,
                runtime: &mut rt,
            };
            e.animate_triforce_room_triangle_handle_contracting(0)
        }
        assert_eq!(game.get_u8(at::INTRO_X_VEL), 0xf0)
    }
    #[test]
    fn poly_thread_init_matches_memory_image() {
        let mut b = crate::filled_memory(0xaa);
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        {
            let mut e = Ending {
                game: &mut game,
                runtime: &mut rt,
            };
            e.polyhedral_initialize_thread()
        }
        assert_eq!(game.get_u16(at::POLYHEDRAL_RESUME_POINT), 0x1f31);
        assert_eq!(
            game.bytes_at(at::POLYHEDRAL_CHANGED + 0x26, 13),
            &[9, 0, 0x1f, 0, 0, 0, 0, 0, 0, 0x30, 0x1d, 0xf8, 9]
        );
        assert!(
            game.bytes_at(at::INTRO_DID_RUN_STEP, 10)
                .iter()
                .all(|&x| x == 0)
        )
    }
    #[test]
    fn fade_uses_wrapping_countdown() {
        let mut b = crate::new_memory();
        let mut game = Game::new(&mut b);
        let mut rt = Rt;
        game.set_u8(at::SUBSUBMODULE_INDEX, 1);
        game.set_u8(at::TINT_RED, 0x3f);
        {
            let mut e = Ending {
                game: &mut game,
                runtime: &mut rt,
            };
            e.credits_fade_out_fixed_col()
        }
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 16);
        assert_eq!(game.get_u8(at::TINT_RED), 0x3e)
    }
    #[test]
    fn all_credit_draw_tables_have_exact_c_lengths() {
        let expected = [
            12, 6, 16, 12, 8, 10, 3, 10, 1, 4, 4, 6, 21, 16, 6, 6, 3, 2, 2, 8, 6, 6, 6, 6, 4, 4,
            12, 6, 8, 3, 1, 1,
        ];
        for (i, &len) in expected.iter().enumerate() {
            assert_eq!(DMD_OFFSETS[i + 1] - DMD_OFFSETS[i], len, "table {i}");
        }
        assert_eq!(DMD.len(), 219);
        assert_eq!(DMD[0], dmd(0, -8, 0x072a, 2));
        assert_eq!(DMD[218], dmd(0, 0, 0x8060, 2));
    }
    #[test]
    fn draw_table_frame_selection_matches_pointer_arithmetic() {
        assert_eq!(draw_multiple_data(1, 3, 1), &DMD[15..18]);
        assert_eq!(draw_multiple_data(31, 1, 0), &DMD[218..219]);
    }
}
