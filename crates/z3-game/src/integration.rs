//! The original adventure's title, file selection, demo and ending modules.

use crate::fields as at;
use crate::palette_scenes::{BackdropScenes, PaletteScenes};
use crate::scenes::OriginalScenes;
use crate::screen::{Layer, LayerMap, LineEffect, Screen};
use crate::{
    assets::RuntimeAssets,
    attract::{Attract, AttractRuntime},
    dungeon::Dungeon,
    ending::{Ending, EndingCall, EndingRuntime},
    game::Game,
    messaging::{Messaging, MessagingAssets},
    misc, overworld,
    select_file::{FileSelect, FileSelectRuntime},
};
pub use z3_engine::integration::*;

/// The engine's shared services, running the original adventure.
pub type NativeGameServices<'assets> =
    z3_engine::integration::NativeGameServices<'assets, OriginalScenes>;

/// Main modules that belong to the adventure, with their original numbers.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum StoryModule {
    Intro = 0x00,
    FileSelect = 0x01,
    CopyFile = 0x02,
    EraseFile = 0x03,
    NameFile = 0x04,
    Attract = 0x14,
    MirrorWarpFromAga = 0x15,
    GanonEmerges = 0x18,
    TriforceRoom = 0x19,
    Credits = 0x1a,
}

impl StoryModule {
    #[must_use]
    pub const fn from_index(index: u8) -> Option<Self> {
        Some(match index {
            0x00 => Self::Intro,
            0x01 => Self::FileSelect,
            0x02 => Self::CopyFile,
            0x03 => Self::EraseFile,
            0x04 => Self::NameFile,
            0x14 => Self::Attract,
            0x15 => Self::MirrorWarpFromAga,
            0x18 => Self::GanonEmerges,
            0x19 => Self::TriforceRoom,
            0x1a => Self::Credits,
            _ => return None,
        })
    }
}

/// Services able to run every story module.
pub trait StoryServices: GameServices + FileSelectRuntime + AttractRuntime + EndingRuntime {}

impl<T: GameServices + FileSelectRuntime + AttractRuntime + EndingRuntime> StoryServices for T {}

pub fn run_story_module<S: StoryServices>(
    runner: &mut IntegratedGame<'_, '_, S>,
    game: &mut Game<'_>,
    module: StoryModule,
) {
    match module {
        StoryModule::FileSelect
        | StoryModule::CopyFile
        | StoryModule::EraseFile
        | StoryModule::NameFile => {
            let mut adapter = FileSelectAdapter {
                screen: runner.screen,
                assets: runner.overworld_assets,
                services: runner.services,
            };
            run_file_select_module(game, runner.save_file, &mut adapter, module);
        }
        StoryModule::Attract => run_attract_module(
            game,
            runner.save_file,
            runner.screen,
            runner.messaging_assets,
            runner.services,
        ),
        StoryModule::MirrorWarpFromAga => misc::module15_mirror_warp_from_aga(game, runner),
        StoryModule::Intro
        | StoryModule::GanonEmerges
        | StoryModule::TriforceRoom
        | StoryModule::Credits => {
            let features = runner.enhanced_features0;
            run_ending_module(game, &mut ending_adapter(runner), module, features);
        }
    }
}

/// Performs an ending call that had to wait for the devices.
pub fn run_ending_call<S: StoryServices>(
    runner: &mut IntegratedGame<'_, '_, S>,
    game: &mut Game<'_>,
    call: EndingCall,
) {
    ending_adapter(runner).call(call, game);
}

fn ending_adapter<'a, 'assets, S>(
    runner: &'a mut IntegratedGame<'_, 'assets, S>,
) -> EndingAdapter<'a, 'assets, 'assets, S> {
    EndingAdapter {
        save_file: runner.save_file,
        screen: runner.screen,
        assets: runner.overworld_assets,
        messaging_assets: runner.messaging_assets,
        services: runner.services,
    }
}

struct FileSelectAdapter<'a, 'assets, S> {
    screen: &'a mut dyn Screen,
    assets: &'assets RuntimeAssets<'assets>,
    services: &'a mut S,
}

struct FileSelectAdapterGfxHooks<'a> {
    save_file: &'a [u8],
}

impl crate::load_gfx::LoadGfxHooks for FileSelectAdapterGfxHooks<'_> {
    fn file_select_gear(&mut self, slot: usize) -> (u8, u8, u8, u8) {
        let save = slot * 0x500;
        (
            self.save_file[save + 0x35b],
            self.save_file[save + 0x354],
            self.save_file[save + 0x359],
            self.save_file[save + 0x35a],
        )
    }
}

impl<S: StoryServices> FileSelectRuntime for FileSelectAdapter<'_, '_, S> {
    fn force_blank(&mut self, game: &mut Game<'_>) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        }
        .enable_force_blank();
    }

    fn erase_triforce_tilemaps(&mut self, game: &mut Game<'_>) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        }
        .erase_tile_maps_triforce();
    }

    fn load_file_select_palettes(&mut self, game: &mut Game<'_>, save_file: &[u8]) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: &mut FileSelectAdapterGfxHooks { save_file },
        }
        .palette_load_for_file_select();
    }

    fn load_file_select_graphics(&mut self, game: &mut Game<'_>) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        }
        .load_file_select_graphics();
        crate::overworld::decompress_enemy_damage_subclasses(game, self.assets);
    }

    fn copy_selected_save_to_memory(&mut self, game: &mut Game<'_>, save_file: &[u8], slot: usize) {
        self.services
            .copy_selected_save_to_memory(game, save_file, slot);
    }

    fn persist_save_file(&mut self, save_file: &[u8]) {
        self.services.persist_save_file(save_file);
    }

    fn initialize_file_select_graphics(&mut self, game: &mut Game<'_>) {
        let mut gfx = crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        };
        gfx.palette_load_dungeon_set();
        gfx.palette_load_owbg3();
        gfx.palette_load_hud();
        gfx.load_default_graphics();
        gfx.initialize_tilesets();
    }
}

struct EndingAdapter<'a, 'assets, 'messages, S> {
    save_file: &'a mut [u8],
    screen: &'a mut dyn Screen,
    assets: &'assets RuntimeAssets<'assets>,
    messaging_assets: &'messages MessagingAssets<'messages>,
    services: &'a mut S,
}

