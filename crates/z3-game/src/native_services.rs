//! Production cross-module service composition for the native runtime.

use crate::attract::AttractRuntime;
use crate::ending::{Ending, EndingCall, EndingRuntime};
use crate::fields as at;
use crate::game::Game;
use crate::hud::Hud;
use crate::integration::{NativeGameServices, NativeHostAction};
use crate::load_gfx::{LoadGfx, LoadGfxHooks};
use crate::messaging::{Messaging, MessagingAssets};
use crate::overworld::{self};
use crate::palette_scenes::{BackdropScenes, PaletteScenes};
use crate::screen::{LineEffect, Screen};
use crate::select_file::FileSelectRuntime;
use z3_engine::native_services::NoGfxHooks;

struct FileSelectGfxHooks<'a> {
    save_file: &'a [u8],
}

impl LoadGfxHooks for FileSelectGfxHooks<'_> {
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

impl crate::dungeon_scenes::CrystalHooks for NativeGameServices<'_> {
    fn polyhedral_initialize_thread(&mut self, game: &mut Game<'_>) {
        Ending {
            game,
            runtime: self,
        }
        .polyhedral_initialize_thread();
    }
    fn palette_filter_crystal(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |g| g.palette_filter_crystal());
    }
    fn crystal_cutscene_initialize_polyhedral(&mut self, game: &mut Game<'_>) {
        Ending {
            game,
            runtime: self,
        }
        .crystal_cutscene_initialize_polyhedral();
    }
}

