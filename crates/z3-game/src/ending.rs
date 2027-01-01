//! Opening, Triforce-room, ending, and credits state machines.
//!
//! This is a mechanical port of `c/src/ending.c`.  Fields overlap as in the
//! original, and every arithmetic operation that was byte/word sized in C is explicitly wrapping here.

mod credits;
mod scenes;
mod title;
mod triangles;

use crate::fields::{self as at, Field};
use crate::scene_data::{DeathList, Title, TitleSword};
use crate::screen::{Layer, LayerMap};
use crate::{cel, game::Game, sprite_state::SpriteField};
use z3_engine::state::numbers::Amount;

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
    fn title(&self) -> Title {
        self.game.shared()
    }
    fn change_title<V>(&mut self, change: impl FnOnce(&mut Title) -> V) -> V {
        self.game.change(change)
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
        (((self.game.buttons().pressed_more & 0xc0) | self.game.buttons().pressed) & 0xd0) != 0
    }
    fn external(&mut self, call: EndingCall) {
        self.runtime.call(call, self.game);
    }

    pub fn module18_ganon_emerges(&mut self) {
        let saved = [
            self.game.camera().back_x,
            self.game.camera().back_y,
            self.game.camera().front_x,
            self.game.camera().front_y,
        ];
        let xo = self.game.camera().shake_x;
        let yo = self.game.camera().shake_y;
        self.game.camera_mut().back_x = saved[0].wrapping_add(xo);
        self.game.camera_mut().shown_back_x = self.game.camera().back_x;
        self.game.camera_mut().back_y = saved[1].wrapping_add(yo);
        self.game.camera_mut().shown_back_y = self.game.camera().back_y;
        self.game.camera_mut().front_x = saved[2].wrapping_add(xo);
        self.game.camera_mut().shown_front_x = self.game.camera().front_x;
        self.game.camera_mut().front_y = saved[3].wrapping_add(yo);
        self.game.camera_mut().shown_front_y = self.game.camera().front_y;
        self.external(EndingCall::SpriteMain);
        for (a, v) in [
            (at::BACK_SCROLL_X, saved[0]),
            (at::BACK_SCROLL_Y, saved[1]),
            (at::FRONT_SCROLL_X, saved[2]),
            (at::FRONT_SCROLL_Y, saved[3]),
        ] {
            self.game.set_u16(a, v)
        }
        match self.game.area().load_step {
            0 => {
                self.external(EndingCall::DungeonHandleLayerEffect);
                self.external(EndingCall::CallForDuckIndoors);
                self.external(EndingCall::SaveDungeonKeys);
                at::count(&mut self.game.area_mut().load_step);
                self.game.hero_mut().is_held = self.game.hero().is_held.wrapping_add(1);
            }
            1 => {
                self.external(EndingCall::DungeonHandleLayerEffect);
                if self.game.scene().step == 10 {
                    self.game.area_mut().number = 91;
                    self.game.scene_mut().indoors = 0;
                    self.game.scene_mut().module = 24;
                    self.game.scene_mut().step = 0;
                    self.game.area_mut().load_step = 2
                }
            }
            2 => {
                self.external(EndingCall::DungeonHandleLayerEffect);
                if at::count_down(&mut self.game.display_mut().brightness) == 0 {
                    self.external(EndingCall::EnableForceBlank);
                    at::count(&mut self.game.area_mut().load_step);
                    self.external(EndingCall::HudRebuildIndoor);
                    self.game.hero_mut().step_x = 0;
                    self.game.hero_mut().step_y = 0
                }
            }
            3 => {
                self.game.maps_mut().mark_step[0] = 8;
                self.game.maps_mut().mark_step[0x1] = 0;
                self.external(EndingCall::FluteMenuLoadSelectedScreen);
                self.external(EndingCall::LoadOwMusicIfNeeded);
                self.game.sounds_mut().song = 9;
            }
            4 => {
                self.external(EndingCall::OverworldLoadOverlayAndMap);
                self.game.scene_mut().substep = 0
            }
            5 => {
                if at::count(&mut self.game.display_mut().brightness) == 15 {
                    self.game.room_mut().progress = 0;
                    self.game.cast_mut().are_paused = 0;
                    self.external(EndingCall::SpriteSpawnBatCrashCutscene);
                    self.game.hero_mut().facing = 2;
                    self.game.scene_mut().interrupted = 9;
                    self.game.scene_mut().indoors = 0;
                    at::count(&mut self.game.area_mut().load_step);
                    self.game.scene_mut().substep = 128;
                    at::put_low(255, &mut self.game.room_mut().dungeon)
                }
            }
            7 => {
                if at::count_down(&mut self.game.scene_mut().substep) == 0 {
                    at::count(&mut self.game.area_mut().load_step);
                }
            }
            8 => self.external(EndingCall::BirdTravelFinishDoit),
            _ => {}
        }
        self.external(EndingCall::LinkCelMain);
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
mod tests;