impl<S: StoryServices> EndingRuntime for EndingAdapter<'_, '_, '_, S> {
    fn call(&mut self, call: EndingCall, game: &mut Game<'_>) {
        match call {
            EndingCall::EnableForceBlank
            | EndingCall::EraseTileMapsNormal
            | EndingCall::EraseTileMapsTriforce
            | EndingCall::GraphicsLoadChrHalfSlot
            | EndingCall::InitializeTilesets
            | EndingCall::LoadCommonSprites
            | EndingCall::LoadDefaultGraphics
            | EndingCall::LoadFollowerGraphics
            | EndingCall::LoadItemGfxIntoMemory4BppBuffer
            | EndingCall::OverworldLoadAllPalettes
            | EndingCall::OverworldLoadScreensPaletteSet
            | EndingCall::OverworldCopyPalettesToCache
            | EndingCall::SpecialOverworldCopyPalettesToCache
            | EndingCall::OverworldLoadPalettesInner
            | EndingCall::PaletteFilterBlindingWhiteTriforce
            | EndingCall::PaletteFilterSp5F
            | EndingCall::PaletteFilterWishPondsInner
            | EndingCall::PaletteFadeIntro2
            | EndingCall::PaletteFadeIntroOneStep
            | EndingCall::PaletteLoadHud
            | EndingCall::PaletteLoadOwbg2
            | EndingCall::PaletteRevertTranslucencySwap
            | EndingCall::PaletteSetOwBgColor
            | EndingCall::SetBackdropcolorBlack
            | EndingCall::TransferFontToCanvas => {
                let mut gfx = crate::load_gfx::LoadGfx {
                    memory: game.bytes_mut(),
                    canvas: self.screen.pictures_mut(),
                    assets: self.assets,
                    hooks: self.services,
                };
                match call {
                    EndingCall::EnableForceBlank => gfx.enable_force_blank(),
                    EndingCall::EraseTileMapsNormal => gfx.erase_tile_maps_normal(),
                    EndingCall::EraseTileMapsTriforce => gfx.erase_tile_maps_triforce(),
                    EndingCall::GraphicsLoadChrHalfSlot => gfx.graphics_load_chr_half_slot(),
                    EndingCall::InitializeTilesets => gfx.initialize_tilesets(),
                    EndingCall::LoadCommonSprites => gfx.load_common_sprites(),
                    EndingCall::LoadDefaultGraphics => gfx.load_default_graphics(),
                    EndingCall::LoadFollowerGraphics => gfx.load_follower_graphics(),
                    EndingCall::LoadItemGfxIntoMemory4BppBuffer => {
                        gfx.load_item_gfx_into_memory_4bpp_buffer();
                    }
                    EndingCall::OverworldLoadAllPalettes => gfx.overworld_load_all_palettes(),
                    EndingCall::OverworldLoadScreensPaletteSet => {
                        gfx.overworld_load_screens_palette_set();
                    }
                    EndingCall::OverworldCopyPalettesToCache => {
                        gfx.overworld_copy_palettes_to_cache()
                    }
                    EndingCall::SpecialOverworldCopyPalettesToCache => {
                        gfx.special_overworld_copy_palettes_to_cache();
                    }
                    EndingCall::OverworldLoadPalettesInner => gfx.overworld_load_palettes_inner(),
                    EndingCall::PaletteFilterBlindingWhiteTriforce => {
                        gfx.cpu().palette_filter_blinding_white_triforce();
                    }
                    EndingCall::PaletteFilterSp5F => gfx.palette_filter_sp5f(),
                    EndingCall::PaletteFilterWishPondsInner => {
                        gfx.palette_filter_wish_ponds_inner()
                    }
                    EndingCall::PaletteFadeIntro2 => gfx.palette_fade_intro_2(),
                    EndingCall::PaletteFadeIntroOneStep => gfx.palette_fade_intro_one_step(),
                    EndingCall::PaletteLoadHud => gfx.palette_load_hud(),
                    EndingCall::PaletteLoadOwbg2 => gfx.palette_load_owbg2(),
                    EndingCall::PaletteRevertTranslucencySwap => {
                        gfx.palette_revert_translucency_swap()
                    }
                    EndingCall::PaletteSetOwBgColor => gfx.palette_set_ow_bg_color(),
                    EndingCall::SetBackdropcolorBlack => gfx.palette_bg_and_fixed_color_black(),
                    EndingCall::TransferFontToCanvas => gfx.transfer_font_to_canvas(),
                    _ => unreachable!(),
                }
                if call == EndingCall::EraseTileMapsNormal {
                    // Dungeon loading can write a tile equal to the pre-erase
                    // scratch value. Rebase its diff on the erased live canvas.
                    self.services.sync_canvas(self.screen.pictures());
                }
            }
            EndingCall::LoadOwMusicIfNeeded => {
                Dungeon::new(game.bytes_mut(), self.services).load_ow_music_if_needed();
            }
            EndingCall::TextGenerateMessagePointers => {
                let mut pointer = 0x1c_8000_u32;
                for index in 0..398 {
                    if index == 359 {
                        pointer = 0x0e_df40;
                    }
                    let destination = at::KTEXTDIALOGUEPOINTERS + index * 3;
                    game.set_u16(destination, pointer as u16);
                    game.set_u8(destination + 2, (pointer >> 16) as u8);
                    if let Some(message) = self.messaging_assets.messages.get(index) {
                        pointer = pointer.wrapping_add(message.len() as u32 + 1);
                    } else {
                        assert_eq!(index, 397, "dialogue asset missing pointer source");
                    }
                }
            }
            EndingCall::RenderText => Messaging {
                game,
                save_file: self.save_file,
                assets: self.messaging_assets,
                runtime: self.services,
            }
            .render_text(),
            EndingCall::BirdTravelFinishDoit => Messaging {
                game,
                save_file: self.save_file,
                assets: self.messaging_assets,
                runtime: self.services,
            }
            .bird_travel_finish_doit(),
            EndingCall::FluteMenuLoadSelectedScreen => Messaging {
                game,
                save_file: self.save_file,
                assets: self.messaging_assets,
                runtime: self.services,
            }
            .flute_menu_load_selected_screen(),
            EndingCall::LoadCreditsSongs => crate::misc::load_credits_songs(game, self.services),
            EndingCall::LoadOverworldFromDungeon => {
                crate::overworld::load_overworld_from_dungeon(game, self.assets, |game| {
                    crate::overworld::load_gfx_and_screen_size(game, self.assets)
                });
            }
            EndingCall::OverworldEnterSpecialArea => {
                let screen = std::cell::RefCell::new(&mut *self.screen);
                let services = std::cell::RefCell::new(&mut *self.services);
                crate::overworld::enter_special_area(
                    game,
                    self.assets,
                    |game| {
                        crate::overworld::load_overworld_from_dungeon(game, self.assets, |game| {
                            crate::overworld::load_gfx_and_screen_size(game, self.assets)
                        });
                    },
                    |game, bg, sprites| {
                        let mut screen = screen.borrow_mut();
                        let mut services = services.borrow_mut();
                        crate::load_gfx::LoadGfx {
                            memory: game.bytes_mut(),
                            canvas: screen.pictures_mut(),
                            assets: self.assets,
                            hooks: &mut **services,
                        }
                        .overworld_load_palettes(bg, sprites);
                    },
                    |game| {
                        let mut screen = screen.borrow_mut();
                        let mut services = services.borrow_mut();
                        crate::load_gfx::LoadGfx {
                            memory: game.bytes_mut(),
                            canvas: screen.pictures_mut(),
                            assets: self.assets,
                            hooks: &mut **services,
                        }
                        .palette_special_ow();
                    },
                );
            }
            EndingCall::SpriteMain => self.services.run_sprite_main(game),
            EndingCall::LinkCelMain => self.services.run_link_cel_main(game),
            EndingCall::ApplyPaletteFilterBounce
            | EndingCall::CallForDuckIndoors
            | EndingCall::ConditionalMosaicControl
            | EndingCall::DungeonHandleLayerEffect
            | EndingCall::DungeonLoadAndDrawRoom
            | EndingCall::DungeonLoadEntrance
            | EndingCall::DungeonLoadPalettes
            | EndingCall::HudRebuildIndoor
            | EndingCall::LinkHandleMovingAnimationFullLongEntry
            | EndingCall::LinkHandleVelocity
            | EndingCall::LinkResetPropertiesA
            | EndingCall::MainShowTextMessage
            | EndingCall::Module0802LoadAndAdvance
            | EndingCall::OverworldHandleMapScroll
            | EndingCall::OverworldLoadAndBuildScreen
            | EndingCall::OverworldLoadOverlayAndMap
            | EndingCall::OverworldLoadOverlays2
            | EndingCall::OverworldSetFixedColAndScroll
            | EndingCall::PaletteAnimGetMasterSword2
            | EndingCall::ResetTransitionPropsAndAdvanceResetInterface
            | EndingCall::SaveDungeonKeys
            | EndingCall::SpriteSpawnBatCrashCutscene
            | EndingCall::TriforceRoomLinkApproachTriforce => {
                EndingRuntime::call(self.services, call, game)
            }
        }
    }
    fn set_layer_map(&mut self, layer: Layer, map: LayerMap) {
        self.screen.set_layer_map(layer, map);
    }
    fn sprite_reset(&mut self, game: &mut Game<'_>, k: usize) {
        EndingRuntime::sprite_reset(self.services, game, k);
    }
    fn sprite_set_x(&mut self, game: &mut Game<'_>, k: usize, x: u16) {
        EndingRuntime::sprite_set_x(self.services, game, k, x);
    }
    fn sprite_set_y(&mut self, game: &mut Game<'_>, k: usize, y: u16) {
        EndingRuntime::sprite_set_y(self.services, game, k, y);
    }
    fn sprite_move_xy(&mut self, game: &mut Game<'_>, k: usize) {
        EndingRuntime::sprite_move_xy(self.services, game, k);
    }
    fn sprite_active_main(&mut self, game: &mut Game<'_>, k: usize) {
        EndingRuntime::sprite_active_main(self.services, game, k);
    }
    fn sprite_draw_shadow(&mut self, game: &mut Game<'_>, k: usize) {
        EndingRuntime::sprite_draw_shadow(self.services, game, k);
    }
    fn cel_allocate_region_a(&mut self, game: &mut Game<'_>, bytes: u8) {
        EndingRuntime::cel_allocate_region_a(self.services, game, bytes);
    }
    fn sprite_get_16_bit_coords(&mut self, game: &mut Game<'_>, k: usize) {
        EndingRuntime::sprite_get_16_bit_coords(self.services, game, k);
    }
    fn sprite_draw_multiple(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        entries: &[crate::ending::DrawMultipleData],
    ) {
        EndingRuntime::sprite_draw_multiple(self.services, game, k, entries);
    }
    fn ending_map_data(&self) -> &[u16] {
        self.services.ending_map_data()
    }
    fn ending_credits_text(&self) -> &[u8] {
        self.services.ending_credits_text()
    }
    fn ending_credits_offsets(&self) -> &[u16] {
        self.services.ending_credits_offsets()
    }
    fn ending_scene_text(&self) -> &[u8] {
        self.services.ending_scene_text()
    }
    fn ending_scene_offsets(&self) -> &[u16] {
        self.services.ending_scene_offsets()
    }
    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        EndingRuntime::random_number(self.services, game)
    }
    fn generated_end_sequence_15(&self, frame: u8) -> u8 {
        self.services.generated_end_sequence_15(frame)
    }
    fn decompress_animated_overworld_tiles(&mut self, game: &mut Game<'_>, set: u8) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        }
        .decompress_animated_overworld_tiles(set);
    }
    fn get_overworld_bg_palette(&mut self, screen: u8) -> u8 {
        overworld::get_overworld_bg_palette(self.assets, usize::from(screen))
    }
    fn overworld_load_palettes(&mut self, game: &mut Game<'_>, bg: u8, sprites: u8) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        }
        .overworld_load_palettes(bg, sprites);
    }
    fn decompress_animated_dungeon_tiles(&mut self, game: &mut Game<'_>, set: u8) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        }
        .decompress_animated_dungeon_tiles(set);
    }
    fn dungeon_palette_info(&mut self, index: u8) -> (u8, u8) {
        self.services.dungeon_palette_info(index)
    }
    fn health_after_death(&self, game: &Game<'_>) -> i64 {
        self.services.health_after_death(game)
    }
    fn save_game_file(&mut self, game: &mut Game<'_>) {
        Messaging {
            game,
            save_file: self.save_file,
            assets: self.messaging_assets,
            runtime: self.services,
        }
        .save_game_file();
    }
    fn credits_raster_setup(&mut self, game: &mut Game<'_>) {
        self.screen.set_line_effect(LineEffect::CreditsBackdrop);
        game.set_u8(at::RASTER_EFFECTS, 0x80);
    }
    fn canvas_write_word(&mut self, word_address: usize, value: u16) {
        self.screen.pictures_mut()[word_address] = value;
    }
    fn dungeon_animated_tile_for_theme(&self, theme: u8) -> u8 {
        self.services.dungeon_animated_tile_for_theme(theme)
    }
    fn overworld_load_area_palettes_ex(&mut self, game: &mut Game<'_>, index: u8) {
        crate::load_gfx::LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.screen.pictures_mut(),
            assets: self.assets,
            hooks: self.services,
        }
        .overworld_load_area_palettes_ex(index);
    }
}

