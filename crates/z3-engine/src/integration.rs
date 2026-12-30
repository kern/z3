//! Composition of the translated game modules.
//!
//! The individual translation units deliberately expose their cross-unit calls
//! as traits.  This module owns the original `kMainRouting` ordering and gives
//! the host one concrete place to connect those units without duplicating (or
//! subtly reordering) the C dispatch table.

use crate::fields as at;
use std::cell::RefCell;

use crate::scenes::QuestScenes;
use crate::screen::{Layer, LayerMap, LineEffect, Screen};
use crate::sound::{SoundOutput, Soundtrack};
use crate::{
    assets::RuntimeAssets,
    dungeon::{Dungeon, DungeonHooks},
    game::Game,
    messaging::{Messaging, MessagingAssets, MessagingRuntime},
    misc::{self, MiscHooks},
    overworld,
};
use z3_core::SAVE_FILE_SIZE;

/// The entries of C's `kMainRouting` that the engine runs, with their original
/// numbers. A quest runs the others.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum MainModule {
    LoadFile = 0x05,
    PreDungeon = 0x06,
    Dungeon = 0x07,
    OverworldLoad = 0x08,
    Overworld = 0x09,
    SpecialOverworldLoad = 0x0a,
    SpecialOverworld = 0x0b,
    Unknown0 = 0x0c,
    Unknown1 = 0x0d,
    Interface = 0x0e,
    SpotlightClose = 0x0f,
    SpotlightOpen = 0x10,
    DungeonFallingEntrance = 0x11,
    GameOver = 0x12,
    BossVictoryFirstPrize = 0x13,
    BossVictorySecondPrize = 0x16,
    SaveAndQuit = 0x17,
    SpawnSelect = 0x1b,
}

impl MainModule {
    #[must_use]
    pub const fn from_index(index: u8) -> Option<Self> {
        Some(match index {
            0x05 => Self::LoadFile,
            0x06 => Self::PreDungeon,
            0x07 => Self::Dungeon,
            0x08 => Self::OverworldLoad,
            0x09 => Self::Overworld,
            0x0a => Self::SpecialOverworldLoad,
            0x0b => Self::SpecialOverworld,
            0x0c => Self::Unknown0,
            0x0d => Self::Unknown1,
            0x0e => Self::Interface,
            0x0f => Self::SpotlightClose,
            0x10 => Self::SpotlightOpen,
            0x11 => Self::DungeonFallingEntrance,
            0x12 => Self::GameOver,
            0x13 => Self::BossVictoryFirstPrize,
            0x16 => Self::BossVictorySecondPrize,
            0x17 => Self::SaveAndQuit,
            0x1b => Self::SpawnSelect,
            _ => return None,
        })
    }
}