impl AttractRuntime for NativeGameServices<'_> {
    fn intro_handle_all_triforce_animations(&mut self, game: &mut Game<'_>) {
        Ending {
            game,
            runtime: self,
        }
        .intro_handle_all_triforce_animations();
    }

    fn intro_periodic_sword_and_intro_flash(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_bg_and_fixed_color_black());
        let features = self.enhanced_features0;
        Ending {
            game,
            runtime: self,
        }
        .intro_periodic_sword_and_intro_flash(features);
    }

    fn force_blank(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .enable_force_blank();
    }

    fn erase_tile_maps(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .erase_tile_maps_normal();
    }

    fn load_bg3_gfx(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .attract_load_bg3_gfx();
    }

    fn palette_load_hud(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_hud());
    }

    fn palette_load_ow_bg_main(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_owbg_main());
    }

    fn palette_load_link_armor_and_gloves(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_link_armor_and_gloves());
    }

    fn world_map_load_light_world_map(&mut self, screen: &mut dyn Screen, game: &mut Game<'_>) {
        let map_graphics = self.assets.bytes(66);
        for (word, &high) in screen.pictures_mut()[..0x4000].iter_mut().zip(map_graphics) {
            *word = u16::from_le_bytes([0xef, high]);
        }
        game.set_u8(at::VISIBLE_LAYERS, 0x11);
        game.set_u8(at::BLEND_LAYERS, 0);
        game.set_u16(at::FRONT_SCROLL_X, 0x80);
        game.set_u16(at::FRONT_SCROLL_Y, 0xc8);
        game.set_u16(at::MAP_TILT_CENTER_Y, 0x1c9);
        game.set_u16(at::MAP_TILT_CENTER_X, 0x100);
        game.set_u8(at::ATTRACT_SEQUENCE, 0);
        game.hero_mut().set_z_low(0);
        game.set_u8(at::ATTRACT_VAR10, 0);
        crate::integration::setup_world_map_tilt(game, screen);
        game.set_u8(at::RASTER_EFFECTS, 0xc0);
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: screen.pictures_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .load_overworld_map_palette();
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: screen.pictures_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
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

    fn load_common_sprites(&mut self, game: &mut Game<'_>) {
        self.with_graphics_upload(game, |gfx| gfx.load_common_sprites());
    }

    fn dungeon_load_entrance(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self).dungeon_load_entrance();
    }

    fn dungeon_load_and_draw_room(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self).dungeon_load_and_draw_room();
    }

    fn dungeon_reset_torch_background_and_player(&mut self, game: &mut Game<'_>) {
        crate::dungeon::Dungeon::new(game.bytes_mut(), self)
            .dungeon_reset_torch_background_and_player_inner();
    }

    fn initialize_tilesets(&mut self, game: &mut Game<'_>) {
        self.with_graphics_upload(game, |gfx| gfx.initialize_tilesets());
    }

    fn palette_bg_and_fixed_color_black(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_bg_and_fixed_color_black());
    }

    fn palette_load_sp0l(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_sp0l());
    }

    fn palette_load_sprite_main(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_sprite_main());
    }

    fn palette_load_sp5l(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_sp5l());
    }

    fn palette_load_sp6l(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_sp6l());
    }

    fn palette_load_sprite_environment_dungeon(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| {
            gfx.palette_load_sprite_environment_dungeon();
        });
    }

    fn palette_load_dungeon_set(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.palette_load_dungeon_set());
    }

    fn setup_conclusion_raster(&mut self, screen: &mut dyn Screen, game: &mut Game<'_>) {
        screen.set_line_effect(LineEffect::MapTilting);
        game.set_u8(at::RASTER_EFFECTS, 0x80);
        game.set_u8(at::LAYER_MODE, 9);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
    }

    fn overworld_load_all_palettes(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.overworld_load_all_palettes());
    }

    fn render_text(
        &mut self,
        game: &mut Game<'_>,
        save_file: &mut [u8],
        assets: &MessagingAssets<'_>,
    ) {
        Messaging {
            game,
            save_file,
            assets,
            runtime: self,
        }
        .render_text();
    }

    fn intro_initialize_memory_darken(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.enable_force_blank());
        self.with_graphics_upload(game, |gfx| gfx.erase_tile_maps_normal());
        game.set_u8(at::MAIN_TILE_THEME_INDEX, 35);
        game.set_u8(at::SPRITE_GRAPHICS_INDEX, 125);
        game.set_u8(at::AUX_TILE_THEME_INDEX, 81);
        game.set_u8(at::MISC_SPRITES_GRAPHICS_INDEX, 8);
        self.with_graphics_upload(game, |gfx| {
            gfx.load_default_graphics();
            gfx.initialize_tilesets();
        });
        self.with_load_gfx(game, |gfx| gfx.decompress_animated_dungeon_tiles(0x5d));
        game.set_u16(at::BG_TILE_ANIMATION_COUNTDOWN, 2);
        game.set_u8(at::OVERWORLD_SCREEN_INDEX, 0);
        game.set_u8(at::PALETTE_MAIN_INDOORS, 0);
        game.set_u8(at::OVERWORLD_PALETTE_AUX3_BP7_LO, 0);
        game.set_u16(at::SEQUENCE_COUNTER, 0);
        game.set_u16(at::SEQUENCE_TIMER, 0);
        game.set_u16(at::DARKENING_OR_LIGHTENING_SCREEN, 2);
        game.set_u16(at::PALETTE_FILTER_COUNTDOWN, 31);
        game.set_u8(at::MOSAIC_TARGET_LEVEL, 0);
        game.set_u8(
            at::SUBMODULE_INDEX,
            game.get_u8(at::SUBMODULE_INDEX).wrapping_add(1),
        );
    }

    fn handle_screen_flash(&mut self, game: &mut Game<'_>) {
        self.with_load_gfx(game, |gfx| gfx.handle_screen_flash());
    }

    fn fade_music_and_reset_save_file_mirror(&mut self, game: &mut Game<'_>) {
        game.set_u8(at::TURN_FINISHED, 0xff);
        game.set_u8(at::VISIBLE_LAYERS, 0x15);
        game.set_u8(at::BLEND_LAYERS, 0);
        game.set_u8(at::PLAYER_IS_INDOORS, 0);
        game.set_u8(at::MUSIC_CONTROL, 0xf1);
        self.with_load_gfx(game, |gfx| gfx.palette_bg_and_fixed_color_black());
        game.bytes_mut()
            .fill_field(at::LINK_Y_COORD.unbounded(), 0x70, 0);
        game.bytes_mut().clear_save_block();
        game.set_u8(at::MAIN_MODULE_INDEX, 1);
        game.set_u8(at::DEATH_VAR4, 1);
        game.set_u8(at::SUBMODULE_INDEX, 0);
    }

    fn sprite_prep_reset_properties(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_prep_reset_properties(k);
    }

    fn guard_handle_all_animation(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank0::SpriteMainBank0 {
            game,
            runtime: self,
        }
        .guard_handle_all_animation(k);
    }
}