/// Invoke one of the four file-selection entries using its translated state
/// machine. Passing any other module is a caller error.
pub fn run_file_select_module<R: FileSelectRuntime>(
    game: &mut Game<'_>,
    save_file: &mut [u8],
    runtime: &mut R,
    module: StoryModule,
) {
    let mut select = FileSelect {
        game,
        save_file,
        runtime,
    };
    match module {
        StoryModule::FileSelect => select.run_file_select_module(),
        StoryModule::CopyFile => select.run_copy_module(),
        StoryModule::EraseFile => select.run_erase_module(),
        StoryModule::NameFile => select.run_name_module(),
        _ => panic!("{module:?} is not a file-selection module"),
    }
}

/// Invoke the translated intro/ending state machines.
pub fn run_ending_module<R: EndingRuntime>(
    game: &mut Game<'_>,
    runtime: &mut R,
    module: StoryModule,
    enhanced_features0: u32,
) {
    let mut ending = Ending { game, runtime };
    match module {
        StoryModule::Intro => ending.module00_intro(enhanced_features0),
        StoryModule::GanonEmerges => ending.module18_ganon_emerges(),
        StoryModule::TriforceRoom => ending.module19_triforce_room(),
        StoryModule::Credits => ending.module1a_credits(),
        _ => panic!("{module:?} is not an intro/ending module"),
    }
}