/// Cross-unit module entries which cannot be called by `misc.rs` itself.
///
/// The five main-module implementations that live in `misc.c` are invoked
/// directly by [`module_main_routing`]. Implementations of this trait should
/// use the typed adapters below for the already translated state machines.
pub trait MainModuleRuntime: MiscHooks {
    fn run_quest_module(&mut self, game: &mut Game<'_>, module: u8);
    fn module06_pre_dungeon(&mut self, game: &mut Game<'_>);
    fn module07_dungeon(&mut self, game: &mut Game<'_>);
    fn module08_overworld_load(&mut self, game: &mut Game<'_>);
    fn module09_overworld(&mut self, game: &mut Game<'_>);
    fn module0a_special_overworld_load(&mut self, game: &mut Game<'_>);
    fn module0b_special_overworld(&mut self, game: &mut Game<'_>);
    fn module0e_interface(&mut self, game: &mut Game<'_>);
    fn module0f_spotlight_close(&mut self, game: &mut Game<'_>);
    fn module10_spotlight_open(&mut self, game: &mut Game<'_>);
    fn module11_dungeon_falling_entrance(&mut self, game: &mut Game<'_>);
    fn module12_game_over(&mut self, game: &mut Game<'_>);
    fn module1b_spawn_select(&mut self, game: &mut Game<'_>);
}

/// Cross-unit operations used by the two spotlight main modules.
pub trait SpotlightServices {
    fn prep_exit_with_spotlight(&mut self, game: &mut Game<'_>);
    fn configure_spotlight_table(&mut self, game: &mut Game<'_>);
    fn open_spotlight_next(&mut self, game: &mut Game<'_>);
    fn spotlight_open(&mut self, game: &mut Game<'_>);
    fn link_handle_velocity(&mut self, game: &mut Game<'_>);
    fn link_handle_moving_animation_full_long_entry(&mut self, game: &mut Game<'_>);
}

pub trait UnifiedGameplayServices:
    crate::sprite::SpriteHooks
    + crate::ancilla::AncillaRuntime
    + crate::hud::HudRuntime
    + crate::player_cel::PlayerCelHooks
{
    fn run_sprite_main(&mut self, game: &mut Game<'_>)
    where
        Self: Sized,
    {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_main();
    }

    fn run_ancilla_main(&mut self, game: &mut Game<'_>)
    where
        Self: Sized,
    {
        crate::ancilla::Ancilla {
            game,
            runtime: self,
        }
        .main();
    }

    fn run_overlord_main(&mut self, game: &mut Game<'_>)
    where
        Self: Sized,
    {
        self.overlord_main(game);
    }

    fn run_hud_module(&mut self, game: &mut Game<'_>)
    where
        Self: Sized,
    {
        crate::hud::Hud {
            game,
            runtime: self,
        }
        .run_module();
    }

    fn run_link_cel_main(&mut self, game: &mut Game<'_>)
    where
        Self: Sized,
    {
        crate::player_cel::main(game, self);
    }
}

impl<T> UnifiedGameplayServices for T where
    T: crate::sprite::SpriteHooks
        + crate::ancilla::AncillaRuntime
        + crate::hud::HudRuntime
        + crate::player_cel::PlayerCelHooks
{
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PreOverworldSubmodule {
    LoadProperties,
    LoadOverlays,
    LoadAndAdvance,
}

impl PreOverworldSubmodule {
    const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::LoadProperties),
            1 => Some(Self::LoadOverlays),
            2 => Some(Self::LoadAndAdvance),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OverworldSubmodule {
    PlayerControl,
    LoadAuxGfx,
    FinishTransitionGfx,
    LoadNewMapAndGfx,
    LoadNewSprites,
    StartScrollTransition,
    RunScrollTransition,
    EaseOffScrollTransition,
    FinalizeEntry,
    OpenBigDoorFromExit,
    WalkFromExitFacingDown,
    WalkFromExitFacingUp,
    OpenBigDoor,
    StartMosaicTransition,
    PreOverworldLoadOverlays,
    FadeBackInFromMosaic,
    EnterSpecialArea,
    LoadSpecialAreaAndAdvance,
    MosaicTransition,
    Assertion1d,
    Assertion1e,
    SpecialExit,
    LoadOverlays2,
    LoadAmbientOverlayFalse,
    Brighten,
    MirrorWarp,
    LoadOverlays,
    LoadAndBuildScreen,
    RecoverFromDrowning,
    /// States 43, 45 and 47 belong to the quest.
    SceneA,
    SceneB,
    Whirlpool,
    SceneC,
}

impl OverworldSubmodule {
    const fn from_index(index: u8) -> Option<Self> {
        use OverworldSubmodule as O;
        Some(match index {
            0 => O::PlayerControl,
            1 | 15 | 26 | 38 => O::LoadAuxGfx,
            2 | 16 | 27 | 39 => O::FinishTransitionGfx,
            3 | 17 => O::LoadNewMapAndGfx,
            4 | 18 => O::LoadNewSprites,
            5 | 19 => O::StartScrollTransition,
            6 | 20 => O::RunScrollTransition,
            7 | 21 => O::EaseOffScrollTransition,
            8 => O::FinalizeEntry,
            9 => O::OpenBigDoorFromExit,
            10 => O::WalkFromExitFacingDown,
            11 => O::WalkFromExitFacingUp,
            12 => O::OpenBigDoor,
            13 | 23 | 36 => O::StartMosaicTransition,
            14 => O::PreOverworldLoadOverlays,
            22 | 41 => O::FadeBackInFromMosaic,
            24 => O::EnterSpecialArea,
            25 => O::LoadSpecialAreaAndAdvance,
            28 => O::MosaicTransition,
            29 => O::Assertion1d,
            30 => O::Assertion1e,
            31 => O::SpecialExit,
            32 => O::LoadOverlays2,
            33 => O::LoadAmbientOverlayFalse,
            34 => O::Brighten,
            35 | 44 => O::MirrorWarp,
            37 => O::LoadOverlays,
            40 => O::LoadAndBuildScreen,
            42 => O::RecoverFromDrowning,
            43 => O::SceneA,
            45 => O::SceneB,
            46 => O::Whirlpool,
            47 => O::SceneC,
            _ => return None,
        })
    }
}

/// Operations surrounding the already-translated overworld top-level loops.
/// The two dispatch methods are the remaining seam for the 48-entry overworld
/// and three-entry pre-overworld submodule tables.
pub trait OverworldServices: SpotlightServices {
    fn overworld_call(&mut self, game: &mut Game<'_>, call: OverworldCall);
    fn is_playing_music_track(&mut self, track: u8) -> bool;
    fn setup_mirror_line_effect(&mut self, effect: LineEffect);
}

pub enum OverworldCall {
    LoadTransitionAuxGfx,
    PrepareTransitionAuxGfx,
    LoadEventOverlay,
    TriggerMapLoadStripe(overworld::MapStripeAxis, u8),
    LoadNewSpriteGfxSet,
    ReloadOverworldSprites,
    ReloadOverworldSpritesJustLoad,
    HandleMovingAnimation,
    IncrementalCanvasUpload,
    InitializeSpriteSlots,
    DisableFollower,
    ResetTransitionPropsAndInterface,
    ApplyPaletteFilterBounce,
    DecodeAnimatedSpriteTile(u8),
    LoadPalettes(u8, u8),
    ApplySpecialOverworldPalette,
    ResetSwimmingState,
    DrawQuadrantsAndOverlays,
    InitializeWhiteFilter,
    RunAnimationSubmodules,
    ResetRasterAndIris,
    ReloadPreviouslyLoadedSheets,
    CacheQuadrantVisits,
    ResetLinkState,
    InitializeFollower,
    PaletteFilterBlindingWhite,
    PaletteFilterWhirlpoolBlue,
    PaletteFilterIsolateWhirlpoolBlue,
    FindPartnerWhirlpoolExit,
    LoadOverlayAndMap,
    WhirlpoolReloadPalettes,
    WhirlpoolRestoreRedGreen,
    WhirlpoolRestoreBlue,
}

/// Services needed by the translated main-module state machines.
pub trait GameServices:
    FrameResourceHooks
    + MiscHooks
    + crate::load_gfx::LoadGfxHooks
    + DungeonHooks
    + MessagingRuntime
    + OverworldServices
    + UnifiedGameplayServices
    + overworld::PreOverworldHooks
    + overworld::PlayerControlHooks
{
}

impl<T> GameServices for T where
    T: FrameResourceHooks
        + MiscHooks
        + crate::load_gfx::LoadGfxHooks
        + DungeonHooks
        + MessagingRuntime
        + OverworldServices
        + UnifiedGameplayServices
        + overworld::PreOverworldHooks
        + overworld::PlayerControlHooks
{
}

/// Per-frame values read from host-owned devices by translated gameplay code.
pub trait FrameResourceHooks: Sized {
    /// Work a quest queues until the devices can be reached.
    type SceneAction: std::fmt::Debug;

    fn run_scene_module(runner: &mut IntegratedGame<'_, '_, Self>, game: &mut Game<'_>, module: u8);
    fn run_scene_action(
        runner: &mut IntegratedGame<'_, '_, Self>,
        game: &mut Game<'_>,
        action: Self::SceneAction,
    );
    fn run_scene_overworld_submodule(&mut self, _game: &mut Game<'_>, _submodule: u8) {}
    fn end_scene_turn(&mut self, _game: &mut Game<'_>) {}
    fn sync_canvas(&mut self, canvas: &[u16; crate::screen::PICTURE_WORDS]);
    fn set_audio_port0(&mut self, value: u8);
    fn set_soundtrack(&mut self, soundtrack: Soundtrack, music_unk1: u8, area: u8, entrance: u16);
    fn take_mirror_line_effect(&mut self) -> Option<LineEffect>;
    fn take_load_gfx_device_commands(&mut self) -> LoadGfxDeviceCommands;
    fn take_host_actions(&mut self) -> Vec<NativeHostAction<Self::SceneAction>>;
}

#[derive(Debug, Default, Eq, PartialEq)]
pub struct LoadGfxDeviceCommands {
    pub reset_text_pictures: bool,
    pub iris: bool,
    pub canvas_spans: Vec<CanvasWriteSpan>,
}

#[derive(Debug, Eq, PartialEq)]
pub struct CanvasWriteSpan {
    pub start: usize,
    pub words: Vec<u16>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeHostAction<A> {
    LineEffect(LineEffect),
    RenderText,
    DeathFunc15(bool),
    RouteMainModule,
    LoadSongBank(u8),
    Scene(A),
    WorldMapLoadLight,
    TransferMode7Characters,
    WorldMapTilt,
}

/// Resource owner shared by native hosts and differential verification.
///
/// Gameplay hook implementations are deliberately attached to this type so
/// the verifier and the interactive host exercise the same composition.
pub struct NativeGameServices<'assets, Q: QuestScenes> {
    pub assets: &'assets RuntimeAssets<'assets>,
    /// The quest's own working values.
    pub scenes: Q,
    pub scratch_canvas: Box<[u16; crate::screen::PICTURE_WORDS]>,
    canvas_snapshot: Box<[u16; crate::screen::PICTURE_WORDS]>,
    pub enhanced_features0: u32,
    pub audio_port0: u8,
    pub pending_mirror_line_effect: Option<LineEffect>,
    pub soundtrack: Soundtrack,
    pub music_unk1: u8,
    pub music_area: u8,
    pub music_entrance: u16,
    pub pending_text_picture_reset: bool,
    pub pending_iris: bool,
    pub pending_host_actions: Vec<NativeHostAction<Q::Action>>,
}

impl<'assets, Q: QuestScenes> NativeGameServices<'assets, Q> {
    #[must_use]
    pub fn new(assets: &'assets RuntimeAssets<'assets>) -> Self {
        Self {
            assets,
            scenes: Q::default(),
            scratch_canvas: Box::new([0; crate::screen::PICTURE_WORDS]),
            canvas_snapshot: Box::new([0; crate::screen::PICTURE_WORDS]),
            enhanced_features0: 0,
            audio_port0: 0,
            pending_mirror_line_effect: None,
            soundtrack: Soundtrack::default(),
            music_unk1: 0,
            music_area: 0,
            music_entrance: 0,
            pending_text_picture_reset: false,
            pending_iris: false,
            pending_host_actions: Vec::new(),
        }
    }

    /// A copy that goes on independently.
    #[must_use]
    pub fn fork(&self) -> Self
    where
        Q: Clone,
        Q::Action: Clone,
    {
        Self {
            assets: self.assets,
            scenes: self.scenes.clone(),
            scratch_canvas: self.scratch_canvas.clone(),
            canvas_snapshot: self.canvas_snapshot.clone(),
            enhanced_features0: self.enhanced_features0,
            audio_port0: self.audio_port0,
            pending_mirror_line_effect: self.pending_mirror_line_effect,
            soundtrack: self.soundtrack,
            music_unk1: self.music_unk1,
            music_area: self.music_area,
            music_entrance: self.music_entrance,
            pending_text_picture_reset: self.pending_text_picture_reset,
            pending_iris: self.pending_iris,
            pending_host_actions: self.pending_host_actions.clone(),
        }
    }
}

impl<Q: QuestScenes> FrameResourceHooks for NativeGameServices<'_, Q> {
    type SceneAction = Q::Action;

    fn run_scene_module(
        runner: &mut IntegratedGame<'_, '_, Self>,
        game: &mut Game<'_>,
        module: u8,
    ) {
        Q::run_module(runner, game, module);
    }
    fn run_scene_action(
        runner: &mut IntegratedGame<'_, '_, Self>,
        game: &mut Game<'_>,
        action: Q::Action,
    ) {
        Q::run_action(runner, game, action);
    }
    fn end_scene_turn(&mut self, game: &mut Game<'_>) {
        Q::end_turn(self, game);
    }

    fn run_scene_overworld_submodule(&mut self, game: &mut Game<'_>, submodule: u8) {
        Q::run_overworld_submodule(self, game, submodule);
    }

    fn sync_canvas(&mut self, canvas: &[u16; crate::screen::PICTURE_WORDS]) {
        self.scratch_canvas.copy_from_slice(canvas);
        self.canvas_snapshot.copy_from_slice(canvas);
    }

    fn set_audio_port0(&mut self, value: u8) {
        self.audio_port0 = value;
    }

    fn take_mirror_line_effect(&mut self) -> Option<LineEffect> {
        self.pending_mirror_line_effect.take()
    }

    fn set_soundtrack(&mut self, soundtrack: Soundtrack, music_unk1: u8, area: u8, entrance: u16) {
        self.soundtrack = soundtrack;
        self.music_unk1 = music_unk1;
        self.music_area = area;
        self.music_entrance = entrance;
    }

    fn take_load_gfx_device_commands(&mut self) -> LoadGfxDeviceCommands {
        let mut canvas_spans = Vec::new();
        let mut index = 0;
        while index < crate::screen::PICTURE_WORDS {
            if self.scratch_canvas[index] == self.canvas_snapshot[index] {
                index += 1;
                continue;
            }
            let start = index;
            while index < crate::screen::PICTURE_WORDS
                && self.scratch_canvas[index] != self.canvas_snapshot[index]
            {
                index += 1;
            }
            canvas_spans.push(CanvasWriteSpan {
                start,
                words: self.scratch_canvas[start..index].to_vec(),
            });
        }
        self.canvas_snapshot
            .copy_from_slice(self.scratch_canvas.as_slice());
        LoadGfxDeviceCommands {
            reset_text_pictures: std::mem::take(&mut self.pending_text_picture_reset),
            iris: std::mem::take(&mut self.pending_iris),
            canvas_spans,
        }
    }

    fn take_host_actions(&mut self) -> Vec<NativeHostAction<Q::Action>> {
        std::mem::take(&mut self.pending_host_actions)
    }
}

/// Concrete owner of the resources shared by the top-level module state
/// machines. This implements [`MainModuleRuntime`], so it can be passed
/// directly to [`module_main_routing`] from the frame loop.
pub struct IntegratedGame<'a, 'assets, S> {
    pub save_file: &'a mut [u8],
    pub screen: &'a mut dyn Screen,
    pub audio: &'a mut dyn SoundOutput,
    pub messaging_assets: &'assets MessagingAssets<'assets>,
    pub overworld_assets: &'assets RuntimeAssets<'assets>,
    pub enhanced_features0: u32,
    pub services: &'a mut S,
}

impl<S: GameServices> MiscHooks for IntegratedGame<'_, '_, S> {
    fn call(&mut self, game: &mut Game<'_>, call: misc::MiscCall) {
        match call {
            misc::MiscCall::LineEffect(effect) => self.screen.set_line_effect(effect),
            misc::MiscCall::RenderText => Messaging {
                game,
                save_file: self.save_file,
                assets: self.messaging_assets,
                runtime: self.services,
            }
            .render_text(),
            misc::MiscCall::DeathFunc15(count_as_death) => Messaging {
                game,
                save_file: self.save_file,
                assets: self.messaging_assets,
                runtime: self.services,
            }
            .death_func15(count_as_death),
            _ => MiscHooks::call(self.services, game, call),
        }
    }

    fn route_main_module(&mut self, game: &mut Game<'_>, _module: u8) {
        module_main_routing(game, self);
    }

    fn load_song_bank(&mut self, _game: &mut Game<'_>, bank: u8) {
        self.audio
            .load_songs(self.overworld_assets.bytes(usize::from(bank)));
    }

    fn predefined_tile_word(&self, word_index: usize) -> u16 {
        self.services.predefined_tile_word(word_index)
    }

    fn refill_magic(&mut self, game: &mut Game<'_>) -> bool {
        self.services.refill_magic(game)
    }

    fn refill_health(&mut self, game: &mut Game<'_>) -> bool {
        self.services.refill_health(game)
    }

    fn add_ancilla(&mut self, game: &mut Game<'_>, kind: u8, arg: u8) -> i32 {
        self.services.add_ancilla(game, kind, arg)
    }

    fn set_ancilla_xy(&mut self, game: &mut Game<'_>, ancilla: usize, x: u16, y: u16) {
        self.services.set_ancilla_xy(game, ancilla, x, y);
    }

    fn sprite_x(&self, game: &Game<'_>, sprite: usize) -> u16 {
        self.services.sprite_x(game, sprite)
    }

    fn dungeon_item_tile_action(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        self.services.dungeon_item_tile_action(game, x, y)
    }

    fn overworld_item_tile_action(&mut self, game: &mut Game<'_>, x: u16, y: u16) -> u8 {
        self.services.overworld_item_tile_action(game, x, y)
    }
}

impl<S: GameServices> MainModuleRuntime for IntegratedGame<'_, '_, S> {
    fn run_quest_module(&mut self, game: &mut Game<'_>, module: u8) {
        S::run_scene_module(self, game, module);
    }
    fn module06_pre_dungeon(&mut self, game: &mut Game<'_>) {
        run_dungeon_module(game, self.services, MainModule::PreDungeon);
    }

    fn module07_dungeon(&mut self, game: &mut Game<'_>) {
        run_dungeon_module(game, self.services, MainModule::Dungeon);
    }

    fn module08_overworld_load(&mut self, game: &mut Game<'_>) {
        run_overworld_load(game, self.overworld_assets, self.services);
    }

    fn module09_overworld(&mut self, game: &mut Game<'_>) {
        run_overworld(game, self.overworld_assets, self.services);
    }

    fn module0a_special_overworld_load(&mut self, game: &mut Game<'_>) {
        run_overworld_load(game, self.overworld_assets, self.services);
    }

    fn module0b_special_overworld(&mut self, game: &mut Game<'_>) {
        run_overworld(game, self.overworld_assets, self.services);
    }

    fn module0e_interface(&mut self, game: &mut Game<'_>) {
        run_messaging_module(
            game,
            self.save_file,
            self.messaging_assets,
            self.services,
            MainModule::Interface,
        );
    }

    fn module0f_spotlight_close(&mut self, game: &mut Game<'_>) {
        run_spotlight_close(game, self.services);
    }

    fn module10_spotlight_open(&mut self, game: &mut Game<'_>) {
        run_spotlight_open(game, self.services);
    }

    fn module11_dungeon_falling_entrance(&mut self, game: &mut Game<'_>) {
        run_dungeon_module(game, self.services, MainModule::DungeonFallingEntrance);
    }

    fn module12_game_over(&mut self, game: &mut Game<'_>) {
        run_messaging_module(
            game,
            self.save_file,
            self.messaging_assets,
            self.services,
            MainModule::GameOver,
        );
    }

    fn module1b_spawn_select(&mut self, game: &mut Game<'_>) {
        run_spawn_select(game, self.services);
    }
}

impl<S: GameServices> IntegratedGame<'_, '_, S> {
    /// Sets up the display, palettes and shared graphics that every room and
    /// screen expects. A quest's first module calls this before loading a game.
    pub fn prepare_session(&mut self, game: &mut Game<'_>) {
        game.set_u8(at::LAYER_MODE, 9);
        game.set_u8(at::MOSAIC, 0);
        for (layer, start) in [
            (Layer::Front, 0x1000),
            (Layer::Back, 0),
            (Layer::Text, 0x6000),
        ] {
            self.screen.set_layer_map(layer, LayerMap::large(start));
        }
        game.set_u8(at::BLEND_MODE, 32);
        for (index, component) in [32, 64, 128].into_iter().enumerate() {
            game.set_u8(at::TINT_RED + index, component);
        }
        let mut graphics = crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.overworld_assets,
            hooks: self.services,
        };
        graphics.erase_tile_maps_normal();
        graphics.overworld_load_all_palettes();
        graphics.load_item_gfx_into_memory_4bpp_buffer();
        graphics.load_default_graphics();
        graphics.initialize_tilesets();
        self.services.sync_canvas(self.screen.pictures());
    }
}

/// Exact replacement for the external routing closure used by
/// `NativeRuntime::run_core_frame`.
pub fn module_main_routing<R: MainModuleRuntime>(game: &mut Game<'_>, runtime: &mut R) {
    let index = game.get_u8(at::MAIN_MODULE_INDEX);
    let Some(module) = MainModule::from_index(index) else {
        runtime.run_quest_module(game, index);
        return;
    };
    match module {
        MainModule::LoadFile => misc::module05_load_file(game, runtime),
        MainModule::PreDungeon => runtime.module06_pre_dungeon(game),
        MainModule::Dungeon => runtime.module07_dungeon(game),
        MainModule::OverworldLoad => runtime.module08_overworld_load(game),
        MainModule::Overworld => runtime.module09_overworld(game),
        MainModule::SpecialOverworldLoad => runtime.module0a_special_overworld_load(game),
        MainModule::SpecialOverworld => runtime.module0b_special_overworld(game),
        MainModule::Unknown0 => panic!("C Module_Unknown0 assertion"),
        MainModule::Unknown1 => panic!("C Module_Unknown1 assertion"),
        MainModule::Interface => runtime.module0e_interface(game),
        MainModule::SpotlightClose => runtime.module0f_spotlight_close(game),
        MainModule::SpotlightOpen => runtime.module10_spotlight_open(game),
        MainModule::DungeonFallingEntrance => runtime.module11_dungeon_falling_entrance(game),
        MainModule::GameOver => runtime.module12_game_over(game),
        MainModule::BossVictoryFirstPrize => misc::module13_boss_victory_first_prize(game, runtime),
        MainModule::BossVictorySecondPrize => {
            misc::module16_boss_victory_second_prize(game, runtime)
        }
        MainModule::SaveAndQuit => misc::module17_save_and_quit(game, runtime),
        MainModule::SpawnSelect => runtime.module1b_spawn_select(game),
    }
}

/// Invoke a translated dungeon main-module entry using a safe reborrow of the
/// complete memory image.
pub fn run_dungeon_module<H: DungeonHooks>(game: &mut Game<'_>, hooks: &mut H, module: MainModule) {
    let mut dungeon = Dungeon::new(game.bytes_mut(), hooks);
    match module {
        MainModule::PreDungeon => dungeon.module_pre_dungeon(),
        MainModule::Dungeon => dungeon.module07_dungeon(),
        MainModule::DungeonFallingEntrance => dungeon.module11_dungeon_falling_entrance(),
        _ => panic!("{module:?} is not a dungeon module"),
    }
}

/// Invoke the translated interface or game-over state machine.
pub fn run_messaging_module<R: MessagingRuntime>(
    game: &mut Game<'_>,
    save_file: &mut [u8],
    assets: &MessagingAssets<'_>,
    runtime: &mut R,
    module: MainModule,
) {
    let mut messaging = Messaging {
        game,
        save_file,
        assets,
        runtime,
    };
    match module {
        MainModule::Interface => messaging.module0e_interface(),
        MainModule::GameOver => messaging.module_game_over(),
        _ => panic!("{module:?} is not a translated messaging module"),
    }
}

/// `Module1B_SpawnSelect`, retained here until the rest of its translation
/// unit exposes a native method. Its cross-unit calls already have exact
/// `MiscHooks` representations.
pub fn run_spawn_select<H: MiscHooks>(game: &mut Game<'_>, hooks: &mut H) {
    hooks.call(game, misc::MiscCall::RenderText);
    if game.get_u8(at::SUBMODULE_INDEX) != 0 {
        return;
    }
    game.set_u8(at::PENDING_MAP_STRIPES, 0);
    hooks.call(game, misc::MiscCall::EnableForceBlank);
    hooks.call(game, misc::MiscCall::EraseTileMaps);
    let saved_start = game.world_state().starting_point;
    let choice = usize::from(game.get_u8(at::CHOICE_IN_MULTISELECT_BOX));
    game.world_state_mut().starting_point = game.quest().start_points()[choice];
    game.set_u8(at::SUBSUBMODULE_INDEX, 0);
    misc::load_dungeon_room_rebuild_hud(game, hooks);
    game.world_state_mut().starting_point = saved_start;
}

/// Connect `Module0F_SpotlightClose` to its translated overworld entrypoint.
pub fn run_spotlight_close<S: GameServices>(game: &mut Game<'_>, services: &mut S) {
    let services = RefCell::new(services);
    overworld::module0f_spotlight_close(
        game,
        |game| services.borrow_mut().run_sprite_main(game),
        |game| services.borrow_mut().prep_exit_with_spotlight(game),
        |game| {
            let mut borrowed = services.borrow_mut();
            let inner = RefCell::new(&mut **borrowed);
            overworld::spotlight_configure_table_and_control(
                game,
                |game| inner.borrow_mut().configure_spotlight_table(game),
                |game| inner.borrow_mut().open_spotlight_next(game),
            );
        },
        |game| SpotlightServices::link_handle_velocity(&mut **services.borrow_mut(), game),
        |game| {
            SpotlightServices::link_handle_moving_animation_full_long_entry(
                &mut **services.borrow_mut(),
                game,
            );
        },
        |game| services.borrow_mut().run_link_cel_main(game),
    );
}

/// Connect `Module10_SpotlightOpen` to its translated overworld entrypoint.
pub fn run_spotlight_open<S: GameServices>(game: &mut Game<'_>, services: &mut S) {
    let services = RefCell::new(services);
    overworld::module10_spotlight_open(
        game,
        |game| services.borrow_mut().run_sprite_main(game),
        |game| SpotlightServices::spotlight_open(&mut **services.borrow_mut(), game),
        |game| services.borrow_mut().configure_spotlight_table(game),
        |game| services.borrow_mut().open_spotlight_next(game),
        |game| services.borrow_mut().run_link_cel_main(game),
    );
}

/// Connect modules 8 and 10 to the translated pre-overworld dispatcher.
pub fn run_overworld_load<S: GameServices>(
    game: &mut Game<'_>,
    assets: &RuntimeAssets<'_>,
    services: &mut S,
) {
    overworld::module08_overworld_load(game, |game, submodule| {
        let submodule = PreOverworldSubmodule::from_index(submodule)
            .unwrap_or_else(|| panic!("pre-overworld submodule {submodule:#04x} outside C table"));
        match submodule {
            PreOverworldSubmodule::LoadProperties => {
                overworld::pre_overworld_load_properties(game, assets, services);
            }
            PreOverworldSubmodule::LoadOverlays => {
                overworld::pre_overworld_load_overlays(game, |game| {
                    overworld::load_overlays_inner(game, |game| {
                        overworld::load_overworld_overlay(game, assets);
                    });
                });
            }
            PreOverworldSubmodule::LoadAndAdvance => {
                overworld::module08_load_and_advance(game, assets, |game| {
                    services.overworld_call(game, OverworldCall::DrawQuadrantsAndOverlays);
                });
            }
        }
    });
}

/// Connect modules 9 and 11 to the translated overworld frame wrapper. The
/// wrapper preserves its C ordering: submodule, scroll offsets, sprites,
/// restored offsets, Link cel, HUD refill, then rain overlay.
pub fn run_overworld<S: GameServices>(
    game: &mut Game<'_>,
    assets: &RuntimeAssets<'_>,
    services: &mut S,
) {
    crate::land::arrive(game, services);
    let services = RefCell::new(services);
    overworld::module09_overworld(
        game,
        |game| {
            let submodule = game.get_u8(at::SUBMODULE_INDEX);
            let submodule = OverworldSubmodule::from_index(submodule)
                .unwrap_or_else(|| panic!("overworld submodule {submodule:#04x} outside C table"));
            dispatch_overworld_submodule(game, assets, &services, submodule);
        },
        |game| services.borrow_mut().run_sprite_main(game),
        |game| services.borrow_mut().run_link_cel_main(game),
        |game| overworld::PreOverworldHooks::hud_refill_logic(&mut **services.borrow_mut(), game),
    );
}

fn dispatch_overworld_submodule<S: GameServices>(
    game: &mut Game<'_>,
    assets: &RuntimeAssets<'_>,
    services: &RefCell<&mut S>,
    submodule: OverworldSubmodule,
) {
    use OverworldCall as C;
    use OverworldSubmodule as O;
    macro_rules! call {
        ($game:expr, $op:expr) => {
            services.borrow_mut().overworld_call($game, $op)
        };
    }
    match submodule {
        O::PlayerControl => {
            overworld::module09_player_control(game, &mut **services.borrow_mut());
        }
        O::LoadAuxGfx => overworld::module09_load_aux_gfx(
            game,
            |r| call!(r, C::LoadTransitionAuxGfx),
            |r| call!(r, C::PrepareTransitionAuxGfx),
        ),
        O::FinishTransitionGfx => overworld::finish_transition_gfx(game),
        O::LoadNewMapAndGfx => overworld::module09_load_new_map_and_gfx(
            game,
            assets,
            |r| call!(r, C::LoadEventOverlay),
            |r, axis, step| call!(r, C::TriggerMapLoadStripe(axis, step)),
            |r| call!(r, C::LoadNewSpriteGfxSet),
        ),
        O::LoadNewSprites => overworld::module09_load_new_sprites(game, assets, |r| {
            call!(r, C::ReloadOverworldSpritesJustLoad);
        }),
        O::StartScrollTransition => overworld::start_scroll_transition(game, assets),
        O::RunScrollTransition => overworld::run_scroll_transition(
            game,
            assets,
            |r| call!(r, C::HandleMovingAnimation),
            |r| call!(r, C::IncrementalCanvasUpload),
            |r| call!(r, C::InitializeSpriteSlots),
        ),
        O::EaseOffScrollTransition => overworld::ease_off_scroll_transition(game, assets, |r| {
            call!(r, C::DisableFollower);
        }),
        O::FinalizeEntry => overworld::finalize_entry_onto_screen(
            game,
            assets,
            |r| call!(r, C::HandleMovingAnimation),
            overworld::operate_camera_scroll,
        ),
        O::OpenBigDoorFromExit => overworld::open_big_door_from_exit(game, |r| {
            overworld::update_map_32x32_conditional(r, |r| {
                overworld::update_map_32x32(r, assets);
            });
        }),
        O::WalkFromExitFacingDown => overworld::walk_from_exit_facing_down(game, assets, |r| {
            call!(r, C::HandleMovingAnimation);
        }),
        O::WalkFromExitFacingUp => overworld::walk_from_exit_facing_up(game, |r| {
            call!(r, C::HandleMovingAnimation);
        }),
        O::OpenBigDoor => overworld::open_big_door(game, |r| {
            overworld::update_map_32x32_conditional(r, |r| {
                overworld::update_map_32x32(r, assets);
            });
        }),
        O::StartMosaicTransition => overworld::start_mosaic_transition(
            game,
            overworld::conditional_mosaic_control,
            |track| services.borrow_mut().is_playing_music_track(track),
            |r| call!(r, C::ResetTransitionPropsAndInterface),
            |r| call!(r, C::ApplyPaletteFilterBounce),
            |r, tile| call!(r, C::DecodeAnimatedSpriteTile(tile)),
            |r| {
                overworld::load_overworld_from_special_overworld(
                    r,
                    assets,
                    |r, bg, sprites| call!(r, C::LoadPalettes(bg, sprites)),
                    |r| call!(r, C::ApplySpecialOverworldPalette),
                    |r| call!(r, C::ResetSwimmingState),
                    |r| overworld::load_gfx_and_screen_size(r, assets),
                );
            },
        ),
        O::PreOverworldLoadOverlays => overworld::pre_overworld_load_overlays(game, |r| {
            overworld::load_overlays_inner(r, |r| overworld::load_overworld_overlay(r, assets));
        }),
        O::FadeBackInFromMosaic => overworld::fade_back_in_from_mosaic(
            game,
            assets,
            |r, bg, sprites| call!(r, C::LoadPalettes(bg, sprites)),
            |r| call!(r, C::LoadNewSpriteGfxSet),
            |r| call!(r, C::IncrementalCanvasUpload),
            |r| call!(r, C::ApplyPaletteFilterBounce),
            |track| services.borrow_mut().is_playing_music_track(track),
        ),
        O::EnterSpecialArea => overworld::overworld_func18(
            game,
            |r| {
                overworld::enter_special_area(
                    r,
                    assets,
                    |r| {
                        overworld::load_overworld_from_dungeon(r, assets, |r| {
                            overworld::load_gfx_and_screen_size(r, assets);
                        });
                    },
                    |r, bg, sprites| call!(r, C::LoadPalettes(bg, sprites)),
                    |r| call!(r, C::ApplySpecialOverworldPalette),
                );
            },
            |r| {
                overworld::load_overlays(
                    r,
                    |r| call!(r, C::InitializeSpriteSlots),
                    |r| call!(r, C::ReloadOverworldSprites),
                    |r| {
                        overworld::load_overlays_inner(r, |r| {
                            overworld::load_overworld_overlay(r, assets)
                        })
                    },
                );
            },
        ),
        O::LoadSpecialAreaAndAdvance => overworld::overworld_func19(game, |r| {
            overworld::module08_load_and_advance(r, assets, |r| {
                call!(r, C::DrawQuadrantsAndOverlays);
            });
        }),
        O::MosaicTransition => overworld::overworld_func1c(
            game,
            |r| call!(r, C::LoadNewSpriteGfxSet),
            |r| call!(r, C::IncrementalCanvasUpload),
            |r| call!(r, C::ApplyPaletteFilterBounce),
        ),
        O::Assertion1d => overworld::overworld_func1d(),
        O::Assertion1e => overworld::overworld_func1e(),
        O::SpecialExit => overworld::overworld_func1f(
            game,
            |r| call!(r, C::HandleMovingAnimation),
            overworld::operate_camera_scroll,
        ),
        O::LoadOverlays2 => {
            overworld::overworld_load_overlays2(game, assets);
        }
        O::LoadOverlays => overworld::load_overlays(
            game,
            |r| call!(r, C::InitializeSpriteSlots),
            |r| call!(r, C::ReloadOverworldSprites),
            |r| overworld::load_overlays_inner(r, |r| overworld::load_overworld_overlay(r, assets)),
        ),
        O::LoadAmbientOverlayFalse => {
            overworld::load_ambient_overlay_false(game, assets, |r| {
                call!(r, C::DrawQuadrantsAndOverlays);
            });
        }
        O::Brighten => overworld::overworld_func22(game),
        O::MirrorWarp => overworld::module09_mirror_warp(
            game,
            |r| {
                overworld::initialize_mirror_raster(r, |setup| {
                    services.borrow_mut().setup_mirror_line_effect(setup);
                });
            },
            |r| call!(r, C::InitializeWhiteFilter),
            |r| overworld::load_gfx_and_screen_size(r, assets),
            |r| {
                overworld::mirror_warp_build_waving_raster_table(r, |r| {
                    call!(r, C::RunAnimationSubmodules);
                });
            },
            |r| {
                overworld::mirror_warp_build_dewaving_raster_table(
                    r,
                    |r| call!(r, C::RunAnimationSubmodules),
                    overworld::set_fixed_color_and_scroll,
                );
            },
            |r| {
                overworld::mirror_warp_finalize_and_load_destination(
                    r,
                    assets,
                    |r| {
                        // C's MirrorWarp_FinalizeAndLoadDestination reprograms
                        // raster channel 7 for the iris window before resetting
                        // its table. The service callback handles only the
                        // latter, so queue the hardware setup here as well.
                        services
                            .borrow_mut()
                            .setup_mirror_line_effect(LineEffect::Iris);
                        call!(r, C::ResetRasterAndIris);
                    },
                    |r| call!(r, C::ReloadPreviouslyLoadedSheets),
                );
            },
        ),
        O::LoadAndBuildScreen => overworld::load_and_build_screen(game, assets, |r| {
            call!(r, C::DrawQuadrantsAndOverlays);
        }),
        O::RecoverFromDrowning => overworld::module09_recover_from_drowning(
            game,
            |r| {
                overworld::scroll_to_land(r, overworld::operate_camera_scroll, |r| {
                    overworld::handle_map_scroll(r, assets);
                });
            },
            |r| {
                overworld::recover_position_after_drowning(
                    r,
                    |r| call!(r, C::CacheQuadrantVisits),
                    |r| call!(r, C::ResetLinkState),
                    |r| call!(r, C::InitializeFollower),
                );
            },
        ),
        O::SceneA | O::SceneB | O::SceneC => {
            let submodule = game.get_u8(at::SUBMODULE_INDEX);
            services
                .borrow_mut()
                .run_scene_overworld_submodule(game, submodule);
        }
        O::Whirlpool => {
            if game.get_u8(at::SUBSUBMODULE_INDEX) == 7 {
                overworld::module09_load_aux_gfx(
                    game,
                    |r| call!(r, C::LoadTransitionAuxGfx),
                    |r| call!(r, C::PrepareTransitionAuxGfx),
                );
                game.set_u8(
                    at::SUBMODULE_INDEX,
                    game.get_u8(at::SUBMODULE_INDEX).wrapping_sub(1),
                );
                game.set_u8(at::SUBSUBMODULE_INDEX, 8);
            } else if game.get_u8(at::SUBSUBMODULE_INDEX) == 8 {
                overworld::finish_transition_gfx(game);
                game.set_u8(at::BRIGHTNESS, 15);
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                game.set_u8(
                    at::SUBMODULE_INDEX,
                    game.get_u8(at::SUBMODULE_INDEX).wrapping_sub(1),
                );
                game.set_u8(at::SUBSUBMODULE_INDEX, 9);
            } else if game.get_u8(at::SUBSUBMODULE_INDEX) == 9 {
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
                call!(game, C::WhirlpoolReloadPalettes);
                call!(game, C::LoadNewSpriteGfxSet);
                game.set_u8(at::TINT_BLUE, 0x80);
                game.set_u8(at::BRIGHTNESS, 15);
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                game.set_u8(at::SUBSUBMODULE_INDEX, 10);
            } else if game.get_u8(at::SUBSUBMODULE_INDEX) == 10 {
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                call!(game, C::WhirlpoolRestoreRedGreen);
                if game.get_u8(at::PALETTE_FILTER_COUNTDOWN) != 0 {
                    call!(game, C::WhirlpoolRestoreRedGreen);
                }
            } else if game.get_u8(at::SUBSUBMODULE_INDEX) == 11 {
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                call!(game, C::IncrementalCanvasUpload);
                call!(game, C::WhirlpoolRestoreBlue);
            } else if game.get_u8(at::SUBSUBMODULE_INDEX) == 12 {
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                game.set_u8(at::COUNTDOWN_FOR_BLINK, 144);
                call!(game, C::ReloadPreviouslyLoadedSheets);
                game.set_u8(at::RASTER_EFFECTS, 0x80);
                game.set_u8(
                    at::SOUND_EFFECT_AMBIENT,
                    game.get_u8(
                        at::OVERWORLD_MUSIC + usize::from(game.get_u8(at::OVERWORLD_SCREEN_INDEX)),
                    ) >> 4,
                );
                game.set_u8(at::MUSIC_CONTROL, crate::overworld::world_song(game));
                game.set_u8(at::SUBMODULE_INDEX, 0);
                game.set_u8(at::SUBSUBMODULE_INDEX, 0);
                game.set_u8(at::OVERWORLD_MAP_STATE, 0);
                game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
            } else if game.get_u8(at::SUBSUBMODULE_INDEX) == 5 {
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                call!(game, C::LoadOverlayAndMap);
                game.set_u8(at::PENDING_PICTURE_JOB, 12);
                game.set_u8(at::BRIGHTNESS, 15);
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                game.set_u8(at::SUBSUBMODULE_INDEX, 6);
            } else if game.get_u8(at::SUBSUBMODULE_INDEX) == 3 {
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                game.set_u8(at::TINT_BLUE, 0x9f);
                game.set_u16(at::OVERWORLD_PALETTE_AUX_OR_MAIN, 0);
                game.set_u8(at::HUD_PALETTE, 0);
                call!(game, C::FindPartnerWhirlpoolExit);
                game.set_u8(at::DUNG_DRAW_WIDTH_INDICATOR, 0);
                overworld::overworld_load_overlays2(game, assets);
                game.set_u8(
                    at::SUBMODULE_INDEX,
                    game.get_u8(at::SUBMODULE_INDEX).wrapping_sub(1),
                );
                game.set_u8(at::PENDING_PICTURE_JOB, 12);
                game.set_u8(at::COLORS_CHANGED, 0);
                game.set_u8(at::TINT_BLUE, 0x80);
                game.set_u8(at::BRIGHTNESS, 15);
                game.set_u8(
                    at::HOLD_SCREEN_UPDATES,
                    game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                );
                game.set_u8(at::SUBSUBMODULE_INDEX, 4);
            } else {
                overworld::module09_whirlpool(
                    game,
                    |r| call!(r, C::PaletteFilterWhirlpoolBlue),
                    |r| call!(r, C::PaletteFilterIsolateWhirlpoolBlue),
                );
            }
        }
    }
}

/// Runs one turn of the game: the active module, and everything it asked the
/// screen and the sound to do.
pub struct GameLoop<'a, 'assets, 'messages, S> {
    pub save_file: &'a mut [u8; SAVE_FILE_SIZE],
    pub screen: &'a mut dyn Screen,
    pub audio: &'a mut dyn SoundOutput,
    pub overworld_assets: &'assets RuntimeAssets<'assets>,
    pub messaging_assets: &'messages MessagingAssets<'messages>,
    pub enhanced_features0: u32,
    pub services: &'a mut S,
}

impl<S: FrameResourceHooks> GameLoop<'_, '_, '_, S> {
    pub fn drain_service_device_commands(&mut self) {
        if let Some(effect) = self.services.take_mirror_line_effect() {
            self.screen.set_line_effect(effect);
        }
        let commands = self.services.take_load_gfx_device_commands();
        for span in commands.canvas_spans {
            self.screen.pictures_mut()[span.start..span.start + span.words.len()]
                .copy_from_slice(&span.words);
        }
        if commands.reset_text_pictures {
            self.screen.reset_text_pictures();
        }
        if commands.iris {
            self.screen.set_line_effect(LineEffect::IrisEverywhere);
        }
    }
}

impl<S: GameServices> GameLoop<'_, '_, '_, S> {
    pub fn drain_host_actions(&mut self, game: &mut Game<'_>) {
        let mut host_action_rounds = 0;
        loop {
            let actions = self.services.take_host_actions();
            if actions.is_empty() {
                break;
            }
            host_action_rounds += 1;
            assert!(
                host_action_rounds < 256,
                "host action callback cycle: {actions:?}"
            );
            for action in actions {
                // Host actions may call back into production services. Rebase
                // their scratch view on the latest live display, then commit every
                // queued write before the next action can observe the device.
                self.services.sync_canvas(self.screen.pictures());
                match action {
                    NativeHostAction::LineEffect(effect) => self.screen.set_line_effect(effect),
                    NativeHostAction::RenderText => Messaging {
                        game,
                        save_file: self.save_file,
                        assets: self.messaging_assets,
                        runtime: self.services,
                    }
                    .render_text(),
                    NativeHostAction::DeathFunc15(count_as_death) => Messaging {
                        game,
                        save_file: self.save_file,
                        assets: self.messaging_assets,
                        runtime: self.services,
                    }
                    .death_func15(count_as_death),
                    NativeHostAction::RouteMainModule => {
                        let mut runner = IntegratedGame {
                            save_file: self.save_file,
                            screen: self.screen,
                            audio: self.audio,
                            messaging_assets: self.messaging_assets,
                            overworld_assets: self.overworld_assets,
                            enhanced_features0: self.enhanced_features0,
                            services: self.services,
                        };
                        module_main_routing(game, &mut runner);
                    }
                    NativeHostAction::LoadSongBank(bank) => {
                        self.audio
                            .load_songs(self.overworld_assets.bytes(usize::from(bank)));
                    }
                    NativeHostAction::Scene(action) => {
                        let mut runner = IntegratedGame {
                            save_file: self.save_file,
                            screen: self.screen,
                            audio: self.audio,
                            messaging_assets: self.messaging_assets,
                            overworld_assets: self.overworld_assets,
                            enhanced_features0: self.enhanced_features0,
                            services: self.services,
                        };
                        S::run_scene_action(&mut runner, game, action);
                    }
                    NativeHostAction::WorldMapLoadLight => {
                        for word in &mut self.screen.pictures_mut()[..0x4000] {
                            *word = (*word & 0xff00) | 0x00ef;
                        }
                        let map_graphics = self.overworld_assets.bytes(66);
                        for (word, &high) in self.screen.pictures_mut()[..0x4000]
                            .iter_mut()
                            .zip(map_graphics)
                        {
                            *word = (*word & 0x00ff) | (u16::from(high) << 8);
                        }
                        game.set_u8(at::VISIBLE_LAYERS, 0x11);
                        game.set_u8(at::BLEND_LAYERS, 0);
                        setup_world_map(game, self.screen);
                        crate::load_gfx::LoadGfx {
                            memory: game.bytes_mut(),
                            canvas: self.screen.pictures_mut(),
                            assets: self.overworld_assets,
                            hooks: self.services,
                        }
                        .load_overworld_map_palette();
                        crate::load_gfx::LoadGfx {
                            memory: game.bytes_mut(),
                            canvas: self.screen.pictures_mut(),
                            assets: self.overworld_assets,
                            hooks: self.services,
                        }
                        .load_actual_gear_palettes();
                        game.set_u8(
                            at::COLORS_CHANGED,
                            game.get_u8(at::COLORS_CHANGED).wrapping_add(1),
                        );
                        game.set_u8(at::PENDING_PICTURE_JOB, 7);
                        game.set_u8(at::BRIGHTNESS, 0);
                        game.set_u8(
                            at::HOLD_SCREEN_UPDATES,
                            game.get_u8(at::HOLD_SCREEN_UPDATES).wrapping_add(1),
                        );
                        game.set_u8(
                            at::OVERWORLD_MAP_STATE,
                            game.get_u8(at::OVERWORLD_MAP_STATE).wrapping_add(1),
                        );
                    }
                    NativeHostAction::TransferMode7Characters => {
                        let map_graphics = self.overworld_assets.bytes(66);
                        for (word, &high) in self.screen.pictures_mut()[..0x4000]
                            .iter_mut()
                            .zip(map_graphics)
                        {
                            *word = (*word & 0x00ff) | (u16::from(high) << 8);
                        }
                    }
                    NativeHostAction::WorldMapTilt => setup_world_map_tilt(game, self.screen),
                }
                self.drain_service_device_commands();
            }
        }
    }

    pub fn run_module(&mut self, game: &mut Game<'_>) {
        self.services.sync_canvas(self.screen.pictures());
        // What the game believes is playing, which a recording may have set,
        // not what the sound output reports.
        self.services
            .set_audio_port0(game.get_u8(at::MUSIC_PLAYING));
        self.services.set_soundtrack(
            self.audio.soundtrack(),
            game.get_u8(at::MUSIC_UNK1),
            game.get_u16(at::OVERWORLD_AREA_INDEX) as u8,
            u16::from(game.get_u8(at::WHICH_ENTRANCE)),
        );
        {
            let mut runner = IntegratedGame {
                save_file: self.save_file,
                screen: self.screen,
                audio: self.audio,
                messaging_assets: self.messaging_assets,
                overworld_assets: self.overworld_assets,
                enhanced_features0: self.enhanced_features0,
                services: self.services,
            };
            module_main_routing(game, &mut runner);
            S::end_scene_turn(runner.services, game);
        }
        self.drain_service_device_commands();
        self.drain_host_actions(game);
    }
}

pub fn setup_world_map_registers(game: &mut Game<'_>) {
    game.set_u16(at::FRONT_SCROLL_X, 0x80);
    game.set_u16(at::FRONT_SCROLL_Y, 0xc8);
    game.set_u16(at::MAP_TILT_CENTER_Y, 0x1c9);
    game.set_u16(at::MAP_TILT_CENTER_X, 0x100);
    for address in [
        at::SCENERY_WINDOW,
        at::TEXT_WINDOW,
        at::SPRITE_WINDOW,
        at::WINDOWED_VISIBLE_LAYERS,
        at::WINDOWED_BLEND_LAYERS,
    ] {
        game.set_u8(address, 0);
    }
    if game.get_u8(at::MAIN_MODULE_INDEX) != 20 && game.get_u8(at::SUBMODULE_INDEX) != 10 {
        game.set_u8(at::MAP_ZOOM_STEP, 4);
        game.set_u8(at::MAP_ZOOM_TIMER, 12);
        game.set_u8(at::OVERWORLD_MAP_FLAGS, 1);
        let y = ((game.get_u16(at::LINK_Y_COORD_SPEXIT) >> 4).wrapping_sub(0x48)) & !1;
        game.set_u16(at::FRONT_SCROLL_Y, y);
        game.set_u16(at::MAP_TILT_CENTER_Y, y.wrapping_add(0x100));
        let x = (game.get_u16(at::LINK_X_COORD_SPEXIT) >> 4).wrapping_sub(0x80) as i16;
        let scaled = ((5 * x.unsigned_abs()) >> 1) as i16;
        game.set_u16(
            at::FRONT_SCROLL_X,
            (if x < 0 { -scaled } else { scaled } as u16).wrapping_add(0x80) & !1,
        );
    } else if game.get_u8(at::MAIN_MODULE_INDEX) != 20 {
        game.set_u8(at::MAP_ZOOM_STEP, 4);
        game.set_u8(at::MAP_ZOOM_TIMER, 33);
        game.set_u8(at::OVERWORLD_MAP_FLAGS, 0);
    }
    game.set_u8(at::RASTER_EFFECTS, 0xc0);
}

pub fn setup_world_map_tilt(game: &Game<'_>, screen: &mut dyn Screen) {
    let far = game.get_u8(at::SUBMODULE_INDEX) == 10 || game.get_u8(at::OVERWORLD_MAP_FLAGS) == 0;
    screen.set_line_effect(
        if game.quest().is_prologue(game.get_u8(at::MAIN_MODULE_INDEX)) {
            LineEffect::MapTilting
        } else if far {
            LineEffect::MapFromAfar
        } else {
            LineEffect::MapUpClose
        },
    );
}

fn setup_world_map(game: &mut Game<'_>, screen: &mut dyn Screen) {
    setup_world_map_registers(game);
    setup_world_map_tilt(game, screen);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_module_indices_match_the_c_table() {
        for index in 0..=u8::MAX {
            let module = MainModule::from_index(index).map(|module| module as u8);
            let quest = matches!(index, 0..=4 | 0x14 | 0x15 | 0x18..=0x1a | 0x1c..);
            assert_eq!(module, (!quest).then_some(index));
        }
        assert_eq!(MainModule::OverworldLoad as u8, 8);
        assert_eq!(MainModule::Overworld as u8, 9);
        assert_eq!(MainModule::SpecialOverworldLoad as u8, 10);
        assert_eq!(MainModule::SpecialOverworld as u8, 11);
    }

    #[test]
    fn overworld_submodule_indices_match_the_c_table() {
        use OverworldSubmodule as O;
        let expected = [
            O::PlayerControl,
            O::LoadAuxGfx,
            O::FinishTransitionGfx,
            O::LoadNewMapAndGfx,
            O::LoadNewSprites,
            O::StartScrollTransition,
            O::RunScrollTransition,
            O::EaseOffScrollTransition,
            O::FinalizeEntry,
            O::OpenBigDoorFromExit,
            O::WalkFromExitFacingDown,
            O::WalkFromExitFacingUp,
            O::OpenBigDoor,
            O::StartMosaicTransition,
            O::PreOverworldLoadOverlays,
            O::LoadAuxGfx,
            O::FinishTransitionGfx,
            O::LoadNewMapAndGfx,
            O::LoadNewSprites,
            O::StartScrollTransition,
            O::RunScrollTransition,
            O::EaseOffScrollTransition,
            O::FadeBackInFromMosaic,
            O::StartMosaicTransition,
            O::EnterSpecialArea,
            O::LoadSpecialAreaAndAdvance,
            O::LoadAuxGfx,
            O::FinishTransitionGfx,
            O::MosaicTransition,
            O::Assertion1d,
            O::Assertion1e,
            O::SpecialExit,
            O::LoadOverlays2,
            O::LoadAmbientOverlayFalse,
            O::Brighten,
            O::MirrorWarp,
            O::StartMosaicTransition,
            O::LoadOverlays,
            O::LoadAuxGfx,
            O::FinishTransitionGfx,
            O::LoadAndBuildScreen,
            O::FadeBackInFromMosaic,
            O::RecoverFromDrowning,
            O::SceneA,
            O::MirrorWarp,
            O::SceneB,
            O::Whirlpool,
            O::SceneC,
        ];
        for (index, expected) in expected.into_iter().enumerate() {
            assert_eq!(OverworldSubmodule::from_index(index as u8), Some(expected));
        }
        assert_eq!(OverworldSubmodule::from_index(48), None);
        assert_eq!(
            PreOverworldSubmodule::from_index(0),
            Some(PreOverworldSubmodule::LoadProperties)
        );
        assert_eq!(
            PreOverworldSubmodule::from_index(1),
            Some(PreOverworldSubmodule::LoadOverlays)
        );
        assert_eq!(
            PreOverworldSubmodule::from_index(2),
            Some(PreOverworldSubmodule::LoadAndAdvance)
        );
        assert_eq!(PreOverworldSubmodule::from_index(3), None);
    }
}