impl EndingRuntime for NativeGameServices<'_> {
    fn call(&mut self, call: EndingCall, game: &mut Game<'_>) {
        match call {
            EndingCall::ApplyPaletteFilterBounce => {
                self.with_load_gfx(game, |gfx| gfx.apply_palette_filter_bounce());
            }
            EndingCall::CallForDuckIndoors => {
                crate::ancilla::Ancilla {
                    game,
                    runtime: self,
                }
                .call_for_duck_indoors();
            }
            EndingCall::ConditionalMosaicControl => overworld::conditional_mosaic_control(game),
            EndingCall::DungeonHandleLayerEffect => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self).dungeon_handle_layer_effect();
            }
            EndingCall::DungeonLoadAndDrawRoom => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self).dungeon_load_and_draw_room();
            }
            EndingCall::DungeonLoadEntrance => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self).dungeon_load_entrance();
            }
            EndingCall::DungeonLoadPalettes => {
                self.with_load_gfx(game, |gfx| gfx.dungeon_load_palettes());
            }
            EndingCall::HudRebuildIndoor => Hud {
                game,
                runtime: self,
            }
            .rebuild_indoor(),
            EndingCall::LinkHandleMovingAnimationFullLongEntry => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_handle_moving_animation_full_long_entry();
            }
            EndingCall::LinkHandleVelocity => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_handle_velocity();
            }
            EndingCall::LinkResetPropertiesA => {
                crate::player::Player {
                    game,
                    runtime: self,
                    applied_movement_to_camera: false,
                }
                .link_reset_properties_a();
            }
            EndingCall::MainShowTextMessage => crate::misc::main_show_text_message(game),
            EndingCall::Module0802LoadAndAdvance => {
                overworld::module08_load_and_advance(game, self.assets, |game| {
                    overworld::draw_quadrants_and_overlays(
                        game,
                        self.assets,
                        overworld::overworld_load_event_overlay,
                    );
                });
            }
            EndingCall::OverworldHandleMapScroll => overworld::handle_map_scroll(game, self.assets),
            EndingCall::OverworldLoadAndBuildScreen => {
                overworld::load_and_build_screen(game, self.assets, |game| {
                    overworld::draw_quadrants_and_overlays(
                        game,
                        self.assets,
                        overworld::overworld_load_event_overlay,
                    );
                });
            }
            EndingCall::OverworldLoadOverlayAndMap => {
                let module = game.get_u16(at::MAIN_MODULE_INDEX);
                let map_state = game.get_u16(at::OVERWORLD_MAP_STATE);
                overworld::load_and_build_screen(game, self.assets, |game| {
                    overworld::draw_quadrants_and_overlays(
                        game,
                        self.assets,
                        overworld::overworld_load_event_overlay,
                    );
                });
                game.set_u16(at::OVERWORLD_MAP_STATE, map_state.wrapping_add(1));
                game.set_u16(at::MAIN_MODULE_INDEX, module);
            }
            EndingCall::OverworldLoadOverlays2 => {
                overworld::overworld_load_overlays2(game, self.assets)
            }
            EndingCall::OverworldSetFixedColAndScroll => {
                overworld::overworld_set_fixed_col_and_scroll(game)
            }
            EndingCall::PaletteAnimGetMasterSword2 => {
                crate::overworld_scenes::palette_anim_get_master_sword2(game)
            }
            EndingCall::ResetTransitionPropsAndAdvanceResetInterface => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self)
                    .reset_transition_props_and_advance_reset_interface();
            }
            EndingCall::SaveDungeonKeys => {
                crate::dungeon::Dungeon::new(game.bytes_mut(), self).save_dungeon_keys();
            }
            EndingCall::SpriteSpawnBatCrashCutscene => {
                crate::sprite_main_bank1::SpriteMainBank1 {
                    game,
                    runtime: self,
                }
                .sprite_spawn_bat_crash_cutscene();
            }
            EndingCall::TriforceRoomLinkApproachTriforce => {
                crate::misc::triforce_room_link_approach_triforce(game);
            }
            EndingCall::BirdTravelFinishDoit
            | EndingCall::EnableForceBlank
            | EndingCall::EraseTileMapsNormal
            | EndingCall::EraseTileMapsTriforce
            | EndingCall::FluteMenuLoadSelectedScreen
            | EndingCall::GraphicsLoadChrHalfSlot
            | EndingCall::InitializeTilesets
            | EndingCall::LinkCelMain
            | EndingCall::LoadCommonSprites
            | EndingCall::LoadCreditsSongs
            | EndingCall::LoadDefaultGraphics
            | EndingCall::LoadFollowerGraphics
            | EndingCall::LoadItemGfxIntoMemory4BppBuffer
            | EndingCall::LoadOwMusicIfNeeded
            | EndingCall::LoadOverworldFromDungeon
            | EndingCall::OverworldLoadScreensPaletteSet
            | EndingCall::OverworldCopyPalettesToCache
            | EndingCall::OverworldEnterSpecialArea
            | EndingCall::OverworldLoadAllPalettes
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
            | EndingCall::RenderText
            | EndingCall::SetBackdropcolorBlack
            | EndingCall::SpecialOverworldCopyPalettesToCache
            | EndingCall::SpriteMain
            | EndingCall::TextGenerateMessagePointers
            | EndingCall::TransferFontToCanvas => self
                .pending_host_actions
                .push(NativeHostAction::Scene(call)),
        }
    }

    fn sprite_reset(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_prep_reset_properties(k);
    }

    fn sprite_move_xy(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_move_xy(k);
    }

    fn sprite_active_main(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite_main_bank1::SpriteMainBank1 {
            game,
            runtime: self,
        }
        .sprite_active_main(k);
    }

    fn sprite_draw_shadow(&mut self, game: &mut Game<'_>, k: usize) {
        let mut info = self.scenes.ending_sprite_cel;
        let mut sprite = crate::sprite::Sprite::new(game.bytes_mut(), self);
        sprite.sprite_draw_shadow(k, &mut info);
        self.scenes.ending_sprite_cel = info;
    }

    fn cel_allocate_region_a(&mut self, game: &mut Game<'_>, bytes: u8) {
        crate::sprite_main_bank2a::SpriteMainBank2aRuntime::cel_allocate_region_a(
            self, game, bytes,
        );
    }

    fn sprite_get_16_bit_coords(&mut self, game: &mut Game<'_>, k: usize) {
        crate::sprite::Sprite::new(game.bytes_mut(), self).sprite_get_16_bit_coords(k);
    }

    fn sprite_draw_multiple(
        &mut self,
        game: &mut Game<'_>,
        k: usize,
        entries: &[crate::ending::DrawMultipleData],
    ) {
        let entries = entries
            .iter()
            .map(|entry| crate::sprite::DrawMultipleData {
                x: entry.x,
                y: entry.y,
                char_flags: entry.tile,
                ext: entry.ext,
            })
            .collect::<Vec<_>>();
        let mut info = crate::sprite::PrepCelCoordsRet::default();
        let mut sprite = crate::sprite::Sprite::new(game.bytes_mut(), self);
        sprite.sprite_get_16_bit_coords(k);
        sprite.sprite_draw_multiple(k, &entries, Some(&mut info));
        self.scenes.ending_sprite_cel = info;
    }

    fn ending_map_data(&self) -> &[u16] {
        self.assets.words(76)
    }

    fn ending_credits_text(&self) -> &[u8] {
        self.assets.bytes(74)
    }

    fn ending_credits_offsets(&self) -> &[u16] {
        self.assets.words(75)
    }

    fn ending_scene_text(&self) -> &[u8] {
        self.assets.bytes(78)
    }

    fn ending_scene_offsets(&self) -> &[u16] {
        self.assets.words(77)
    }

    fn random_number(&mut self, game: &mut Game<'_>) -> u8 {
        crate::misc::get_random_number(game)
    }

    fn generated_end_sequence_15(&self, frame: u8) -> u8 {
        self.assets.bytes(73)[usize::from(frame)]
    }

    fn decompress_animated_overworld_tiles(&mut self, game: &mut Game<'_>, set: u8) {
        self.with_load_gfx(game, |gfx| gfx.decompress_animated_overworld_tiles(set));
    }

    fn get_overworld_bg_palette(&mut self, screen: u8) -> u8 {
        overworld::get_overworld_bg_palette(self.assets, usize::from(screen))
    }

    fn overworld_load_palettes(&mut self, game: &mut Game<'_>, bg: u8, sprites: u8) {
        self.with_load_gfx(game, |gfx| gfx.overworld_load_palettes(bg, sprites));
    }

    fn decompress_animated_dungeon_tiles(&mut self, game: &mut Game<'_>, set: u8) {
        self.with_load_gfx(game, |gfx| gfx.decompress_animated_dungeon_tiles(set));
    }

    fn dungeon_palette_info(&mut self, index: u8) -> (u8, u8) {
        let info = crate::dungeon::Dungeon::<NativeGameServices<'_>>::get_dung_pal_info(
            usize::from(index),
        );
        (info.pal2, info.pal3)
    }

    fn health_after_death(&self, game: &Game<'_>) -> i64 {
        crate::messaging::health_after_death(game)
    }

    fn canvas_write_word(&mut self, word_address: usize, value: u16) {
        self.scratch_canvas[word_address] = value;
    }

    fn dungeon_animated_tile_for_theme(&self, theme: u8) -> u8 {
        crate::dungeon::DUNG_ANIMATED_TILES[usize::from(theme)]
    }

    fn overworld_load_area_palettes_ex(&mut self, game: &mut Game<'_>, index: u8) {
        self.with_load_gfx(game, |gfx| gfx.overworld_load_area_palettes_ex(index));
    }
}