/// Invoke `Module14_Attract` through the translated implementation.
pub fn run_attract_module<R: AttractRuntime>(
    game: &mut Game<'_>,
    save_file: &mut [u8],
    screen: &mut dyn Screen,
    messaging_assets: &MessagingAssets<'_>,
    runtime: &mut R,
) {
    Attract {
        game,
        save_file,
        screen,
        messaging_assets,
        runtime,
    }
    .module14_attract();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dungeon::DungeonHooks;
    use crate::messaging::MessagingRuntime;
    use crate::misc::MiscHooks;
    use z3_console::console_screen::ConsoleScreen;
    use z3_console::driver::NativeRuntimeIntegratedExt;
    use z3_core::SAVE_FILE_SIZE;
    use z3_mapping::{OriginalImage, OriginalPlace};
    use z3_snes::ppu::Ppu;

    #[test]
    fn engine_and_story_modules_together_cover_the_c_table() {
        for index in 0..28 {
            let engine = MainModule::from_index(index).map(|module| module as u8);
            let story = StoryModule::from_index(index).map(|module| module as u8);
            assert_eq!(engine.xor(story), Some(index));
        }
        assert_eq!(StoryModule::from_index(28), None);
    }

    #[derive(Default)]
    struct FileRuntime {
        initialized: usize,
    }

    impl FileSelectRuntime for FileRuntime {
        fn force_blank(&mut self, _game: &mut Game<'_>) {}
        fn erase_triforce_tilemaps(&mut self, _game: &mut Game<'_>) {}
        fn load_file_select_palettes(&mut self, _game: &mut Game<'_>, _save_file: &[u8]) {}
        fn load_file_select_graphics(&mut self, _game: &mut Game<'_>) {}
        fn copy_selected_save_to_memory(
            &mut self,
            _game: &mut Game<'_>,
            _save_file: &[u8],
            _slot: usize,
        ) {
        }
        fn persist_save_file(&mut self, _save_file: &[u8]) {}
        fn initialize_file_select_graphics(&mut self, _game: &mut Game<'_>) {
            self.initialized += 1;
        }
    }

    #[test]
    fn file_select_adapter_calls_the_real_state_machine() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut save_file = vec![0; 0x2000];
        let mut runtime = FileRuntime::default();
        run_file_select_module(
            &mut game,
            &mut save_file,
            &mut runtime,
            StoryModule::FileSelect,
        );
        assert_eq!(runtime.initialized, 1);
    }

    #[derive(Default)]
    struct DungeonRuntime;

    impl DungeonHooks for DungeonRuntime {}

    #[test]
    fn dungeon_adapter_reborrows_ram_and_runs_the_real_entrypoint() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut runtime = DungeonRuntime;
        run_dungeon_module(&mut game, &mut runtime, MainModule::DungeonFallingEntrance);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
    }

    #[test]
    fn typed_ending_calls_preserve_immediate_and_deferred_service_routing() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut services = NativeGameServices::new(&assets);
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::MAIN_MODULE_INDEX, 26);
        for call in [
            EndingCall::EnableForceBlank,
            EndingCall::EraseTileMapsNormal,
        ] {
            EndingRuntime::call(&mut services, call, &mut game);
        }
        EndingRuntime::call(&mut services, EndingCall::MainShowTextMessage, &mut game);
        assert_eq!(game.get_u8(at::MAIN_MODULE_INDEX), 14);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 2);
        EndingRuntime::call(&mut services, EndingCall::RenderText, &mut game);
        assert_eq!(
            services.take_host_actions(),
            [
                NativeHostAction::Scene(EndingCall::EnableForceBlank),
                NativeHostAction::Scene(EndingCall::EraseTileMapsNormal),
                NativeHostAction::Scene(EndingCall::RenderText),
            ]
        );
    }

    #[test]
    fn native_canvas_bridge_emits_exact_dungeon_tilemap_span_with_latest_overlap() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut services = NativeGameServices::new(&assets);
        let live_canvas = [0x1111; z3_engine::screen::PICTURE_WORDS];
        services.sync_canvas(&live_canvas);

        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::PENDING_PICTURE_TARGET, 3);
        for index in 0..0x400 {
            game.set_u16(at::TILE_EDITS_LENGTH + index * 2, 0x4000 | index as u16);
        }
        DungeonHooks::dungeon_refresh_upload_tilemap(&mut services, &mut game);

        // A later production write overlapping the upload must win in the
        // transaction that is eventually drained to the live display.
        services.canvas_write_word(0x800 + 0x155, 0xface);

        let commands = services.take_load_gfx_device_commands();
        assert_eq!(commands.canvas_spans.len(), 1);
        assert_eq!(commands.canvas_spans[0].start, 0x800);
        assert_eq!(commands.canvas_spans[0].words.len(), 0x400);
        for (index, &word) in commands.canvas_spans[0].words.iter().enumerate() {
            let expected = if index == 0x155 {
                0xface
            } else {
                0x4000 | index as u16
            };
            assert_eq!(word, expected, "CANVAS word {index:#x}");
        }
        assert_eq!(game.get_u16(at::TILE_EDITS_LENGTH), 0);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 0);
    }

    #[test]
    fn native_canvas_bridge_drain_preserves_unrelated_live_display_write() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut services = NativeGameServices::new(&assets);
        let mut display = Ppu::new();
        display.vram.fill(0x1111);
        services.sync_canvas(&display.vram);

        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::PENDING_PICTURE_TARGET, 3);
        let expected: Vec<u16> = (0..0x400).map(|index| 0x4000 | index).collect();
        for (index, &word) in expected.iter().enumerate() {
            game.set_u16(at::TILE_EDITS_LENGTH + index * 2, word);
        }
        DungeonHooks::dungeon_refresh_upload_tilemap(&mut services, &mut game);

        const SENTINEL: usize = 0x4567;
        display.vram[SENTINEL] = 0xbeef;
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
        let mut save_file = [0; SAVE_FILE_SIZE];
        let mut transfer = z3_snes::dma::Dma::new();
        let mut audio = z3_console::audio::AudioRuntime::default();
        {
            let mut hooks = GameLoop {
                save_file: &mut save_file,
                screen: &mut ConsoleScreen {
                    dma: &mut transfer,
                    ppu: &mut display,
                },
                audio: &mut audio,
                overworld_assets: &assets,
                messaging_assets: &messaging_assets,
                enhanced_features0: 0,
                services: &mut services,
            };
            hooks.drain_service_device_commands();
        }

        assert_eq!(&display.vram[0x800..0xc00], expected.as_slice());
        assert_eq!(display.vram[SENTINEL], 0xbeef);
    }

    fn empty_messaging_assets() -> MessagingAssets<'static> {
        MessagingAssets {
            dialogue_flags: 0,
            dictionary: &[],
            messages: &[],
            font_tiles: &[],
            font_widths: &[],
            light_overworld_tilemap: &[],
            dungeon_map_floor_layout: &[],
            dungeon_map_info: &[],
        }
    }

    #[test]
    fn erased_live_canvas_is_rebased_before_rewriting_the_old_value() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut services = NativeGameServices::new(&assets);
        let mut display = Ppu::new();
        display.vram.fill(0x1111);
        display.vram[0x4567] = 0xbeef;
        services.sync_canvas(&display.vram);
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut save_file = [0; SAVE_FILE_SIZE];
        let mut transfer = z3_snes::dma::Dma::new();
        EndingAdapter {
            save_file: &mut save_file,
            screen: &mut ConsoleScreen {
                dma: &mut transfer,
                ppu: &mut display,
            },
            assets: &assets,
            messaging_assets: &empty_messaging_assets(),
            services: &mut services,
        }
        .call(EndingCall::EraseTileMapsNormal, &mut game);
        assert_eq!(display.vram[0x800], 0x1ec);
        game.set_u8(at::PENDING_PICTURE_TARGET, 3);
        for index in 0..0x400 {
            game.set_u16(at::TILE_EDITS_LENGTH + index * 2, 0x1111);
        }
        DungeonHooks::dungeon_refresh_upload_tilemap(&mut services, &mut game);
        let commands = services.take_load_gfx_device_commands();
        assert_eq!(
            commands.canvas_spans,
            [CanvasWriteSpan {
                start: 0x800,
                words: vec![0x1111; 0x400]
            }]
        );
        for span in commands.canvas_spans {
            display.vram[span.start..span.start + span.words.len()].copy_from_slice(&span.words);
        }
        assert_eq!(display.vram[0x800], 0x1111);
        assert_eq!(display.vram[0x4567], 0xbeef);
    }

    #[test]
    fn chained_host_callbacks_observe_each_previous_device_flush() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut services = Services {
            ending_chain: true,
            host_actions: vec![
                NativeHostAction::Scene(EndingCall::EraseTileMapsNormal),
                NativeHostAction::Scene(EndingCall::DungeonLoadEntrance),
            ],
            ..Default::default()
        };
        let mut display = Ppu::new();
        display.vram.fill(0x1111);
        display.vram[0x4567] = 0xbeef;
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut save_file = [0; SAVE_FILE_SIZE];
        let mut transfer = z3_snes::dma::Dma::new();
        let mut audio = z3_console::audio::AudioRuntime::default();
        GameLoop {
            save_file: &mut save_file,
            screen: &mut ConsoleScreen {
                dma: &mut transfer,
                ppu: &mut display,
            },
            audio: &mut audio,
            overworld_assets: &assets,
            messaging_assets: &empty_messaging_assets(),
            enhanced_features0: 0,
            services: &mut services,
        }
        .drain_host_actions(&mut game);
        assert_eq!(
            services.ending_observations,
            [
                (EndingCall::DungeonLoadEntrance, 0x1ec),
                (EndingCall::DungeonLoadPalettes, 0x1111),
                (EndingCall::HudRebuildIndoor, 0xface),
            ]
        );
        assert_eq!(display.vram[0x800], 0xface);
        assert_eq!(display.vram[0x4567], 0xbeef);
        assert!(services.host_actions.is_empty());
    }

    #[derive(Default)]
    struct Services {
        initialized: usize,
        seen_starting_points: Vec<u8>,
        interface_steps: Vec<bool>,
        host_actions: Vec<NativeHostAction<EndingCall>>,
        device_commands: LoadGfxDeviceCommands,
        latest_canvas_word: u16,
        ending_chain: bool,
        ending_observations: Vec<(EndingCall, u16)>,
    }

    impl FrameResourceHooks for Services {
        type SceneAction = EndingCall;

        fn run_scene_module(
            runner: &mut IntegratedGame<'_, '_, Self>,
            game: &mut Game<'_>,
            module: u8,
        ) {
            run_story_module(runner, game, StoryModule::from_index(module).unwrap());
        }
        fn run_scene_action(
            runner: &mut IntegratedGame<'_, '_, Self>,
            game: &mut Game<'_>,
            call: EndingCall,
        ) {
            run_ending_call(runner, game, call);
        }
        fn sync_canvas(&mut self, canvas: &[u16; z3_engine::screen::PICTURE_WORDS]) {
            self.latest_canvas_word = canvas[0x800];
        }
        fn set_audio_port0(&mut self, _value: u8) {}
        fn set_soundtrack(
            &mut self,
            _soundtrack: crate::sound::Soundtrack,
            _music_unk1: u8,
            _area: u8,
            _entrance: u16,
        ) {
        }
        fn take_mirror_line_effect(&mut self) -> Option<LineEffect> {
            None
        }
        fn take_load_gfx_device_commands(&mut self) -> LoadGfxDeviceCommands {
            std::mem::take(&mut self.device_commands)
        }
        fn take_host_actions(&mut self) -> Vec<NativeHostAction<EndingCall>> {
            std::mem::take(&mut self.host_actions)
        }
    }

    impl FileSelectRuntime for Services {
        fn force_blank(&mut self, _game: &mut Game<'_>) {}
        fn erase_triforce_tilemaps(&mut self, _game: &mut Game<'_>) {}
        fn load_file_select_palettes(&mut self, _game: &mut Game<'_>, _save_file: &[u8]) {}
        fn load_file_select_graphics(&mut self, _game: &mut Game<'_>) {}
        fn copy_selected_save_to_memory(
            &mut self,
            _game: &mut Game<'_>,
            _save_file: &[u8],
            _slot: usize,
        ) {
        }
        fn persist_save_file(&mut self, _save_file: &[u8]) {}
        fn initialize_file_select_graphics(&mut self, _game: &mut Game<'_>) {
            self.initialized += 1;
        }
    }

    impl MiscHooks for Services {
        fn call(&mut self, game: &mut Game<'_>, call: misc::MiscCall) {
            if call == misc::MiscCall::HudSearchEquipped {
                self.seen_starting_points
                    .push(game.world_state().starting_point);
            }
        }
        fn route_main_module(&mut self, _game: &mut Game<'_>, _module: u8) {}
        fn load_song_bank(&mut self, _game: &mut Game<'_>, _bank: u8) {}
        fn predefined_tile_word(&self, _word_index: usize) -> u16 {
            0
        }
        fn refill_magic(&mut self, _game: &mut Game<'_>) -> bool {
            false
        }
        fn refill_health(&mut self, _game: &mut Game<'_>) -> bool {
            false
        }
        fn add_ancilla(&mut self, _game: &mut Game<'_>, _kind: u8, _arg: u8) -> i32 {
            -1
        }
        fn set_ancilla_xy(&mut self, _game: &mut Game<'_>, _ancilla: usize, _x: u16, _y: u16) {}
        fn sprite_x(&self, _game: &Game<'_>, _sprite: usize) -> u16 {
            0
        }
        fn dungeon_item_tile_action(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) -> u8 {
            0
        }
        fn overworld_item_tile_action(&mut self, _game: &mut Game<'_>, _x: u16, _y: u16) -> u8 {
            0
        }
    }

    impl crate::load_gfx::LoadGfxHooks for Services {}
    impl DungeonHooks for Services {}
    impl MessagingRuntime for Services {
        fn interface_gameplay_step(&mut self, _game: &mut Game<'_>, run_world: bool) {
            self.interface_steps.push(run_world);
        }
    }
    impl AttractRuntime for Services {}
    impl EndingRuntime for Services {
        fn call(&mut self, call: EndingCall, _game: &mut Game<'_>) {
            if !self.ending_chain {
                return;
            }
            self.ending_observations
                .push((call, self.latest_canvas_word));
            let (word, next) = match call {
                EndingCall::DungeonLoadEntrance => (0x1111, EndingCall::DungeonLoadPalettes),
                EndingCall::DungeonLoadPalettes => (0xface, EndingCall::HudRebuildIndoor),
                EndingCall::HudRebuildIndoor => return,
                _ => panic!("unexpected ending chain operation: {call:?}"),
            };
            self.device_commands.canvas_spans.push(CanvasWriteSpan {
                start: 0x800,
                words: vec![word],
            });
            self.host_actions.push(NativeHostAction::Scene(next));
        }
    }
    impl crate::sprite_main_bank0::SpriteMainBank0Runtime for Services {}
    impl crate::sprite_main_bank2b::SpriteMainBank2bRuntime for Services {}
    impl crate::sprite_main_bank1::SpriteMainBank1Runtime for Services {}
    impl crate::sprite::SpriteHooks for Services {}
    impl crate::sprite_main_bank2a::SpriteMainBank2aRuntime for Services {}
    impl crate::ancilla::AncillaRuntime for Services {}
    impl crate::player_cel::PlayerCelHooks for Services {}

    impl crate::hud::HudRuntime for Services {
        fn render(&mut self, _operation: crate::hud::HudRenderOp, _game: &mut Game<'_>) {}
        fn display_select_menu(&mut self, _game: &mut Game<'_>) {}
    }

    impl crate::overlord::OverlordHooks for Services {
        fn transmute_to_bomb(&mut self, _game: &mut Game<'_>, _sprite: usize) {}
    }
    impl crate::overlord::RoomHooks for Services {
        fn random_number(&mut self, _game: &mut Game<'_>) -> u8 {
            0
        }
        fn spawn_sprite(
            &mut self,
            _game: &mut Game<'_>,
            _source: usize,
            _sprite_type: u8,
            _highest_slot: usize,
        ) -> Option<(usize, crate::overlord::SpawnInfo)> {
            None
        }
        fn tile_attribute(
            &mut self,
            _game: &mut Game<'_>,
            _floor: u8,
            _x: &mut u16,
            _y: u16,
        ) -> u8 {
            0
        }
        fn garnish_alloc(&mut self, _game: &mut Game<'_>) -> Option<usize> {
            None
        }
        fn calculate_sfx_pan(&mut self, _game: &mut Game<'_>, _x: u8) -> u8 {
            0
        }
        fn queue_sfx2_with_pan(&mut self, _game: &mut Game<'_>, _sprite: usize, _sfx: u8) {}
        fn queue_sfx3_with_pan(&mut self, _game: &mut Game<'_>, _sprite: usize, _sfx: u8) {}
    }

    impl SpotlightServices for Services {
        fn prep_exit_with_spotlight(&mut self, _game: &mut Game<'_>) {}
        fn configure_spotlight_table(&mut self, _game: &mut Game<'_>) {}
        fn open_spotlight_next(&mut self, _game: &mut Game<'_>) {}
        fn spotlight_open(&mut self, _game: &mut Game<'_>) {}
        fn link_handle_velocity(&mut self, _game: &mut Game<'_>) {}
        fn link_handle_moving_animation_full_long_entry(&mut self, _game: &mut Game<'_>) {}
    }

    impl OverworldServices for Services {
        fn overworld_call(&mut self, _game: &mut Game<'_>, _call: OverworldCall) {}
        fn is_playing_music_track(&mut self, _track: u8) -> bool {
            false
        }
        fn setup_mirror_line_effect(&mut self, _effect: LineEffect) {}
    }

    impl overworld::PreOverworldHooks for Services {
        fn load_from_dungeon(&mut self, _game: &mut Game<'_>) {}
        fn load_from_special_overworld(&mut self, _game: &mut Game<'_>) {}
        fn hud_refill_logic(&mut self, _game: &mut Game<'_>) {}
        fn decompress_animated_tiles(&mut self, _game: &mut Game<'_>, _tiles: u8) {}
        fn initialize_tilesets(&mut self, _game: &mut Game<'_>) {}
        fn load_screen_palette_set(&mut self, _game: &mut Game<'_>) {}
        fn load_palettes(&mut self, _game: &mut Game<'_>, _background: u8, _sprites: u8) {}
        fn set_overworld_background_color(&mut self, _game: &mut Game<'_>) {}
        fn load_palettes_inner(&mut self, _game: &mut Game<'_>) {}
        fn copy_special_palettes_to_cache(&mut self, _game: &mut Game<'_>) {}
        fn initialize_follower(&mut self, _game: &mut Game<'_>) {}
        fn decode_animated_sprite_tile(&mut self, _game: &mut Game<'_>, _tile: u8) {}
        fn reload_overworld_sprites(&mut self, _game: &mut Game<'_>) {}
        fn initialize_mirror_portal(&mut self, _game: &mut Game<'_>) {}
        fn reset_torch_background_and_player(&mut self, _game: &mut Game<'_>) {}
        fn load_bunny_palettes(&mut self, _game: &mut Game<'_>) {}
        fn load_overworld_music_if_needed(&mut self, _game: &mut Game<'_>) {}
    }

    impl overworld::PlayerControlHooks for Services {
        fn did_press_map(&mut self, _game: &mut Game<'_>) -> bool {
            false
        }
        fn display_select_menu(&mut self, _game: &mut Game<'_>) {}
        fn handle_item_switch_inputs(&mut self, _game: &mut Game<'_>) {}
        fn animate_entrance(&mut self, _game: &mut Game<'_>) {}
        fn link_main(&mut self, _game: &mut Game<'_>) {}
        fn super_bomb_indicator(&mut self, _game: &mut Game<'_>) {}
        fn load_chr_half_slot(&mut self, _game: &mut Game<'_>) {}
        fn operate_camera_scroll(&mut self, _game: &mut Game<'_>) {}
        fn use_entrance(&mut self, _game: &mut Game<'_>) {}
        fn animate_dark_world_palette(&mut self, _game: &mut Game<'_>) {}
        fn handle_transitions(&mut self, _game: &mut Game<'_>) {}
        fn scroll_and_check_special_exit(&mut self, _game: &mut Game<'_>) {}
    }

    #[test]
    fn integrated_game_is_a_core_frame_route_closure_replacement() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::MAIN_MODULE_INDEX, StoryModule::FileSelect as u8);
        let mut save_file = vec![0; 0x2000];
        let mut transfer = z3_snes::dma::Dma::new();
        let mut display = Ppu::new();
        let messages: [&[u8]; 0] = [];
        let dictionary: [&[u8]; 0] = [];
        let assets = MessagingAssets {
            dialogue_flags: 0,
            dictionary: &dictionary,
            messages: &messages,
            font_tiles: &[],
            font_widths: &[],
            light_overworld_tilemap: &[],
            dungeon_map_floor_layout: &[],
            dungeon_map_info: &[],
        };
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let overworld_assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut services = Services::default();
        let mut runner = IntegratedGame {
            save_file: &mut save_file,
            screen: &mut ConsoleScreen {
                dma: &mut transfer,
                ppu: &mut display,
            },
            audio: &mut z3_console::audio::AudioRuntime::default(),
            messaging_assets: &assets,
            overworld_assets: &overworld_assets,
            enhanced_features0: 0,
            services: &mut services,
        };
        module_main_routing(&mut game, &mut runner);
        assert_eq!(game.get_u8(at::BRIGHTNESS), 0x80);
        assert!(display.vram.iter().any(|&word| word != 0));
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 1);
    }

    #[test]
    fn intro_first_frame_runs_concrete_graphics_and_force_blank_services() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let runtime_assets = RuntimeAssets::parse(&asset_bytes).unwrap();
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
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut save_file = vec![0; 0x2000];
        let mut transfer = z3_snes::dma::Dma::new();
        let mut display = Ppu::new();
        let mut services = Services::default();
        game.set_u8(at::MAIN_MODULE_INDEX, StoryModule::Intro as u8);
        let mut runner = IntegratedGame {
            save_file: &mut save_file,
            screen: &mut ConsoleScreen {
                dma: &mut transfer,
                ppu: &mut display,
            },
            audio: &mut z3_console::audio::AudioRuntime::default(),
            messaging_assets: &messaging_assets,
            overworld_assets: &runtime_assets,
            enhanced_features0: 0,
            services: &mut services,
        };
        module_main_routing(&mut game, &mut runner);
        assert_eq!(game.get_u8(at::BRIGHTNESS), 15);
        assert_eq!(game.get_u8(at::RASTER_EFFECTS), 0);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 1);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 1);
        assert!(
            game.bytes_at(at::WIDE_PICTURES, 0x400)
                .iter()
                .any(|&byte| byte != 0)
        );
    }

    #[test]
    fn spawn_select_uses_selected_start_then_restores_the_saved_start() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::CHOICE_IN_MULTISELECT_BOX, 2);
        game.world_state_mut().starting_point = 4;
        game.set_u8(at::SUBSUBMODULE_INDEX, 9);
        let mut services = Services::default();
        run_spawn_select(&mut game, &mut services);
        assert_eq!(services.seen_starting_points, [6]);
        assert_eq!(game.world_state().starting_point, 4);
        assert_eq!(game.get_u8(at::SUBSUBMODULE_INDEX), 0);
    }

    #[test]
    fn integrated_core_frame_routes_a_real_main_module() {
        let mut native = crate::new_runtime();
        native.memory.legacy_write(0xadc, 1);
        native.memory.legacy_write(
            at::MAIN_MODULE_INDEX.address(),
            StoryModule::FileSelect as u8,
        );
        native.memory.legacy_write(0x94, 7);
        let empty_bg: [&[u8]; 6] = [&[], &[], &[], &[], &[], &[]];
        let refresh_assets = z3_engine::publish::ScreenAssets {
            link_graphics: &[],
            bg_tilemaps: empty_bg,
            light_overworld_tilemap: &[],
        };
        let messages: [&[u8]; 0] = [];
        let dictionary: [&[u8]; 0] = [];
        let assets = MessagingAssets {
            dialogue_flags: 0,
            dictionary: &dictionary,
            messages: &messages,
            font_tiles: &[],
            font_widths: &[],
            light_overworld_tilemap: &[],
            dungeon_map_floor_layout: &[],
            dungeon_map_info: &[],
        };
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let overworld_assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut services = Services::default();
        let replaying = native
            .run_integrated_frame(
                0,
                refresh_assets,
                &[],
                &overworld_assets,
                &assets,
                &mut services,
                |_| None,
            )
            .unwrap();
        assert!(!replaying);
        assert_eq!(native.memory.legacy_read(0x13), 0x80);
        assert!(native.ppu.vram.iter().any(|&word| word != 0));
        assert_eq!(native.memory.legacy_read(0x11), 1);
        assert_eq!(native.debug_frame_counter, 1);
    }

    #[test]
    fn overworld_wrapper_directly_runs_the_selected_translated_submodule() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = RuntimeAssets::parse(&asset_bytes).unwrap();
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::MAIN_MODULE_INDEX, MainModule::Overworld as u8);
        game.set_u8(at::SUBMODULE_INDEX, 2);
        let mut services = Services::default();
        run_overworld(&mut game, &assets, &mut services);
        assert_eq!(game.get_u8(at::SUBMODULE_INDEX), 3);
        assert_eq!(game.get_u8(at::PENDING_PICTURE_JOB), 10);
        assert_eq!(game.get_u8(at::HOLD_SCREEN_UPDATES), 10);
    }

    #[test]
    fn interface_wrapper_runs_gameplay_before_the_selected_submodule() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        game.set_u8(at::SUBMODULE_INDEX, 7);
        game.set_u8(at::BRIGHTNESS, 5);
        game.set_u16(at::FRONT_SCROLL_X, 0x1000);
        game.set_u16(at::BACK_SCROLL_X, 0x2000);
        game.set_u16(at::FRONT_SCROLL_Y, 0x3000);
        game.set_u16(at::BACK_SCROLL_Y, 0x4000);
        game.set_u16(at::BG1_X_OFFSET, 0x12);
        game.set_u16(at::BG1_Y_OFFSET, 0x34);
        let dictionary: [&[u8]; 0] = [];
        let messages: [&[u8]; 0] = [];
        let assets = MessagingAssets {
            dialogue_flags: 0,
            dictionary: &dictionary,
            messages: &messages,
            font_tiles: &[],
            font_widths: &[],
            light_overworld_tilemap: &[],
            dungeon_map_floor_layout: &[],
            dungeon_map_info: &[],
        };
        let mut save_file = [0; SAVE_FILE_SIZE];
        let mut services = Services::default();

        run_messaging_module(
            &mut game,
            &mut save_file,
            &assets,
            &mut services,
            MainModule::Interface,
        );

        assert_eq!(services.interface_steps, [true]);
        assert_eq!(game.get_u8(at::BRIGHTNESS), 4);
        assert_eq!(game.get_u16(at::BACK_SCROLL_X_SHOWN), 0x2012);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_X_SHOWN), 0x1012);
        assert_eq!(game.get_u16(at::BACK_SCROLL_Y_SHOWN), 0x4034);
        assert_eq!(game.get_u16(at::FRONT_SCROLL_Y_SHOWN), 0x3034);
    }

    #[test]
    fn ending_adapter_owns_display_and_canvas_writes_without_aliasing_services() {
        let asset_bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = RuntimeAssets::parse(&asset_bytes).unwrap();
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
        let mut save_file = [0; SAVE_FILE_SIZE];
        let mut transfer = z3_snes::dma::Dma::new();
        let mut display = Ppu::new();
        let mut services = Services::default();
        let mut adapter = EndingAdapter {
            save_file: &mut save_file,
            screen: &mut ConsoleScreen {
                dma: &mut transfer,
                ppu: &mut display,
            },
            assets: &assets,
            messaging_assets: &messaging_assets,
            services: &mut services,
        };
        adapter.canvas_write_word(0x27f0, 0x1234);
        adapter.set_layer_map(Layer::Front, LayerMap::large(0x1000));
        assert_eq!(display.vram[0x27f0], 0x1234);
    }

    #[test]
    fn unified_gameplay_services_reuse_one_safe_ram_borrow() {
        let mut bytes = crate::new_memory();
        let mut game = Game::new(&mut bytes);
        let mut services = Services::default();
        services.run_ancilla_main(&mut game);
        services.run_overlord_main(&mut game);
        UnifiedGameplayServices::run_hud_module(&mut services, &mut game);
        services.run_link_cel_main(&mut game);
        services.run_sprite_main(&mut game);
    }
}