impl FileSelectRuntime for NativeGameServices<'_> {
    fn force_blank(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .enable_force_blank();
    }
    fn erase_triforce_tilemaps(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .erase_tile_maps_triforce();
    }
    fn load_file_select_palettes(&mut self, game: &mut Game<'_>, save_file: &[u8]) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut FileSelectGfxHooks { save_file },
        }
        .palette_load_for_file_select();
    }
    fn load_file_select_graphics(&mut self, game: &mut Game<'_>) {
        LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        }
        .load_file_select_graphics();
        crate::overworld::decompress_enemy_damage_subclasses(game, self.assets);
    }
    fn copy_selected_save_to_memory(&mut self, game: &mut Game<'_>, save_file: &[u8], slot: usize) {
        // CopySaveToWRAM clears the bird-travel scratch slot before loading a
        // selected file. These values can survive a save/quit into file select.
        for address in [
            at::BIRD_TRAVEL_X_LO + 0xf,
            at::BIRD_TRAVEL_X_HI + 0xf,
            at::BIRD_TRAVEL_Y_LO + 0xf,
            at::BIRD_TRAVEL_Y_HI + 0xf,
            at::BIRDTRAVEL_VAR1 + 0xf,
        ] {
            game.set_u8(address, 0);
        }
        game.bytes_mut()
            .load_saved_game(&save_file[slot * 0x500..(slot + 1) * 0x500]);
        game.set_u16(at::BG_TILE_ANIMATION_COUNTDOWN, 7);
        game.set_u16(at::SECOND_TILE_ANIMATION_TIMER, 7);
        game.set_u16(at::TILE_ANIMATION_OFFSET, 0);
        game.set_u16(at::SECOND_TILE_ANIMATION_STEP, 0);
        game.set_u16(at::HUD_TILES_TARGET, 0x6040);
        game.set_u16(at::MENU_STRIPE_HEADER, 0x4841);
        game.set_u16(at::MENU_STRIPE_FILL, 0x7f);
        game.set_u16(at::MENU_STRIPE_END, 0xffff);
        if self.enhanced_features0 & 0x1000 != 0 {
            game.set_u8(at::MOSAIC_LEVEL, 0);
        }
        game.set_u8(at::HUD_VAR1, 0x80);
        game.set_u8(at::MAIN_MODULE_INDEX, 5);
        game.set_u8(at::SUBMODULE_INDEX, 0);
        game.set_u8(at::WHICH_ENTRANCE, 0);
        game.set_u8(at::HOLD_SCREEN_UPDATES, 0);
        game.set_u8(at::DEATH_VAR5, 0);
        game.set_u8(at::COLORS_CHANGED, 0);
        game.set_u8(at::HUD_PALETTE, 0);
    }
    fn persist_save_file(&mut self, save_file: &[u8]) {
        if let Ok(save_file) = <&[u8; 0x2000]>::try_from(save_file) {
            let _ = crate::host::write_save_file(
                std::path::Path::new("saves/save_file.dat"),
                save_file,
            );
        }
    }
    fn initialize_file_select_graphics(&mut self, game: &mut Game<'_>) {
        let mut gfx = LoadGfx {
            memory: game.bytes_mut(),
            canvas: self.scratch_canvas.as_mut(),
            assets: self.assets,
            hooks: &mut NoGfxHooks,
        };
        gfx.palette_load_dungeon_set();
        gfx.palette_load_owbg3();
        gfx.palette_load_hud();
        gfx.load_default_graphics();
        gfx.initialize_tilesets();
    }
}

#[cfg(test)]
mod structural_tests {
    use std::collections::BTreeSet;

    #[test]
    fn nested_cpu_helpers_keep_the_original_canvas_allocation_and_contents() {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../zelda3_assets.dat"
        ))
        .unwrap();
        let assets = crate::assets::RuntimeAssets::parse(&bytes).unwrap();
        let mut services = super::NativeGameServices::new(&assets);
        services.scratch_canvas.fill(0xface);
        let address = services.scratch_canvas.as_ptr();
        let mut memory = crate::new_memory();
        let mut game = crate::game::Game::new(&mut memory);
        services.with_load_gfx(&mut game, |outer| {
            assert_eq!(outer.hooks.scratch_canvas.as_ptr(), address);
            assert_eq!(outer.hooks.scratch_canvas[17], 0xface);
            outer.hooks.scratch_canvas[17] = 0x1234;
            let mut nested_ram = crate::game::Game::new(outer.memory);
            outer.hooks.with_load_gfx(&mut nested_ram, |inner| {
                assert_eq!(inner.hooks.scratch_canvas.as_ptr(), address);
                assert_eq!(inner.hooks.scratch_canvas[17], 0x1234);
                inner.hooks.scratch_canvas[18] = 0xbeef;
                inner.enable_force_blank();
            });
            assert_eq!(outer.hooks.scratch_canvas[18], 0xbeef);
        });
        assert_eq!(services.scratch_canvas.as_ptr(), address);
        assert_eq!(&services.scratch_canvas[17..19], &[0x1234, 0xbeef]);
        assert_eq!(game.get_u8(crate::fields::BRIGHTNESS), 0x80);
    }

    fn method_names(source: &str, marker: &str) -> BTreeSet<String> {
        let block = source
            .split_once(marker)
            .unwrap_or_else(|| panic!("missing source marker {marker}"))
            .1;
        let mut depth = 0usize;
        let mut entered = false;
        let mut body = String::new();
        for character in block.chars() {
            if character == '{' {
                depth += 1;
                entered = true;
            }
            if entered {
                body.push(character);
            }
            if character == '}' {
                depth -= 1;
                if entered && depth == 0 {
                    break;
                }
            }
        }
        body.lines()
            .filter_map(|line| {
                line.trim_start()
                    .strip_prefix("fn ")
                    .and_then(|rest| rest.split_once('('))
                    .map(|(name, _)| name.trim().to_owned())
            })
            .collect()
    }

    #[test]
    fn every_native_service_trait_has_an_explicit_production_surface() {
        let production = concat!(
            include_str!("../../z3-engine/src/native_services.rs"),
            include_str!("native_services.rs")
        );
        let traits: [(&str, &str, &str, &[&str]); 15] = [
            (
                include_str!("../../z3-engine/src/load_gfx.rs"),
                "pub trait LoadGfxHooks",
                "LoadGfxHooks for NativeGameServices",
                &["file_select_gear"],
            ),
            (
                include_str!("../../z3-engine/src/messaging.rs"),
                "pub trait MessagingRuntime",
                "MessagingRuntime for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("attract.rs"),
                "pub trait AttractRuntime",
                "AttractRuntime for NativeGameServices",
                &["sprite_set_x", "sprite_set_y", "sprite_get_16_bit_coords"],
            ),
            (
                include_str!("ending.rs"),
                "pub trait EndingRuntime",
                "EndingRuntime for NativeGameServices",
                &[
                    // Live resource owners override these in EndingAdapter.
                    "credits_raster_setup",
                    "set_layer_map",
                    "save_game_file",
                    // Complete RAM-only translations supplied by the trait.
                    "sprite_set_x",
                    "sprite_set_y",
                ],
            ),
            (
                include_str!("../../z3-engine/src/dungeon.rs"),
                "pub trait DungeonHooks",
                "DungeonHooks for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/player_cel.rs"),
                "pub trait PlayerCelHooks",
                "PlayerCelHooks for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("select_file.rs"),
                "pub trait FileSelectRuntime",
                "FileSelectRuntime for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/misc.rs"),
                "pub trait MiscHooks",
                "MiscHooks for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("dungeon_scenes.rs"),
                "pub trait CrystalHooks",
                "CrystalHooks for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/hud.rs"),
                "pub trait HudRuntime",
                "HudRuntime for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/integration.rs"),
                "pub trait SpotlightServices",
                "SpotlightServices for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/integration.rs"),
                "pub trait OverworldServices",
                "OverworldServices for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/overworld.rs"),
                "pub trait PreOverworldHooks",
                "PreOverworldHooks for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/overworld.rs"),
                "pub trait PlayerControlHooks",
                "PlayerControlHooks for NativeGameServices",
                &[][..],
            ),
            (
                include_str!("../../z3-engine/src/overworld.rs"),
                "pub trait TransitionHooks",
                "TransitionHooks for NativeGameServices",
                &[][..],
            ),
        ];
        for (trait_source, trait_marker, impl_marker, reviewed_defaults) in traits {
            let declared = method_names(trait_source, trait_marker);
            let implemented = method_names(production, impl_marker);
            let missing = declared
                .difference(&implemented)
                .cloned()
                .collect::<BTreeSet<_>>();
            let reviewed = reviewed_defaults
                .iter()
                .map(|name| (*name).to_owned())
                .collect();
            assert_eq!(
                missing, reviewed,
                "unreviewed inherited defaults in {impl_marker}"
            );
            assert!(
                implemented.is_subset(&declared),
                "unknown methods in {impl_marker}"
            );
        }
        for banned in [
            ["impl LoadGfxHooks for NoGfxHooks ", "{}"].concat(),
            ["resource-aware routing ", "required"].concat(),
            ["unrouted ending ", "cross-module call"].concat(),
            [
                "fn route_main_module(&mut self, _game: &mut Game<'_>, _module: u8) ",
                "{}",
            ]
            .concat(),
            [
                "fn load_song_bank(&mut self, _game: &mut Game<'_>, _bank: u8) ",
                "{}",
            ]
            .concat(),
        ] {
            assert!(
                !production.contains(&banned),
                "forbidden fallback: {banned}"
            );
        }
    }

    #[test]
    fn original_scenes_implement_the_complete_trait_surface() {
        let mut declared = method_names(
            include_str!("../../z3-engine/src/scenes.rs"),
            "pub trait QuestScenes",
        );
        // The original's tools are the engine's own.
        assert!(declared.remove("use_tool"));
        // C has nothing that runs at the end of every turn.
        assert!(declared.remove("end_turn"));
        let implemented = method_names(
            include_str!("scenes.rs"),
            "impl QuestScenes for OriginalScenes",
        );
        assert_eq!(implemented, declared);
    }

    #[test]
    fn native_dungeon_hooks_implement_the_complete_trait_surface() {
        let declared = method_names(
            include_str!("../../z3-engine/src/dungeon.rs"),
            "pub trait DungeonHooks",
        );
        let implemented = method_names(
            include_str!("../../z3-engine/src/native_services.rs"),
            "DungeonHooks for NativeGameServices",
        );
        assert_eq!(declared.len(), 112, "DungeonHooks inventory changed");
        assert_eq!(
            implemented, declared,
            "NativeGameServices inherited a DungeonHooks default"
        );
    }
}
